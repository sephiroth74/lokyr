//! Quick Look's panel over a window: it shows a file with the keyboard, at
//! once, over the window that asked; it shows another in its place, a
//! source file through a copy of its text that goes as the panel closes; it
//! closes on Command-Y, on Escape, and as the window that asked closes;
//! the app learns of each closing once the window has the keyboard back,
//! and of another window that takes the keyboard from the one that asked;
//! and a copy goes too as the application ends under the panel.

#[cfg(target_os = "macos")]
mod common;

#[cfg(target_os = "macos")]
mod probe {
    use std::cell::RefCell;
    use std::path::PathBuf;
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use lokyr_platform_core::{
        AppEvent, Handler, Platform, Size, Target, TargetKind, WindowAttributes, WindowEvent,
        WindowId,
    };
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2::{MainThreadMarker, msg_send};
    use objc2_app_kit::{NSApplication, NSEvent, NSEventModifierFlags, NSEventType, NSWindow};
    use objc2_foundation::{NSObjectProtocol, NSPoint, NSString, NSURL};

    use crate::common;

    /// What the panel was, at a step.
    #[derive(Debug, Clone, PartialEq)]
    struct Panel {
        visible: bool,
        key: bool,
        /// Whether it is over the window that asked.
        over: bool,
        /// The name of the file that it shows.
        shows: Option<String>,
        /// Whether that file is there.
        there: bool,
    }

    #[derive(Debug, Default)]
    struct Seen {
        /// The panel at each step.
        panels: Vec<Option<Panel>>,
        /// How long each showing held the app.
        held: Vec<Duration>,
        /// The window with the keyboard as the app learns of each closing.
        closed: Vec<Option<WindowId>>,
        /// The copies that the panel showed of source files.
        copies: Vec<PathBuf>,
        /// The window with the keyboard as the app learns that the one that
        /// asked lost it to another.
        left: Vec<Option<WindowId>>,
        /// The other window.
        other: Option<WindowId>,
    }

    struct Probe {
        seen: Rc<RefCell<Seen>>,
        folder: PathBuf,
        window: Option<WindowId>,
        /// The next step, once the app is woken or the panel closed.
        step: usize,
        started: bool,
        /// Whether the window takes the keyboard back from the panel, before
        /// another window takes it.
        back: bool,
    }

    /// The application's panel, if it has one.
    fn panel() -> Option<Retained<NSWindow>> {
        let mtm = MainThreadMarker::new().expect("the main thread");
        let class = AnyClass::get(c"QLPreviewPanel")?;
        let windows = NSApplication::sharedApplication(mtm).windows();
        (0..windows.count())
            .map(|index| windows.objectAtIndex(index))
            .find(|window| window.isKindOfClass(class))
    }

    fn look() -> Option<Panel> {
        let panel = panel()?;
        let mtm = MainThreadMarker::new().expect("the main thread");
        let windows = NSApplication::sharedApplication(mtm).windows();
        let highest = (0..windows.count())
            .map(|index| windows.objectAtIndex(index))
            .filter(|window| window.isVisible() && **window != *panel)
            .map(|window| window.level())
            .max();
        // SAFETY: the panel's property, an item as the app gives it.
        let item: Option<Retained<AnyObject>> = unsafe { msg_send![&*panel, currentPreviewItem] };
        let shows: Option<Retained<NSURL>> =
            // SAFETY: the property that every item has.
            item.and_then(|item| unsafe { msg_send![&*item, previewItemURL] });
        let path = shows
            .and_then(|url| url.path())
            .map(|path| PathBuf::from(path.to_string()));
        Some(Panel {
            visible: panel.isVisible(),
            key: panel.isKeyWindow(),
            over: highest.is_some_and(|highest| panel.level() > highest),
            there: path.as_ref().is_some_and(|path| path.exists()),
            shows: path
                .as_ref()
                .and_then(|path| path.file_name())
                .map(|name| name.display().to_string()),
        })
    }

    /// Presses a key in the panel, as the system hands it to the app, or
    /// holds it, where `held`.
    fn press(text: &str, code: u16, flags: NSEventModifierFlags, held: bool) {
        let mtm = MainThreadMarker::new().expect("the main thread");
        let panel = panel().expect("the panel");
        let text = NSString::from_str(text);
        for kind in [NSEventType::KeyDown, NSEventType::KeyUp] {
            let event = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
                kind,
                NSPoint::ZERO,
                flags,
                0.0,
                panel.windowNumber(),
                None,
                &text,
                &text,
                held && kind == NSEventType::KeyDown,
                code,
            )
            .expect("a key's event");
            NSApplication::sharedApplication(mtm).sendEvent(&event);
        }
    }

    impl Probe {
        fn open(&mut self, platform: &mut dyn Platform) {
            self.window = Some(Self::made(platform));
        }

        fn made(platform: &mut dyn Platform) -> WindowId {
            platform
                .create_window(&WindowAttributes {
                    title: "Quick Look".to_owned(),
                    size: Size {
                        width: 300.0,
                        height: 200.0,
                    },
                    remember: false,
                    restore: false,
                    restore_size: false,
                    frame: None,
                })
                .expect("the window opens")
        }

        fn show(&self, platform: &mut dyn Platform, name: &str) {
            let target = Target {
                kind: TargetKind::File,
                location: self.folder.join(name).display().to_string(),
            };
            let text = platform.preview_texts()(&target);
            if let Some(text) = &text {
                self.seen.borrow_mut().copies.push(text.path().to_owned());
            }
            let from = Instant::now();
            platform
                .quick_look(self.window.expect("the window"), &target, text)
                .expect("the preview shows");
            self.seen.borrow_mut().held.push(from.elapsed());
            common::wake_after(platform.waker(), 500);
        }

        /// The window takes the keyboard back from the panel, which takes it
        /// again until its own opening is over; once the window keeps it,
        /// another window takes it from there.
        fn take_back(&mut self, platform: &mut dyn Platform) {
            if platform.focused_window() == self.window {
                self.back = false;
                let other = Self::made(platform);
                self.seen.borrow_mut().other = Some(other);
                platform.focus_window(other);
            } else {
                platform.focus_window(self.window.expect("the window"));
                common::wake_after(platform.waker(), 300);
            }
        }

        /// The next step: each ends in a wake or in a closing of the panel.
        fn go_on(&mut self, platform: &mut dyn Platform) {
            if self.back {
                self.take_back(platform);
                return;
            }
            self.seen.borrow_mut().panels.push(look());
            self.step += 1;
            let none = NSEventModifierFlags(0);
            match self.step {
                1 => {
                    // The key that opened it, held, closes nothing; the
                    // press after does, of a layout of other letters.
                    press("y", 16, NSEventModifierFlags::Command, true);
                    let panel = look().expect("the panel");
                    assert!(panel.visible && panel.key, "{panel:?}");
                    press("\u{43d}", 16, NSEventModifierFlags::Command, false);
                }
                2 => self.show(platform, "two.txt"),
                // Another in its place, of no closing.
                3 => self.show(platform, "three.rs"),
                4 => press("\u{1b}", 53, none, false),
                5 => self.show(platform, "one.txt"),
                // Under the panel.
                6 => {
                    self.back = true;
                    self.take_back(platform);
                }
                7 => platform.close_window(self.window.expect("the window")),
                8 => {
                    self.open(platform);
                    self.show(platform, "three.rs");
                }
                // Under the panel.
                _ => platform.quit(),
            }
        }
    }

    impl Handler for Probe {
        fn started(&mut self, platform: &mut dyn Platform) {
            self.open(platform);
            platform.focus_window(self.window.expect("the window"));
        }

        fn app_event(&mut self, platform: &mut dyn Platform, event: AppEvent) {
            match event {
                AppEvent::Wake => self.go_on(platform),
                AppEvent::QuickLookClosed => {
                    let focused = platform.focused_window();
                    self.seen.borrow_mut().closed.push(focused);
                    self.go_on(platform);
                }
                AppEvent::QuickLookLeft => {
                    let focused = platform.focused_window();
                    self.seen.borrow_mut().left.push(focused);
                    self.go_on(platform);
                }
                _ => {}
            }
        }

        fn window_event(&mut self, platform: &mut dyn Platform, _: WindowId, event: WindowEvent) {
            if event == WindowEvent::Focused(true) && !self.started {
                self.started = true;
                self.show(platform, "one.txt");
            }
        }
    }

    pub fn main() {
        common::deadline("quick_look", 20);
        let folder =
            std::env::temp_dir().join(format!("lokyr-quick-look-test-{}", { std::process::id() }));
        std::fs::create_dir_all(&folder).expect("a folder");
        for name in ["one.txt", "two.txt", "three.rs"] {
            std::fs::write(folder.join(name), name).expect("a file");
        }
        let seen = Rc::new(RefCell::new(Seen::default()));
        let probe = Probe {
            seen: Rc::clone(&seen),
            folder: folder.clone(),
            window: None,
            step: 0,
            started: false,
            back: false,
        };
        lokyr_platform_macos::run(probe).expect("the application runs");
        std::fs::remove_dir_all(&folder).expect("the folder goes");
        let seen = seen.borrow();
        let shown = |name: &str| {
            Some(Panel {
                visible: true,
                key: true,
                over: true,
                shows: Some(name.to_owned()),
                there: true,
            })
        };
        let [one, first, two, three, second, again, beside, last, under] = &seen.panels[..] else {
            panic!("nine steps: {seen:#?}");
        };
        // The panel stays as the keyboard goes elsewhere, once.
        assert!(
            beside
                .as_ref()
                .is_some_and(|panel| panel.visible && !panel.key),
            "{seen:#?}"
        );
        assert_eq!(seen.left, [seen.other], "{seen:#?}");
        assert_eq!(
            [one, two, three, again, under],
            [
                &shown("one.txt"),
                &shown("two.txt"),
                &shown("three.rs.txt"),
                &shown("one.txt"),
                &shown("three.rs.txt"),
            ],
            "{seen:#?}"
        );
        for closed in [first, second, last] {
            assert!(
                closed
                    .as_ref()
                    .is_none_or(|panel| !panel.visible && !panel.key),
                "{seen:#?}"
            );
        }
        assert_eq!(seen.copies.len(), 2, "{seen:#?}");
        for copy in &seen.copies {
            assert!(
                copy.ends_with("three.rs.txt") && !copy.exists(),
                "{seen:#?}"
            );
        }
        // The window had the keyboard back, but as it closed, the other
        // one with it.
        let [y, escape, gone] = seen.closed[..] else {
            panic!("three closings: {seen:#?}");
        };
        assert!(
            y.is_some() && y == escape && gone == seen.other,
            "{seen:#?}"
        );
        println!("quick_look: ok, the app held for {:?}", seen.held);
    }
}

fn main() {
    #[cfg(target_os = "macos")]
    probe::main();
}
