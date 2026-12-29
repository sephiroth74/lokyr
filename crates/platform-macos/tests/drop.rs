//! A drop on a window's content: the view takes files and text, and a drop
//! of two files, one of a space in its name, then of text, comes to the app
//! as their paths, then as the text; a drop of neither is refused, but where
//! the app takes it, as an image, whose data it reads. Each is told as it
//! comes over the view, of its place and its types, and as it leaves.

#[cfg(target_os = "macos")]
mod common;

#[cfg(target_os = "macos")]
mod probe {
    use std::cell::{Cell, RefCell};
    use std::path::PathBuf;
    use std::rc::Rc;

    use lokyr_platform_core::{
        AppEvent, DragAnswer, Dragged, Dropped, Handler, Platform, Point, Size, WindowAttributes,
        WindowEvent, WindowId,
    };
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, ProtocolObject};
    use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
    use objc2_app_kit::{
        NSApplication, NSDragOperation, NSDraggingDestination, NSDraggingInfo, NSPasteboard,
        NSPasteboardTypeFileURL, NSPasteboardTypePNG, NSPasteboardTypeString, NSPasteboardWriting,
        NSView,
    };
    use objc2_foundation::{NSArray, NSData, NSObject, NSPoint, NSString, NSURL};

    use crate::common;

    pub(crate) struct InfoIvars {
        pasteboard: Retained<NSPasteboard>,
        operations: NSDragOperation,
    }

    define_class!(
        // SAFETY: `NSObject` has no requirement of its subclasses that this
        // one breaks.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[ivars = InfoIvars]
        struct Info;

        // A drag's info of the methods that the view calls, of AppKit's
        // signatures, rather than the protocol's every method.
        impl Info {
            #[unsafe(method_id(draggingPasteboard))]
            fn dragging_pasteboard(&self) -> Retained<NSPasteboard> {
                self.ivars().pasteboard.clone()
            }

            #[unsafe(method(draggingLocation))]
            fn dragging_location(&self) -> NSPoint {
                NSPoint::new(30.0, 50.0)
            }

            #[unsafe(method(draggingSourceOperationMask))]
            fn dragging_source_operation_mask(&self) -> NSDragOperation {
                self.ivars().operations
            }
        }
    );

    /// A drag of what `fill` writes into a pasteboard of its own, whose
    /// source lets `operations`.
    fn info(
        mtm: MainThreadMarker,
        operations: NSDragOperation,
        fill: impl FnOnce(&NSPasteboard),
    ) -> Retained<Info> {
        let pasteboard = NSPasteboard::pasteboardWithUniqueName();
        pasteboard.clearContents();
        fill(&pasteboard);
        let this = Info::alloc(mtm).set_ivars(InfoIvars {
            pasteboard,
            operations,
        });
        // SAFETY: `NSObject`'s `init` has this signature.
        unsafe { msg_send![super(this), init] }
    }

    /// Writes the URLs `urls` to `pasteboard`.
    fn write_urls(pasteboard: &NSPasteboard, urls: Vec<Retained<NSURL>>) {
        let urls: Vec<Retained<ProtocolObject<dyn NSPasteboardWriting>>> = urls
            .into_iter()
            .map(ProtocolObject::from_retained)
            .collect();
        pasteboard.writeObjects(&NSArray::from_retained_slice(&urls));
    }

    define_class!(
        // SAFETY: `NSObject` has no requirement of its subclasses that this
        // one breaks.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[ivars = Cell<Option<Box<dyn FnOnce()>>>]
        struct Later;

        impl Later {
            // SAFETY: a selector of this class's own, of no argument.
            #[unsafe(method(runLater))]
            fn run_later(&self) {
                if let Some(act) = self.ivars().take() {
                    act();
                }
            }
        }
    );

    /// Runs `act` from the run loop, once the application's handler
    /// returned, as AppKit tells of a drag.
    fn later(mtm: MainThreadMarker, act: impl FnOnce() + 'static) {
        let this = Later::alloc(mtm).set_ivars(Cell::new(Some(Box::new(act))));
        // SAFETY: `NSObject`'s `init` has this signature.
        let later: Retained<Later> = unsafe { msg_send![super(this), init] };
        let nothing: Option<&AnyObject> = None;
        // SAFETY: `performSelector:withObject:afterDelay:` takes a selector,
        // an object or nil, and a delay, and returns nothing; the run loop
        // keeps the object until it ran.
        unsafe {
            let () = msg_send![&*later, performSelector: sel!(runLater), withObject: nothing, afterDelay: 0.05];
        }
    }

    /// A drag of the probe: what it is, and what came of it.
    #[derive(Debug, PartialEq)]
    struct Done {
        name: &'static str,
        entered: NSDragOperation,
        updated: NSDragOperation,
        performed: bool,
    }

    #[derive(Debug, Default)]
    struct Seen {
        registered: Vec<String>,
        /// The content's height, the part under the titlebar too.
        height: f64,
        done: Vec<Done>,
        over: Vec<Dragged>,
        left: usize,
        dropped: Vec<Dropped>,
        data: Vec<Option<Vec<u8>>>,
    }

    struct Probe(Rc<RefCell<Seen>>);

    const FILES: [&str; 2] = ["/tmp/a file.txt", "/usr/bin"];
    const IMAGE: &str = "image/png";
    const URLS: &str = "text/uri-list";

    /// The drags of the probe, each over `view` and dropped there, but the
    /// last, which leaves it.
    fn drag_all(mtm: MainThreadMarker, view: &NSView, seen: &Rc<RefCell<Seen>>) {
        let copies = NSDragOperation::Copy;
        let both = NSDragOperation::Copy | NSDragOperation::Move;
        let files = info(mtm, both, |pasteboard| {
            let urls = FILES.map(|path| NSURL::fileURLWithPath(&NSString::from_str(path)));
            write_urls(pasteboard, urls.into());
        });
        let text = info(mtm, NSDragOperation::Generic, |pasteboard| {
            // SAFETY: AppKit's constant of the text's type.
            let kind = unsafe { NSPasteboardTypeString };
            pasteboard.setString_forType(&NSString::from_str("echo hi"), kind);
        });
        let nothing = info(mtm, copies, |_| {});
        let image = info(mtm, copies, |pasteboard| {
            // SAFETY: AppKit's constant of the image's type.
            let kind = unsafe { NSPasteboardTypePNG };
            pasteboard.setData_forType(Some(&NSData::with_bytes(b"png")), kind);
        });
        let link = info(mtm, copies, |pasteboard| {
            let url = NSURL::URLWithString(&NSString::from_str("https://lokyr.dev/"));
            write_urls(pasteboard, url.into_iter().collect());
        });
        let leaves = info(mtm, copies, |_| {});
        // SAFETY: the view is the window's content view, which takes drags,
        // as the backend makes it.
        let destination: &ProtocolObject<dyn NSDraggingDestination> =
            unsafe { &*std::ptr::from_ref::<NSView>(view).cast() };
        let drags = [
            ("files", &files),
            ("text", &text),
            ("nothing", &nothing),
            ("image", &image),
            ("link", &link),
            ("leaves", &leaves),
        ];
        for (name, drag) in drags {
            // SAFETY: an object that answers the methods of the protocol
            // that the view calls.
            let drag: &ProtocolObject<dyn NSDraggingInfo> =
                unsafe { &*std::ptr::from_ref::<Info>(drag).cast() };
            let entered = destination.draggingEntered(drag);
            let updated = destination.draggingUpdated(drag);
            let performed = name != "leaves" && destination.performDragOperation(drag);
            if name == "leaves" {
                destination.draggingExited(Some(drag));
            }
            destination.draggingEnded(drag);
            seen.borrow_mut().done.push(Done {
                name,
                entered,
                updated,
                performed,
            });
        }
    }

    impl Handler for Probe {
        fn started(&mut self, platform: &mut dyn Platform) {
            platform
                .create_window(&WindowAttributes {
                    title: "A drop".to_owned(),
                    size: Size {
                        width: 300.0,
                        height: 200.0,
                    },
                    remember: false,
                    restore: false,
                    restore_size: false,
                    frame: None,
                })
                .expect("the window");
            let mtm = MainThreadMarker::new().expect("the main thread");
            let window = NSApplication::sharedApplication(mtm)
                .windows()
                .firstObject()
                .expect("the window");
            let view: Retained<NSView> = window.contentView().expect("the content view");
            self.0.borrow_mut().height = view.bounds().size.height;
            let registered = view.registeredDraggedTypes();
            self.0.borrow_mut().registered = (0..registered.count())
                .map(|index| registered.objectAtIndex(index).to_string())
                .collect();
            let (seen, waker) = (Rc::clone(&self.0), platform.waker());
            later(mtm, move || {
                drag_all(mtm, &view, &seen);
                common::wake_after(waker, 0);
            });
        }

        fn app_event(&mut self, platform: &mut dyn Platform, event: AppEvent) {
            if event == AppEvent::Wake {
                platform.quit();
            }
        }

        fn window_event(&mut self, platform: &mut dyn Platform, id: WindowId, event: WindowEvent) {
            let mut seen = self.0.borrow_mut();
            match event {
                WindowEvent::DragOver(dragged) => {
                    // The image and the link are the app's to take.
                    let takes = |kind: &String| kind == IMAGE || kind == URLS;
                    if dragged.types.iter().any(takes) {
                        platform.answer_drag(id, DragAnswer::Copy);
                    }
                    seen.over.push(dragged);
                }
                WindowEvent::DragLeft => seen.left += 1,
                WindowEvent::Dropped(dropped) => {
                    seen.dropped.push(dropped);
                    let kinds = [("text/plain", 7), (IMAGE, 3), (IMAGE, 2), (URLS, 100)];
                    let data = kinds.map(|(kind, most)| platform.dragged_data(id, kind, most));
                    seen.data.extend(data);
                }
                _ => {}
            }
        }
    }

    pub fn main() {
        common::deadline("drop", 20);
        let seen = Rc::new(RefCell::new(Seen::default()));
        lokyr_platform_macos::run(Probe(Rc::clone(&seen))).expect("the application runs");
        let seen = seen.borrow();
        // SAFETY: AppKit's constants of the pasteboard's types.
        let kinds = unsafe {
            [
                NSPasteboardTypeFileURL,
                NSPasteboardTypeString,
                NSPasteboardTypePNG,
            ]
        };
        for kind in kinds {
            assert!(seen.registered.contains(&kind.to_string()), "{seen:?}");
        }
        let (none, copy) = (NSDragOperation::None, NSDragOperation::Copy);
        let done = |name, operation, performed| Done {
            name,
            entered: operation,
            updated: operation,
            performed,
        };
        // Each of an operation that its source lets.
        assert_eq!(
            seen.done,
            [
                done("files", copy, true),
                done("text", NSDragOperation::Generic, true),
                done("nothing", none, false),
                done("image", copy, true),
                done("link", copy, true),
                done("leaves", none, false),
            ],
            "{seen:?}"
        );
        // Each is told as it comes, as it moves and as it is dropped, at
        // its place from the content's top left corner.
        assert_eq!(seen.over.len(), 3 * 5 + 2, "{seen:?}");
        let at = Point {
            x: 30.0,
            y: seen.height - 50.0,
        };
        assert!(seen.over.iter().all(|over| over.position == at), "{seen:?}");
        let told = |index: usize| {
            let over: &Dragged = &seen.over[3 * index];
            (over.files, &over.types[..], over.copies, over.moves)
        };
        assert_eq!(told(0), (true, &[][..], true, true), "{seen:?}");
        let text = ["text/plain".to_owned()];
        assert_eq!(told(1), (false, &text[..], true, true), "{seen:?}");
        assert_eq!(told(2), (false, &[][..], true, false), "{seen:?}");
        let image = &seen.over[9].types;
        assert_eq!(image.first().map(String::as_str), Some(IMAGE), "{seen:?}");
        let link = &seen.over[12];
        assert!(!link.files && link.types.iter().any(|kind| kind == URLS));
        // Those that no drop took leave, once each.
        assert_eq!(seen.left, 2, "{seen:?}");
        let paths = FILES.iter().map(PathBuf::from).collect();
        assert_eq!(
            seen.dropped[..3],
            [
                Dropped::Files(paths),
                Dropped::Text("echo hi".to_owned()),
                Dropped::Other
            ],
            "{seen:?}"
        );
        // The data of the types that each holds, within the bytes asked.
        let data: Vec<_> = seen.data.iter().map(Option::as_deref).collect();
        assert_eq!(data[4..8], [Some(&b"echo hi"[..]), None, None, None]);
        assert_eq!(data[8..12], [None, Some(&b"png"[..]), None, None]);
        assert_eq!(data[15], Some(&b"https://lokyr.dev/\r\n"[..]));
        println!("drop: ok");
    }
}

fn main() {
    #[cfg(target_os = "macos")]
    probe::main();
}
