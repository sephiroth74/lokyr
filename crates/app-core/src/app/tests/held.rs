//! A third party's plugin that moves the keyboard as the user types: the
//! windows that it opens leave the focus to the user's, the panes that its
//! commands float wait, and the sessions that it makes show, each at the
//! pause.

use lokyr_platform_core::KeyCode;

use super::floating::pane_rows;
use super::*;

/// A third party's plugin, `acme/mover`, whose commands open a window,
/// make a session, and run the app's commands of a new window, a floating
/// pane and a new session.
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
            _ => cx.run_command("window.new-session", Args::new()),
        }
    }
}

/// The app of [`Mover`], its window focused and its shell ready.
fn with_mover() -> (Fake, App, WindowId) {
    let mut fake = Fake::default();
    let mut app = App::new(None, unpadded(), None)
        .with_program(reader(""))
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
}
