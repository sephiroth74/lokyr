//! A third party's plugin that moves the keyboard as the user types: the
//! windows that it opens or shows leave the focus to the user's, the panes
//! that its commands float wait, the sessions that it makes show, and its
//! panels take the focus and the keys, each at the pause.

use std::cell::RefCell;
use std::rc::Rc;

use lokyr_kernel::plugins::ui::{Anchor, Corner, PanelId, PanelOptions, Role, UiEvent, ViewId};
use lokyr_kernel::plugins::view::{Layout as NodeLayout, Length, Node, UiEventKind};
use lokyr_platform_core::KeyCode;
use lokyr_text_core::FontConfig;
use lokyr_ui_core::focus::Target;

use super::floating::pane_rows;
use super::panels::frames;
use super::*;
use crate::fakes;

/// A third party's plugin, `acme/mover`, whose commands open a window,
/// make a session, run the app's commands of a new window, a floating
/// pane and a new session, and close the first window.
struct Mover;

const MOVER: &str = concat!(
    "[plugin]\nname = \"acme/mover\"\nversion = \"1.0.0\"\nkind = \"luau\"\napi = \"^0.1\"\n",
    "license = \"MIT\"\n[capabilities]\nworkspace-write = true\npty-write = true\n",
    "[uses]\ncommands = [\"window.new\", \"pane.new-floating\", \"window.new-session\"]\n",
);

impl lokyr_kernel::plugins::Plugin for Mover {
    fn activate(&mut self, cx: &mut lokyr_kernel::plugins::Cx<'_>) -> Result<(), Error> {
        for name in [
            "window",
            "session",
            "run-window",
            "run-float",
            "run-session",
            "close-first",
        ] {
            cx.register_command(lokyr_kernel::commands::Command {
                name: format!("mover.{name}"),
                title: name.to_owned(),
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
        match name {
            "mover.window" => cx.open_window(),
            "mover.session" => cx.new_session("work", None).map(|_| ()),
            "mover.run-window" => cx.run_command("window.new", Args::new()),
            "mover.run-float" => cx.run_command("pane.new-floating", Args::new()),
            "mover.close-first" => {
                let first = cx.windows()?[0].id;
                cx.close_window(first)
            }
            _ => cx.run_command("window.new-session", Args::new()),
        }
    }
}

/// The app of [`Mover`], its window focused and its shell ready.
fn with_mover() -> (Fake, App, WindowId) {
    with_mover_of(reader(""))
}

/// The app of [`Mover`], as [`with_mover`] gives it, its panes running
/// `program`, which shows `ready`.
fn with_mover_of(program: Program) -> (Fake, App, WindowId) {
    let mut fake = Fake::default();
    let mut app = App::new(None, unpadded(), None)
        .with_program(program)
        .with_declared(MOVER, Box::new(Mover));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    (fake, app, window)
}

/// The window other than `window`, once one opened.
fn other_window(fake: &Fake, window: WindowId) -> Option<WindowId> {
    fake.windows().find(|&shown| shown != window)
}

#[test]
fn a_third_party_s_window_opens_behind_the_user_s_as_the_user_types() {
    for command in ["mover.window", "mover.run-window"] {
        let (mut fake, mut app, window) = with_mover();
        fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
        app.run(&mut fake, command, Args::new());
        let opened = other_window(&fake, window).expect(command);
        assert_eq!(fake.focus_requests().last(), Some(&window), "{command}");
        let waiting = app.focused(opened).unwrap();
        assert!(app.workspace.waits_for_keyboard(waiting), "{command}");
        // At the pause, it takes the focus.
        let typed_at = Instant::now();
        run_until(&mut fake, &mut app, |fake, _| {
            fake.focus_requests().last() == Some(&opened)
        });
        assert!(typed_at.elapsed() > Duration::from_millis(500));
        assert!(!app.workspace.waits_for_keyboard(waiting));
    }
    // Of no key typed, it takes the focus at once, as the app's own do.
    let (mut fake, mut app, window) = with_mover();
    app.run(&mut fake, "mover.window", Args::new());
    let opened = other_window(&fake, window).unwrap();
    assert_ne!(fake.focus_requests().last(), Some(&window));
    assert!(
        !app.workspace
            .waits_for_keyboard(app.focused(opened).unwrap())
    );
}

#[test]
fn a_floating_pane_of_a_third_party_s_command_waits_as_the_user_types() {
    let (mut fake, mut app, window) = with_mover();
    let split = app.focused(window).unwrap();
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    app.run(&mut fake, "mover.run-float", Args::new());
    let shown = app.windows[&window].window;
    let tab = app.workspace.window(shown).unwrap().active_tab();
    let floating = app.workspace.tab(tab).unwrap().floating()[0].pane;
    assert_eq!(app.focused(window), Some(split));
    assert!(app.workspace.waits_for_keyboard(floating));
    fake.send(&mut app, window, typed(KeyCode::KeyB, "b", false));
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, split).iter().any(|row| row.contains("ab"))
    });
    run_until(&mut fake, &mut app, |_, app| {
        app.focused(window) == Some(floating)
    });
}

#[test]
fn a_third_party_s_session_shows_at_the_pause_its_window_opening() {
    for command in ["mover.session", "mover.run-session"] {
        let (mut fake, mut app, window) = with_mover();
        let first = app.workspace.active_session();
        fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
        app.run(&mut fake, command, Args::new());
        assert_eq!(app.workspace.active_session(), first, "{command}");
        assert_eq!(app.workspace.sessions().len(), 2, "{command}");
        assert_eq!(other_window(&fake, window), None, "{command}");
        assert!(!fake.window(window).unwrap().hidden, "{command}");
        // At the pause, it shows, its first window opening, the user's
        // hidden with the session that it is of.
        run_until(&mut fake, &mut app, |fake, _| {
            other_window(fake, window).is_some()
        });
        assert_ne!(app.workspace.active_session(), first, "{command}");
        assert!(fake.window(window).unwrap().hidden, "{command}");
    }
}

#[test]
fn what_a_third_party_moves_while_the_app_is_behind_waits_for_the_user_s_return() {
    for command in ["mover.window", "mover.run-window"] {
        let (mut fake, mut app, window) = with_mover();
        let user = app.focused(window).unwrap();
        // The user leaves for another app, of no key typed: no window of
        // the app's has the focus.
        fake.send(&mut app, window, WindowEvent::Focused(false));
        assert_eq!(fake.focused_window(), None);
        let asked = fake.focus_requests().len();
        // A third party's window opens of no focus, its pane waiting: the
        // app stays behind, the keyboard where the user left it.
        app.run(&mut fake, command, Args::new());
        let opened = other_window(&fake, window).expect(command);
        let waiting = app.focused(opened).unwrap();
        assert!(app.workspace.waits_for_keyboard(waiting), "{command}");
        assert_eq!(fake.focus_requests().len(), asked, "{command}");
        // While the user stays away, nothing looks again; a look that
        // comes all the same gives no keyboard nor brings the app forward,
        // and asks for none after it.
        assert_eq!(app.popup_timer, None, "{command}");
        app.give_popups_keyboard(&mut fake);
        assert!(app.workspace.waits_for_keyboard(waiting), "{command}");
        assert_eq!(fake.focus_requests().len(), asked, "{command}");
        assert_eq!(app.popup_timer, None, "{command}");
        // The user is back: what waited looks again a pause after, no
        // sooner, and takes the focus then.
        let back = Instant::now();
        fake.send(&mut app, window, WindowEvent::Focused(true));
        let timer = app.popup_timer.expect(command);
        let due = fake
            .timers()
            .find_map(|(armed, at)| (armed == timer).then_some(at))
            .unwrap();
        assert!(
            due >= back + lokyr_kernel::workspace::POPUP_PAUSE,
            "{command}"
        );
        assert_eq!(app.focused(window), Some(user), "{command}");
        assert_eq!(fake.focus_requests().len(), asked, "{command}");
        run_until(&mut fake, &mut app, |fake, _| {
            fake.focus_requests().last() == Some(&opened)
        });
        assert!(!app.workspace.waits_for_keyboard(waiting), "{command}");
    }
}

#[test]
fn what_waits_looks_not_again_while_the_app_is_behind_whatever_window_closes() {
    // Of no program running, whose window closes of no question.
    let (mut fake, mut app, window) = with_mover_of(idle());
    // The user leaves for another app; a third party's window opens of
    // no focus, its pane waiting.
    fake.send(&mut app, window, WindowEvent::Focused(false));
    app.run(&mut fake, "mover.window", Args::new());
    let opened = other_window(&fake, window).unwrap();
    let waiting = app.focused(opened).unwrap();
    assert!(app.workspace.waits_for_keyboard(waiting));
    assert_eq!(app.popup_timer, None);
    // The window that the user left closes, of the third party: the user
    // is away all the same, and nothing looks again, nor takes the
    // keyboard.
    app.run(&mut fake, "mover.close-first", Args::new());
    assert!(fake.windows().all(|shown| shown != window));
    assert_eq!(app.popup_timer, None);
    app.give_popups_keyboard(&mut fake);
    assert!(app.workspace.waits_for_keyboard(waiting));
    assert_eq!(app.popup_timer, None);
    // A command that the user ran while away, as of the menu bar, asks
    // for its own turn alone: a third party's window a turn later waits.
    assert!(fake.send_app(
        &mut app,
        AppEvent::Command("window.toggle-float-on-top".to_owned())
    ));
    app.run(&mut fake, "mover.window", Args::new());
    let later = fake.windows().find(|&shown| shown != opened).unwrap();
    assert!(
        app.workspace
            .waits_for_keyboard(app.focused(later).unwrap())
    );
    // Back: what waited looks again.
    fake.send(&mut app, opened, WindowEvent::Focused(true));
    assert!(app.popup_timer.is_some());
}

#[test]
fn what_waits_for_the_keyboard_brings_no_window_forward_of_an_app_that_never_had_the_focus() {
    let mut fake = Fake::default();
    let mut app = App::new(None, unpadded(), None)
        .with_program(reader(""))
        .with_declared(MOVER, Box::new(Mover));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    assert_eq!(fake.focused_window(), None);
    // A second window's pane that waits, as a panel held its keyboard.
    app.run(&mut fake, "mover.window", Args::new());
    let opened = other_window(&fake, window).unwrap();
    let waiting = app.focused(opened).unwrap();
    app.workspace.begin_waiting_for_keyboard(waiting);
    let asked = fake.focus_requests().len();
    app.give_popups_keyboard(&mut fake);
    assert!(app.workspace.waits_for_keyboard(waiting));
    assert_eq!(fake.focus_requests().len(), asked);
    // Nor looks again while no window has the focus, until one has it.
    assert_eq!(app.popup_timer, None);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    assert!(app.popup_timer.is_some());
}

/// A plugin of panels and a quick window, a third party's or one of
/// Lokyr's own by its manifest: `taker.dialog` opens a dialog of two
/// fields, `secret` and `other`, which takes the focus as it opens;
/// `taker.field`, an overlay of the same, whose `secret` it gives the focus
/// to; `taker.keys`, an overlay that holds the keys back from the program;
/// `taker.menu`, a menu of two buttons alone, which the platform shows as
/// its own; `taker.quick` opens its quick window, and shows it once it has
/// one; `taker.hide` hides it. It keeps what its fields heard typed.
struct Taker {
    heard: Rc<RefCell<Vec<String>>>,
    quick: Option<lokyr_kernel::plugins::host::WindowId>,
}

const THEIRS: &str = concat!(
    "[plugin]\nname = \"acme/taker\"\nversion = \"1.0.0\"\nkind = \"luau\"\napi = \"^0.1\"\n",
    "license = \"MIT\"\n[capabilities]\nworkspace-write = true\npty-write = true\n",
    "global-hotkey = true\n",
);

const OURS: &str = "[plugin]\nname = \"lokyr/taker\"\nkind = \"builtin\"\nlicense = \"MIT\"\n";

const QUICK: lokyr_kernel::plugins::host::QuickPlace = lokyr_kernel::plugins::host::QuickPlace {
    edge: lokyr_kernel::plugins::host::QuickEdge::Bottom,
    primary: lokyr_kernel::plugins::host::QuickLength::Points(300.0),
    secondary: None,
    screen: lokyr_kernel::plugins::host::QuickScreen::Main,
    animation: 0,
    every_space: false,
};

impl lokyr_kernel::plugins::Plugin for Taker {
    fn activate(&mut self, cx: &mut lokyr_kernel::plugins::Cx<'_>) -> Result<(), Error> {
        for name in ["dialog", "field", "keys", "menu", "quick", "hide"] {
            cx.register_command(lokyr_kernel::commands::Command {
                name: format!("taker.{name}"),
                title: name.to_owned(),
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
        let panel = |cx: &mut lokyr_kernel::plugins::Cx<'_>, id: &str, role, takes_keys| {
            let window = cx.focused_window().unwrap();
            cx.open_panel(
                id,
                PanelOptions {
                    anchor: Anchor::WindowCorner {
                        window,
                        corner: Corner::BottomRight,
                    },
                    role,
                    close_outside: false,
                    close_escape: true,
                    takes_keys,
                    close_typing: false,
                },
            )
        };
        match (name, self.quick) {
            ("taker.dialog", _) => panel(cx, "dialog", Role::Dialog, false),
            ("taker.field", _) => {
                panel(cx, "field", Role::Overlay, false)?;
                let view = ViewId::Panel(PanelId::from("field"));
                cx.request_render(view.clone())?;
                cx.focus_node(view, "secret")
            }
            ("taker.keys", _) => panel(cx, "keys", Role::Overlay, true),
            ("taker.menu", _) => panel(cx, "menu", Role::Menu, false),
            ("taker.quick", None) => {
                self.quick = Some(cx.open_quick_window(QUICK, Some("/"))?);
                Ok(())
            }
            ("taker.quick", Some(window)) => cx.show_quick_window(window, Some(QUICK)),
            (_, Some(window)) => cx.show_quick_window(window, None),
            _ => Ok(()),
        }
    }

    fn on_ui_event(
        &mut self,
        _: &mut lokyr_kernel::plugins::Cx<'_>,
        event: &UiEvent,
    ) -> Result<(), Error> {
        if let UiEventKind::InputChanged { text, .. } = &event.kind {
            self.heard.borrow_mut().push(text.clone());
        }
        Ok(())
    }

    fn render(&mut self, _: &mut lokyr_kernel::plugins::Cx<'_>, view: &ViewId) -> Option<Node> {
        if *view == ViewId::Panel(PanelId::from("menu")) {
            return Some(Node::container(vec![
                Node::button("First").key("first"),
                Node::button("Second").key("second"),
            ]));
        }
        let field = |name: &str| {
            Node::field(name)
                .layout(NodeLayout {
                    width: Length::Points(120.0),
                    height: Length::Points(20.0),
                    ..NodeLayout::default()
                })
                .key(name)
        };
        Some(Node::container(vec![field("secret"), field("other")]))
    }
}

/// The app of [`Taker`], a third party's of `theirs` or else one of
/// Lokyr's own, its window focused and drawn, its pane running `program`
/// until it shows `ready`; and what the plugin's fields heard typed.
pub(super) fn with_taker(
    theirs: bool,
    program: Program,
) -> (Fake, App, WindowId, Rc<RefCell<Vec<String>>>) {
    let heard: Rc<RefCell<Vec<String>>> = Rc::default();
    let plugin = Box::new(Taker {
        heard: Rc::clone(&heard),
        quick: None,
    });
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let app = App::new(Some(drawing), unpadded(), None).with_program(program);
    let mut app = if theirs {
        app.with_declared(THEIRS, plugin)
    } else {
        app.with_builtin(OURS, plugin)
    };
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    app.windows.get_mut(&window).unwrap().surface = Some(fakes::Surface::default());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    frames(&mut fake, &mut app, window);
    (fake, app, window, heard)
}

/// The view of `window`'s panel `id`, while it shows.
fn panel<'a>(app: &'a App, window: WindowId, id: &str) -> Option<&'a crate::app::chrome::SlotView> {
    app.windows[&window]
        .chrome
        .iter()
        .find(|view| view.view == ViewId::Panel(PanelId::from(id)))
}

/// Whether a node of `window`'s panel `id` has the keyboard's focus.
fn focused_in(app: &App, window: WindowId, id: &str) -> bool {
    let shown = panel(app, window, id).map(|view| view.id);
    match app.windows[&window].focus.target() {
        Target::Node { panel, .. } => shown == Some(panel),
        Target::Pane => false,
    }
}

/// Whether the quick window `quick` shows.
fn shown(fake: &Fake, quick: WindowId) -> bool {
    fake.window(quick).unwrap().quick.flatten().is_some()
}

/// Runs `command` as a plugin's call asks for it, of no ask of the
/// user's, and draws.
pub(super) fn asked(fake: &mut Fake, app: &mut App, window: WindowId, command: &str) {
    app.run(fake, command, Args::new());
    frames(fake, app, window);
}

#[test]
fn a_third_party_s_panel_takes_the_focus_at_the_pause_as_the_user_types_the_keys_going_on_to_the_pane()
 {
    for (command, id) in [("taker.dialog", "dialog"), ("taker.field", "field")] {
        let (mut fake, mut app, window, heard) = with_taker(true, reader(""));
        let user = app.focused(window).unwrap();
        let typed_at = Instant::now();
        fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
        asked(&mut fake, &mut app, window, command);
        // It shows, the pane keeping the keyboard: the next key goes on to
        // the program, the panel's field hearing none.
        assert!(panel(&app, window, id).is_some(), "{command}");
        assert!(app.windows[&window].pane_has_focus(), "{command}");
        assert!(
            panel(&app, window, id).unwrap().waits.is_some(),
            "{command}"
        );
        fake.send(&mut app, window, typed(KeyCode::KeyB, "b", false));
        run_until(&mut fake, &mut app, |_, app| {
            pane_rows(app, user).iter().any(|row| row.contains("ab"))
        });
        assert!(app.windows[&window].pane_has_focus(), "{command}");
        assert_eq!(*heard.borrow(), [] as [&str; 0], "{command}");
        // It looks again at the pause after the key, no sooner, and takes
        // the focus a pause after the last: its field hears the keys from
        // there on.
        let timer = app.popup_timer.expect(command);
        let due = fake
            .timers()
            .find_map(|(armed, at)| (armed == timer).then_some(at))
            .unwrap();
        assert!(
            due >= typed_at + lokyr_kernel::workspace::POPUP_PAUSE,
            "{command}"
        );
        run_until(&mut fake, &mut app, |_, app| focused_in(app, window, id));
        assert_eq!(panel(&app, window, id).unwrap().waits, None, "{command}");
        fake.send(&mut app, window, typed(KeyCode::KeyC, "c", false));
        assert_eq!(*heard.borrow(), ["c"], "{command}");
        // Nothing waits any more: no look after it.
        app.give_popups_keyboard(&mut fake);
        assert_eq!(app.popup_timer, None, "{command}");
    }
}

#[test]
fn a_third_party_s_panel_holds_no_keys_back_until_the_pause() {
    let (mut fake, mut app, window, _) = with_taker(true, reader(""));
    let user = app.focused(window).unwrap();
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    asked(&mut fake, &mut app, window, "taker.keys");
    assert!(panel(&app, window, "keys").is_some());
    assert!(!app.keys_held_back(window));
    fake.send(&mut app, window, typed(KeyCode::KeyB, "b", false));
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, user).iter().any(|row| row.contains("ab"))
    });
    // A look within the pause is in vain; one past it gives the panel the
    // keys that it holds back.
    app.give_popups_keyboard(&mut fake);
    assert!(!app.keys_held_back(window));
    assert!(app.popup_timer.is_some());
    run_until(&mut fake, &mut app, |_, app| app.keys_held_back(window));
    assert!(app.windows[&window].pane_has_focus());
    assert_eq!(panel(&app, window, "keys").unwrap().waits, None);
}

#[test]
fn a_third_party_s_panel_waits_while_the_pane_hides_its_input_of_the_user_s_own_ask_too() {
    // A password's prompt: no echo, a line read, then `done` and its line.
    let (mut fake, mut app, window, heard) = with_taker(
        true,
        shell("stty -echo; echo ready; read line; stty echo; echo \"done $line\"; exec cat"),
    );
    let user = app.focused(window).unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(user).unwrap().hides_input()
    });
    // Long after any key, and of a command that the user ran, the dialog
    // shows of no focus, and a look gives it none.
    fake.send_app(&mut app, AppEvent::Command("taker.dialog".to_owned()));
    frames(&mut fake, &mut app, window);
    assert!(panel(&app, window, "dialog").is_some());
    assert!(app.windows[&window].pane_has_focus());
    app.give_popups_keyboard(&mut fake);
    assert!(app.windows[&window].pane_has_focus());
    assert!(panel(&app, window, "dialog").unwrap().waits.is_some());
    // The password goes on to the program, the field hearing none of it.
    for (code, text) in [
        (KeyCode::KeyP, "p"),
        (KeyCode::KeyW, "w"),
        (KeyCode::Enter, "\r"),
    ] {
        fake.send(&mut app, window, typed(code, text, false));
    }
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, user)
            .iter()
            .any(|row| row.contains("done pw"))
    });
    assert_eq!(*heard.borrow(), [] as [&str; 0]);
    // Its input shown again, and the user's pause, it takes the focus.
    run_until(&mut fake, &mut app, |_, app| {
        focused_in(app, window, "dialog")
    });
}

#[test]
fn a_panel_takes_the_keyboard_at_once_of_lokyr_s_own_of_the_user_s_ask_and_of_no_key_typed() {
    for (command, id) in [("taker.dialog", "dialog"), ("taker.field", "field")] {
        // One of Lokyr's own, as the user types.
        let (mut fake, mut app, window, heard) = with_taker(false, reader(""));
        fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
        asked(&mut fake, &mut app, window, command);
        assert!(focused_in(&app, window, id), "{command}");
        assert_eq!(panel(&app, window, id).unwrap().waits, None, "{command}");
        fake.send(&mut app, window, typed(KeyCode::KeyB, "b", false));
        assert_eq!(*heard.borrow(), ["b"], "{command}");
        // A third party's that the user asked for, as of a menu's item,
        // right after a key.
        let (mut fake, mut app, window, _) = with_taker(true, reader(""));
        fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
        fake.send_app(&mut app, AppEvent::Command(command.to_owned()));
        frames(&mut fake, &mut app, window);
        assert!(focused_in(&app, window, id), "{command}");
        // A third party's of its own, of no key typed.
        let (mut fake, mut app, window, _) = with_taker(true, reader(""));
        asked(&mut fake, &mut app, window, command);
        assert!(focused_in(&app, window, id), "{command}");
        assert_eq!(app.popup_timer, None, "{command}");
    }
    // The keys held back, at once alike.
    let (mut fake, mut app, window, _) = with_taker(false, reader(""));
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    asked(&mut fake, &mut app, window, "taker.keys");
    assert!(app.keys_held_back(window));
}

#[test]
fn a_panel_that_waits_takes_the_focus_that_the_user_or_its_plugin_gives_it_and_waits_no_more() {
    // The plugin's focus on its field, asked for by the user after the
    // dialog waited: at once, the dialog waiting for nothing more.
    let (mut fake, mut app, window, _) = with_taker(true, reader(""));
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    asked(&mut fake, &mut app, window, "taker.keys");
    assert!(panel(&app, window, "keys").unwrap().waits.is_some());
    let keys = ViewId::Panel(PanelId::from("keys"));
    app.workspace.commanded();
    assert!(!app.hold_node(&mut fake, ("acme/taker", &keys), &"secret".into(), false));
    assert_eq!(panel(&app, window, "keys").unwrap().waits, None);
    assert!(app.keys_held_back(window));
    // One whose view closed waits no more, nor does a look go on for it.
    let (mut fake, mut app, window, _) = with_taker(true, reader(""));
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    asked(&mut fake, &mut app, window, "taker.dialog");
    assert!(app.popup_timer.is_some());
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::KeyB, "b", Modifiers::NONE, true),
    );
    let id = panel(&app, window, "dialog").unwrap().id;
    app.windows
        .get_mut(&window)
        .unwrap()
        .chrome
        .retain(|view| view.id != id);
    app.workspace.commanded();
    app.give_popups_keyboard(&mut fake);
    assert_eq!(app.popup_timer, None);
    assert!(app.windows[&window].pane_has_focus());
}

#[test]
fn a_panel_that_waits_keeps_the_focus_where_the_user_put_it_in_it_since() {
    for command in ["taker.dialog", "taker.field"] {
        let id = command.trim_start_matches("taker.");
        let (mut fake, mut app, window, heard) = with_taker(true, reader(""));
        fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
        asked(&mut fake, &mut app, window, command);
        assert!(app.windows[&window].pane_has_focus(), "{command}");
        // The user gives the focus to its other field, as a click does.
        let view = ViewId::Panel(PanelId::from(id));
        app.focus_node(&mut fake, ("acme/taker", &view), &"other".into());
        assert!(focused_in(&app, window, id), "{command}");
        fake.send(&mut app, window, typed(KeyCode::KeyX, "x", false));
        assert_eq!(*heard.borrow(), ["x"], "{command}");
        // The next look, within the pause or past it, ends its wait, and
        // moves the focus nowhere: the field keeps what the user types.
        app.give_popups_keyboard(&mut fake);
        assert_eq!(panel(&app, window, id).unwrap().waits, None, "{command}");
        assert_eq!(app.popup_timer, None, "{command}");
        fake.send(&mut app, window, typed(KeyCode::KeyY, "y", false));
        assert_eq!(*heard.borrow(), ["x", "xy"], "{command}");
    }
}

#[test]
fn a_panel_that_waits_waits_on_while_another_view_holds_its_window_s_keyboard() {
    let (mut fake, mut app, window, _) = with_taker(true, reader(""));
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    asked(&mut fake, &mut app, window, "taker.dialog");
    assert!(panel(&app, window, "dialog").unwrap().waits.is_some());
    // The user asks for another panel, which takes the focus at once: a
    // look past the pause leaves it there, the dialog waiting on.
    fake.send_app(&mut app, AppEvent::Command("taker.field".to_owned()));
    frames(&mut fake, &mut app, window);
    assert!(focused_in(&app, window, "field"));
    app.give_popups_keyboard(&mut fake);
    assert!(focused_in(&app, window, "field"));
    assert!(panel(&app, window, "dialog").unwrap().waits.is_some());
    assert!(app.popup_timer.is_some());
    // That panel closed, the pane has the keyboard again: the next look
    // gives the dialog the focus.
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::Escape, "\u{1b}", Modifiers::NONE, true),
    );
    frames(&mut fake, &mut app, window);
    assert!(panel(&app, window, "field").is_none());
    assert!(app.windows[&window].pane_has_focus());
    app.give_popups_keyboard(&mut fake);
    assert!(focused_in(&app, window, "dialog"));
    assert_eq!(app.popup_timer, None);
}

#[test]
fn a_panel_takes_the_focus_at_once_from_another_view_as_no_pane_has_the_keyboard() {
    for (first, then) in [
        ("taker.field", "taker.dialog"),
        ("taker.dialog", "taker.field"),
    ] {
        let (mut fake, mut app, window, _) = with_taker(true, reader(""));
        let user = app.focused(window).unwrap();
        // A panel that the user asked for has the focus; a key typed into
        // the pane a moment ago, another panel of the plugin's takes it
        // from the first, which no pane's program loses a key by.
        fake.send_app(&mut app, AppEvent::Command(first.to_owned()));
        frames(&mut fake, &mut app, window);
        assert!(focused_in(&app, window, first.trim_start_matches("taker.")));
        app.workspace.typed(user);
        asked(&mut fake, &mut app, window, then);
        let id = then.trim_start_matches("taker.");
        assert!(focused_in(&app, window, id), "{then}");
        assert_eq!(panel(&app, window, id).unwrap().waits, None, "{then}");
        assert_eq!(app.popup_timer, None, "{then}");
    }
}

#[test]
fn a_third_party_s_menu_of_the_platform_s_shows_at_once_as_the_user_types_and_waits_for_nothing() {
    let (mut fake, mut app, window, _) = with_taker(true, reader(""));
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    asked(&mut fake, &mut app, window, "taker.menu");
    // The platform shows it, which tells its plugin a choice and no key.
    let (shown, _, menu) = fake.context_menus().last().cloned().expect("a menu");
    assert_eq!(shown, window);
    assert_eq!(menu.items.len(), 2);
    assert_eq!(panel(&app, window, "menu").unwrap().waits, None);
    // The look that its opening asked for finds nothing waiting, and asks
    // for none after it; the pane keeps the focus, of no node taken.
    app.give_popups_keyboard(&mut fake);
    assert_eq!(app.popup_timer, None);
    assert!(app.windows[&window].pane_has_focus());
}

#[test]
fn a_third_party_s_quick_window_shown_as_the_user_types_leaves_the_focus_to_the_user_s_window() {
    let (mut fake, mut app, window, _) = with_taker(true, reader(""));
    // Opened and hidden, of no key typed.
    asked(&mut fake, &mut app, window, "taker.quick");
    let quick = other_window(&fake, window).unwrap();
    let pane = app.focused(quick).unwrap();
    asked(&mut fake, &mut app, window, "taker.hide");
    assert!(!shown(&fake, quick));
    assert!(!app.workspace.waits_for_keyboard(pane));
    // Shown as the user types: it shows, the focus back to the user's
    // window, its pane waiting.
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    asked(&mut fake, &mut app, window, "taker.quick");
    assert!(shown(&fake, quick));
    assert_eq!(fake.focus_requests().last(), Some(&window));
    assert!(app.workspace.waits_for_keyboard(pane));
    // Hidden before the pause, it waits for no keyboard, and no look
    // brings it in front.
    asked(&mut fake, &mut app, window, "taker.hide");
    assert!(!app.workspace.waits_for_keyboard(pane));
    app.workspace.commanded();
    app.give_popups_keyboard(&mut fake);
    assert_eq!(fake.focus_requests().last(), Some(&window));
    assert!(!shown(&fake, quick));
    // Shown again as the user types, it waits again.
    fake.send(&mut app, window, typed(KeyCode::KeyB, "b", false));
    asked(&mut fake, &mut app, window, "taker.quick");
    assert!(shown(&fake, quick));
    assert!(app.workspace.waits_for_keyboard(pane));
    // At the pause, it takes the focus.
    run_until(&mut fake, &mut app, |fake, _| {
        fake.focus_requests().last() == Some(&quick)
    });
    assert!(!app.workspace.waits_for_keyboard(pane));
    // In front already, the user typing into it, shown again: it keeps the
    // focus, and nothing waits.
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, quick, WindowEvent::Focused(true));
    fake.send(&mut app, quick, typed(KeyCode::KeyA, "a", false));
    let asked_before = fake.focus_requests().len();
    app.run(&mut fake, "taker.quick", Args::new());
    assert_eq!(fake.focus_requests().len(), asked_before);
    assert!(!app.workspace.waits_for_keyboard(pane));
    // Hidden as the user types, it waits for no keyboard.
    app.run(&mut fake, "taker.hide", Args::new());
    assert!(!shown(&fake, quick));
    assert!(!app.workspace.waits_for_keyboard(pane));
}

#[test]
fn a_quick_window_shows_in_front_at_once_of_lokyr_s_own_and_of_the_user_s_ask() {
    // One of Lokyr's own, as the user types.
    let (mut fake, mut app, window, _) = with_taker(false, reader(""));
    asked(&mut fake, &mut app, window, "taker.quick");
    let quick = other_window(&fake, window).unwrap();
    let pane = app.focused(quick).unwrap();
    asked(&mut fake, &mut app, window, "taker.hide");
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    let asked_before = fake.focus_requests().len();
    asked(&mut fake, &mut app, window, "taker.quick");
    assert!(shown(&fake, quick));
    assert_eq!(fake.focus_requests().len(), asked_before);
    assert!(!app.workspace.waits_for_keyboard(pane));
    // A third party's that the user asked for, as of a menu's item, right
    // after a key.
    let (mut fake, mut app, window, _) = with_taker(true, reader(""));
    asked(&mut fake, &mut app, window, "taker.quick");
    let quick = other_window(&fake, window).unwrap();
    let pane = app.focused(quick).unwrap();
    asked(&mut fake, &mut app, window, "taker.hide");
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    let asked_before = fake.focus_requests().len();
    fake.send_app(&mut app, AppEvent::Command("taker.quick".to_owned()));
    assert!(shown(&fake, quick));
    assert_eq!(fake.focus_requests().len(), asked_before);
    assert!(!app.workspace.waits_for_keyboard(pane));
}

/// Types `z` into the window that the app asked the system to bring in
/// front last, as the system gives it the keys, then `y` into `window`:
/// whether `z` reached `window`'s pane, which shows `y` once it read both.
fn keys_reach(fake: &mut Fake, app: &mut App, window: WindowId) -> bool {
    let front = *fake.focus_requests().last().unwrap();
    fake.send(app, front, typed(KeyCode::KeyZ, "z", false));
    fake.send(app, window, typed(KeyCode::KeyY, "y", false));
    run_until(fake, app, |_, app| shows(app, window, "y"));
    shows(app, window, "z")
}

#[test]
fn a_third_party_s_window_held_behind_the_settings_leaves_them_the_focus_and_the_keys() {
    for command in ["mover.window", "mover.run-window"] {
        let (mut fake, mut app, window) = with_mover();
        // The settings in front: the terminals' window left behind them.
        fake.send(&mut app, window, WindowEvent::Focused(false));
        let own = super::settings_tab::open(&mut fake, &mut app, SETTINGS_TAB);
        let asked = fake.focus_requests().len();
        // A third party's window opens of no ask of the user's: its pane
        // waits, the focus back on the settings' window alone.
        app.run(&mut fake, command, Args::new());
        let opened = fake
            .windows()
            .find(|&shown| shown != window && shown != own)
            .expect(command);
        assert!(
            app.workspace
                .waits_for_keyboard(app.focused(opened).unwrap()),
            "{command}"
        );
        assert_eq!(fake.focus_requests().last(), Some(&own), "{command}");
        assert!(
            !fake.focus_requests()[asked..].contains(&window),
            "{command}"
        );
        // What the user types next goes to no pane.
        assert!(!keys_reach(&mut fake, &mut app, window), "{command}");
    }
    // A third party's quick window, opened and shown again.
    let (mut fake, mut app, window, _) = with_taker(true, reader(""));
    fake.send(&mut app, window, WindowEvent::Focused(false));
    let own = super::settings_tab::open(&mut fake, &mut app, SETTINGS_TAB);
    let asked = fake.focus_requests().len();
    app.run(&mut fake, "taker.quick", Args::new());
    let quick = fake
        .windows()
        .find(|&shown| shown != window && shown != own)
        .unwrap();
    assert_eq!(fake.focus_requests().last(), Some(&own));
    app.run(&mut fake, "taker.hide", Args::new());
    assert!(!shown(&fake, quick));
    app.run(&mut fake, "taker.quick", Args::new());
    assert!(shown(&fake, quick));
    assert_eq!(fake.focus_requests().last(), Some(&own));
    assert!(!fake.focus_requests()[asked..].contains(&window));
    assert!(!keys_reach(&mut fake, &mut app, window));
}

/// A third party's plugin, `acme/presser`, whose command presses `x` in
/// the pane that `pane` names, as the user presses it.
struct Presser {
    pane: std::sync::Arc<std::sync::Mutex<Option<PaneId>>>,
}

const PRESSER: &str = concat!(
    "[plugin]\nname = \"acme/presser\"\nversion = \"1.0.0\"\nkind = \"luau\"\napi = \"^0.1\"\n",
    "license = \"MIT\"\n[capabilities]\nuser-commands = true\npty-write = true\n",
);

impl lokyr_kernel::plugins::Plugin for Presser {
    fn activate(&mut self, cx: &mut lokyr_kernel::plugins::Cx<'_>) -> Result<(), Error> {
        cx.register_command(lokyr_kernel::commands::Command {
            name: "presser.press".to_owned(),
            title: "Press".to_owned(),
            category: lokyr_kernel::commands::Category::View,
            capabilities: Vec::new(),
            params: Vec::new(),
            when: None,
        })
    }

    fn on_command(
        &mut self,
        cx: &mut lokyr_kernel::plugins::Cx<'_>,
        _: &str,
        _: Args,
    ) -> Result<(), Error> {
        let pane = self
            .pane
            .lock()
            .unwrap()
            .ok_or_else(|| Error::new(Code::NotFound, "no pane"))?;
        cx.press_key(pane.into(), "x")
    }
}

#[test]
fn a_third_party_s_key_pressed_in_another_pane_leaves_the_keyboard_to_the_user_s_as_the_user_types()
{
    use lokyr_kernel::workspace::{Direction, Environment, Side};

    let target = std::sync::Arc::new(std::sync::Mutex::new(None));
    let mut fake = Fake::default();
    let mut app = App::new(None, unpadded(), None)
        .with_program(reader(""))
        .with_declared(
            PRESSER,
            Box::new(Presser {
                pane: std::sync::Arc::clone(&target),
            }),
        );
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    // The user's pane, of the keyboard, and another beside it.
    let user = app.focused(window).unwrap();
    let grid = app.pane(window).grid();
    let pane = app.spawn_pane(
        &fake,
        &reader(""),
        &Environment::default(),
        grid,
        &lokyr_vt_core::terminal::Colors::default(),
    );
    let other = app
        .workspace
        .split(user, Direction::Horizontal, pane, Side::Second)
        .unwrap();
    fake.send(&mut app, window, WindowEvent::Frame);
    run_until(&mut fake, &mut app, |_, app| {
        [user, other]
            .iter()
            .all(|&pane| pane_rows(app, pane).iter().any(|row| row.contains("ready")))
    });
    assert_eq!(app.focused(window), Some(user));
    *target.lock().unwrap() = Some(other);
    // As the user types: the key goes to the other pane's program, and the
    // keyboard stays with the user's pane, whose next keys it takes; the
    // other pane waits for the pause.
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    app.run(&mut fake, "presser.press", Args::new());
    assert_eq!(app.focused(window), Some(user));
    assert!(app.workspace.waits_for_keyboard(other));
    fake.send(&mut app, window, typed(KeyCode::KeyB, "b", false));
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, user).iter().any(|row| row.contains("ab"))
            && pane_rows(app, other).iter().any(|row| row.contains('x'))
    });
    run_until(&mut fake, &mut app, |_, app| {
        app.focused(window) == Some(other)
    });
    // Of no key typed, the pane takes the keyboard at once, as the user's
    // own key would.
    app.focus_pane(&mut fake, window, user);
    assert_eq!(app.focused(window), Some(user));
    app.run(&mut fake, "presser.press", Args::new());
    assert_eq!(app.focused(window), Some(other));
    assert!(!app.workspace.waits_for_keyboard(other));
}
