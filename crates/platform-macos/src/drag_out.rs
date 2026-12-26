//! What the app drags out of a window, as AppKit's drags have it: the items
//! of its pasteboard, whose data is read as what it is dropped on asks for
//! it, and what shows of it at the pointer.

use std::cell::RefCell;

use lokyr_platform_core::{DragOut, DragOutData, DragOutEnd, PLAIN_TEXT, Pixels};
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{AnyThread, DefinedClass, define_class, msg_send};
use objc2_app_kit::{
    NSDragOperation, NSImage, NSPasteboard, NSPasteboardItem, NSPasteboardItemDataProvider,
    NSPasteboardType, NSPasteboardTypeFileURL, NSPasteboardTypeString, NSPasteboardTypeURL,
    NSWorkspace,
};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGBitmapContextCreateImage, CGColorSpace, CGImageAlphaInfo,
    CGImageByteOrderInfo, kCGColorSpaceSRGB,
};
use objc2_foundation::{
    NSArray, NSData, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, NSURL,
};
use objc2_uniform_type_identifiers::{UTType, UTTypeData};

/// How far the picture is from the pointer, at its right, in points, so
/// that the pointer covers none of a text, and the drop's place shows.
const BESIDE: f64 = 12.0;

/// The side of the icon that shows where the app gives no picture, in
/// points.
const ICON: f64 = 32.0;

/// The data of the types that a drag's item promises, each by the system's
/// type.
type Promised = Vec<(Retained<NSPasteboardType>, DragOutData)>;

define_class!(
    // SAFETY: `NSObject` has no requirement of its subclasses, and the
    // provider does not implement `Drop`.
    #[unsafe(super = NSObject)]
    #[ivars = RefCell<Promised>]
    pub(crate) struct Provider;

    unsafe impl NSObjectProtocol for Provider {}

    // SAFETY: each method has AppKit's signature, and is told on the thread
    // that wrote the items, the main thread of the app's.
    unsafe impl NSPasteboardItemDataProvider for Provider {
        #[unsafe(method(pasteboard:item:provideDataForType:))]
        fn provide(
            &self,
            _pasteboard: Option<&NSPasteboard>,
            item: &NSPasteboardItem,
            kind: &NSPasteboardType,
        ) {
            // Let go before the read, which may wait.
            let data = self
                .ivars()
                .borrow()
                .iter()
                .find(|(promised, _)| &**promised == kind)
                .map(|(_, data)| std::sync::Arc::clone(data));
            let Some(bytes) = data.and_then(|data| data()) else {
                return;
            };
            // SAFETY: AppKit's constant of the text's type.
            if kind == unsafe { NSPasteboardTypeString } {
                item.setString_forType(&NSString::from_str(&String::from_utf8_lossy(&bytes)), kind);
            } else {
                item.setData_forType(&NSData::from_vec(bytes), kind);
            }
        }

        #[unsafe(method(pasteboardFinishedWithDataProvider:))]
        fn finished(&self, _pasteboard: &NSPasteboard) {
            self.ivars().borrow_mut().clear();
        }
    }
);

impl Provider {
    fn new(promised: Promised) -> Retained<Self> {
        let this = Self::alloc().set_ivars(RefCell::new(promised));
        // SAFETY: `NSObject`'s `init` has this signature.
        unsafe { msg_send![super(this), init] }
    }
}

/// The items of the pasteboard of `drag`, one of each of its files, then of
/// its links, its data on the first, or on one of its own; and what
/// provides the data, which lives as long as the drag.
pub(crate) fn items(
    drag: &DragOut,
) -> (Vec<Retained<NSPasteboardItem>>, Option<Retained<Provider>>) {
    // SAFETY: AppKit's constants of the pasteboard's types.
    let (text, url, file) = unsafe {
        (
            NSPasteboardTypeString,
            NSPasteboardTypeURL,
            NSPasteboardTypeFileURL,
        )
    };
    let mut items = Vec::new();
    for path in &drag.files {
        // Of its path alone, with no look at the file, which may be of a
        // volume that does not answer.
        let Some(address) = NSURL::from_file_path(path).and_then(|url| url.absoluteString()) else {
            continue;
        };
        let item = NSPasteboardItem::new();
        item.setString_forType(&address, file);
        items.push(item);
    }
    let promises_text = drag
        .data
        .iter()
        .any(|(kind, _)| essence(kind) == PLAIN_TEXT);
    for link in &drag.links {
        let item = NSPasteboardItem::new();
        let link = NSString::from_str(link);
        item.setString_forType(&link, url);
        // As its text too, for what takes no links, but where the drag has
        // a text of its own.
        if !promises_text {
            item.setString_forType(&link, text);
        }
        items.push(item);
    }
    let mut promised = Promised::new();
    for (kind, data) in &drag.data {
        if let Some(kind) = system_type(kind)
            && !promised.iter().any(|(other, _)| *other == kind)
        {
            promised.push((kind, std::sync::Arc::clone(data)));
        }
    }
    if promised.is_empty() {
        return (items, None);
    }
    let kinds: Vec<&NSPasteboardType> = promised.iter().map(|(kind, _)| &**kind).collect();
    let kinds = NSArray::from_slice(&kinds);
    let provider = Provider::new(promised);
    if items.is_empty() {
        items.push(NSPasteboardItem::new());
    }
    items[0].setDataProvider_forTypes(ProtocolObject::from_ref(&*provider), &kinds);
    (items, Some(provider))
}

/// The MIME type `kind` with no parameters, in lowercase.
fn essence(kind: &str) -> String {
    let essence = kind.split(';').next().unwrap_or_default();
    essence.trim().to_ascii_lowercase()
}

/// The system's type of the MIME type `kind`: none of one that is none, nor
/// of a URL's or a file's, which the drag's files and links are told apart
/// as.
fn system_type(kind: &str) -> Option<Retained<NSPasteboardType>> {
    let kind = essence(kind);
    // SAFETY: AppKit's constants of the pasteboard's types.
    let (text, url, file) = unsafe {
        (
            NSPasteboardTypeString,
            NSPasteboardTypeURL,
            NSPasteboardTypeFileURL,
        )
    };
    if kind == PLAIN_TEXT {
        return Some(objc2::Message::retain(text));
    }
    let own = UTType::typeWithMIMEType(&NSString::from_str(&kind))?.identifier();
    (&*own != url && &*own != file).then_some(own)
}

/// The operations that `drag` lets what it is dropped on do.
pub(crate) fn operations(copies: bool, moves: bool) -> NSDragOperation {
    let mut mask = NSDragOperation::None;
    if copies {
        // A link leaves what it is of where it is.
        mask |= NSDragOperation::Copy | NSDragOperation::Link;
    }
    if moves {
        mask |= NSDragOperation::Move;
    }
    mask
}

/// What became of a drag that ended with `operation`.
pub(crate) fn ended(operation: NSDragOperation) -> DragOutEnd {
    if operation == NSDragOperation::None {
        DragOutEnd::Nothing
    } else if operation.intersects(NSDragOperation::Move | NSDragOperation::Delete) {
        DragOutEnd::Moved
    } else if operation.intersects(NSDragOperation::Copy | NSDragOperation::Link) {
        DragOutEnd::Copied
    } else {
        DragOutEnd::Taken
    }
}

/// The icon of what `drag` holds: of its first file, or of the type that
/// its name tells where a look at it may wait, of a link, or of its first
/// data's type.
pub(crate) fn icon(drag: &DragOut) -> Retained<NSImage> {
    let workspace = NSWorkspace::sharedWorkspace();
    let image = match drag.files.first() {
        Some(path) if drag.file_may_wait => {
            let named = path.extension().and_then(|extension| {
                UTType::typeWithFilenameExtension(&NSString::from_str(&extension.to_string_lossy()))
            });
            // SAFETY: the framework's constant, a type that it keeps.
            let data = unsafe { UTTypeData };
            workspace.iconForContentType(named.as_deref().unwrap_or(data))
        }
        Some(path) => workspace.iconForFile(&NSString::from_str(&path.to_string_lossy())),
        None => {
            let mime = match drag.data.first() {
                Some((kind, _)) if drag.links.is_empty() => essence(kind),
                _ => "text/x-uri".to_owned(),
            };
            let kind = UTType::typeWithMIMEType(&NSString::from_str(&mime));
            // SAFETY: the framework's constant, a type that it keeps.
            let data = unsafe { UTTypeData };
            workspace.iconForContentType(kind.as_deref().unwrap_or(data))
        }
    };
    image.setSize(NSSize::new(ICON, ICON));
    image
}

/// `pixels` as an image of a display of `scale`; none of pixels that are
/// not as many as its size tells, or of none.
pub(crate) fn image(pixels: &Pixels, scale: f64) -> Option<Retained<NSImage>> {
    let (width, height) = (pixels.width as usize, pixels.height as usize);
    if width == 0
        || height == 0
        || pixels.rgba.len() != width.checked_mul(height)?.checked_mul(4)?
    {
        return None;
    }
    let mut rgba = pixels.rgba.clone();
    // SAFETY: the framework's constant, a name that it keeps.
    let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
    let info = CGImageAlphaInfo::PremultipliedLast.0 | CGImageByteOrderInfo::Order32Big.0;
    // SAFETY: the buffer holds `height` rows of `width` pixels of four
    // bytes, and outlives the context, which goes within this function,
    // its image a copy of its own.
    let context = unsafe {
        CGBitmapContextCreate(
            rgba.as_mut_ptr().cast(),
            width,
            height,
            8,
            width * 4,
            Some(&space),
            info,
        )
    }?;
    let image = CGBitmapContextCreateImage(Some(&context))?;
    drop(context);
    let size = NSSize::new(width as f64 / scale, height as f64 / scale);
    Some(NSImage::initWithCGImage_size(
        NSImage::alloc(),
        &image,
        size,
    ))
}

/// Where a picture of `size` goes in a view, whose origin is at its bottom
/// left, for the pointer at `at`.
pub(crate) fn beside(at: NSPoint, size: NSSize) -> NSRect {
    NSRect::new(NSPoint::new(at.x + BESIDE, at.y - size.height / 2.0), size)
}

/// Where a picture of `size` goes in the place of one of `frame`.
pub(crate) fn beside_as(frame: NSRect, size: NSSize) -> NSRect {
    let at = NSPoint::new(
        frame.origin.x - BESIDE,
        frame.origin.y + frame.size.height / 2.0,
    );
    beside(at, size)
}

#[cfg(test)]
mod tests;
