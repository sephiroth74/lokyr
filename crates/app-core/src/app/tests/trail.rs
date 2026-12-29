//! The tests of the trail that the cursor leaves as it jumps.

use std::time::Duration;

use lokyr_kernel::commands::{Category, Command};
use lokyr_kernel::plugins::{Cx, Plugin};
use lokyr_platform_core::{Layer, LayerPlace, Trail};

use super::*;

/// A program that has the cursor jump to a cell at each key: `a` to the
/// sixth row's fortieth column, `b` to the second row's third; a step at
/// `s`; and, at `l`, a jump a while after, of its own.
const JUMPING: &str = r#"stty raw -echo; printf 'ready '
while :; do case "$(head -c 1)" in
a) printf '\033[6;40H' ;;
b) printf '\033[2;3H' ;;
s) printf '\033[C' ;;
l) sleep 0.7; printf '\033[9;60H' ;;
esac; done"#;

/// The app of `config`, which animates, its window running [`JUMPING`],
/// whose jumps all answer the user, whatever the time that they take.
fn jumping(config: Config) -> (Fake, App, WindowId) {
    jumping_with(config, |app| app)
}

/// As [`jumping`], of the app that `with` makes of it before it starts.
fn jumping_with(mut config: Config, with: impl FnOnce(App) -> App) -> (Fake, App, WindowId) {
    config.cursor.trail = true;
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = with(App::new(Some(drawing), config, None).with_program(shell(JUMPING)));
    app.animates = true;
    app.cursor_answers = Some(true);
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    let state = app.windows.get_mut(&window).unwrap();
    state.surface = Some(fakes::Surface::default());
    state.cursor_layer.surface = Some(fakes::Surface::default());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    frames_until_drawn(&mut fake, &mut app, window);
    assert_eq!(trails(&fake, window), []);
    (fake, app, window)
}

fn place(fake: &Fake, window: WindowId) -> LayerPlace {
    fake.window(window).unwrap().layers[&Layer::Cursor]
}

fn trails(fake: &Fake, window: WindowId) -> Vec<Option<Trail>> {
    fake.window(window).unwrap().trails.clone()
}

/// Types `text`'s key, and the cursor's layer's places before and once it
/// moved.
fn jump(fake: &mut Fake, app: &mut App, window: WindowId, text: &str) -> (LayerPlace, LayerPlace) {
    let before = place(fake, window);
    fake.send(app, window, typed(KeyCode::KeyA, text, false));
    run_until(fake, app, |fake, _| {
        fake.window(window)
            .and_then(|state| state.layers.get(&Layer::Cursor))
            .is_some_and(|place| place.origin != before.origin)
    });
    (before, place(fake, window))
}

#[test]
fn a_jump_of_the_cursor_leaves_a_trail_and_a_step_none() {
    let (mut fake, mut app, window) = jumping(unpadded());
    let (was, is) = jump(&mut fake, &mut app, window, "a");
    let shown = trails(&fake, window);
    let [Some(trail)] = shown[..] else {
        panic!("{shown:?}");
    };
    assert_eq!(
        (trail.tail, trail.head, trail.to),
        (was.origin, was.origin, is.origin)
    );
    assert_eq!(trail.size, is.size);
    assert_eq!((trail.duration, trail.slide), (cursor::TRAIL, None));
    // Of the cursor's color, which reads through.
    let drawn = app.windows[&window].cursor_layer.drawn.as_ref().unwrap();
    let color = drawn.0.cursor.unwrap().color;
    assert_eq!(
        trail.color,
        [
            f64::from(color.red),
            f64::from(color.green),
            f64::from(color.blue),
            f64::from(color.alpha * cursor::TRAIL_OPACITY),
        ]
    );
    // A step to the next cell, and a frame of no move, leave none.
    jump(&mut fake, &mut app, window, "s");
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(trails(&fake, window).len(), 1);
}

#[test]
fn a_cursor_that_slides_leads_its_trail() {
    let mut config = unpadded();
    config.cursor.movement = cursor::Movement::Snappy;
    let (mut fake, mut app, window) = jumping(config);
    let (_, is) = jump(&mut fake, &mut app, window, "a");
    assert!(is.slide.is_some());
    let trail = trails(&fake, window)[0].unwrap();
    assert_eq!(trail.slide, is.slide);
}

#[test]
fn no_trail_shows_where_nothing_animates_nor_as_the_config_says() {
    let (mut fake, mut app, window) = jumping(unpadded());
    fake.set_reduce_motion(true);
    jump(&mut fake, &mut app, window, "a");
    fake.set_reduce_motion(false);
    app.config.window.animations = false;
    jump(&mut fake, &mut app, window, "b");
    app.config.window.animations = true;
    app.config.cursor.trail = false;
    jump(&mut fake, &mut app, window, "a");
    assert_eq!(trails(&fake, window), []);
    // Off by default.
    assert!(!Config::default().cursor.trail);
    app.config.cursor.trail = true;
    jump(&mut fake, &mut app, window, "b");
    assert_eq!(trails(&fake, window).len(), 1);
}

#[test]
fn a_program_s_jumps_of_its_own_leave_no_trail() {
    let (mut fake, mut app, window) = jumping(unpadded());
    app.cursor_answers = None;
    // Past the time of an answer to a key, however late the frame.
    jump(&mut fake, &mut app, window, "l");
    assert_eq!(trails(&fake, window), []);
    // In time, unless the machine is slow, at which it jumps again.
    for text in ["a", "b"].into_iter().cycle().take(200) {
        jump(&mut fake, &mut app, window, text);
        if !trails(&fake, window).is_empty() {
            break;
        }
    }
    assert!(!trails(&fake, window).is_empty());
}

#[test]
fn what_moves_under_a_trail_takes_it_away() {
    let (mut fake, mut app, window) = jumping(unpadded());
    // A trail that shows on, however slow the machine.
    let lasts = |app: &mut App| {
        let state = app.windows.get_mut(&window).unwrap();
        let (_, start) = state.trail.as_mut().expect("a trail");
        *start += Duration::from_secs(3600);
    };
    jump(&mut fake, &mut app, window, "a");
    lasts(&mut app);
    // A new size of the text.
    let before = place(&fake, window);
    fake.send_app(&mut app, AppEvent::Command("font.bigger".to_owned()));
    run_until(&mut fake, &mut app, |fake, _| {
        place(fake, window).size != before.size
    });
    let shown = trails(&fake, window);
    assert_eq!((shown.len(), shown[1]), (2, None));
    assert!(app.windows[&window].trail.is_none());
    // Another, once the new size's frames are drawn, whose rows all moved.
    frames_until_drawn(&mut fake, &mut app, window);
    for text in ["b", "a"].into_iter().cycle().take(200) {
        jump(&mut fake, &mut app, window, text);
        if app.windows[&window].trail.is_some() {
            break;
        }
    }
    let shown = trails(&fake, window);
    assert!(shown.last().is_some_and(Option::is_some));
    // One that ended is not taken away: it went by itself.
    let state = app.windows.get_mut(&window).unwrap();
    let (trail, start) = state.trail.as_mut().expect("a trail");
    trail.duration = Duration::ZERO;
    *start -= Duration::from_millis(1);
    let before = place(&fake, window);
    fake.send_app(&mut app, AppEvent::Command("font.bigger".to_owned()));
    run_until(&mut fake, &mut app, |fake, _| {
        place(fake, window).size != before.size
    });
    assert_eq!(trails(&fake, window), shown);
    assert!(app.windows[&window].trail.is_none());
}

/// A plugin that holds the cursor, as the copy mode does: `hopper.hop`
/// shows it 30 columns to the right of where it is.
struct Hopper(Option<(u16, i64)>);

impl Plugin for Hopper {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        cx.register_command(Command {
            name: "hopper.hop".to_owned(),
            title: "Hop".to_owned(),
            category: Category::View,
            capabilities: Vec::new(),
            params: Vec::new(),
            when: None,
        })
    }

    fn on_command(&mut self, cx: &mut Cx<'_>, _: &str, _: Args) -> Result<(), Error> {
        let pane = cx.focused_pane().expect("a focused pane");
        let from = match self.0 {
            Some(at) => at,
            None => cx.cursor_cell(pane)?.expect("the terminal's cursor"),
        };
        let at = (from.0 + 30, from.1);
        self.0 = Some(at);
        cx.show_cursor(pane, Some(at))
    }
}

#[test]
fn the_cursor_that_a_plugin_holds_leaves_a_trail_as_it_jumps() {
    let hopper = Box::new(Hopper(None));
    let (mut fake, mut app, window) =
        jumping_with(unpadded(), |app| app.with_plugin("lokyr/hopper", hopper));
    app.cursor_answers = None;
    // Its keys go to the plugin, not to the program, which nothing asks.
    run_until(&mut fake, &mut app, |_, app| {
        !app.pane(window).answers(Instant::now())
    });
    let before = place(&fake, window);
    fake.send_app(&mut app, AppEvent::Command("hopper.hop".to_owned()));
    run_until(&mut fake, &mut app, |fake, _| {
        place(fake, window).origin.x > before.origin.x
    });
    let shown = trails(&fake, window);
    let [Some(trail)] = shown[..] else {
        panic!("{shown:?}");
    };
    assert_eq!(
        (trail.tail, trail.to),
        (before.origin, place(&fake, window).origin)
    );
}
