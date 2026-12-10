//! The cursor's lock while the pane with the keyboard hides what is typed,
//! as at a password's prompt: in place of the cursor's shape, of the window
//! that has the focus, and the frames that it takes.

use lokyr_kernel::commands::{Category, Command};
use lokyr_kernel::plugins::{Cx, Plugin};
use lokyr_render_core::CellBatch;

use super::*;

/// The app of `program`, which draws its frames and its cursor's layer.
fn drawn(program: Program) -> App {
    drawn_of(unpadded(), program)
}

/// The app of `config` and `program`, which draws its frames and its
/// cursor's layer.
fn drawn_of(config: Config, program: Program) -> App {
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    App::new(Some(drawing), config, None).with_program(program)
}

/// Starts `app`, its window focused, once it shows `ready`.
fn started(app: App) -> (Fake, App, WindowId) {
    started_of(app, true)
}

/// Starts `app`, its window focused, once it shows `ready`, its cursor on a
/// layer of its own where `layer` says so, else in the grid's cells.
fn started_of(mut app: App, layer: bool) -> (Fake, App, WindowId) {
    let mut fake = Fake::default();
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    let state = app.windows.get_mut(&window).unwrap();
    state.surface = Some(fakes::Surface::default());
    state.cursor_layer.surface = layer.then(fakes::Surface::default);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    settled(&mut fake, &mut app);
    (fake, app, window)
}

/// Runs the app until its windows ask for no frame.
fn settled(fake: &mut Fake, app: &mut App) {
    for _ in 0..4 {
        run_until(fake, app, |fake, _| {
            fake.windows()
                .all(|window| !fake.window(window).unwrap().frame_requested)
        });
    }
}

/// The cells that the cursor's layer of `window` drew last.
fn layer_cells(app: &App, window: WindowId) -> CellBatch {
    let surface = app.windows[&window].cursor_layer.surface.as_ref().unwrap();
    let list = surface
        .last
        .lock()
        .unwrap()
        .clone()
        .expect("the layer's frame");
    list.items
        .into_iter()
        .find_map(|item| match item {
            Item::Cells(cells) => Some(cells),
            _ => None,
        })
        .expect("the layer's cells")
}

/// The color of the lock that the cursor's layer of `window` shows, of no
/// shape and one glyph, if it shows it.
fn lock(app: &App, window: WindowId) -> Option<Color> {
    let cells = layer_cells(app, window);
    match (&cells.cursor, &cells.glyphs[..]) {
        (None, [lock]) => Some(lock.color),
        _ => None,
    }
}

/// The shape that the cursor's layer of `window` shows, if any.
fn shape(app: &App, window: WindowId) -> Option<CursorShape> {
    layer_cells(app, window).cursor.map(|cursor| cursor.shape)
}

#[test]
fn a_cursor_shows_a_lock_while_its_pane_hides_what_is_typed_and_its_shape_after() {
    let (mut fake, mut app, window) = started(drawn(shell(
        "printf 'ready '; stty -echo; printf 'Password: '; read line; stty echo; printf 'done '; sleep 30",
    )));
    // At the prompt, a lock, which the window keeps.
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "Password:")
    });
    settled(&mut fake, &mut app);
    let shown = lock(&app, window);
    assert!(shown.is_some(), "{:?}", layer_cells(&app, window));
    assert!(app.windows[&window].cursor_locked);
    // A window without the focus shows its hollow block, then the lock as
    // it has the focus again.
    fake.send(&mut app, window, WindowEvent::Focused(false));
    settled(&mut fake, &mut app);
    assert_eq!(shape(&app, window), Some(CursorShape::Hollow));
    assert!(!app.windows[&window].cursor_locked);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    settled(&mut fake, &mut app);
    assert_eq!(lock(&app, window), shown);
    // Typed and sent, the program shows the input again: the shape again.
    for key in [
        typed(KeyCode::KeyS, "s", false),
        typed(KeyCode::Enter, "\r", false),
    ] {
        fake.send(&mut app, window, key);
    }
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "done"));
    settled(&mut fake, &mut app);
    let cells = layer_cells(&app, window);
    let cursor = cells.cursor.expect("the cursor's shape");
    assert_eq!(cursor.shape, CursorShape::Block);
    // The lock was of the cursor's color.
    assert_eq!(shown, Some(cursor.color));
    assert!(!app.windows[&window].cursor_locked);
}

#[test]
fn a_silent_change_of_the_hidden_input_asks_for_a_frame_as_it_is_looked_at_and_none_at_rest() {
    let folder =
        std::env::temp_dir().join(format!("lokyr-app-password-lock-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let (go, done) = (folder.join("go"), folder.join("done"));
    // The input hidden at the test's word, of no output.
    let (mut fake, mut app, window) = started(drawn(shell(&format!(
        "printf 'ready '; while [ ! -e '{}' ]; do sleep 0.01; done; stty -echo; : > '{}'; sleep 30",
        go.display(),
        done.display()
    ))));
    assert_eq!(shape(&app, window), Some(CursorShape::Block));
    let asked = |fake: &Fake| fake.window(window).unwrap().frames_asked;
    let before = asked(&fake);
    std::fs::write(&go, "").unwrap();
    run_until(&mut fake, &mut app, |_, _| done.exists());
    settled(&mut fake, &mut app);
    // No output told it: no frame yet, and the shape still.
    assert_eq!(asked(&fake), before);
    assert_eq!(shape(&app, window), Some(CursorShape::Block));
    // A look at the protected input, as after an output's frame or before
    // a key, asks for the frame that shows the lock, beside the one of the
    // tab's mark of the protected input.
    app.settle_secure_input(&mut fake);
    assert!(fake.window(window).unwrap().frame_requested);
    settled(&mut fake, &mut app);
    assert!(
        lock(&app, window).is_some(),
        "{:?}",
        layer_cells(&app, window)
    );
    // Looked at again, or left at rest, it asks for no frame more.
    let shown = asked(&fake);
    app.settle_secure_input(&mut fake);
    let rest = Instant::now() + Duration::from_millis(200);
    run_until(&mut fake, &mut app, |_, _| Instant::now() >= rest);
    assert_eq!(asked(&fake), shown);
    let _ = std::fs::remove_dir_all(&folder);
}

/// A plugin that holds the cursor of the pane with the keyboard, as a mode
/// of the keyboard's over the scrollback does: `holder.hold` shows its own at
/// the terminal's cursor, `holder.let-go` gives the terminal's back.
struct Holder;

impl Plugin for Holder {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        for name in ["holder.hold", "holder.let-go"] {
            cx.register_command(Command {
                name: name.to_owned(),
                title: name.to_owned(),
                category: Category::View,
                capabilities: Vec::new(),
                params: Vec::new(),
                when: None,
            })?;
        }
        Ok(())
    }

    fn on_command(&mut self, cx: &mut Cx<'_>, name: &str, _: Args) -> Result<(), Error> {
        let pane = cx.focused_pane().expect("a focused pane");
        let at = match name {
            "holder.hold" => cx.cursor_cell(pane)?,
            _ => None,
        };
        cx.show_cursor(pane, at)
    }
}

#[test]
fn a_cursor_that_a_plugin_holds_keeps_its_shape_while_the_input_is_hidden() {
    let app = drawn(shell(
        "printf 'ready '; stty -echo; printf 'Password: '; sleep 30",
    ))
    .with_plugin("lokyr/holder", Box::new(Holder));
    let (mut fake, mut app, window) = started(app);
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "Password:")
    });
    settled(&mut fake, &mut app);
    assert!(
        lock(&app, window).is_some(),
        "{:?}",
        layer_cells(&app, window)
    );
    // The plugin's cursor, a block, in place of the lock.
    fake.send_app(&mut app, AppEvent::Command("holder.hold".to_owned()));
    run_until(&mut fake, &mut app, |_, app| {
        app.pane(window)
            .terminal()
            .is_some_and(|terminal| terminal.held_cursor().is_some())
    });
    settled(&mut fake, &mut app);
    assert_eq!(shape(&app, window), Some(CursorShape::Block));
    assert!(!app.windows[&window].cursor_locked);
    // A look at the protected input meanwhile asks for no frame.
    app.settle_secure_input(&mut fake);
    assert!(!fake.window(window).unwrap().frame_requested);
    // Given back, the lock again.
    fake.send_app(&mut app, AppEvent::Command("holder.let-go".to_owned()));
    run_until(&mut fake, &mut app, |_, app| {
        app.pane(window)
            .terminal()
            .is_some_and(|terminal| terminal.held_cursor().is_none())
    });
    settled(&mut fake, &mut app);
    assert!(
        lock(&app, window).is_some(),
        "{:?}",
        layer_cells(&app, window)
    );
}

#[test]
fn a_cursor_of_the_grid_s_cells_shows_the_lock_too() {
    let (mut fake, mut app, window) = started_of(
        drawn(shell(
            "printf 'ready '; stty -echo; printf 'Password: '; read line; stty echo; printf 'done '; sleep 30",
        )),
        false,
    );
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "Password:")
    });
    settled(&mut fake, &mut app);
    let grid = |app: &App| {
        let surface = app.windows[&window].surface.as_ref().unwrap();
        let list = surface
            .last
            .lock()
            .unwrap()
            .clone()
            .expect("the window's frame");
        list.items
            .into_iter()
            .find_map(|item| match item {
                Item::Cells(cells) => Some(cells),
                _ => None,
            })
            .expect("the pane's cells")
    };
    // In place of the block, a glyph at the cell after the prompt.
    let (column, row) = {
        let cursor = app.pane(window).snapshot().cursor();
        (cursor.position.x, cursor.position.y)
    };
    let cells = grid(&app);
    assert!(cells.cursor.is_none(), "{:?}", cells.cursor);
    assert!(
        cells
            .glyphs
            .iter()
            .any(|glyph| (glyph.column, glyph.row) == (column, row)),
        "{:?}",
        cells.glyphs
    );
    // Sent, the block again.
    fake.send(&mut app, window, typed(KeyCode::Enter, "\r", false));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "done"));
    settled(&mut fake, &mut app);
    assert_eq!(
        grid(&app).cursor.map(|cursor| cursor.shape),
        Some(CursorShape::Block)
    );
}

#[test]
fn an_hdr_cursor_s_lock_is_as_bright_as_its_shape_and_the_text_under_its_shape_as_it_was() {
    let mut config = unpadded();
    config.cursor.hdr = true;
    config.cursor.hdr_brightness = 4.0.try_into().unwrap();
    let (mut fake, mut app, window) = started(drawn_of(
        config,
        shell(
            "printf 'ready '; stty -echo; printf 'Password: '; read line; stty echo; printf 'done X\\033[D'; sleep 30",
        ),
    ));
    fake.set_screen_headroom(16.0);
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "Password:")
    });
    fake.send(&mut app, window, WindowEvent::Frame);
    settled(&mut fake, &mut app);
    let lock = lock(&app, window).expect("the lock");
    // Sent, the block over `X`, of the cursor's color past white, as the
    // lock was, and `X` of the cursor's text color as without the headroom.
    fake.send(&mut app, window, typed(KeyCode::Enter, "\r", false));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "done X"));
    settled(&mut fake, &mut app);
    let bright = layer_cells(&app, window);
    app.config.cursor.hdr = false;
    fake.send(&mut app, window, WindowEvent::Frame);
    settled(&mut fake, &mut app);
    let plain = layer_cells(&app, window);
    let (bright_cursor, plain_cursor) = (bright.cursor.unwrap(), plain.cursor.unwrap());
    let factor = 4.0_f32.powf(1.0 / 2.2);
    assert!(
        (bright_cursor.color.red - plain_cursor.color.red * factor).abs() < 1e-5,
        "{bright_cursor:?}"
    );
    assert_eq!(lock, bright_cursor.color);
    let under = |cells: &CellBatch| {
        cells
            .glyphs
            .iter()
            .map(|glyph| glyph.color)
            .collect::<Vec<_>>()
    };
    assert_eq!(under(&bright).len(), 1);
    assert_eq!(under(&bright), under(&plain));
}
