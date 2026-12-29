//! The panes' animations in the app, of a clock that each test stops and
//! moves: a floating pane's drawings as a group of its transform at each
//! frame, the frames asked for while it animates, and none of it where
//! nothing animates.

use lokyr_kernel::workspace::{Direction, Environment, Side};
use lokyr_render_core::{DisplayList, PictureId};
use lokyr_ui_core::motion::{self, Curve, Pace, Transform};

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
    fake.send(&mut app, window, WindowEvent::Focused(true));
    // The pane opens at rest, of no animation of its own.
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
    app.animates = true;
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

/// An app of `config` that animates, drawn and focused, of one pane at
/// rest, the clock of the animations stopped: the app, its window and the
/// clock's time.
pub(super) fn at_rest(config: Config) -> (Fake, App, WindowId, Instant) {
    let (mut fake, mut app, window) = super::scrollbars::drawn(config, idle());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    frames_until_drawn(&mut fake, &mut app, window);
    let now = Instant::now();
    app.motion_clock.set(now);
    app.animates = true;
    (fake, app, window, now)
}

/// Runs the app until `pane`'s screen, as the frames draw it, shows `text`,
/// then draws the frame of it.
pub(super) fn until_shown(
    fake: &mut Fake,
    app: &mut App,
    window: WindowId,
    pane: PaneId,
    text: &str,
) {
    run_until(fake, app, |_, app| {
        app.workspace.pane(pane).is_some_and(|pane| {
            let rows = pane.snapshot().rows().min(8);
            (0..rows).any(|row| row_of(pane, row).contains(text))
        })
    });
    fake.send(app, window, WindowEvent::Frame);
}

/// Sets the animations' clock at `at` and draws the window's frame then.
pub(super) fn frame_at(fake: &mut Fake, app: &mut App, window: WindowId, at: Instant) {
    app.motion_clock.set(at);
    fake.send(app, window, WindowEvent::Frame);
}

/// The box of the floating pane `pane` of `window`, as its last frame laid
/// it out.
pub(super) fn box_of(app: &App, window: WindowId, pane: PaneId) -> Rect {
    let rooms = &app.windows[&window].floating_rooms;
    let (_, room) = rooms.iter().find(|(of, _)| *of == pane).expect("its box");
    room.outer
}

/// The drawings of the floating pane `pane` in the window's last frame.
fn drawings(app: &App, window: WindowId, pane: PaneId) -> Vec<Item> {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    let run = shown
        .floating
        .iter()
        .find(|run| run.pane == pane)
        .expect("its drawings");
    shown.items[run.items.clone()].to_vec()
}

/// Whether the window's last frame holds `drawings`, one after another.
fn holds(app: &App, window: WindowId, drawings: &[Item]) -> bool {
    place(app, window, drawings).is_some()
}

/// Where the first of `drawings` is in the window's last frame.
fn place(app: &App, window: WindowId, drawings: &[Item]) -> Option<usize> {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    shown
        .items
        .windows(drawings.len())
        .position(|items| items == drawings)
}

/// The pictures that the renderer made, in order: each its size and the
/// list that it drew.
fn made(app: &App) -> &[(PictureId, (u32, u32), DisplayList)] {
    &app.drawing.as_ref().expect("a drawing").renderer.made
}

/// The pictures that the renderer let go, in order.
fn let_go(app: &App) -> &[PictureId] {
    &app.drawing.as_ref().expect("a drawing").renderer.dropped
}

/// The picture that the renderer made of `drawings` alone, a floating
/// pane's of the box `outer` at rest: what they draw of the box and the
/// `margin` around it, at the picture's corner, over nothing. As the
/// window's frames draw it: over that rectangle.
fn kept_of(app: &App, drawings: &[Item], outer: Rect, margin: u32) -> Item {
    let reach = i32::try_from(margin).unwrap();
    let rect = Rect {
        x: outer.x - reach,
        y: outer.y - reach,
        width: outer.width + 2 * margin,
        height: outer.height + 2 * margin,
    };
    picture_of(app, drawings, rect)
}

/// The picture that the renderer made of `drawings` alone, of what they
/// draw in `rect`, at the picture's corner, over nothing. As the window's
/// frames draw it: over that rectangle.
fn picture_of(app: &App, drawings: &[Item], rect: Rect) -> Item {
    let mut items = vec![Item::PushGroup {
        from: rect,
        to: Rect { x: 0, y: 0, ..rect },
        opacity: 1.0,
    }];
    items.extend_from_slice(drawings);
    items.push(Item::PopGroup);
    let found: Vec<PictureId> = made(app)
        .iter()
        .filter(|(_, size, list)| {
            *size == (rect.width, rect.height)
                && list.background == Color::CLEAR
                && list.items == items
        })
        .map(|(picture, ..)| *picture)
        .collect();
    let [picture] = found[..] else {
        panic!("{found:?} of {} made", made(app).len());
    };
    Item::Picture { rect, picture }
}

/// The room of the floating pane `pane` of `window`, as its last frame
/// laid it out: its box and its parts.
fn room_of(app: &App, window: WindowId, pane: PaneId) -> lokyr_ui_core::floating::Room {
    let rooms = &app.windows[&window].floating_rooms;
    rooms.iter().find(|(of, _)| *of == pane).expect("its box").1
}

/// What the box of the floating pane `pane` holds in the window's last
/// frame, after its frame's drawings.
fn held_of(app: &App, window: WindowId, pane: PaneId) -> Vec<Item> {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    let run = shown
        .floating
        .iter()
        .find(|run| run.pane == pane)
        .expect("its drawings");
    // Its frame draws no cells, and what it holds starts with the pane's.
    let cells = |item: &Item| matches!(item, Item::Cells(_));
    let first = shown.items[run.items.clone()].iter().position(cells);
    assert!(first.is_some_and(|first| first > 0), "{first:?}");
    assert_eq!(Some(run.held), first.map(|first| run.items.start + first));
    shown.items[run.held..run.items.end].to_vec()
}

/// The drawings of the frame of the floating pane `pane` in the window's
/// last frame, before what its box holds.
fn frame_of(app: &App, window: WindowId, pane: PaneId) -> Vec<Item> {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    let run = shown
        .floating
        .iter()
        .find(|run| run.pane == pane)
        .expect("its drawings");
    shown.items[run.items.start..run.held].to_vec()
}

/// The boxes of the floating panes' frames that the window's last frame
/// draws, each of a shadow.
fn boxes(app: &App, window: WindowId) -> Vec<Rect> {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    let mut boxes = Vec::new();
    for item in &shown.items {
        if let Item::Shapes(shapes) = item {
            let boxed = shapes.iter().filter(|shape| shape.shadow.is_some());
            boxes.extend(boxed.map(|shape| shape.rect));
        }
    }
    boxes
}

/// Whether the surface keeps the drawings of the floating pane `pane`,
/// as of one drawn as at rest.
fn kept_run(app: &App, window: WindowId, pane: PaneId) -> bool {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    shown.floating.iter().any(|run| run.pane == pane)
}

/// The pictures that the window's last frame draws.
fn pictures(app: &App, window: WindowId) -> Vec<Item> {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    let pictures = shown.items.iter();
    pictures
        .filter(|item| matches!(item, Item::Picture { .. }))
        .cloned()
        .collect()
}

/// The picture of a drawing of one.
fn id_of(item: &Item) -> PictureId {
    let Item::Picture { picture, .. } = item else {
        panic!("{item:?}");
    };
    *picture
}

/// What each group of the window's last frame holds, in their order.
fn in_groups(app: &App, window: WindowId) -> Vec<Vec<Item>> {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    let mut groups = Vec::new();
    let mut inside: Option<Vec<Item>> = None;
    for item in &shown.items {
        match item {
            Item::PushGroup { .. } => inside = Some(Vec::new()),
            Item::PopGroup => groups.extend(inside.take()),
            item => inside.iter_mut().for_each(|held| held.push(item.clone())),
        }
    }
    groups
}

/// How a pane that comes or goes shows, a share `part` of its time in.
fn coming(room: Rect, part: f32) -> Transform {
    Transform::away(room).toward(Transform::rest(room), motion::COMES.curve.at(part))
}

fn going(room: Rect, part: f32) -> Transform {
    Transform::rest(room).toward(Transform::away(room), motion::GOES.curve.at(part))
}

#[test]
fn a_new_floating_pane_comes_into_its_box_and_takes_the_keys_as_it_does() {
    let (mut fake, mut app, window, started) = at_rest(Config::default());
    let margin = margin(&fake, window);
    let first = app.focused(window).unwrap();
    super::floating::command(&mut fake, &mut app, NEW_FLOATING);
    assert!(asked(&fake, window));
    // Its first frame shows it clear and small, in its group, over the
    // pane under it.
    fake.send(&mut app, window, WindowEvent::Frame);
    let pane = app.focused(window).unwrap();
    assert_ne!(pane, first);
    let outer = box_of(&app, window, pane);
    let (drawn, under) = groups(&app, window);
    assert_eq!(
        drawn,
        [Transform::away(outer).group(outer, margin).unwrap()]
    );
    assert!(under && moving(&app, window) && asked(&fake, window));
    assert_eq!(grouped(&app, window), (true, true));
    // It has its grid, its program and the keyboard at once: a key typed
    // while it comes reaches its program.
    until_shown(&mut fake, &mut app, window, pane, "ready");
    fake.send(&mut app, window, typed(KeyCode::KeyX, "x", false));
    until_shown(&mut fake, &mut app, window, pane, "x");
    assert!(moving(&app, window));
    // Half-way, as its pace has it; at its end at rest, of no group, and
    // no frame asked for.
    let half = motion::COMES.lasts / 2;
    frame_at(&mut fake, &mut app, window, started + half);
    assert_eq!(
        groups(&app, window).0,
        [coming(outer, 0.5).group(outer, margin).unwrap()]
    );
    frame_at(&mut fake, &mut app, window, started + motion::COMES.lasts);
    assert_eq!(groups(&app, window).0, []);
    frames_until_drawn(&mut fake, &mut app, window);
    assert!(!moving(&app, window));
}

#[test]
fn a_closed_floating_pane_goes_as_a_picture_of_its_last_screen_which_is_dropped_at_the_end() {
    let (mut fake, mut app, window, pane, outer, started) = floating(Config::default());
    let margin = margin(&fake, window);
    let last = drawings(&app, window, pane);
    assert!(last.iter().any(|item| matches!(item, Item::Cells(_))));
    // Its close button's click closes it: its program hung up, and its
    // pane gone, at once.
    let scale = fake.window(window).unwrap().size.scale;
    let (_, room) = app.windows[&window].floating_rooms[0];
    let close = Point {
        x: (f64::from(room.close.x) + f64::from(room.close.width) / 2.0) / scale,
        y: (f64::from(room.close.y) + f64::from(room.close.height) / 2.0) / scale,
    };
    fake.send(&mut app, window, click(true, close, Modifiers::NONE, 1));
    fake.send(&mut app, window, click(false, close, Modifiers::NONE, 1));
    assert!(app.workspace.pane(pane).is_none());
    assert!(asked(&fake, window));
    assert!(made(&app).is_empty());
    let surface = app.windows[&window].surface.as_ref().expect("a surface");
    let frame = surface
        .last
        .lock()
        .unwrap()
        .as_ref()
        .expect("a frame")
        .frame;
    // The first frame after shows it still, whole, though the window lays
    // out no box of it: a picture of its last drawings, made once, and
    // those drawings no more.
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(app.windows[&window].floating_rooms.is_empty());
    let kept = kept_of(&app, &last, outer, margin);
    assert_eq!(pictures(&app, window), std::slice::from_ref(&kept));
    assert_eq!(groups(&app, window).0, []);
    assert!(!holds(&app, window, &last));
    // Of the atlas's frame that those drawings were of, whose glyphs the
    // atlas keeps until the GPU has drawn the picture.
    assert_eq!(made(&app)[0].2.frame, frame);
    assert!(moving(&app, window) && asked(&fake, window));
    // Half-way, the picture in a group, as its pace has it.
    let half = motion::GOES.lasts / 2;
    frame_at(&mut fake, &mut app, window, started + half);
    assert_eq!(
        groups(&app, window).0,
        [going(outer, 0.5).group(outer, margin).unwrap()]
    );
    assert_eq!(in_groups(&app, window), [vec![kept.clone()]]);
    // Right before its end, still; at its end, nothing of it, its picture
    // let go, and no frame asked for.
    let end = started + motion::GOES.lasts;
    frame_at(&mut fake, &mut app, window, end - Duration::from_millis(1));
    assert_eq!(in_groups(&app, window), [vec![kept.clone()]]);
    assert!(let_go(&app).is_empty());
    frame_at(&mut fake, &mut app, window, end);
    assert_eq!(groups(&app, window).0, []);
    assert!(pictures(&app, window).is_empty());
    assert!(!moving(&app, window));
    assert_eq!(let_go(&app), [id_of(&kept)]);
    frames_until_drawn(&mut fake, &mut app, window);
    assert!(pictures(&app, window).is_empty());
    assert_eq!((made(&app).len(), let_go(&app).len()), (1, 1));
}

#[test]
fn a_pane_closed_over_a_tab_of_cards_goes_as_a_picture_of_its_own_drawings() {
    // Two panes in the splits, of cards, whose edges the frame draws
    // under the floating panes, and a floating pane over them.
    let (mut fake, mut app, window, docked, _, started) = floating(Config::default());
    super::floating::command(&mut fake, &mut app, DOCK_PANE);
    assert_eq!(app.focused(window), Some(docked));
    app.animates = false;
    super::floating::command(&mut fake, &mut app, NEW_FLOATING);
    let pane = app.focused(window).unwrap();
    until_shown(&mut fake, &mut app, window, pane, "ready");
    frames_until_drawn(&mut fake, &mut app, window);
    app.animates = true;
    assert_eq!(app.windows[&window].cards.len(), 2);
    let margin = margin(&fake, window);
    let outer = box_of(&app, window, pane);
    let last = drawings(&app, window, pane);
    let boxed = |items: &[Item]| matches!(&items[0], Item::Shapes(shapes) if shapes.iter().any(|shape| shape.shadow.is_some()));
    assert!(boxed(&last), "its box first: {:?}", last[0]);
    app.close_pane(&mut fake, window, pane);
    fake.send(&mut app, window, WindowEvent::Frame);
    frame_at(
        &mut fake,
        &mut app,
        window,
        started + motion::GOES.lasts / 2,
    );
    let kept = kept_of(&app, &last, outer, margin);
    assert_eq!(in_groups(&app, window), [vec![kept]]);
}

#[test]
fn a_frame_that_the_surface_lost_ends_the_comings_and_the_goings_at_once() {
    let (mut fake, mut app, window, pane, outer, _) = floating(Config::default());
    let margin = margin(&fake, window);
    let last = drawings(&app, window, pane);
    // One goes and another comes.
    app.close_pane(&mut fake, window, pane);
    super::floating::command(&mut fake, &mut app, NEW_FLOATING);
    fake.send(&mut app, window, WindowEvent::Frame);
    let kept = kept_of(&app, &last, outer, margin);
    assert_eq!(pictures(&app, window), std::slice::from_ref(&kept));
    assert!(moving(&app, window));
    assert_eq!(groups(&app, window).0.len(), 1);
    // The surface's frame is of other fonts: the one is gone, its picture
    // let go, and the other at rest, in the next frame.
    let state = app.windows.get_mut(&window).unwrap();
    state.shown.as_mut().expect("a frame").fonts += 1;
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(pictures(&app, window).is_empty() && !moving(&app, window));
    assert_eq!(groups(&app, window).0, []);
    assert_eq!(let_go(&app), [id_of(&kept)]);
}

#[test]
fn a_closed_pane_s_picture_holds_its_inline_image_made_before_the_image_goes() {
    // A PNG of 20 by 40 pixels, as OSC 1337 sends it, in each pane.
    let image = shell(concat!(
        "printf '\\033]1337;File=inline=1:iVBORw0KGgoAAAANSUhEUgAAABQAAAAoCAYAAAA=\\007'; ",
        "echo; echo ready; read line",
    ));
    let (mut fake, mut app, window) = super::scrollbars::drawn(Config::default(), image);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    super::floating::command(&mut fake, &mut app, NEW_FLOATING);
    let pane = app.focused(window).unwrap();
    until_shown(&mut fake, &mut app, window, pane, "ready");
    frames_until_drawn(&mut fake, &mut app, window);
    app.motion_clock.set(Instant::now());
    app.animates = true;
    let (margin, outer) = (margin(&fake, window), box_of(&app, window, pane));
    let last = drawings(&app, window, pane);
    let shown: Vec<PictureId> = last
        .iter()
        .filter(|item| matches!(item, Item::Picture { .. }))
        .map(id_of)
        .collect();
    assert_eq!(shown.len(), 1, "{last:?}");
    // Closed, and its terminal gone with its image, whose picture the
    // next frame lets go: the frame makes the pane's picture first, of
    // the image's still, and no list draws a picture that went.
    app.close_pane(&mut fake, window, pane);
    let deadline = Instant::now() + Duration::from_secs(30);
    while app.inline_images.orphans() == 0 {
        assert!(Instant::now() < deadline, "its image's terminal stays");
        fake.deliver_wake(&mut app);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!let_go(&app).contains(&shown[0]));
    fake.send(&mut app, window, WindowEvent::Frame);
    let kept = kept_of(&app, &last, outer, margin);
    assert!(pictures(&app, window).contains(&kept));
    assert!(let_go(&app).contains(&shown[0]));
    assert_eq!(app.drawing.as_ref().unwrap().renderer.stale, 0);
}

#[test]
fn a_window_closed_while_its_pane_goes_lets_the_pane_s_picture_go() {
    let (mut fake, mut app, window, pane, outer, _) = floating(Config::default());
    let margin = margin(&fake, window);
    let last = drawings(&app, window, pane);
    app.close_pane(&mut fake, window, pane);
    fake.send(&mut app, window, WindowEvent::Frame);
    let kept = kept_of(&app, &last, outer, margin);
    assert!(let_go(&app).is_empty());
    fake.send(&mut app, window, WindowEvent::CloseRequested);
    run_until(&mut fake, &mut app, |_, app| {
        !app.windows.contains_key(&window)
    });
    assert_eq!(let_go(&app), [id_of(&kept)]);
}

#[test]
fn a_floating_pane_whose_program_ends_goes_as_one_closed() {
    let (mut fake, mut app, window, pane, outer, started) = floating(Config::default());
    let margin = margin(&fake, window);
    let split = app.windows[&window].views[0].pane;
    let last = drawings(&app, window, pane);
    // Return ends its program's read: its pane closes, the split pane
    // takes the keyboard back, and it goes of its last screen.
    fake.send(&mut app, window, typed(KeyCode::Enter, "\r", false));
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(pane).is_none() && app.windows[&window].floating_rooms.is_empty()
    });
    assert_eq!(app.focused(window), Some(split));
    frame_at(
        &mut fake,
        &mut app,
        window,
        started + motion::GOES.lasts / 2,
    );
    assert_eq!(
        groups(&app, window).0,
        [going(outer, 0.5).group(outer, margin).unwrap()]
    );
    // A picture of what it showed before its line's end, not of what the
    // end wrote.
    let [(picture, _, list)] = made(&app) else {
        panic!("{} made", made(&app).len());
    };
    assert_eq!(list.items.len(), last.len() + 2);
    assert_eq!(pictures(&app, window).len(), 1);
    assert_eq!(id_of(&pictures(&app, window)[0]), *picture);
    assert_eq!(in_groups(&app, window), [pictures(&app, window)]);
    frame_at(&mut fake, &mut app, window, started + motion::GOES.lasts);
    assert_eq!(groups(&app, window).0, []);
    assert!(!moving(&app, window));
}

#[test]
fn hiding_and_showing_the_floating_panes_animates_them_together_in_their_order() {
    let (mut fake, mut app, window, back, _, started) = floating(Config::default());
    let margin = margin(&fake, window);
    // A second one, in front, come and at rest.
    super::floating::command(&mut fake, &mut app, NEW_FLOATING);
    let front = app.focused(window).unwrap();
    until_shown(&mut fake, &mut app, window, front, "ready");
    let rested = started + motion::COMES.lasts;
    frame_at(&mut fake, &mut app, window, rested);
    frames_until_drawn(&mut fake, &mut app, window);
    assert!(!moving(&app, window));
    let rooms = [box_of(&app, window, back), box_of(&app, window, front)];
    assert_ne!(rooms[0], rooms[1]);
    let lasts = [drawings(&app, window, back), drawings(&app, window, front)];
    // Hidden, both go together, the one in front still over the other.
    super::floating::command(&mut fake, &mut app, TOGGLE_FLOATING);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(app.windows[&window].floating_rooms.is_empty());
    let half = rested + motion::GOES.lasts / 2;
    frame_at(&mut fake, &mut app, window, half);
    let gone = |room: Rect| going(room, 0.5).group(room, margin).unwrap();
    assert_eq!(groups(&app, window).0, [gone(rooms[0]), gone(rooms[1])]);
    let kept = [0, 1].map(|at| kept_of(&app, &lasts[at], rooms[at], margin));
    assert_eq!(
        in_groups(&app, window),
        [vec![kept[0].clone()], vec![kept[1].clone()]]
    );
    // Shown again half-way, both come back from how they show, of their
    // own drawings again, their pictures let go.
    super::floating::command(&mut fake, &mut app, TOGGLE_FLOATING);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(app.windows[&window].floating_rooms.len(), 2);
    assert_eq!(groups(&app, window).0, [gone(rooms[0]), gone(rooms[1])]);
    assert!(pictures(&app, window).is_empty());
    assert_eq!(let_go(&app), [id_of(&kept[0]), id_of(&kept[1])]);
    let back_at_rest = half + motion::COMES.lasts;
    frame_at(&mut fake, &mut app, window, back_at_rest);
    assert_eq!(groups(&app, window).0, []);
    assert!(holds(&app, window, &drawings(&app, window, back)));
    // Hidden and left to their end, nothing of them shows.
    super::floating::command(&mut fake, &mut app, TOGGLE_FLOATING);
    fake.send(&mut app, window, WindowEvent::Frame);
    frame_at(
        &mut fake,
        &mut app,
        window,
        back_at_rest + motion::GOES.lasts,
    );
    assert_eq!(groups(&app, window).0, []);
    assert!(!moving(&app, window));
    assert!(pictures(&app, window).is_empty());
    assert_eq!((made(&app).len(), let_go(&app).len()), (4, 4));
}

#[test]
fn a_pane_that_goes_under_another_stays_under_it_and_one_over_it_over() {
    let (mut fake, mut app, window, back, _, started) = floating(Config::default());
    let margin = margin(&fake, window);
    super::floating::command(&mut fake, &mut app, NEW_FLOATING);
    let front = app.focused(window).unwrap();
    until_shown(&mut fake, &mut app, window, front, "ready");
    let rested = started + motion::COMES.lasts;
    frame_at(&mut fake, &mut app, window, rested);
    frames_until_drawn(&mut fake, &mut app, window);
    let rooms = (box_of(&app, window, back), box_of(&app, window, front));
    let over = drawings(&app, window, front);
    // The one in front closed: it goes, as its picture, over the one that
    // stays.
    app.close_pane(&mut fake, window, front);
    assert!(app.workspace.pane(front).is_none());
    fake.send(&mut app, window, WindowEvent::Frame);
    frame_at(&mut fake, &mut app, window, rested + motion::GOES.lasts / 2);
    let over = [kept_of(&app, &over, rooms.1, margin)];
    assert_eq!(in_groups(&app, window), [over.to_vec()]);
    let under = drawings(&app, window, back);
    assert!(place(&app, window, &under).unwrap() < place(&app, window, &over).unwrap());
    // And the one behind, closed while that one goes still: under it, as
    // a picture of its drawings of then.
    app.close_pane(&mut fake, window, back);
    assert!(app.workspace.pane(back).is_none());
    frame_at(&mut fake, &mut app, window, rested + motion::GOES.lasts / 2);
    let under = [kept_of(&app, &under, rooms.0, margin)];
    assert_eq!(in_groups(&app, window), [over.to_vec()]);
    assert!(place(&app, window, &under).unwrap() < place(&app, window, &over).unwrap());
    assert_eq!(pictures(&app, window).len(), 2);
    // Each to its own end, when its picture goes.
    let first_end = rested + motion::GOES.lasts;
    frame_at(&mut fake, &mut app, window, first_end);
    assert_eq!(pictures(&app, window), under);
    assert_eq!(let_go(&app), [id_of(&over[0])]);
    frame_at(
        &mut fake,
        &mut app,
        window,
        first_end + motion::GOES.lasts / 2,
    );
    assert!(pictures(&app, window).is_empty() && !moving(&app, window));
    assert_eq!(let_go(&app), [id_of(&over[0]), id_of(&under[0])]);
}

/// The room in the splits of `pane`, as the layout of the window's last
/// frame has it: its card's, of a tab of cards, or its grid's and its
/// header's with the padding around them, and its scroll bar's room.
fn split_room(fake: &Fake, app: &App, window: WindowId, pane: PaneId) -> Rect {
    let state = &app.windows[&window];
    let rooms = &state.split_rooms;
    let &(_, room) = rooms.iter().find(|(of, _)| *of == pane).expect("its room");
    let scale = fake.window(window).unwrap().size.scale;
    lokyr_ui_core::cards::room_of(room, app.padding(scale), app.bar_room(fake, scale))
}

/// The room in the splits that `pane` shows in, in the window's last
/// frame: its own, or the one that it takes on its way to it.
fn tile_of(app: &App, window: WindowId, pane: PaneId) -> Rect {
    let tiles = &app.windows[&window].tiles;
    tiles
        .iter()
        .find(|(of, _)| *of == pane)
        .expect("its room")
        .1
}

/// The shapes of no shadow that the window's last frame draws over
/// `room`, each a drawing of its own: the box of a pane of the splits
/// that draws apart from the others, as what covers a room that waits for
/// its pane; no floating pane's box, nor the cards' of the panes at rest,
/// which draw together.
fn covers(app: &App, window: WindowId, room: Rect) -> Vec<lokyr_render_core::Shape> {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    shown
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Shapes(shapes)
                if shapes.len() == 1
                    && shapes[0].rect == room
                    && shapes[0].shadow.is_none()
                    && shapes[0].border == 0.0
                    && shapes[0].mark.is_none() =>
            {
                Some(shapes[0])
            }
            _ => None,
        })
        .collect()
}

/// The room between `from` and `to`, a share `part` of a slide's time in.
fn slid(from: Rect, to: Rect, part: f32) -> Rect {
    let (from, to) = (Transform::filling(from), Transform::filling(to));
    from.toward(to, motion::COMES.curve.at(part)).room
}

/// An app as [`floating`]'s, whose floating pane the splits took, at rest
/// there: the app, its window, the pane and the clock's time.
fn docked(config: Config) -> (Fake, App, WindowId, PaneId, Instant) {
    let (mut fake, mut app, window, pane, _, started) = floating(config);
    app.animates = false;
    super::floating::command(&mut fake, &mut app, DOCK_PANE);
    frames_until_drawn(&mut fake, &mut app, window);
    app.animates = true;
    assert!(app.windows[&window].floating_rooms.is_empty());
    (fake, app, window, pane, started)
}

#[test]
fn a_pane_floated_comes_from_its_room_in_the_splits_its_frame_drawn_of_each_size() {
    for plain in [false, true] {
        let (mut fake, mut app, window, pane, started) = docked(Config::default());
        if plain {
            super::panes::look_plain(&mut fake, &mut app, window, true);
            frames_until_drawn(&mut fake, &mut app, window);
        }
        let left = split_room(&fake, &app, window, pane);
        assert_eq!(app.windows[&window].cards.is_empty(), plain);
        // Floated, its box comes from its room there to its place: its
        // frame drawn of that room, as it is, and what it holds in a
        // group, of its own size, from the room's corner.
        super::floating::command(&mut fake, &mut app, FLOAT_PANE);
        fake.send(&mut app, window, WindowEvent::Frame);
        let room = room_of(&app, window, pane);
        let outer = room.outer;
        assert_ne!((left.width, left.height), (outer.width, outer.height));
        let (from, to) = (Transform::filling(left), Transform::rest(outer));
        let held = |shows: Transform| shows.held(room.held(), outer, room.inset()).unwrap();
        assert_eq!(groups(&app, window).0, [held(from)]);
        assert_eq!(boxes(&app, window), [left]);
        let [inside] = &in_groups(&app, window)[..] else {
            panic!("{:?}", groups(&app, window));
        };
        let cells = |item: &Item| matches!(item, Item::Cells(_));
        let shapes = |item: &Item| matches!(item, Item::Shapes(_));
        assert!(inside.iter().any(cells) && !inside.iter().any(shapes));
        // Neither stretched nor shrunk: as large there as in the list,
        // under the header from the room's corner.
        let Item::PushGroup {
            from: drawn,
            to: over,
            opacity,
        } = held(from)
        else {
            unreachable!();
        };
        assert_eq!((drawn.width, drawn.height), (over.width, over.height));
        assert_eq!((drawn.x, drawn.y), (outer.x, room.grid.y));
        assert_eq!(over.x, left.x);
        assert_eq!(over.y - left.y, room.grid.y - outer.y);
        assert_eq!(opacity, 1.0);
        // The surface keeps none of its drawings, which are not as at
        // rest.
        assert!(!kept_run(&app, window, pane));
        let half = motion::COMES.lasts / 2;
        frame_at(&mut fake, &mut app, window, started + half);
        let between = from.toward(to, motion::COMES.curve.at(0.5));
        assert!(between.fills);
        assert_eq!(groups(&app, window).0, [held(between)]);
        assert_eq!(boxes(&app, window), [between.room]);
        // No room of the splits waits for a pane.
        assert_eq!(covers(&app, window, left), []);
        frame_at(&mut fake, &mut app, window, started + motion::COMES.lasts);
        assert_eq!(groups(&app, window).0, []);
        assert_eq!(boxes(&app, window), [outer]);
        assert!(!moving(&app, window));
        assert!(kept_run(&app, window, pane));
        // Of no picture, as the pane shows of its own drawings throughout.
        assert!(made(&app).is_empty());
    }
}

#[test]
fn a_pane_docked_goes_to_its_room_in_the_splits_and_blends_into_how_it_shows_there() {
    let translucent = {
        let mut config = Config::default();
        config.window.background_opacity = 0.5_f64.try_into().unwrap();
        config
    };
    for (plain, config) in [
        (false, Config::default()),
        (true, Config::default()),
        (false, translucent.clone()),
        (true, translucent),
    ] {
        let clear = config.window.background_opacity.value() < 1.0;
        let (mut fake, mut app, window, pane, outer, started) = floating(config);
        if plain {
            super::panes::look_plain(&mut fake, &mut app, window, true);
            frames_until_drawn(&mut fake, &mut app, window);
        }
        let margin = margin(&fake, window);
        let floated = room_of(&app, window, pane);
        assert_eq!(floated.outer, outer);
        let last = held_of(&app, window, pane);
        let frame = frame_of(&app, window, pane);
        let held = |shows: Transform| shows.held(floated.held(), outer, floated.inset()).unwrap();
        // Moved into the splits, its box goes from its place: its frame
        // drawn anew, of its box at first, and a picture of what it held,
        // as it showed there.
        super::floating::command(&mut fake, &mut app, DOCK_PANE);
        fake.send(&mut app, window, WindowEvent::Frame);
        assert!(app.windows[&window].floating_rooms.is_empty());
        assert_eq!(app.windows[&window].cards.is_empty(), plain);
        // Its frame as it was, of the look that it had.
        assert!(holds(&app, window, &frame), "{frame:?}");
        let room = split_room(&fake, &app, window, pane);
        assert_ne!((room.width, room.height), (outer.width, outer.height));
        let kept = picture_of(&app, &last, floated.held());
        let (from, to) = (Transform::filling(outer), Transform::filling(room));
        assert_eq!(groups(&app, window).0, [held(from)]);
        assert_eq!(in_groups(&app, window), [vec![kept.clone()]]);
        assert_eq!(boxes(&app, window), [outer]);
        assert!(moving(&app, window));
        // Its room there opens for it beside the pane that gives it, and
        // waits for it, empty: its card's box, or its background, of the
        // window's opacity, of none of the pane's cells, in place of what
        // is under where the window is translucent.
        let opens = tile_of(&app, window, pane);
        assert_eq!(
            (opens.width, opens.y, opens.height),
            (0, room.y, room.height)
        );
        assert_eq!(opens.x, room.x + i32::try_from(room.width).unwrap());
        let [cover] = covers(&app, window, opens)[..] else {
            panic!("{:?}", covers(&app, window, opens));
        };
        let scale = fake.window(window).unwrap().size.scale;
        let snapshot = app.workspace.pane(pane).unwrap().snapshot();
        let own = lokyr_ui_core::pane::background(snapshot);
        let opacity = if clear { 0.5 } else { 1.0 };
        assert_eq!(cover.fill, own.with_alpha(own.alpha * opacity));
        assert_eq!(cover.knockout, clear);
        let radius = if plain {
            0.0
        } else {
            lokyr_ui_core::cards::radius(scale)
        };
        assert_eq!(cover.radius, radius);
        assert!(cover.border == 0.0 && cover.shadow.is_none() && cover.mark.is_none());
        let shown = app.windows[&window].shown.as_ref().unwrap();
        let place = |wanted: &Item| shown.items.iter().position(|item| item == wanted);
        let covered = place(&Item::Shapes(vec![cover])).expect("the cover");
        assert!(Some(covered) < place(&kept));
        // The one pane's cells are the other's, which gives the room.
        let cells = |item: &&Item| matches!(item, Item::Cells(_));
        assert_eq!(shown.items.iter().filter(cells).count(), 1);
        // Under its card's edges, which show round the empty room.
        let corners = |item: &Item| matches!(item, Item::Shapes(shapes) if shapes.iter().any(|shape| shape.mark == Some(lokyr_render_core::Mark::Corners)));
        let edges = shown.items.iter().rposition(corners);
        assert_eq!(edges.is_some(), !plain);
        assert!(
            edges.is_none_or(|edges| covered < edges),
            "{covered} {edges:?}"
        );
        // On its way: its frame of the room between, and what it held, of
        // its own size, cut where that room ends.
        let half = started + motion::COMES.lasts / 2;
        frame_at(&mut fake, &mut app, window, half);
        let between = from.toward(to, motion::COMES.curve.at(0.5));
        assert_eq!(groups(&app, window).0, [held(between)]);
        assert_eq!(in_groups(&app, window), [vec![kept.clone()]]);
        assert_eq!(boxes(&app, window), [between.room]);
        let open = slid(opens, room, 0.5);
        assert_eq!(tile_of(&app, window, pane), open);
        assert!(open.width > 0 && open.width < room.width);
        let waits = lokyr_render_core::Shape {
            rect: open,
            ..cover
        };
        assert_eq!(covers(&app, window, open), [waits]);
        let Item::PushGroup {
            from: drawn,
            to: over,
            ..
        } = held(between)
        else {
            unreachable!();
        };
        assert_eq!((drawn.width, drawn.height), (over.width, over.height));
        // There, its room waits no more, and its frame, of the room, and
        // what it held blend into the pane under them.
        let there = started + motion::COMES.lasts;
        frame_at(&mut fake, &mut app, window, there);
        assert_eq!(groups(&app, window).0, [held(to)]);
        assert_eq!(in_groups(&app, window), [vec![kept.clone()]]);
        assert_eq!(boxes(&app, window), [room]);
        assert_eq!(covers(&app, window, room), []);
        frame_at(
            &mut fake,
            &mut app,
            window,
            there + motion::BLENDS.lasts / 2,
        );
        let faded = Transform { opacity: 0.5, ..to };
        assert_eq!(
            groups(&app, window).0,
            [faded.frame(margin).unwrap(), held(faded)]
        );
        let [frame, inside] = &in_groups(&app, window)[..] else {
            panic!("{:?}", groups(&app, window));
        };
        assert!(matches!(&frame[0], Item::Shapes(shapes) if shapes[0].rect == room));
        assert_eq!(inside, std::slice::from_ref(&kept));
        assert!(let_go(&app).is_empty());
        // Until the pane shows alone, of its own drawings, and its
        // picture goes.
        frame_at(&mut fake, &mut app, window, there + motion::BLENDS.lasts);
        assert_eq!(groups(&app, window).0, []);
        assert_eq!(pictures(&app, window), []);
        assert_eq!(boxes(&app, window), []);
        assert_eq!(covers(&app, window, room), []);
        assert!(!moving(&app, window));
        assert_eq!(let_go(&app), [id_of(&kept)]);
        assert_eq!(made(&app).len(), 1);
    }
}

#[test]
fn a_pane_docked_shows_no_cursor_until_it_is_in_its_room() {
    let (mut fake, mut app, window, pane, _, started) = floating(Config::default());
    // The cursors that a frame shows: each pane's in its cells, or the
    // one of the pane with the keyboard on its layer.
    let cursors = |app: &App| {
        let state = &app.windows[&window];
        let shown = state.shown.as_ref().expect("a frame");
        let drawn = |item: &&Item| matches!(item, Item::Cells(batch) if batch.cursor.is_some());
        shown.items.iter().filter(drawn).count() + usize::from(state.cursor_layer.place.is_some())
    };
    super::floating::command(&mut fake, &mut app, DOCK_PANE);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(app.focused(window), Some(pane));
    assert!(app.windows[&window].pane_motions.moves(pane));
    // The other pane's alone, through its way and the blend after it.
    assert_eq!(cursors(&app), 1);
    let there = started + motion::COMES.lasts;
    frame_at(&mut fake, &mut app, window, there);
    assert!(app.windows[&window].pane_motions.moves(pane));
    assert_eq!(cursors(&app), 1);
    frame_at(&mut fake, &mut app, window, there + motion::BLENDS.lasts);
    assert!(!app.windows[&window].pane_motions.moves(pane));
    assert_eq!(cursors(&app), 2);
}

#[test]
fn a_pane_floated_again_on_its_way_into_the_splits_comes_back_and_its_picture_goes() {
    let (mut fake, mut app, window, pane, outer, started) = floating(Config::default());
    let floated = room_of(&app, window, pane);
    let last = held_of(&app, window, pane);
    super::floating::command(&mut fake, &mut app, DOCK_PANE);
    fake.send(&mut app, window, WindowEvent::Frame);
    let room = split_room(&fake, &app, window, pane);
    let kept = picture_of(&app, &last, floated.held());
    let half = started + motion::COMES.lasts / 2;
    frame_at(&mut fake, &mut app, window, half);
    let shows =
        Transform::filling(outer).toward(Transform::filling(room), motion::COMES.curve.at(0.5));
    assert_eq!(boxes(&app, window), [shows.room]);
    // Out again: its own drawings, its box from the room that it had
    // taken to the place that it takes now; the picture goes, and no room
    // waits.
    super::floating::command(&mut fake, &mut app, FLOAT_PANE);
    fake.send(&mut app, window, WindowEvent::Frame);
    let floated = room_of(&app, window, pane);
    let held = shows.held(floated.held(), floated.outer, floated.inset());
    assert_eq!(groups(&app, window).0, [held.unwrap()]);
    assert_eq!(boxes(&app, window), [shows.room]);
    assert_eq!(pictures(&app, window), []);
    assert_eq!(let_go(&app), [id_of(&kept)]);
    assert_eq!(covers(&app, window, room), []);
    frame_at(&mut fake, &mut app, window, half + motion::COMES.lasts);
    assert_eq!(groups(&app, window).0, []);
    assert_eq!(boxes(&app, window), [floated.outer]);
    assert!(!moving(&app, window));
}

#[test]
fn a_pane_closed_on_its_way_into_the_splits_shows_no_more_and_its_room_there_goes() {
    let (mut fake, mut app, window, pane, _, started) = floating(Config::default());
    let floated = room_of(&app, window, pane);
    let last = held_of(&app, window, pane);
    super::floating::command(&mut fake, &mut app, DOCK_PANE);
    fake.send(&mut app, window, WindowEvent::Frame);
    let room = split_room(&fake, &app, window, pane);
    let opens = tile_of(&app, window, pane);
    let kept = picture_of(&app, &last, floated.held());
    let half = started + motion::COMES.lasts / 2;
    frame_at(&mut fake, &mut app, window, half);
    assert_eq!(boxes(&app, window).len(), 1);
    let waited = slid(opens, room, 0.5);
    assert_eq!(covers(&app, window, waited).len(), 1);
    app.close_pane(&mut fake, window, pane);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(app.workspace.pane(pane).is_none());
    // Of no pane whose frame to draw: nothing of its box, and its picture
    // goes. The room that waited for it goes as a picture of it, empty
    // as it showed, as the other pane takes its room back.
    assert_eq!(boxes(&app, window), []);
    assert_eq!(covers(&app, window, waited), []);
    assert_eq!(let_go(&app), [id_of(&kept)]);
    let [Item::Picture { rect, picture }] = pictures(&app, window)[..] else {
        panic!("{:?}", pictures(&app, window));
    };
    assert_eq!(rect, waited);
    assert_eq!(groups(&app, window).0, []);
    assert!(moving(&app, window));
    frame_at(&mut fake, &mut app, window, half + motion::GOES.lasts / 2);
    let goes = going(waited, 0.5);
    assert_eq!(groups(&app, window).0, [goes.group(waited, 0).unwrap()]);
    frame_at(&mut fake, &mut app, window, half + motion::GOES.lasts);
    assert_eq!(groups(&app, window).0, []);
    assert_eq!(pictures(&app, window), []);
    assert!(!moving(&app, window));
    assert_eq!(let_go(&app), [id_of(&kept), picture]);
}

#[test]
fn a_pane_floated_again_as_it_blends_into_the_splits_comes_back_from_how_it_shows() {
    for plain in [false, true] {
        let (mut fake, mut app, window, pane, _, started) = floating(Config::default());
        if plain {
            super::panes::look_plain(&mut fake, &mut app, window, true);
            frames_until_drawn(&mut fake, &mut app, window);
        }
        let margin = margin(&fake, window);
        let floated = room_of(&app, window, pane);
        let last = held_of(&app, window, pane);
        super::floating::command(&mut fake, &mut app, DOCK_PANE);
        fake.send(&mut app, window, WindowEvent::Frame);
        let room = split_room(&fake, &app, window, pane);
        let kept = picture_of(&app, &last, floated.held());
        // In its room, half-way through its blend into the pane there.
        let there = started + motion::COMES.lasts;
        frame_at(&mut fake, &mut app, window, there);
        let turn = there + motion::BLENDS.lasts / 2;
        frame_at(&mut fake, &mut app, window, turn);
        assert_eq!(pictures(&app, window), std::slice::from_ref(&kept));
        // Out again: its own drawings from how its picture showed, half
        // clear over its room; its frame, of that room, in a group of that
        // opacity, and what it holds in another. The picture goes.
        super::floating::command(&mut fake, &mut app, FLOAT_PANE);
        fake.send(&mut app, window, WindowEvent::Frame);
        let floated = room_of(&app, window, pane);
        let held = |shows: Transform| {
            let inset = floated.inset();
            shows.held(floated.held(), floated.outer, inset).unwrap()
        };
        let shows = Transform {
            opacity: 0.5,
            ..Transform::filling(room)
        };
        assert_eq!(
            groups(&app, window).0,
            [shows.frame(margin).unwrap(), held(shows)]
        );
        let [frame, inside] = &in_groups(&app, window)[..] else {
            panic!("{:?}", groups(&app, window));
        };
        assert!(matches!(&frame[0], Item::Shapes(shapes) if shapes[0].rect == room));
        let cells = |item: &Item| matches!(item, Item::Cells(_));
        assert!(!frame.iter().any(cells) && inside.iter().any(cells));
        assert_eq!(pictures(&app, window), []);
        assert_eq!(let_go(&app), [id_of(&kept)]);
        assert!(!kept_run(&app, window, pane));
        // Then to its box, clearer at each frame, until it is at rest.
        let half = motion::COMES.lasts / 2;
        frame_at(&mut fake, &mut app, window, turn + half);
        let between = shows.toward(Transform::rest(floated.outer), motion::COMES.curve.at(0.5));
        assert!(between.opacity > 0.5 && between.opacity < 1.0);
        assert_eq!(
            groups(&app, window).0,
            [between.frame(margin).unwrap(), held(between)]
        );
        assert_eq!(boxes(&app, window), [between.room]);
        frame_at(&mut fake, &mut app, window, turn + motion::COMES.lasts);
        assert_eq!(groups(&app, window).0, []);
        assert_eq!(boxes(&app, window), [floated.outer]);
        assert!(!moving(&app, window) && kept_run(&app, window, pane));
    }
}

#[test]
fn a_pane_docked_as_it_comes_goes_on_from_how_it_shows_of_what_its_box_held() {
    let (mut fake, mut app, window, pane, outer, started) = floating(Config::default());
    let margin = margin(&fake, window);
    let floated = room_of(&app, window, pane);
    // It comes, half-way in: its drawings in a group, its frame then what
    // its box holds.
    let (away, rest) = (Transform::away(outer), Transform::rest(outer));
    app.animate_pane(&mut fake, window, pane, (away, rest), PACE);
    let turn = started + PACE.lasts / 2;
    frame_at(&mut fake, &mut app, window, turn);
    let half = away.toward(rest, 0.5);
    assert_eq!(groups(&app, window).0, [half.group(outer, margin).unwrap()]);
    let last = held_of(&app, window, pane);
    let frame = frame_of(&app, window, pane);
    let [inside] = &in_groups(&app, window)[..] else {
        panic!("{:?}", groups(&app, window));
    };
    assert_eq!(inside[..], [&frame[..], &last[..]].concat()[..]);
    // The splits take it then: a picture of what its box held alone, and
    // its frame drawn anew, both from how the pane showed, half clear and
    // small, on their way to its room.
    super::floating::command(&mut fake, &mut app, DOCK_PANE);
    fake.send(&mut app, window, WindowEvent::Frame);
    let room = split_room(&fake, &app, window, pane);
    let kept = picture_of(&app, &last, floated.held());
    let held = |shows: Transform| shows.held(floated.held(), outer, floated.inset()).unwrap();
    assert_eq!(
        groups(&app, window).0,
        [half.frame(margin).unwrap(), held(half)]
    );
    assert_eq!(in_groups(&app, window), [frame, vec![kept.clone()]]);
    let opens = tile_of(&app, window, pane);
    assert_eq!(covers(&app, window, opens).len(), 1);
    let between = half.toward(Transform::filling(room), motion::COMES.curve.at(0.5));
    assert!(between.fills && between.opacity > 0.5 && between.opacity < 1.0);
    frame_at(&mut fake, &mut app, window, turn + motion::COMES.lasts / 2);
    assert_eq!(
        groups(&app, window).0,
        [between.frame(margin).unwrap(), held(between)]
    );
    assert_eq!(boxes(&app, window), [between.room]);
    // In its room, whole, it blends into the pane there.
    let there = turn + motion::COMES.lasts;
    frame_at(&mut fake, &mut app, window, there);
    assert_eq!(groups(&app, window).0, [held(Transform::filling(room))]);
    assert_eq!(boxes(&app, window), [room]);
    assert_eq!(covers(&app, window, room), []);
    frame_at(&mut fake, &mut app, window, there + motion::BLENDS.lasts);
    assert_eq!(groups(&app, window).0, []);
    assert!(!moving(&app, window));
    assert_eq!(let_go(&app), [id_of(&kept)]);
}

#[test]
fn a_pane_docked_over_a_tab_of_cards_goes_as_a_picture_of_what_its_box_held() {
    // Two panes in the splits, of cards, whose edges the frame draws
    // under the floating panes, and a floating pane over them.
    let (mut fake, mut app, window, docked, _, started) = floating(Config::default());
    app.animates = false;
    super::floating::command(&mut fake, &mut app, DOCK_PANE);
    assert_eq!(app.focused(window), Some(docked));
    super::floating::command(&mut fake, &mut app, NEW_FLOATING);
    let pane = app.focused(window).unwrap();
    until_shown(&mut fake, &mut app, window, pane, "ready");
    frames_until_drawn(&mut fake, &mut app, window);
    app.animates = true;
    assert_eq!(app.windows[&window].cards.len(), 2);
    let floated = room_of(&app, window, pane);
    let outer = floated.outer;
    // Its drawings after the cards' edges, in the list: its frame, then
    // what its box holds.
    let last = held_of(&app, window, pane);
    let frame = frame_of(&app, window, pane);
    let own = [&frame[..], &last[..]].concat();
    assert_eq!(drawings(&app, window, pane), own);
    let corners = |item: &Item| matches!(item, Item::Shapes(shapes) if shapes.iter().any(|shape| shape.mark == Some(lokyr_render_core::Mark::Corners)));
    let shown = app.windows[&window].shown.as_ref().unwrap();
    let edges = shown.items.iter().position(corners).expect("the edges");
    assert!(Some(edges) < place(&app, window, &own));
    // The splits take it: its frame drawn anew, and a picture of what its
    // box held, over its room there, which waits for it among the cards.
    super::floating::command(&mut fake, &mut app, DOCK_PANE);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(app.windows[&window].cards.len(), 3);
    let room = split_room(&fake, &app, window, pane);
    let kept = picture_of(&app, &last, floated.held());
    let held = |shows: Transform| shows.held(floated.held(), outer, floated.inset()).unwrap();
    assert_eq!(groups(&app, window).0, [held(Transform::filling(outer))]);
    assert_eq!(in_groups(&app, window), [vec![kept.clone()]]);
    assert!(holds(&app, window, &frame));
    assert_eq!(boxes(&app, window), [outer]);
    let opens = tile_of(&app, window, pane);
    assert_eq!(covers(&app, window, opens).len(), 1);
    // In its room, it blends into the pane there, and its picture goes.
    let there = started + motion::COMES.lasts;
    frame_at(&mut fake, &mut app, window, there);
    assert_eq!(boxes(&app, window), [room]);
    assert_eq!(covers(&app, window, room), []);
    frame_at(&mut fake, &mut app, window, there + motion::BLENDS.lasts);
    assert_eq!(groups(&app, window).0, []);
    assert_eq!(pictures(&app, window), []);
    assert!(!moving(&app, window));
    assert_eq!(let_go(&app), [id_of(&kept)]);
}

#[test]
fn a_popup_comes_as_it_opens_and_goes_as_its_command_ends() {
    let (mut fake, mut app, window, started) = at_rest(Config::default());
    app.popup_shell = Some(std::path::PathBuf::from("/bin/sh"));
    let margin = margin(&fake, window);
    let split = app.focused(window).unwrap();
    let args = super::floating::popup_of("echo popup-ready; read line", &[]);
    app.run(&mut fake, POPUP, args);
    let popup = app.focused(window).unwrap();
    assert!(app.workspace.is_popup(popup));
    fake.send(&mut app, window, WindowEvent::Frame);
    let outer = box_of(&app, window, popup);
    assert_eq!(
        groups(&app, window).0,
        [Transform::away(outer).group(outer, margin).unwrap()]
    );
    until_shown(&mut fake, &mut app, window, popup, "popup-ready");
    let rested = started + motion::COMES.lasts;
    frame_at(&mut fake, &mut app, window, rested);
    frames_until_drawn(&mut fake, &mut app, window);
    assert_eq!(groups(&app, window).0, []);
    // Its command's end closes it: it goes, of its last screen.
    fake.send(&mut app, window, typed(KeyCode::Enter, "\r", false));
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(popup).is_none() && app.windows[&window].floating_rooms.is_empty()
    });
    assert_eq!(app.focused(window), Some(split));
    frame_at(&mut fake, &mut app, window, rested + motion::GOES.lasts / 2);
    assert_eq!(
        groups(&app, window).0,
        [going(outer, 0.5).group(outer, margin).unwrap()]
    );
    let [(picture, _, list)] = made(&app) else {
        panic!("{} made", made(&app).len());
    };
    assert!(list.items.iter().any(|item| matches!(item, Item::Cells(_))));
    assert_eq!(in_groups(&app, window), [pictures(&app, window)]);
    assert_eq!(id_of(&pictures(&app, window)[0]), *picture);
    frame_at(&mut fake, &mut app, window, rested + motion::GOES.lasts);
    assert_eq!(groups(&app, window).0, []);
    assert!(!moving(&app, window));
}

#[test]
fn a_plugin_s_popup_that_waits_for_the_keyboard_comes_as_it_shows() {
    let (mut fake, mut app, window) = super::floating::with_popper_drawn(reader(""));
    frames_until_drawn(&mut fake, &mut app, window);
    let started = Instant::now();
    app.motion_clock.set(started);
    app.animates = true;
    let margin = margin(&fake, window);
    let split = app.focused(window).unwrap();
    // Right after a key, it shows in front of no keyboard, and comes.
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    app.run(&mut fake, "popper.open", Args::new());
    let popup = super::floating::front_popup(&app, window).unwrap();
    assert_eq!(app.focused(window), Some(split));
    fake.send(&mut app, window, WindowEvent::Frame);
    let outer = box_of(&app, window, popup);
    assert_eq!(
        groups(&app, window).0,
        [Transform::away(outer).group(outer, margin).unwrap()]
    );
    // The keys go on to the split pane meanwhile.
    fake.send(&mut app, window, typed(KeyCode::KeyB, "b", false));
    until_shown(&mut fake, &mut app, window, split, "ab");
    assert_eq!(app.focused(window), Some(split));
    frame_at(&mut fake, &mut app, window, started + motion::COMES.lasts);
    assert_eq!(groups(&app, window).0, []);
}

#[test]
fn nothing_comes_nor_goes_across_tabs_in_a_hidden_window_or_where_nothing_animates() {
    // Another tab's floating pane, as its tab shows: at rest at once.
    let (mut fake, mut app, window, pane, _, _) = floating(Config::default());
    let shown = app.windows[&window].window;
    let first = app.workspace.window(shown).unwrap().active_tab();
    let grid = app.pane(window).grid();
    let other = app.spawn_pane(
        &fake,
        &idle(),
        &Environment::default(),
        grid,
        &lokyr_vt_core::terminal::Colors::default(),
    );
    let second = app.workspace.open_tab(shown, other, 1).unwrap();
    app.workspace.activate_tab(second);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(app.windows[&window].floating_rooms.is_empty());
    assert!(!moving(&app, window) && pictures(&app, window).is_empty());
    app.workspace.activate_tab(first);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(app.windows[&window].floating_rooms.len(), 1);
    assert_eq!(groups(&app, window).0, []);
    assert!(!moving(&app, window));
    // A window that was hidden shows its panes as they are: one closed
    // meanwhile is gone, one opened is there.
    fake.send(&mut app, window, WindowEvent::Occluded(true));
    app.close_pane(&mut fake, window, pane);
    super::floating::command(&mut fake, &mut app, NEW_FLOATING);
    fake.send(&mut app, window, WindowEvent::Occluded(false));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(app.windows[&window].floating_rooms.len(), 1);
    assert_eq!(groups(&app, window).0, []);
    assert!(!moving(&app, window));
    assert!(pictures(&app, window).is_empty() && made(&app).is_empty());
    // A frame of another size, of another scale or of other fonts than
    // the one that the surface shows: a pane closed before it is gone at
    // once, as its last drawings are of other places and glyphs.
    let changes: [fn(&mut crate::window::Shown); 3] = [
        |shown| shown.pixels.0 += 1,
        |shown| shown.scale /= 2.0,
        |shown| shown.fonts += 1,
    ];
    for (index, change) in changes.into_iter().enumerate() {
        let (mut fake, mut app, window, pane, _, _) = floating(Config::default());
        let state = app.windows.get_mut(&window).unwrap();
        change(state.shown.as_mut().expect("a frame"));
        app.close_pane(&mut fake, window, pane);
        fake.send(&mut app, window, WindowEvent::Frame);
        assert!(pictures(&app, window).is_empty(), "{index}");
        assert!(made(&app).is_empty(), "{index}");
        assert!(!moving(&app, window), "{index}");
    }
    // Where the system reduces motion, or the config's key is off, a new
    // one shows at once and a closed one goes at once.
    for reduce in [true, false] {
        let mut config = Config::default();
        config.window.animations = reduce;
        let (mut fake, mut app, window, _) = at_rest(config);
        fake.set_reduce_motion(reduce);
        super::floating::command(&mut fake, &mut app, NEW_FLOATING);
        fake.send(&mut app, window, WindowEvent::Frame);
        let pane = app.focused(window).unwrap();
        assert_eq!(groups(&app, window).0, [], "{reduce}");
        assert!(!moving(&app, window), "{reduce}");
        until_shown(&mut fake, &mut app, window, pane, "ready");
        frames_until_drawn(&mut fake, &mut app, window);
        app.close_pane(&mut fake, window, pane);
        fake.send(&mut app, window, WindowEvent::Frame);
        assert!(pictures(&app, window).is_empty(), "{reduce}");
        assert!(made(&app).is_empty(), "{reduce}");
        assert!(!moving(&app, window), "{reduce}");
    }
}

#[test]
fn a_pane_s_blinking_text_shows_in_its_grid_while_the_pane_animates() {
    let program = shell("printf '\\033[5mblink\\033[0m'; read line");
    let (mut fake, mut app, window) = super::scrollbars::drawn(Config::default(), program);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    super::floating::command(&mut fake, &mut app, NEW_FLOATING);
    let pane = app.focused(window).unwrap();
    until_shown(&mut fake, &mut app, window, pane, "blink");
    frames_until_drawn(&mut fake, &mut app, window);
    let started = Instant::now();
    app.motion_clock.set(started);
    app.animates = true;
    app.layers = true;
    // At rest, its layer blinks it, and the grid hides it.
    let blinks = |fake: &mut Fake, app: &mut App| {
        let (shown, blink) = app.text_blink(fake, window, Instant::now());
        (shown, blink.is_some())
    };
    assert_eq!(blinks(&mut fake, &mut app), (false, true));
    // While its pane animates, the grid shows it, of no layer over it.
    let outer = box_of(&app, window, pane);
    let ways = (Transform::away(outer), Transform::rest(outer));
    app.animate_pane(&mut fake, window, pane, ways, PACE);
    assert_eq!(blinks(&mut fake, &mut app), (true, false));
    // In its place, its layer again.
    frame_at(&mut fake, &mut app, window, started + PACE.lasts);
    assert_eq!(blinks(&mut fake, &mut app), (false, true));
}

/// Splits `of`, a new pane of an idle shell at its right, or below it,
/// which takes the keyboard, and draws `window`'s frame of it: the new
/// pane.
pub(super) fn split(
    fake: &mut Fake,
    app: &mut App,
    window: WindowId,
    of: PaneId,
    direction: Direction,
) -> PaneId {
    split_of(fake, app, window, (of, direction), &idle())
}

/// Splits `of` as [`split`] does, the new pane running `program`.
fn split_of(
    fake: &mut Fake,
    app: &mut App,
    window: WindowId,
    (of, direction): (PaneId, Direction),
    program: &Program,
) -> PaneId {
    let grid = app.pane(window).grid();
    let pane = app.spawn_pane(
        fake,
        program,
        &Environment::default(),
        grid,
        &lokyr_vt_core::terminal::Colors::default(),
    );
    let new = app
        .workspace
        .split(of, direction, pane, Side::Second)
        .unwrap();
    app.workspace.focus_pane(new);
    fake.send(app, window, WindowEvent::Frame);
    new
}

/// An app as [`at_rest`]'s, of two panes side by side, plain or as cards,
/// both at rest, the second with the keyboard: the app, its window, the
/// panes and the clock's time.
pub(super) fn two_at_rest(plain: bool) -> (Fake, App, WindowId, (PaneId, PaneId), Instant) {
    let (mut fake, mut app, window, started) = at_rest(Config::default());
    app.animates = false;
    if plain {
        super::panes::look_plain(&mut fake, &mut app, window, true);
    }
    let a = app.focused(window).unwrap();
    let b = split(&mut fake, &mut app, window, a, Direction::Horizontal);
    until_shown(&mut fake, &mut app, window, b, "ready");
    run_until(&mut fake, &mut app, |_, app| {
        let settled = |pane: PaneId| {
            let pane = app.workspace.pane(pane);
            pane.is_some_and(|pane| pane.answer_due().is_none() && pane.told() == pane.grid())
        };
        settled(a) && settled(b)
    });
    frames_until_drawn(&mut fake, &mut app, window);
    assert_eq!(app.windows[&window].cards.is_empty(), plain);
    app.animates = true;
    (fake, app, window, (a, b), started)
}

/// The rooms that the panes of the splits show in, in the window's last
/// frame.
fn tiles(app: &App, window: WindowId) -> Vec<(PaneId, Rect)> {
    app.windows[&window].tiles.clone()
}

/// The grids that the window's last frame laid its panes out of.
fn grids(app: &App, window: WindowId) -> Vec<Grid> {
    let views = &app.windows[&window].views;
    views.iter().map(|view| view.grid).collect()
}

/// What the window's last frame draws within the clip of `room`, a pane's
/// that draws apart from the others, and the drawing before it, its box.
pub(super) fn within(app: &App, window: WindowId, room: Rect) -> (Item, Vec<Item>) {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    let clip = Item::PushClip(room);
    let at = shown.items.iter().position(|item| *item == clip);
    let at = at.unwrap_or_else(|| panic!("no clip of {room:?}"));
    let mut depth = 0;
    let mut held = Vec::new();
    for item in &shown.items[at + 1..] {
        match item {
            Item::PushClip(_) => depth += 1,
            Item::PopClip if depth == 0 => break,
            Item::PopClip => depth -= 1,
            _ => {}
        }
        held.push(item.clone());
    }
    (shown.items[at - 1].clone(), held)
}

/// Runs the app, its clock still, until the panes of the splits of
/// `window` have each the header that the others have, or none, as a pane
/// that was alone takes its own a turn after its tab's second pane: the
/// grids that its frame lays them out of then.
fn headed(fake: &mut Fake, app: &mut App, window: WindowId) -> Vec<Grid> {
    run_until(fake, app, |_, app| {
        let state = &app.windows[&window];
        let shows = |pane: PaneId| {
            let header = lokyr_kernel::plugins::ui::ViewId::PaneHeader(pane.into());
            let mut views = state.chrome.iter();
            views.any(|view| view.view == header && view.shows())
        };
        let mut headers = state.split_rooms.iter().map(|&(pane, _)| shows(pane));
        let first = headers.next();
        headers.all(|header| Some(header) == first)
    });
    fake.send(app, window, WindowEvent::Frame);
    grids(app, window)
}

/// Runs the app, its clock still, until the program of each pane of
/// `window` was told the grid that its frame lays the pane out of, as a
/// resize tells it at its pace: the grids that they were told.
fn taken(fake: &mut Fake, app: &mut App, window: WindowId) -> Vec<Grid> {
    let told = |app: &App| -> Vec<Grid> {
        let views = app.windows[&window].views.iter();
        views
            .filter_map(|view| app.workspace.pane(view.pane))
            .map(lokyr_kernel::workspace::Pane::told)
            .collect()
    };
    run_until_or(
        fake,
        app,
        |_, app| told(app) == grids(app, window),
        |app| format!("{:?} told of {:?}", told(app), grids(app, window)),
    );
    told(app)
}

/// How many drawings of the window's last frame are the edges of cards,
/// the first of them the card's of `room`: its own, of a pane that draws
/// apart from the others.
fn edged(app: &App, window: WindowId, room: Rect) -> usize {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    let edges = |item: &&Item| {
        matches!(item, Item::Shapes(shapes) if shapes.first().is_some_and(|shape| {
            shape.rect == room && shape.mark == Some(lokyr_render_core::Mark::Corners)
        }))
    };
    shown.items.iter().filter(edges).count()
}

/// How many shapes of the window's last frame are the corners of the card
/// of `room`.
fn cornered(app: &App, window: WindowId, room: Rect) -> usize {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    let shapes = shown.items.iter().filter_map(|item| match item {
        Item::Shapes(shapes) => Some(shapes),
        _ => None,
    });
    let corners = shapes
        .flatten()
        .filter(|shape| shape.rect == room && shape.mark == Some(lokyr_render_core::Mark::Corners));
    corners.count()
}

/// A rectangle's right edge.
fn right(room: Rect) -> i32 {
    room.x + i32::try_from(room.width).unwrap()
}

/// How a new pane of the splits shows, a share `part` of its time in, as
/// its room goes from `opens` to `room`.
fn opening(opens: Rect, room: Rect, part: f32) -> Transform {
    let small = Transform {
        room: opens,
        fills: true,
        opacity: 0.0,
        scale: motion::SMALL,
    };
    small.toward(Transform::filling(room), motion::COMES.curve.at(part))
}

#[test]
fn a_split_slides_its_pane_s_edge_as_the_new_pane_comes_in_the_room_that_opens() {
    for plain in [false, true] {
        let (mut fake, mut app, window, started) = at_rest(Config::default());
        if plain {
            super::panes::look_plain(&mut fake, &mut app, window, true);
            frames_until_drawn(&mut fake, &mut app, window);
        }
        let margin = margin(&fake, window);
        let a = app.focused(window).unwrap();
        let whole = tile_of(&app, window, a);
        let columns = app.workspace.pane(a).unwrap().grid().columns;
        let b = split(&mut fake, &mut app, window, a, Direction::Horizontal);
        assert_eq!(app.windows[&window].cards.is_empty(), plain);
        // The layout has their rooms at once, and each pane its grid
        // there, which its program is told.
        let (to_a, to_b) = (
            split_room(&fake, &app, window, a),
            split_room(&fake, &app, window, b),
        );
        assert!(to_a.width < whole.width && right(to_a) < to_b.x);
        let first = grids(&app, window);
        assert!(first[0].columns <= columns / 2 && first[1].columns <= columns / 2);
        // The first shows in the room that it had, and the new one's opens
        // at its far edge, of no width yet: clear and small, in a group.
        let opens = Rect {
            x: right(to_b),
            width: 0,
            ..to_b
        };
        assert_eq!(tiles(&app, window), [(a, whole), (b, opens)]);
        let comes = |part: f32| opening(opens, to_b, part).frame(margin).unwrap();
        assert_eq!(groups(&app, window).0, [comes(0.0)]);
        assert!(moving(&app, window) && asked(&fake, window));
        // The first's box takes its room, and its cells are cut where the
        // room ends.
        let cells = |item: &Item| matches!(item, Item::Cells(_));
        let (boxed, held) = within(&app, window, whole);
        assert_eq!(covers(&app, window, whole), [shape_of(&boxed)]);
        assert_eq!(held.iter().filter(|item| cells(item)).count(), 1);
        // No pane's cells draw but within its room.
        let shown = app.windows[&window].shown.as_ref().unwrap();
        assert_eq!(shown.items.iter().filter(|item| cells(item)).count(), 2);
        let (_, held) = within(&app, window, opens);
        assert_eq!(held.iter().filter(|item| cells(item)).count(), 1);
        // Each card's edges round its room as it is.
        let edges = usize::from(!plain);
        assert_eq!(edged(&app, window, whole), edges);
        assert_eq!(edged(&app, window, opens), edges);
        // Their headers, where they have them, are theirs a turn later
        // at most, and the grids are those of the slide's end from then
        // on.
        let told = headed(&mut fake, &mut app, window);
        assert_eq!(told[0].columns, first[0].columns);
        assert_eq!(told[1], first[1]);
        assert_eq!(taken(&mut fake, &mut app, window), told);
        // Half-way: the first's edge and the new one's go together, the
        // divider's line, or the cards' gap, between them.
        let half = started + motion::COMES.lasts / 2;
        frame_at(&mut fake, &mut app, window, half);
        let (at_a, at_b) = (slid(whole, to_a, 0.5), slid(opens, to_b, 0.5));
        assert_eq!(tiles(&app, window), [(a, at_a), (b, at_b)]);
        assert!(at_a.width > to_a.width && at_a.width < whole.width);
        assert!(right(at_a) <= at_b.x && at_b.x - right(at_a) <= to_b.x - right(to_a));
        assert_eq!(right(at_b), right(to_b));
        assert_eq!(groups(&app, window).0, [comes(0.5)]);
        assert_eq!(grids(&app, window), told);
        assert_eq!(taken(&mut fake, &mut app, window), told);
        assert_eq!(covers(&app, window, at_a).len(), 1);
        assert_eq!(edged(&app, window, at_a), edges);
        assert_eq!(edged(&app, window, at_b), edges);
        if plain {
            let scale = fake.window(window).unwrap().size.scale;
            let lines = super::panes::rects_of(&app, window, "pane.divider");
            let [line] = lines[..] else {
                panic!("{lines:?}");
            };
            assert_eq!((line.x, line.width), (right(at_a), scale.round() as u32));
            assert_eq!((line.y, line.height), (whole.y, whole.height));
        }
        // At the end, both at rest in their rooms, of the grids that they
        // were told at first.
        frame_at(&mut fake, &mut app, window, started + motion::COMES.lasts);
        assert_eq!(tiles(&app, window), [(a, to_a), (b, to_b)]);
        assert_eq!(groups(&app, window).0, []);
        assert_eq!(grids(&app, window), told);
        assert_eq!(taken(&mut fake, &mut app, window), told);
        assert_eq!(covers(&app, window, to_a), []);
        assert!(!moving(&app, window));
        if plain {
            let lines = super::panes::rects_of(&app, window, "pane.divider");
            let dividers = &app.windows[&window].dividers;
            assert_eq!(lines, [dividers[0].line]);
            assert_eq!(lines[0].x, right(to_a));
        }
        until_shown(&mut fake, &mut app, window, b, "ready");
        frames_until_drawn(&mut fake, &mut app, window);
        assert!(made(&app).is_empty());
    }
}

/// The one shape of a drawing of shapes.
fn shape_of(item: &Item) -> lokyr_render_core::Shape {
    let Item::Shapes(shapes) = item else {
        panic!("{item:?}");
    };
    let [shape] = shapes[..] else {
        panic!("{shapes:?}");
    };
    shape
}

/// The drawings of the panes of the splits in the window's last frame,
/// which a picture of a room of theirs is made of: what draws before the
/// floating panes, and the views over them.
fn splits_of(app: &App, window: WindowId) -> Vec<Item> {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    [
        &shown.items[..shown.splits],
        &shown.items[shown.views.clone()],
    ]
    .concat()
}

/// Where the window's last frame has `item`, the first of them.
fn at(app: &App, window: WindowId, item: &Item) -> usize {
    place(app, window, std::slice::from_ref(item)).unwrap_or_else(|| panic!("no {item:?}"))
}

/// The room that holds `rooms`, and `gap` round it.
fn around(rooms: &[Rect], gap: u32) -> Rect {
    let reach = i32::try_from(gap).unwrap();
    let bottom = |room: &Rect| room.y + i32::try_from(room.height).unwrap();
    let left = rooms.iter().map(|room| room.x).min().unwrap() - reach;
    let top = rooms.iter().map(|room| room.y).min().unwrap() - reach;
    let right = rooms.iter().map(|room| right(*room)).max().unwrap() + reach;
    let bottom = rooms.iter().map(bottom).max().unwrap() + reach;
    Rect {
        x: left,
        y: top,
        width: u32::try_from(right - left).unwrap(),
        height: u32::try_from(bottom - top).unwrap(),
    }
}

/// The tab that `window` shows.
fn tab_of(app: &App, window: WindowId) -> lokyr_kernel::workspace::TabId {
    let shown = app.workspace.window(app.windows[&window].window);
    shown.expect("its window").active_tab()
}

/// The gap between the cards of `window`, and round them, in pixels: none
/// of plain panes.
fn gap_of(fake: &Fake, window: WindowId, plain: bool) -> u32 {
    let scale = fake.window(window).unwrap().size.scale;
    if plain {
        0
    } else {
        lokyr_ui_core::cards::gap(scale)
    }
}

#[test]
fn a_closed_pane_of_the_splits_goes_as_a_picture_as_the_other_s_edge_slides_over_its_room() {
    for plain in [false, true] {
        let (mut fake, mut app, window, (a, b), started) = two_at_rest(plain);
        let (was_a, was_b) = (tile_of(&app, window, a), tile_of(&app, window, b));
        let last = splits_of(&app, window);
        // What the picture is of: both panes' cells, and, of cards, their
        // edges and their headers, which draw after the splits' other
        // drawings in a tab of no floating pane.
        let cells = |item: &&Item| matches!(item, Item::Cells(_));
        assert_eq!(last.iter().filter(cells).count(), 2);
        if !plain {
            let shown = app.windows[&window].shown.as_ref().unwrap();
            let edges = |item: &Item| {
                matches!(item, Item::Shapes(shapes) if shapes.first().is_some_and(|shape| {
                    shape.rect == was_a && shape.mark == Some(lokyr_render_core::Mark::Corners)
                }))
            };
            assert!(shown.items[..shown.splits].iter().any(edges));
            let headers = &shown.items[shown.views.clone()];
            assert!(headers.iter().any(|item| matches!(item, Item::Glyphs(_))));
        }
        app.close_pane(&mut fake, window, b);
        fake.send(&mut app, window, WindowEvent::Frame);
        assert!(app.workspace.pane(b).is_none());
        let whole = split_room(&fake, &app, window, a);
        assert!(whole.width > was_a.width + was_b.width);
        // It goes as a picture of its room as the last frame drew it,
        // whole at first, under the other's drawings, which show in the
        // room that they had.
        let ghost = picture_of(&app, &last, was_b);
        assert_eq!(pictures(&app, window), std::slice::from_ref(&ghost));
        assert_eq!(groups(&app, window).0, []);
        assert_eq!(tiles(&app, window), [(a, was_a)]);
        assert!(at(&app, window, &ghost) < at(&app, window, &Item::PushClip(was_a)));
        assert_eq!(covers(&app, window, was_a).len(), 1);
        // A tab of cards shows them until the slide's end, though of one
        // pane.
        assert_eq!(app.windows[&window].cards.is_empty(), plain);
        assert!(moving(&app, window) && asked(&fake, window));
        // Half-way: the other's edge over its room, and its picture half
        // gone.
        frame_at(
            &mut fake,
            &mut app,
            window,
            started + motion::GOES.lasts / 2,
        );
        let at_a = slid(was_a, whole, 0.5);
        assert_eq!(tiles(&app, window), [(a, at_a)]);
        assert!(at_a.width > was_a.width && at_a.width < whole.width);
        assert_eq!(pictures(&app, window), std::slice::from_ref(&ghost));
        let goes = going(was_b, 0.5).group(was_b, 0).unwrap();
        assert_eq!(groups(&app, window).0, [goes]);
        assert_eq!(app.windows[&window].cards.is_empty(), plain);
        if plain {
            // The divider's line along the edge that slides.
            let lines = super::panes::rects_of(&app, window, "pane.divider");
            assert_eq!(lines.len(), 1);
            assert_eq!(lines[0].x, right(at_a));
        }
        // At the end, the other alone in the tab's room, as a tab of one
        // pane shows it, and the picture let go.
        frame_at(&mut fake, &mut app, window, started + motion::GOES.lasts);
        assert_eq!(tiles(&app, window), [(a, whole)]);
        assert_eq!(pictures(&app, window), []);
        assert_eq!(groups(&app, window).0, []);
        assert_eq!(covers(&app, window, whole), []);
        assert!(app.windows[&window].cards.is_empty());
        assert_eq!(let_go(&app), [id_of(&ghost)]);
        assert!(!moving(&app, window));
        if plain {
            assert_eq!(super::panes::rects_of(&app, window, "pane.divider"), []);
        }
    }
}

#[test]
fn a_zoom_slides_its_pane_to_the_tab_s_room_over_the_others_which_fade_as_one_and_back() {
    for plain in [false, true] {
        let (mut fake, mut app, window, (a, b), started) = two_at_rest(plain);
        let margin = margin(&fake, window);
        let (was_a, was_b) = (tile_of(&app, window, a), tile_of(&app, window, b));
        let last = splits_of(&app, window);
        let tab = tab_of(&app, window);
        assert!(app.workspace.zoom(tab, Some(a)));
        fake.send(&mut app, window, WindowEvent::Frame);
        let whole = split_room(&fake, &app, window, a);
        assert!(whole.width > was_a.width + was_b.width);
        // The others fade as one picture of the splits' whole room, their
        // gap and their divider with them, under the zoomed pane, which
        // shows in the room that it had.
        let all = around(&[was_a, was_b], gap_of(&fake, window, plain));
        let ghost = picture_of(&app, &last, all);
        assert_eq!(pictures(&app, window), std::slice::from_ref(&ghost));
        assert_eq!(groups(&app, window).0, []);
        assert_eq!(tiles(&app, window), [(a, was_a)]);
        assert!(at(&app, window, &ghost) < at(&app, window, &Item::PushClip(was_a)));
        assert!(moving(&app, window) && asked(&fake, window));
        let fades = |part: f32| {
            let rest = Transform::rest(all);
            let clear = Transform {
                opacity: 0.0,
                ..rest
            };
            rest.toward(clear, motion::GOES.curve.at(part))
        };
        let half = motion::COMES.lasts / 2;
        frame_at(&mut fake, &mut app, window, started + half);
        assert_eq!(tiles(&app, window), [(a, slid(was_a, whole, 0.5))]);
        assert_eq!(groups(&app, window).0, [fades(0.5).group(all, 0).unwrap()]);
        let zoomed = started + motion::COMES.lasts;
        frame_at(&mut fake, &mut app, window, zoomed);
        assert_eq!(tiles(&app, window), [(a, whole)]);
        assert_eq!(pictures(&app, window), []);
        assert_eq!(groups(&app, window).0, []);
        assert_eq!(let_go(&app), [id_of(&ghost)]);
        assert!(!moving(&app, window));
        // And back: the others show where they are, clear at first, under
        // the pane that was zoomed, whose edges slide back to its room.
        assert!(app.workspace.zoom(tab, None));
        fake.send(&mut app, window, WindowEvent::Frame);
        assert_eq!(tiles(&app, window), [(a, whole), (b, was_b)]);
        let shows = |part: f32| {
            let there = Transform::filling(was_b);
            let clear = Transform {
                opacity: 0.0,
                ..there
            };
            clear.toward(there, motion::COMES.curve.at(part))
        };
        let comes = shows(0.0).frame(margin).unwrap();
        assert_eq!(groups(&app, window).0, std::slice::from_ref(&comes));
        assert!(at(&app, window, &comes) < at(&app, window, &Item::PushClip(whole)));
        assert_eq!(pictures(&app, window), []);
        assert_eq!(app.windows[&window].cards.is_empty(), plain);
        frame_at(&mut fake, &mut app, window, zoomed + half);
        let at_a = slid(whole, was_a, 0.5);
        assert_eq!(tiles(&app, window), [(a, at_a), (b, was_b)]);
        let comes = shows(0.5).frame(margin).unwrap();
        assert_eq!(groups(&app, window).0, std::slice::from_ref(&comes));
        assert!(at(&app, window, &comes) < at(&app, window, &Item::PushClip(at_a)));
        frame_at(&mut fake, &mut app, window, zoomed + motion::COMES.lasts);
        assert_eq!(tiles(&app, window), [(a, was_a), (b, was_b)]);
        assert_eq!(groups(&app, window).0, []);
        assert!(!moving(&app, window));
        assert_eq!(made(&app).len(), 1);
    }
}

#[test]
fn a_zoom_undone_mid_way_brings_the_others_back_from_how_their_picture_showed() {
    let (mut fake, mut app, window, (a, b), started) = two_at_rest(false);
    let margin = margin(&fake, window);
    let (was_a, was_b) = (tile_of(&app, window, a), tile_of(&app, window, b));
    let tab = tab_of(&app, window);
    assert!(app.workspace.zoom(tab, Some(a)));
    fake.send(&mut app, window, WindowEvent::Frame);
    let whole = split_room(&fake, &app, window, a);
    let turn = started + motion::COMES.lasts / 2;
    frame_at(&mut fake, &mut app, window, turn);
    let [ghost] = &pictures(&app, window)[..] else {
        panic!("{:?}", pictures(&app, window));
    };
    let ghost = id_of(ghost);
    let [Item::PushGroup { opacity, .. }] = groups(&app, window).0[..] else {
        panic!("{:?}", groups(&app, window));
    };
    assert!(opacity > 0.0 && opacity < 1.0);
    let at_a = slid(was_a, whole, 0.5);
    // Undone: the picture goes at once, and the other pane shows in its
    // room as clear as the picture was; the pane that was zoomed goes back
    // from where it shows, over it.
    assert!(app.workspace.zoom(tab, None));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(pictures(&app, window), []);
    assert_eq!(let_go(&app), [ghost]);
    assert_eq!(tiles(&app, window), [(a, at_a), (b, was_b)]);
    let there = Transform::filling(was_b);
    let from = Transform { opacity, ..there };
    let comes = from.frame(margin).unwrap();
    assert_eq!(groups(&app, window).0, std::slice::from_ref(&comes));
    assert!(at(&app, window, &comes) < at(&app, window, &Item::PushClip(at_a)));
    let part = motion::COMES.curve.at(0.5);
    frame_at(&mut fake, &mut app, window, turn + motion::COMES.lasts / 2);
    let back = Transform::filling(at_a).toward(Transform::filling(was_a), part);
    assert_eq!(tiles(&app, window), [(a, back.room), (b, was_b)]);
    let comes = from.toward(there, part).frame(margin).unwrap();
    assert_eq!(groups(&app, window).0, [comes]);
    frame_at(&mut fake, &mut app, window, turn + motion::COMES.lasts);
    assert_eq!(tiles(&app, window), [(a, was_a), (b, was_b)]);
    assert_eq!(groups(&app, window).0, []);
    assert!(!moving(&app, window));
    assert_eq!(made(&app).len(), 1);
}

#[test]
fn a_second_split_while_the_first_slides_goes_on_from_where_each_pane_shows() {
    let (mut fake, mut app, window, started) = at_rest(Config::default());
    let margin = margin(&fake, window);
    let a = app.focused(window).unwrap();
    let whole = tile_of(&app, window, a);
    let b = split(&mut fake, &mut app, window, a, Direction::Horizontal);
    let (to_a, was_b) = (
        split_room(&fake, &app, window, a),
        split_room(&fake, &app, window, b),
    );
    let opens = Rect {
        x: right(was_b),
        width: 0,
        ..was_b
    };
    headed(&mut fake, &mut app, window);
    let turn = started + motion::COMES.lasts / 2;
    frame_at(&mut fake, &mut app, window, turn);
    let (at_a, mid) = (slid(whole, to_a, 0.5), opening(opens, was_b, 0.5));
    assert_eq!(tiles(&app, window), [(a, at_a), (b, mid.room)]);
    // The new pane split in its turn, below it, while both slide still:
    // each has the grid of its room at the end at once.
    let c = split(&mut fake, &mut app, window, b, Direction::Vertical);
    let (to_b, to_c) = (
        split_room(&fake, &app, window, b),
        split_room(&fake, &app, window, c),
    );
    assert_eq!(split_room(&fake, &app, window, a), to_a);
    assert!(to_b.height < was_b.height / 2 + 1 && to_c.y > to_b.y);
    let told = grids(&app, window);
    assert!(told[1].rows < told[0].rows && told[2].rows < told[0].rows);
    // The first goes on as it went; the second from how it shows, half
    // clear, to its new room; the third comes in the room that opens
    // below it.
    let below = Rect {
        y: to_c.y + i32::try_from(to_c.height).unwrap(),
        height: 0,
        ..to_c
    };
    assert_eq!(tiles(&app, window), [(a, at_a), (b, mid.room), (c, below)]);
    assert_eq!(
        groups(&app, window).0,
        [
            mid.frame(margin).unwrap(),
            opening(below, to_c, 0.0).frame(margin).unwrap()
        ]
    );
    let told = headed(&mut fake, &mut app, window);
    assert_eq!(taken(&mut fake, &mut app, window), told);
    // A half of their time later, the first is in its room, at rest.
    let part = motion::COMES.curve.at(0.5);
    frame_at(&mut fake, &mut app, window, started + motion::COMES.lasts);
    let at_b = mid.toward(Transform::filling(to_b), part);
    let at_c = opening(below, to_c, 0.5);
    assert_eq!(
        tiles(&app, window),
        [(a, to_a), (b, at_b.room), (c, at_c.room)]
    );
    assert_eq!(
        groups(&app, window).0,
        [at_b.frame(margin).unwrap(), at_c.frame(margin).unwrap()]
    );
    assert!(!holds(&app, window, &[Item::PushClip(to_a)]));
    assert!(holds(&app, window, &[Item::PushClip(at_b.room)]));
    assert_eq!(grids(&app, window), told);
    assert!(moving(&app, window));
    // And at the end of the second's time, all at rest.
    frame_at(&mut fake, &mut app, window, turn + motion::COMES.lasts);
    assert_eq!(tiles(&app, window), [(a, to_a), (b, to_b), (c, to_c)]);
    assert_eq!(groups(&app, window).0, []);
    assert_eq!(grids(&app, window), told);
    assert_eq!(taken(&mut fake, &mut app, window), told);
    assert!(!moving(&app, window));
    assert!(made(&app).is_empty());
}

#[test]
fn a_split_tells_its_pane_s_program_its_new_size_once() {
    // A program that tells each change of its terminal's size, and each
    // line that it reads once it told them.
    let script = "trap 'echo winch' WINCH; echo ready; \
                  while :; do read -r line && echo \"got-$line\"; done";
    let (mut fake, mut app, window) = super::scrollbars::drawn(Config::default(), shell(script));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    let a = app.focused(window).unwrap();
    let text = |app: &App| screen_of(app.workspace.pane(a).unwrap()).join("\n");
    // The grid that the frame lays it out of, and whether its program was
    // told it, as a resize tells it at its pace.
    let grid_of = |app: &App| {
        let mut views = app.windows[&window].views.iter();
        views.find(|view| view.pane == a).expect("its view").grid
    };
    let told = |app: &App| app.workspace.pane(a).unwrap().told() == grid_of(app);
    // The signals that it told once it read `line`, which it reads after
    // them all.
    let signals = |fake: &mut Fake, app: &mut App, line: &str| {
        run_until(fake, app, |_, app| told(app));
        app.workspace
            .pane(a)
            .unwrap()
            .send_text(&format!("{line}\n"));
        let read = format!("got-{line}");
        run_until(fake, app, |_, app| text(app).contains(&read));
        text(app).matches("winch").count()
    };
    // A pane below it first, so that it has its header already.
    split(&mut fake, &mut app, window, a, Direction::Vertical);
    headed(&mut fake, &mut app, window);
    frames_until_drawn(&mut fake, &mut app, window);
    let before = signals(&mut fake, &mut app, "first");
    // Split while the panes animate: its room's grid at once, and through
    // the slide, of one signal.
    let started = Instant::now();
    app.motion_clock.set(started);
    app.animates = true;
    let columns = grid_of(&app).columns;
    split(&mut fake, &mut app, window, a, Direction::Horizontal);
    let grid = grid_of(&app);
    assert!(grid.columns <= columns / 2);
    for millis in [0, 40, 80, 120, 160, 200] {
        frame_at(
            &mut fake,
            &mut app,
            window,
            started + Duration::from_millis(millis),
        );
        assert_eq!(grid_of(&app), grid, "{millis}");
        run_until(&mut fake, &mut app, |_, app| told(app));
        assert_eq!(app.workspace.pane(a).unwrap().told(), grid, "{millis}");
    }
    assert!(!moving(&app, window));
    assert_eq!(signals(&mut fake, &mut app, "second") - before, 1);
}

#[test]
fn a_key_typed_as_a_new_split_opens_reaches_its_program() {
    let (mut fake, mut app, window, started) = at_rest(Config::default());
    let a = app.focused(window).unwrap();
    let b = split(&mut fake, &mut app, window, a, Direction::Horizontal);
    assert_eq!(app.focused(window), Some(b));
    assert!(moving(&app, window));
    until_shown(&mut fake, &mut app, window, b, "ready");
    fake.send(&mut app, window, typed(KeyCode::KeyX, "x", false));
    until_shown(&mut fake, &mut app, window, b, "x");
    assert!(moving(&app, window));
    assert_eq!(tile_of(&app, window, b).width, 0);
    // What it shows draws in its room as it opens, cut where the room
    // ends.
    frame_at(
        &mut fake,
        &mut app,
        window,
        started + motion::COMES.lasts / 2,
    );
    let (_, held) = within(&app, window, tile_of(&app, window, b));
    assert!(held.iter().any(|item| matches!(item, Item::Cells(_))));
    assert!(!row_of(app.workspace.pane(a).unwrap(), 1).contains('x'));
}

#[test]
fn the_same_panes_in_other_rooms_another_tab_s_and_a_still_app_s_slide_nothing() {
    let (mut fake, mut app, window, (a, b), started) = two_at_rest(false);
    let rooms = |fake: &Fake, app: &App| -> Vec<(PaneId, Rect)> {
        let panes = app.windows[&window].split_rooms.iter();
        panes
            .map(|&(pane, _)| (pane, split_room(fake, app, window, pane)))
            .collect()
    };
    let rests = |fake: &Fake, app: &App| {
        tiles(app, window) == rooms(fake, app)
            && !moving(app, window)
            && groups(app, window).0.is_empty()
            && pictures(app, window).is_empty()
    };
    // A divider's move: the same panes, each in its new room at once.
    let was = tiles(&app, window);
    assert!(
        app.workspace
            .resize_pane(a, lokyr_kernel::workspace::Edge::Right, 0.1)
    );
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_ne!(tiles(&app, window), was);
    assert!(rests(&fake, &app));
    // A window's resize.
    let was = tiles(&app, window);
    let size = fake.window(window).unwrap().size;
    let smaller = Size {
        width: size.points.width - 120.0,
        height: size.points.height - 60.0,
    };
    let smaller = WindowSize::new(smaller, size.scale);
    fake.send(&mut app, window, WindowEvent::Resized(smaller));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_ne!(tiles(&app, window), was);
    assert!(rests(&fake, &app));
    // Another tab's pane, as its tab shows, and the first tab's as it
    // shows again.
    let shown = app.windows[&window].window;
    let first = tab_of(&app, window);
    let grid = app.pane(window).grid();
    let other = app.spawn_pane(
        &fake,
        &idle(),
        &Environment::default(),
        grid,
        &lokyr_vt_core::terminal::Colors::default(),
    );
    let second = app.workspace.open_tab(shown, other, 1).unwrap();
    app.workspace.activate_tab(second);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(tiles(&app, window).len(), 1);
    assert!(rests(&fake, &app));
    app.workspace.activate_tab(first);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(tiles(&app, window).len(), 2);
    assert!(rests(&fake, &app));
    // A slide under way ends at a window's resize, each pane in its room.
    let c = split(&mut fake, &mut app, window, b, Direction::Vertical);
    frame_at(
        &mut fake,
        &mut app,
        window,
        started + motion::COMES.lasts / 2,
    );
    assert!(moving(&app, window) && !rests(&fake, &app));
    fake.send(&mut app, window, WindowEvent::Resized(size));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(tiles(&app, window).len(), 3);
    assert!(rests(&fake, &app));
    // Where the system reduces motion, or the config's key is off, a
    // split, a closed pane and a zoom show at once.
    app.close_pane(&mut fake, window, c);
    fake.send(&mut app, window, WindowEvent::Frame);
    frame_at(
        &mut fake,
        &mut app,
        window,
        started + Duration::from_secs(5),
    );
    assert!(rests(&fake, &app) && made(&app).len() == 1);
    for reduce in [true, false] {
        let mut config = app.config.clone();
        config.window.animations = reduce;
        app.apply(&mut fake, config);
        fake.set_reduce_motion(reduce);
        assert!(app.still(&fake), "{reduce}");
        let c = split(&mut fake, &mut app, window, b, Direction::Vertical);
        assert_eq!(tiles(&app, window).len(), 3, "{reduce}");
        assert!(rests(&fake, &app), "{reduce}");
        let tab = tab_of(&app, window);
        assert!(app.workspace.zoom(tab, Some(a)));
        fake.send(&mut app, window, WindowEvent::Frame);
        assert_eq!(tiles(&app, window).len(), 1, "{reduce}");
        assert!(rests(&fake, &app), "{reduce}");
        assert!(app.workspace.zoom(tab, None));
        fake.send(&mut app, window, WindowEvent::Frame);
        assert!(rests(&fake, &app), "{reduce}");
        app.close_pane(&mut fake, window, c);
        fake.send(&mut app, window, WindowEvent::Frame);
        assert_eq!(tiles(&app, window).len(), 2, "{reduce}");
        assert!(rests(&fake, &app), "{reduce}");
        assert_eq!(made(&app).len(), 1, "{reduce}");
    }
}

#[test]
fn a_pane_floated_out_of_the_splits_leaves_its_room_to_the_others_whose_edges_slide() {
    for plain in [false, true] {
        let (mut fake, mut app, window, (a, b), started) = two_at_rest(plain);
        let was_a = tile_of(&app, window, a);
        assert_eq!(app.focused(window), Some(b));
        super::floating::command(&mut fake, &mut app, FLOAT_PANE);
        fake.send(&mut app, window, WindowEvent::Frame);
        assert_eq!(app.windows[&window].floating_rooms.len(), 1);
        // The other pane's edge slides over the room that it left, and no
        // picture of it goes there: it comes from it, of its own drawings.
        let whole = split_room(&fake, &app, window, a);
        assert_eq!(tiles(&app, window), [(a, was_a)]);
        assert_eq!(pictures(&app, window), []);
        assert_eq!(app.windows[&window].cards.is_empty(), plain);
        frame_at(
            &mut fake,
            &mut app,
            window,
            started + motion::COMES.lasts / 2,
        );
        assert_eq!(tiles(&app, window), [(a, slid(was_a, whole, 0.5))]);
        frame_at(&mut fake, &mut app, window, started + motion::COMES.lasts);
        assert_eq!(tiles(&app, window), [(a, whole)]);
        assert!(app.windows[&window].cards.is_empty());
        assert!(!moving(&app, window));
        assert!(made(&app).is_empty());
    }
}

#[test]
fn a_sliding_pane_s_dividers_lines_go_along_its_right_and_bottom_edges_within_the_splits_room() {
    use super::super::frame::lines_along;
    let whole = Rect {
        x: 10,
        y: 20,
        width: 200,
        height: 100,
    };
    let lines = |tile: Rect| lines_along(tile, Some(whole), 2).collect::<Vec<Rect>>();
    // A room that ends short of the others' at its right: a line past its
    // right edge, as tall as the room of them all there.
    let left = Rect { width: 80, ..whole };
    let across = Rect {
        x: 90,
        y: 20,
        width: 2,
        height: 100,
    };
    assert_eq!(lines(left), [across]);
    // One that ends short at its bottom: a line past its bottom edge,
    // past its right corner too, where another's line meets it.
    let top = Rect { height: 40, ..left };
    let (across, down) = (
        Rect {
            x: 90,
            y: 20,
            width: 2,
            height: 42,
        },
        Rect {
            x: 10,
            y: 60,
            width: 82,
            height: 2,
        },
    );
    assert_eq!(lines(top), [across, down]);
    // One in the middle: its lines start before its corners too.
    let middle = Rect {
        x: 60,
        y: 50,
        width: 40,
        height: 30,
    };
    let (across, down) = (
        Rect {
            x: 100,
            y: 48,
            width: 2,
            height: 34,
        },
        Rect {
            x: 58,
            y: 80,
            width: 44,
            height: 2,
        },
    );
    assert_eq!(lines(middle), [across, down]);
    // The room at the right and at the bottom, the whole one, and one of
    // no room of them all: none.
    let last = Rect {
        x: 92,
        y: 62,
        width: 118,
        height: 58,
    };
    assert_eq!(lines(last), []);
    assert_eq!(lines(whole), []);
    assert_eq!(lines_along(left, None, 2).count(), 0);
    // One of no width yet, as it opens at the right edge: none; at the
    // left edge, its line at its place.
    let opens = Rect {
        x: 210,
        width: 0,
        ..whole
    };
    assert_eq!(lines(opens), []);
    let opens = Rect { width: 0, ..whole };
    let at = Rect {
        x: 10,
        y: 20,
        width: 2,
        height: 100,
    };
    assert_eq!(lines(opens), [at]);
}

#[test]
fn a_tab_dropped_on_a_pane_slides_the_pane_s_edge_as_the_tab_s_pane_comes_beside_it() {
    let (mut fake, mut app, window, started) = at_rest(Config::default());
    let margin = margin(&fake, window);
    app.animates = false;
    let a = app.focused(window).unwrap();
    let shown = app.windows[&window].window;
    let first = tab_of(&app, window);
    let grid = app.pane(window).grid();
    let pane = app.spawn_pane(
        &fake,
        &idle(),
        &Environment::default(),
        grid,
        &lokyr_vt_core::terminal::Colors::default(),
    );
    let other = pane.id();
    let second = app.workspace.open_tab(shown, pane, 1).unwrap();
    // A third one, so that the tab bar stays as the second goes, and the
    // panes' room with it.
    let third = app.spawn_pane(
        &fake,
        &idle(),
        &Environment::default(),
        grid,
        &lokyr_vt_core::terminal::Colors::default(),
    );
    app.workspace.open_tab(shown, third, 2).unwrap();
    app.workspace.activate_tab(first);
    let bar = |app: &App| app.windows[&window].panes_top;
    let top = bar(&app);
    run_until(&mut fake, &mut app, |_, app| bar(app) > top);
    frames_until_drawn(&mut fake, &mut app, window);
    app.animates = true;
    let whole = tile_of(&app, window, a);
    // The second tab dropped on the first one's pane, at its bottom: the
    // pane's bottom edge slides up, and the tab's pane comes in the room
    // that opens below it.
    assert!(
        app.workspace
            .tab_into_pane(second, a, lokyr_kernel::workspace::Edge::Bottom)
    );
    fake.send(&mut app, window, WindowEvent::Frame);
    let (to_a, to_other) = (
        split_room(&fake, &app, window, a),
        split_room(&fake, &app, window, other),
    );
    assert!(to_a.height < whole.height && to_other.y > to_a.y);
    let opens = Rect {
        y: to_other.y + i32::try_from(to_other.height).unwrap(),
        height: 0,
        ..to_other
    };
    assert_eq!(tiles(&app, window), [(a, whole), (other, opens)]);
    let comes = |part: f32| opening(opens, to_other, part).frame(margin).unwrap();
    assert_eq!(groups(&app, window).0, [comes(0.0)]);
    frame_at(
        &mut fake,
        &mut app,
        window,
        started + motion::COMES.lasts / 2,
    );
    assert_eq!(
        tiles(&app, window),
        [
            (a, slid(whole, to_a, 0.5)),
            (other, slid(opens, to_other, 0.5))
        ]
    );
    assert_eq!(groups(&app, window).0, [comes(0.5)]);
    frame_at(&mut fake, &mut app, window, started + motion::COMES.lasts);
    assert_eq!(tiles(&app, window), [(a, to_a), (other, to_other)]);
    assert_eq!(groups(&app, window).0, []);
    assert!(!moving(&app, window));
}

#[test]
fn a_pane_that_slides_with_the_keyboard_shows_no_cursor_until_it_is_in_its_room() {
    let (mut fake, mut app, window, started) = at_rest(Config::default());
    // The cursors that a frame shows: each pane's in its cells, or the
    // one of the pane with the keyboard on its layer.
    let cursors = |app: &App| {
        let state = &app.windows[&window];
        let shown = state.shown.as_ref().expect("a frame");
        let drawn = |item: &&Item| matches!(item, Item::Cells(batch) if batch.cursor.is_some());
        shown.items.iter().filter(drawn).count() + usize::from(state.cursor_layer.place.is_some())
    };
    assert_eq!(cursors(&app), 1);
    let a = app.focused(window).unwrap();
    let b = split(&mut fake, &mut app, window, a, Direction::Horizontal);
    until_shown(&mut fake, &mut app, window, b, "ready");
    assert!(app.windows[&window].pane_motions.moves(b));
    // The other pane's alone, hollow in its cells, while they slide.
    assert_eq!(cursors(&app), 1);
    frame_at(
        &mut fake,
        &mut app,
        window,
        started + motion::COMES.lasts / 2,
    );
    assert_eq!(cursors(&app), 1);
    frame_at(&mut fake, &mut app, window, started + motion::COMES.lasts);
    assert_eq!(cursors(&app), 2);
}

#[test]
fn a_sliding_pane_s_scroll_bar_and_its_header_draw_in_its_room_and_nowhere_else() {
    let mut config = Config::default();
    config.window.scrollbar = lokyr_kernel::config::Scrollbar::Always;
    let (mut fake, mut app, window, started) = at_rest(config);
    let a = app.focused(window).unwrap();
    let b = split(&mut fake, &mut app, window, a, Direction::Horizontal);
    headed(&mut fake, &mut app, window);
    frame_at(
        &mut fake,
        &mut app,
        window,
        started + motion::COMES.lasts / 2,
    );
    assert!(moving(&app, window));
    let scale = fake.window(window).unwrap().size.scale;
    let glyphs = |app: &App| {
        let shown = app.windows[&window].shown.as_ref().expect("a frame");
        let runs = shown.items.iter();
        runs.filter(|item| matches!(item, Item::Glyphs(_))).count()
    };
    {
        let state = &app.windows[&window];
        let shown = state.shown.as_ref().expect("a frame");
        let (_, tokens) = state.chrome_tokens.as_ref().expect("its tokens");
        for pane in [a, b] {
            let (_, held) = within(&app, window, tile_of(&app, window, pane));
            // Its bar's track, within its room alone.
            let bars = state.bars.iter().filter(|bar| bar.pane == pane);
            let bars: Vec<_> = bars.cloned().collect();
            assert_eq!(bars.len(), 1);
            let shapes = super::super::scrollbars::shapes(&bars, tokens, scale);
            assert!(!shapes.is_empty());
            assert!(held.contains(&Item::Shapes(shapes.clone())), "{pane:?}");
            let drawn = shown.items.iter().filter_map(|item| match item {
                Item::Shapes(drawn) => Some(drawn),
                _ => None,
            });
            let times = drawn.flatten().filter(|shape| shapes.contains(shape));
            assert_eq!(times.count(), shapes.len(), "{pane:?}");
            // Its header's text.
            assert!(held.iter().any(|item| matches!(item, Item::Glyphs(_))));
        }
    }
    // Each header's text once, as at rest.
    let sliding = glyphs(&app);
    frame_at(&mut fake, &mut app, window, started + motion::COMES.lasts);
    assert!(!moving(&app, window));
    assert_eq!(glyphs(&app), sliding);
}

#[test]
fn a_sliding_pane_s_ring_goes_along_its_room_once() {
    use lokyr_kernel::plugins::host::BroadcastTo;
    for plain in [false, true] {
        let (mut fake, mut app, window, (a, b), started) = two_at_rest(plain);
        let shown = app.windows[&window].window;
        assert!(app.workspace.set_broadcast(shown, BroadcastTo::Tab));
        frames_until_drawn(&mut fake, &mut app, window);
        // The rings that the frame draws: each card's, or the lines of
        // each plain pane's.
        let rings = |app: &App| {
            if plain {
                super::panes::rects_of(app, window, "broadcast.ring").len()
            } else {
                let state = &app.windows[&window];
                let (_, tokens) = state.chrome_tokens.as_ref().expect("its tokens");
                let color = tokens.get("broadcast.ring").expect("its color");
                let shown = state.shown.as_ref().expect("a frame");
                let shapes = shown.items.iter().filter_map(|item| match item {
                    Item::Shapes(shapes) => Some(shapes),
                    _ => None,
                });
                let ringed = shapes.flatten();
                ringed
                    .filter(|shape| shape.border > 1.0 && shape.border_color == color)
                    .count()
            }
        };
        let each = rings(&app) / 2;
        assert!(each > 0 && rings(&app) == 2 * each);
        // A third pane, which takes the broadcast too: as they slide, each
        // its ring, along its room as it is.
        let c = split(&mut fake, &mut app, window, b, Direction::Vertical);
        frame_at(
            &mut fake,
            &mut app,
            window,
            started + motion::COMES.lasts / 2,
        );
        assert!(moving(&app, window));
        assert_eq!(rings(&app), 3 * each);
        if !plain {
            let ringed = super::panes::ringed_cards(&app, window, "broadcast.ring");
            assert_eq!(ringed, [a, b, c]);
            // Each card's corners once, with its own edges or with those
            // of the cards at rest, and no line of a plain pane's ring.
            assert!(!app.windows[&window].pane_motions.moves(a));
            for (_, tile) in tiles(&app, window) {
                assert_eq!(cornered(&app, window, tile), 1);
            }
            assert_eq!(super::panes::rects_of(&app, window, "broadcast.ring"), []);
        }
        frame_at(&mut fake, &mut app, window, started + motion::COMES.lasts);
        assert!(!moving(&app, window));
        assert_eq!(rings(&app), 3 * each);
    }
}

#[test]
fn a_sliding_pane_s_grid_keeps_its_padding_its_header_and_its_bar_s_room_where_it_shows() {
    let mut config = Config::default();
    config.window.padding_x = 7.0.try_into().unwrap();
    config.window.padding_y = 5.0.try_into().unwrap();
    config.window.scrollbar = lokyr_kernel::config::Scrollbar::Always;
    let (mut fake, mut app, window, started) = at_rest(config);
    let a = app.focused(window).unwrap();
    split(&mut fake, &mut app, window, a, Direction::Horizontal);
    headed(&mut fake, &mut app, window);
    // What each pane's room keeps around its grid's: at its left, over its
    // header, at its right and under it; its header right over its grid's
    // room, as wide.
    let insets = |app: &App| -> Vec<[i64; 4]> {
        let state = &app.windows[&window];
        let far = |room: Rect| i64::from(room.x) + i64::from(room.width);
        let low = |room: Rect| i64::from(room.y) + i64::from(room.height);
        let around = |&(pane, tile): &(PaneId, Rect)| {
            let mut views = state.views.iter();
            let view = views.find(|view| view.pane == pane).expect("its view");
            let header = lokyr_kernel::plugins::ui::ViewId::PaneHeader(pane.into());
            let mut headers = state.chrome.iter();
            let header = headers.find(|view| view.view == header);
            let header = header.and_then(|view| view.frame).expect("its header");
            let header = super::super::chrome::rect_of(header);
            assert!(header.height > 0);
            assert_eq!((header.x, header.width), (view.rect.x, view.rect.width));
            assert_eq!(low(header), i64::from(view.rect.y));
            [
                i64::from(view.rect.x) - i64::from(tile.x),
                i64::from(header.y) - i64::from(tile.y),
                far(tile) - far(view.rect),
                low(tile) - low(view.rect),
            ]
        };
        state.tiles.iter().map(around).collect()
    };
    frame_at(
        &mut fake,
        &mut app,
        window,
        started + motion::COMES.lasts / 2,
    );
    assert!(moving(&app, window));
    let (sliding, told) = (insets(&app), grids(&app, window));
    // In its room, in the frame that ends its slide, as the layout has it
    // in the frames after.
    frame_at(&mut fake, &mut app, window, started + motion::COMES.lasts);
    assert!(!moving(&app, window));
    let (there, placed) = (insets(&app), app.windows[&window].views.clone());
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(app.windows[&window].views, placed);
    // As at rest: its padding at each side, and its bar's room at its
    // right.
    let rest = insets(&app);
    assert_eq!((&sliding, &there), (&rest, &rest));
    assert_eq!(rest.len(), 2);
    // Its grid, the one that it had on its way, is of the cells that its
    // room holds under its header.
    assert_eq!(grids(&app, window), told);
    for view in &placed {
        let cells = |pixels: u32, cell: u16| pixels / u32::from(cell);
        let grid = view.grid;
        let held = (
            cells(view.rect.width, grid.cell_width),
            cells(view.rect.height, grid.cell_height),
        );
        assert_eq!((grid.columns.into(), grid.rows.into()), held);
    }
    for [left, top, right, bottom] in rest {
        assert!(left > 0 && top > 0 && bottom > 0 && right > left);
    }
}

#[test]
fn a_sliding_pane_s_gutter_mark_and_the_image_over_its_text_draw_in_its_room() {
    let (mut fake, mut app, window, started) = at_rest(Config::default());
    let a = app.focused(window).unwrap();
    // Once its program is told to: a command that ended, of a gutter's
    // mark, an image of a pixel over the text, then a prompt.
    let program = shell(concat!(
        "read line; ",
        "printf '\\033]133;A\\007$ \\033]133;B\\007true\\033]133;C\\007\\r\\n\\033]133;D;0\\007'; ",
        "printf '\\033_Ga=T,f=24,s=1,v=1;AAAA\\033\\\\'; ",
        "printf '\\r\\n\\033]133;A\\007ready $ '; sleep 30",
    ));
    let of = (a, Direction::Horizontal);
    let b = split_of(&mut fake, &mut app, window, of, &program);
    // Its program writes once it has its grid, so that no new size's
    // screen is held.
    taken(&mut fake, &mut app, window);
    app.workspace.pane_mut(b).unwrap().send_text("go\n");
    until_shown(&mut fake, &mut app, window, b, "ready");
    headed(&mut fake, &mut app, window);
    frame_at(
        &mut fake,
        &mut app,
        window,
        started + motion::COMES.lasts / 2,
    );
    assert!(app.windows[&window].pane_motions.moves(b));
    let state = &app.windows[&window];
    let shown = state.shown.as_ref().expect("a frame");
    let tile = tile_of(&app, window, b);
    let mut views = state.views.iter();
    let grid = views.find(|view| view.pane == b).expect("its view").rect;
    // Its mark: in its room's padding, left of its grid.
    let marks = |items: &[Item]| {
        let shapes = items.iter().filter_map(|item| match item {
            Item::Shapes(shapes) => Some(shapes),
            _ => None,
        });
        let marks = shapes.flatten().filter(|shape| {
            shape.rect != tile
                && shape.rect.x >= tile.x
                && right(shape.rect) <= grid.x
                && shape.rect.y >= grid.y
        });
        marks.count()
    };
    let pictures = |items: &[Item]| {
        let pictures = items.iter();
        pictures
            .filter(|item| matches!(item, Item::Picture { .. }))
            .count()
    };
    let (_, held) = within(&app, window, tile);
    assert_eq!((marks(&held), marks(&shown.items)), (1, 1));
    assert_eq!((pictures(&held), pictures(&shown.items)), (1, 1));
}

#[test]
fn a_room_that_waits_for_its_pane_shows_no_ring_until_the_pane_is_there() {
    use lokyr_kernel::plugins::host::BroadcastTo;
    // Two panes in the splits, of cards, and a floating pane over them,
    // all of the tab's broadcast.
    let (mut fake, mut app, window, _, _, started) = floating(Config::default());
    app.animates = false;
    super::floating::command(&mut fake, &mut app, DOCK_PANE);
    super::floating::command(&mut fake, &mut app, NEW_FLOATING);
    let pane = app.focused(window).unwrap();
    until_shown(&mut fake, &mut app, window, pane, "ready");
    let shown = app.windows[&window].window;
    assert!(app.workspace.set_broadcast(shown, BroadcastTo::Tab));
    frames_until_drawn(&mut fake, &mut app, window);
    app.animates = true;
    let ringed = |app: &App| super::panes::ringed_cards(app, window, "broadcast.ring");
    assert_eq!(ringed(&app).len(), 2);
    // The splits take it: its room among the cards waits for it, of no
    // ring, as the others keep theirs on their way.
    super::floating::command(&mut fake, &mut app, DOCK_PANE);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(app.windows[&window].cards.len(), 3);
    assert!(app.windows[&window].pane_motions.lands(pane));
    let waits = ringed(&app);
    assert_eq!(waits.len(), 2);
    assert!(!waits.contains(&pane));
    // There, it has its own.
    let there = started + motion::COMES.lasts;
    frame_at(&mut fake, &mut app, window, there);
    frame_at(&mut fake, &mut app, window, there + motion::BLENDS.lasts);
    assert!(!moving(&app, window));
    assert_eq!(ringed(&app).len(), 3);
}

#[test]
fn a_zoomed_pane_closed_as_it_slides_leaves_the_other_alone_in_the_tab_s_room_at_once() {
    let (mut fake, mut app, window, (a, b), started) = two_at_rest(false);
    let tab = tab_of(&app, window);
    assert!(app.workspace.zoom(tab, Some(b)));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(app.windows[&window].pane_motions.moves(b));
    // On its way, a card still, over the others' picture.
    frame_at(
        &mut fake,
        &mut app,
        window,
        started + motion::COMES.lasts / 2,
    );
    assert_eq!(app.windows[&window].cards.len(), 1);
    assert_eq!(pictures(&app, window).len(), 1);
    // Closed: the other shows alone, in the tab's whole room, no card
    // round it, and nothing animates on; the picture is let go.
    app.close_pane(&mut fake, window, b);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(!moving(&app, window));
    assert_eq!(app.windows[&window].cards, []);
    assert_eq!(pictures(&app, window), []);
    assert_eq!(let_go(&app).len(), 1);
    let whole = split_room(&fake, &app, window, a);
    assert_eq!(tiles(&app, window), [(a, whole)]);
    assert!(!holds(&app, window, &[Item::PushClip(whole)]));
}

#[test]
fn the_headers_of_the_splits_panes_draw_under_a_floating_pane_and_after_the_rest_of_none() {
    // Two panes in the splits, each its header, and a floating pane over
    // them.
    let (mut fake, mut app, window, _, _, _) = floating(Config::default());
    app.animates = false;
    super::floating::command(&mut fake, &mut app, DOCK_PANE);
    super::floating::command(&mut fake, &mut app, NEW_FLOATING);
    let pane = app.focused(window).unwrap();
    until_shown(&mut fake, &mut app, window, pane, "ready");
    headed(&mut fake, &mut app, window);
    frames_until_drawn(&mut fake, &mut app, window);
    let texts = |items: &[Item]| {
        let texts = items.iter();
        texts.filter(|item| matches!(item, Item::Glyphs(_))).count()
    };
    // With the splits' other drawings, before the floating pane's.
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    let headers = texts(&shown.items[..shown.splits]);
    assert!(headers >= 2, "{headers} texts");
    assert!(shown.views.is_empty());
    assert!(shown.floating[0].items.start >= shown.splits);
    // Of no floating pane, after the splits' other drawings, where the
    // frame keeps them apart.
    app.close_pane(&mut fake, window, pane);
    frames_until_drawn(&mut fake, &mut app, window);
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    assert_eq!(texts(&shown.items[shown.views.clone()]), headers);
    assert!(shown.views.start >= shown.splits);
    assert_eq!(texts(&shown.items[..shown.splits]), 0);
}

#[test]
fn the_headers_of_the_splits_panes_stay_under_the_last_floating_pane_until_it_is_gone() {
    // Two panes in the splits, each its header, and a floating pane over
    // them, at rest; then the animations on.
    let (mut fake, mut app, window, _, _, started) = floating(Config::default());
    app.animates = false;
    super::floating::command(&mut fake, &mut app, DOCK_PANE);
    super::floating::command(&mut fake, &mut app, NEW_FLOATING);
    let pane = app.focused(window).unwrap();
    until_shown(&mut fake, &mut app, window, pane, "ready");
    headed(&mut fake, &mut app, window);
    frames_until_drawn(&mut fake, &mut app, window);
    app.animates = true;
    let texts = |items: &[Item]| {
        let texts = items.iter();
        texts.filter(|item| matches!(item, Item::Glyphs(_))).count()
    };
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    let headers = texts(&shown.items[..shown.splits]);
    assert!(headers >= 2, "{headers} texts");
    // Closed, it goes as its picture, which the window lays out no box
    // of: the headers stay with the splits' other drawings, under it,
    // until it is gone.
    let under = |app: &App| {
        let shown = app.windows[&window].shown.as_ref().expect("a frame");
        let picture = shown
            .items
            .iter()
            .position(|item| matches!(item, Item::Picture { .. }));
        (
            texts(&shown.items[..shown.splits]),
            shown.views.is_empty(),
            picture.is_some_and(|at| at >= shown.splits),
        )
    };
    app.close_pane(&mut fake, window, pane);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(app.windows[&window].floating_rooms.is_empty());
    assert!(moving(&app, window));
    assert_eq!(under(&app), (headers, true, true));
    let end = started + motion::GOES.lasts;
    frame_at(&mut fake, &mut app, window, end - Duration::from_millis(1));
    assert_eq!(under(&app), (headers, true, true));
    // Gone, they draw after the rest, apart, as of no floating pane.
    frame_at(&mut fake, &mut app, window, end);
    assert!(!moving(&app, window));
    assert!(pictures(&app, window).is_empty());
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    assert_eq!(texts(&shown.items[shown.views.clone()]), headers);
    assert_eq!(texts(&shown.items[..shown.splits]), 0);
}

/// The place of `window`'s cursor's layer, `None` while it shows not.
fn cursor_layer(fake: &Fake, window: WindowId) -> Option<lokyr_platform_core::LayerPlace> {
    let layers = &fake.window(window).unwrap().layers;
    layers.get(&lokyr_platform_core::Layer::Cursor).copied()
}

/// Moves the floating pane `pane` of `window` to a box of the whole room,
/// over every cell.
fn over_all(app: &mut App, pane: PaneId) {
    let whole = lokyr_kernel::workspace::FloatingFrame::new(0.0, 0.0, 1.0, 1.0);
    assert!(app.workspace.move_floating(pane, whole));
}

/// The app of [`floating`], of no animation until the test turns them on,
/// its floating pane's box over every cell, and the cursor of a layer of
/// its own, over the window's surface, once its pane shows its cell.
fn floating_over_all() -> (Fake, App, WindowId, PaneId, Instant) {
    let (mut fake, mut app, window, pane, _, started) = floating(Config::default());
    app.animates = false;
    over_all(&mut app, pane);
    let state = app.windows.get_mut(&window).unwrap();
    state.cursor_layer.surface = Some(crate::fakes::Surface::default());
    fake.send(&mut app, window, WindowEvent::Frame);
    run_until(&mut fake, &mut app, |fake, _| {
        cursor_layer(fake, window).is_some()
    });
    frames_until_drawn(&mut fake, &mut app, window);
    (fake, app, window, pane, started)
}

#[test]
fn a_split_pane_s_cursor_shows_not_under_a_floating_pane_that_goes_until_it_is_gone() {
    let (mut fake, mut app, window, pane, started) = floating_over_all();
    app.animates = true;
    assert_eq!(app.focused(window), Some(pane));
    // Closed, its picture goes over the pane of the splits, which takes
    // the keyboard, and whose cursor shows not over it until it is gone.
    app.close_pane(&mut fake, window, pane);
    fake.send(&mut app, window, WindowEvent::Frame);
    let split = app.focused(window).unwrap();
    assert_ne!(split, pane);
    assert!(app.windows[&window].floating_rooms.is_empty());
    assert!(moving(&app, window));
    assert_eq!(cursor_layer(&fake, window), None);
    let end = started + motion::GOES.lasts;
    frame_at(&mut fake, &mut app, window, end - Duration::from_millis(1));
    assert_eq!(cursor_layer(&fake, window), None);
    frame_at(&mut fake, &mut app, window, end);
    assert!(!moving(&app, window));
    assert!(cursor_layer(&fake, window).is_some());
    // Two floating panes again, the one behind away from the cursor, the
    // one in front over every cell, as the pane of the splits keeps the
    // keyboard: the one in front goes over the other, and over the
    // cursor, until it is gone.
    app.animates = false;
    super::floating::command(&mut fake, &mut app, NEW_FLOATING);
    let behind = app.focused(window).unwrap();
    until_shown(&mut fake, &mut app, window, behind, "ready");
    let corner = lokyr_kernel::workspace::FloatingFrame::new(0.6, 0.6, 0.4, 0.4);
    assert!(app.workspace.move_floating(behind, corner));
    super::floating::command(&mut fake, &mut app, NEW_FLOATING);
    let front = app.focused(window).unwrap();
    until_shown(&mut fake, &mut app, window, front, "ready");
    over_all(&mut app, front);
    assert!(app.workspace.focus_pane(split));
    app.keyboard_moved(&mut fake, window);
    frames_until_drawn(&mut fake, &mut app, window);
    assert_eq!(app.focused(window), Some(split));
    let rooms = &app.windows[&window].floating_rooms;
    assert_eq!(
        rooms.iter().map(|&(pane, _)| pane).collect::<Vec<_>>(),
        [behind, front]
    );
    assert_eq!(cursor_layer(&fake, window), None);
    app.animates = true;
    app.close_pane(&mut fake, window, front);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(app.focused(window), Some(split));
    assert!(moving(&app, window));
    assert_eq!(cursor_layer(&fake, window), None);
    // Of the clock still at the first one's end.
    let end = end + motion::GOES.lasts;
    frame_at(&mut fake, &mut app, window, end - Duration::from_millis(1));
    assert_eq!(cursor_layer(&fake, window), None);
    frame_at(&mut fake, &mut app, window, end);
    assert!(!moving(&app, window));
    assert!(cursor_layer(&fake, window).is_some());
}

#[test]
fn a_floating_pane_s_cursor_shows_over_one_that_goes_under_it_and_not_under_one_that_goes_over() {
    // Two floating panes over every cell, the second, in front, with the
    // keyboard: its cursor shows.
    let (mut fake, mut app, window, back, started) = floating_over_all();
    super::floating::command(&mut fake, &mut app, NEW_FLOATING);
    let front = app.focused(window).unwrap();
    until_shown(&mut fake, &mut app, window, front, "ready");
    over_all(&mut app, front);
    run_until(&mut fake, &mut app, |fake, _| {
        cursor_layer(fake, window).is_some()
    });
    frames_until_drawn(&mut fake, &mut app, window);
    app.animates = true;
    // The one behind it goes, under it: its cursor shows on.
    app.close_pane(&mut fake, window, back);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(app.focused(window), Some(front));
    assert!(moving(&app, window));
    assert!(cursor_layer(&fake, window).is_some());
    let end = started + motion::GOES.lasts;
    frame_at(&mut fake, &mut app, window, end - Duration::from_millis(1));
    assert!(cursor_layer(&fake, window).is_some());
    frame_at(&mut fake, &mut app, window, end);
    assert!(!moving(&app, window));
    // Two more in front of it, over every cell, the last with the
    // keyboard: the middle one goes over the first, under the last, whose
    // cursor shows on.
    app.animates = false;
    let mut opened = Vec::new();
    for _ in 0..2 {
        super::floating::command(&mut fake, &mut app, NEW_FLOATING);
        let pane = app.focused(window).unwrap();
        until_shown(&mut fake, &mut app, window, pane, "ready");
        over_all(&mut app, pane);
        opened.push(pane);
    }
    let [middle, over] = opened[..] else {
        unreachable!()
    };
    run_until(&mut fake, &mut app, |fake, _| {
        cursor_layer(fake, window).is_some()
    });
    frames_until_drawn(&mut fake, &mut app, window);
    app.animates = true;
    app.close_pane(&mut fake, window, middle);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(app.focused(window), Some(over));
    assert!(moving(&app, window));
    assert!(cursor_layer(&fake, window).is_some());
    // Of the clock still at the first one's end.
    let end = end + motion::GOES.lasts;
    frame_at(&mut fake, &mut app, window, end - Duration::from_millis(1));
    assert!(cursor_layer(&fake, window).is_some());
    frame_at(&mut fake, &mut app, window, end);
    assert!(!moving(&app, window));
    // The last, closed: the keyboard goes back to the one under it, whose
    // cursor shows not as the closed one goes over it, until it is gone.
    app.close_pane(&mut fake, window, over);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(app.focused(window), Some(front));
    assert!(moving(&app, window));
    assert_eq!(cursor_layer(&fake, window), None);
    let end = end + motion::GOES.lasts;
    frame_at(&mut fake, &mut app, window, end - Duration::from_millis(1));
    assert_eq!(cursor_layer(&fake, window), None);
    frame_at(&mut fake, &mut app, window, end);
    assert!(!moving(&app, window));
    assert!(cursor_layer(&fake, window).is_some());
}
