//! Quick Look's panel, `QLPreviewPanel`: shown of a file, of a page
//! through a bookmark's file, or of the text of a file whose type tells the
//! system nothing through a copy of it, over the window that asked, until
//! the user closes it, which the app learns of.
//!
//! The panel takes who gives it its items from the responder chain of the
//! window with the keyboard, whose content view answers it: this module's
//! [`Preview`] is what that view hands it. The framework loads as the first
//! preview shows, as the app does not link it.

use std::cell::{Cell, RefCell};
use std::ffi::CStr;
use std::os::macos::fs::MetadataExt;
use std::path::Path;
use std::ptr::NonNull;
use std::rc::{Rc, Weak};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use block2::RcBlock;
use lokyr_platform_core::{AppEvent, Error, PreviewFile, Target, TargetKind, WindowId};
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSApplication, NSEvent, NSEventModifierFlags, NSEventType, NSFloatingWindowLevel, NSPanel,
    NSWindow, NSWindowCollectionBehavior, NSWindowWillCloseNotification,
};
use objc2_foundation::{
    NSDictionary, NSInteger, NSNotification, NSNotificationCenter, NSObject, NSObjectProtocol,
    NSPoint, NSRect, NSSize, NSString, NSURL, NSURLContentTypeKey,
};
use objc2_uniform_type_identifiers::{
    UTType, UTTypeArchive, UTTypeAudiovisualContent, UTTypeCompositeContent, UTTypeData, UTTypePDF,
    UTTypePropertyList, UTTypeText, UTTypeX509Certificate,
};

use crate::keys::key_event;
use crate::open;
use crate::shared::{Pending, Shared};
use crate::timer;

/// The framework of the panel, in the system's cache.
const FRAMEWORK: &CStr = c"/System/Library/Frameworks/QuickLookUI.framework/QuickLookUI";

/// The panel's class, once its framework is loaded.
const PANEL: &CStr = c"QLPreviewPanel";

/// How long the panel can take to load what it shows, from its first look
/// at it: some 50 ms, and longer on a busy Mac.
const LOADS: Duration = Duration::from_secs(1);

/// The flag of a file whose content is not on the Mac, of `sys/stat.h`.
const SF_DATALESS: u32 = 0x4000_0000;

/// The side of the square at the pointer that the panel grows from and goes
/// back into, in points.
const FROM: f64 = 4.0;

/// How long the name of a page's bookmark can be, in characters, which the
/// panel shows as its title.
const LONGEST_NAME: usize = 100;

/// What the panel shows.
struct Item {
    /// The URL of a file, or a file's text.
    shown: Retained<AnyObject>,
    /// The bookmark of a page, or a text's copy, which goes with it.
    _file: Option<PreviewFile>,
}

pub(crate) struct PreviewIvars {
    shared: Weak<Shared>,
    panel: Retained<NSPanel>,
    /// What the panel does on the user's Spaces, as the system has it.
    behavior: NSWindowCollectionBehavior,
    item: RefCell<Option<Item>>,
    /// The window that asked for the item.
    asked: Cell<Option<WindowId>>,
    /// Where the panel grows from, on the screen.
    from: Cell<NSRect>,
}

define_class!(
    // SAFETY: `NSObject` has no requirement of its subclasses, and the
    // preview does not implement `Drop`.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = PreviewIvars]
    pub(crate) struct Preview;

    impl Preview {
        // SAFETY: the signatures of `QLPreviewPanelDataSource`.
        #[unsafe(method(numberOfPreviewItemsInPreviewPanel:))]
        fn items(&self, _panel: &AnyObject) -> NSInteger {
            NSInteger::from(self.has_item())
        }

        #[unsafe(method_id(previewPanel:previewItemAtIndex:))]
        fn item(&self, _panel: &AnyObject, _index: NSInteger) -> Option<Retained<AnyObject>> {
            let item = self.ivars().item.borrow();
            item.as_ref().map(|item| item.shown.clone())
        }

        // SAFETY: the signatures of `QLPreviewPanelDelegate`. The panel
        // closes on Space, Escape and Command-W by itself: Command-Y, the
        // key of the system's own menus for the panel, closes it too.
        #[unsafe(method(previewPanel:handleEvent:))]
        fn handle_event(&self, _panel: &AnyObject, event: &NSEvent) -> bool {
            let closes = is_command_y(event);
            // Not of the repeats of the key that opened it, held a little
            // long.
            if closes && !event.isARepeat() {
                self.close();
            }
            closes
        }

        #[unsafe(method(previewPanel:sourceFrameOnScreenForPreviewItem:))]
        fn source_frame(&self, _panel: &AnyObject, _item: Option<&AnyObject>) -> NSRect {
            self.ivars().from.get()
        }
    }

    // SAFETY: `NSObjectProtocol` has no requirement.
    unsafe impl NSObjectProtocol for Preview {}
);

/// Whether `event` is Command-Y going down, or held: of the key that types
/// `y`, or, on a layout whose letters are not Latin, of the one that types
/// it on the US English layout, as the app's own keys are.
fn is_command_y(event: &NSEvent) -> bool {
    if event.r#type() != NSEventType::KeyDown {
        return false;
    }
    let held = event.modifierFlags()
        & (NSEventModifierFlags::Command
            | NSEventModifierFlags::Control
            | NSEventModifierFlags::Option
            | NSEventModifierFlags::Shift);
    held == NSEventModifierFlags::Command
        && key_event(event).is_some_and(|key| {
            let typed = key.unmodified.to_lowercase();
            typed == "y"
                || !typed.is_empty() && !typed.is_ascii() && key.code.base_layout() == Some('y')
        })
}

impl Preview {
    /// The system's panel, of its framework loaded, whose closing the app
    /// of `shared` learns of; none where the system has none.
    pub(crate) fn new(mtm: MainThreadMarker, shared: Weak<Shared>) -> Option<Retained<Self>> {
        // SAFETY: a system framework's path, loaded for the process's life:
        // it runs no code of the app's.
        let loaded = unsafe { libc::dlopen(FRAMEWORK.as_ptr(), libc::RTLD_LAZY) };
        if loaded.is_null() {
            return None;
        }
        sweep();
        let class = AnyClass::get(PANEL)?;
        // SAFETY: the class's method, of a panel or none, on the main
        // thread.
        let panel: Option<Retained<NSPanel>> = unsafe { msg_send![class, sharedPreviewPanel] };
        let panel = panel?;
        let this = Self::alloc(mtm).set_ivars(PreviewIvars {
            shared,
            behavior: panel.collectionBehavior(),
            panel,
            item: RefCell::new(None),
            asked: Cell::new(None),
            from: Cell::new(NSRect::ZERO),
        });
        // SAFETY: `NSObject`'s `init` has this signature.
        let preview: Retained<Self> = unsafe { msg_send![super(this), init] };
        // Through a block, rather than as an observer: the panel closes once
        // it has let its delegate go, which AppKit takes the panel's
        // notifications from.
        let shared = preview.ivars().shared.clone();
        let closes = RcBlock::new(move |_: NonNull<NSNotification>| {
            if let Some(shared) = shared.upgrade()
                && let Some(preview) = shared.preview()
            {
                preview.closed();
            }
        });
        // SAFETY: the panel's own notification, which AppKit posts on the
        // main thread, the only one that touches what the block holds. The
        // center keeps the block for the application's life.
        unsafe {
            NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
                Some(NSWindowWillCloseNotification),
                Some(&preview.ivars().panel),
                None,
                &closes,
            );
        }
        Some(preview)
    }

    /// The panel closed: what it showed goes, and the app learns of it.
    fn closed(&self) {
        let ivars = self.ivars();
        ivars.asked.set(None);
        if ivars.item.take().is_none() {
            return;
        }
        // On the run loop's next turn, once the window that takes the
        // keyboard back has it.
        timer::start_posting(ivars.shared.clone(), Instant::now(), || {
            Pending::App(AppEvent::QuickLookClosed)
        });
    }

    /// The window of `id` lost the keyboard: where it is the one that asked,
    /// and the panel does not have it on the run loop's next turn, once
    /// whoever takes it has it, the app learns that it went elsewhere.
    pub(crate) fn lost_by(&self, id: WindowId) {
        if !self.is_over(id) {
            return;
        }
        let shared = self.ivars().shared.clone();
        timer::start_running(Instant::now(), move || {
            if let Some(shared) = shared.upgrade()
                && let Some(preview) = shared.preview()
                && preview.is_over(id)
                && !preview.ivars().panel.isKeyWindow()
            {
                shared.post(Pending::App(AppEvent::QuickLookLeft));
            }
        });
    }

    /// Whether the panel shows something that the window of `id` asked for.
    fn is_over(&self, id: WindowId) -> bool {
        self.has_item() && self.ivars().asked.get() == Some(id)
    }

    /// Whether the panel has something to show, which a content view
    /// answers it for.
    pub(crate) fn has_item(&self) -> bool {
        self.ivars().item.borrow().is_some()
    }

    /// Shows `target` in the panel, or its `text` under its name, in place
    /// of what the panel shows, over `window`, the one of `id`, with the
    /// keyboard.
    fn show(
        &self,
        (id, window): (WindowId, &NSWindow),
        (target, text): (&Target, Option<PreviewFile>),
    ) -> Result<(), Error> {
        let ivars = self.ivars();
        let failed = |why: std::io::Error| Error::Open(target.location.clone(), why.to_string());
        let item = if target.kind == TargetKind::Url {
            let bookmark = bookmark_of(&target.location).map_err(failed)?;
            Item {
                shown: file_url(bookmark.path()).map_err(failed)?.into(),
                _file: Some(bookmark),
            }
        } else {
            let file = open::url_of(target)?;
            Item {
                shown: match &text {
                    Some(text) => TextItem::new(text, file).map_err(failed)?.into(),
                    None => file.into(),
                },
                _file: text,
            }
        };
        let at = NSEvent::mouseLocation();
        ivars.from.set(NSRect::new(
            NSPoint::new(at.x - FROM / 2.0, at.y - FROM / 2.0),
            NSSize::new(FROM, FROM),
        ));
        ivars.asked.set(Some(id));
        // The item before goes once the panel has the new one, its file
        // with it.
        let before = ivars.item.replace(Some(item));
        let panel = &ivars.panel;
        // Over the window, which floats over the others as a quick window,
        // or one that the user keeps on top, does; and over another app in
        // full screen, as a window that shows there is.
        panel.setLevel(NSFloatingWindowLevel.max(window.level() + 1));
        let beside = window.collectionBehavior() & NSWindowCollectionBehavior::FullScreenAuxiliary;
        panel.setCollectionBehavior(ivars.behavior | beside);
        if panel.isVisible() {
            // SAFETY: the panel's methods, of no argument nor answer.
            unsafe {
                let () = msg_send![&**panel, updateController];
                let () = msg_send![&**panel, reloadData];
            }
        }
        panel.makeKeyAndOrderFront(None);
        drop(before);
        Ok(())
    }

    /// Hands the panel what it shows, as the content view that it found
    /// asks: its items and its delegate.
    pub(crate) fn begin(&self, panel: &AnyObject) {
        // SAFETY: the panel's own setters, which keep no strong reference
        // to the preview, which lives as long as the application.
        unsafe {
            let () = msg_send![panel, setDataSource: self];
            let () = msg_send![panel, setDelegate: self];
        }
    }

    /// Takes back what [`Preview::begin`] gave the panel.
    pub(crate) fn end(&self, panel: &AnyObject) {
        // SAFETY: as in `begin`, of none.
        unsafe {
            let () = msg_send![panel, setDataSource: std::ptr::null::<AnyObject>()];
            let () = msg_send![panel, setDelegate: std::ptr::null::<AnyObject>()];
        }
    }

    /// The application ends: the panel closes, and its item goes at once,
    /// as the panel's own close takes its time, which no run loop gives it.
    pub(crate) fn leave(&self) {
        self.close();
        self.ivars().item.take();
    }

    fn close(&self) {
        self.ivars().panel.close();
    }

    /// Closes the panel if the window of `id`, which goes or hides, asked
    /// for what it shows.
    pub(crate) fn close_of(&self, id: WindowId) {
        if self.ivars().asked.get() == Some(id) {
            self.close();
        }
    }
}

/// Shows `target` in the panel, or its `text`, over `window`, the one of
/// `id`, as
/// [`Platform::quick_look`](lokyr_platform_core::Platform::quick_look)
/// does.
pub(crate) fn show(
    mtm: MainThreadMarker,
    shared: &Rc<Shared>,
    (id, window): (WindowId, &NSWindow),
    (target, text): (&Target, Option<PreviewFile>),
) -> Result<(), Error> {
    let preview = shared
        .preview_or(|| Preview::new(mtm, Rc::downgrade(shared)))
        .ok_or_else(|| {
            Error::Open(
                target.location.clone(),
                "the system has no Quick Look".to_owned(),
            )
        })?;
    preview.show((id, window), (target, text))
}

/// The text of `target`, a file or a program, of a type that says nothing
/// of what it holds, for the panel to show in its place, as
/// [`Platform::preview_texts`](lokyr_platform_core::Platform::preview_texts)
/// tells; none of another, whose preview the system knows. From any thread,
/// as it reads the file.
pub(crate) fn text_of(target: &Target) -> Option<PreviewFile> {
    if !matches!(target.kind, TargetKind::File | TargetKind::Program) {
        return None;
    }
    let path = Path::new(&target.location);
    // A file that its provider keeps elsewhere, as iCloud's, comes here as
    // it is read: the panel tells of it, and has it come if it does.
    if std::fs::metadata(path).ok()?.st_flags() & SF_DATALESS != 0 {
        return None;
    }
    tells_nothing(&*type_of(path)?)
        .then(|| PreviewFile::of_text(path))
        .flatten()
}

/// The type of the file at `path`, as the system has it: of its name alone,
/// and of the apps there, which may take a source's extension for theirs.
fn type_of(path: &Path) -> Option<Retained<UTType>> {
    let url = open::file_url(path)?;
    let mut value = None;
    // SAFETY: the framework's constant, whose value is a type.
    unsafe { url.getResourceValue_forKey_error(&mut value, NSURLContentTypeKey) }.ok()?;
    value?.downcast::<UTType>().ok()
}

/// Whether `kind` says nothing of what a text holds, so that the panel shows
/// an icon alone of it: one that the system makes up of an extension that it
/// does not know, as `rs` or `lock`; the one of a name without an extension,
/// as `Dockerfile`, or of a program, as a script; and those of files that are
/// no text, whose extension a text has too, as TypeScript's `ts`, a video's,
/// or `go.mod`, a sound's of an app that plays it: sounds, videos, archives,
/// documents and what no more is told of. The panel draws a property list, a
/// certificate and a PDF of a text's bytes too.
fn tells_nothing(kind: &UTType) -> bool {
    let identifier = kind.identifier().to_string();
    if identifier.starts_with("dyn.") || identifier == "public.unix-executable" {
        return true;
    }
    // SAFETY: the framework's constants, each a type.
    let (drawn, others, data) = unsafe {
        (
            [
                UTTypeText,
                UTTypePropertyList,
                UTTypeX509Certificate,
                UTTypePDF,
            ],
            [
                UTTypeAudiovisualContent,
                UTTypeArchive,
                UTTypeCompositeContent,
            ],
            UTTypeData,
        )
    };
    if drawn.iter().any(|drawn| kind.conformsToType(drawn)) {
        return false;
    }
    // A type that says more than its bytes conforms to more: `public.item` is
    // the one that every file's does.
    let told = kind.supertypes().allObjects().to_vec().iter().any(|above| {
        let above = above.identifier().to_string();
        above != "public.data" && above != "public.item"
    });
    others.iter().any(|other| kind.conformsToType(other)) || (!told && kind.conformsToType(data))
}

pub(crate) struct TextItemIvars {
    /// The text's copy, which the panel loads.
    copy: Retained<NSURL>,
    /// The file itself, which the panel's buttons open and share.
    file: Retained<NSURL>,
    /// The file's name.
    title: Retained<NSString>,
    /// When the panel first asked for the item, as it loads it.
    asked: OnceLock<Instant>,
}

define_class!(
    // SAFETY: `NSObject` has no requirement of its subclasses, and the item
    // does not implement `Drop`.
    #[unsafe(super = NSObject)]
    #[ivars = TextItemIvars]
    struct TextItem;

    impl TextItem {
        // SAFETY: the signatures of `QLPreviewItem`.
        #[unsafe(method_id(previewItemURL))]
        fn preview_item_url(&self) -> Retained<NSURL> {
            self.url()
        }

        #[unsafe(method_id(previewItemTitle))]
        fn preview_item_title(&self) -> Retained<NSString> {
            self.ivars().title.clone()
        }
    }

    // SAFETY: `NSObjectProtocol` has no requirement.
    unsafe impl NSObjectProtocol for TextItem {}
);

impl TextItem {
    /// What shows `text`, a copy of `file`'s, under the file's name.
    fn new(text: &PreviewFile, file: Retained<NSURL>) -> std::io::Result<Retained<Self>> {
        let this = Self::alloc().set_ivars(TextItemIvars {
            copy: file_url(text.path())?,
            title: file.lastPathComponent().unwrap_or_default(),
            file,
            asked: OnceLock::new(),
        });
        // SAFETY: `NSObject`'s `init` has this signature.
        Ok(unsafe { msg_send![super(this), init] })
    }

    /// What the panel takes: the copy as it loads the item, and the file
    /// itself as one of its buttons opens or shares it, when the panel asks
    /// for the URL again.
    fn url(&self) -> Retained<NSURL> {
        let ivars = self.ivars();
        let asked = ivars.asked.get_or_init(Instant::now);
        if asked.elapsed() >= LOADS || is_clicked() {
            ivars.file.clone()
        } else {
            ivars.copy.clone()
        }
    }
}

/// Whether the event under way is a click in the panel, as on its buttons.
fn is_clicked() -> bool {
    MainThreadMarker::new().is_some_and(|mtm| {
        NSApplication::sharedApplication(mtm)
            .currentEvent()
            .is_some_and(|event| {
                matches!(
                    event.r#type(),
                    NSEventType::LeftMouseDown
                        | NSEventType::LeftMouseUp
                        | NSEventType::LeftMouseDragged
                        | NSEventType::RightMouseDown
                        | NSEventType::RightMouseUp
                ) && AnyClass::get(PANEL).is_some_and(|class| {
                    event
                        .window(mtm)
                        .is_some_and(|window| window.isKindOfClass(class))
                })
            })
    })
}

/// Removes, on a thread of its own, the files that a Lokyr which ended
/// before it could left in the temporary folder.
fn sweep() {
    // Of no thread, they go at another start, or as the system empties the
    // folder.
    let _ = std::thread::Builder::new()
        .name("lokyr-sweep".to_owned())
        .spawn(|| lokyr_platform_core::sweep_previews(&std::env::temp_dir(), runs));
}

/// Whether a process of `id` runs, of whatever account.
fn runs(id: u32) -> bool {
    let Ok(id) = libc::pid_t::try_from(id) else {
        return false;
    };
    // SAFETY: the signal 0 is none: the call tells whether there is a
    // process to send one to.
    let there = unsafe { libc::kill(id, 0) } == 0;
    there || std::io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
}

/// A bookmark of the page at `url`, a file that the panel shows the page
/// of, named as its host: the host that the system finds in the URL, and
/// the URL as the system reads it, so that the name is the one of the site
/// that the page comes from. None of a URL without a host.
fn bookmark_of(url: &str) -> std::io::Result<PreviewFile> {
    let url = NSURL::URLWithString(&NSString::from_str(url));
    let address = url.as_ref().and_then(|url| url.absoluteString());
    let host = url.and_then(|url| url.host()).map(|host| host.to_string());
    let (Some(address), Some(host)) = (address, host.filter(|host| !host.is_empty())) else {
        return Err(std::io::Error::other("it names no site"));
    };
    PreviewFile::new(format!("{}.webloc", name_of(&host)).as_ref(), |file| {
        let page = NSDictionary::from_slices(&[&*NSString::from_str("URL")], &[&*address]);
        // SAFETY: a dictionary of strings alone, which a property list
        // holds.
        unsafe { page.writeToURL_error(&*file_url(file)?) }
            .map_err(|error| std::io::Error::other(error.localizedDescription().to_string()))
    })
}

fn file_url(path: &Path) -> std::io::Result<Retained<NSURL>> {
    open::file_url(path).ok_or_else(|| std::io::Error::other("it has no path"))
}

/// The name of the bookmark of a page of `host`, as a file's name can hold
/// it: of a long one its end, which tells whose site it is.
fn name_of(host: &str) -> String {
    let name: Vec<char> = host
        .trim_start_matches('.')
        .chars()
        .filter(|&c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    if name.is_empty() {
        return "Page".to_owned();
    }
    match name.len().checked_sub(LONGEST_NAME) {
        None | Some(0) => name.into_iter().collect(),
        Some(past) => std::iter::once('…')
            .chain(name.into_iter().skip(past + 1))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_named_as_its_host() {
        for (url, name) in [
            ("https://example.com/a/b?c#d", "example.com"),
            ("HTTPS://example.com/", "example.com"),
            ("http://me:secret@example.com:8080/", "example.com"),
            ("https://localhost:3000", "localhost"),
            ("https://example.com?a=b", "example.com"),
            ("http://[::1]:80/", "1"),
            ("https://../../etc", "Page"),
            // Another site's name before its own, or after it.
            ("https://example.com@other.example/", "other.example"),
            ("https://other.example/://example.com/x", "other.example"),
            ("https://other.example/@example.com", "other.example"),
            ("https://other.example#@example.com/", "other.example"),
            // A Cyrillic letter that looks as a Latin one.
            ("https://ex\u{430}mple.com/", "xn--exmple-4nf.com"),
        ] {
            let bookmark = bookmark_of(url).unwrap();
            let expected = format!("{name}.webloc");
            assert_eq!(bookmark.path().file_name().unwrap(), &*expected, "{url}");
        }
    }

    #[test]
    fn a_url_without_a_host_has_no_page() {
        for url in [
            "https:///x",
            "https:/other.example/://example.com/x",
            "https:example.com",
            "https:",
            "http://",
        ] {
            assert!(bookmark_of(url).is_err(), "{url}");
        }
    }

    #[test]
    fn a_long_host_s_name_is_its_end() {
        let host = format!("example.com.{}.other.example", "a".repeat(300));
        let name = name_of(&host);
        assert_eq!(name.chars().count(), LONGEST_NAME);
        assert!(name.starts_with("…aaa") && name.ends_with("a.other.example"));
        let whole = "a".repeat(LONGEST_NAME);
        assert_eq!(name_of(&whole), whole);
    }

    #[test]
    fn this_process_runs_and_one_of_no_such_id_does_not() {
        assert!(runs(std::process::id()));
        // The first process, of another account.
        assert!(runs(1));
        assert!(!runs(u32::MAX) && !runs(99_999_999));
    }

    #[test]
    fn a_bookmark_holds_its_page() {
        let bookmark = bookmark_of("https://example.com/a?b=<c>&d").unwrap();
        assert_eq!(bookmark.path().file_name().unwrap(), "example.com.webloc");
        let text = std::fs::read_to_string(bookmark.path()).unwrap();
        assert!(
            text.contains("<string>https://example.com/a?b=%3Cc%3E&amp;d</string>"),
            "{text}"
        );
    }

    /// What the panel shows in the place of a file of `name` and `bytes`,
    /// by the name of its own.
    fn shown_of(name: &str, bytes: &[u8]) -> Option<String> {
        let source = PreviewFile::new(name.as_ref(), |path| std::fs::write(path, bytes)).unwrap();
        let text = text_of(&Target {
            kind: TargetKind::File,
            location: source.path().display().to_string(),
        })?;
        assert_eq!(std::fs::read(text.path()).unwrap(), bytes);
        let name = text.path().file_name().unwrap();
        Some(name.to_str().unwrap().to_owned())
    }

    #[test]
    fn a_text_of_a_type_that_tells_nothing_has_a_copy() {
        for name in [
            "a.lokyr-unknown",
            "Dockerfile",
            ".gitignore",
            "a.ts",
            "a.mts",
            "a.mp3",
            "a.zip",
            "a.ppt",
            "a.doc",
            "go.mod",
        ] {
            assert_eq!(shown_of(name, b"text\n"), Some(format!("{name}.txt")));
        }
        // What the system knows shows of itself, a text too.
        for name in [
            "a.txt", "a.json", "a.png", "a.plist", "a.pem", "a.pdf", "a.html", "a.rtf", "a.svg",
            "a.stl",
        ] {
            assert_eq!(shown_of(name, b"text\n"), None, "{name}");
        }
        assert_eq!(shown_of("video.ts", b"\x47\x40\0\x10"), None);
        assert_eq!(shown_of("a.zip", b"PK\x03\x04\n\0\0"), None);
    }

    #[test]
    fn a_script_without_an_extension_has_a_copy_and_a_folder_none() {
        use std::os::unix::fs::PermissionsExt;

        let script = PreviewFile::new("gradlew".as_ref(), |path| {
            std::fs::write(path, b"#!/bin/sh\n")?;
            std::fs::set_permissions(path, PermissionsExt::from_mode(0o755))
        })
        .unwrap();
        let of = |kind, path: &Path| {
            text_of(&Target {
                kind,
                location: path.display().to_string(),
            })
        };
        assert!(of(TargetKind::Program, script.path()).is_some());
        assert!(of(TargetKind::Directory, script.path().parent().unwrap()).is_none());
        assert!(of(TargetKind::File, Path::new("/nowhere/at/all")).is_none());
        // A program that is no text.
        assert!(of(TargetKind::Program, Path::new("/bin/ls")).is_none());
    }

    #[test]
    fn a_text_s_item_gives_the_panel_the_copy_as_it_loads_and_the_file_after() {
        let file = PreviewFile::new("a.rs".as_ref(), |path| std::fs::write(path, "a")).unwrap();
        let text = PreviewFile::of_text(file.path()).unwrap();
        let item = TextItem::new(&text, file_url(file.path()).unwrap()).unwrap();
        assert_eq!(item.ivars().title.to_string(), "a.rs");
        let shown = || Path::new(&item.url().path().unwrap().to_string()).to_owned();
        assert_eq!(shown().file_name(), text.path().file_name());
        let item = TextItem::new(&text, file_url(file.path()).unwrap()).unwrap();
        let before = Instant::now().checked_sub(LOADS).unwrap();
        item.ivars().asked.set(before).unwrap();
        assert_eq!(item.url().lastPathComponent().unwrap().to_string(), "a.rs");
    }
}
