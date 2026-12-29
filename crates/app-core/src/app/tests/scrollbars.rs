//! The panes' scroll bars: shown as the view moves and as the pointer comes
//! over them, faded a while after, dragged to a line, clicked on their
//! tracks, always shown or never, and marked by a search's matches.

use lokyr_platform_core::{ScrollDelta, Scrollers};
use lokyr_ui_core::scrollbar;

use super::panels::frames;
use super::*;
use crate::app::scrollbars::{Bar, FADE, PAGE_DELAY, SHOW};

/// A program of 200 lines past the screen, then a prompt that waits.
fn lines() -> Program {
    shell("for n in $(seq 1 200); do echo \"line $n\"; done; printf 'ready $ '; sleep 30")
}

/// The app without padding, of `config`, focused, its window running
/// [`lines`], once it shows the prompt.
fn started_bars(config: Config) -> (Fake, App, WindowId) {
    let (mut fake, mut app, window) = drawn(config, lines());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready $"));
    frames(&mut fake, &mut app, window);
    (fake, app, window)
}

/// The app of `config`, which draws its frames, its window running
/// `program`.
pub(super) fn drawn(config: Config, program: Program) -> (Fake, App, WindowId) {
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(Some(drawing), config, None).with_program(program);
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    app.windows.get_mut(&window).unwrap().surface = Some(fakes::Surface::default());
    (fake, app, window)
}

/// The window's first pane's bar, as its last frame laid it out.
fn bar(app: &App, window: WindowId) -> Option<Bar> {
    app.windows[&window].bars.first().cloned()
}

/// The bar's opacity, 0 of none.
fn opacity(app: &App, window: WindowId) -> f32 {
    bar(app, window).map_or(0.0, |bar| bar.look.opacity)
}

/// The window's scale.
fn scale(fake: &Fake, window: WindowId) -> f64 {
    fake.window(window).unwrap().size.scale
}

/// The point of `pixels`, of the window's scale.
fn point(fake: &Fake, window: WindowId, (x, y): (f32, f32)) -> Point {
    let scale = scale(fake, window);
    Point {
        x: f64::from(x) / scale,
        y: f64::from(y) / scale,
    }
}

/// The middle of the bar's wide knob, in points.
pub(super) fn knob_middle(fake: &Fake, app: &App, window: WindowId) -> Point {
    let bar = bar(app, window).unwrap();
    let knob = scrollbar::knob(bar.area, bar.rows, true, scale(fake, window) as f32);
    point(
        fake,
        window,
        (
            knob.x as f32 + knob.width as f32 / 2.0,
            knob.y as f32 + knob.height as f32 / 2.0,
        ),
    )
}

/// The view's first row, and the oldest's and the screen's first.
fn view(app: &App, window: WindowId) -> (i64, i64, i64) {
    let viewport = app.pane(window).viewport().unwrap();
    (viewport.top, viewport.oldest, viewport.screen)
}

/// A step of the wheel of `lines` up, over the pane's first cell.
fn wheel_up(lines: f64) -> WindowEvent {
    WindowEvent::Scroll {
        delta: ScrollDelta::Lines { x: 0.0, y: lines },
        phase: None,
        momentum: false,
        position: cell(0, 0),
        mods: Modifiers::NONE,
    }
}

#[test]
fn a_scroll_shows_the_bar_thin_which_fades_a_while_after() {
    let (mut fake, mut app, window) = started_bars(unpadded());
    app.animates = true;
    // A view of every row but the scrollback's, still: hidden.
    let shown = bar(&app, window).expect("a bar of the scrollback");
    assert_eq!(shown.look.opacity, 0.0);
    assert_eq!(shown.rows.shown, u64::from(app.pane(window).grid().rows));
    assert!(shown.rows.total > 200);
    // Output alone, at the screen, shows none.
    let before = Instant::now();
    fake.send(&mut app, window, wheel_up(3.0));
    run_until(&mut fake, &mut app, |_, app| opacity(app, window) == 1.0);
    let shown = bar(&app, window).unwrap();
    assert!(!shown.look.wide && !shown.look.pressed);
    // Its fade starts a while after, and goes through its frames.
    let due = app.windows[&window].bar_due.expect("a fade that waits");
    assert!(
        due >= before + SHOW && due <= Instant::now() + SHOW,
        "{due:?}"
    );
    let mut faded = Vec::new();
    run_until(&mut fake, &mut app, |_, app| {
        let opacity = opacity(app, window);
        faded.push(opacity);
        opacity == 0.0
    });
    assert!(
        faded.iter().any(|&opacity| opacity > 0.0 && opacity < 1.0),
        "{faded:?}"
    );
    assert!(Instant::now() >= before + SHOW + FADE);
    assert_eq!(app.windows[&window].bar_due, None);
}

#[test]
fn a_reduced_motion_hides_the_bar_at_once() {
    let (mut fake, mut app, window) = started_bars(unpadded());
    fake.set_reduce_motion(true);
    fake.send(&mut app, window, wheel_up(3.0));
    run_until(&mut fake, &mut app, |_, app| opacity(app, window) == 1.0);
    let mut seen = Vec::new();
    run_until(&mut fake, &mut app, |_, app| {
        let opacity = opacity(app, window);
        seen.push(opacity);
        opacity == 0.0
    });
    assert!(seen.iter().all(|&opacity| opacity == 1.0 || opacity == 0.0));
}

#[test]
fn a_drag_of_the_knob_moves_the_view_to_the_row_that_its_place_gives() {
    let (mut fake, mut app, window) = started_bars(unpadded());
    fake.send(&mut app, window, wheel_up(3.0));
    run_until(&mut fake, &mut app, |_, app| opacity(app, window) == 1.0);
    let none = Modifiers::NONE;
    let grab = knob_middle(&fake, &app, window);
    fake.send(&mut app, window, click(true, grab, none, 1));
    assert!(app.windows[&window].bar_drag.is_some());
    // The knob dragged to the track's top: the view at the oldest row.
    let up = Point {
        y: grab.y - 10_000.0,
        ..grab
    };
    fake.send(&mut app, window, moved(up, none));
    run_until(&mut fake, &mut app, |_, app| {
        let (top, oldest, _) = view(app, window);
        top == oldest
    });
    let shown = bar(&app, window).unwrap();
    assert!(shown.look.wide && shown.look.pressed);
    // Half the way down: the row that the knob's place gives, as a line.
    let scale = scale(&fake, window) as f32;
    let knob = scrollbar::knob(shown.area, shown.rows, true, scale);
    let room = shown.area.height as f32 - 6.0 * scale - knob.height as f32;
    let start = point(
        &fake,
        window,
        (0.0, knob.y as f32 + knob.height as f32 / 2.0),
    );
    let middle = Point {
        y: start.y + f64::from(room / 2.0) / f64::from(scale),
        ..grab
    };
    fake.send(&mut app, window, moved(middle, none));
    let wanted = {
        let top = scrollbar::top_at(
            shown.area,
            shown.rows,
            scale,
            middle.y as f32 * scale - (start.y as f32 * scale - knob.y as f32),
        );
        shown.oldest + i64::try_from(top).unwrap()
    };
    run_until(&mut fake, &mut app, |_, app| view(app, window).0 == wanted);
    let (top, oldest, screen) = view(&app, window);
    assert!(
        top > oldest && top < screen,
        "{top} of {oldest} to {screen}"
    );
    // To the bottom: the screen, which the view follows again.
    let bottom = Point {
        y: grab.y + 10_000.0,
        ..grab
    };
    fake.send(&mut app, window, moved(bottom, none));
    run_until(&mut fake, &mut app, |_, app| {
        let (top, _, screen) = view(app, window);
        top == screen
    });
    assert_eq!(app.pane(window).view_offset(), 0);
    // The release ends the drag: a move then moves nothing.
    fake.send(&mut app, window, click(false, bottom, none, 1));
    assert!(app.windows[&window].bar_drag.is_none());
    fake.send(&mut app, window, moved(up, none));
    frames(&mut fake, &mut app, window);
    let (top, _, screen) = view(&app, window);
    assert_eq!(top, screen);
}

#[test]
fn a_click_on_the_track_pages_toward_it_or_jumps_there_as_the_system_says() {
    let (mut fake, mut app, window) = started_bars(unpadded());
    fake.send(&mut app, window, wheel_up(3.0));
    run_until(&mut fake, &mut app, |_, app| opacity(app, window) == 1.0);
    let none = Modifiers::NONE;
    let rows = i64::from(app.pane(window).grid().rows);
    let shown = bar(&app, window).unwrap();
    // Near the track's top, above the knob: a page up.
    let near_top = point(
        &fake,
        window,
        (
            shown.area.x as f32 + shown.area.width as f32 / 2.0,
            shown.area.y as f32 + 10.0,
        ),
    );
    let (before, _, _) = view(&app, window);
    fake.send(&mut app, window, click(true, near_top, none, 1));
    fake.send(&mut app, window, click(false, near_top, none, 1));
    run_until(&mut fake, &mut app, |_, app| {
        view(app, window).0 == before - rows
    });
    assert!(app.windows[&window].bar_drag.is_none());
    // As the system jumps to the spot clicked: there, the drag holding the
    // knob's middle.
    fake.set_scrollers(Scrollers {
        overlay: true,
        jump_to_spot: true,
    });
    fake.send(&mut app, window, click(true, near_top, none, 1));
    run_until(&mut fake, &mut app, |_, app| {
        let (top, oldest, _) = view(app, window);
        top == oldest
    });
    assert!(app.windows[&window].bar_drag.is_some());
    fake.send(&mut app, window, click(false, near_top, none, 1));
    // Option the other way: a page down, from the bottom of the track.
    let near_bottom = Point {
        y: f64::from(shown.area.y + shown.area.height as i32) / scale(&fake, window) - 3.0,
        ..near_top
    };
    let option = Modifiers {
        left_alt: true,
        ..none
    };
    let (before, oldest, _) = view(&app, window);
    assert_eq!(before, oldest);
    fake.send(&mut app, window, click(true, near_bottom, option, 1));
    fake.send(&mut app, window, click(false, near_bottom, option, 1));
    run_until(&mut fake, &mut app, |_, app| {
        view(app, window).0 == before + rows
    });
}

/// The config of no padding, scrolling by pixels.
fn smooth() -> Config {
    let mut config = unpadded();
    config.window.smooth_scroll = true;
    config
}

/// The view's place from the oldest row, its first row's and the share
/// of a row past it, as the last frame drew it.
fn place(app: &App, window: WindowId) -> f64 {
    let (top, oldest, _) = view(app, window);
    // Far fewer rows than an `f64` holds exactly.
    (top - oldest) as f64 + f64::from(app.pane(window).snapshot().fraction())
}

/// Scrolls the view up three rows by the wheel's glide, until it ends and
/// the bar shows.
fn glided_up(fake: &mut Fake, app: &mut App, window: WindowId) {
    fake.send(app, window, wheel_up(3.0));
    run_until(fake, app, |_, app| {
        app.windows[&window].mouse.glide.is_none() && opacity(app, window) == 1.0
    });
}

#[test]
fn by_pixels_the_knob_s_drag_moves_the_view_a_share_of_a_row_where_the_knob_shows() {
    let (mut fake, mut app, window) = started_bars(smooth());
    glided_up(&mut fake, &mut app, window);
    let none = Modifiers::NONE;
    let grab = knob_middle(&fake, &app, window);
    fake.send(&mut app, window, click(true, grab, none, 1));
    let shown = bar(&app, window).unwrap();
    let scale = scale(&fake, window) as f32;
    let knob = scrollbar::knob(shown.area, shown.rows, true, scale);
    // Two pixels up: less than a row's place, the view a share of a row up.
    let up = Point {
        y: grab.y - 2.0 / f64::from(scale),
        ..grab
    };
    fake.send(&mut app, window, moved(up, none));
    frames(&mut fake, &mut app, window);
    let wanted = scrollbar::place_at(shown.area, shown.rows, scale, knob.y as f32 - 2.0);
    let found = place(&app, window);
    assert!((found - wanted).abs() < 1e-3, "{found}, not {wanted}");
    assert!(app.pane(window).snapshot().fraction() > 0.0);
    // The knob shows where the drag put it, of the view's share.
    let dragged = bar(&app, window).unwrap();
    let at = scrollbar::knob(dragged.area, dragged.rows, true, scale);
    assert!((at.y - (knob.y - 2)).abs() <= 1, "{} from {}", at.y, knob.y);
    // To the bottom: the screen, of no share, which the view follows.
    let bottom = Point {
        y: grab.y + 10_000.0,
        ..grab
    };
    fake.send(&mut app, window, moved(bottom, none));
    frames(&mut fake, &mut app, window);
    assert_eq!(app.pane(window).view_offset(), 0);
    assert_eq!(app.pane(window).snapshot().fraction(), 0.0);
    fake.send(&mut app, window, click(false, bottom, none, 1));
}

#[test]
fn by_pixels_the_knob_dragged_to_the_bottom_goes_to_the_screen_while_output_comes() {
    let program = shell(
        "for n in $(seq 1 200); do echo \"line $n\"; done; while :; do echo tick; sleep 0.02; done",
    );
    let (mut fake, mut app, window) = drawn(smooth(), program);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "tick"));
    glided_up(&mut fake, &mut app, window);
    let none = Modifiers::NONE;
    let grab = knob_middle(&fake, &app, window);
    fake.send(&mut app, window, click(true, grab, none, 1));
    // Rows come after the bar's frame, before the drag.
    std::thread::sleep(Duration::from_millis(200));
    let bottom = Point {
        y: grab.y + 10_000.0,
        ..grab
    };
    fake.send(&mut app, window, moved(bottom, none));
    assert_eq!(app.pane(window).view_offset(), 0);
    fake.send(&mut app, window, click(false, bottom, none, 1));
    // The view follows the output after.
    let after = Instant::now() + Duration::from_millis(300);
    run_until(&mut fake, &mut app, |_, _| Instant::now() > after);
    assert_eq!(app.pane(window).view_offset(), 0);
}

#[test]
fn by_pixels_a_click_on_the_track_glides_a_page_or_there() {
    let (mut fake, mut app, window) = started_bars(smooth());
    glided_up(&mut fake, &mut app, window);
    let none = Modifiers::NONE;
    let rows = i64::from(app.pane(window).grid().rows);
    let shown = bar(&app, window).unwrap();
    let near_top = point(
        &fake,
        window,
        (
            shown.area.x as f32 + shown.area.width as f32 / 2.0,
            shown.area.y as f32 + 10.0,
        ),
    );
    // A page up, which glides there, of none at once.
    let (before, _, _) = view(&app, window);
    fake.send(&mut app, window, click(true, near_top, none, 1));
    fake.send(&mut app, window, click(false, near_top, none, 1));
    assert_eq!(app.pane(window).view_offset(), 3);
    assert!(app.windows[&window].mouse.glide.is_some());
    run_until(&mut fake, &mut app, |_, app| {
        view(app, window).0 == before - rows && app.windows[&window].mouse.glide.is_none()
    });
    assert_eq!(app.pane(window).snapshot().fraction(), 0.0);
    // As the system jumps to the spot clicked: a glide there, the drag
    // holding the knob's middle.
    fake.set_scrollers(Scrollers {
        overlay: true,
        jump_to_spot: true,
    });
    fake.send(&mut app, window, click(true, near_top, none, 1));
    assert!(app.windows[&window].bar_drag.is_some());
    assert!(app.windows[&window].mouse.glide.is_some());
    run_until(&mut fake, &mut app, |_, app| {
        let (top, oldest, _) = view(app, window);
        top == oldest && app.windows[&window].mouse.glide.is_none()
    });
    fake.send(&mut app, window, click(false, near_top, none, 1));
}

#[test]
fn the_pointer_over_the_bar_shows_it_wide_and_its_leaving_lets_it_fade() {
    let (mut fake, mut app, window) = started_bars(unpadded());
    let none = Modifiers::NONE;
    let shown = bar(&app, window).unwrap();
    assert_eq!(shown.look.opacity, 0.0);
    // Its area takes the pointer's moves, hidden too, and no arrow yet.
    let area = shown.area;
    let over = point(
        &fake,
        window,
        (
            area.x as f32 + area.width as f32 / 2.0,
            area.y as f32 + area.height as f32 / 2.0,
        ),
    );
    let moves = &fake.window(window).unwrap().move_areas;
    assert!(moves.iter().any(|rect| rect.contains(over)), "{moves:?}");
    let arrow = |fake: &Fake| {
        fake.window(window)
            .unwrap()
            .pointer_areas
            .iter()
            .any(|area| {
                area.shape == PointerShape::Arrow
                    && lokyr_platform_core::ContentRect {
                        origin: area.origin,
                        size: area.size,
                    }
                    .contains(over)
            })
    };
    assert!(!arrow(&fake));
    fake.send(&mut app, window, moved(over, none));
    run_until(&mut fake, &mut app, |_, app| opacity(app, window) == 1.0);
    let shown = bar(&app, window).unwrap();
    assert!(shown.look.wide && !shown.look.pressed);
    assert!(arrow(&fake));
    // Leaving it, it shows a while, thin, then fades.
    fake.send(&mut app, window, WindowEvent::MouseExited);
    frames(&mut fake, &mut app, window);
    let shown = bar(&app, window).unwrap();
    assert_eq!(shown.look.opacity, 1.0);
    assert!(!shown.look.wide);
    assert!(app.windows[&window].bar_due.is_some());
    // A move over the pane, off the bar, leaves it too.
    fake.send(&mut app, window, moved(over, none));
    frames(&mut fake, &mut app, window);
    assert!(bar(&app, window).unwrap().look.wide);
    fake.send(&mut app, window, moved(cell(0, 0), none));
    frames(&mut fake, &mut app, window);
    assert!(!bar(&app, window).unwrap().look.wide);
}

#[test]
fn the_system_or_the_config_shows_it_always_or_never() {
    // The system's bars always, as a mouse has it.
    let (mut fake, mut app, window) = started_bars(unpadded());
    fake.set_scrollers(Scrollers {
        overlay: false,
        jump_to_spot: false,
    });
    frames(&mut fake, &mut app, window);
    let shown = bar(&app, window).unwrap();
    assert_eq!(shown.look.opacity, 1.0);
    assert!(shown.look.wide);
    // The config's always, whatever the system says.
    let mut config = unpadded();
    config.window.scrollbar = lokyr_kernel::config::Scrollbar::Always;
    let (_, app, window) = started_bars(config);
    assert_eq!(opacity(&app, window), 1.0);
    // Never.
    let mut config = unpadded();
    config.window.scrollbar = lokyr_kernel::config::Scrollbar::Never;
    let (mut fake, mut app, window) = started_bars(config);
    fake.send(&mut app, window, wheel_up(3.0));
    run_until(&mut fake, &mut app, |_, app| {
        app.pane(window).view_offset() > 0
    });
    frames(&mut fake, &mut app, window);
    assert!(app.windows[&window].bars.is_empty());
    assert!(fake.window(window).unwrap().move_areas.is_empty());
}

#[test]
fn a_view_of_every_row_and_the_alternate_screen_have_none() {
    for (program, ready) in [
        ("echo ready; sleep 30", "ready"),
        // A program's own screen, over a scrollback.
        ("seq 1 200; printf '\\033[?1049hfull'; sleep 30", "full"),
    ] {
        let (mut fake, mut started, window) = drawn(unpadded(), shell(program));
        run_until(&mut fake, &mut started, |_, app| shows(app, window, ready));
        frames(&mut fake, &mut started, window);
        assert!(started.windows[&window].bars.is_empty(), "{program}");
    }
}

#[test]
fn a_search_s_matches_mark_the_bar_and_keep_it_shown() {
    let (mut fake, mut app, window) = started_bars(unpadded());
    // Matches on `line 10` and `line 150`, the second the current one.
    let total = {
        let pane = app.pane(window);
        let mut terminal = pane.terminal().unwrap();
        let oldest = terminal.row_number(0);
        let total = terminal.scrollback_rows() + usize::from(terminal.rows());
        let at = |row: i64| ((0, oldest + row), (3, oldest + row));
        let pins = [at(9), at(149)]
            .into_iter()
            .map(|(from, to)| {
                (
                    terminal.pin_cell(from).unwrap(),
                    terminal.pin_cell(to).unwrap(),
                )
            })
            .collect();
        terminal.add_matches(7, oldest, pins);
        terminal.show_matches(7, true, Some(at(149)));
        total
    };
    fake.send(&mut app, window, WindowEvent::Frame);
    frames(&mut fake, &mut app, window);
    let shown = bar(&app, window).unwrap();
    assert_eq!(shown.look.opacity, 1.0);
    let marks: Vec<(f32, bool)> = shown
        .marks
        .iter()
        .map(|mark| (mark.at, mark.current))
        .collect();
    let [(first, false), (second, true)] = marks[..] else {
        panic!("{marks:?}");
    };
    // At their rows' places along the rows, within a slot.
    let slot = 1.0 / scrollbar::mark_slots(shown.area, scale(&fake, window) as f32) as f32;
    let near = |at: f32, row: usize| (at - row as f32 / total as f32).abs() <= slot;
    assert!(near(first, 9), "{first}");
    assert!(near(second, 149), "{second}");
    // Gone, the bar hides.
    app.pane(window).terminal().unwrap().drop_matches(7);
    fake.send(&mut app, window, WindowEvent::Frame);
    frames(&mut fake, &mut app, window);
    let shown = bar(&app, window).unwrap();
    assert!(shown.marks.is_empty());
    assert_eq!(shown.look.opacity, 0.0);
}

#[test]
fn what_lies_under_a_floating_pane_takes_none_of_its_presses() {
    let mut config = Config::parse(
        "[window]\nscrollbar = \"always\"\n[plugins.splits]\nlook = \"plain\"\npane-titles = true\n",
        std::path::Path::new("config.toml"),
    )
    .unwrap();
    (config.window.padding_x, config.window.padding_y) =
        (unpadded().window.padding_x, unpadded().window.padding_y);
    let (mut fake, mut app, window) = started_bars(config);
    // Two panes side by side, then a floating pane over the divider, from
    // the room's top, over the panes' titles.
    let mut args = Args::new();
    args.insert("direction".to_owned(), Value::String("right".to_owned()));
    app.run(&mut fake, "splits.split", args);
    fake.send_app(&mut app, AppEvent::Command(NEW_FLOATING.to_owned()));
    let floating = app.focused(window).unwrap();
    assert!(app.workspace.move_floating(
        floating,
        lokyr_kernel::workspace::FloatingFrame::new(0.2, 0.0, 0.6, 0.9)
    ));
    // Each split pane of a scrollback, whose bar shows.
    let deadline = Instant::now() + Duration::from_secs(10);
    let splits = |app: &App| {
        app.windows[&window]
            .bars
            .iter()
            .filter(|bar| bar.pane != floating)
            .count()
    };
    while splits(&app) < 2 {
        assert!(Instant::now() < deadline, "the bars");
        fake.deliver_wake(&mut app);
        frames(&mut fake, &mut app, window);
        std::thread::sleep(Duration::from_millis(5));
    }
    let scale = fake.window(window).unwrap().size.scale;
    let points = |pixels: i32| f64::from(pixels) / scale;
    let state = &app.windows[&window];
    let (_, room) = state.floating_rooms[0];
    let divider = state.dividers[0].area;
    let middle_y = points(room.grid.y) + f64::from(room.grid.height) / scale / 2.0;
    // The divider under the box: a press there drags none, and gives the
    // floating pane the keyboard.
    let over_divider = Point {
        x: points(divider.x) + f64::from(divider.width) / scale / 2.0,
        y: middle_y,
    };
    fake.send(
        &mut app,
        window,
        click(true, over_divider, Modifiers::NONE, 1),
    );
    fake.send(
        &mut app,
        window,
        click(false, over_divider, Modifiers::NONE, 1),
    );
    assert!(app.windows[&window].divider_drag.is_none());
    assert_eq!(app.focused(window), Some(floating));
    // A split pane's scroll bar under the box: none of its drags.
    let bar = app.windows[&window]
        .bars
        .iter()
        .filter(|bar| bar.pane != floating)
        .map(|bar| bar.area)
        .find(|area| {
            let x = points(area.x);
            x > points(room.outer.x) && x < points(room.outer.x + room.outer.width as i32)
        })
        .expect("a bar under the box");
    let over_bar = Point {
        x: points(bar.x) + f64::from(bar.width) / scale / 2.0,
        y: middle_y,
    };
    fake.send(&mut app, window, click(true, over_bar, Modifiers::NONE, 1));
    assert!(app.windows[&window].bar_drag.is_none());
    assert!(app.windows[&window].bar_paging.is_none());
    fake.send(&mut app, window, click(false, over_bar, Modifiers::NONE, 1));
    // Nor a page of its track: the split panes' views at their screens.
    for view in &app.windows[&window].views {
        if view.pane != floating {
            assert_eq!(app.workspace.pane(view.pane).unwrap().view_offset(), 0);
        }
    }
    // A split pane's title under the box's header: the press moves the
    // floating pane, not the title's.
    let header = Point {
        x: points(room.header.x) + 20.0,
        y: points(room.header.y) + f64::from(room.header.height) / scale / 2.0,
    };
    let state = &app.windows[&window];
    let titled = state.chrome.iter().any(|view| {
        view.view.slot() == Some(lokyr_kernel::plugins::ui::Slot::PaneHeader)
            && view.frame.is_some_and(|frame| {
                let (x, y) = ((header.x * scale) as f32, (header.y * scale) as f32);
                x >= frame.x
                    && x < frame.x + frame.width
                    && y >= frame.y
                    && y < frame.y + frame.height
            })
    });
    assert!(titled, "a split pane's title under the box's header");
    fake.send(&mut app, window, click(true, header, Modifiers::NONE, 1));
    assert!(app.windows[&window].floating_drag.is_some());
    fake.send(&mut app, window, click(false, header, Modifiers::NONE, 1));
}

/// Opens a floating pane over the window's pane, at `frame`'s shares of
/// the tab's room, its program [`lines`] too, once its bar moves through
/// their rows: the floating pane.
fn float_lines(
    fake: &mut Fake,
    app: &mut App,
    window: WindowId,
    frame: lokyr_kernel::workspace::FloatingFrame,
) -> PaneId {
    let first = app.focused(window).unwrap();
    fake.send_app(app, AppEvent::Command(NEW_FLOATING.to_owned()));
    let floating = app.focused(window).unwrap();
    assert_ne!(floating, first);
    assert!(app.workspace.move_floating(floating, frame));
    run_until(fake, app, |_, app| {
        app.windows[&window]
            .bars
            .iter()
            .any(|bar| bar.pane == floating && bar.rows.total > 200)
    });
    frames(fake, app, window);
    floating
}

/// The bar of `pane` in the window's last frame.
fn bar_of(app: &App, window: WindowId, pane: PaneId) -> Bar {
    app.windows[&window]
        .bars
        .iter()
        .find(|bar| bar.pane == pane)
        .cloned()
        .unwrap_or_else(|| panic!("{pane:?}'s bar: {:?}", app.windows[&window].bars))
}

/// The room of the floating pane `pane` in the window's last layout.
fn floating_room(app: &App, window: WindowId, pane: PaneId) -> lokyr_ui_core::floating::Room {
    app.windows[&window]
        .floating_rooms
        .iter()
        .find(|(of, _)| *of == pane)
        .map(|&(_, room)| room)
        .expect("the floating pane's room")
}

/// The middle of `area`, in pixels, in points.
fn middle(fake: &Fake, window: WindowId, area: Rect) -> Point {
    point(
        fake,
        window,
        (
            area.x as f32 + area.width as f32 / 2.0,
            area.y as f32 + area.height as f32 / 2.0,
        ),
    )
}

#[test]
fn a_floating_pane_s_bar_is_over_its_box_and_its_knob_s_drag_scrolls_that_pane() {
    let (mut fake, mut app, window) = started_bars(unpadded());
    let first = app.focused(window).unwrap();
    // A box in the window's middle, its bar over the first pane's cells.
    let floating = float_lines(
        &mut fake,
        &mut app,
        window,
        lokyr_kernel::workspace::FloatingFrame::new(0.2, 0.1, 0.5, 0.8),
    );
    let scale = scale(&fake, window);
    let room = floating_room(&app, window, floating);
    let shown = bar_of(&app, window, floating);
    // At its grid's right, within the box's insets, which its edges'
    // resizes take, over its cells as the bars show over the panes.
    assert_eq!(shown.area, room.bar(scale as f32));
    let edge = room.outer.x + room.outer.width as i32;
    assert_eq!(edge - (shown.area.x + shown.area.width as i32), {
        i32::try_from(room.inset()).unwrap()
    });
    let view = app.windows[&window]
        .views
        .iter()
        .find(|view| view.pane == floating)
        .copied()
        .unwrap();
    assert_eq!(view.rect, room.grid);
    assert_eq!(shown.look.opacity, 0.0);
    // The pointer over it shows it wide, its arrow over the box's.
    let over = middle(&fake, window, shown.area);
    fake.send(&mut app, window, moved(over, Modifiers::NONE));
    run_until(&mut fake, &mut app, |_, app| {
        bar_of(app, window, floating).look.opacity == 1.0
    });
    let shown = bar_of(&app, window, floating);
    assert!(shown.look.wide);
    assert_eq!(app.windows[&window].bar_hover, Some(floating));
    let pointer = fake
        .window(window)
        .unwrap()
        .pointer_areas
        .iter()
        .find(|area| {
            lokyr_platform_core::ContentRect {
                origin: area.origin,
                size: area.size,
            }
            .contains(over)
        })
        .map(|area| area.shape);
    assert_eq!(pointer, Some(PointerShape::Arrow));
    // Drawn over its box, with its cells.
    let knob = scrollbar::knob(shown.area, shown.rows, true, scale as f32);
    let items = &app.windows[&window].shown.as_ref().unwrap().items;
    let drawn = |rect: Rect| {
        items.iter().position(|item| {
            matches!(item, Item::Shapes(shapes) if shapes.iter().any(|shape| shape.rect == rect))
        })
    };
    let (Some(box_at), Some(knob_at)) = (drawn(room.outer), drawn(knob)) else {
        panic!("the box and the knob: {items:?}");
    };
    assert!(knob_at > box_at, "{box_at} {knob_at}");
    // Its knob's drag scrolls the floating pane, not the one under it, nor
    // gives that one the keyboard.
    let grab = middle(&fake, window, knob);
    fake.send(&mut app, window, click(true, grab, Modifiers::NONE, 1));
    assert!(app.windows[&window].bar_drag.is_some());
    let up = Point {
        y: grab.y - 10_000.0,
        ..grab
    };
    fake.send(&mut app, window, moved(up, Modifiers::NONE));
    run_until(&mut fake, &mut app, |_, app| {
        let viewport = app.workspace.pane(floating).unwrap().viewport().unwrap();
        viewport.top == viewport.oldest
    });
    fake.send(&mut app, window, click(false, up, Modifiers::NONE, 1));
    assert!(app.windows[&window].bar_drag.is_none());
    assert_eq!(app.workspace.pane(first).unwrap().view_offset(), 0);
    assert_eq!(app.focused(window), Some(floating));
    // Hidden, the floating panes have no bar.
    fake.send_app(&mut app, AppEvent::Command(TOGGLE_FLOATING.to_owned()));
    frames(&mut fake, &mut app, window);
    assert!(
        app.windows[&window]
            .bars
            .iter()
            .all(|bar| bar.pane != floating)
    );
}

#[test]
fn shown_always_a_floating_pane_keeps_a_room_for_its_bar_past_its_cells() {
    let (mut fake, mut app, window) = started_bars(always());
    let floating = float_lines(
        &mut fake,
        &mut app,
        window,
        lokyr_kernel::workspace::FloatingFrame::new(0.2, 0.1, 0.5, 0.8),
    );
    let scale = scale(&fake, window);
    let room = floating_room(&app, window, floating);
    let shown = bar_of(&app, window, floating);
    let width = scrollbar::width(scale as f32);
    assert_eq!(shown.area, room.bar(scale as f32));
    assert_eq!(shown.area.width, width);
    assert_eq!(shown.look.opacity, 1.0);
    // Its cells left of the bar's room, which its program is told.
    let view = app.windows[&window]
        .views
        .iter()
        .find(|view| view.pane == floating)
        .copied()
        .unwrap();
    assert_eq!(view.rect, room.cells(width));
    assert!(cells_end(&view) <= shown.area.x, "{view:?} {shown:?}");
    let columns = room.cells(width).width / u32::from(view.grid.cell_width);
    assert_eq!(u32::from(view.grid.columns), columns);
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(floating).unwrap().grid().columns == view.grid.columns
    });
}

/// The config of no padding whose bars show always.
fn always() -> Config {
    let mut config = unpadded();
    config.window.scrollbar = lokyr_kernel::config::Scrollbar::Always;
    config
}

/// The right edge, in pixels, of the cells of `view`'s grid.
fn cells_end(view: &crate::window::PaneView) -> i32 {
    view.rect.x + i32::from(view.grid.columns) * i32::from(view.grid.cell_width)
}

#[test]
fn shown_always_each_pane_keeps_a_room_for_its_bar_past_its_cells() {
    let (mut fake, mut app, window) = started_bars(always());
    let room = scrollbar::width(scale(&fake, window) as f32);
    // A window of 200 columns opens of the bar's room too.
    assert_eq!(app.pane(window).grid().columns, 200);
    let width = i32::try_from(fake.window(window).unwrap().size.pixels.width).unwrap();
    let state = &app.windows[&window];
    let shown = bar(&app, window).unwrap();
    assert_eq!(shown.area.width, room);
    assert_eq!(shown.area.x + shown.area.width as i32, width);
    assert!(shown.area.x >= cells_end(&state.views[0]));
    // Two panes side by side, as cards: each its bar at its right, within
    // its card, the left one's before the divider's line, the gap between
    // the cards, past each one's cells.
    let mut args = Args::new();
    args.insert("direction".to_owned(), Value::String("right".to_owned()));
    app.run(&mut fake, "splits.split", args);
    frames(&mut fake, &mut app, window);
    let state = &app.windows[&window];
    let [left, right] = &state.bars[..] else {
        panic!("{:?}", state.bars);
    };
    let line = state.dividers[0].line;
    assert_eq!(left.area.x + left.area.width as i32, line.x);
    let gap = i32::try_from(lokyr_ui_core::cards::gap(scale(&fake, window))).unwrap();
    assert_eq!(right.area.x + right.area.width as i32, width - gap);
    let card = state.cards[1].1;
    assert_eq!(card.x + card.width as i32, width - gap);
    for (view, shown) in state.views.iter().zip([left, right]) {
        assert_eq!(view.pane, shown.pane);
        assert!(shown.area.x >= cells_end(view), "{view:?} {shown:?}");
    }
}

#[test]
fn shown_always_a_press_over_the_last_column_goes_to_its_cell() {
    let (mut fake, mut app, window) = started_bars(always());
    let before = view(&app, window);
    let pane = app.windows[&window].views[0];
    let prompt = (0..pane.grid.rows)
        .find(|&at| row(&app, window, at).contains("ready $"))
        .expect("the prompt's row");
    // The middle of the prompt's row's last cell, in points.
    let scale = scale(&fake, window);
    let last = Point {
        x: (f64::from(cells_end(&pane)) - f64::from(pane.grid.cell_width) / 2.0) / scale,
        y: (f64::from(pane.rect.y) + (f64::from(prompt) + 0.5) * f64::from(pane.grid.cell_height))
            / scale,
    };
    // Three clicks there select the prompt's line, of no page moved.
    for pressed in [true, false] {
        fake.send(&mut app, window, click(pressed, last, Modifiers::NONE, 3));
        assert!(app.windows[&window].bar_drag.is_none());
    }
    assert_eq!(view(&app, window), before);
    assert!(
        selected_text(&app, window).is_some_and(|text| text.contains("ready $")),
        "{:?}",
        selected_text(&app, window)
    );
}

#[test]
fn shown_always_a_view_of_every_row_and_the_alternate_screen_show_its_track() {
    for (program, ready) in [
        ("echo ready; sleep 30", "ready"),
        // A program's own screen, over a scrollback.
        ("seq 1 200; printf '\\033[?1049hfull'; sleep 30", "full"),
    ] {
        let (mut fake, mut app, window) = drawn(always(), shell(program));
        run_until(&mut fake, &mut app, |_, app| shows(app, window, ready));
        frames(&mut fake, &mut app, window);
        let shown = bar(&app, window).expect(program);
        assert!(!shown.rows.scrolls(), "{program}");
        assert!(shown.look.wide && shown.look.opacity == 1.0, "{program}");
        assert!(shown.marks.is_empty(), "{program}");
        // A press on it, which no cell lies under, moves nothing.
        let before = view(&app, window);
        let middle = point(
            &fake,
            window,
            (
                shown.area.x as f32 + shown.area.width as f32 / 2.0,
                shown.area.y as f32 + shown.area.height as f32 / 2.0,
            ),
        );
        for pressed in [true, false] {
            fake.send(&mut app, window, click(pressed, middle, Modifiers::NONE, 1));
            assert!(app.windows[&window].bar_drag.is_none(), "{program}");
        }
        assert_eq!(view(&app, window), before, "{program}");
    }
}

#[test]
fn a_change_of_the_system_s_bars_lays_the_panes_out_anew() {
    // Over the panes, as a trackpad has them: 200 columns.
    let (mut fake, mut app, window) = started_bars(unpadded());
    assert_eq!(app.pane(window).snapshot().cols(), 200);
    let cell = u32::from(app.pane(window).grid().cell_width);
    let room = scrollbar::width(scale(&fake, window) as f32);
    // Always, as a mouse plugged in has them: the window's next frame gives
    // each pane's bar its room, of the grid's columns.
    for (overlay, columns) in [(false, 200 - room.div_ceil(cell)), (true, 200)] {
        fake.set_scrollers(Scrollers {
            overlay,
            jump_to_spot: false,
        });
        assert!(fake.send_app(&mut app, AppEvent::ScrollersChanged));
        assert!(fake.window(window).unwrap().frame_requested);
        fake.send(&mut app, window, WindowEvent::Frame);
        settle(&mut fake, &mut app, window);
        assert_eq!(
            u32::from(app.pane(window).snapshot().cols()),
            columns,
            "overlay {overlay}"
        );
    }
}

/// Fires the timer of the next page of a press held over a bar's track,
/// as its time comes, then draws; whether one waited.
fn page_again(fake: &mut Fake, app: &mut App, window: WindowId) -> bool {
    let Some((timer, _)) = app.page_timer else {
        return false;
    };
    let (_, at) = fake
        .timers()
        .find(|&(waiting, _)| waiting == timer)
        .expect("the page's timer");
    fake.fire_timers(app, at);
    frames(fake, app, window);
    true
}

/// The point over the middle of the bar's track, across, at `y` pixels.
fn on_track(fake: &Fake, app: &App, window: WindowId, y: f32) -> Point {
    let shown = bar(app, window).unwrap();
    point(
        fake,
        window,
        (shown.area.x as f32 + shown.area.width as f32 / 2.0, y),
    )
}

/// Whether the bar's wide knob, as the last frame drew it, lies under `y`
/// pixels.
fn knob_under(fake: &Fake, app: &App, window: WindowId, y: f32) -> bool {
    let shown = bar(app, window).unwrap();
    let knob = scrollbar::knob(shown.area, shown.rows, true, scale(fake, window) as f32);
    (knob.y as f32..(knob.y + knob.height as i32) as f32).contains(&y)
}

#[test]
fn a_press_held_on_the_track_pages_until_the_knob_reaches_it() {
    let (mut fake, mut app, window) = started_bars(always());
    let none = Modifiers::NONE;
    let shown = bar(&app, window).unwrap();
    // A quarter down the track, above the knob at the screen, which a
    // page leaves below it.
    let middle = shown.area.y as f32 + shown.area.height as f32 / 4.0;
    assert!(!knob_under(&fake, &app, window, middle));
    let held = on_track(&fake, &app, window, middle);
    let (screen, ..) = view(&app, window);
    let pressed = Instant::now();
    fake.send(&mut app, window, click(true, held, none, 1));
    frames(&mut fake, &mut app, window);
    // A page at once, then more while it is held, after a while.
    let (first, ..) = view(&app, window);
    assert!(first < screen);
    let (_, due) = fake
        .timers()
        .find(|&(timer, _)| Some(timer) == app.page_timer.map(|(timer, _)| timer))
        .expect("the next page's timer");
    assert!(due >= pressed + PAGE_DELAY);
    let mut pages = 0;
    while page_again(&mut fake, &mut app, window) {
        pages += 1;
        assert!(pages < 20, "the pages end");
    }
    // Pages until the knob lies under the pointer, then none: the view
    // stays there, short of the oldest row.
    let (top, oldest, _) = view(&app, window);
    assert!(top < first && top > oldest, "{top} {first} {oldest}");
    assert!(knob_under(&fake, &app, window, middle));
    // The pointer held further up, near the track's top: the pages go on,
    // to the oldest row.
    let near_top = on_track(&fake, &app, window, shown.area.y as f32 + 4.0);
    fake.send(&mut app, window, moved(near_top, none));
    while page_again(&mut fake, &mut app, window) {
        pages += 1;
        assert!(pages < 40, "the pages end");
    }
    let (top, oldest, _) = view(&app, window);
    assert_eq!(top, oldest);
    fake.send(&mut app, window, click(false, near_top, none, 1));
    assert!(app.page_timer.is_none());
    assert!(app.windows[&window].bar_paging.is_none());
}

#[test]
fn a_press_released_on_the_track_pages_once() {
    let (mut fake, mut app, window) = started_bars(always());
    let none = Modifiers::NONE;
    let shown = bar(&app, window).unwrap();
    let held = on_track(&fake, &app, window, shown.area.y as f32 + 4.0);
    fake.send(&mut app, window, click(true, held, none, 1));
    frames(&mut fake, &mut app, window);
    let paged = view(&app, window);
    fake.send(&mut app, window, click(false, held, none, 1));
    assert!(app.page_timer.is_none());
    fake.fire_timers(&mut app, Instant::now() + PAGE_DELAY * 4);
    frames(&mut fake, &mut app, window);
    assert_eq!(view(&app, window), paged);
}

#[test]
fn a_press_held_on_the_track_pauses_off_the_bar() {
    let (mut fake, mut app, window) = started_bars(always());
    let none = Modifiers::NONE;
    let shown = bar(&app, window).unwrap();
    let held = on_track(&fake, &app, window, shown.area.y as f32 + 4.0);
    fake.send(&mut app, window, click(true, held, none, 1));
    frames(&mut fake, &mut app, window);
    // Over the pane, beside the bar: no page more.
    let beside = Point {
        x: f64::from(shown.area.x) / scale(&fake, window) - 20.0,
        ..held
    };
    fake.send(&mut app, window, moved(beside, none));
    let paged = view(&app, window);
    assert!(page_again(&mut fake, &mut app, window));
    assert_eq!(view(&app, window), paged);
    assert!(app.page_timer.is_none());
    // Back over the track, the pages go on.
    fake.send(&mut app, window, moved(held, none));
    assert!(page_again(&mut fake, &mut app, window));
    assert!(view(&app, window).0 < paged.0);
    fake.send(&mut app, window, click(false, held, none, 1));
}

#[test]
fn by_pixels_a_press_held_on_the_track_glides_until_the_knob_reaches_it() {
    let mut config = smooth();
    config.window.scrollbar = lokyr_kernel::config::Scrollbar::Always;
    let (mut fake, mut app, window) = started_bars(config);
    let none = Modifiers::NONE;
    let shown = bar(&app, window).unwrap();
    // A quarter down the track, which a page's glide leaves above the knob.
    let middle = shown.area.y as f32 + shown.area.height as f32 / 4.0;
    let held = on_track(&fake, &app, window, middle);
    fake.send(&mut app, window, click(true, held, none, 1));
    // Pages that glide, of none past where the knob reaches the pointer,
    // however far the glides went yet.
    let mut pages = 0;
    while page_again(&mut fake, &mut app, window) {
        pages += 1;
        assert!(pages < 20, "the pages end");
    }
    assert!(pages > 0);
    run_until(&mut fake, &mut app, |_, app| {
        app.windows[&window].mouse.glide.is_none()
    });
    frames(&mut fake, &mut app, window);
    assert!(knob_under(&fake, &app, window, middle));
    let (top, oldest, _) = view(&app, window);
    assert!(top > oldest);
    fake.send(&mut app, window, click(false, held, none, 1));
}

#[test]
fn shown_always_the_wheel_over_a_pane_s_bar_scrolls_that_pane() {
    for direction in ["down", "right"] {
        let (mut fake, mut app, window) = started_bars(always());
        let first = app.focused(window).unwrap();
        // The pane split, the new one of the keyboard, both of their
        // scrollbacks.
        let mut args = Args::new();
        args.insert("direction".to_owned(), Value::String(direction.to_owned()));
        app.run(&mut fake, "splits.split", args);
        run_until(&mut fake, &mut app, |_, app| {
            app.windows[&window].bars.len() == 2
                && app.focused(window) != Some(first)
                && app.windows[&window]
                    .bars
                    .iter()
                    .all(|bar| bar.rows.scrolls())
        });
        frames(&mut fake, &mut app, window);
        let second = app.focused(window).unwrap();
        let shown = app.windows[&window]
            .bars
            .iter()
            .find(|bar| bar.pane == first)
            .cloned()
            .expect("the first pane's bar");
        let over = point(
            &fake,
            window,
            (
                shown.area.x as f32 + shown.area.width as f32 / 2.0,
                shown.area.y as f32 + shown.area.height as f32 / 2.0,
            ),
        );
        // The wheel over the first pane's bar, the second of the keyboard:
        // the first scrolls.
        fake.send(
            &mut app,
            window,
            WindowEvent::Scroll {
                delta: ScrollDelta::Lines { x: 0.0, y: 3.0 },
                phase: None,
                momentum: false,
                position: over,
                mods: Modifiers::NONE,
            },
        );
        run_until(&mut fake, &mut app, |_, app| {
            app.workspace.pane(first).unwrap().view_offset() > 0
        });
        assert_eq!(
            app.workspace.pane(second).unwrap().view_offset(),
            0,
            "{direction}"
        );
    }
}
