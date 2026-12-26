//! Quick Look's panel, `QLPreviewPanel`: shown of a file, or of a page
//! through a bookmark's file, over the window that asked, until the user
//! closes it, which the app learns of.
//!
//! The panel takes who gives it its items from the responder chain of the
//! window with the keyboard, whose content view answers it: this module's
//! [`Preview`] is what that view hands it. The framework loads as the first
//! preview shows, as the app does not link it.

use std::cell::{Cell, RefCell};
use std::ffi::CStr;
use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::ptr::NonNull;
use std::rc::{Rc, Weak};
use std::time::Instant;

use block2::RcBlock;
use lokyr_platform_core::{AppEvent, Error, Target, TargetKind, WindowId};
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSEvent, NSEventModifierFlags, NSEventType, NSFloatingWindowLevel, NSPanel, NSWindow,
    NSWindowCollectionBehavior, NSWindowWillCloseNotification,
};
use objc2_foundation::{
    NSDictionary, NSInteger, NSNotification, NSNotificationCenter, NSObject, NSObjectProtocol,
    NSPoint, NSRect, NSSize, NSString, NSURL,
};

use crate::open;
use crate::shared::{Pending, Shared};
use crate::timer;

/// The framework of the panel, in the system's cache.
const FRAMEWORK: &CStr = c"/System/Library/Frameworks/QuickLookUI.framework/QuickLookUI";

/// The side of the square at the pointer that the panel grows from and goes
/// back into, in points.
const FROM: f64 = 4.0;

/// How long the name of a page's bookmark can be, in characters, which the
/// panel shows as its title.
const LONGEST_NAME: usize = 100;

/// What the panel shows.
struct Item {
    url: Retained<NSURL>,
    /// The bookmark of a page, which goes with it.
    _bookmark: Option<Bookmark>,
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
        fn item(&self, _panel: &AnyObject, _index: NSInteger) -> Option<Retained<NSURL>> {
            let item = self.ivars().item.borrow();
            item.as_ref().map(|item| item.url.clone())
        }

        // SAFETY: the signatures of `QLPreviewPanelDelegate`. The panel
        // closes on Space, Escape and Command-W by itself: Command-Y, the
        // key of the system's own menus for the panel, closes it too.
        #[unsafe(method(previewPanel:handleEvent:))]
        fn handle_event(&self, _panel: &AnyObject, event: &NSEvent) -> bool {
            let closes = closes(event);
            if closes {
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

/// Whether `event` is Command-Y going down.
fn closes(event: &NSEvent) -> bool {
    if event.r#type() != NSEventType::KeyDown {
        return false;
    }
    let held = event.modifierFlags()
        & (NSEventModifierFlags::Command
            | NSEventModifierFlags::Control
            | NSEventModifierFlags::Option
            | NSEventModifierFlags::Shift);
    held == NSEventModifierFlags::Command
        && event
            .charactersIgnoringModifiers()
            .is_some_and(|text| text.to_string() == "y")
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
        let class = AnyClass::get(c"QLPreviewPanel")?;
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

    /// Whether the panel has something to show, which a content view
    /// answers it for.
    pub(crate) fn has_item(&self) -> bool {
        self.ivars().item.borrow().is_some()
    }

    /// Shows `target` in the panel, in place of what it shows, over
    /// `window`, the one of `id`, with the keyboard.
    fn show(&self, id: WindowId, window: &NSWindow, target: &Target) -> Result<(), Error> {
        let ivars = self.ivars();
        let item = if target.kind == TargetKind::Url {
            let bookmark = Bookmark::of(&target.location)
                .map_err(|why| Error::Open(target.location.clone(), why.to_string()))?;
            Item {
                url: bookmark.url()?,
                _bookmark: Some(bookmark),
            }
        } else {
            Item {
                url: open::url_of(target)?,
                _bookmark: None,
            }
        };
        let at = NSEvent::mouseLocation();
        ivars.from.set(NSRect::new(
            NSPoint::new(at.x - FROM / 2.0, at.y - FROM / 2.0),
            NSSize::new(FROM, FROM),
        ));
        ivars.asked.set(Some(id));
        // The item before goes once the panel has the new one, its bookmark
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

/// Shows `target` in the panel over `window`, the one of `id`, as
/// [`Platform::quick_look`](lokyr_platform_core::Platform::quick_look)
/// does.
pub(crate) fn show(
    mtm: MainThreadMarker,
    shared: &Rc<Shared>,
    (id, window): (WindowId, &NSWindow),
    target: &Target,
) -> Result<(), Error> {
    let preview = shared
        .preview_or(|| Preview::new(mtm, Rc::downgrade(shared)))
        .ok_or_else(|| {
            Error::Open(
                target.location.clone(),
                "the system has no Quick Look".to_owned(),
            )
        })?;
    preview.show(id, window, target)
}

/// The bookmark of a page, a file that the panel shows the page of, in a
/// folder of its own that the user alone reads, which goes with it.
struct Bookmark {
    folder: PathBuf,
    file: PathBuf,
}

impl Bookmark {
    /// A bookmark of the page at `url`, named as its host.
    fn of(url: &str) -> std::io::Result<Self> {
        thread_local! {
            /// The number of the last bookmark's folder.
            static LAST: Cell<u64> = const { Cell::new(0) };
        }
        let number = LAST.get() + 1;
        LAST.set(number);
        let folder =
            std::env::temp_dir().join(format!("lokyr-quick-look-{}-{number}", std::process::id()));
        DirBuilder::new().mode(0o700).create(&folder)?;
        let bookmark = Self {
            file: folder.join(format!("{}.webloc", name_of(url))),
            folder,
        };
        let page =
            NSDictionary::from_slices(&[&*NSString::from_str("URL")], &[&*NSString::from_str(url)]);
        // SAFETY: a dictionary of strings alone, which a property list
        // holds.
        unsafe { page.writeToURL_error(&*file_url(&bookmark.file)?) }
            .map_err(|error| std::io::Error::other(error.localizedDescription().to_string()))?;
        Ok(bookmark)
    }

    fn url(&self) -> Result<Retained<NSURL>, Error> {
        file_url(&self.file)
            .map_err(|why| Error::Open(self.file.display().to_string(), why.to_string()))
    }
}

impl Drop for Bookmark {
    fn drop(&mut self) {
        // A folder that stays, as where the disk fails, is one that the
        // system empties of itself.
        let _ = std::fs::remove_file(&self.file);
        let _ = std::fs::remove_dir(&self.folder);
    }
}

fn file_url(path: &Path) -> std::io::Result<Retained<NSURL>> {
    open::file_url(path).ok_or_else(|| std::io::Error::other("it has no path"))
}

/// The name of the bookmark of the page at `url`: its host, as a file's
/// name can hold it.
fn name_of(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority.rsplit('@').next().unwrap_or_default();
    // An IPv6 address has colons of its own, in its brackets.
    let host = match host.rsplit_once(':') {
        Some((host, port)) if port.bytes().all(|byte| byte.is_ascii_digit()) => host,
        _ => host,
    };
    let name: String = host
        .trim_start_matches('.')
        .chars()
        .filter(|&c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .take(LONGEST_NAME)
        .collect();
    if name.is_empty() {
        "Page".to_owned()
    } else {
        name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_named_as_its_host() {
        for (url, name) in [
            ("https://example.com/a/b?c#d", "example.com"),
            ("http://me:secret@example.com:8080/", "example.com"),
            ("https://localhost:3000", "localhost"),
            ("https://example.com?a=b", "example.com"),
            ("http://[::1]:80/", "1"),
            ("https://../../etc", "Page"),
            ("https:///x", "Page"),
        ] {
            assert_eq!(name_of(url), name, "{url}");
        }
        assert_eq!(
            name_of(&format!("https://{}/", "a".repeat(300))).len(),
            LONGEST_NAME
        );
    }

    #[test]
    fn a_bookmark_holds_its_page_and_goes_with_it() {
        let bookmark = Bookmark::of("https://example.com/a?b=<c>&d").unwrap();
        let (folder, file) = (bookmark.folder.clone(), bookmark.file.clone());
        assert_eq!(file.file_name().unwrap(), "example.com.webloc");
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(
            text.contains("<string>https://example.com/a?b=&lt;c&gt;&amp;d</string>"),
            "{text}"
        );
        let mode = std::os::unix::fs::PermissionsExt::mode(
            &std::fs::metadata(&folder).unwrap().permissions(),
        );
        assert_eq!(mode & 0o777, 0o700);
        drop(bookmark);
        assert!(!folder.exists());
    }
}
