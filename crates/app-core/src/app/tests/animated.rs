//! The animated images of the graphics protocol: the frames that the app
//! asks for at the times of an image's own frames, and none of an image
//! that no pane shows or that does not move.

use lokyr_render_core::PictureId;
use lokyr_vt_core::terminal::Scroll;

use super::panes::{click_in, echoing, screen_of, two_panes_of};
use super::*;

const HOUR: Duration = Duration::from_secs(3600);

/// A program that shows an animated image of two pixels, red for `first`
/// milliseconds, then green for `second`, of the loops `state`, and tells
/// `ready-<name>`; a line runs each of `then`, which tells `did-<n>`.
fn animated(name: &str, first: u64, second: u64, state: &str, then: &[&str]) -> Program {
    let mut script = format!(
        concat!(
            "printf '\\033_Ga=T,i=1,q=2,f=24,s=1,v=1;/wAA\\033\\\\'\n",
            "printf '\\033_Ga=f,i=1,q=2,f=24,s=1,v=1,z={};AP8A\\033\\\\'\n",
            "printf '\\033_Ga=a,i=1,q=2,r=1,z={},{}\\033\\\\'\n",
            "echo; echo ready-{}\n",
        ),
        second, first, state, name
    );
    for (at, step) in then.iter().enumerate() {
        script.push_str(&format!("read line; {step}; echo did-{at}\n"));
    }
    script.push_str("read line");
    shell(&script)
}

const RUN: &str = "printf '\\033_Ga=a,i=1,q=2,s=3\\033\\\\'";
const STOP: &str = "printf '\\033_Ga=a,i=1,q=2,s=1\\033\\\\'";

/// Two panes that draw, of no plugin, whose views ask for frames of their
/// own, and of no motion.
fn drawn(first: Program, second: &Program) -> (Fake, App, WindowId, PaneId, PaneId) {
    let mut config = Config::without_plugins();
    config.window = unpadded().window;
    let (fake, mut app, window, a, b) = two_panes_of(config, first, second, true);
    app.animates = false;
    (fake, app, window, a, b)
}

/// Draws `window` until a frame asks for none but at a time, and gives that
/// time, `None` of a window at rest.
#[track_caller]
fn due(fake: &mut Fake, app: &mut App, window: WindowId) -> Option<Instant> {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let before = fake.window(window).unwrap().frames_asked;
        fake.send(app, window, WindowEvent::Frame);
        let state = fake.window(window).unwrap();
        if state.frames_asked - before == usize::from(state.frame_at.is_some()) {
            return state.frame_at;
        }
        assert!(Instant::now() < deadline, "the window asks for frames");
    }
}

/// Types a line in `pane`, and waits for its program's `told`.
fn step(fake: &mut Fake, app: &mut App, pane: PaneId, told: &str) {
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until(fake, app, |_, app| screen_of(app, pane).contains(told));
}

/// The first pixel of the image that `pane` shows alone, if it shows one.
fn pixel(app: &App, pane: PaneId) -> Option<[u8; 3]> {
    let images = app.workspace.pane(pane).unwrap().snapshot().images();
    assert!(images.len() < 2);
    images
        .first()
        .map(|placed| placed.image.data[..3].try_into().unwrap())
}

/// The pictures that `window`'s last frame drew.
fn pictures(app: &App, window: WindowId) -> Vec<PictureId> {
    let shown = app.windows[&window].shown.as_ref().expect("a frame");
    let pictures = shown.items.iter().filter_map(|item| match item {
        Item::Picture { picture, .. } => Some(*picture),
        _ => None,
    });
    pictures.collect()
}

/// Whether `due` is within the hour that ends `hours` from now.
fn in_hours(due: Option<Instant>, hours: u32) -> bool {
    let now = Instant::now();
    due.is_some_and(|due| due > now + HOUR * (hours - 1) && due <= now + HOUR * hours)
}

#[test]
fn an_animated_image_asks_for_its_next_frame_while_it_runs_and_for_none_stopped() {
    // Stopped as it comes, red; then a frame of a millisecond, and one of
    // an hour.
    let program = animated("a", 1, 3_600_000, "s=1", &[RUN, STOP]);
    let (mut fake, mut app, window, a, _) = drawn(program, &echoing("b"));
    assert_eq!(due(&mut fake, &mut app, window), None);
    assert_eq!(pixel(&app, a), Some([255, 0, 0]));
    let red = pictures(&app, window);
    assert_eq!(red.len(), 1);
    // Running, the green frame shows, and the next comes in an hour, with
    // no frame before it.
    step(&mut fake, &mut app, a, "did-0");
    run_until(&mut fake, &mut app, |_, app| {
        pixel(app, a) == Some([0, 255, 0])
    });
    let next = due(&mut fake, &mut app, window);
    assert!(in_hours(next, 1), "{next:?}");
    assert_eq!(due(&mut fake, &mut app, window), next);
    // Its picture in the place of the other's, which goes.
    let green = pictures(&app, window);
    assert_eq!(green.len(), 1);
    assert_ne!(green, red);
    assert_eq!(app.inline_images.held(), 1);
    // Stopped, none is due, and it shows the frame that it was at.
    step(&mut fake, &mut app, a, "did-1");
    assert_eq!(due(&mut fake, &mut app, window), None);
    assert_eq!(pixel(&app, a), Some([0, 255, 0]));
    assert_eq!(pictures(&app, window), green);
}

#[test]
fn an_image_of_frames_shorter_than_the_display_s_asks_for_one_a_refresh() {
    let (mut fake, mut app, window, a, _) = drawn(animated("a", 1, 1, "s=3", &[]), &echoing("b"));
    let refresh = fake.refresh_interval(window).unwrap();
    let mut seen = Vec::new();
    for _ in 0..20 {
        let before = Instant::now();
        let next = due(&mut fake, &mut app, window).expect("a frame due");
        let after = Instant::now();
        assert!(before + refresh <= next && next <= after + refresh);
        seen.push(pixel(&app, a));
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(seen.contains(&Some([255, 0, 0])) && seen.contains(&Some([0, 255, 0])));
}

#[test]
fn the_first_due_of_the_panes_images_is_the_window_s_next_frame() {
    // The sooner in either pane, and the keyboard in either.
    for (sooner_first, focus_first) in [(true, true), (true, false), (false, true), (false, false)]
    {
        let (first, second) = if sooner_first { (1, 2) } else { (2, 1) };
        let shown = |name, hours: u64| animated(name, hours * 3_600_000, 1, "s=3", &[STOP]);
        let (first, second) = (shown("a", first), shown("b", second));
        let (mut fake, mut app, window, a, b) = drawn(first, &second);
        click_in(&mut fake, &mut app, window, if focus_first { a } else { b });
        let next = due(&mut fake, &mut app, window);
        assert!(in_hours(next, 1), "{next:?}");
        // The sooner stopped, the other's; both stopped, none.
        let (sooner, later) = if sooner_first { (a, b) } else { (b, a) };
        step(&mut fake, &mut app, sooner, "did-0");
        let next = due(&mut fake, &mut app, window);
        assert!(in_hours(next, 2), "{next:?}");
        step(&mut fake, &mut app, later, "did-0");
        assert_eq!(due(&mut fake, &mut app, window), None);
    }
}

#[test]
fn an_animated_image_out_of_the_view_or_in_a_hidden_tab_asks_for_no_frame() {
    let lines = "i=0; while [ $i -lt 100 ]; do echo $i; i=$((i + 1)); done";
    let program = animated("a", 3_600_000, 1, "s=3", &[lines]);
    let (mut fake, mut app, window, a, _) = drawn(program, &echoing("b"));
    assert!(in_hours(due(&mut fake, &mut app, window), 1));
    // Another tab shows; then its own again.
    let shown = app.windows[&window].window;
    let first = app.workspace.window(shown).unwrap().active_tab();
    let pane = app.spawn_pane(
        &fake,
        &quiet(),
        &Environment::default(),
        app.pane(window).grid(),
        &lokyr_vt_core::terminal::Colors::default(),
    );
    let second = app.workspace.open_tab(shown, pane, 1).unwrap();
    app.workspace.activate_tab(second);
    assert_eq!(due(&mut fake, &mut app, window), None);
    app.workspace.activate_tab(first);
    assert!(in_hours(due(&mut fake, &mut app, window), 1));
    // Scrolled out of the screen by its program's lines, and back in view.
    step(&mut fake, &mut app, a, "did-0");
    assert_eq!(due(&mut fake, &mut app, window), None);
    assert_eq!(pixel(&app, a), None);
    app.workspace.pane(a).unwrap().scroll(Scroll::Top);
    assert!(in_hours(due(&mut fake, &mut app, window), 1));
    assert_eq!(pixel(&app, a), Some([255, 0, 0]));
    app.workspace.pane(a).unwrap().scroll(Scroll::Bottom);
    assert_eq!(due(&mut fake, &mut app, window), None);
}
