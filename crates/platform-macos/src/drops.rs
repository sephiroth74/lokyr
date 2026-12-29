//! What a drag's pasteboard holds, as its MIME types, its files, its text
//! and its data, and what the system shows of the app's answer.

use std::path::PathBuf;

use lokyr_platform_core::{DragAnswer, Dropped, PLAIN_TEXT};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{ClassType, Message};
use objc2_app_kit::{
    NSDragOperation, NSPasteboard, NSPasteboardTypeFileURL, NSPasteboardTypeHTML,
    NSPasteboardTypePDF, NSPasteboardTypePNG, NSPasteboardTypeRTF, NSPasteboardTypeString,
    NSPasteboardTypeTIFF, NSPasteboardTypeURL, NSPasteboardURLReadingFileURLsOnlyKey,
};
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString, NSURL};
use objc2_uniform_type_identifiers::UTType;

/// The MIME type of a list of URLs.
const URLS: &str = "text/uri-list";

/// The other types of images that a view takes, beside AppKit's own.
const IMAGES: [&str; 5] = [
    "public.jpeg",
    "com.compuserve.gif",
    "public.heic",
    "public.svg-image",
    "org.webmproject.webp",
];

/// The types of the drags that come to a view: files and text, which any
/// window takes, and what a program can ask for.
pub(crate) fn taken() -> Retained<NSArray<NSString>> {
    // SAFETY: AppKit's constants of the pasteboard's types.
    let own = unsafe {
        [
            NSPasteboardTypeFileURL,
            NSPasteboardTypeString,
            NSPasteboardTypeURL,
            NSPasteboardTypeHTML,
            NSPasteboardTypeRTF,
            NSPasteboardTypePNG,
            NSPasteboardTypeTIFF,
            NSPasteboardTypePDF,
        ]
    };
    let mut types: Vec<Retained<NSString>> = own.map(Message::retain).into();
    types.extend(IMAGES.map(NSString::from_str));
    NSArray::from_retained_slice(&types)
}

/// The URLs of `pasteboard`, a file's alone where `files` says so.
fn urls(pasteboard: &NSPasteboard, files: bool) -> Vec<Retained<NSURL>> {
    let classes = NSArray::from_slice(&[NSURL::class()]);
    // SAFETY: the framework's constant, a key that it keeps.
    let files_only = unsafe { NSPasteboardURLReadingFileURLsOnlyKey };
    let files: Retained<AnyObject> = Retained::into_super(Retained::into_super(
        Retained::into_super(NSNumber::new_bool(files)),
    ));
    let options = NSDictionary::from_slices(&[files_only], &[&*files]);
    // SAFETY: the classes are of objects that can read from a pasteboard,
    // and the options' values are of the types that the keys take.
    let objects = unsafe { pasteboard.readObjectsForClasses_options(&classes, Some(&options)) };
    let Some(objects) = objects else {
        return Vec::new();
    };
    (0..objects.count())
        .filter_map(|index| objects.objectAtIndex(index).downcast::<NSURL>().ok())
        .collect()
}

/// The paths of the files of `pasteboard`, none where it holds none.
fn files(pasteboard: &NSPasteboard) -> Vec<PathBuf> {
    urls(pasteboard, true)
        .iter()
        .filter_map(|url| url.path())
        .map(|path| PathBuf::from(path.to_string()))
        .collect()
}

/// What a drop of `pasteboard` gives: its files, by their paths, if it
/// holds any, else its text; `None` for neither.
pub(crate) fn dropped(pasteboard: &NSPasteboard) -> Option<Dropped> {
    let paths = files(pasteboard);
    if !paths.is_empty() {
        return Some(Dropped::Files(paths));
    }
    // SAFETY: AppKit's constant of the text's type.
    let text = pasteboard.stringForType(unsafe { NSPasteboardTypeString })?;
    Some(Dropped::Text(text.to_string()))
}

/// Whether `pasteboard` holds files, and the MIME types of what else it
/// holds, each once, from the one that its source likes most.
pub(crate) fn held(pasteboard: &NSPasteboard) -> (bool, Vec<String>) {
    let files = !urls(pasteboard, true).is_empty();
    let mut types: Vec<String> = Vec::new();
    for kind in kinds(pasteboard) {
        // The files' URLs are told as the files.
        let Some(mime) = mime(&kind).filter(|mime| !files || mime != URLS) else {
            continue;
        };
        if !types.contains(&mime) {
            types.push(mime);
        }
    }
    (files, types)
}

/// The system's types of what `pasteboard` holds.
fn kinds(pasteboard: &NSPasteboard) -> Vec<Retained<NSString>> {
    let Some(types) = pasteboard.types() else {
        return Vec::new();
    };
    (0..types.count())
        .map(|index| types.objectAtIndex(index))
        .collect()
}

/// The MIME type of the pasteboard's type `kind`: none of one that has
/// none, nor of a text of another encoding than its own, which the
/// pasteboard gives as plain text too.
fn mime(kind: &NSString) -> Option<String> {
    // SAFETY: AppKit's constants of the pasteboard's types.
    let (text, url, file) = unsafe {
        (
            NSPasteboardTypeString,
            NSPasteboardTypeURL,
            NSPasteboardTypeFileURL,
        )
    };
    if kind == text {
        return Some(PLAIN_TEXT.to_owned());
    }
    if kind == url || kind == file {
        return Some(URLS.to_owned());
    }
    let mime = UTType::typeWithIdentifier(kind)?
        .preferredMIMEType()?
        .to_string();
    (!mime.starts_with(PLAIN_TEXT)).then_some(mime)
}

/// The data of `pasteboard` of the MIME type `name`, one of those that
/// [`held`] gives: none of more than `most` bytes, nor of a type that it
/// has not.
pub(crate) fn data(pasteboard: &NSPasteboard, name: &str, most: usize) -> Option<Vec<u8>> {
    let bytes = match name {
        PLAIN_TEXT => {
            // SAFETY: AppKit's constant of the text's type.
            let text = pasteboard.stringForType(unsafe { NSPasteboardTypeString })?;
            text.to_string().into_bytes()
        }
        URLS => {
            let list: Vec<String> = urls(pasteboard, false)
                .iter()
                .filter_map(|url| url.absoluteString())
                .map(|url| format!("{url}\r\n"))
                .collect();
            if list.is_empty() {
                return None;
            }
            list.concat().into_bytes()
        }
        _ => {
            let kind = kinds(pasteboard)
                .into_iter()
                .find(|kind| mime(kind).as_deref() == Some(name))?;
            let data = pasteboard.dataForType(&kind)?;
            if data.len() > most {
                return None;
            }
            data.to_vec()
        }
    };
    (bytes.len() <= most).then_some(bytes)
}

/// Whether a drag of the operations `mask` lets what it holds be copied,
/// and moved: either of a source that says neither, as one of a generic
/// operation, which leaves it to the app.
pub(crate) fn lets(mask: NSDragOperation) -> (bool, bool) {
    let any = mask.contains(NSDragOperation::Generic);
    (
        any || mask.contains(NSDragOperation::Copy),
        any || mask.contains(NSDragOperation::Move),
    )
}

/// The operation that the system shows of the app's `answer`, one of
/// `mask`'s, as it takes no other.
pub(crate) fn operation(answer: DragAnswer, mask: NSDragOperation) -> NSDragOperation {
    let wanted = match answer {
        DragAnswer::Refuse => return NSDragOperation::None,
        DragAnswer::Copy => NSDragOperation::Copy,
        DragAnswer::Move => NSDragOperation::Move,
    };
    if !mask.contains(wanted) && mask.contains(NSDragOperation::Generic) {
        NSDragOperation::Generic
    } else {
        wanted
    }
}
