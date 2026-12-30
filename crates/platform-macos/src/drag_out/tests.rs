//! The items of a drag out of a window, read back of a pasteboard as what
//! it is dropped on reads them.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use lokyr_platform_core::Dropped;
use objc2_app_kit::NSPasteboardWriting;

use super::*;
use crate::drops;

/// Data that is there at once.
fn data(bytes: &'static [u8]) -> DragOutData {
    Arc::new(move || Some(bytes.to_vec()))
}

/// A pasteboard of a name that nothing else has. The system's own unique
/// names are of the time: two tests that ask for one at once may share a
/// name, so a pasteboard, which mixes their types or crashes.
fn own_pasteboard() -> Retained<NSPasteboard> {
    static MADE: AtomicUsize = AtomicUsize::new(0);
    let made = MADE.fetch_add(1, Ordering::Relaxed);
    let name = format!("lokyr-tests-{}-{made}", std::process::id());
    NSPasteboard::pasteboardWithName(&NSString::from_str(&name))
}

/// Writes `drag` to a pasteboard of its own, and gives it to `read`.
fn written<T>(drag: &DragOut, read: impl FnOnce(&NSPasteboard) -> T) -> T {
    let pasteboard = own_pasteboard();
    let (items, _provider) = items(drag);
    let writers: Vec<Retained<ProtocolObject<dyn NSPasteboardWriting>>> = items
        .into_iter()
        .map(ProtocolObject::from_retained)
        .collect();
    pasteboard.clearContents();
    assert!(pasteboard.writeObjects(&NSArray::from_retained_slice(&writers)));
    let read = read(&pasteboard);
    // SAFETY: `NSPasteboard`'s method, of this signature, of one that
    // nothing reads any more.
    let () = unsafe { msg_send![&*pasteboard, releaseGlobally] };
    read
}

#[test]
fn files_are_dragged_by_their_paths_with_the_data_of_the_first() {
    let files: Vec<PathBuf> = ["/tmp/a b", "/tmp/perché%20.txt", "/etc"]
        .map(PathBuf::from)
        .into();
    let drag = DragOut {
        files: files.clone(),
        data: vec![
            ("text/plain;charset=utf-8".to_owned(), data(b"three files")),
            ("image/png".to_owned(), data(b"\x89PNG")),
        ],
        ..DragOut::default()
    };
    written(&drag, |pasteboard| {
        assert_eq!(drops::dropped(pasteboard), Some(Dropped::Files(files)));
        let (held, types) = drops::held(pasteboard);
        assert!(held);
        // The system may offer other images of the PNG after it.
        assert_eq!(types[..2], ["text/plain", "image/png"]);
        let read = |kind| drops::data(pasteboard, kind, 100);
        assert_eq!(read("text/plain").as_deref(), Some(&b"three files"[..]));
        assert_eq!(read("image/png").as_deref(), Some(&b"\x89PNG"[..]));
    });
}

#[test]
fn a_link_is_dragged_as_its_text_too_where_there_is_none() {
    let mut drag = DragOut {
        links: vec!["https://x.y/a?b#c".to_owned(), "http://z/".to_owned()],
        ..DragOut::default()
    };
    written(&drag, |pasteboard| {
        assert!(!drops::held(pasteboard).0);
        let list = drops::data(pasteboard, "text/uri-list", 100).unwrap();
        assert_eq!(list, b"https://x.y/a?b#c\r\nhttp://z/\r\n");
        let text = drops::data(pasteboard, PLAIN_TEXT, 100).unwrap();
        assert!(text.starts_with(b"https://x.y/a?b#c"), "{text:?}");
    });
    drag.data.push((PLAIN_TEXT.to_owned(), data(b"a page")));
    written(&drag, |pasteboard| {
        assert_eq!(
            drops::dropped(pasteboard),
            Some(Dropped::Text("a page".to_owned()))
        );
    });
}

#[test]
fn data_is_read_as_it_is_asked_for() {
    static READ: AtomicUsize = AtomicUsize::new(0);
    let late: DragOutData = Arc::new(|| {
        READ.fetch_add(1, Ordering::SeqCst);
        Some(b"\xffhi".to_vec())
    });
    let none: DragOutData = Arc::new(|| None);
    let drag = DragOut {
        data: vec![
            ("Text/Plain".to_owned(), Arc::clone(&late)),
            // The same type again, one of no data, and no type.
            ("text/plain".to_owned(), Arc::clone(&none)),
            ("text/html".to_owned(), none),
            ("no type".to_owned(), late),
        ],
        ..DragOut::default()
    };
    written(&drag, |pasteboard| {
        assert_eq!(drops::held(pasteboard).1[..2], ["text/plain", "text/html"]);
        assert_eq!(READ.load(Ordering::SeqCst), 0);
        // Of no UTF-8 as it reads.
        assert_eq!(
            drops::dropped(pasteboard),
            Some(Dropped::Text("\u{fffd}hi".to_owned()))
        );
        assert_eq!(READ.load(Ordering::SeqCst), 1);
        let html = drops::data(pasteboard, "text/html", 100);
        assert!(html.is_none_or(|html| html.is_empty()));
    });
}

#[test]
fn the_data_is_let_go_as_the_pasteboard_is_done_with_it() {
    let late = data(b"hi");
    let drag = DragOut {
        data: vec![(PLAIN_TEXT.to_owned(), Arc::clone(&late))],
        ..DragOut::default()
    };
    let provider = items(&drag).1.unwrap();
    drop(drag);
    assert_eq!(Arc::strong_count(&late), 2);
    let pasteboard = own_pasteboard();
    provider.pasteboardFinishedWithDataProvider(&pasteboard);
    assert_eq!(Arc::strong_count(&late), 1);
    // SAFETY: as in `written`.
    let () = unsafe { msg_send![&*pasteboard, releaseGlobally] };
}

#[test]
fn a_type_that_no_one_knows_is_dragged_under_its_name() {
    let drag = DragOut {
        data: vec![("application/x-lokyr-test".to_owned(), data(b"own"))],
        ..DragOut::default()
    };
    written(&drag, |pasteboard| {
        assert_eq!(drops::held(pasteboard).1, ["application/x-lokyr-test"]);
        assert_eq!(
            drops::data(pasteboard, "application/x-lokyr-test", 100).as_deref(),
            Some(&b"own"[..])
        );
    });
}

#[test]
fn a_drag_of_nothing_has_no_item() {
    assert!(items(&DragOut::default()).0.is_empty());
    let (none, provider) = items(&DragOut {
        data: vec![(String::new(), data(b"x"))],
        ..DragOut::default()
    });
    assert!(none.is_empty() && provider.is_none());
}

#[test]
fn a_drag_lets_what_it_says_alone_and_ends_as_the_system_tells() {
    let (copy, moved, link) = (
        NSDragOperation::Copy,
        NSDragOperation::Move,
        NSDragOperation::Link,
    );
    assert_eq!(operations(true, false), copy | link);
    assert_eq!(operations(false, true), moved);
    assert_eq!(operations(true, true), copy | link | moved);
    assert_eq!(operations(false, false), NSDragOperation::None);
    assert_eq!(ended(NSDragOperation::None), DragOutEnd::Nothing);
    assert_eq!(ended(copy), DragOutEnd::Copied);
    assert_eq!(ended(link), DragOutEnd::Copied);
    assert_eq!(ended(moved), DragOutEnd::Moved);
    assert_eq!(ended(NSDragOperation::Delete), DragOutEnd::Moved);
    assert_eq!(ended(NSDragOperation::Generic), DragOutEnd::Taken);
}

#[test]
fn a_picture_is_of_the_display_s_scale_beside_the_pointer() {
    let pixels = Pixels {
        width: 40,
        height: 20,
        rgba: vec![128; 40 * 20 * 4],
    };
    let size = image(&pixels, 2.0).unwrap().size();
    assert_eq!((size.width, size.height), (20.0, 10.0));
    let frame = beside(NSPoint::new(100.0, 50.0), size);
    assert_eq!((frame.origin.x, frame.origin.y), (112.0, 45.0));
    // Another picture is in its place, whatever its size.
    let other = beside_as(frame, NSSize::new(8.0, 30.0));
    assert_eq!((other.origin.x, other.origin.y), (112.0, 35.0));
    for (width, height, bytes) in [(0, 20, 0), (40, 0, 0), (40, 20, 40 * 20 * 3)] {
        let wrong = Pixels {
            width,
            height,
            rgba: vec![0; bytes],
        };
        assert!(image(&wrong, 1.0).is_none());
    }
}

#[test]
fn an_icon_stands_for_what_has_no_picture() {
    for drag in [
        DragOut {
            files: vec!["/etc/hosts".into()],
            ..DragOut::default()
        },
        // Of its name alone.
        DragOut {
            files: vec!["/nowhere/photo.png".into()],
            file_may_wait: true,
            ..DragOut::default()
        },
        DragOut {
            files: vec!["/nowhere/photo".into()],
            file_may_wait: true,
            ..DragOut::default()
        },
        DragOut {
            links: vec!["http://x".to_owned()],
            ..DragOut::default()
        },
        DragOut {
            data: vec![("image/png".to_owned(), data(b""))],
            ..DragOut::default()
        },
        DragOut::default(),
    ] {
        let size = icon(&drag).size();
        assert_eq!((size.width, size.height), (ICON, ICON), "{drag:?}");
    }
}
