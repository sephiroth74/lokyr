//! The tests of the windows' frames, their cursors' and blinking text's layers, and the grid's geometry.

use lokyr_kernel::workspace::{Direction, Environment, Layout, Pane, Settings, Side};
use lokyr_platform_core::{LayerPlace, Slide};
use lokyr_render_core::CellBatch;

use super::*;
use crate::app::frame::{Gap, pane_rects};

/// A program that shows `hello world` and `second line`, then `ready`.
fn selecting_program() -> Program {
    shell("stty raw -echo; printf 'hello world\\r\\nsecond line\\r\\n'; echo ready; cat -v")
}

#[test]
fn a_window_without_a_layer_draws_nothing() {
    let (mut fake, mut app) = started();
    let window = fake.windows().next().unwrap();
    assert!(app.windows[&window].surface.is_none());
    let size = WindowSize::new(
        Size {
            width: 900.0,
            height: 600.0,
        },
        1.0,
    );
    assert!(fake.send(&mut app, window, WindowEvent::Resized(size)));
    assert!(fake.send(&mut app, window, WindowEvent::ScaleChanged(size)));
    fake.send_app(&mut app, AppEvent::AppearanceChanged(Appearance::Dark));
    assert_eq!(fake.windows().count(), 1);
}

#[test]
fn a_wake_asks_for_the_frames_of_the_panes_that_woke_it() {
    let (mut fake, mut app) = started();
    let window = fake.windows().next().unwrap();
    if fake.window(window).unwrap().frame_requested {
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    // A wake of nothing that changed asks for nothing.
    fake.send_app(&mut app, AppEvent::Wake);
    assert!(!fake.window(window).unwrap().frame_requested);
    let pane = app.focused(window).unwrap();
    app.pane_wakes[&pane].wake();
    fake.send_app(&mut app, AppEvent::Wake);
    assert!(fake.window(window).unwrap().frame_requested);
    assert!(fake.send(&mut app, window, WindowEvent::Frame));
    assert!(!fake.window(window).unwrap().frame_requested);
}

#[test]
fn the_focused_window_s_cursor_blinks_on_its_timer() {
    let (mut fake, mut app, window) = focused();
    let timers: Vec<_> = fake.timers().collect();
    assert_eq!(timers.len(), 1);
    let (timer, at) = timers[0];
    assert_eq!(app.blink_timer, Some((timer, at)));
    // The timer asks the window for the frame of the change.
    assert_eq!(fake.fire_timers(&mut app, at), 1);
    assert_eq!(app.blink_timer, None);
    assert!(fake.window(window).unwrap().frame_requested);
    // Off, then on, as the clock goes.
    let now = at;
    assert_eq!(
        app.cursor(&mut fake, window, now).map(|(shape, _)| shape),
        None
    );
    assert_eq!(
        app.cursor(&mut fake, window, now + cursor::BLINK_INTERVAL)
            .map(|(shape, _)| shape),
        Some(CursorShape::Block)
    );
    assert_eq!(fake.timers().count(), 1);
}

#[test]
fn blinking_stops_on_after_its_timeout() {
    let (mut fake, mut app, window) = focused();
    let later = Instant::now() + cursor::BLINK_TIMEOUT;
    assert_eq!(
        app.cursor(&mut fake, window, later).map(|(shape, _)| shape),
        Some(CursorShape::Block)
    );
    assert!(!app.windows[&window].blinking);
    // Its last timer asks for no frame.
    let fired = fake.fire_timers(&mut app, later + cursor::BLINK_TIMEOUT);
    assert_eq!(fired, 1);
    assert!(!fake.window(window).unwrap().frame_requested);
    assert_eq!(fake.timers().count(), 0);
}

#[test]
fn a_window_without_the_focus_shows_a_hollow_block_that_does_not_blink() {
    let (mut fake, mut app, window) = focused();
    assert!(fake.send(&mut app, window, WindowEvent::Focused(false)));
    let now = Instant::now();
    for millis in [0, 600, 1200] {
        let at = now + std::time::Duration::from_millis(millis);
        assert_eq!(
            app.cursor(&mut fake, window, at).map(|(shape, _)| shape),
            Some(CursorShape::Hollow)
        );
    }
    assert!(!app.windows[&window].blinking);
}

#[test]
fn a_cursor_on_its_layer_blinks_without_a_timer_but_its_end() {
    let mut fake = Fake::default();
    let mut config = Config::default();
    config.cursor.smooth_blink = cursor::SmoothBlink::Breathing;
    let mut app = app(config, quiet());
    app.layers = true;
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, WindowEvent::Frame);
    let now = Instant::now();
    let (shape, blink) = app.cursor(&mut fake, window, now).unwrap();
    assert_eq!(shape, CursorShape::Block);
    // Breathing's, from the clock's start, which the layer runs.
    let blink = blink.expect("a blink");
    let millis = Duration::from_millis;
    assert_eq!(
        (blink.visible, blink.fade_out, blink.hidden, blink.fade_in),
        (millis(500), millis(900), millis(500), millis(900))
    );
    assert_eq!(
        (blink.fade_out_curve, blink.fade_in_curve),
        (Easing::EaseInOut, Easing::EaseInOut)
    );
    let since = app.windows[&window].blink.since();
    assert_eq!(blink.start, since);
    // One timer alone, of the blinking's end.
    let timers: Vec<Instant> = fake.timers().map(|(_, at)| at).collect();
    assert_eq!(timers, [since + cursor::BLINK_TIMEOUT]);
    // At its end, a frame, and the cursor steady, without a timer.
    assert_eq!(fake.fire_timers(&mut app, timers[0]), 1);
    assert!(fake.window(window).unwrap().frame_requested);
    let (_, blink) = app.cursor(&mut fake, window, timers[0]).unwrap();
    assert_eq!(blink, None);
    assert_eq!(fake.timers().count(), 0);
    // Off switches, on and off for the interval each.
    app.config.cursor.smooth_blink = cursor::SmoothBlink::Off;
    app.windows
        .get_mut(&window)
        .unwrap()
        .blink
        .restart(Instant::now());
    let (_, blink) = app.cursor(&mut fake, window, Instant::now()).unwrap();
    let blink = blink.expect("a blink");
    assert_eq!((blink.visible, blink.hidden), (millis(500), millis(500)));
    assert_eq!(
        (blink.fade_out, blink.fade_in),
        (Duration::ZERO, Duration::ZERO)
    );
    // Without the focus, a hollow block, steady.
    fake.send(&mut app, window, WindowEvent::Focused(false));
    let (shape, blink) = app.cursor(&mut fake, window, Instant::now()).unwrap();
    assert_eq!((shape, blink), (CursorShape::Hollow, None));
}

#[test]
fn a_new_font_has_the_layers_draw_their_cells_again() {
    let mut drawing = Drawing::new(FontConfig::default()).unwrap();
    assert_eq!(drawing.fonts, 1);
    drawing.set_font(FontConfig::default()).unwrap();
    assert_eq!(drawing.fonts, 2);
}

#[test]
fn blinking_text_on_its_layer_blinks_without_a_timer_but_its_end() {
    // A cursor that does not blink, and a smooth blink, which the text
    // does not take.
    let mut config = Config::default();
    config.cursor.blink = false;
    config.cursor.smooth_blink = cursor::SmoothBlink::Breathing;
    let mut fake = Fake::default();
    let mut app = app(config, shell("printf '\\033[5mblink\\033[0m'; sleep 10"));
    app.layers = true;
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| row(app, window, 0) == "blink");
    fake.send(&mut app, window, WindowEvent::Frame);
    // The grid hides it, and its layer switches it at the interval, from
    // the clock's start.
    let (shown, blink) = app.text_blink(&mut fake, window, Instant::now());
    assert!(!shown);
    let blink = blink.expect("a blink");
    let since = app.windows[&window].blink.since();
    assert_eq!(blink.start, since);
    let interval = cursor::BLINK_INTERVAL;
    assert_eq!((blink.visible, blink.hidden), (interval, interval));
    assert_eq!(
        (blink.fade_out, blink.fade_in),
        (Duration::ZERO, Duration::ZERO)
    );
    // One timer alone, of the blinking's end; at its end, a frame, and
    // the text in the grid, steady.
    let (timer, at) = app.blink_timer.expect("the blinking's timer");
    assert_eq!(at, since + cursor::BLINK_TIMEOUT);
    fake.send_app(&mut app, AppEvent::Timer(timer));
    assert!(fake.window(window).unwrap().frame_requested);
    assert_eq!(app.text_blink(&mut fake, window, at), (true, None));
    assert_eq!(app.blink_timer, None);
    // Without the focus, steady.
    app.windows
        .get_mut(&window)
        .unwrap()
        .blink
        .restart(Instant::now());
    fake.send(&mut app, window, WindowEvent::Focused(false));
    let unfocused = app.text_blink(&mut fake, window, Instant::now());
    assert_eq!(unfocused, (true, None));
}

#[test]
fn the_configuration_gives_the_cursor_s_shape_and_blinking() {
    let mut fake = Fake::default();
    let mut config = Config::default();
    config.cursor = CursorConfig {
        shape: cursor::Shape::Bar,
        blink: false,
        ..CursorConfig::default()
    };
    let mut app = app(config, quiet());
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let half = Instant::now() + cursor::BLINK_INTERVAL + cursor::BLINK_INTERVAL / 2;
    assert_eq!(
        app.cursor(&mut fake, window, half).map(|(shape, _)| shape),
        Some(CursorShape::Bar)
    );
    assert_eq!(fake.timers().count(), 0);
}

#[test]
fn a_window_that_does_not_show_draws_nothing_until_it_shows() {
    let (mut fake, mut app, window) = started_with(shell(
        "stty raw -echo; echo ready; head -c 1 >/dev/null; echo more; cat",
    ));
    fake.send(&mut app, window, WindowEvent::Frame);
    // Hidden and shown again without a frame asked meanwhile, it draws
    // anew, as it let its drawables go.
    fake.send(&mut app, window, WindowEvent::Occluded(true));
    fake.send(&mut app, window, WindowEvent::Occluded(false));
    assert!(fake.send(&mut app, window, WindowEvent::Frame));
    assert!(!fake.window(window).unwrap().frame_requested);
    fake.send(&mut app, window, WindowEvent::Occluded(true));
    fake.send(&mut app, window, WindowEvent::Occluded(false));
    assert!(fake.window(window).unwrap().frame_requested);
    fake.send(&mut app, window, WindowEvent::Frame);
    fake.send(&mut app, window, WindowEvent::Occluded(true));
    assert!(app.windows[&window].occluded);
    // Output asks for a frame, which waits.
    fake.send(&mut app, window, key());
    let pause = Instant::now() + Duration::from_millis(300);
    run_until(&mut fake, &mut app, |_, _| Instant::now() > pause);
    let shown = fake.window(window).unwrap();
    assert!(!shown.frame_requested && shown.frame_held);
    // Shown again, it draws.
    fake.send(&mut app, window, WindowEvent::Occluded(false));
    assert!(!app.windows[&window].occluded);
    assert!(fake.window(window).unwrap().frame_requested);
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "more"));
}

#[test]
fn the_grid_starts_below_the_titlebar() {
    let mut fake = Fake::default();
    fake.set_bar(14.0);
    let mut app = app(unpadded(), selecting_program());
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    // The size asked for is below the bar, whose height the grid leaves.
    let size = fake.window(window).unwrap().size;
    assert_eq!(size.points.height, 510.0);
    let grid = app.pane(window).grid();
    assert_eq!((grid.columns, grid.rows), (200, 62));
    // The cells start below it.
    let below = |col: u16, row: u16| Point {
        y: cell(col, row).y + 14.0,
        ..cell(col, row)
    };
    fake.send(
        &mut app,
        window,
        click(true, below(8, 0), Modifiers::NONE, 2),
    );
    fake.send(
        &mut app,
        window,
        click(false, below(8, 0), Modifiers::NONE, 2),
    );
    assert_eq!(selected_text(&app, window).as_deref(), Some("world"));
    fake.send(
        &mut app,
        window,
        click(true, below(3, 1), Modifiers::NONE, 2),
    );
    fake.send(
        &mut app,
        window,
        click(false, below(3, 1), Modifiers::NONE, 2),
    );
    assert_eq!(selected_text(&app, window).as_deref(), Some("second"));
    // Over the bar, the first row.
    fake.send(
        &mut app,
        window,
        click(true, cell(8, 0), Modifiers::NONE, 2),
    );
    fake.send(
        &mut app,
        window,
        click(false, cell(8, 0), Modifiers::NONE, 2),
    );
    assert_eq!(selected_text(&app, window).as_deref(), Some("world"));
    // An opaque bar covers the bar's pixels, of the background.
    let background = Color::from_rgb8(1, 2, 3);
    let Some(Item::Rect { rect, color }) = bar_item(size, background, 0) else {
        panic!("a bar");
    };
    assert_eq!((rect.x, rect.y, rect.width, rect.height), (0, 0, 1600, 28));
    assert_eq!(color, background.with_alpha(1.0));
    assert!(bar_item(points(400.0, 300.0), background, 0).is_none());
    // Past a sidebar, which runs through it, the rest of it.
    let Some(Item::Rect { rect, .. }) = bar_item(size, background, 400) else {
        panic!("a bar past the sidebar");
    };
    assert_eq!((rect.x, rect.width), (400, 1200));
    assert!(bar_item(size, background, 1600).is_none());
}

#[test]
fn a_window_takes_the_appearance_of_its_background_where_it_is_not_the_app_s() {
    let gray = |level: u8| Color::from_rgb8(level, level, level);
    assert_eq!(appearance_over(gray(250), Appearance::Light), None);
    assert_eq!(
        appearance_over(gray(250), Appearance::Dark),
        Some(Appearance::Light)
    );
    assert_eq!(
        appearance_over(gray(30), Appearance::Light),
        Some(Appearance::Dark)
    );
    assert_eq!(appearance_over(gray(30), Appearance::Dark), None);
    // Past the luminance where black and white contrast alike, about
    // 118 of 255.
    assert_eq!(
        appearance_over(gray(124), Appearance::Dark),
        Some(Appearance::Light)
    );
    assert_eq!(
        appearance_over(gray(112), Appearance::Light),
        Some(Appearance::Dark)
    );
}

#[test]
fn the_grid_fits_the_window_less_its_padding() {
    let (mut fake, mut app, path) = with_file("padding", "[window]\npadding-x = 10\n");
    // 1600 by 1000 pixels, less 20 at the left and the right and 8 at
    // the top and the bottom.
    let grid = app.grid(&fake, points(800.0, 500.0));
    assert_eq!((grid.columns, grid.rows), (195, 61));
    // A window smaller than its padding keeps a cell.
    let grid = app.grid(&fake, points(15.0, 5.0));
    assert_eq!((grid.columns, grid.rows), (1, 1));
    // The input method's candidates go at the cursor's cell, within the
    // padding.
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Frame);
    let (origin, _) = fake.window(window).unwrap().text_area.unwrap();
    assert_eq!((origin.x, origin.y), (10.0, 4.0));
    // A reloaded padding gives the grid that it leaves: of a window of
    // 100 columns and 30 rows with their padding, 420 points by 248, the
    // gutter keeping 4 points at the left and the right.
    std::fs::write(&path, "[window]\npadding-x = 0\npadding-y = 0\n").unwrap();
    change(&mut fake, &mut app);
    assert!(fake.window(window).unwrap().frame_requested);
    fake.send(&mut app, window, WindowEvent::Frame);
    settle(&mut fake, &mut app, window);
    let snapshot = app.pane(window).snapshot();
    assert_eq!((snapshot.cols(), snapshot.rows()), (103, 31));
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn the_gutter_takes_a_padding_of_4_points_at_least() {
    let config = |text: &str| Config::parse(text, std::path::Path::new("config.toml")).unwrap();
    // 1600 by 1000 pixels, less 8 at the left and the right for the gutter.
    let mut gutter = app(config("[window]\npadding-x = 0\npadding-y = 0\n"), quiet());
    let grid = gutter.grid(&Fake::default(), points(800.0, 500.0));
    assert_eq!((grid.columns, grid.rows), (198, 62));
    // A wider padding stays as it is.
    let mut wide = app(config("[window]\npadding-x = 10\npadding-y = 0\n"), quiet());
    assert_eq!(
        wide.grid(&Fake::default(), points(800.0, 500.0)).columns,
        195
    );
    let mut none = app(
        config("[window]\npadding-x = 0\npadding-y = 0\ngutter = false\n"),
        quiet(),
    );
    assert_eq!(
        none.grid(&Fake::default(), points(800.0, 500.0)).columns,
        200
    );
}

#[test]
fn a_translucent_background_makes_the_window_translucent() {
    let (mut fake, mut reloaded, path) = with_file("translucent", "");
    let window = fake.windows().next().unwrap();
    let backdrop = |fake: &mut Fake, app: &mut App| {
        fake.send(app, window, WindowEvent::Frame);
        fake.window(window)
            .unwrap()
            .translucent
            .map(|backdrop| (backdrop.color, backdrop.blur))
    };
    assert_eq!(backdrop(&mut fake, &mut reloaded), None);
    std::fs::write(
        &path,
        "[window]\nbackground-opacity = 0.9\nbackground-blur = 20\n",
    )
    .unwrap();
    change(&mut fake, &mut reloaded);
    // A clear backdrop, of the blur, and the frame's background the
    // terminal's default one, of the light variant, of the opacity, which
    // the frame draws under the whole window.
    let drawn = |app: &App| {
        app.windows[&window]
            .shown
            .as_ref()
            .map(|shown| shown.background)
    };
    let of = |rgb: lokyr_vt_core::page::Rgb| Color::from_rgb8(rgb.r, rgb.g, rgb.b).with_alpha(0.9);
    assert_eq!(backdrop(&mut fake, &mut reloaded), Some(([0.0; 4], 20.0)));
    // The app of no drawing draws no frame, which the panels' tests draw.
    assert_eq!(drawn(&reloaded), None);
    let _ = of;
    // A blur alone, of an opaque background, leaves the window opaque.
    std::fs::write(&path, "[window]\nbackground-blur = 20\n").unwrap();
    change(&mut fake, &mut reloaded);
    assert_eq!(backdrop(&mut fake, &mut reloaded), None);
    std::fs::write(&path, "[window]\nbackground-opacity = 0.5\n").unwrap();
    change(&mut fake, &mut reloaded);
    let blur = backdrop(&mut fake, &mut reloaded).map(|(_, blur)| blur);
    assert_eq!(blur, Some(0.0));
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
    // A window opens as the config says.
    let mut config = Config::default();
    config.window.background_opacity = 0.8.try_into().unwrap();
    config.window.background_blur = 12.0.try_into().unwrap();
    let mut fake = Fake::default();
    let mut app = app(config, quiet());
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    let opened = fake.window(window).unwrap().translucent;
    assert_eq!(opened.map(|backdrop| backdrop.blur), Some(12.0));
}

#[test]
fn a_resize_shows_the_grid_s_size_until_a_moment_after_it_ends() {
    let (mut fake, mut app) = started_without_plugins();
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Frame);
    let label = |app: &App| app.windows[&window].size_label;
    // The first frame shows none.
    assert_eq!(label(&app), None);
    // A live resize that changes the grid shows it, while it lasts.
    fake.send(&mut app, window, WindowEvent::LiveResize(true));
    assert!(app.windows[&window].live_resize);
    fake.send(&mut app, window, WindowEvent::Resized(points(400.0, 300.0)));
    let until = label(&app).expect("the label");
    let (timer, at) = app.label_timer.expect("its timer");
    assert_eq!(at, until);
    // Its timer, within the live resize, leaves it.
    fake.send_app(&mut app, AppEvent::Timer(timer));
    assert_eq!(label(&app), Some(until));
    // Its end keeps it a moment more, then takes it away, with a frame.
    let ended = Instant::now();
    fake.send(&mut app, window, WindowEvent::LiveResize(false));
    let until = label(&app).expect("the label");
    assert!(until >= ended + size_label::HOLD);
    let (_, at) = app.label_timer.expect("its timer");
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(!fake.window(window).unwrap().frame_requested);
    // The cursor's blinking has a timer of its own before it.
    assert!(fake.fire_timers(&mut app, at) >= 1);
    assert_eq!(label(&app), None);
    assert_eq!(app.label_timer, None);
    assert!(fake.window(window).unwrap().frame_requested);
    // A resize of the same grid shows none.
    fake.send(&mut app, window, WindowEvent::Resized(points(401.0, 301.0)));
    assert_eq!(label(&app), None);
}

#[test]
fn the_keyboard_moved_between_panes_of_other_sizes_shows_no_size() {
    let (mut fake, mut app, window) = super::scrollbars::drawn(unpadded(), quiet());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, WindowEvent::Frame);
    let label = |app: &App| app.windows[&window].size_label;
    let active = |app: &App| app.workspace.active_pane(app.windows[&window].window);
    // Two panes side by side, of grids of other widths.
    let first = active(&app);
    let mut args = Args::new();
    args.insert("direction".to_owned(), Value::String("right".to_owned()));
    app.run(&mut fake, "splits.split", args);
    run_until(&mut fake, &mut app, |_, app| {
        app.windows[&window].views.len() == 2 && active(app) != first
    });
    fake.send(&mut app, window, WindowEvent::Frame);
    let grids: Vec<(u16, u16)> = app.windows[&window]
        .views
        .iter()
        .map(|view| (view.grid.columns, view.grid.rows))
        .collect();
    assert_ne!(grids[0], grids[1]);
    assert_eq!(label(&app), None);
    // The keyboard to the other pane and back: no size shows.
    for _ in 0..2 {
        let before = active(&app);
        app.run(&mut fake, "splits.focus-next", Args::new());
        run_until(&mut fake, &mut app, |_, app| active(app) != before);
        fake.send(&mut app, window, WindowEvent::Frame);
        assert_eq!(label(&app), None);
    }
    // A resize that changes the grid of the pane with the keyboard shows
    // its size.
    fake.send(&mut app, window, WindowEvent::Resized(points(400.0, 300.0)));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(label(&app).is_some());
}

#[test]
fn a_live_resize_draws_once_a_refresh() {
    let (mut fake, mut app) = started_without_plugins();
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::LiveResize(true));
    // A frame drawn within this refresh: the display's frame, and a step
    // within half of it, wait for the next, as a second frame within the
    // transaction's commit would wait a second for a drawable.
    // Each draw's time set right before the event that reads it, as a slow
    // machine's own steps between them would take part of the refresh.
    let drawn = |app: &mut App, ago: u64| {
        app.windows.get_mut(&window).unwrap().drawn_at =
            Some(Instant::now() - Duration::from_millis(ago));
    };
    // The grid that a frame lays out, which a draw changes.
    let laid_out = |app: &App| app.windows[&window].views[0].grid;
    let before = laid_out(&app);
    drawn(&mut app, 0);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(fake.window(window).unwrap().frame_requested);
    drawn(&mut app, 0);
    fake.send(&mut app, window, WindowEvent::Resized(points(400.0, 300.0)));
    assert_eq!(laid_out(&app), before);
    assert!(fake.window(window).unwrap().frame_requested);
    // Past half the refresh, a step draws at once, in its own transaction,
    // where the display's frame, within the refresh, waits for the next.
    drawn(&mut app, 12);
    fake.send(&mut app, window, WindowEvent::Resized(points(420.0, 310.0)));
    assert_ne!(laid_out(&app), before);
    let before = laid_out(&app);
    drawn(&mut app, 12);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(laid_out(&app), before);
    assert!(fake.window(window).unwrap().frame_requested);
    // A refresh later, it draws at once, and so does the display's frame.
    drawn(&mut app, 50);
    fake.send(&mut app, window, WindowEvent::Resized(points(400.0, 300.0)));
    assert_ne!(laid_out(&app), before);
    drawn(&mut app, 50);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(!fake.window(window).unwrap().frame_requested);
    // Out of a live resize, a frame draws whenever it comes.
    fake.send(&mut app, window, WindowEvent::LiveResize(false));
    drawn(&mut app, 0);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(!fake.window(window).unwrap().frame_requested);
}

#[test]
fn a_live_resize_gives_its_grids_with_their_signals_at_the_pace() {
    let (mut fake, mut app) = started();
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Frame);
    let shown = |app: &App| (app.pane(window).grid(), app.pane(window).told());
    let laid_out = |app: &App| app.windows[&window].views[0].grid;
    // The first step gives the terminal its grid and the program its
    // signal, together.
    fake.send(&mut app, window, WindowEvent::LiveResize(true));
    let told = Instant::now();
    fake.send(&mut app, window, WindowEvent::Resized(points(400.0, 300.0)));
    let first = laid_out(&app);
    assert_eq!(shown(&app), (first, first));
    // Whether the steps below came within the pace of that signal, as the
    // app reads the clock: a runner that stalls past it gives the grid at
    // once, as it should.
    let within = || told.elapsed() < RESIZE_PACE;
    // A step within the pace leaves the terminal as it was, whose prompt
    // the program has not drawn again yet.
    let earlier = Instant::now() - Duration::from_millis(50);
    app.windows.get_mut(&window).unwrap().drawn_at = Some(earlier);
    fake.send(&mut app, window, WindowEvent::Resized(points(500.0, 360.0)));
    let second = laid_out(&app);
    assert_ne!(second, first);
    if within() {
        assert_eq!(shown(&app), (first, first));
    }
    // Its end gives the terminal the last with the program's signal,
    // within the pace, the terminal as it was until then, so that its
    // prompt clears as the program learns of it.
    fake.send(&mut app, window, WindowEvent::LiveResize(false));
    if within() {
        assert_eq!(shown(&app), (first, first));
    }
    fake.fire_timers(&mut app, Instant::now() + RESIZE_PACE);
    assert_eq!(shown(&app), (second, second));
}

#[test]
fn a_synchronized_update_shows_whole() {
    let mut fake = Fake::default();
    let script = "printf 'before\\r\\n'; sleep 0.3; printf '\\033[?2026hhalf'; sleep 0.5; \
                  printf ' done\\033[?2026l'; sleep 10";
    let mut app = app(Config::default(), shell(script));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    let mut seen = Vec::new();
    run_until(&mut fake, &mut app, |_, app| {
        let shown = row(app, window, 1);
        if seen.last() != Some(&shown) {
            seen.push(shown.clone());
        }
        shown == "half done"
    });
    assert!(!seen.iter().any(|shown| shown == "half"), "{seen:?}");
    assert_eq!(row(&app, window, 0), "before");
}

#[test]
fn output_starts_the_blinking_again() {
    let mut fake = Fake::default();
    let mut app = app(Config::default(), shell("sleep 1; printf x; sleep 10"));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let focused = app.windows[&window].blink.since();
    run_until(&mut fake, &mut app, |_, app| row(app, window, 0) == "x");
    // The frame that read the output, after the focus, started the
    // blinking again: past the focus's timeout, the cursor still blinks, as
    // its timeout counts from that frame. Of the times that the app took,
    // whatever a slow machine's start and frames take.
    let output = app.windows[&window].blink.since();
    assert!(output > focused, "{focused:?} {output:?}");
    let later = focused + cursor::BLINK_TIMEOUT + (output - focused) / 2;
    app.cursor(&mut fake, window, later).map(|(shape, _)| shape);
    assert!(app.windows[&window].blinking);
}

#[test]
fn blinking_text_keeps_the_blinking_s_timer_in_the_focused_window() {
    // A cursor that does not blink, over text that does.
    let config = |text_blink: bool| {
        let mut config = Config::default();
        config.cursor.blink = false;
        config.text.blink = text_blink;
        config
    };
    let script = "printf '\\033[5mblink\\033[0m'; sleep 10";
    for (text_blink, focused, timer) in [
        (true, true, true),
        (false, true, false),
        (true, false, false),
    ] {
        let mut fake = Fake::default();
        let mut app = app(config(text_blink), shell(script));
        fake.start(&mut app);
        let window = fake.windows().next().unwrap();
        fake.send(&mut app, window, WindowEvent::Focused(focused));
        run_until(&mut fake, &mut app, |_, app| row(app, window, 0) == "blink");
        fake.send(&mut app, window, WindowEvent::Frame);
        assert_eq!(app.blink_timer.is_some(), timer, "{text_blink} {focused}");
        assert_eq!(app.windows[&window].blinking, timer);
    }
}

#[test]
fn a_pane_s_output_asks_for_its_own_window_s_frame_alone() {
    let (mut fake, mut app, first) = started_running(idle());
    fake.send_app(&mut app, AppEvent::Command(NEW_WINDOW.to_owned()));
    let second = fake.windows().find(|&window| window != first).unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        screen(app, second)
            .iter()
            .any(|line| line.contains("ready"))
    });
    // Both windows settle, their frames drawn, until neither has asked
    // for one for 200 ms, as a title of the first's that the system
    // tells late would ask for one.
    let (mut quiet, settling) = (Instant::now(), Instant::now());
    while quiet.elapsed() < Duration::from_millis(200) {
        assert!(
            settling.elapsed() < Duration::from_secs(20),
            "the windows settle"
        );
        fake.deliver_wake(&mut app);
        for window in [first, second] {
            if fake.window(window).unwrap().frame_requested {
                fake.send(&mut app, window, WindowEvent::Frame);
                quiet = Instant::now();
            }
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    // The second's shell echoes a key: its window's frame, not the
    // first's.
    fake.send(&mut app, second, typed(KeyCode::KeyX, "x", false));
    let start = Instant::now();
    while !screen(&app, second).iter().any(|line| line.ends_with('x')) {
        assert!(start.elapsed() < Duration::from_secs(10), "no echo");
        fake.deliver_wake(&mut app);
        assert!(!fake.window(first).unwrap().frame_requested);
        if fake.window(second).unwrap().frame_requested {
            fake.send(&mut app, second, WindowEvent::Frame);
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn the_start_asks_for_no_frame_past_its_window_s_first() {
    // A new window draws its first frame of its own; the plugins take the
    // start's events, which change nothing shown, and ask for none, as a
    // second frame at once would show the window a refresh later.
    let (fake, _) = started();
    let window = fake.windows().next().unwrap();
    assert_eq!(fake.window(window).unwrap().frames_asked, 0);
}

/// The items that `window`'s surface shows, as its last frame drew them.
fn shown_items(app: &App, window: WindowId) -> Vec<Item> {
    app.windows[&window]
        .shown
        .as_ref()
        .map_or_default(|shown| shown.items.clone())
}

/// What changed from `before` to `after`, of each item that differs: its
/// place and its text around the first difference, for a failure to tell.
fn items_changed(before: &[Item], after: &[Item]) -> String {
    let mut told = format!("{} items, then {}", before.len(), after.len());
    let pairs = before.iter().zip(after).enumerate();
    for (at, (old, new)) in pairs.filter(|(_, (old, new))| old != new) {
        let (old, new) = (format!("{old:?}"), format!("{new:?}"));
        let first = old
            .bytes()
            .zip(new.bytes())
            .position(|(a, b)| a != b)
            .unwrap_or(old.len().min(new.len()));
        let around = |text: &str| {
            let start = text.floor_char_boundary(first.saturating_sub(200));
            let end = text.ceil_char_boundary((first + 300).min(text.len()));
            text[start..end].to_owned()
        };
        told.push_str(&format!(
            "\nitem {at}, from byte {first}:\n  {}\n  {}",
            around(&old),
            around(&new)
        ));
    }
    told
}

#[test]
fn a_frame_with_nothing_new_presents_nothing() {
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(Some(drawing), unpadded(), None).with_program(idle());
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    app.windows.get_mut(&window).unwrap().surface = Some(fakes::Surface::default());
    // Ready, its terminal of its room's grid, which a resize gives it a
    // while after the first frame; the line's end taken too, the cursor
    // on the next row, as Linux's terminal can give the line's text and
    // its end in two reads; and every glyph drawn, as a frame draws those
    // that the atlas lacks for a budget of time and asks for another for
    // the rest, which a busy machine leaves to a later frame.
    run_until(&mut fake, &mut app, |fake, app| {
        let ready = screen(app, window)
            .iter()
            .position(|line| line.contains("ready"));
        let cursor = app.pane(window).snapshot().cursor().position;
        ready.is_some_and(|row| cursor.x == 0 && usize::from(cursor.y) == row + 1)
            && grids_settled(app, window)
            && !fake.window(window).unwrap().frame_requested
    });
    // Drawn until a frame presents nothing, as a busy machine's first
    // frames after it may still show something new; a window whose every
    // frame presents fails here.
    let drawn = |app: &App| app.windows[&window].drawn_at;
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let before = drawn(&app);
        fake.send(&mut app, window, WindowEvent::Frame);
        if before.is_some() && drawn(&app) == before {
            break;
        }
        assert!(Instant::now() < deadline, "every frame presents");
    }
    let first = drawn(&app);
    let items = shown_items(&app, window);
    // The same again: nothing presents, and the surface keeps it.
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(
        drawn(&app),
        first,
        "{}",
        items_changed(&items, &shown_items(&app, window))
    );
    // The focus's cursor is new.
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_ne!(drawn(&app), first);
}

#[test]
fn a_frame_and_a_key_lock_the_pane_once_each() {
    let (mut fake, mut app, window) = started_running(idle());
    let locks = |app: &App| app.pane(window).locks();
    // A frame copies the screen, and reads the rest from the copy.
    let before = locks(&app);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(locks(&app) - before, 1);
    // A key resolves in the frame's contexts, and locks to write.
    let before = locks(&app);
    fake.send(&mut app, window, typed(KeyCode::KeyX, "x", false));
    assert_eq!(locks(&app) - before, 1);
    // Command, down alone, as the system tells it before its keys, which
    // a plugin that underlines the link under the pointer looks at.
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::SuperLeft, "", CMD, true),
    );
    // Its key, which the program takes of the kitty keyboard's flags
    // alone, locks once to read them as they are now.
    let before = locks(&app);
    fake.send(&mut app, window, typed(KeyCode::KeyX, "x", true));
    assert_eq!(
        locks(&app) - before,
        1,
        "Command's key, which reads the terminal's keyboard flags"
    );
}

#[test]
fn a_tab_s_panes_share_its_room_in_whole_cells() {
    let id = |n| lokyr_kernel::workspace::PaneId::of(n);
    let area = Rect {
        x: 4,
        y: 10,
        width: 800,
        height: 400,
    };
    let cell = (8, 16);
    // One pane takes the whole room.
    let one = Layout::Leaf(id(1));
    assert_eq!(
        pane_rects(&one, None, area, (cell, Gap::line(2)), None),
        [(id(1), area)]
    );
    // Three split alike: a third each, past the dividers, the first parts
    // of whole cells.
    let mut three = Layout::Leaf(id(1));
    three.split(id(1), Direction::Horizontal, id(2), Side::Second);
    three.split(id(2), Direction::Horizontal, id(3), Side::Second);
    let rooms = pane_rects(&three, None, area, (cell, Gap::line(2)), None);
    let widths: Vec<u32> = rooms.iter().map(|(_, rect)| rect.width).collect();
    assert_eq!(widths, [264, 264, 268]);
    let lefts: Vec<i32> = rooms.iter().map(|(_, rect)| rect.x).collect();
    assert_eq!(lefts, [4, 4 + 264 + 2, 4 + 264 + 2 + 264 + 2]);
    assert!(
        rooms
            .iter()
            .all(|(_, rect)| rect.y == 10 && rect.height == 400)
    );
    // Over each other, the same way down.
    let mut stacked = Layout::Leaf(id(1));
    stacked.split(id(1), Direction::Vertical, id(2), Side::Second);
    let rooms = pane_rects(&stacked, None, area, (cell, Gap::line(2)), None);
    assert_eq!(
        rooms
            .iter()
            .map(|(_, rect)| (rect.y, rect.height))
            .collect::<Vec<_>>(),
        [(10, 192), (10 + 192 + 2, 206)]
    );
    // A zoomed pane takes the whole room.
    assert_eq!(
        pane_rects(&three, Some(id(2)), area, (cell, Gap::line(2)), None),
        [(id(2), area)]
    );
    // A user's ratio, within the room.
    let mut ratio = stacked.clone();
    ratio.set_ratio(&[], Some(lokyr_kernel::workspace::Ratio::new(0.25)));
    let rooms = pane_rects(&ratio, None, area, (cell, Gap::line(2)), None);
    assert_eq!(rooms[0].1.height, 96);
}

#[test]
fn a_tab_s_dividers_lie_between_its_panes_rooms() {
    use super::super::frame::dividers;
    let id = |n| lokyr_kernel::workspace::PaneId::of(n);
    let area = Rect {
        x: 4,
        y: 10,
        width: 800,
        height: 400,
    };
    let cell = (8, 16);
    // 1 on the left, and 2 over 3 on the right.
    let mut layout = Layout::Leaf(id(1));
    layout.split(id(1), Direction::Horizontal, id(2), Side::Second);
    layout.split(id(2), Direction::Vertical, id(3), Side::Second);
    let rooms = pane_rects(&layout, None, area, (cell, Gap::line(2)), None);
    let found = dividers(&layout, None, area, (cell, Gap::line(2)), None);
    assert_eq!(found.len(), 2);
    // The top split's, between 1 and the right half, its whole height.
    assert_eq!(found[0].path, []);
    assert_eq!(found[0].direction, Direction::Horizontal);
    assert_eq!(found[0].area, area);
    assert_eq!(
        found[0].line,
        Rect {
            x: rooms[0].1.x + rooms[0].1.width as i32,
            y: 10,
            width: 2,
            height: 400,
        }
    );
    // The right half's, between 2 and 3, across that half.
    assert_eq!(found[1].path, [Side::Second]);
    assert_eq!(found[1].direction, Direction::Vertical);
    assert_eq!(
        found[1].line,
        Rect {
            x: rooms[1].1.x,
            y: rooms[1].1.y + rooms[1].1.height as i32,
            width: rooms[1].1.width,
            height: 2,
        }
    );
    assert_eq!(found[1].line.y + 2, rooms[2].1.y);
    // A zoomed pane, or a pane alone, has none.
    assert!(dividers(&layout, Some(id(2)), area, (cell, Gap::line(2)), None).is_empty());
    assert!(dividers(&Layout::Leaf(id(1)), None, area, (cell, Gap::line(2)), None).is_empty());
}

#[test]
fn a_window_of_two_panes_draws_both_each_in_its_room() {
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(Some(drawing), unpadded(), None).with_program(idle());
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    app.windows.get_mut(&window).unwrap().surface = Some(fakes::Surface::default());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    // The tests' layout: a second pane beside the first.
    let first = app.focused(window).unwrap();
    let grid = app.pane(window).grid();
    let pane = Pane::spawn(
        &idle(),
        &Environment::default(),
        &Settings::default(),
        grid,
        &lokyr_vt_core::terminal::Colors::default(),
        &app.texts,
        || {},
    );
    let second = app
        .workspace
        .split(first, Direction::Horizontal, pane, Side::Second)
        .unwrap();
    let drawn = |fake: &mut Fake, app: &mut App| {
        fake.send(app, window, WindowEvent::Frame);
        settle(fake, app, window);
        let views = app.windows[&window].views.clone();
        let shown = app.windows[&window].shown.as_ref().expect("a frame");
        let batches: Vec<CellBatch> = shown
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Cells(batch) => Some(batch.clone()),
                _ => None,
            })
            .collect();
        (views, batches)
    };
    let (views, batches) = drawn(&mut fake, &mut app);
    assert_eq!(
        views.iter().map(|view| view.pane).collect::<Vec<_>>(),
        [first, second]
    );
    // Each pane's program has its grid, and its cells are drawn in its
    // room, the keyboard's pane with its cursor, the other's hollow.
    for (view, batch) in views.iter().zip(&batches) {
        assert_eq!(app.workspace.pane(view.pane).unwrap().grid(), view.grid);
        assert_eq!((batch.x, batch.y), (view.rect.x, view.rect.y));
        assert_eq!(
            (batch.columns, batch.rows),
            (view.grid.columns, view.grid.rows)
        );
    }
    assert!(views[1].rect.x > views[0].rect.x + i32::try_from(views[0].rect.width).unwrap());
    let shape = |batch: &CellBatch| batch.cursor.map(|cursor| cursor.shape);
    assert!(shape(&batches[0]).is_some_and(|shape| shape != CursorShape::Hollow));
    assert_eq!(shape(&batches[1]), Some(CursorShape::Hollow));
    // The window resized, each pane's grid follows.
    let before = views;
    fake.send(&mut app, window, WindowEvent::Resized(points(300.0, 200.0)));
    let (views, _) = drawn(&mut fake, &mut app);
    for (view, old) in views.iter().zip(&before) {
        assert!(view.grid.columns < old.grid.columns, "{view:?} {old:?}");
        assert_eq!(app.workspace.pane(view.pane).unwrap().grid(), view.grid);
    }
}

#[test]
fn a_tmux_window_s_panes_lie_at_its_sizes_and_its_cells_fill_the_room() {
    use super::super::frame::{Fixed, dividers};
    let id = |n| lokyr_kernel::workspace::PaneId::of(n);
    let area = Rect {
        x: 4,
        y: 10,
        width: 800,
        height: 400,
    };
    let cell = (8, 16);
    let gap = Gap {
        line: 2,
        padding: (4, 3),
        bar: 0,
    };
    // 1 on the left, of 40 columns, and 2 over 3 on the right, of 39, the
    // window's 80 by 24 as tmux lays it out, a divider's cell between; 2
    // of a header of 20 pixels.
    let mut layout = Layout::Leaf(id(1));
    layout.split(id(1), Direction::Horizontal, id(2), Side::Second);
    layout.split(id(2), Direction::Vertical, id(3), Side::Second);
    let fixed = Fixed {
        sizes: [(id(1), (40, 24)), (id(2), (39, 11)), (id(3), (39, 12))].into(),
        headers: [(id(2), 20)].into(),
    };
    // Each part its panes' cells and headers, the gaps between them, the
    // whole the window's room, whatever the splits' shares.
    let between: (u32, u32) = (2 + 2 * 4, 2 + 2 * 3);
    let need = (
        40 * 8 + between.0 + 39 * 8,
        (20 + 11 * 16 + between.1 + 12 * 16).max(24 * 16),
    );
    assert_eq!(fixed.need(&layout, cell, gap), Some(need));
    let rooms: Vec<Rect> = pane_rects(&layout, None, area, (cell, gap), Some(&fixed))
        .into_iter()
        .map(|(_, room)| room)
        .collect();
    assert_eq!(
        rooms,
        [
            Rect {
                width: 40 * 8,
                ..area
            },
            Rect {
                x: 4 + 40 * 8 + between.0 as i32,
                y: 10,
                width: 800 - 40 * 8 - between.0,
                height: 20 + 11 * 16,
            },
            Rect {
                x: 4 + 40 * 8 + between.0 as i32,
                y: 10 + 20 + 11 * 16 + between.1 as i32,
                width: 800 - 40 * 8 - between.0,
                height: 400 - 20 - 11 * 16 - between.1,
            },
        ]
    );
    let found = dividers(&layout, None, area, (cell, gap), Some(&fixed));
    assert_eq!(found[0].line.x, 4 + 40 * 8 + 4);
    assert_eq!(found[1].line.y, 10 + 20 + 11 * 16 + 3);
    // The window's cells that the room holds: its gaps less the dividers'
    // cells, and the header, taken off it, 2 pixels across and 20 + 6 - 16
    // down.
    assert_eq!(fixed.cells_of(&layout, None, area, cell, gap), (99, 24));
    // A zoomed pane's, of its own header alone; one of no size places none.
    assert_eq!(
        fixed.cells_of(&layout, Some(id(2)), area, cell, gap),
        (100, 23)
    );
    let mut grown = layout.clone();
    grown.split(id(3), Direction::Vertical, id(4), Side::Second);
    assert_eq!(fixed.need(&grown, cell, gap), None);
}

#[test]
fn a_tab_s_panes_keep_their_padding_beside_their_dividers() {
    use super::super::frame::dividers;
    let id = |n| lokyr_kernel::workspace::PaneId::of(n);
    // The panes' room within the window's padding, of 6 pixels across and
    // 4 down; 1 on the left, and 2 over 3 on the right.
    let area = Rect {
        x: 4,
        y: 10,
        width: 800,
        height: 400,
    };
    let cell = (8, 16);
    let gap = Gap {
        line: 2,
        padding: (6, 4),
        bar: 0,
    };
    let mut layout = Layout::Leaf(id(1));
    layout.split(id(1), Direction::Horizontal, id(2), Side::Second);
    layout.split(id(2), Direction::Vertical, id(3), Side::Second);
    let rooms: Vec<Rect> = pane_rects(&layout, None, area, (cell, gap), None)
        .into_iter()
        .map(|(_, room)| room)
        .collect();
    let found = dividers(&layout, None, area, (cell, gap), None);
    let (left, right) = (found[0].line, found[1].line);
    // Half of the 786 that the gap of 14 leaves, in whole cells, then the
    // padding, the line, the padding.
    assert_eq!(
        rooms[0],
        Rect {
            x: 4,
            y: 10,
            width: 392,
            height: 400
        }
    );
    assert_eq!((left.x, left.width), (402, 2));
    assert_eq!(rooms[1].x, 410);
    assert_eq!(rooms[1].x + rooms[1].width as i32, 804);
    // Down the right half: the padding, the line, the padding.
    assert_eq!(rooms[1].height, 192);
    assert_eq!((right.y, right.height), (206, 2));
    assert_eq!((rooms[2].y, rooms[2].height), (212, 198));
    // Each line as long as its split and the padding at either end: the
    // left one from the room's top to its bottom past the padding, the
    // right one from the left one to the room's right edge past it.
    assert_eq!((left.y, left.height), (6, 408));
    assert_eq!((right.x, right.width), (left.x + 2, 406));
    assert_eq!(right.x + right.width as i32, 810);
    // The rooms that the splits' parts share, of their areas less the gap.
    assert_eq!((found[0].room, found[1].room), (786, 390));
}

#[test]
fn a_pane_at_the_left_of_a_split_across_keeps_its_bar_s_room_before_the_line() {
    use super::super::frame::dividers;
    let id = |n| lokyr_kernel::workspace::PaneId::of(n);
    let area = Rect {
        x: 4,
        y: 10,
        width: 800,
        height: 400,
    };
    let cell = (8, 16);
    let gap = Gap {
        line: 2,
        padding: (6, 4),
        bar: 30,
    };
    let mut layout = Layout::Leaf(id(1));
    layout.split(id(1), Direction::Horizontal, id(2), Side::Second);
    layout.split(id(2), Direction::Vertical, id(3), Side::Second);
    let rooms: Vec<Rect> = pane_rects(&layout, None, area, (cell, gap), None)
        .into_iter()
        .map(|(_, room)| room)
        .collect();
    let found = dividers(&layout, None, area, (cell, gap), None);
    let (left, right) = (found[0].line, found[1].line);
    // Half of the 756 that the gap of 44 leaves, in whole cells, then the
    // padding, the bar's room, the line, the padding.
    assert_eq!((rooms[0].x, rooms[0].width), (4, 376));
    assert_eq!((left.x, left.width), (4 + 376 + 6 + 30, 2));
    assert_eq!(rooms[1].x, left.x + 2 + 6);
    assert_eq!(rooms[1].x + rooms[1].width as i32, 804);
    // Down the right half, no bar's room between the panes: the padding,
    // the line, the padding, as before.
    assert_eq!((right.y, right.height), (206, 2));
    assert_eq!((rooms[2].y, rooms[2].height), (212, 198));
    assert_eq!(rooms[2].width, rooms[1].width);
    assert_eq!((found[0].room, found[1].room), (756, 390));
    // The left part split down: its line through its bar's room, as far as
    // the line of the split across.
    let mut layout = Layout::Leaf(id(1));
    layout.split(id(1), Direction::Horizontal, id(2), Side::Second);
    layout.split(id(1), Direction::Vertical, id(3), Side::Second);
    let found = dividers(&layout, None, area, (cell, gap), None);
    let (across, down) = (found[0].line, found[1].line);
    assert_eq!(down.x + down.width as i32, across.x, "{down:?} {across:?}");
}

/// The marks drawn in the gutter of `window`'s pane, at its grid's left, as
/// their rectangles and colors.
fn gutter_marks(app: &App, window: WindowId) -> Vec<(Rect, Color)> {
    let state = &app.windows[&window];
    let grid = state.views[0].rect;
    state
        .shown
        .as_ref()
        .expect("a frame")
        .items
        .iter()
        .flat_map(|item| match item {
            Item::Shapes(shapes) => shapes.clone(),
            _ => Vec::new(),
        })
        .filter(|shape| shape.rect.x < grid.x && shape.rect.y >= grid.y)
        .map(|shape| (shape.rect, shape.fill))
        .collect()
}

#[test]
fn the_gutter_shows_each_command_s_bar_along_its_block_under_the_blocks_dividers() {
    // A command that succeeded, one that failed, then one that runs.
    let marks = "printf '\\033]133;A\\007$ \\033]133;B\\007ok\\r\\n\\033]133;C\\007\\033]133;D;0\\007';\
        printf '\\033]133;A\\007$ \\033]133;B\\007bad\\r\\n\\033]133;C\\007\\033]133;D;1\\007';\
        printf '\\033]133;A\\007$ \\033]133;B\\007run\\r\\n\\033]133;C\\007'; echo ready; sleep 30";
    let mut fake = Fake::default();
    let drawing = Drawing::new(lokyr_text_core::FontConfig::default()).unwrap();
    let config = Config::parse(
        "[plugins.blocks]\nenabled = true\n",
        std::path::Path::new("config.toml"),
    )
    .unwrap();
    let mut app = App::new(Some(drawing), config, None).with_program(shell(marks));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    app.windows.get_mut(&window).unwrap().surface = Some(crate::fakes::Surface::default());
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    fake.send(&mut app, window, WindowEvent::Frame);
    let cell_height = u32::from(app.windows[&window].views[0].grid.cell_height);
    let scale = fake.window(window).unwrap().size.scale;
    let grid = app.windows[&window].views[0].rect;
    let dark = fake.appearance() == Appearance::Dark;
    let tokens = app.theme.variant(dark).tokens.clone();
    let token = |name: &str| tokens.get(name).unwrap();
    // As Blocks asks: a divider of a point at the top of each block, across
    // the pane and its paddings of 4; then a bar of 2 points in the middle
    // of the padding at the cells' left, a point shorter than its block at
    // either end, along each block's rows, the one that runs to the
    // cursor's row, past `ready`.
    let padding = (4.0 * scale).round() as i32;
    let width = (2.0 * scale).round() as u32;
    let inset = scale.round() as u32;
    let divider = |row: u32| Rect {
        x: grid.x - padding,
        y: grid.y + i32::try_from(row * cell_height).unwrap(),
        width: grid.width + 2 * padding as u32,
        height: scale.round() as u32,
    };
    let bar = |first: u32, last: u32| Rect {
        x: grid.x - padding + (padding - width as i32) / 2,
        y: grid.y + i32::try_from(first * cell_height + inset).unwrap(),
        width,
        height: (last - first + 1) * cell_height - 2 * inset,
    };
    assert_eq!(
        gutter_marks(&app, window),
        [
            (divider(0), token("blocks.divider")),
            (divider(1), token("blocks.divider")),
            (divider(2), token("blocks.divider")),
            (bar(0, 0), token("gutter.succeeded")),
            (bar(1, 1), token("gutter.failed")),
            (bar(2, 4), token("gutter.running")),
        ]
    );
    // Without Blocks, the bar beside each prompt's row alone, and no
    // dividers.
    app.apply(
        &mut fake,
        Config::parse(
            "[plugins.blocks]\nenabled = false\n",
            std::path::Path::new("config.toml"),
        )
        .unwrap(),
    );
    for _ in 0..200 {
        fake.send(&mut app, window, WindowEvent::Frame);
        if gutter_marks(&app, window).len() == 3 {
            break;
        }
        run_until(&mut fake, &mut app, |_, _| true);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(
        gutter_marks(&app, window),
        [
            (bar(0, 0), token("gutter.succeeded")),
            (bar(1, 1), token("gutter.failed")),
            (bar(2, 2), token("gutter.running")),
        ]
    );
}

/// The app of `config`, which draws its frames and its cursor's layer, its
/// window, focused, running a shell that echoes the keys typed, once it
/// shows `ready`.
fn sliding(config: Config) -> (Fake, App, WindowId) {
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let program = shell("printf 'ready '; sleep 30");
    let mut app = App::new(Some(drawing), config, None).with_program(program);
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    let state = app.windows.get_mut(&window).unwrap();
    state.surface = Some(fakes::Surface::default());
    state.cursor_layer.surface = Some(fakes::Surface::default());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    for _ in 0..4 {
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    (fake, app, window)
}

/// Where the cursor's layer is placed, and how it slid there.
fn cursor_place(fake: &Fake, window: WindowId) -> Option<LayerPlace> {
    fake.window(window)
        .unwrap()
        .layers
        .get(&lokyr_platform_core::Layer::Cursor)
        .copied()
}

/// Types `text`'s key, whose echo moves the cursor a cell, and returns the
/// cursor's layer's place once it moved.
fn typed_moves(fake: &mut Fake, app: &mut App, window: WindowId, text: &str) -> LayerPlace {
    let before = cursor_place(fake, window).expect("the cursor's layer");
    fake.send(app, window, typed(KeyCode::KeyA, text, false));
    run_until(fake, app, |fake, _| {
        cursor_place(fake, window).is_some_and(|place| place.origin.x > before.origin.x)
    });
    cursor_place(fake, window).unwrap()
}

#[test]
fn a_cursor_s_layer_whose_cells_did_not_draw_stays_until_the_next_frame_draws_them() {
    // A program that, at a key, moves the cursor back onto the `b` before
    // it, which the layer's cells take.
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let program =
        shell("stty raw -echo; printf 'ready ab'; head -c 1 >/dev/null; printf '\\b'; sleep 30");
    let mut app = App::new(Some(drawing), unpadded(), None).with_program(program);
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    let state = app.windows.get_mut(&window).unwrap();
    state.surface = Some(fakes::Surface::default());
    state.cursor_layer.surface = Some(fakes::Surface::default());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready ab"));
    for _ in 0..4 {
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    let before = cursor_place(&fake, window).expect("the cursor's layer");
    let refuses = |app: &App| {
        app.windows.get(&window).map_or(0, |state| {
            state.cursor_layer.surface.as_ref().map_or(0, |surface| {
                surface.refuses.load(std::sync::atomic::Ordering::Relaxed)
            })
        })
    };
    // Its next draw gives no drawable, as every one of the layer's is in
    // use: the layer stays where its last cells show, and asks a frame.
    app.windows[&window]
        .cursor_layer
        .surface
        .as_ref()
        .unwrap()
        .refuses
        .store(1, std::sync::atomic::Ordering::Relaxed);
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    run_until(&mut fake, &mut app, |_, app| refuses(app) == 0);
    // Its place's origin, as the key started its blink anew.
    assert_eq!(
        cursor_place(&fake, window).map(|place| place.origin),
        Some(before.origin)
    );
    assert!(fake.window(window).unwrap().frame_requested);
    // The next frame draws them, and the layer goes onto the `b`.
    run_until(&mut fake, &mut app, |fake, _| {
        cursor_place(fake, window).is_some_and(|place| place.origin.x < before.origin.x)
    });
}

#[test]
fn a_move_of_the_cursor_s_own_slides_its_layer_as_the_config_says() {
    let mut config = unpadded();
    config.cursor.movement = cursor::Movement::Snappy;
    let (mut fake, mut app, window) = sliding(config);
    let millis = Duration::from_millis;
    // A key's echo, a cell along: a quick slide, slowing as it comes.
    let place = typed_moves(&mut fake, &mut app, window, "a");
    assert_eq!(
        place.slide,
        Some(Slide {
            duration: millis(80),
            easing: Easing::EaseOut,
        })
    );
    // At once where the system reduces motion, and as the config says, as
    // it changes.
    fake.set_reduce_motion(true);
    assert_eq!(typed_moves(&mut fake, &mut app, window, "c").slide, None);
    fake.set_reduce_motion(false);
    app.config.cursor.movement = cursor::Movement::Instant;
    assert_eq!(typed_moves(&mut fake, &mut app, window, "d").slide, None);
}

#[test]
fn an_hdr_cursor_s_layer_takes_colors_past_white_where_its_screen_has_the_headroom() {
    let mut config = unpadded();
    config.cursor.hdr = true;
    config.cursor.hdr_brightness = 4.0.try_into().unwrap();
    let (mut fake, mut app, window) = sliding(config);
    let extended = |app: &App| {
        let layer = &app.windows[&window].cursor_layer;
        let surface = layer.surface.as_ref().unwrap();
        (layer.extended, surface.extended.load(Ordering::Relaxed))
    };
    let color = |app: &App| {
        let drawn = app.windows[&window].cursor_layer.drawn.as_ref();
        drawn.and_then(|(cells, ..)| cells.cursor.map(|cursor| cursor.color))
    };
    // A screen of no headroom: as it is.
    assert_eq!(extended(&app), (false, false));
    let plain = color(&app).expect("the cursor drawn");
    assert!(plain.red <= 1.0);
    // Of headroom, its layer of extended range, its color past white.
    fake.set_screen_headroom(16.0);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(extended(&app), (true, true));
    let bright = color(&app).unwrap();
    let factor = 4.0_f32.powf(1.0 / 2.2);
    assert!((bright.red - plain.red * factor).abs() < 1e-5, "{bright:?}");
    assert_eq!(bright.alpha, plain.alpha);
    // Off in the config, as it was.
    app.config.cursor.hdr = false;
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(extended(&app), (false, false));
    assert_eq!(color(&app), Some(plain));
    // Of a brightness of white's, the same cells: drawn again all the
    // same, into the surface's new range.
    let frames = |app: &App| {
        let layer = &app.windows[&window].cursor_layer;
        layer
            .surface
            .as_ref()
            .unwrap()
            .frames
            .load(Ordering::Relaxed)
    };
    app.config.cursor.hdr = true;
    app.config.cursor.hdr_brightness = 1.0.try_into().unwrap();
    let before = frames(&app);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(extended(&app), (true, true));
    assert_eq!(color(&app), Some(plain));
    assert!(frames(&app) > before);
}

#[test]
fn a_cursor_that_the_view_or_the_screen_moves_goes_at_once() {
    let mut config = unpadded();
    config.cursor.movement = cursor::Movement::Snappy;
    let (mut fake, mut app, window) = sliding(config);
    // Rows to the screen's bottom, then a line more, which scrolls the
    // screen under the cursor: at once.
    let rows = app.pane(window).grid().rows;
    for _ in 0..rows {
        fake.send(&mut app, window, typed(KeyCode::Enter, "\r", false));
    }
    run_until(&mut fake, &mut app, |_, app| {
        app.pane(window).snapshot().scrollback() > 0
    });
    for _ in 0..4 {
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    // A character on the last row, which slides, then Return, whose line
    // scrolls the screen as the cursor goes back to the row's start.
    let typed_one = typed_moves(&mut fake, &mut app, window, "x");
    assert!(typed_one.slide.is_some());
    fake.send(&mut app, window, typed(KeyCode::Enter, "\r", false));
    run_until(&mut fake, &mut app, |fake, _| {
        cursor_place(fake, window).is_some_and(|place| place.origin.x < typed_one.origin.x)
    });
    assert_eq!(cursor_place(&fake, window).unwrap().slide, None);
    // A new size of the text: at once.
    let before = cursor_place(&fake, window).unwrap();
    fake.send_app(&mut app, AppEvent::Command("font.bigger".to_owned()));
    run_until(&mut fake, &mut app, |fake, _| {
        cursor_place(fake, window).is_some_and(|place| place.size != before.size)
    });
    assert_eq!(cursor_place(&fake, window).unwrap().slide, None);
}

#[test]
fn a_pane_scrolled_a_share_of_a_row_draws_its_rows_and_its_cursor_up_within_their_band() {
    // A program of more lines than the screen, then its prompt, the
    // cursor's row, the screen's last; no scroll bar, which would fade.
    let mut config = unpadded();
    config.window.scrollbar = lokyr_kernel::config::Scrollbar::Never;
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let program = shell("seq 1 100; printf 'ready '; sleep 30");
    let mut app = App::new(Some(drawing), config, None).with_program(program);
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    let state = app.windows.get_mut(&window).unwrap();
    state.surface = Some(fakes::Surface::default());
    state.cursor_layer.surface = Some(fakes::Surface::default());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    frames_until_drawn(&mut fake, &mut app, window);
    let view = app.windows[&window].views[0];
    let cell = *app.drawing.as_ref().unwrap().font.cell();
    let band = Rect {
        x: view.rect.x,
        y: view.rect.y,
        width: view.rect.width,
        height: u32::from(view.grid.rows) * cell.height,
    };
    // The pane's cells, and the clip that holds them, as the frame drew.
    let drawn = |app: &App| {
        let items = &app.windows[&window].shown.as_ref().expect("a frame").items;
        let at = items
            .iter()
            .position(|item| matches!(item, Item::Cells(_)))
            .expect("the pane's cells");
        let Item::Cells(batch) = &items[at] else {
            unreachable!()
        };
        let clip = at.checked_sub(1).and_then(|before| match items[before] {
            Item::PushClip(clip) => Some(clip),
            _ => None,
        });
        (batch.y, batch.rows, clip)
    };
    let rows = view.grid.rows;
    assert_eq!(drawn(&app), (view.rect.y, rows, None));
    let before = cursor_place(&fake, window).expect("the cursor's layer");
    // Half a row up: the rows half a row up, the prompt's row below them,
    // all within the band of the grid's rows.
    app.pane(window).scroll_by(0.5);
    fake.send(&mut app, window, WindowEvent::Frame);
    let up = i32::try_from(cell.height / 2).unwrap();
    assert_eq!(drawn(&app), (view.rect.y - up, rows + 1, Some(band)));
    // The cursor's layer a row down, half a row up, on the row below, of
    // its upper half alone.
    let scale = fake.window(window).unwrap().size.scale;
    let after = cursor_place(&fake, window).expect("the cursor's layer");
    let down = f64::from(cell.height) / 2.0 / scale;
    assert!((after.origin.y - before.origin.y - down).abs() < 1e-9);
    assert_eq!(after.size, before.size);
    assert_eq!(after.slide, None);
    let part = app.windows[&window].cursor_layer.drawn.as_ref().unwrap().1;
    assert_eq!(
        part.map(|part| (part.y, part.height)),
        Some((0, cell.height / 2))
    );
    // At rest, no frame of its own.
    assert!(!fake.window(window).unwrap().frame_requested);
    // A row further up, the cursor is past the view, and its layer hidden.
    app.pane(window).scroll_by(1.0);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(cursor_place(&fake, window), None);
    // Down to whole rows, the rows in their place, as before.
    app.pane(window).scroll_by(-0.5);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(drawn(&app), (view.rect.y, rows, None));
}
