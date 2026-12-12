//! A read-only pane: Read-Only of its context menu and of Shell › Pane,
//! ticked while it is; the keys, a paste, a clear and the input method's
//! text that it refuses, of a bell once a second at most, but of a
//! modifier alone, which its program would not have taken; the mouse that
//! selects in it, its program taking none; and what accessibility calls
//! it.

use std::time::{Duration, Instant};

use accesskit::Role;
use lokyr_platform_core::ContextMenu;

use super::*;

/// The id of the Shell menu's Pane › Read-Only, the splits' item of the
/// app's command.
fn shell_item(fake: &Fake) -> String {
    let shell = &fake.main_menu().unwrap().menus[1];
    commands_of(&shell.items)
        .find_map(|(title, command)| (title == "Read-Only").then(|| command.clone()))
        .expect("Shell › Pane › Read-Only")
}

/// The context menu of `window`'s pane, opened by a right click.
fn context(fake: &mut Fake, app: &mut App, window: WindowId) -> ContextMenu {
    let menus = fake.context_menus().len();
    right_click(
        fake,
        app,
        window,
        Point { x: 10.0, y: 10.0 },
        Modifiers::NONE,
    );
    run_until(fake, app, |fake, _| fake.context_menus().len() > menus);
    fake.context_menus().last().unwrap().2.clone()
}

/// The command of the item titled `title` of `menu`.
fn item(menu: &ContextMenu, title: &str) -> String {
    commands_of(&menu.items)
        .find_map(|(shown, command)| (shown == title).then(|| command.clone()))
        .unwrap_or_else(|| panic!("{title}: {:?}", menu.items))
}

/// The line under `ready` of what `window`'s reader shows, from the
/// column after `ready`, as raw mode's line feed keeps the column.
fn read(app: &App, window: WindowId) -> String {
    let screen = screen(app, window);
    let at = screen
        .iter()
        .position(|line| line.contains("ready"))
        .expect("ready");
    screen[at + 1].trim_end().to_owned()
}

#[test]
fn a_read_only_pane_takes_no_key_paste_nor_composition_and_rings_once_a_second() {
    let (mut fake, mut app, window) = started_with(reader(""));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let pane = app.focused(window).unwrap();
    // Of its context menu, not ticked; chosen, the pane is read-only.
    let menu = context(&mut fake, &mut app, window);
    let read_only = item(&menu, "Read-Only");
    assert!(menu.ticked.is_empty(), "{:?}", menu.ticked);
    fake.send(&mut app, window, WindowEvent::ContextCommand(read_only));
    assert!(app.workspace.pane(pane).unwrap().read_only());
    // Ticked since, in the context menu and the Shell menu; Paste and
    // Clear dimmed, as the pane keeps its output.
    let menu = context(&mut fake, &mut app, window);
    let ticked = item(&menu, "Read-Only");
    assert!(menu.ticked.contains(&ticked), "{:?}", menu.ticked);
    for title in ["Paste", "Clear"] {
        assert!(menu.dimmed.contains(&item(&menu, title)), "{title}");
    }
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(fake.command_checked(&shell_item(&fake)));
    assert!(!fake.command_enabled("pane.paste"));
    assert!(!fake.command_enabled("pane.clear"));
    // A key rings the bell, which flashes the window that has the focus.
    let flashed = |app: &App| app.windows[&window].flash_until.is_some();
    let quiet = |app: &mut App| {
        let state = app.windows.get_mut(&window).unwrap();
        state.flash_until = None;
        state.rang_at = None;
    };
    fake.send(&mut app, window, typed(KeyCode::KeyK, "k", false));
    assert!(flashed(&app));
    // A modifier alone, which a program that did not ask for every key
    // takes not, rings none, as Command goes down for Command-T's new tab.
    quiet(&mut app);
    app.refused_at = None;
    let option = Modifiers {
        left_alt: true,
        ..Modifiers::NONE
    };
    let shift = Modifiers {
        shift: true,
        ..Modifiers::NONE
    };
    for (code, mods) in [
        (KeyCode::SuperLeft, CMD),
        (KeyCode::AltLeft, option),
        (KeyCode::ControlLeft, CTRL),
        (KeyCode::ShiftLeft, shift),
    ] {
        fake.send(&mut app, window, key_event(code, "", mods, true));
        fake.send(
            &mut app,
            window,
            key_event(code, "", Modifiers::NONE, false),
        );
    }
    assert!(!flashed(&app));
    assert!(app.refused_at.is_none());
    // ⌘V does, which pastes nothing, and ⌘K, which clears nothing.
    fake.set_clipboard_text("pasted");
    fake.send(&mut app, window, command_key(KeyCode::KeyV, "v"));
    assert!(flashed(&app));
    quiet(&mut app);
    app.refused_at = None;
    fake.send(&mut app, window, command_key(KeyCode::KeyK, "k"));
    assert!(flashed(&app));
    assert!(
        screen(&app, window)
            .iter()
            .any(|line| line.contains("ready"))
    );
    // Within a second of it, a paste and another key ring none, whatever
    // the bell's own pause.
    quiet(&mut app);
    app.refused_at = Some(Instant::now() + Duration::from_secs(60));
    fake.send(&mut app, window, command_key(KeyCode::KeyV, "v"));
    assert!(!flashed(&app));
    quiet(&mut app);
    fake.send(&mut app, window, typed(KeyCode::KeyJ, "j", false));
    assert!(!flashed(&app));
    // A composition shows nothing, and its commit goes nowhere either.
    let composing = lokyr_platform_core::Ime::Preedit {
        text: "に".to_owned(),
        selection: 3..3,
    };
    fake.send(&mut app, window, WindowEvent::Ime(composing));
    assert!(app.windows[&window].preedit.is_none());
    let committed = lokyr_platform_core::Ime::Commit("に".to_owned());
    fake.send(&mut app, window, WindowEvent::Ime(committed));
    // A second later, a key rings it again.
    app.refused_at = Some(Instant::now() - Duration::from_secs(2));
    quiet(&mut app);
    fake.send(&mut app, window, typed(KeyCode::KeyL, "l", false));
    assert!(flashed(&app));
    // Taken back of Shell › Pane, not ticked; what it takes next is the
    // first that its program reads.
    let id = shell_item(&fake);
    fake.send_app(&mut app, AppEvent::Command(id.clone()));
    assert!(!app.workspace.pane(pane).unwrap().read_only());
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(!fake.command_checked(&id));
    assert!(fake.command_enabled("pane.paste"));
    assert!(fake.command_enabled("pane.clear"));
    fake.send(&mut app, window, typed(KeyCode::KeyZ, "z", false));
    run_until(&mut fake, &mut app, |_, app| !read(app, window).is_empty());
    // Of the column after `ready`, of raw mode's line feed.
    assert_eq!(read(&app, window).trim_start(), "z");
}

#[test]
fn a_read_only_pane_s_click_selects_and_its_program_takes_none() {
    let (mut fake, mut app, window) = started_with(reader("\\033[?1000h"));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let pane = app.focused(window).unwrap();
    fake.send_app(&mut app, AppEvent::Command(READ_ONLY.to_owned()));
    assert!(app.workspace.pane(pane).unwrap().read_only());
    // A drag across the first row selects, as the program does not take
    // the mouse.
    let (from, to) = (Point { x: 1.0, y: 2.0 }, Point { x: 30.0, y: 2.0 });
    fake.send(&mut app, window, click(true, from, Modifiers::NONE, 1));
    fake.send(&mut app, window, moved(to, Modifiers::NONE));
    fake.send(&mut app, window, click(false, to, Modifiers::NONE, 1));
    assert!(selected_text(&app, window).is_some_and(|text| !text.is_empty()));
    // Taken back, its program takes the next click, the first that it
    // reads.
    fake.send_app(&mut app, AppEvent::Command(READ_ONLY.to_owned()));
    fake.send(&mut app, window, click(true, from, Modifiers::NONE, 1));
    run_until(&mut fake, &mut app, |_, app| !read(app, window).is_empty());
    let read = read(&app, window);
    assert!(read.trim_start().starts_with("^[[M "), "{read}");
}

#[test]
fn a_read_only_pane_tells_it_to_accessibility() {
    let (mut fake, mut app, window) = started_running(idle());
    let label = |fake: &Fake| {
        let tree = fake.window(window).unwrap().accessibility.last().cloned();
        tree.and_then(|tree| {
            tree.nodes
                .iter()
                .find(|(_, node)| node.role() == Role::Terminal)
                .and_then(|(_, node)| node.label().map(str::to_owned))
        })
    };
    assert!(fake.ask_accessibility(&mut app, window));
    assert_eq!(label(&fake).as_deref(), Some("Terminal"));
    fake.send_app(&mut app, AppEvent::Command(READ_ONLY.to_owned()));
    run_until(&mut fake, &mut app, |fake, _| {
        label(fake).as_deref() == Some("Terminal, Read-Only")
    });
}

#[test]
fn a_read_only_pane_s_frame_shows_its_lock_at_its_top_right_corner() {
    let (mut fake, mut app, window) = super::scrollbars::drawn(Config::default(), idle());
    // The badge's squares, of their side at the window's scale.
    let badges = |fake: &Fake, app: &App| {
        let scale = fake.window(window).unwrap().size.scale;
        let side = (18.0 * scale).round() as u32;
        let shown = app.windows[&window].shown.as_ref().unwrap();
        shown
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Shapes(shapes) => Some(shapes),
                _ => None,
            })
            .flatten()
            .filter(|shape| shape.rect.width == side && shape.rect.height == side)
            .map(|shape| shape.rect)
            .collect::<Vec<_>>()
    };
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(badges(&fake, &app).is_empty());
    fake.send_app(&mut app, AppEvent::Command(READ_ONLY.to_owned()));
    let pane = app.focused(window).unwrap();
    assert!(app.workspace.pane(pane).unwrap().read_only());
    fake.send(&mut app, window, WindowEvent::Frame);
    let shown = badges(&fake, &app);
    assert_eq!(shown.len(), 1, "{shown:?}");
    // In the window's right half, near its top.
    let pixels = fake.window(window).unwrap().size.pixels;
    let (width, height) = (pixels.width as i32, pixels.height as i32);
    assert!(shown[0].x > width / 2, "{shown:?} of {width}");
    assert!(shown[0].y < height / 4, "{shown:?} of {height}");
    // Taken back, the lock goes.
    fake.send_app(&mut app, AppEvent::Command(READ_ONLY.to_owned()));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(badges(&fake, &app).is_empty());
}

/// A plugin whose command, `toggler.go`, runs the app's read-only command.
struct Toggler;

impl lokyr_kernel::plugins::Plugin for Toggler {
    fn activate(&mut self, cx: &mut lokyr_kernel::plugins::Cx<'_>) -> Result<(), Error> {
        cx.register_command(lokyr_kernel::commands::Command {
            name: "toggler.go".to_owned(),
            title: "Toggle".to_owned(),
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
        cx.run_command(READ_ONLY, Args::new())
    }
}

#[test]
fn a_plugin_makes_a_pane_read_only_and_the_user_alone_takes_that_back() {
    let mut fake = Fake::default();
    let mut app = app(Config::default(), quiet()).with_plugin("toggler", Box::new(Toggler));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    assert!(fake.send(&mut app, window, WindowEvent::Focused(true)));
    let pane = app.focused(window).unwrap();
    let read_only = |app: &App| app.workspace.pane(pane).unwrap().read_only();
    // A plugin's run of its own makes the pane read-only…
    app.run(&mut fake, "toggler.go", Args::new());
    assert!(read_only(&app));
    // …and takes that back never, however often it runs.
    app.run(&mut fake, "toggler.go", Args::new());
    assert!(read_only(&app));
    app.run(&mut fake, "toggler.go", Args::new());
    assert!(read_only(&app));
    // The same plugin's command, of the user's ask, as the palette or a key
    // runs it, takes it back.
    fake.send_app(&mut app, AppEvent::Command("toggler.go".to_owned()));
    assert!(!read_only(&app));
    // And the app's command of the menu as before.
    fake.send_app(&mut app, AppEvent::Command(READ_ONLY.to_owned()));
    assert!(read_only(&app));
    fake.send_app(&mut app, AppEvent::Command(READ_ONLY.to_owned()));
    assert!(!read_only(&app));
}

/// A plugin whose command, `pinger.ping`, emits its event, whose call runs
/// the app's read-only command: a call of no act of the user's, in the
/// turn of the user's command.
struct Pinger;

impl lokyr_kernel::plugins::Plugin for Pinger {
    fn activate(&mut self, cx: &mut lokyr_kernel::plugins::Cx<'_>) -> Result<(), Error> {
        cx.register_command(lokyr_kernel::commands::Command {
            name: "pinger.ping".to_owned(),
            title: "Ping".to_owned(),
            category: lokyr_kernel::commands::Category::View,
            capabilities: Vec::new(),
            params: Vec::new(),
            when: None,
        })?;
        cx.subscribe(&["pinger.pinged"])
    }

    fn on_command(
        &mut self,
        cx: &mut lokyr_kernel::plugins::Cx<'_>,
        _: &str,
        _: Args,
    ) -> Result<(), Error> {
        cx.emit(
            "pinger.pinged",
            "pinger/1",
            lokyr_kernel::plugins::Data::Nil,
        )
    }

    fn on_event(
        &mut self,
        cx: &mut lokyr_kernel::plugins::Cx<'_>,
        _: &[lokyr_kernel::plugins::Event],
    ) -> Result<(), Error> {
        cx.run_command(READ_ONLY, Args::new())
    }
}

#[test]
fn a_plugin_s_event_call_in_the_turn_of_the_user_s_command_takes_not_read_only_back() {
    let mut fake = Fake::default();
    let mut app = app(Config::default(), quiet()).with_plugin("pinger", Box::new(Pinger));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    assert!(fake.send(&mut app, window, WindowEvent::Focused(true)));
    let pane = app.focused(window).unwrap();
    let read_only = |app: &App| app.workspace.pane(pane).unwrap().read_only();
    // Of the plugin's own, its event's call makes the pane read-only.
    app.run(&mut fake, "pinger.ping", Args::new());
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(read_only(&app));
    // The user's command emits it, and the event's call, of no act of the
    // user's though it runs in the command's turn, takes nothing back.
    fake.send_app(&mut app, AppEvent::Command("pinger.ping".to_owned()));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(read_only(&app));
}

/// A plugin whose command, `typer.go`, presses `keys` in the focused pane,
/// one after the other, in one call.
struct Typer {
    keys: &'static [&'static str],
}

impl lokyr_kernel::plugins::Plugin for Typer {
    fn activate(&mut self, cx: &mut lokyr_kernel::plugins::Cx<'_>) -> Result<(), Error> {
        cx.register_command(lokyr_kernel::commands::Command {
            name: "typer.go".to_owned(),
            title: "Type".to_owned(),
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
        let pane = cx
            .focused_pane()
            .ok_or_else(|| Error::new(Code::NotFound, "no pane"))?;
        for keys in self.keys {
            cx.press_key(pane, keys)?;
        }
        Ok(())
    }
}

#[test]
fn a_plugin_s_keys_reach_a_read_only_pane_s_program_never_as_the_mode_that_bound_them_ends() {
    let program = shell("printf 'ready $ '; read typed; echo \"got:$typed\"; sleep 30");
    let mut fake = Fake::default();
    // Copy mode's keys, which its badge lets into the read-only pane, all
    // of one call: `q` ends the mode, so that `k` and Return, pressed
    // after it, go to the program, which the pane refuses them.
    let typer = Typer {
        keys: &["q", "k", "enter"],
    };
    let mut app = app(unpadded(), program).with_plugin("typer", Box::new(typer));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready $"));
    let pane = app.focused(window).unwrap();
    let read_only = |app: &App| app.workspace.pane(pane).unwrap().read_only();
    app.run(&mut fake, READ_ONLY, Args::new());
    assert!(read_only(&app));
    let badge = |app: &App| {
        app.windows[&window]
            .chrome
            .iter()
            .any(|view| view.plugin == "lokyr/copy-mode")
    };
    let press = |fake: &mut Fake, app: &mut App, code: KeyCode, plain: &str, mods: Modifiers| {
        fake.send(app, window, key_event(code, plain, mods, true));
        fake.send(app, window, key_event(code, plain, mods, false));
    };
    press(
        &mut fake,
        &mut app,
        KeyCode::KeyC,
        "c",
        Modifiers { shift: true, ..CMD },
    );
    run_until(&mut fake, &mut app, |_, app| badge(app));
    // The mode's own key runs its command, which ends it; the keys after
    // it reach no program.
    app.run(&mut fake, "typer.go", Args::new());
    run_until(&mut fake, &mut app, |_, app| !badge(app));
    // The user's own line, once the pane takes input again, is all that
    // the program reads.
    app.run(&mut fake, READ_ONLY, Args::new());
    assert!(!read_only(&app));
    press(&mut fake, &mut app, KeyCode::KeyZ, "z", Modifiers::NONE);
    fake.send(&mut app, window, typed(KeyCode::Enter, "\r", false));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "got:"));
    assert!(shows(&app, window, "got:z"), "{:?}", screen(&app, window));
}
