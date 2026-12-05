//! The panes' animations in the app, of a clock that each test stops and
//! moves: a floating pane's drawings as a group of its transform at each
//! frame, the frames asked for while it animates, and none of it where
//! nothing animates.

use lokyr_ui_core::motion::{Curve, Pace, Transform};

use super::*;

/// A tenth of a second at a constant rate, so that a share of its time is
/// the same share of its way.
const PACE: Pace = Pace {
    lasts: Duration::from_millis(100),
    curve: Curve::Even,
};

/// An app of `config` that animates, drawn, of a floating pane over its
/// first one, both at rest, the clock of the animations stopped: the app,
/// its window, the floating pane, its box and the clock's time.
fn floating(config: Config) -> (Fake, App, WindowId, PaneId, Rect, Instant) {
    let (mut fake, mut app, window) = super::scrollbars::drawn(config, idle());
    app.animates = true;
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send_app(&mut app, AppEvent::Command(NEW_FLOATING.to_owned()));
    // Both programs wrote all that they write, and each pane shows it, so
    // that nothing but a test's own animation asks for a frame after.
    let ready = |app: &App| {
        let state = &app.windows[&window];
        let panes = state.views.iter().map(|view| view.pane);
        let floating = state.floating_rooms.iter().map(|&(pane, _)| pane);
        let mut shown = panes.chain(floating).map(|pane| {
            app.workspace
                .pane(pane)
                .is_some_and(|pane| pane.answer_due().is_none() && row_of(pane, 0) == "ready")
        });
        state.floating_rooms.len() == 1 && shown.all(|ready| ready)
    };
    run_until(&mut fake, &mut app, |_, app| ready(app));
    frames_until_drawn(&mut fake, &mut app, window);
    let (pane, room) = app.windows[&window].floating_rooms[0];
    let now = Instant::now();
    app.motion_clock.set(now);
    (fake, app, window, pane, room.outer, now)
}

/// The groups of the window's last frame, each its start, and whether the
/// frame's drawings before the first one hold cells, the pane's under it.
fn groups(app: &App, window: WindowId) -> (Vec<Item>, bool) {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    let groups: Vec<Item> = shown
        .items
        .iter()
        .filter(|item| matches!(item, Item::PushGroup { .. }))
        .cloned()
        .collect();
    let before = shown
        .items
        .iter()
        .take_while(|item| !matches!(item, Item::PushGroup { .. }))
        .any(|item| matches!(item, Item::Cells(_)));
    (groups, before)
}

/// What the last frame's one group holds: whether a box of a shadow, the
/// floating pane's, and cells, its text.
fn grouped(app: &App, window: WindowId) -> (bool, bool) {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    let inside: Vec<&Item> = shown
        .items
        .iter()
        .skip_while(|item| !matches!(item, Item::PushGroup { .. }))
        .take_while(|item| !matches!(item, Item::PopGroup))
        .collect();
    let boxed = inside.iter().any(|item| {
        matches!(item, Item::Shapes(shapes) if shapes.iter().any(|shape| shape.shadow.is_some()))
    });
    let cells = inside.iter().any(|item| matches!(item, Item::Cells(_)));
    (boxed, cells)
}

/// The room round a floating pane's box that its group takes, in pixels.
fn margin(fake: &Fake, window: WindowId) -> u32 {
    let scale = fake.window(window).unwrap().size.scale;
    (lokyr_ui_core::floating::SHADOW_REACH * scale).ceil() as u32
}

/// Whether `window` asked for a frame since its last one.
fn asked(fake: &Fake, window: WindowId) -> bool {
    fake.window(window).unwrap().frame_requested
}

/// Whether a pane of `window` animates.
fn moving(app: &App, window: WindowId) -> bool {
    app.windows[&window].pane_motions.moving()
}

#[test]
fn a_pane_s_animation_draws_it_of_its_transform_at_each_step_of_the_clock() {
    let (mut fake, mut app, window, pane, outer, started) = floating(Config::default());
    let margin = margin(&fake, window);
    // At rest: no group, and no frame asked for.
    assert_eq!(groups(&app, window).0, []);
    assert!(!asked(&fake, window) && !moving(&app, window));
    // It starts to come: a frame asked for, which draws its box and its
    // cells in a group, clear and small, over the pane under it.
    let (away, rest) = (Transform::away(outer), Transform::rest(outer));
    app.animate_pane(&mut fake, window, pane, (away, rest), PACE);
    assert!(asked(&fake, window) && moving(&app, window));
    fake.send(&mut app, window, WindowEvent::Frame);
    let (drawn, under) = groups(&app, window);
    assert_eq!(drawn, [away.group(outer, margin).unwrap()]);
    assert!(under, "the pane under it, outside the group");
    assert_eq!(grouped(&app, window), (true, true));
    // The next refresh takes a frame, as each one while it animates: at
    // each step of the clock, the group of the transform then.
    for (millis, part) in [(0, 0.0), (25, 0.25), (50, 0.5), (99, 0.99)] {
        assert!(asked(&fake, window), "{millis}");
        app.motion_clock
            .set(started + Duration::from_millis(millis));
        fake.send(&mut app, window, WindowEvent::Frame);
        let expected = away.toward(rest, part).group(outer, margin).unwrap();
        assert_eq!(groups(&app, window).0, [expected], "{millis}");
    }
    // Half-way, half as opaque, and between its sizes.
    app.motion_clock.set(started + Duration::from_millis(50));
    fake.send(&mut app, window, WindowEvent::Frame);
    let [Item::PushGroup { from, to, opacity }] = groups(&app, window).0[..] else {
        panic!("{:?}", groups(&app, window));
    };
    assert_eq!(opacity, 0.5);
    assert!(
        from.width > outer.width && to.width < from.width,
        "{from:?} {to:?}"
    );
    assert!(to.x > from.x && to.y > from.y, "{from:?} {to:?}");
}

#[test]
fn an_animation_s_end_draws_its_pane_at_rest_and_asks_for_no_frame_more() {
    let (mut fake, mut app, window, pane, outer, started) = floating(Config::default());
    let ways = (Transform::away(outer), Transform::rest(outer));
    app.animate_pane(&mut fake, window, pane, ways, PACE);
    fake.send(&mut app, window, WindowEvent::Frame);
    // A frame before its end asks for the next.
    app.motion_clock.set(started + Duration::from_millis(99));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(asked(&fake, window) && moving(&app, window));
    assert_eq!(groups(&app, window).0.len(), 1);
    // The frame at its end draws the pane as it is, and asks for none.
    app.motion_clock.set(started + Duration::from_millis(100));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(groups(&app, window).0, []);
    assert!(!asked(&fake, window) && !moving(&app, window));
    // Nor does a frame after it, whatever the time.
    let before = fake.window(window).unwrap().frames_asked;
    app.motion_clock.set(started + Duration::from_secs(60));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(groups(&app, window).0, []);
    assert_eq!(fake.window(window).unwrap().frames_asked, before);
}

#[test]
fn an_animation_taken_over_mid_way_goes_on_from_where_its_pane_shows() {
    let (mut fake, mut app, window, pane, outer, started) = floating(Config::default());
    let margin = margin(&fake, window);
    let (away, rest) = (Transform::away(outer), Transform::rest(outer));
    app.animate_pane(&mut fake, window, pane, (away, rest), PACE);
    // Half-way in, it goes instead: told from its rest, it starts from how
    // it shows, half clear, and goes on from there.
    let turn = started + Duration::from_millis(50);
    app.motion_clock.set(turn);
    fake.send(&mut app, window, WindowEvent::Frame);
    let half = away.toward(rest, 0.5);
    assert_eq!(groups(&app, window).0, [half.group(outer, margin).unwrap()]);
    app.animate_pane(&mut fake, window, pane, (rest, away), PACE);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(groups(&app, window).0, [half.group(outer, margin).unwrap()]);
    app.motion_clock.set(turn + Duration::from_millis(50));
    fake.send(&mut app, window, WindowEvent::Frame);
    let expected = half.toward(away, 0.5).group(outer, margin).unwrap();
    assert!(matches!(expected, Item::PushGroup { opacity, .. } if opacity == 0.25));
    assert_eq!(groups(&app, window).0, [expected]);
    // Its own time from the turn, not what the first one had left.
    app.motion_clock.set(turn + Duration::from_millis(99));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(moving(&app, window) && asked(&fake, window));
    app.motion_clock.set(turn + Duration::from_millis(100));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(!moving(&app, window) && !asked(&fake, window));
    assert_eq!(groups(&app, window).0, []);
}

#[test]
fn nothing_animates_where_the_system_reduces_motion() {
    let (mut fake, mut app, window, pane, outer, started) = floating(Config::default());
    let ways = (Transform::away(outer), Transform::rest(outer));
    // Reduced: no animation starts, and no frame is asked for.
    fake.set_reduce_motion(true);
    let before = fake.window(window).unwrap().frames_asked;
    app.animate_pane(&mut fake, window, pane, ways, PACE);
    assert!(!moving(&app, window));
    assert_eq!(fake.window(window).unwrap().frames_asked, before);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(groups(&app, window).0, []);
    // Reduced while one runs: the next frame ends it at once.
    fake.set_reduce_motion(false);
    app.animate_pane(&mut fake, window, pane, ways, PACE);
    app.motion_clock.set(started + Duration::from_millis(50));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(groups(&app, window).0.len(), 1);
    fake.set_reduce_motion(true);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(groups(&app, window).0, []);
    assert!(!moving(&app, window) && !asked(&fake, window));
}

#[test]
fn nothing_animates_of_the_config_s_key_turned_off() {
    // Off from the start: no animation starts, and no frame is asked for.
    let mut off = Config::default();
    off.window.animations = false;
    let (mut fake, mut app, window, pane, outer, _) = floating(off.clone());
    let ways = (Transform::away(outer), Transform::rest(outer));
    let before = fake.window(window).unwrap().frames_asked;
    app.animate_pane(&mut fake, window, pane, ways, PACE);
    assert!(!moving(&app, window));
    assert_eq!(fake.window(window).unwrap().frames_asked, before);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(groups(&app, window).0, []);
    // Turned off while one runs: the next frame ends it at once.
    let (mut fake, mut app, window, pane, outer, started) = floating(Config::default());
    let ways = (Transform::away(outer), Transform::rest(outer));
    app.animate_pane(&mut fake, window, pane, ways, PACE);
    app.motion_clock.set(started + Duration::from_millis(50));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(groups(&app, window).0.len(), 1);
    app.apply(&mut fake, off);
    frames_until_drawn(&mut fake, &mut app, window);
    assert_eq!(groups(&app, window).0, []);
    assert!(!moving(&app, window));
    // And on again, the panes animate.
    app.apply(&mut fake, Config::default());
    app.animate_pane(&mut fake, window, pane, ways, PACE);
    assert!(moving(&app, window) && asked(&fake, window));
}

#[test]
fn the_app_s_tests_run_of_no_animation_until_they_turn_them_on() {
    let (mut fake, mut app, window, pane, outer, _) = floating(Config::default());
    app.animates = false;
    assert!(app.still(&fake));
    let ways = (Transform::away(outer), Transform::rest(outer));
    app.animate_pane(&mut fake, window, pane, ways, PACE);
    assert!(!moving(&app, window) && !asked(&fake, window));
    app.animates = true;
    assert!(!app.still(&fake));
}

#[test]
fn a_pane_that_animates_shows_no_cursor_until_it_is_in_its_place() {
    let (mut fake, mut app, window, pane, outer, started) = floating(Config::default());
    assert_eq!(app.focused(window), Some(pane));
    let placed = |app: &App| app.windows[&window].cursor_layer.place.is_some();
    // The cursor of the cells drawn after the floating pane's box, its
    // own: the pane under it shows a hollow one, as it has not the
    // keyboard.
    let drawn = |app: &App| {
        let shown = app.windows[&window].shown.as_ref().expect("a frame");
        let boxed = |item: &Item| matches!(item, Item::Shapes(shapes) if shapes.iter().any(|shape| shape.shadow.is_some()));
        let mut own = shown.items.iter().skip_while(|item| !boxed(item));
        own.any(|item| matches!(item, Item::Cells(batch) if batch.cursor.is_some()))
    };
    let shows = |app: &App| placed(app) || drawn(app);
    assert!(shows(&app), "its cursor at rest");
    let ways = (Transform::away(outer), Transform::rest(outer));
    app.animate_pane(&mut fake, window, pane, ways, PACE);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(!shows(&app), "no cursor while it animates");
    app.motion_clock.set(started + Duration::from_millis(100));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(shows(&app), "its cursor again, in its place");
}
