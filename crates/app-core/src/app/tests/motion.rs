//! The panes' animations in the app, of a clock that each test stops and
//! moves: a floating pane's drawings as a group of its transform at each
//! frame, the frames asked for while it animates, and none of it where
//! nothing animates.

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
fn at_rest(config: Config) -> (Fake, App, WindowId, Instant) {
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
fn until_shown(fake: &mut Fake, app: &mut App, window: WindowId, pane: PaneId, text: &str) {
    run_until(fake, app, |_, app| {
        app.workspace.pane(pane).is_some_and(|pane| {
            let rows = pane.snapshot().rows().min(8);
            (0..rows).any(|row| row_of(pane, row).contains(text))
        })
    });
    fake.send(app, window, WindowEvent::Frame);
}

/// Sets the animations' clock at `at` and draws the window's frame then.
fn frame_at(fake: &mut Fake, app: &mut App, window: WindowId, at: Instant) {
    app.motion_clock.set(at);
    fake.send(app, window, WindowEvent::Frame);
}

/// The box of the floating pane `pane` of `window`, as its last frame laid
/// it out.
fn box_of(app: &App, window: WindowId, pane: PaneId) -> Rect {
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

/// The room in the splits of `pane`, as the window's last frame laid it
/// out: its card's, of a tab of cards, or its grid's with the padding
/// around it.
fn split_room(fake: &Fake, app: &App, window: WindowId, pane: PaneId) -> Rect {
    let state = &app.windows[&window];
    if let Some(&(_, room)) = state.cards.iter().find(|(of, _)| *of == pane) {
        return room;
    }
    let grid = state.views.iter().find(|view| view.pane == pane).unwrap();
    let scale = fake.window(window).unwrap().size.scale;
    let (across, down) = app.padding(scale);
    Rect {
        x: grid.rect.x - i32::try_from(across).unwrap(),
        y: grid.rect.y - i32::try_from(down).unwrap(),
        width: grid.rect.width + 2 * across,
        height: grid.rect.height + 2 * down,
    }
}

/// The shapes of no shadow that the window's last frame draws over
/// `room`, each a drawing of its own, after the cells of the panes in the
/// splits: what covers a room that waits for its pane, and no floating
/// pane's box.
fn covers(app: &App, window: WindowId, room: Rect) -> Vec<lokyr_render_core::Shape> {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    let mut cells = shown.items.iter();
    let after = cells
        .rposition(|item| matches!(item, Item::Cells(_)))
        .expect("the panes' cells");
    shown.items[after..]
        .iter()
        .filter_map(|item| match item {
            Item::Shapes(shapes)
                if shapes.len() == 1 && shapes[0].rect == room && shapes[0].shadow.is_none() =>
            {
                Some(shapes[0])
            }
            _ => None,
        })
        .collect()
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
        // Its room there waits for it, empty: its card's box, or its
        // background, of the window's opacity, over the cells that the
        // pane draws there, in place of what is under where the window is
        // translucent.
        let [cover] = covers(&app, window, room)[..] else {
            panic!("{:?}", covers(&app, window, room));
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
        assert_eq!(covers(&app, window, room), [cover]);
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
fn a_pane_closed_on_its_way_into_the_splits_shows_no_more_at_once() {
    let (mut fake, mut app, window, pane, _, started) = floating(Config::default());
    let floated = room_of(&app, window, pane);
    let last = held_of(&app, window, pane);
    super::floating::command(&mut fake, &mut app, DOCK_PANE);
    fake.send(&mut app, window, WindowEvent::Frame);
    let room = split_room(&fake, &app, window, pane);
    let kept = picture_of(&app, &last, floated.held());
    let half = started + motion::COMES.lasts / 2;
    frame_at(&mut fake, &mut app, window, half);
    assert_eq!(boxes(&app, window).len(), 1);
    app.close_pane(&mut fake, window, pane);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(app.workspace.pane(pane).is_none());
    // Of no pane whose frame to draw: nothing of it, no room waits for
    // it, and its picture goes.
    assert_eq!(covers(&app, window, room), []);
    assert_eq!(groups(&app, window).0, []);
    assert_eq!(pictures(&app, window), []);
    assert_eq!(boxes(&app, window), []);
    assert!(!moving(&app, window));
    assert_eq!(let_go(&app), [id_of(&kept)]);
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
    assert_eq!(covers(&app, window, room).len(), 1);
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
    assert_eq!(covers(&app, window, room).len(), 1);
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
