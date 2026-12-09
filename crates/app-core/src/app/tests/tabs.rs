//! The tabs' bar of the build's `tabs` plugin, in a window: the pointer's
//! drags of its tabs, in each look and at each place.

use lokyr_kernel::plugins::ui::Slot;
use lokyr_platform_core::{DragMotion, ScreenPoint, ScreenRect};
use lokyr_text_core::FontConfig;
use lokyr_ui_core::motion;

use super::*;
use crate::fakes;

/// The app of a window of three tabs, the last one active, its bar of the
/// `style` at `position`, drawn.
fn three_tabs(style: &str, position: &str) -> (Fake, App, WindowId) {
    tabs_of(style, position, 3)
}

/// The app of a window of `count` tabs, the last one active, its bar of
/// the `style` at `position`, drawn.
fn tabs_of(style: &str, position: &str, count: usize) -> (Fake, App, WindowId) {
    tabs_running(style, position, count, idle(), "")
}

/// The app of a window of `count` tabs running `program`, the last one
/// active, its bar of the `style` at `position`, drawn, of the config's
/// `more` sections.
fn tabs_running(
    style: &str,
    position: &str,
    count: usize,
    program: lokyr_pty::Program,
    more: &str,
) -> (Fake, App, WindowId) {
    let config = Config::parse(
        &format!("[plugins.tabs]\nstyle = \"{style}\"\nposition = \"{position}\"\n{more}"),
        std::path::Path::new("config.toml"),
    )
    .unwrap();
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(Some(drawing), config, None).with_program(program);
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    app.windows.get_mut(&window).unwrap().surface = Some(fakes::Surface::default());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    for _ in 1..count {
        app.run(&mut fake, "tabs.new", Args::new());
    }
    run_until(&mut fake, &mut app, |_, app| {
        let drawn = bar(app, window).is_some_and(|view| view.frame.is_some());
        // A single tab's title, which holds no tab.
        let title =
            bar(app, window).is_some_and(|view| view.surface.tree.by_key(&TITLE.into()).is_some());
        if count == 1 {
            title
        } else {
            shown_order(app, window).len() == count && drawn
        }
    });
    (fake, app, window)
}

/// The view of `window`'s tab bar.
fn bar(app: &App, window: WindowId) -> Option<&crate::app::chrome::SlotView> {
    app.windows[&window]
        .chrome
        .iter()
        .find(|view| view.view.slot() == Some(Slot::TabBar))
}

/// The key of the bar's node of the tab `id`.
fn tab_key(id: u64) -> String {
    format!("tab-{id}")
}

/// The ids of the tabs of `window`'s bar, in its order.
fn shown_order(app: &App, window: WindowId) -> Vec<u64> {
    let (Some(view), Some(&first)) = (bar(app, window), order(app, window).first()) else {
        return Vec::new();
    };
    let tree = &view.surface.tree;
    let tab = tree.by_key(&tab_key(first).as_str().into());
    let Some(parent) = tab.and_then(|tab| tree.parent(tab)) else {
        return Vec::new();
    };
    tree.children(parent)
        .iter()
        .filter_map(|&child| tree.key(child)?.0.strip_prefix("tab-")?.parse().ok())
        .collect()
}

/// The ids of `window`'s tabs, in the workspace's order.
fn order(app: &App, window: WindowId) -> Vec<u64> {
    let shown = app.workspace.window(app.windows[&window].window).unwrap();
    shown.tabs().iter().map(|tab| tab.get()).collect()
}

/// The id of `window`'s active tab.
fn active(app: &App, window: WindowId) -> u64 {
    let shown = app.workspace.window(app.windows[&window].window).unwrap();
    shown.active_tab().get()
}

/// The middle of the bar's node of `key`, in points from the window's
/// corner.
fn middle_of(fake: &Fake, app: &App, window: WindowId, key: &str) -> Point {
    let scale = fake.window(window).unwrap().size.scale;
    let view = bar(app, window).expect("the bar");
    let frame = view.frame.expect("the bar's frame");
    let node = view.surface.tree.by_key(&key.into()).expect("the node");
    let at = view.surface.layout.frame(&view.surface.tree, node).unwrap();
    Point {
        x: f64::from(frame.x + at.x + at.width / 2.0) / scale,
        y: f64::from(frame.y + at.y + at.height / 2.0) / scale,
    }
}

#[test]
fn a_tab_dragged_past_the_next_one_takes_its_place_in_each_look_and_at_each_place() {
    let none = Modifiers::NONE;
    for style in ["standard", "unified", "seamless"] {
        for position in ["top", "bottom", "left", "right"] {
            let (mut fake, mut app, window) = three_tabs(style, position);
            let ids = order(&app, window);
            let place = format!("{style} at the {position}");
            let (first, second) = (
                middle_of(&fake, &app, window, &tab_key(ids[0])),
                middle_of(&fake, &app, window, &tab_key(ids[1])),
            );
            // Past the second's middle, along the bar: across a row, down a
            // column.
            let past = if matches!(position, "left" | "right") {
                Point {
                    y: second.y + 2.0,
                    ..first
                }
            } else {
                Point {
                    x: second.x + 2.0,
                    ..first
                }
            };
            fake.send(&mut app, window, click(true, first, none, 1));
            fake.send(&mut app, window, moved(past, none));
            fake.send(&mut app, window, click(false, past, none, 1));
            let wanted = vec![ids[1], ids[0], ids[2]];
            run_until(&mut fake, &mut app, |_, app| {
                order(app, window) == wanted && shown_order(app, window) == wanted
            });
            // The drag clicked nothing: the last tab is still the active one.
            assert_eq!(active(&app, window), ids[2], "{place}");
        }
    }
}

#[test]
fn escape_puts_a_tab_dragged_back_and_its_release_selects_nothing() {
    let none = Modifiers::NONE;
    let (mut fake, mut app, window) = three_tabs("unified", "top");
    let ids = order(&app, window);
    let first = middle_of(&fake, &app, window, &tab_key(ids[0]));
    let third = middle_of(&fake, &app, window, &tab_key(ids[2]));
    let past = Point {
        x: third.x + 2.0,
        ..first
    };
    fake.send(&mut app, window, click(true, first, none, 1));
    fake.send(&mut app, window, moved(past, none));
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::Escape, "\u{1b}", none, true),
    );
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::Escape, "\u{1b}", none, false),
    );
    fake.send(&mut app, window, click(false, past, none, 1));
    for _ in 0..5 {
        fake.deliver_wake(&mut app);
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    assert_eq!(order(&app, window), ids);
    assert_eq!(shown_order(&app, window), ids);
    assert_eq!(active(&app, window), ids[2]);
    // The pane's program had no Escape.
    assert!(app.windows[&window].pane_has_focus());
}

#[test]
fn a_click_selects_the_tab_under_it_of_a_bar_scrolled_across() {
    let none = Modifiers::NONE;
    let (mut fake, mut app, window) = tabs_of("unified", "top", 14);
    let ids = order(&app, window);
    // The last tab, active, revealed at the bar's end, past the room of
    // the others.
    let view = bar(&app, window).expect("the bar");
    let track = view
        .surface
        .tree
        .by_key(&"track".into())
        .expect("the track");
    assert!(view.surface.layout.scrolled(track) > 0.0);
    let shown = ids[ids.len() - 3];
    let at = middle_of(&fake, &app, window, &tab_key(shown));
    fake.send(&mut app, window, click(true, at, none, 1));
    fake.send(&mut app, window, click(false, at, none, 1));
    run_until(&mut fake, &mut app, |_, app| active(app, window) == shown);
}

/// `at`, of `window`'s content, on the fake's screen.
fn on_screen(fake: &Fake, window: WindowId, at: Point) -> ScreenPoint {
    let frame = fake.window_frame(window).expect("the window's frame");
    ScreenPoint {
        x: frame.x + at.x,
        y: frame.y + at.y,
    }
}

/// Lets the app's turns run, its frames and its plugins' renders, a few
/// times.
fn settle(fake: &mut Fake, app: &mut App) {
    for _ in 0..5 {
        fake.deliver_wake(app);
        let asked: Vec<WindowId> = fake.windows().collect();
        for window in asked {
            fake.send(app, window, WindowEvent::Frame);
        }
    }
}

#[test]
fn a_tab_dragged_out_of_its_bar_shows_its_image_and_the_next_tab_until_it_comes_back() {
    let none = Modifiers::NONE;
    for (style, position) in [
        ("unified", "top"),
        ("standard", "bottom"),
        ("seamless", "left"),
    ] {
        let (mut fake, mut app, window) = three_tabs(style, position);
        let ids = order(&app, window);
        let place = format!("{style} at the {position}");
        let last = middle_of(&fake, &app, window, &tab_key(ids[2]));
        // Into the panes, across the bar, well past its margin.
        let out = if position == "left" {
            Point {
                x: last.x + 300.0,
                ..last
            }
        } else {
            Point {
                y: if position == "top" { 300.0 } else { 100.0 },
                ..last
            }
        };
        fake.send(&mut app, window, click(true, last, none, 1));
        fake.send(&mut app, window, moved(out, none));
        // Its image under the pointer, its window showing the tab before
        // it, the last, its node nowhere in its bar.
        let image = fake
            .drag_image()
            .unwrap_or_else(|| panic!("an image: {place}"))
            .frame;
        let pointer = on_screen(&fake, window, out);
        assert!(image.contains(pointer), "{place}: {image:?} {pointer:?}");
        let view = bar(&app, window).unwrap();
        assert!(view.surface.carried_out(), "{place}");
        run_until(&mut fake, &mut app, |_, app| active(app, window) == ids[1]);
        // The pointer moves it.
        let further = Point {
            x: out.x + 10.0,
            y: out.y + 20.0,
        };
        fake.send(&mut app, window, moved(further, none));
        let moved_image = fake.drag_image().unwrap().frame;
        assert_eq!(
            (moved_image.x - image.x, moved_image.y - image.y),
            (10.0, 20.0),
            "{place}"
        );
        // Back in its bar, at its place: no image, the tab shown again.
        fake.send(&mut app, window, moved(last, none));
        assert_eq!(fake.drag_image(), None, "{place}");
        assert_eq!(fake.drag_image_hides(), [None], "{place}");
        assert!(!bar(&app, window).unwrap().surface.carried_out());
        run_until(&mut fake, &mut app, |_, app| active(app, window) == ids[2]);
        fake.send(&mut app, window, click(false, last, none, 1));
        settle(&mut fake, &mut app);
        assert_eq!(order(&app, window), ids, "{place}");
        assert_eq!(fake.windows().count(), 1, "{place}");
    }
}

#[test]
fn escape_slides_a_tab_dragged_out_of_its_bar_back_to_its_place() {
    let none = Modifiers::NONE;
    let (mut fake, mut app, window) = three_tabs("unified", "top");
    app.animates = true;
    let ids = order(&app, window);
    let last = middle_of(&fake, &app, window, &tab_key(ids[2]));
    let home = frame_of(&fake, &app, window, &tab_key(ids[2]));
    // Out of its bar, and 40 points before its place along it.
    let out = Point {
        x: last.x - 40.0,
        y: 300.0,
    };
    fake.send(&mut app, window, click(true, last, none, 1));
    fake.send(&mut app, window, moved(out, none));
    assert!(fake.drag_image().is_some());
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::Escape, "\u{1b}", none, true),
    );
    // The image slides back to the tab's place in its bar, on the screen,
    // where its bar lays it out, shrinking into it.
    let [Some(back)] = fake.drag_image_hides()[..] else {
        panic!("a slide back: {:?}", fake.drag_image_hides());
    };
    assert!(back.at.contains(on_screen(&fake, window, last)), "{back:?}");
    assert!(near(back.at, home), "{back:?} {home:?}");
    assert_eq!(back.duration, motion::GOES.lasts);
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::Escape, "\u{1b}", none, false),
    );
    fake.send(&mut app, window, click(false, out, none, 1));
    run_until(&mut fake, &mut app, |_, app| active(app, window) == ids[2]);
    settle(&mut fake, &mut app);
    assert_eq!(order(&app, window), ids);
    assert_eq!(fake.windows().count(), 1);
    assert!(!bar(&app, window).unwrap().surface.carried_out());
}

/// The frame of the bar's node of `key`, on the fake's screen, where its
/// bar lays it out.
fn frame_of(fake: &Fake, app: &App, window: WindowId, key: &str) -> ScreenRect {
    let scale = fake.window(window).unwrap().size.scale;
    let corner = fake.window_frame(window).expect("the window's frame");
    let view = bar(app, window).expect("the bar");
    let frame = view.frame.expect("the bar's frame");
    let node = view.surface.tree.by_key(&key.into()).expect("the node");
    let at = view.surface.layout.frame(&view.surface.tree, node).unwrap();
    ScreenRect {
        x: corner.x + f64::from(frame.x + at.x) / scale,
        y: corner.y + f64::from(frame.y + at.y) / scale,
        width: f64::from(at.width) / scale,
        height: f64::from(at.height) / scale,
    }
}

/// Whether `one` and `other` are the same frame, within a hundredth of a
/// point, as the pixels' rounding leaves them.
fn near(one: ScreenRect, other: ScreenRect) -> bool {
    [
        one.x - other.x,
        one.y - other.y,
        one.width - other.width,
        one.height - other.height,
    ]
    .iter()
    .all(|apart| apart.abs() < 0.01)
}

/// `frame`, `by` points further along a bar: down a column, or across.
fn along_frame(frame: ScreenRect, by: f64, column: bool) -> ScreenRect {
    if column {
        ScreenRect {
            y: frame.y + by,
            ..frame
        }
    } else {
        ScreenRect {
            x: frame.x + by,
            ..frame
        }
    }
}

/// `at`, `by` points further along a bar: down a column, or across.
fn along_bar(at: Point, by: f64, column: bool) -> Point {
    if column {
        Point { y: at.y + by, ..at }
    } else {
        Point { x: at.x + by, ..at }
    }
}

#[test]
fn a_tab_leaves_its_bar_past_it_or_past_its_window_s_edge_and_comes_back_within_them() {
    let none = Modifiers::NONE;
    for (style, position) in [
        ("unified", "top"),
        ("standard", "bottom"),
        ("seamless", "left"),
    ] {
        let (mut fake, mut app, window) = three_tabs(style, position);
        let ids = order(&app, window);
        let place = format!("{style} at the {position}");
        let column = position == "left";
        let size = fake.window(window).unwrap().size;
        let frame = bar(&app, window).unwrap().frame.unwrap();
        let points = |pixels: f32| f64::from(pixels) / size.scale;
        let (left, top) = (points(frame.x), points(frame.y));
        let (right, bottom) = (
            points(frame.x + frame.width),
            points(frame.y + frame.height),
        );
        let tab = middle_of(&fake, &app, window, &tab_key(ids[1]));
        // `by` points past the bar, across it: before it, or after it.
        let before = |by: f64| {
            if column {
                Point {
                    x: left - by,
                    ..tab
                }
            } else {
                Point { y: top - by, ..tab }
            }
        };
        let after = |by: f64| {
            if column {
                Point {
                    x: right + by,
                    ..tab
                }
            } else {
                Point {
                    y: bottom + by,
                    ..tab
                }
            }
        };
        // `by` points past the window's edges, along the bar: its near
        // one, or its far one.
        let near_edge = |by: f64| {
            if column {
                Point { y: -by, ..tab }
            } else {
                Point { x: -by, ..tab }
            }
        };
        let far_edge = |by: f64| {
            if column {
                Point {
                    y: size.points.height + by,
                    ..tab
                }
            } else {
                Point {
                    x: size.points.width + by,
                    ..tab
                }
            }
        };
        // Whether the tab is out of its bar, its image showing with it.
        let out = |fake: &Fake, app: &App, what: &str| {
            let carried = bar(app, window).unwrap().surface.carried_out();
            assert_eq!(fake.drag_image().is_some(), carried, "{place}: {what}");
            carried
        };
        fake.send(&mut app, window, click(true, tab, none, 1));
        // Across the bar, on each side: in it within the margin, out past
        // it, and back in within it again.
        for (side, past) in [
            ("before", &before as &dyn Fn(f64) -> Point),
            ("after", &after),
        ] {
            for (by, wanted) in [
                (23.0, false),
                (25.0, true),
                (23.0, false),
                (25.0, true),
                (0.0, false),
            ] {
                fake.send(&mut app, window, moved(past(by), none));
                let what = format!("{by} {side} the bar");
                assert_eq!(out(&fake, &app, &what), wanted, "{place}: {what}");
            }
        }
        // Along the bar, past each of the window's edges: likewise.
        for (side, past) in [
            ("the near", &near_edge as &dyn Fn(f64) -> Point),
            ("the far", &far_edge),
        ] {
            for (by, wanted) in [
                (23.0, false),
                (25.0, true),
                (23.0, false),
                (25.0, true),
                (-1.0, false),
            ] {
                fake.send(&mut app, window, moved(past(by), none));
                let what = format!("{by} past {side} edge");
                assert_eq!(out(&fake, &app, &what), wanted, "{place}: {what}");
            }
        }
        // Dropped at its place, it stays there.
        fake.send(&mut app, window, moved(tab, none));
        fake.send(&mut app, window, click(false, tab, none, 1));
        settle(&mut fake, &mut app);
        assert_eq!(order(&app, window), ids, "{place}");
        assert_eq!(shown_order(&app, window), ids, "{place}");
        assert_eq!(fake.windows().count(), 1, "{place}");
        assert_eq!(fake.drag_image(), None, "{place}");
    }
}

#[test]
fn a_dragged_tab_s_image_grows_from_the_tab_as_it_leaves_its_bar_and_shrinks_into_it_back_there() {
    let none = Modifiers::NONE;
    for (style, position) in [
        ("unified", "top"),
        ("standard", "bottom"),
        ("seamless", "left"),
    ] {
        let (mut fake, mut app, window) = three_tabs(style, position);
        app.animates = true;
        let ids = order(&app, window);
        let place = format!("{style} at the {position}");
        let column = position == "left";
        let key = tab_key(ids[1]);
        let tab = middle_of(&fake, &app, window, &key);
        let home = frame_of(&fake, &app, window, &key);
        // Into the panes, across the bar, well past it, and 12 points
        // further along the bar.
        let across = match position {
            "left" => Point {
                x: tab.x + 300.0,
                ..tab
            },
            "top" => Point { y: 300.0, ..tab },
            _ => Point { y: 100.0, ..tab },
        };
        let out = along_bar(across, 12.0, column);
        fake.send(&mut app, window, click(true, tab, none, 1));
        fake.send(&mut app, window, moved(out, none));
        // The image, whole, grows from where the tab showed in its bar,
        // under the pointer along it; its part is the tab, of its size,
        // under the pointer where the press grabbed it, within the image.
        let [(image, grows)] = fake.drag_image_motions()[..] else {
            panic!("{place}: one motion: {:?}", fake.drag_image_motions());
        };
        assert_eq!(fake.drag_image(), Some(image), "{place}");
        assert!(image.whole, "{place}");
        let left = along_frame(home, 12.0, column);
        assert!(near(grows.at, left), "{place}: {grows:?} {left:?}");
        assert_eq!(grows.duration, motion::COMES.lasts, "{place}");
        let pointer = on_screen(&fake, window, out);
        let under = ScreenRect {
            x: pointer.x - home.width / 2.0,
            y: pointer.y - home.height / 2.0,
            ..home
        };
        assert!(near(image.part, under), "{place}: {image:?} {under:?}");
        let (frame, part) = (image.frame, image.part);
        assert!(
            part.x > frame.x
                && part.y > frame.y
                && part.x + part.width < frame.x + frame.width
                && part.y + part.height < frame.y + frame.height,
            "{place}: {image:?}"
        );
        // The pointer moves it, its part with it, at once.
        let further = Point {
            x: out.x + 10.0,
            y: out.y + 20.0,
        };
        fake.send(&mut app, window, moved(further, none));
        let moved_image = fake.drag_image().unwrap();
        assert_eq!(
            (moved_image.frame.x - frame.x, moved_image.frame.y - frame.y),
            (10.0, 20.0),
            "{place}"
        );
        assert_eq!(
            (moved_image.part.x - part.x, moved_image.part.y - part.y),
            (10.0, 20.0),
            "{place}"
        );
        assert!(moved_image.whole, "{place}");
        assert_eq!(fake.drag_image_motions().len(), 1, "{place}");
        assert_eq!(fake.drag_image_hides(), [], "{place}");
        // Back over its bar, 8 points before its place along it: the
        // image shrinks into the tab where the bar shows it again.
        let back = along_bar(tab, -8.0, column);
        fake.send(&mut app, window, moved(back, none));
        assert_eq!(fake.drag_image(), None, "{place}");
        let [Some(shrinks)] = fake.drag_image_hides()[..] else {
            panic!("{place}: a way back: {:?}", fake.drag_image_hides());
        };
        let shown = along_frame(home, -8.0, column);
        assert!(near(shrinks.at, shown), "{place}: {shrinks:?} {shown:?}");
        assert_eq!(shrinks.duration, motion::GOES.lasts, "{place}");
        // Out again, it grows from where it shows now; and Escape puts
        // it back at its place.
        fake.send(&mut app, window, moved(across, none));
        let [_, (again, grows)] = fake.drag_image_motions()[..] else {
            panic!("{place}: two motions: {:?}", fake.drag_image_motions());
        };
        assert!(again.whole, "{place}");
        assert!(near(grows.at, home), "{place}: {grows:?} {home:?}");
        fake.send(
            &mut app,
            window,
            key_event(KeyCode::Escape, "\u{1b}", none, true),
        );
        let [_, Some(slides)] = fake.drag_image_hides()[..] else {
            panic!("{place}: a slide back: {:?}", fake.drag_image_hides());
        };
        assert!(near(slides.at, home), "{place}: {slides:?} {home:?}");
    }
}

#[test]
fn a_dragged_tab_s_image_grows_and_shrinks_as_slowly_as_a_look_at_the_animations_slows_them() {
    let none = Modifiers::NONE;
    let (mut fake, mut app, window) = three_tabs("unified", "top");
    app.animates = true;
    app.motion_clock = crate::app::pane_motion::Clock::slowed(Some("10"), Instant::now());
    let ids = order(&app, window);
    let tab = middle_of(&fake, &app, window, &tab_key(ids[1]));
    fake.send(&mut app, window, click(true, tab, none, 1));
    fake.send(&mut app, window, moved(Point { y: 300.0, ..tab }, none));
    fake.send(&mut app, window, moved(tab, none));
    let grows: Vec<Duration> = fake
        .drag_image_motions()
        .iter()
        .map(|(_, motion)| motion.duration)
        .collect();
    assert_eq!(grows, [motion::COMES.lasts * 10]);
    let shrinks: Vec<Option<Duration>> = fake
        .drag_image_hides()
        .iter()
        .map(|hide| hide.map(|motion| motion.duration))
        .collect();
    assert_eq!(shrinks, [Some(motion::GOES.lasts * 10)]);
}

#[test]
fn a_dragged_tab_s_image_comes_and_goes_at_once_where_nothing_animates() {
    let none = Modifiers::NONE;
    for reduce in [true, false] {
        let more = if reduce {
            ""
        } else {
            "[window]\nanimations = false\n"
        };
        let (mut fake, mut app, window) = tabs_running("unified", "top", 3, idle(), more);
        app.animates = true;
        fake.set_reduce_motion(reduce);
        let ids = order(&app, window);
        let tab = middle_of(&fake, &app, window, &tab_key(ids[1]));
        let out = Point { y: 300.0, ..tab };
        fake.send(&mut app, window, click(true, tab, none, 1));
        // Out, back, out again, and Escape.
        fake.send(&mut app, window, moved(out, none));
        assert!(fake.drag_image().is_some_and(|image| image.whole));
        fake.send(&mut app, window, moved(tab, none));
        assert_eq!(fake.drag_image(), None, "{reduce}");
        fake.send(&mut app, window, moved(out, none));
        fake.send(
            &mut app,
            window,
            key_event(KeyCode::Escape, "\u{1b}", none, true),
        );
        assert_eq!(fake.drag_image(), None, "{reduce}");
        assert_eq!(fake.drag_image_motions(), [], "{reduce}");
        assert_eq!(fake.drag_image_hides(), [None, None], "{reduce}");
    }
}

#[test]
fn a_tab_dropped_out_of_every_window_opens_one_of_its_own_under_the_pointer() {
    let none = Modifiers::NONE;
    let (mut fake, mut app, window) = three_tabs("unified", "top");
    let ids = order(&app, window);
    let size = fake.window(window).unwrap().size;
    let second = middle_of(&fake, &app, window, &tab_key(ids[1]));
    // Far below and to the right, where no window is.
    let away = Point {
        x: second.x + 1500.0,
        y: 1200.0,
    };
    fake.send(&mut app, window, click(true, second, none, 1));
    fake.send(&mut app, window, moved(away, none));
    let dropped = on_screen(&fake, window, away);
    assert_eq!(fake.window_at(dropped), None);
    fake.send(&mut app, window, click(false, away, none, 1));
    assert_eq!(fake.drag_image(), None);
    run_until(&mut fake, &mut app, |fake, _| fake.windows().count() == 2);
    let new = fake.windows().find(|&open| open != window).unwrap();
    run_until(&mut fake, &mut app, |_, app| app.windows.contains_key(&new));
    assert_eq!(order(&app, new), [ids[1]]);
    assert_eq!(order(&app, window), [ids[0], ids[2]]);
    // Of its window's size, the pointer over its first tab's place, where
    // the press grabbed the tab, its middle.
    let frame = fake.window_frame(new).unwrap();
    assert_eq!(frame.width, size.points.width);
    assert_eq!(frame.height, size.points.height);
    let first = middle_of(&fake, &app, window, &tab_key(ids[0]));
    assert!(
        (frame.x + first.x - dropped.x).abs() < 1.0 && (frame.y + first.y - dropped.y).abs() < 1.0,
        "{frame:?} {first:?} {dropped:?}"
    );
}

#[test]
fn a_tab_dragged_among_the_others_goes_over_their_progresses_which_the_frame_draws() {
    let none = Modifiers::NONE;
    // Each tab's program tells a progress of 40 percent, then, after a
    // line, one of no known end.
    let telling = shell(
        "printf '\\033]9;4;1;40\\a'; echo ready; read line; printf '\\033]9;4;3\\a'; read line",
    );
    // The tabs' outlines alone, without the window's strip of the same
    // progress.
    let without_strip = "\n[plugins.progress]\nenabled = false\n";
    let (mut fake, mut app, window) = tabs_running("unified", "top", 3, telling, without_strip);
    fake.set_draws_fills(true);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let ids = order(&app, window);
    let platform = |fake: &Fake| {
        let shown = fake.window(window).unwrap();
        (shown.fills.len(), shown.sweeps.len())
    };
    let covered = |app: &App| bar(app, window).map_or(0, |view| view.surface.covered.len());
    let drag = |fake: &mut Fake, app: &mut App| {
        let first = middle_of(fake, app, window, &tab_key(ids[0]));
        let along = Point {
            x: first.x + 40.0,
            ..first
        };
        fake.send(app, window, click(true, first, none, 1));
        fake.send(app, window, moved(along, none));
        settle(fake, app);
        along
    };
    let drop = |fake: &mut Fake, app: &mut App, at: Point| {
        fake.send(
            app,
            window,
            key_event(KeyCode::Escape, "\u{1b}", none, true),
        );
        fake.send(app, window, click(false, at, none, 1));
        settle(fake, app);
    };
    // What a wait that fails tells: the fills and sweeps last seen, and
    // each tab's marks and screen.
    let seen = std::cell::Cell::new((0, 0));
    let told = |app: &App| {
        let shown = app.workspace.window(app.windows[&window].window).unwrap();
        let tabs: Vec<String> = shown
            .tabs()
            .iter()
            .map(|&tab| {
                let tab = app.workspace.tab(tab).unwrap();
                let pane = app.workspace.pane(tab.active_pane()).unwrap();
                let rows: Vec<String> = screen_of(pane)
                    .into_iter()
                    .filter(|row| !row.is_empty())
                    .collect();
                format!("{:?} {rows:?}", tab.marks())
            })
            .collect();
        format!(
            "{:?} of the platform, {} covered, {tabs:#?}",
            seen.get(),
            covered(app)
        )
    };
    // The outlines' fills, the window server's; then, as the first goes
    // over the others, theirs the frame's, its own still the window
    // server's.
    run_until_or(
        &mut fake,
        &mut app,
        |fake, _| {
            seen.set(platform(fake));
            seen.get() == (3, 0)
        },
        told,
    );
    let at = drag(&mut fake, &mut app);
    assert_eq!((platform(&fake), covered(&app)), ((1, 0), 2));
    drop(&mut fake, &mut app, at);
    assert_eq!((platform(&fake), covered(&app)), ((3, 0), 0));
    // The outlines' sweeps likewise.
    let shown = app.workspace.window(app.windows[&window].window).unwrap();
    for tab in shown.tabs().to_vec() {
        let pane = app.workspace.tab(tab).unwrap().active_pane();
        app.workspace.pane(pane).unwrap().text("\n");
    }
    run_until(&mut fake, &mut app, |fake, _| platform(fake) == (0, 3));
    let at = drag(&mut fake, &mut app);
    assert_eq!((platform(&fake), covered(&app)), ((0, 1), 2));
    drop(&mut fake, &mut app, at);
    assert_eq!((platform(&fake), covered(&app)), ((0, 3), 0));
}

#[test]
fn another_button_during_a_tab_s_drag_leaves_the_drag_under_way() {
    let none = Modifiers::NONE;
    let (mut fake, mut app, window) = three_tabs("unified", "top");
    let ids = order(&app, window);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let first = middle_of(&fake, &app, window, &tab_key(ids[0]));
    let out = Point { y: 300.0, ..first };
    fake.send(&mut app, window, click(true, first, none, 1));
    fake.send(&mut app, window, moved(out, none));
    assert!(app.tab_dragged_of(window));
    // A tap of two fingers, the secondary button's press and release.
    fake.send(&mut app, window, press(MouseButton::Right, true, out, none));
    fake.send(
        &mut app,
        window,
        press(MouseButton::Right, false, out, none),
    );
    assert!(app.tab_dragged_of(window));
    assert_eq!(order(&app, window), ids);
    // Its own button's release ends it, back over its bar, the tab there.
    fake.send(&mut app, window, moved(first, none));
    fake.send(&mut app, window, click(false, first, none, 1));
    assert!(!app.tab_dragged_of(window));
    settle(&mut fake, &mut app);
    assert_eq!(order(&app, window), ids);
    assert_eq!(shown_order(&app, window), ids);
}

#[test]
fn a_tab_s_context_menu_leaves_the_window_s_next_clicks_where_they_fall() {
    let none = Modifiers::NONE;
    let (mut fake, mut app, window) = three_tabs("unified", "top");
    let ids = order(&app, window);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let first = middle_of(&fake, &app, window, &tab_key(ids[0]));
    // The secondary button's press opens the tab's menu, the platform's,
    // whose own loop takes the release.
    fake.send(
        &mut app,
        window,
        press(MouseButton::Right, true, first, none),
    );
    run_until(&mut fake, &mut app, |fake, _| {
        !fake.context_menus().is_empty()
    });
    assert_eq!(app.windows[&window].captured, None);
    fake.send(&mut app, window, WindowEvent::ContextMenuClosed);
    settle(&mut fake, &mut app);
    // A click on another tab shows it.
    let third = middle_of(&fake, &app, window, &tab_key(ids[2]));
    fake.send(&mut app, window, click(true, third, none, 1));
    fake.send(&mut app, window, click(false, third, none, 1));
    settle(&mut fake, &mut app);
    assert_eq!(active(&app, window), ids[2]);
}

#[test]
fn the_room_that_a_tab_opened_in_another_bar_closes_as_its_window_closes() {
    let none = Modifiers::NONE;
    let (mut fake, mut app, window) = three_tabs("unified", "top");
    let ids = order(&app, window);
    app.run(&mut fake, "window.new", Args::new());
    run_until(&mut fake, &mut app, |fake, _| fake.windows().count() == 2);
    let other = fake.windows().find(|&open| open != window).unwrap();
    fake.set_window_origin(
        other,
        ScreenPoint {
            x: 1000.0,
            y: 400.0,
        },
    );
    fake.raise(other);
    fake.send(&mut app, other, WindowEvent::Focused(true));
    app.run(&mut fake, "tabs.new", Args::new());
    run_until(&mut fake, &mut app, |_, app| {
        app.windows.contains_key(&other)
            && shown_order(app, other).len() == 2
            && bar(app, other).is_some_and(|view| view.frame.is_some())
    });
    let theirs = order(&app, other);
    fake.send(&mut app, other, WindowEvent::Focused(false));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let first = middle_of(&fake, &app, window, &tab_key(ids[0]));
    let their_first = middle_of(&fake, &app, other, &tab_key(theirs[0]));
    let target = on_screen(
        &fake,
        other,
        Point {
            x: their_first.x - 20.0,
            ..their_first
        },
    );
    let corner = fake.window_frame(window).unwrap();
    let over = Point {
        x: target.x - corner.x,
        y: target.y - corner.y,
    };
    fake.send(&mut app, window, click(true, first, none, 1));
    fake.send(&mut app, window, moved(Point { y: 300.0, ..first }, none));
    fake.send(&mut app, window, moved(over, none));
    assert_eq!(bar(&app, other).unwrap().surface.room(), Some(0));
    // The window that the tab comes from closes under the drag.
    app.close(&mut fake, window);
    assert!(!app.tab_dragged_of(window));
    assert_eq!(bar(&app, other).unwrap().surface.room(), None);
    assert_eq!(order(&app, other), theirs);
}

#[test]
fn a_tab_dropped_on_another_window_s_bar_goes_there_at_the_room_that_it_opened() {
    let none = Modifiers::NONE;
    let (mut fake, mut app, window) = three_tabs("unified", "top");
    let ids = order(&app, window);
    // Another window, of two tabs, below and to the right, in front.
    app.run(&mut fake, "window.new", Args::new());
    run_until(&mut fake, &mut app, |fake, _| fake.windows().count() == 2);
    let other = fake.windows().find(|&open| open != window).unwrap();
    fake.set_window_origin(
        other,
        ScreenPoint {
            x: 1000.0,
            y: 400.0,
        },
    );
    fake.raise(other);
    fake.send(&mut app, other, WindowEvent::Focused(true));
    app.run(&mut fake, "tabs.new", Args::new());
    run_until(&mut fake, &mut app, |_, app| {
        app.windows.contains_key(&other)
            && shown_order(app, other).len() == 2
            && bar(app, other).is_some_and(|view| view.frame.is_some())
    });
    let theirs = order(&app, other);
    fake.send(&mut app, other, WindowEvent::Focused(false));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    // The first tab of the window, over the other's bar, before the middle
    // of its first tab.
    let first = middle_of(&fake, &app, window, &tab_key(ids[0]));
    let their_first = middle_of(&fake, &app, other, &tab_key(theirs[0]));
    let target = on_screen(
        &fake,
        other,
        Point {
            x: their_first.x - 20.0,
            ..their_first
        },
    );
    let corner = fake.window_frame(window).unwrap();
    let over = Point {
        x: target.x - corner.x,
        y: target.y - corner.y,
    };
    fake.send(&mut app, window, click(true, first, none, 1));
    fake.send(&mut app, window, moved(Point { y: 300.0, ..first }, none));
    fake.send(&mut app, window, moved(over, none));
    assert_eq!(fake.window_at(target), Some(other));
    // Its tabs slide aside from the first.
    assert_eq!(bar(&app, other).unwrap().surface.room(), Some(0));
    fake.send(&mut app, window, click(false, over, none, 1));
    let wanted = vec![ids[0], theirs[0], theirs[1]];
    run_until(&mut fake, &mut app, |_, app| {
        order(app, other) == wanted && shown_order(app, other) == wanted
    });
    assert_eq!(order(&app, window), [ids[1], ids[2]]);
    assert_eq!(active(&app, other), ids[0]);
    assert_eq!(fake.focus_requests().last(), Some(&other));
}

#[test]
fn a_dragged_tab_s_image_shrinks_into_the_tab_over_another_window_s_bar_and_grows_out_of_it() {
    let none = Modifiers::NONE;
    for animates in [true, false] {
        let (mut fake, mut app, window) = three_tabs("unified", "top");
        let ids = order(&app, window);
        // Another window, of two tabs, below and to the right, in front.
        app.run(&mut fake, "window.new", Args::new());
        run_until(&mut fake, &mut app, |fake, _| fake.windows().count() == 2);
        let other = fake.windows().find(|&open| open != window).unwrap();
        fake.set_window_origin(
            other,
            ScreenPoint {
                x: 1000.0,
                y: 400.0,
            },
        );
        fake.raise(other);
        fake.send(&mut app, other, WindowEvent::Focused(true));
        app.run(&mut fake, "tabs.new", Args::new());
        run_until(&mut fake, &mut app, |_, app| {
            app.windows.contains_key(&other)
                && shown_order(app, other).len() == 2
                && bar(app, other).is_some_and(|view| view.frame.is_some())
        });
        let theirs = order(&app, other);
        fake.send(&mut app, other, WindowEvent::Focused(false));
        fake.send(&mut app, window, WindowEvent::Focused(true));
        app.animates = animates;
        fake.set_reduce_motion(!animates);
        // The first tab of the window, out of its bar, then over the
        // other's bar, before the middle of its first tab.
        let first = middle_of(&fake, &app, window, &tab_key(ids[0]));
        let their_first = middle_of(&fake, &app, other, &tab_key(theirs[0]));
        // A point of the other window's content, from this window's.
        let (corner, theirs_corner) = (
            fake.window_frame(window).unwrap(),
            fake.window_frame(other).unwrap(),
        );
        let from_other = |at: Point| Point {
            x: theirs_corner.x + at.x - corner.x,
            y: theirs_corner.y + at.y - corner.y,
        };
        let over = from_other(Point {
            x: their_first.x - 20.0,
            ..their_first
        });
        fake.send(&mut app, window, click(true, first, none, 1));
        fake.send(&mut app, window, moved(Point { y: 300.0, ..first }, none));
        let grown = usize::from(animates);
        assert!(fake.drag_image().is_some_and(|image| image.whole));
        assert_eq!(fake.drag_image_motions().len(), grown, "{animates}");
        // Over the other's bar, which opens a room for it: its part
        // alone, the tab, shrinking into it where it is.
        fake.send(&mut app, window, moved(over, none));
        assert_eq!(bar(&app, other).unwrap().surface.room(), Some(0));
        let shrunk = fake.drag_image().expect("an image");
        assert!(!shrunk.whole, "{animates}");
        let pointer = on_screen(&fake, window, over);
        assert!(shrunk.part.contains(pointer), "{shrunk:?} {pointer:?}");
        let wanted = animates.then_some((
            shrunk,
            DragMotion {
                at: shrunk.part,
                duration: motion::GOES.lasts,
            },
        ));
        assert_eq!(fake.drag_image_motions().get(grown), wanted.as_ref());
        // Along that bar, it moves at once, the tab alone still.
        let on = Point {
            x: over.x + 5.0,
            ..over
        };
        fake.send(&mut app, window, moved(on, none));
        assert!(fake.drag_image().is_some_and(|image| !image.whole));
        assert_eq!(fake.drag_image_motions().len(), 2 * grown, "{animates}");
        // Out of that bar, into the other window's panes: whole again,
        // growing from the tab where it is, the room closed.
        let below = from_other(Point {
            x: their_first.x,
            y: their_first.y + 200.0,
        });
        fake.send(&mut app, window, moved(below, none));
        assert_eq!(bar(&app, other).unwrap().surface.room(), None);
        let whole = fake.drag_image().expect("an image");
        assert!(whole.whole, "{animates}");
        let wanted = animates.then_some((
            whole,
            DragMotion {
                at: whole.part,
                duration: motion::COMES.lasts,
            },
        ));
        assert_eq!(fake.drag_image_motions().get(2 * grown), wanted.as_ref());
        assert_eq!(fake.drag_image_motions().len(), 3 * grown, "{animates}");
        // That bar takes it again near it, under it, and no further.
        let their_bar = bar(&app, other).unwrap().frame.unwrap();
        let scale = fake.window(other).unwrap().size.scale;
        let under = |by: f64| {
            from_other(Point {
                x: their_first.x - 20.0,
                y: f64::from(their_bar.y + their_bar.height) / scale + by,
            })
        };
        fake.send(&mut app, window, moved(under(25.0), none));
        assert_eq!(bar(&app, other).unwrap().surface.room(), None);
        assert!(fake.drag_image().is_some_and(|image| image.whole));
        fake.send(&mut app, window, moved(under(23.0), none));
        assert_eq!(bar(&app, other).unwrap().surface.room(), Some(0));
        assert!(fake.drag_image().is_some_and(|image| !image.whole));
        // Dropped over the bar, it goes there, its image gone at once.
        fake.send(&mut app, window, moved(over, none));
        fake.send(&mut app, window, click(false, over, none, 1));
        assert_eq!(fake.drag_image(), None, "{animates}");
        assert_eq!(fake.drag_image_hides(), [None], "{animates}");
        let wanted = vec![ids[0], theirs[0], theirs[1]];
        run_until(&mut fake, &mut app, |_, app| {
            order(app, other) == wanted && shown_order(app, other) == wanted
        });
    }
}

#[test]
fn a_tab_dropped_on_the_settings_window_s_titlebar_goes_back() {
    let none = Modifiers::NONE;
    let (mut fake, mut app, window) = three_tabs("unified", "top");
    let ids = order(&app, window);
    // The settings' window, of a titlebar, below and to the right, in
    // front.
    fake.set_bar(28.0);
    fake.send_app(&mut app, AppEvent::Command(SETTINGS_TAB.to_owned()));
    let own = fake.windows().find(|&open| open != window).unwrap();
    app.windows.get_mut(&own).unwrap().surface = Some(fakes::Surface::default());
    fake.set_window_origin(
        own,
        ScreenPoint {
            x: 1000.0,
            y: 400.0,
        },
    );
    fake.raise(own);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let requests = fake.focus_requests().len();
    // The first tab, over the settings' window's titlebar.
    let first = middle_of(&fake, &app, window, &tab_key(ids[0]));
    let target = on_screen(&fake, own, Point { x: 300.0, y: 10.0 });
    let corner = fake.window_frame(window).unwrap();
    let over = Point {
        x: target.x - corner.x,
        y: target.y - corner.y,
    };
    fake.send(&mut app, window, click(true, first, none, 1));
    fake.send(&mut app, window, moved(Point { y: 300.0, ..first }, none));
    fake.send(&mut app, window, moved(over, none));
    assert_eq!(fake.window_at(target), Some(own));
    fake.send(&mut app, window, click(false, over, none, 1));
    settle(&mut fake, &mut app);
    // Back in its bar, the settings' window not brought forward.
    assert_eq!(order(&app, window), ids);
    assert!(!fake.focus_requests()[requests..].contains(&own));
}

#[test]
fn a_window_of_a_tab_alone_dropped_out_of_every_window_moves_there() {
    let none = Modifiers::NONE;
    let config = Config::parse(
        "[plugins.tabs]\nhide-when-single = false\n",
        std::path::Path::new("config.toml"),
    )
    .unwrap();
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(Some(drawing), config, None).with_program(idle());
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    app.windows.get_mut(&window).unwrap().surface = Some(fakes::Surface::default());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| {
        shown_order(app, window).len() == 1
            && bar(app, window).is_some_and(|view| view.frame.is_some())
    });
    let ids = order(&app, window);
    let tab = middle_of(&fake, &app, window, &tab_key(ids[0]));
    let away = Point {
        x: tab.x + 1500.0,
        y: 1200.0,
    };
    let dropped = on_screen(&fake, window, away);
    fake.send(&mut app, window, click(true, tab, none, 1));
    fake.send(&mut app, window, moved(away, none));
    fake.send(&mut app, window, click(false, away, none, 1));
    settle(&mut fake, &mut app);
    // The same window, its tab under the pointer.
    assert_eq!(fake.windows().collect::<Vec<_>>(), [window]);
    assert_eq!(order(&app, window), ids);
    let frame = fake.window_frame(window).unwrap();
    assert!(
        (frame.x + tab.x - dropped.x).abs() < 1.0 && (frame.y + tab.y - dropped.y).abs() < 1.0,
        "{frame:?} {tab:?} {dropped:?}"
    );
}

#[test]
fn the_protected_input_leaves_the_title_for_its_tab_where_a_tab_bar_shows() {
    let (mut fake, mut app, window) = three_tabs("unified", "top");
    fake.send_app(
        &mut app,
        AppEvent::Command("app.secure-keyboard-entry".to_owned()),
    );
    settle(&mut fake, &mut app);
    assert!(fake.secure_input().0);
    let title = fake.window(window).unwrap().title.clone();
    assert!(!title.starts_with(SECURE_MARK), "{title}");
    let shown = app.workspace.window(app.windows[&window].window).unwrap();
    let marked: Vec<bool> = shown
        .tabs()
        .iter()
        .map(|&tab| app.workspace.tab(tab).unwrap().marks().secure)
        .collect();
    assert_eq!(marked, [false, false, true]);
    // The lock goes with the tab that shows.
    app.run(&mut fake, "tabs.goto", {
        let mut args = Args::new();
        args.insert(
            "index".to_owned(),
            lokyr_kernel::commands::Value::Integer(1),
        );
        args
    });
    settle(&mut fake, &mut app);
    let shown = app.workspace.window(app.windows[&window].window).unwrap();
    let marked: Vec<bool> = shown
        .tabs()
        .iter()
        .map(|&tab| app.workspace.tab(tab).unwrap().marks().secure)
        .collect();
    assert_eq!(marked, [true, false, false]);
    assert!(fake.secure_input().0);
}

/// The labels of the nodes of `window`'s bar under the tab `id`.
fn labels_of(app: &App, window: WindowId, id: u64) -> Vec<String> {
    let Some(view) = bar(app, window) else {
        return Vec::new();
    };
    let tree = &view.surface.tree;
    let Some(tab) = tree.by_key(&tab_key(id).as_str().into()) else {
        return Vec::new();
    };
    let mut labels = Vec::new();
    let mut left = vec![tab];
    while let Some(node) = left.pop() {
        labels.extend(tree.label(node).map(str::to_owned));
        left.extend(tree.children(node).iter().rev().copied());
    }
    labels
}

/// The key of a single tab's title in the titlebar, as the tabs plugin
/// draws it.
const TITLE: &str = "title";

/// The labels of every node of `window`'s bar, or of its single tab's
/// title.
fn bar_labels(app: &App, window: WindowId) -> Vec<String> {
    let Some(view) = bar(app, window) else {
        return Vec::new();
    };
    let tree = &view.surface.tree;
    let mut labels = Vec::new();
    let mut left: Vec<_> = tree.root().into_iter().collect();
    while let Some(node) = left.pop() {
        labels.extend(tree.label(node).map(str::to_owned));
        left.extend(tree.children(node).iter().rev().copied());
    }
    labels
}

#[test]
fn a_single_tab_s_title_shows_its_window_s_bell_until_the_window_takes_the_focus() {
    let ringing = shell("echo ready; read line; printf '\\a'; read line");
    let (mut fake, mut app, window) = tabs_running("unified", "top", 1, ringing, "");
    let rang = |app: &App| bar_labels(app, window).contains(&"Bell".to_owned());
    assert!(!rang(&app));
    fake.send(&mut app, window, WindowEvent::Focused(false));
    let shown = app.workspace.window(app.windows[&window].window).unwrap();
    let pane = app.workspace.tab(shown.active_tab()).unwrap().active_pane();
    // Its program rings after a line.
    app.workspace.pane(pane).unwrap().text("\n");
    run_until(&mut fake, &mut app, |_, app| rang(app));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| !rang(app));
}

#[test]
fn a_bar_in_the_titlebar_shows_the_shown_tab_s_bell_while_the_window_has_not_the_focus() {
    let ringing = shell("echo ready; read line; printf '\\a'; read line");
    let (mut fake, mut app, window) = tabs_running("unified", "top", 2, ringing, "");
    let shown = app.workspace.window(app.windows[&window].window).unwrap();
    let active_tab = shown.active_tab();
    let rang = |app: &App| labels_of(app, window, active_tab.get()).contains(&"Bell".to_owned());
    assert!(!rang(&app));
    fake.send(&mut app, window, WindowEvent::Focused(false));
    let pane = app.workspace.tab(active_tab).unwrap().active_pane();
    app.workspace.pane(pane).unwrap().text("\n");
    run_until(&mut fake, &mut app, |_, app| rang(app));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| !rang(app));
}

#[test]
fn a_bell_behind_marks_its_own_tab_alone_on_a_bar_in_the_titlebar_or_down_a_sidebar() {
    for position in ["top", "left"] {
        let ringing = shell("echo ready; read line; printf '\\a'; read line");
        let (mut fake, mut app, window) = tabs_running("unified", position, 2, ringing, "");
        let shown = app.workspace.window(app.windows[&window].window).unwrap();
        let (behind, active_tab) = (shown.tabs()[0], shown.active_tab());
        assert_ne!(behind, active_tab);
        let rang = |app: &App, tab: lokyr_kernel::workspace::TabId| {
            labels_of(app, window, tab.get()).contains(&"Bell".to_owned())
        };
        // The tab behind rings while the window has not the focus.
        fake.send(&mut app, window, WindowEvent::Focused(false));
        let pane = app.workspace.tab(behind).unwrap().active_pane();
        app.workspace.pane(pane).unwrap().text("\n");
        run_until(&mut fake, &mut app, |_, app| rang(app, behind));
        assert!(
            app.workspace
                .window(app.windows[&window].window)
                .unwrap()
                .bell()
        );
        assert!(!rang(&app, active_tab), "{position}");
        // The focus back: the tab behind keeps its mark until it shows.
        fake.send(&mut app, window, WindowEvent::Focused(true));
        run_until(&mut fake, &mut app, |_, app| {
            !app.workspace
                .window(app.windows[&window].window)
                .unwrap()
                .bell()
        });
        assert!(rang(&app, behind), "{position}");
        assert!(!rang(&app, active_tab), "{position}");
    }
}

#[test]
fn a_hidden_tab_s_output_marks_it_on_the_bar_until_it_shows() {
    let none = Modifiers::NONE;
    let (mut fake, mut app, window) = three_tabs("unified", "top");
    let ids = order(&app, window);
    let shown = app.workspace.window(app.windows[&window].window).unwrap();
    let first = shown.tabs()[0];
    let pane = app.workspace.tab(first).unwrap().active_pane();
    // Its program echoes a key while the third tab shows.
    app.workspace.pane(pane).unwrap().text("x");
    run_until(&mut fake, &mut app, |_, app| {
        labels_of(app, window, ids[0]).contains(&"New Output".to_owned())
    });
    // Shown, it is seen.
    let at = middle_of(&fake, &app, window, &tab_key(ids[0]));
    fake.send(&mut app, window, click(true, at, none, 1));
    fake.send(&mut app, window, click(false, at, none, 1));
    run_until(&mut fake, &mut app, |_, app| {
        active(app, window) == ids[0]
            && !labels_of(app, window, ids[0]).contains(&"New Output".to_owned())
    });
}

#[test]
fn the_pointer_keeps_its_shape_while_a_tab_is_dragged() {
    use lokyr_platform_core::PointerShape;

    let none = Modifiers::NONE;
    let (mut fake, mut app, window) = three_tabs("unified", "top");
    let ids = order(&app, window);
    let held = |fake: &Fake| fake.window(window).unwrap().held_pointer;
    let first = middle_of(&fake, &app, window, &tab_key(ids[0]));
    fake.send(&mut app, window, click(true, first, none, 1));
    assert_eq!(held(&fake), None, "a press holds nothing");
    // Along the bar, then over the panes, then out of the window: the
    // tab's arrow, held.
    let along = Point {
        x: first.x + 40.0,
        ..first
    };
    fake.send(&mut app, window, moved(along, none));
    assert_eq!(held(&fake), Some(PointerShape::Arrow));
    for at in [Point { y: 300.0, ..first }, Point { x: -50.0, y: -50.0 }] {
        fake.send(&mut app, window, moved(at, none));
        assert_eq!(held(&fake), Some(PointerShape::Arrow));
    }
    // Back and dropped: let go.
    fake.send(&mut app, window, moved(first, none));
    fake.send(&mut app, window, click(false, first, none, 1));
    assert_eq!(held(&fake), None);
    // Escape lets it go too.
    fake.send(&mut app, window, click(true, first, none, 1));
    fake.send(&mut app, window, moved(along, none));
    assert_eq!(held(&fake), Some(PointerShape::Arrow));
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::Escape, "\u{1b}", none, true),
    );
    assert_eq!(held(&fake), None);
    fake.send(&mut app, window, click(false, along, none, 1));
}

#[test]
fn the_keyboard_stays_where_it_was_while_a_tab_is_dragged_over_another_pane() {
    use lokyr_kernel::workspace::Layout;
    let none = Modifiers::NONE;
    let follows = "[plugins.splits]\nfocus-follows-mouse = true\n";
    let (mut fake, mut app, window) = tabs_running("unified", "top", 2, idle(), follows);
    let ids = order(&app, window);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let goto = |index: i64| {
        let mut args = Args::new();
        args.insert(
            "index".to_owned(),
            lokyr_kernel::commands::Value::Integer(index),
        );
        args
    };
    // The first tab split, side by side, its keyboard in its new pane.
    app.run(&mut fake, "tabs.goto", goto(1));
    let mut right = Args::new();
    right.insert(
        "direction".to_owned(),
        lokyr_kernel::commands::Value::String("right".to_owned()),
    );
    app.run(&mut fake, "splits.split", right);
    run_until(&mut fake, &mut app, |_, app| {
        matches!(shown_layout(app, window), Layout::Split { .. })
    });
    app.run(&mut fake, "tabs.goto", goto(2));
    settle(&mut fake, &mut app);
    // The second tab out of its bar, the first showing, then over the
    // pane of the first without its keyboard.
    let second = middle_of(&fake, &app, window, &tab_key(ids[1]));
    fake.send(&mut app, window, click(true, second, none, 1));
    fake.send(&mut app, window, moved(Point { y: 300.0, ..second }, none));
    settle(&mut fake, &mut app);
    assert_eq!(active(&app, window), ids[0]);
    let focused = app.focused(window).unwrap();
    let other = app.windows[&window].views[0].pane;
    assert_ne!(other, focused);
    let (over, _) = in_pane(&fake, &app, window, (0.5, 0.5));
    fake.send(&mut app, window, moved(over, none));
    assert_eq!(app.focused(window), Some(focused));
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::Escape, "\u{1b}", none, true),
    );
    fake.send(&mut app, window, click(false, over, none, 1));
}

/// The layout of `window`'s active tab.
fn shown_layout(app: &App, window: WindowId) -> lokyr_kernel::workspace::Layout {
    let shown = app.workspace.window(app.windows[&window].window).unwrap();
    app.workspace
        .tab(shown.active_tab())
        .unwrap()
        .layout()
        .clone()
}

/// The pane of the tab of `id`, of one pane.
fn pane_of(app: &App, id: u64) -> lokyr_kernel::workspace::PaneId {
    app.workspace
        .tab(lokyr_kernel::workspace::TabId::of(id))
        .unwrap()
        .active_pane()
}

/// A point of `window`'s pane `at` its share across and down, in points
/// from the window's corner, and that pane's room in pixels.
fn in_pane(fake: &Fake, app: &App, window: WindowId, at: (f64, f64)) -> (Point, Rect) {
    let scale = fake.window(window).unwrap().size.scale;
    let rect = app.windows[&window].views[0].rect;
    let point = Point {
        x: (f64::from(rect.x) + f64::from(rect.width) * at.0) / scale,
        y: (f64::from(rect.y) + f64::from(rect.height) * at.1) / scale,
    };
    (point, rect)
}

#[test]
fn a_tab_dropped_on_another_window_s_pane_goes_in_beside_it_at_the_half_that_lit_up() {
    use lokyr_kernel::workspace::{Direction, Layout, Ratio};
    let none = Modifiers::NONE;
    let (mut fake, mut app, window) = three_tabs("unified", "top");
    let ids = order(&app, window);
    let moving = pane_of(&app, ids[0]);
    // Another window, of one tab, below and to the right, in front.
    app.run(&mut fake, "window.new", Args::new());
    run_until(&mut fake, &mut app, |fake, _| fake.windows().count() == 2);
    let other = fake.windows().find(|&open| open != window).unwrap();
    fake.set_window_origin(
        other,
        ScreenPoint {
            x: 1000.0,
            y: 400.0,
        },
    );
    fake.raise(other);
    run_until(&mut fake, &mut app, |_, app| {
        app.windows
            .get(&other)
            .is_some_and(|state| !state.views.is_empty())
    });
    let target = app.windows[&other].views[0].pane;
    fake.send(&mut app, window, WindowEvent::Focused(true));
    // The first tab out of its bar, over the other window's pane near each
    // of its edges: that half lights up.
    let first = middle_of(&fake, &app, window, &tab_key(ids[0]));
    fake.send(&mut app, window, click(true, first, none, 1));
    fake.send(&mut app, window, moved(Point { y: 300.0, ..first }, none));
    let over = |fake: &Fake, at: Point| {
        let target = on_screen(fake, other, at);
        let corner = fake.window_frame(window).unwrap();
        Point {
            x: target.x - corner.x,
            y: target.y - corner.y,
        }
    };
    let (_, rect) = in_pane(&fake, &app, other, (0.5, 0.5));
    let (wide, high) = (rect.width / 2, rect.height / 2);
    let halves = [
        (
            (0.1, 0.5),
            Rect {
                width: wide,
                ..rect
            },
        ),
        (
            (0.9, 0.5),
            Rect {
                x: rect.x + (rect.width - wide) as i32,
                width: wide,
                ..rect
            },
        ),
        (
            (0.5, 0.1),
            Rect {
                height: high,
                ..rect
            },
        ),
        (
            (0.5, 0.9),
            Rect {
                y: rect.y + (rect.height - high) as i32,
                height: high,
                ..rect
            },
        ),
    ];
    for (at, half) in halves {
        let (point, _) = in_pane(&fake, &app, other, at);
        fake.send(&mut app, window, moved(over(&fake, point), none));
        assert_eq!(app.lit_half(other), Some(half), "{at:?}");
        assert_eq!(app.lit_half(window), None);
    }
    // Dropped near its right edge: in there, half and half, the window
    // that took it in front, its own of the other two.
    let (point, _) = in_pane(&fake, &app, other, (0.9, 0.5));
    let at = over(&fake, point);
    fake.send(&mut app, window, moved(at, none));
    fake.send(&mut app, window, click(false, at, none, 1));
    let wanted = Layout::Split {
        direction: Direction::Horizontal,
        ratio: Some(Ratio::HALF),
        first: Box::new(Layout::Leaf(target)),
        second: Box::new(Layout::Leaf(moving)),
    };
    run_until(&mut fake, &mut app, |_, app| {
        shown_layout(app, other) == wanted && order(app, window).len() == 2
    });
    assert_eq!(order(&app, window), [ids[1], ids[2]]);
    assert_eq!(app.lit_half(other), None);
    assert_eq!(fake.focus_requests().last(), Some(&other));
}

#[test]
fn a_tab_of_splits_dropped_on_its_own_window_s_pane_goes_in_whole() {
    use lokyr_kernel::workspace::{Direction, Layout, Ratio};
    let none = Modifiers::NONE;
    let (mut fake, mut app, window) = three_tabs("unified", "top");
    let ids = order(&app, window);
    // The first tab split, side by side.
    fake.send(&mut app, window, WindowEvent::Focused(true));
    app.run(&mut fake, "tabs.goto", {
        let mut args = Args::new();
        args.insert(
            "index".to_owned(),
            lokyr_kernel::commands::Value::Integer(1),
        );
        args
    });
    let mut right = Args::new();
    right.insert(
        "direction".to_owned(),
        lokyr_kernel::commands::Value::String("right".to_owned()),
    );
    app.run(&mut fake, "splits.split", right);
    run_until(&mut fake, &mut app, |_, app| {
        matches!(shown_layout(app, window), Layout::Split { .. })
    });
    let split = shown_layout(&app, window);
    let theirs = pane_of(&app, ids[1]);
    // Out of its bar, the window shows the next tab, whose pane lights up
    // near its top; the tab's own panes, which no longer show, never do.
    let first = middle_of(&fake, &app, window, &tab_key(ids[0]));
    fake.send(&mut app, window, click(true, first, none, 1));
    fake.send(&mut app, window, moved(Point { y: 300.0, ..first }, none));
    settle(&mut fake, &mut app);
    assert_eq!(active(&app, window), ids[1]);
    let (point, rect) = in_pane(&fake, &app, window, (0.5, 0.1));
    fake.send(&mut app, window, moved(point, none));
    assert_eq!(
        app.lit_half(window),
        Some(Rect {
            height: rect.height / 2,
            ..rect
        })
    );
    fake.send(&mut app, window, click(false, point, none, 1));
    let wanted = Layout::Split {
        direction: Direction::Vertical,
        ratio: Some(Ratio::HALF),
        first: Box::new(split),
        second: Box::new(Layout::Leaf(theirs)),
    };
    run_until(&mut fake, &mut app, |_, app| {
        shown_layout(app, window) == wanted
    });
    assert_eq!(order(&app, window), [ids[1], ids[2]]);
    assert_eq!(app.lit_half(window), None);
}

#[test]
fn a_tab_dragged_over_a_card_lights_the_half_of_its_whole_room_within_its_corners() {
    let none = Modifiers::NONE;
    let (mut fake, mut app, window) = three_tabs("unified", "top");
    let ids = order(&app, window);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let goto = |fake: &mut Fake, app: &mut App, index: i64| {
        let mut args = Args::new();
        args.insert(
            "index".to_owned(),
            lokyr_kernel::commands::Value::Integer(index),
        );
        app.run(fake, "tabs.goto", args);
    };
    // The second tab split, side by side, then the first shown.
    goto(&mut fake, &mut app, 2);
    let mut right = Args::new();
    right.insert(
        "direction".to_owned(),
        lokyr_kernel::commands::Value::String("right".to_owned()),
    );
    app.run(&mut fake, "splits.split", right);
    run_until(&mut fake, &mut app, |_, app| {
        app.windows[&window].cards.len() == 2
    });
    goto(&mut fake, &mut app, 1);
    run_until(&mut fake, &mut app, |_, app| {
        app.windows[&window].cards.is_empty()
    });
    // Out of its bar, the window shows the second tab, of two cards.
    let first = middle_of(&fake, &app, window, &tab_key(ids[0]));
    fake.send(&mut app, window, click(true, first, none, 1));
    fake.send(&mut app, window, moved(Point { y: 300.0, ..first }, none));
    settle(&mut fake, &mut app);
    assert_eq!(active(&app, window), ids[1]);
    let scale = fake.window(window).unwrap().size.scale;
    let (pane, card) = app.windows[&window].cards[0];
    // A point of the first card's padding at its left, past its grid: the
    // left half of its whole room lights up.
    let point = Point {
        x: (f64::from(card.x) + scale) / scale,
        y: (f64::from(card.y) + f64::from(card.height) / 2.0) / scale,
    };
    assert_eq!(app.pane_at(&fake, window, point), None);
    assert_eq!(app.card_at(&fake, window, point), Some(pane));
    fake.send(&mut app, window, moved(point, none));
    let half = Rect {
        width: card.width / 2,
        ..card
    };
    assert_eq!(app.lit_half(window), Some(half));
    // Drawn under the cards' corners, which cut it.
    fake.send(&mut app, window, WindowEvent::Frame);
    let state = &app.windows[&window];
    let surface = state.surface.as_ref().unwrap();
    let last = surface.last.lock().unwrap();
    let items = &last.as_ref().expect("a frame").items;
    let lit = items
        .iter()
        .position(|item| matches!(item, Item::Rect { rect, .. } if *rect == half))
        .expect("the lit half");
    let corners = items
        .iter()
        .position(|item| {
            matches!(item, Item::Shapes(shapes)
                if shapes.iter().any(|shape| shape.mark == Some(lokyr_render_core::Mark::Corners)))
        })
        .expect("the cards' corners");
    assert!(lit < corners, "{lit} {corners}");
    drop(last);
    // Escape puts the tab back.
    for down in [true, false] {
        fake.send(
            &mut app,
            window,
            key_event(KeyCode::Escape, "\u{1b}", none, down),
        );
    }
    fake.send(&mut app, window, click(false, point, none, 1));
    assert_eq!(app.lit_half(window), None);
}

#[test]
fn the_window_s_keys_show_at_its_titlebar_s_right_of_the_frame_s_own_titlebar() {
    use lokyr_platform_core::Titlebar;
    let (mut fake, mut app, window) = tabs_of("unified", "top", 1);
    // Each frame's titlebar and keys: the keys of a titlebar of its title,
    // none of a bar of tabs there, which shows its own.
    let check = |fake: &Fake| {
        let shown = fake.window(window).unwrap();
        let keys = shown.title_accessory.as_deref();
        match shown.titlebar {
            Titlebar::Tabs => assert_eq!(keys, None),
            _ => assert_eq!(keys, Some("⌥⌘1")),
        }
        shown.titlebar
    };
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(check(&fake), Titlebar::Untitled);
    // A second tab, its bar in the titlebar, of each frame.
    app.run(&mut fake, "tabs.new", Args::new());
    let deadline = Instant::now() + Duration::from_secs(10);
    while check(&fake) != Titlebar::Tabs {
        assert!(Instant::now() < deadline, "no bar in the titlebar");
        fake.deliver_wake(&mut app);
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    // Closed back to one, its title again.
    app.run(&mut fake, "tabs.close", Args::new());
    let deadline = Instant::now() + Duration::from_secs(10);
    while check(&fake) != Titlebar::Untitled {
        assert!(Instant::now() < deadline, "no title");
        fake.deliver_wake(&mut app);
        fake.send(&mut app, window, WindowEvent::Frame);
    }
}

#[test]
fn a_program_s_progress_shows_in_a_thin_bar_across_the_window_s_top_over_the_panes() {
    // Its program tells a progress of 40 percent, then, after a line,
    // ends it.
    let telling = shell(
        "printf '\\033]9;4;1;40\\a'; echo ready; read line; printf '\\033]9;4;0\\a'; read line",
    );
    let (mut fake, mut app, window) = tabs_running("unified", "top", 1, telling, "");
    let strip = |app: &App| {
        app.windows[&window]
            .chrome
            .iter()
            .find(|view| view.plugin == "lokyr/progress")
            .and_then(|view| view.frame)
            .map(crate::app::chrome::rect_of)
    };
    run_until(&mut fake, &mut app, |_, app| strip(app).is_some());
    // Under the titlebar, of a point, the window's width, over the pane,
    // whose rows it takes none of.
    let size = fake.window(window).unwrap().size;
    let shown = strip(&app).unwrap();
    let pixels = |points: f64| (points * size.scale).round() as u32;
    assert_eq!(
        (shown.y, shown.height, shown.width),
        (size.bar_pixels() as i32, pixels(1.0), size.pixels.width)
    );
    let under = app.windows[&window].views[0].rect;
    // Ended, the bar goes, the pane where it was.
    let id = app.windows[&window].window;
    let tab = app.workspace.window(id).unwrap().active_tab();
    let pane = app.workspace.tab(tab).unwrap().active_pane();
    app.workspace.pane(pane).unwrap().text("\n");
    run_until(&mut fake, &mut app, |_, app| strip(app).is_none());
    assert_eq!(app.windows[&window].views[0].rect, under);
}

#[test]
fn a_tab_s_context_menu_colors_it_from_its_submenu() {
    let none = Modifiers::NONE;
    let (mut fake, mut app, window) = three_tabs("unified", "top");
    let ids = order(&app, window);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let first = middle_of(&fake, &app, window, &tab_key(ids[0]));
    fake.send(
        &mut app,
        window,
        press(MouseButton::Right, true, first, none),
    );
    run_until(&mut fake, &mut app, |fake, _| {
        !fake.context_menus().is_empty()
    });
    // The platform's menu, of a submenu of the colors, each of its dot,
    // and none, ticked.
    let (_, _, menu) = fake.context_menus().last().unwrap().clone();
    let Some(lokyr_platform_core::MenuItem::Submenu(colors)) = menu.items.get(2) else {
        panic!("{:?}", menu.items);
    };
    assert_eq!(colors.title, "Color");
    let titles: Vec<&str> = colors
        .items
        .iter()
        .filter_map(|item| match item {
            lokyr_platform_core::MenuItem::Command { title, .. } => Some(title.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        titles,
        [
            "🔴 Red",
            "🟠 Orange",
            "🟡 Yellow",
            "🟢 Green",
            "🔵 Blue",
            "🟣 Purple",
            "⚫ Gray",
            "No Color"
        ]
    );
    assert_eq!(menu.ticked, ["menu-color-none"]);
    // Green, chosen, colors the tab.
    fake.send(
        &mut app,
        window,
        WindowEvent::ContextCommand("menu-color-green".to_owned()),
    );
    fake.send(&mut app, window, WindowEvent::ContextMenuClosed);
    settle(&mut fake, &mut app);
    let tab = lokyr_kernel::workspace::TabId::of(ids[0]);
    assert_eq!(
        app.workspace.tab(tab).unwrap().color(),
        Some(lokyr_vt_core::page::Rgb::new(0x34, 0xC7, 0x59))
    );
}

#[test]
fn the_active_tab_and_the_bar_are_as_translucent_as_the_window() {
    let translucent = "\n[window]\nbackground-opacity = 0.5\n";
    let (mut fake, mut app, window) = tabs_running("unified", "top", 2, idle(), translucent);
    settle(&mut fake, &mut app);
    let alpha = |app: &App, name: &str| {
        let (_, tokens) = app.windows[&window].chrome_tokens.as_ref().unwrap();
        tokens.get(name).unwrap().alpha
    };
    for name in ["tabs.active.bg", "tabs.bar.bg", "terminal.bg"] {
        assert!((alpha(&app, name) - 0.5).abs() < 1e-6, "{name}");
    }
    // Opaque again, as the config changes.
    let mut config = app.config.clone();
    config.window.background_opacity = 1.0.try_into().unwrap();
    app.apply(&mut fake, config);
    settle(&mut fake, &mut app);
    assert!((alpha(&app, "tabs.active.bg") - 1.0).abs() < 1e-6);
}

#[test]
fn a_closed_tab_is_kept_for_its_seconds_and_none_of_zero() {
    let (mut fake, mut app, window) =
        tabs_running("unified", "top", 3, idle(), "reopen-seconds = 1\n");
    let count = |app: &App| {
        app.workspace
            .window(app.windows[&window].window)
            .unwrap()
            .tabs()
            .len()
    };
    fake.send_app(&mut app, AppEvent::Command("tabs.close".to_owned()));
    run_until(&mut fake, &mut app, |_, app| count(app) == 2);
    assert!(app.workspace.keeps_closed_tabs());
    // Its timer, at its second's end, closes it for good, its program hung
    // up.
    let (timer, at) = app.closed_timer.expect("the closed tab's timer");
    assert!(at <= Instant::now() + Duration::from_secs(1));
    std::thread::sleep(at.saturating_duration_since(Instant::now()));
    fake.send_app(&mut app, AppEvent::Timer(timer));
    assert!(!app.workspace.keeps_closed_tabs());
    assert!(app.closed_timer.is_none());
    // Of 0, none kept.
    let (mut fake, mut app, window) =
        tabs_running("unified", "top", 3, idle(), "reopen-seconds = 0\n");
    let count = |app: &App| {
        app.workspace
            .window(app.windows[&window].window)
            .unwrap()
            .tabs()
            .len()
    };
    fake.send_app(&mut app, AppEvent::Command("tabs.close".to_owned()));
    run_until(&mut fake, &mut app, |_, app| count(app) == 2);
    assert!(!app.workspace.keeps_closed_tabs());
}

#[test]
fn a_reopened_tab_tells_what_its_program_told_while_it_was_kept() {
    // Each tab's program gives its title once a line comes.
    let program = shell("echo ready; read line; printf '\\033]2;told late\\007'; read line");
    let (mut fake, mut app, window) =
        tabs_running("unified", "top", 2, program, "reopen-seconds = 60\n");
    let shown = app.windows[&window].window;
    let tab = app.workspace.window(shown).unwrap().active_tab();
    let pane = app.workspace.tab(tab).unwrap().active_pane();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace
            .pane(pane)
            .and_then(|pane| pane.line_text(0, 0))
            .is_some_and(|(line, _)| line.starts_with("ready"))
    });
    fake.send_app(&mut app, AppEvent::Command("tabs.close".to_owned()));
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.keeps_closed_tabs()
    });
    // Kept, its program tells its title, which no look takes, and prints
    // nothing more.
    app.workspace.kept_pane(pane).unwrap().send_text("\r");
    let start = Instant::now();
    while app
        .workspace
        .kept_pane(pane)
        .unwrap()
        .terminal()
        .unwrap()
        .title()
        != "told late"
    {
        assert!(start.elapsed() < Duration::from_secs(10), "no title");
        std::thread::sleep(Duration::from_millis(10));
    }
    for _ in 0..5 {
        fake.send_app(&mut app, AppEvent::Wake);
    }
    // Given back, its tab takes the title at once.
    app.run(&mut fake, "tabs.reopen", Args::new());
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace
            .tab(tab)
            .is_some_and(|tab| tab.title().contains("told late"))
    });
}

#[test]
fn a_kept_close_lets_go_of_the_mouse_that_its_program_held() {
    // A program that takes the mouse's clicks.
    let program = shell("printf '\\033[?1000h'; echo ready; read line");
    let (mut fake, mut app, window) =
        tabs_running("unified", "top", 2, program, "reopen-seconds = 60\n");
    let shown = app.windows[&window].window;
    let tab = app.workspace.window(shown).unwrap().active_tab();
    let pane = app.workspace.tab(tab).unwrap().active_pane();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace
            .pane(pane)
            .and_then(Pane::input_modes)
            .is_some_and(|modes| {
                modes.mouse_tracking != lokyr_vt_core::terminal::MouseTracking::None
            })
    });
    // A button down over its pane, then the tab closed and kept.
    let at = {
        let size = fake.window_size(window).unwrap();
        let (x, y) = app.pane_origin(window, pane, size);
        let grid = app.workspace.pane(pane).unwrap().grid();
        Point {
            x: (f64::from(x) + 2.5 * f64::from(grid.cell_width)) / size.scale,
            y: (f64::from(y) + 2.5 * f64::from(grid.cell_height)) / size.scale,
        }
    };
    fake.send(&mut app, window, click(true, at, Modifiers::default(), 1));
    assert_eq!(app.windows[&window].mouse.holder(), Some(pane));
    fake.send_app(&mut app, AppEvent::Command("tabs.close".to_owned()));
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.keeps_closed_tabs()
    });
    assert_eq!(app.windows[&window].mouse.holder(), None);
}

#[test]
fn a_reopened_tab_takes_the_colors_of_an_appearance_that_changed_while_it_was_kept() {
    let (mut fake, mut app, window) =
        tabs_running("unified", "top", 2, idle(), "reopen-seconds = 60\n");
    let shown = app.windows[&window].window;
    let tab = app.workspace.window(shown).unwrap().active_tab();
    let pane = app.workspace.tab(tab).unwrap().active_pane();
    let background = |app: &App| {
        let terminal = app.workspace.pane(pane)?.terminal()?;
        Some(terminal.default_colors().background)
    };
    let light = background(&app).unwrap();
    fake.send_app(&mut app, AppEvent::Command("tabs.close".to_owned()));
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.keeps_closed_tabs()
    });
    // Dark while it is kept: the windows' panes alone change.
    fake.send_app(&mut app, AppEvent::AppearanceChanged(Appearance::Dark));
    let dark = app.colors(Appearance::Dark).background;
    assert_ne!(light, dark);
    app.run(&mut fake, "tabs.reopen", Args::new());
    run_until(&mut fake, &mut app, |_, app| background(app) == Some(dark));
}

#[test]
fn a_close_s_question_that_goes_unanswered_keeps_nothing() {
    // Each tab's program waits for a line, then runs a second and ends.
    let program = shell("echo ready; read line; sleep 1");
    let (mut fake, mut app, window) = tabs_running(
        "unified",
        "top",
        3,
        program,
        "reopen-seconds = 60\n[window]\nclose-on-exit = \"clean\"\n",
    );
    let shown = app.windows[&window].window;
    let tab = app.workspace.window(shown).unwrap().active_tab();
    let pane = app.workspace.tab(tab).unwrap().active_pane();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace
            .pane(pane)
            .and_then(|pane| pane.line_text(0, 0))
            .is_some_and(|(line, _)| line.starts_with("ready"))
    });
    // The shown tab's `sleep` runs, so its close asks; the program ends
    // before the answer, its tab with it, and the question goes, of
    // nothing kept, the window open still.
    app.workspace.pane(pane).unwrap().send_text("\r");
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(pane).and_then(Pane::running).is_some()
    });
    fake.send_app(&mut app, AppEvent::Command("tabs.close".to_owned()));
    assert_eq!(app.kept_closes.len(), 1, "the close asks");
    run_until(&mut fake, &mut app, |_, app| app.part_asks.is_empty());
    assert!(app.kept_closes.is_empty());
    assert_eq!(app.workspace.window(shown).unwrap().tabs().len(), 2);
}

#[test]
fn a_confirmed_close_of_a_running_program_ends_it_and_keeps_nothing() {
    // Each tab's program waits for a line, then becomes `sleep`.
    let program = shell("echo ready; read line; exec sleep 30");
    let (mut fake, mut app, window) =
        tabs_running("unified", "top", 3, program, "reopen-seconds = 60\n");
    let shown = app.windows[&window].window;
    let count = |app: &App| app.workspace.window(shown).unwrap().tabs().len();
    let tab = app.workspace.window(shown).unwrap().active_tab();
    let pane = app.workspace.tab(tab).unwrap().active_pane();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace
            .pane(pane)
            .and_then(|pane| pane.line_text(0, 0))
            .is_some_and(|(line, _)| line.starts_with("ready"))
    });
    app.workspace.pane(pane).unwrap().send_text("\r");
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(pane).and_then(Pane::running).is_some()
    });
    let program = app
        .workspace
        .pane(pane)
        .and_then(Pane::foreground_group)
        .unwrap();
    // The close asks, and the question's Close closes it for good.
    fake.send_app(&mut app, AppEvent::Command("tabs.close".to_owned()));
    let id = fake.alerts()[0].id;
    fake.answer_alert(&mut app, id, 0);
    run_until(&mut fake, &mut app, |_, app| count(app) == 2);
    assert!(!app.workspace.keeps_closed_tabs());
    assert!(app.workspace.kept_pane(pane).is_none());
    assert!(app.kept_closes.is_empty());
    // Its program hung up.
    let deadline = Instant::now() + Duration::from_secs(10);
    let alive = || {
        std::process::Command::new("kill")
            .args(["-0", &program.to_string()])
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    };
    while alive() {
        assert!(Instant::now() < deadline, "the program runs on");
        std::thread::sleep(Duration::from_millis(10));
    }
    // Nothing to give back.
    app.run(&mut fake, "tabs.reopen", Args::new());
    settle(&mut fake, &mut app);
    assert_eq!(count(&app), 2);
}

#[test]
fn past_the_most_closed_tabs_kept_the_oldest_closes_for_good() {
    let most = lokyr_kernel::plugins::host::MOST_CLOSED_TABS;
    let (mut fake, mut app, window) =
        tabs_running("unified", "top", most + 2, idle(), "reopen-seconds = 60\n");
    let shown = app.windows[&window].window;
    let count = |app: &App| app.workspace.window(shown).unwrap().tabs().len();
    let mut closed = Vec::new();
    for left in (1..=most + 1).rev() {
        let tab = app.workspace.window(shown).unwrap().active_tab();
        closed.push(app.workspace.tab(tab).unwrap().active_pane());
        fake.send_app(&mut app, AppEvent::Command("tabs.close".to_owned()));
        run_until(&mut fake, &mut app, |_, app| count(app) == left);
    }
    // The oldest, due at once, closes for good as its timer fires.
    let (timer, at) = app.closed_timer.expect("the closed tabs' timer");
    assert!(at <= Instant::now());
    fake.send_app(&mut app, AppEvent::Timer(timer));
    assert!(app.workspace.kept_pane(closed[0]).is_none());
    assert!(
        closed[1..]
            .iter()
            .all(|&pane| app.workspace.kept_pane(pane).is_some())
    );
    assert!(app.closed_timer.is_some());
}

#[test]
fn a_closed_tab_of_a_hidden_session_comes_back_into_the_window_that_shows() {
    let (mut fake, mut app, window) =
        tabs_running("unified", "top", 2, idle(), "reopen-seconds = 60\n");
    let shown = app.windows[&window].window;
    let tab = app.workspace.window(shown).unwrap().active_tab();
    fake.send_app(&mut app, AppEvent::Command("tabs.close".to_owned()));
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.keeps_closed_tabs()
    });
    // Its window hides with its session, as another shows.
    fake.send_app(&mut app, AppEvent::Command(NEW_SESSION.to_owned()));
    let other = fake.windows().find(|&id| id != window).unwrap();
    assert!(fake.window(window).unwrap().hidden);
    fake.send(&mut app, other, WindowEvent::Focused(true));
    app.run(&mut fake, "tabs.reopen", Args::new());
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.tab(tab).is_some()
    });
    assert_eq!(
        app.workspace.tab(tab).map(workspace::Tab::window),
        Some(app.windows[&other].window)
    );
}
