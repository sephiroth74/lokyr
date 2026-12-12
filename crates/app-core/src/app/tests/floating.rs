//! A tab's floating panes from the menus and the mouse: a new one, shown
//! and hidden; moved by its header and resized by its corner; floated from
//! the splits and moved back into them from the context menu.

use std::cell::RefCell;
use std::rc::Rc;

use lokyr_kernel::workspace::FloatingFrame;

use super::*;

pub(super) fn command(fake: &mut Fake, app: &mut App, name: &str) {
    fake.send_app(app, AppEvent::Command(name.to_owned()));
}

/// The frame of the floating pane `pane` of `app`.
fn frame_of(app: &App, pane: PaneId) -> FloatingFrame {
    let tab = app.workspace.tab_of(pane).unwrap();
    app.workspace
        .tab(tab)
        .unwrap()
        .floating()
        .iter()
        .find(|floating| floating.pane == pane)
        .unwrap()
        .frame
}

/// A press at `from`, a move to `to`, and a release there, in points.
fn drag(fake: &mut Fake, app: &mut App, window: WindowId, from: Point, to: Point) {
    fake.send(app, window, click(true, from, Modifiers::NONE, 1));
    fake.send(app, window, moved(to, Modifiers::NONE));
    fake.send(app, window, click(false, to, Modifiers::NONE, 1));
}

#[test]
fn a_floating_pane_opens_shows_and_hides_moves_resizes_and_goes_into_the_splits() {
    let (mut fake, mut app, window) = started_running(idle());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let shown = app.windows[&window].window;
    let tab = app.workspace.window(shown).unwrap().active_tab();
    let first = app.focused(window).unwrap();
    // A new one, over the tab, with the keyboard.
    command(&mut fake, &mut app, NEW_FLOATING);
    let floating = app.focused(window).unwrap();
    assert_ne!(floating, first);
    assert!(app.workspace.tab(tab).unwrap().is_floating(floating));
    fake.send(&mut app, window, WindowEvent::Frame);
    // Hidden, the layout's pane takes the keyboard back; shown, the
    // floating one again.
    command(&mut fake, &mut app, TOGGLE_FLOATING);
    assert!(!app.workspace.tab(tab).unwrap().floating_shown());
    assert_eq!(app.focused(window), Some(first));
    command(&mut fake, &mut app, TOGGLE_FLOATING);
    assert_eq!(app.focused(window), Some(floating));
    fake.send(&mut app, window, WindowEvent::Frame);
    // Its header dragged moves it by the pointer's way, a share of the
    // tab's room.
    let scale = fake.window(window).unwrap().size.scale;
    let (_, room) = app.windows[&window].floating_rooms[0];
    let content = app.windows[&window].panes_room.unwrap();
    let points = |pixels: i32| f64::from(pixels) / scale;
    let header = Point {
        x: points(room.header.x) + f64::from(room.header.width) / scale / 2.0,
        y: points(room.header.y) + f64::from(room.header.height) / scale / 2.0,
    };
    let before = frame_of(&app, floating);
    let by = 20.0;
    drag(
        &mut fake,
        &mut app,
        window,
        header,
        Point {
            x: header.x + by,
            y: header.y + by,
        },
    );
    let after = frame_of(&app, floating);
    let across = by / (f64::from(content.width) / scale);
    assert!(
        (after.x() - before.x() - across).abs() < 0.002,
        "{before:?} {after:?}"
    );
    assert!((after.width() - before.width()).abs() < 0.001);
    fake.send(&mut app, window, WindowEvent::Frame);
    // Its bottom right corner dragged resizes it, its corner staying.
    let (_, room) = app.windows[&window].floating_rooms[0];
    let corner = Point {
        x: points(room.outer.x) + f64::from(room.outer.width) / scale - 1.0,
        y: points(room.outer.y) + f64::from(room.outer.height) / scale - 1.0,
    };
    drag(
        &mut fake,
        &mut app,
        window,
        corner,
        Point {
            x: corner.x - by,
            y: corner.y - by,
        },
    );
    let resized = frame_of(&app, floating);
    assert!((resized.x() - after.x()).abs() < 0.001);
    assert!(resized.width() < after.width() && resized.height() < after.height());
    // From its context menu, into the splits; and back out of them.
    command(&mut fake, &mut app, DOCK_PANE);
    let held = app.workspace.tab(tab).unwrap();
    assert!(held.floating().is_empty());
    assert_eq!(held.layout().panes(), [first, floating]);
    command(&mut fake, &mut app, FLOAT_PANE);
    let held = app.workspace.tab(tab).unwrap();
    assert!(held.is_floating(floating));
    assert_eq!(held.layout().panes(), [first]);
}

#[test]
fn a_floating_pane_s_context_menu_moves_it_into_the_splits_and_a_split_one_floats() {
    let (mut fake, mut app, window) = started_with(reader(""));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let open = |fake: &mut Fake, app: &mut App, at: Point| {
        let menus = fake.context_menus().len();
        right_click(fake, app, window, at, Modifiers::NONE);
        run_until(fake, app, |fake, _| fake.context_menus().len() > menus);
        context_menu(fake, window).1
    };
    // A tab of one pane: neither.
    let items = open(&mut fake, &mut app, Point { x: 10.0, y: 10.0 });
    assert!(
        !items
            .iter()
            .any(|item| item.contains("Float") || item.contains("Splits")),
        "{items:?}"
    );
    // Over a floating pane: Move Pane into Splits.
    command(&mut fake, &mut app, NEW_FLOATING);
    fake.send(&mut app, window, WindowEvent::Frame);
    let scale = fake.window(window).unwrap().size.scale;
    let (_, room) = app.windows[&window].floating_rooms[0];
    let inside = Point {
        x: (f64::from(room.grid.x) + f64::from(room.grid.width) / 2.0) / scale,
        y: (f64::from(room.grid.y) + f64::from(room.grid.height) / 2.0) / scale,
    };
    let items = open(&mut fake, &mut app, inside);
    assert!(
        items.contains(&"Move Pane into Splits".to_owned()),
        "{items:?}"
    );
    // Moved, the split pane floats.
    command(&mut fake, &mut app, DOCK_PANE);
    fake.send(&mut app, window, WindowEvent::Frame);
    let items = open(&mut fake, &mut app, Point { x: 10.0, y: 10.0 });
    assert!(items.contains(&"Float Pane".to_owned()), "{items:?}");
    // Over a popup, which stays over its tab: neither.
    app.popup_shell = Some(std::path::PathBuf::from("/bin/sh"));
    app.run(&mut fake, POPUP, popup_of("sleep 30", &[]));
    fake.send(&mut app, window, WindowEvent::Frame);
    let (_, room) = *app.windows[&window].floating_rooms.last().unwrap();
    let inside = Point {
        x: (f64::from(room.grid.x) + f64::from(room.grid.width) / 2.0) / scale,
        y: (f64::from(room.grid.y) + f64::from(room.grid.height) / 2.0) / scale,
    };
    let items = open(&mut fake, &mut app, inside);
    assert!(
        !items
            .iter()
            .any(|item| item.contains("Float") || item.contains("Splits")),
        "{items:?}"
    );
}

/// The arguments of a popup of `command`, and of `more`.
pub(super) fn popup_of(command: &str, more: &[(&str, Value)]) -> Args {
    let mut args = Args::new();
    args.insert("command".to_owned(), Value::String(command.to_owned()));
    for (name, value) in more {
        args.insert((*name).to_owned(), value.clone());
    }
    args
}

/// The text of the row numbered `row` of `pane`'s screen, empty of a row
/// that shows none.
pub(super) fn pane_row(app: &App, pane: PaneId, row: i64) -> String {
    let pane = app.workspace.pane(pane).unwrap();
    pane.line_text(row, 0)
        .map_or_else(String::new, |(text, _)| text.trim_end().to_owned())
}

/// The text of the rows of `pane`'s screen that show some.
pub(super) fn pane_rows(app: &App, pane: PaneId) -> Vec<String> {
    let pane = app.workspace.pane(pane).unwrap();
    (0..8)
        .filter_map(|row| {
            pane.line_text(row, 0)
                .map(|(text, _)| text.trim_end().to_owned())
        })
        .filter(|text| !text.is_empty())
        .collect()
}

/// Runs `app` for `time`, its wakes, timers and frames.
fn run_for(fake: &mut Fake, app: &mut App, time: Duration) {
    let until = Instant::now() + time;
    run_until(fake, app, |_, _| Instant::now() >= until);
}

#[test]
fn a_floating_pane_or_a_popup_with_the_keyboard_leaves_the_window_its_split_panes_title() {
    // The split pane titled, of `cat` in /usr.
    let mut fake = Fake::default();
    let mut app = app(
        unpadded(),
        shell(
            "cd /usr; stty raw -echo; printf '\\033]2;split\\007'; echo ready; sleep 0.1; exec cat",
        ),
    );
    app.title_look = Some(TITLE_LOOK);
    app.popup_shell = Some(std::path::PathBuf::from("/bin/sh"));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let title = |fake: &Fake| fake.window(window).unwrap().title.clone();
    let of_split = "split — cat — 200×62";
    run_until(&mut fake, &mut app, |fake, _| title(fake) == of_split);
    let shown = app.windows[&window].window;
    let tab = app.workspace.window(shown).unwrap().active_tab();
    let label = |app: &App| app.workspace.tab(tab).unwrap().label().to_owned();
    assert_eq!(label(&app), "split");
    let split = app.focused(window).unwrap();
    // A floating pane with the keyboard, whose program titles it, as a
    // clock's: its header's, the window and the tab keeping the split
    // pane's title, folder, program and size.
    command(&mut fake, &mut app, NEW_FLOATING);
    let floating = app.focused(window).unwrap();
    assert_ne!(floating, split);
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, floating)
            .iter()
            .any(|row| row.contains("ready"))
    });
    app.pane(window).text("\u{1b}]2;clock\u{7}clock-ready");
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, floating)
            .iter()
            .any(|row| row.contains("clock-ready"))
    });
    run_for(&mut fake, &mut app, Duration::from_millis(300));
    assert_eq!(title(&fake), of_split);
    assert_eq!(label(&app), "split");
    // A popup too, of a program that prints every 0.1 s.
    app.run(
        &mut fake,
        POPUP,
        popup_of(
            r"printf '\033]2;popup\007'; echo popup-ready; while sleep 0.1; do date +%T; done",
            &[],
        ),
    );
    let popup = app.focused(window).unwrap();
    assert!(app.workspace.is_popup(popup));
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, popup)
            .iter()
            .any(|row| row.contains("popup-ready"))
    });
    run_for(&mut fake, &mut app, Duration::from_millis(500));
    assert_eq!(title(&fake), of_split);
    assert_eq!(label(&app), "split");
    // The split pane's own title, under them, the window's.
    app.workspace
        .pane(split)
        .unwrap()
        .text("\u{1b}]2;renamed\u{7}");
    run_until(&mut fake, &mut app, |fake, _| {
        title(fake) == "renamed — cat — 200×62"
    });
    assert_eq!(label(&app), "renamed");
    assert_eq!(app.focused(window), Some(popup));
}

#[test]
fn a_popup_closes_as_its_command_ends_or_is_interrupted_and_a_failed_one_waits_for_a_key() {
    let (mut fake, mut app, window) = started_running(idle());
    app.popup_shell = Some(std::path::PathBuf::from("/bin/sh"));
    let shown = app.windows[&window].window;
    let tab = app.workspace.window(shown).unwrap().active_tab();
    let first = app.focused(window).unwrap();
    // In the room's middle, of the shares that a popup takes, with the
    // keyboard; Escape goes to its program, which it leaves open.
    app.run(&mut fake, POPUP, popup_of("read line", &[]));
    let popup = app.focused(window).unwrap();
    assert_ne!(popup, first);
    assert!(app.workspace.is_popup(popup));
    assert_eq!(
        frame_of(&app, popup),
        FloatingFrame::centered(0.8, 0.7),
        "{:?}",
        app.workspace.tab(tab).unwrap().floating()
    );
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::Escape, "\u{1b}", Modifiers::NONE, true),
    );
    assert_eq!(app.focused(window), Some(popup));
    // Its command's end of 0, as Return ends the read, closes it, the
    // layout's pane taking the keyboard back.
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::Enter, "\r", Modifiers::NONE, true),
    );
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(popup).is_none()
    });
    assert_eq!(app.focused(window), Some(first));
    // An interrupt closes it too, the signal's or the status of a program
    // that takes it, as fzf's of Escape.
    for command in ["kill -INT $$", "exit 130"] {
        app.run(&mut fake, POPUP, popup_of(command, &[]));
        let interrupted = app.focused(window).unwrap();
        assert_ne!(interrupted, first);
        run_until(&mut fake, &mut app, |_, app| {
            app.workspace.pane(interrupted).is_none()
        });
    }
    // A failed one, in its folder and of its shares, keeps its screen and
    // the line of its status until a key closes it, whatever
    // `close-on-exit` says.
    app.config.window.close_on_exit = CloseOnExit::Always;
    let folder = real_directory("popup-folder");
    app.run(
        &mut fake,
        POPUP,
        popup_of(
            "pwd; exit 3",
            &[
                (
                    "folder",
                    Value::String(folder.to_string_lossy().into_owned()),
                ),
                ("width", Value::Number(0.5)),
                ("height", Value::Integer(1)),
            ],
        ),
    );
    let failed = app.focused(window).unwrap();
    assert_eq!(frame_of(&app, failed), FloatingFrame::centered(0.5, 1.0));
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(failed).is_some_and(Pane::is_kept)
    });
    let rows = pane_rows(&app, failed);
    assert_eq!(rows[0], folder.to_string_lossy(), "{rows:?}");
    assert!(rows.iter().any(|row| row.contains("code 3")), "{rows:?}");
    fake.send(&mut app, window, key());
    assert!(app.workspace.pane(failed).is_none());
    assert_eq!(app.focused(window), Some(first));
    assert_eq!(fake.windows().count(), 1);
    // Of no command, or of a blank one, none opens.
    app.run(&mut fake, POPUP, Args::new());
    app.run(&mut fake, POPUP, popup_of("  ", &[]));
    assert!(app.workspace.tab(tab).unwrap().floating().is_empty());
    assert_eq!(app.focused(window), Some(first));
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_popup_shows_of_its_own_and_leaves_the_hidden_floating_panes_hidden() {
    let (mut fake, mut app, window) = started_running(idle());
    app.popup_shell = Some(std::path::PathBuf::from("/bin/sh"));
    let shown = app.windows[&window].window;
    let tab = app.workspace.window(shown).unwrap().active_tab();
    let first = app.focused(window).unwrap();
    let rooms = |app: &App| -> Vec<PaneId> {
        app.windows[&window]
            .floating_rooms
            .iter()
            .map(|&(pane, _)| pane)
            .collect()
    };
    // A floating pane, hidden.
    command(&mut fake, &mut app, NEW_FLOATING);
    let floating = app.focused(window).unwrap();
    command(&mut fake, &mut app, TOGGLE_FLOATING);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(rooms(&app).is_empty());
    // A popup shows alone, the floating pane hidden still.
    app.run(&mut fake, POPUP, popup_of("read line", &[]));
    let popup = app.focused(window).unwrap();
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(!app.workspace.tab(tab).unwrap().floating_shown());
    assert_eq!(rooms(&app), [popup]);
    // The others show and hide under it, which keeps the keyboard.
    command(&mut fake, &mut app, TOGGLE_FLOATING);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(rooms(&app), [floating, popup]);
    assert_eq!(app.focused(window), Some(popup));
    command(&mut fake, &mut app, TOGGLE_FLOATING);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(rooms(&app), [popup]);
    assert_eq!(app.focused(window), Some(popup));
    // Its end leaves them hidden, the keyboard to the layout's pane.
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::Enter, "\r", Modifiers::NONE, true),
    );
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(popup).is_none()
    });
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(rooms(&app).is_empty());
    assert!(!app.workspace.tab(tab).unwrap().floating_shown());
    assert_eq!(app.focused(window), Some(first));
}

#[test]
fn a_floating_pane_s_close_button_shows_its_hover_and_its_press_and_closes_it_of_a_click() {
    let (mut fake, mut app, window) = super::scrollbars::drawn(Config::default(), idle());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let first = app.focused(window).unwrap();
    command(&mut fake, &mut app, NEW_FLOATING);
    let floating = app.focused(window).unwrap();
    fake.send(&mut app, window, WindowEvent::Frame);
    let scale = fake.window(window).unwrap().size.scale;
    let (_, room) = app.windows[&window].floating_rooms[0];
    let middle = |rect: lokyr_render_core::Rect| Point {
        x: (f64::from(rect.x) + f64::from(rect.width) / 2.0) / scale,
        y: (f64::from(rect.y) + f64::from(rect.height) / 2.0) / scale,
    };
    let close = middle(room.close);
    // Its hover under the pointer, none past it or out of the window.
    fake.send(&mut app, window, moved(close, Modifiers::NONE));
    assert_eq!(app.windows[&window].floating_close_hover, Some(floating));
    fake.send(&mut app, window, moved(middle(room.grid), Modifiers::NONE));
    assert_eq!(app.windows[&window].floating_close_hover, None);
    fake.send(&mut app, window, moved(close, Modifiers::NONE));
    fake.send(&mut app, window, WindowEvent::MouseExited);
    assert_eq!(app.windows[&window].floating_close_hover, None);
    // The moves come to the app over the button, as nothing else there
    // asks for them, and the pointer is the hand.
    fake.send(&mut app, window, moved(close, Modifiers::NONE));
    fake.send(&mut app, window, WindowEvent::Frame);
    let shown = fake.window(window).unwrap();
    let over = |origin: Point, size: Size| {
        (origin.x..origin.x + size.width).contains(&close.x)
            && (origin.y..origin.y + size.height).contains(&close.y)
    };
    assert!(
        shown
            .move_areas
            .iter()
            .any(|area| over(area.origin, area.size)
                && area.size.width == f64::from(room.close.width) / scale),
        "{:?}",
        shown.move_areas
    );
    let pointer = shown
        .pointer_areas
        .iter()
        .find(|area| over(area.origin, area.size))
        .map(|area| area.shape);
    assert_eq!(pointer, Some(PointerShape::PointingHand));
    // The button's background in the window's last frame, if it has one.
    let under = |app: &App| {
        let shown = app.windows[&window].shown.as_ref()?;
        shown.items.iter().find_map(|item| match item {
            Item::Shapes(shapes) => shapes
                .iter()
                .find(|shape| shape.rect == room.close)
                .map(|shape| shape.fill),
            _ => None,
        })
    };
    let hover = under(&app).expect("the hover's background");
    // A press on it shows it pressed, of another background, and closes
    // nothing yet, nor starts a move.
    fake.send(&mut app, window, click(true, close, Modifiers::NONE, 1));
    assert!(app.workspace.pane(floating).is_some());
    assert!(app.windows[&window].floating_drag.is_none());
    assert_eq!(app.windows[&window].floating_close_press, Some(floating));
    assert_eq!(
        fake.window(window).unwrap().held_pointer,
        Some(PointerShape::PointingHand)
    );
    fake.send(&mut app, window, WindowEvent::Frame);
    let pressed = under(&app).expect("the press's background");
    assert_ne!(pressed, hover);
    // Moved off it, the button's held still, it shows at rest, and
    // pressed again as the pointer comes back.
    let inside = middle(room.grid);
    fake.send(&mut app, window, moved(inside, Modifiers::NONE));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(under(&app), None);
    fake.send(&mut app, window, moved(close, Modifiers::NONE));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(under(&app), Some(pressed));
    // Released off it, the pane stays.
    fake.send(&mut app, window, moved(inside, Modifiers::NONE));
    fake.send(&mut app, window, click(false, inside, Modifiers::NONE, 1));
    assert!(app.workspace.pane(floating).is_some());
    assert_eq!(app.windows[&window].floating_close_press, None);
    assert_eq!(fake.window(window).unwrap().held_pointer, None);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(under(&app), None);
    // A click on it, its press and its release there, closes the pane, of
    // a shell alone, at once.
    fake.send(&mut app, window, click(true, close, Modifiers::NONE, 1));
    fake.send(&mut app, window, click(false, close, Modifiers::NONE, 1));
    assert!(app.workspace.pane(floating).is_none());
    assert!(app.windows[&window].floating_drag.is_none());
    assert_eq!(app.windows[&window].floating_close_press, None);
    assert_eq!(app.focused(window), Some(first));
}

/// A plugin whose `popper.open` opens a popup of the command that the test
/// gives, and whose `popper.run` runs the app's `pane.popup` of it, which
/// records the events that it hears.
struct Popper {
    command: Rc<RefCell<String>>,
    heard: Rc<RefCell<Vec<lokyr_kernel::plugins::Event>>>,
}

const POPPER: &str = concat!(
    "[plugin]\nname = \"lokyr/popper\"\nkind = \"builtin\"\nlicense = \"MIT\"\n",
    "[capabilities]\nworkspace-write = true\npty-write = true\n",
    "[uses]\ncommands = [\"pane.popup\"]\n",
);

impl lokyr_kernel::plugins::Plugin for Popper {
    fn activate(&mut self, cx: &mut lokyr_kernel::plugins::Cx<'_>) -> Result<(), Error> {
        for (name, title) in [("popper.open", "Open"), ("popper.run", "Run")] {
            cx.register_command(lokyr_kernel::commands::Command {
                name: name.to_owned(),
                title: title.to_owned(),
                category: lokyr_kernel::commands::Category::View,
                capabilities: Vec::new(),
                params: Vec::new(),
                when: None,
            })?;
        }
        Ok(())
    }

    fn on_command(
        &mut self,
        cx: &mut lokyr_kernel::plugins::Cx<'_>,
        name: &str,
        _: Args,
    ) -> Result<(), Error> {
        let command = self.command.borrow().clone();
        if name == "popper.run" {
            return cx.run_command("pane.popup", popup_of(&command, &[]));
        }
        cx.open_popup(None, &command, None, None, None).map(|_| ())
    }

    fn on_event(
        &mut self,
        _: &mut lokyr_kernel::plugins::Cx<'_>,
        events: &[lokyr_kernel::plugins::Event],
    ) -> Result<(), Error> {
        self.heard.borrow_mut().extend(events.iter().cloned());
        Ok(())
    }
}

#[test]
fn a_plugin_s_popup_tells_it_its_command_s_status_as_it_closes() {
    let asked = Rc::new(RefCell::new(String::new()));
    let heard = Rc::new(RefCell::new(Vec::new()));
    let mut fake = Fake::default();
    let mut app = App::new(None, unpadded(), None)
        .with_program(idle())
        .with_builtin(
            POPPER,
            Box::new(Popper {
                command: Rc::clone(&asked),
                heard: Rc::clone(&heard),
            }),
        );
    app.popup_shell = Some(std::path::PathBuf::from("/bin/sh"));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let first = app.focused(window).unwrap();
    // A failed command's popup waits for a key, then tells its status.
    "exit 3".clone_into(&mut asked.borrow_mut());
    command(&mut fake, &mut app, "popper.open");
    let failed = app.focused(window).unwrap();
    assert_ne!(failed, first);
    assert!(app.workspace.is_popup(failed));
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(failed).is_some_and(Pane::is_kept)
    });
    assert!(heard.borrow().is_empty());
    fake.send(&mut app, window, key());
    run_until(&mut fake, &mut app, |_, _| !heard.borrow().is_empty());
    assert_eq!(
        *heard.borrow(),
        [lokyr_kernel::plugins::Event::PopupClosed {
            pane: failed.into(),
            status: Some(3)
        }]
    );
    // One of 0 closes of its own, and tells it.
    heard.borrow_mut().clear();
    "true".clone_into(&mut asked.borrow_mut());
    command(&mut fake, &mut app, "popper.open");
    let clean = app.focused(window).unwrap();
    run_until(&mut fake, &mut app, |_, _| !heard.borrow().is_empty());
    assert_eq!(
        *heard.borrow(),
        [lokyr_kernel::plugins::Event::PopupClosed {
            pane: clean.into(),
            status: Some(0)
        }]
    );
    assert_eq!(app.focused(window), Some(first));
}

#[test]
fn command_w_of_hidden_floating_panes_closes_the_split_pane_not_the_tab() {
    let (mut fake, mut app, window) = started_running(idle());
    let first = app.focused(window).unwrap();
    command(&mut fake, &mut app, NEW_FLOATING);
    let floating = app.focused(window).unwrap();
    command(&mut fake, &mut app, TOGGLE_FLOATING);
    assert_eq!(app.focused(window), Some(first));
    fake.send(&mut app, window, WindowEvent::Frame);
    // ⌘W of the tab's one split pane: it closes alone, the floating pane
    // taking its place, the window and its tab staying.
    fake.send(&mut app, window, command_key(KeyCode::KeyW, "w"));
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(first).is_none()
    });
    assert_eq!(fake.windows().count(), 1);
    assert!(app.workspace.pane(floating).is_some());
    assert_eq!(app.focused(window), Some(floating));
}

/// The places in the window's last frame of the floating pane's box and
/// of the last item that holds a mark in its box's inset left of its grid,
/// none of no frame or no floating pane.
fn gutter_mark_and_box(app: &App, window: WindowId) -> Option<(Option<usize>, usize)> {
    let state = &app.windows[&window];
    let &(_, room) = state.floating_rooms.first()?;
    let items = &state.shown.as_ref()?.items;
    let shapes = |item: &Item| match item {
        Item::Shapes(shapes) => shapes.clone(),
        _ => Vec::new(),
    };
    let boxed = items
        .iter()
        .position(|item| shapes(item).iter().any(|shape| shape.rect == room.outer))?;
    let marked = items.iter().rposition(|item| {
        shapes(item).iter().any(|shape| {
            shape.rect.x >= room.outer.x
                && shape.rect.x < room.grid.x
                && shape.rect.y >= room.grid.y
                && shape.rect != room.outer
        })
    });
    Some((marked, boxed))
}

#[test]
fn a_new_floating_pane_s_first_frame_keeps_the_window_s_background() {
    let (mut fake, mut app, window) = super::scrollbars::drawn(Config::default(), idle());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, WindowEvent::Frame);
    let background = |app: &App| app.windows[&window].shown.as_ref().unwrap().background;
    let before = background(&app);
    assert_ne!(before, Color::BLACK);
    // The new pane takes the keyboard, and the window its background, of
    // the theme's colors before its terminal's first screen is copied, as
    // its box's first frame gives it its size.
    command(&mut fake, &mut app, NEW_FLOATING);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(background(&app), before);
    // Its box too, of the same color.
    let (_, room) = app.windows[&window].floating_rooms[0];
    let shown = app.windows[&window].shown.as_ref().unwrap();
    let boxed = shown.items.iter().find_map(|item| match item {
        Item::Shapes(shapes) => shapes.iter().find(|shape| shape.rect == room.outer),
        _ => None,
    });
    let fill = boxed.expect("the box").fill;
    assert_eq!(
        (fill.red, fill.green, fill.blue),
        (before.red, before.green, before.blue)
    );
}

#[test]
fn a_floating_pane_s_gutter_marks_draw_over_its_box() {
    // A command that ended, of a gutter's mark, then a prompt.
    let program = shell(
        "printf '\\033]133;A\\007$ \\033]133;B\\007true\\033]133;C\\007\\r\\n\\033]133;D;0\\007\\033]133;A\\007ready $ '; sleep 30",
    );
    let (mut fake, mut app, window) = super::scrollbars::drawn(Config::default(), program);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    command(&mut fake, &mut app, NEW_FLOATING);
    // The output may come before the box's first frame gives the pane its
    // size or after it, and a new size's screen shows as the program draws
    // or its time runs out: the frames go on until the mark shows.
    run_until(&mut fake, &mut app, |_, app| {
        gutter_mark_and_box(app, window).is_some_and(|(marked, _)| marked.is_some())
    });
    // Its mark, in the box's inset left of its grid, after the box.
    let (marked, boxed) = gutter_mark_and_box(&app, window).expect("a frame of the box");
    assert!(
        marked.is_some_and(|at| at > boxed),
        "the mark at {marked:?}, the box at {boxed}"
    );
}

#[test]
fn a_floating_card_s_header_moves_it_and_its_close_button_closes_it() {
    let (mut fake, mut app, window) = started_running(idle());
    command(&mut fake, &mut app, NEW_FLOATING);
    let floating = app.focused(window).unwrap();
    fake.send(&mut app, window, WindowEvent::Frame);
    let scale = fake.window(window).unwrap().size.scale;
    let points = |pixels: i32| f64::from(pixels) / scale;
    let (_, room) = app.windows[&window].floating_rooms[0];
    // A card's header, of 4 and 26 points over its grid, its close button
    // of 22 in its row's middle.
    assert_eq!(room.header.height, (30.0 * scale).round() as u32);
    assert_eq!(room.grid.y, room.outer.y + room.header.height as i32);
    assert_eq!(room.close.height, (22.0 * scale).round() as u32);
    // A press on its title moves it.
    let title = Point {
        x: points(room.grid.x) + 40.0,
        y: points(room.outer.y) + 17.0,
    };
    fake.send(&mut app, window, click(true, title, Modifiers::NONE, 1));
    assert!(matches!(
        app.windows[&window].floating_drag,
        Some(crate::window::FloatingDrag {
            grab: crate::window::FloatingGrab::Move,
            ..
        })
    ));
    fake.send(&mut app, window, click(false, title, Modifiers::NONE, 1));
    // A click on its close button's middle closes it.
    let close = Point {
        x: points(room.close.x) + f64::from(room.close.width) / scale / 2.0,
        y: points(room.close.y) + f64::from(room.close.height) / scale / 2.0,
    };
    fake.send(&mut app, window, click(true, close, Modifiers::NONE, 1));
    assert!(app.windows[&window].floating_drag.is_none());
    fake.send(&mut app, window, click(false, close, Modifiers::NONE, 1));
    assert!(app.workspace.pane(floating).is_none());
}

#[test]
fn a_floating_pane_s_close_button_takes_its_top_from_the_edge_and_the_edge_the_rest() {
    let (mut fake, mut app, window) = started_running(idle());
    // Of a plain box, whose button's top lies in its top edge's band.
    super::panes::look_plain(&mut fake, &mut app, window, true);
    command(&mut fake, &mut app, NEW_FLOATING);
    let floating = app.focused(window).unwrap();
    fake.send(&mut app, window, WindowEvent::Frame);
    let scale = fake.window(window).unwrap().size.scale;
    let points = |pixels: i32| f64::from(pixels) / scale;
    let (_, room) = app.windows[&window].floating_rooms[0];
    // The top edge's band, beside the button: a resize, which closes
    // nothing.
    let band = Point {
        x: points(room.outer.x) + f64::from(room.outer.width) / scale / 3.0,
        y: points(room.outer.y) + 1.0,
    };
    fake.send(&mut app, window, click(true, band, Modifiers::NONE, 1));
    assert!(app.windows[&window].floating_drag.is_some());
    fake.send(&mut app, window, click(false, band, Modifiers::NONE, 1));
    assert!(app.workspace.pane(floating).is_some());
    // The button's top, within the band: it closes, of no resize.
    let top = Point {
        x: points(room.close.x) + f64::from(room.close.width) / scale / 2.0,
        y: points(room.close.y) + 0.5,
    };
    assert!(top.y < points(room.outer.y) + 5.0, "within the edge's band");
    fake.send(&mut app, window, click(true, top, Modifiers::NONE, 1));
    assert!(app.windows[&window].floating_drag.is_none());
    fake.send(&mut app, window, click(false, top, Modifiers::NONE, 1));
    assert!(app.workspace.pane(floating).is_none());
}

/// The app with the plugin `lokyr/popper`, whose popups tell
/// `popup-ready` and read a line, its window running `program`, focused,
/// once it shows `ready`.
fn with_popper(program: Program) -> (Fake, App, WindowId) {
    with_popper_keys("", program)
}

/// [`with_popper`] of a config whose `[keys]` are `keys`.
fn with_popper_keys(keys: &str, program: Program) -> (Fake, App, WindowId) {
    let mut config = Config::parse(
        &format!("[keys]\n{keys}"),
        std::path::Path::new("config.toml"),
    )
    .unwrap();
    config.window = unpadded().window;
    let mut fake = Fake::default();
    let mut app = App::new(None, config, None)
        .with_program(program)
        .with_builtin(
            POPPER,
            Box::new(Popper {
                command: Rc::new(RefCell::new("echo popup-ready; read line".to_owned())),
                heard: Rc::default(),
            }),
        );
    app.popup_shell = Some(std::path::PathBuf::from("/bin/sh"));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    (fake, app, window)
}

/// [`with_popper`] of an app that draws its frames.
pub(super) fn with_popper_drawn(program: Program) -> (Fake, App, WindowId) {
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(Some(drawing), unpadded(), None)
        .with_program(program)
        .with_builtin(
            POPPER,
            Box::new(Popper {
                command: Rc::new(RefCell::new("echo popup-ready; read line".to_owned())),
                heard: Rc::default(),
            }),
        );
    app.popup_shell = Some(std::path::PathBuf::from("/bin/sh"));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    app.windows.get_mut(&window).unwrap().surface = Some(fakes::Surface::default());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    (fake, app, window)
}

/// The popup in front of the active tab of `window`.
pub(super) fn front_popup(app: &App, window: WindowId) -> Option<PaneId> {
    let shown = app.windows[&window].window;
    let tab = app.workspace.window(shown)?.active_tab();
    let front = app.workspace.tab(tab)?.shown_floating().last()?.pane;
    app.workspace.is_popup(front).then_some(front)
}

#[test]
fn a_plugin_s_popup_names_its_plugin_and_takes_the_keyboard_once_the_user_pauses() {
    let (mut fake, mut app, window) = with_popper(reader(""));
    let split = app.focused(window).unwrap();
    // At rest, it takes the keyboard at once, its header naming its plugin
    // first.
    command(&mut fake, &mut app, "popper.open");
    let popup = front_popup(&app, window).unwrap();
    assert_eq!(app.focused(window), Some(popup));
    let held = app.workspace.pane(popup).unwrap();
    assert_eq!(held.opener(), Some("lokyr/popper"));
    let titled = super::super::frame::opened_by(held, "read".to_owned());
    assert_eq!(titled, "lokyr/popper · read");
    assert_eq!(
        super::super::frame::opened_by(held, String::new()),
        "lokyr/popper"
    );
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, popup)
            .iter()
            .any(|row| row.contains("popup-ready"))
    });
    // Its line read, it closes, the split pane taking the keyboard back.
    fake.send(&mut app, window, typed(KeyCode::KeyX, "x", false));
    fake.send(&mut app, window, typed(KeyCode::Enter, "\r", false));
    run_until(&mut fake, &mut app, |_, app| {
        app.focused(window) == Some(split)
    });
    // Right after a key, of no act of the user's, as a trigger runs it, it
    // shows in front of no keyboard: the keys typed meanwhile go on to the
    // split pane, until the user pauses.
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    app.run(&mut fake, "popper.open", Args::new());
    let popup = front_popup(&app, window).unwrap();
    assert_eq!(app.focused(window), Some(split));
    fake.send(&mut app, window, typed(KeyCode::KeyB, "b", false));
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, split).iter().any(|row| row.contains("ab"))
    });
    assert_eq!(app.focused(window), Some(split));
    let typed_at = Instant::now();
    run_until(&mut fake, &mut app, |_, app| {
        app.focused(window) == Some(popup)
    });
    assert!(typed_at.elapsed() > Duration::from_millis(500));
    assert!(!pane_rows(&app, popup).iter().any(|row| row.contains('b')));
}

#[test]
fn a_plugin_s_popup_waits_for_the_keyboard_while_a_password_is_typed() {
    // A password's prompt: no echo, a line read, then `done` and its line
    // shown again.
    let (mut fake, mut app, window) = with_popper(shell(
        "stty -echo; echo ready; read line; stty echo; echo \"done $line\"; exec cat",
    ));
    let split = app.focused(window).unwrap();
    let start = Instant::now();
    while !app.workspace.pane(split).unwrap().hides_input() {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(20));
    }
    // Long after any key, it shows in front of no keyboard, the password
    // going on to the split pane.
    command(&mut fake, &mut app, "popper.open");
    let popup = front_popup(&app, window).unwrap();
    run_for(&mut fake, &mut app, Duration::from_millis(1500));
    assert_eq!(app.focused(window), Some(split));
    for (code, text) in [
        (KeyCode::KeyP, "p"),
        (KeyCode::KeyW, "w"),
        (KeyCode::Enter, "\r"),
    ] {
        fake.send(&mut app, window, typed(code, text, false));
    }
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, split)
            .iter()
            .any(|row| row.contains("done pw"))
    });
    // Its input shown again, and the user's pause, it takes the keyboard.
    run_until(&mut fake, &mut app, |_, app| {
        app.focused(window) == Some(popup)
    });
}

#[test]
fn a_popup_of_the_user_s_binding_or_menu_takes_the_keyboard_though_a_key_was_just_typed() {
    let (mut fake, mut app, window) = with_popper_keys("\"cmd+u\" = \"popper.open\"\n", reader(""));
    let split = app.focused(window).unwrap();
    // A binding right after a key.
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    fake.send(&mut app, window, typed(KeyCode::KeyU, "u", true));
    let popup = front_popup(&app, window).unwrap();
    assert_eq!(app.focused(window), Some(popup));
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, popup)
            .iter()
            .any(|row| row.contains("popup-ready"))
    });
    fake.send(&mut app, window, typed(KeyCode::Enter, "\r", false));
    run_until(&mut fake, &mut app, |_, app| {
        app.focused(window) == Some(split)
    });
    // A menu's item right after a key.
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    command(&mut fake, &mut app, "popper.open");
    let popup = front_popup(&app, window).unwrap();
    assert_eq!(app.focused(window), Some(popup));
}

#[test]
fn a_popup_that_a_plugin_runs_the_app_s_command_of_names_it_and_waits_for_the_pause() {
    let (mut fake, mut app, window) = with_popper(reader(""));
    let split = app.focused(window).unwrap();
    // Right after a key, as a trigger runs the plugin's command.
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    app.run(&mut fake, "popper.run", Args::new());
    let popup = front_popup(&app, window).unwrap();
    assert_eq!(
        app.workspace.pane(popup).unwrap().opener(),
        Some("lokyr/popper")
    );
    assert_eq!(app.focused(window), Some(split));
    let typed_at = Instant::now();
    run_until(&mut fake, &mut app, |_, app| {
        app.focused(window) == Some(popup)
    });
    assert!(typed_at.elapsed() > Duration::from_millis(500));
}

#[test]
fn a_plugin_s_popup_waits_on_while_a_composition_or_a_selection_is_under_way() {
    let (mut fake, mut app, window) = with_popper(reader(""));
    let split = app.focused(window).unwrap();
    // A composition, its marked text left a while.
    let composing = lokyr_platform_core::Ime::Preedit {
        text: "に".to_owned(),
        selection: 3..3,
    };
    fake.send(&mut app, window, WindowEvent::Ime(composing));
    app.run(&mut fake, "popper.open", Args::new());
    let popup = front_popup(&app, window).unwrap();
    run_for(&mut fake, &mut app, Duration::from_millis(1500));
    assert_eq!(app.focused(window), Some(split));
    // Its text committed, it takes the keyboard at the pause after.
    let committed = lokyr_platform_core::Ime::Commit("に".to_owned());
    fake.send(&mut app, window, WindowEvent::Ime(committed));
    run_until(&mut fake, &mut app, |_, app| {
        app.focused(window) == Some(popup)
    });
    // A selection that the mouse holds, the button down.
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, popup)
            .iter()
            .any(|row| row.contains("popup-ready"))
    });
    fake.send(&mut app, window, typed(KeyCode::Enter, "\r", false));
    run_until(&mut fake, &mut app, |_, app| {
        app.focused(window) == Some(split)
    });
    fake.send(&mut app, window, WindowEvent::Frame);
    fake.send(
        &mut app,
        window,
        press(MouseButton::Left, true, cell(2, 0), Modifiers::NONE),
    );
    assert!(app.windows[&window].selecting.is_some());
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    app.run(&mut fake, "popper.open", Args::new());
    let popup = front_popup(&app, window).unwrap();
    run_for(&mut fake, &mut app, Duration::from_millis(1500));
    assert_eq!(app.focused(window), Some(split));
    fake.send(
        &mut app,
        window,
        press(MouseButton::Left, false, cell(6, 0), Modifiers::NONE),
    );
    run_until(&mut fake, &mut app, |_, app| {
        app.focused(window) == Some(popup)
    });
}

#[test]
fn a_selection_dragged_as_the_window_loses_the_focus_ends_there_and_a_popup_comes_at_the_pause() {
    let (mut fake, mut app, window) = with_popper(reader(""));
    app.config.clipboard.copy_on_select = true;
    let split = app.focused(window).unwrap();
    fake.send(&mut app, window, WindowEvent::Frame);
    let none = Modifiers::NONE;
    fake.send(
        &mut app,
        window,
        press(MouseButton::Left, true, cell(1, 0), none),
    );
    fake.send(&mut app, window, moved(cell(3, 0), none));
    let selected = selected_text(&app, window).expect("a selection");
    // Another app takes the focus mid-drag, which hears its release: the
    // selection ends as a release ends it, copied.
    fake.send(&mut app, window, WindowEvent::Focused(false));
    assert!(!app.windows[&window].selecting.unwrap().held);
    assert_eq!(fake.clipboard_text().as_deref(), Some(selected.as_str()));
    // Back, the pointer's moves of no button select nothing more.
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, moved(cell(8, 2), none));
    assert_eq!(selected_text(&app, window), Some(selected));
    // A popup of a plugin, right after a key, takes the keyboard at the
    // pause, as no press holds it.
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    app.run(&mut fake, "popper.open", Args::new());
    let popup = front_popup(&app, window).unwrap();
    assert_eq!(app.focused(window), Some(split));
    run_until(&mut fake, &mut app, |_, app| {
        app.focused(window) == Some(popup)
    });
}

#[test]
fn a_plugin_s_popup_waits_on_while_a_program_holds_the_mouse() {
    // A program that takes the mouse, its drags too.
    let (mut fake, mut app, window) = with_popper(reader("\\033[?1002h\\033[?1006h"));
    let split = app.focused(window).unwrap();
    fake.send(&mut app, window, WindowEvent::Frame);
    let none = Modifiers::NONE;
    fake.send(
        &mut app,
        window,
        press(MouseButton::Left, true, cell(2, 0), none),
    );
    fake.send(&mut app, window, moved(cell(4, 1), none));
    assert!(
        app.windows[&window]
            .selecting
            .is_none_or(|selecting| !selecting.held)
    );
    assert!(app.windows[&window].mouse.holder().is_some());
    // Right after a key, as a trigger runs it, the popup waits for the
    // pause, and past it while the button is down, so as not to end the
    // program's drag halfway.
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    app.run(&mut fake, "popper.open", Args::new());
    let popup = front_popup(&app, window).unwrap();
    run_for(&mut fake, &mut app, Duration::from_millis(1500));
    assert_eq!(app.focused(window), Some(split));
    fake.send(
        &mut app,
        window,
        press(MouseButton::Left, false, cell(4, 1), none),
    );
    run_until(&mut fake, &mut app, |_, app| {
        app.focused(window) == Some(popup)
    });
}

#[test]
fn a_floating_pane_s_cursor_hides_under_a_popup_that_waits_in_front_of_it() {
    // Every pane's input hidden, as at a password's prompt, of `cat`
    // printing each part of a line that it reads: a plugin's popup waits
    // in front of the floating pane that keeps the keyboard.
    let drawing = Drawing::new(lokyr_text_core::FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(Some(drawing), unpadded(), None)
        .with_program(shell("stty -echo; echo ready; exec cat"))
        .with_builtin(
            POPPER,
            Box::new(Popper {
                command: Rc::new(RefCell::new("echo popup-ready; read line".to_owned())),
                heard: Rc::default(),
            }),
        );
    app.popup_shell = Some(std::path::PathBuf::from("/bin/sh"));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    let state = app.windows.get_mut(&window).unwrap();
    state.surface = Some(crate::fakes::Surface::default());
    state.cursor_layer.surface = Some(crate::fakes::Surface::default());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    command(&mut fake, &mut app, NEW_FLOATING);
    let floating = app.focused(window).unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, floating)
            .iter()
            .any(|row| row.contains("ready"))
    });
    let start = Instant::now();
    while !app.workspace.pane(floating).unwrap().hides_input() {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(20));
    }
    let cursor = |fake: &Fake| {
        fake.window(window)
            .unwrap()
            .layers
            .get(&lokyr_platform_core::Layer::Cursor)
            .copied()
    };
    // Its screen shows once the wait for `cat`'s drawing at its box's
    // size ends, as that drawing never comes: until then, the frames have
    // no cell of it for a cursor.
    run_until(&mut fake, &mut app, |fake, _| cursor(fake).is_some());
    command(&mut fake, &mut app, "popper.open");
    let popup = front_popup(&app, window).unwrap();
    super::panels::frames(&mut fake, &mut app, window);
    assert_eq!(app.focused(window), Some(floating), "it waits");
    // The floating pane's cursor moved to the cell under the popup's
    // middle: its layer shows nothing over the popup.
    let rooms = &app.windows[&window].floating_rooms;
    let room_of = |pane| rooms.iter().find(|(id, _)| *id == pane).unwrap().1;
    let (box_, grid) = (room_of(popup).outer, room_of(floating).grid);
    let view = &app.windows[&window].views[0];
    let (width, height) = (
        i32::from(view.grid.cell_width),
        i32::from(view.grid.cell_height),
    );
    let column = (box_.x + box_.width as i32 / 2 - grid.x) / width;
    let row = (box_.y + box_.height as i32 / 2 - grid.y) / height;
    assert!(column >= 0 && row >= 0, "the popup lies over its grid");
    // Its part of a line, of no line's end, that Control-D gives `cat`.
    app.workspace.pane(floating).unwrap().text(&format!(
        "under\u{1b}[{};{}H\u{4}",
        row + 1,
        column + 1
    ));
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, floating)
            .iter()
            .any(|row| row.contains("under"))
    });
    super::panels::frames(&mut fake, &mut app, window);
    assert_eq!(app.focused(window), Some(floating));
    assert_eq!(cursor(&fake), None);
}

#[test]
fn a_floating_pane_s_plain_header_shows_its_kept_title_cleaned_and_bounded() {
    let mut fake = Fake::default();
    let mut app = app(unpadded(), shell("stty raw -echo; echo ready; exec cat"));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    command(&mut fake, &mut app, NEW_FLOATING);
    let floating = app.focused(window).unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, floating)
            .iter()
            .any(|row| row.contains("ready"))
    });
    let header =
        |app: &App| super::super::frame::plain_header_title(app.workspace.pane(floating).unwrap());
    // A title of a character that turns the text after it around, and of
    // 300 characters: of the kept look, cleaned, its first 256.
    let long = "x".repeat(300);
    app.workspace
        .pane(floating)
        .unwrap()
        .text(&format!("\u{1b}]2;\u{202E}{long}\u{7}"));
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace
            .pane(floating)
            .unwrap()
            .kept_header()
            .is_some_and(|kept| kept.contains('x'))
    });
    assert_eq!(header(&app), "x".repeat(256));
}

#[test]
fn a_floating_card_s_folder_names_the_machine_that_it_is_on() {
    use lokyr_kernel::plugins::host::PaneLabel;
    let card_folder = super::super::frame::card_folder;
    let label = |folder: Option<&str>, host: Option<&str>| PaneLabel {
        program: Some("ssh".to_owned()),
        title: None,
        folder: folder.map(str::to_owned),
        host: host.map(str::to_owned),
        ssh_host: None,
    };
    // Of this Mac, its folder alone, shortened.
    assert_eq!(
        card_folder(&label(Some("~/projects/lokyr/src"), None)).as_deref(),
        Some("~/…/src")
    );
    // Of another machine, after its name, of no character that moves the
    // text around it.
    assert_eq!(
        card_folder(&label(Some("/srv/www/site"), Some("b\u{202E}ox"))).as_deref(),
        Some("box: /…/site")
    );
    assert_eq!(card_folder(&label(None, Some("box"))), None);
}
