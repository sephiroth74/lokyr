//! The windows' background image: its file read off the main thread at the
//! size that the windows show it at, its place under all that the panes
//! draw, of each look, and what a file that shows none tells.

use std::path::Path;
use std::sync::mpsc;

use lokyr_kernel::workspace::Direction;
use lokyr_platform_core::{ImageSizer, SizedImage};
use lokyr_render_core::{PictureId, Rect};

use super::motion::{at_rest, box_of, frame_at, split, two_at_rest, until_shown, within};
use super::*;

/// The sizes that the images were decoded at, in order.
type Asked = Arc<Mutex<Vec<(u32, u32)>>>;

/// The longest wait for another thread, which a busy machine takes long to
/// run.
const WAIT: Duration = Duration::from_secs(30);

/// A decoder of files that hold an image's size alone, as `400x300`, which
/// keeps the sizes that it is asked for in `asked`.
fn sizer(asked: &Asked) -> ImageSizer {
    let asked = Arc::clone(asked);
    Arc::new(move |data, size| {
        let text = std::str::from_utf8(&data).ok()?;
        let (width, height) = text.trim().split_once('x')?;
        let own = (width.parse().ok()?, height.parse().ok()?);
        let (width, height) = size(own);
        asked.lock().unwrap().push((width, height));
        let bytes = width as usize * height as usize * 4;
        Some(SizedImage {
            own,
            width,
            height,
            rgba: memmap2::MmapMut::map_anon(bytes).unwrap(),
        })
    })
}

/// A folder of its own for `test`, of `files`, each a name and its text.
fn folder(test: &str, files: &[(&str, &str)]) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("lokyr-app-wallpaper-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    for (name, text) in files {
        std::fs::write(folder.join(name), text).unwrap();
    }
    folder
}

/// `config`, of the background image of `file` in `folder`, and of the keys
/// of `[window]` in `more`.
fn of_image(mut config: Config, folder: &Path, file: &str, more: &str) -> Config {
    let path = folder.join(file);
    let text = format!(
        "[window]\nbackground-image = \"{}\"\n{more}",
        path.display()
    );
    let window = Config::parse(&text, Path::new("config.toml"))
        .unwrap()
        .window;
    config.window.background_image = window.background_image;
    config.window.background_image_fit = window.background_image_fit;
    config.window.background_image_opacity = window.background_image_opacity;
    config
}

/// The app of `config`, drawn, whose window of 1600 by 992 pixels runs a
/// program that writes nothing, its images decoded by [`sizer`]: it shows
/// `config`'s once it has that size, as no window was larger.
fn drawn(config: Config) -> (Fake, App, WindowId, Asked) {
    let mut none = config.clone();
    none.window.background_image = None;
    let (mut fake, mut app, window) = super::scrollbars::drawn(none, quiet());
    let asked = Asked::default();
    fake.set_image_sizer(sizer(&asked));
    fake.send(&mut app, window, WindowEvent::Resized(points(800.0, 496.0)));
    fake.send(&mut app, window, WindowEvent::Frame);
    app.apply(&mut fake, config);
    (fake, app, window, asked)
}

/// What shows of a background image: where, of which picture, where a copy
/// of it goes, whether copies repeat, and its opacity.
type Shown = (Rect, PictureId, Rect, bool, f32);

/// The images that `items` draw, with their places among them.
fn images(items: &[Item]) -> Vec<(usize, Shown)> {
    let image = |(at, item): (usize, &Item)| match item {
        Item::Wallpaper {
            rect,
            picture,
            copy,
            repeats,
            opacity,
        } => Some((at, (*rect, *picture, *copy, *repeats, *opacity))),
        _ => None,
    };
    items.iter().enumerate().filter_map(image).collect()
}

/// The images of the window's last frame, with their places among its
/// drawings.
fn shown(app: &App, window: WindowId) -> Vec<(usize, Shown)> {
    let frame = app.windows[&window].shown.as_ref().expect("a frame");
    images(&frame.items)
}

/// Runs the app until its window shows an image, or none.
fn until(fake: &mut Fake, app: &mut App, window: WindowId, there: bool) {
    fake.send(app, window, WindowEvent::Frame);
    run_until(fake, app, |_, app| {
        !app.wallpaper.is_loading() && shown(app, window).is_empty() != there
    });
}

fn rect(x: i32, y: i32, width: u32, height: u32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

/// The text of the notice that shows, if any.
fn told(app: &App) -> Option<&str> {
    let diagnostic = app.diagnostics.shown_diagnostic()?;
    assert_eq!(diagnostic.about, About::BackgroundImage);
    Some(&diagnostic.text)
}

/// The pictures that the renderer let go.
fn let_go(app: &App) -> &[PictureId] {
    &app.drawing.as_ref().unwrap().renderer.dropped
}

#[test]
fn the_image_shows_under_the_cells_once_its_file_is_read_and_asks_for_no_frame_more() {
    let folder = folder("shows", &[("hills", "4000x3000")]);
    let config = of_image(unpadded(), &folder, "hills", "");
    let (mut fake, mut app, window, asked) = drawn(config);
    // No window waits for it: the first frame has none.
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(shown(&app, window), []);
    until(&mut fake, &mut app, window, true);
    // Over the whole window, before all else, cut alike above and below, of
    // 30 % unless the config says otherwise.
    let [(at, (place, _, copy, repeats, opacity))] = shown(&app, window)[..] else {
        panic!("one image: {:?}", shown(&app, window));
    };
    assert_eq!((at, place), (0, rect(0, 0, 1600, 992)));
    assert_eq!((copy, repeats), (rect(0, -104, 1600, 1200), false));
    assert_eq!(opacity, 0.3);
    // Decoded once, off the main thread, for a window of 2048 by 1024 at
    // most, not whole.
    frames_until_drawn(&mut fake, &mut app, window);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(!fake.window(window).unwrap().frame_requested);
    assert_eq!(*asked.lock().unwrap(), [(2048, 1536)]);
    assert_eq!(told(&app), None);
    assert_eq!(app.drawing.as_ref().unwrap().renderer.stale, 0);
}

#[test]
fn each_fit_and_the_opacity_apply_as_the_config_is_saved_of_the_file_read_already() {
    let folder = folder("fits", &[("tile", "300x200")]);
    let of = |more: &str| of_image(unpadded(), &folder, "tile", more);
    let (mut fake, mut app, window, asked) = drawn(of(""));
    until(&mut fake, &mut app, window, true);
    // Never larger than its own size, which the frame stretches.
    assert_eq!(*asked.lock().unwrap(), [(300, 200)]);
    let mut look = |more: &str| {
        app.apply(&mut fake, of(more));
        fake.send(&mut app, window, WindowEvent::Frame);
        let [(_, (place, _, copy, repeats, opacity))] = shown(&app, window)[..] else {
            panic!("one image: {:?}", shown(&app, window));
        };
        (place, copy, repeats, opacity)
    };
    // Whole, in the middle; of its own size, a pixel a point, at a scale of
    // 2; once in the middle, or again and again from the corner.
    let whole = rect(0, 0, 1600, 992);
    let contained = rect(56, 0, 1488, 992);
    let middle = rect(500, 296, 600, 400);
    assert_eq!(
        look("background-image-fit = \"contain\"\n"),
        (contained, contained, false, 0.3)
    );
    assert_eq!(
        look("background-image-fit = \"center\"\nbackground-image-opacity = 1.0\n"),
        (middle, middle, false, 1.0)
    );
    assert_eq!(
        look("background-image-fit = \"tile\"\nbackground-image-opacity = 0.5\n"),
        (whole, rect(0, 0, 600, 400), true, 0.5)
    );
    assert_eq!(asked.lock().unwrap().len(), 1);
}

#[test]
fn a_window_larger_than_any_before_decodes_it_larger_and_shows_it_meanwhile() {
    let folder = folder("grows", &[("hills", "8000x6000")]);
    let config = of_image(unpadded(), &folder, "hills", "");
    let (mut fake, mut app, window, asked) = drawn(config);
    until(&mut fake, &mut app, window, true);
    let first = shown(&app, window)[0].1.1;
    // A little larger, within the step, the same picture; then of 3000
    // pixels, the same until the larger one is there.
    fake.send(&mut app, window, WindowEvent::Resized(points(900.0, 500.0)));
    frames_until_drawn(&mut fake, &mut app, window);
    assert_eq!(shown(&app, window)[0].1.1, first);
    fake.send(
        &mut app,
        window,
        WindowEvent::Resized(points(1500.0, 900.0)),
    );
    fake.send(&mut app, window, WindowEvent::Frame);
    let (_, picture, copy, ..) = shown(&app, window)[0].1;
    assert_eq!((picture, copy), (first, rect(0, -225, 3000, 2250)));
    run_until(&mut fake, &mut app, |_, app| {
        shown(app, window)[0].1.1 != first
    });
    assert_eq!(let_go(&app), [first]);
    // Smaller again, it keeps the larger one.
    fake.send(&mut app, window, WindowEvent::Resized(points(400.0, 300.0)));
    frames_until_drawn(&mut fake, &mut app, window);
    assert!(!app.wallpaper.is_loading());
    // And a file that changed meanwhile is decoded for the largest window
    // so far, as another may be as large, which it asks a frame for.
    app.reload_wallpaper(&mut fake);
    assert!(fake.window(window).unwrap().frame_requested);
    fake.send(&mut app, window, WindowEvent::Frame);
    run_until(&mut fake, &mut app, |_, app| !app.wallpaper.is_loading());
    // And of any size, some 16 million pixels at most.
    let large = WindowEvent::Resized(points(4000.0, 900.0));
    fake.send(&mut app, window, large);
    fake.send(&mut app, window, WindowEvent::Frame);
    run_until(&mut fake, &mut app, |_, app| !app.wallpaper.is_loading());
    frames_until_drawn(&mut fake, &mut app, window);
    assert_eq!(
        *asked.lock().unwrap(),
        [(2048, 1536), (3072, 2304), (3072, 2304), (4730, 3547)]
    );
}

#[test]
fn a_panorama_is_decoded_as_sharp_as_it_shows() {
    // Much wider than the window, of which it shows a part: as tall as the
    // window has it, its own size here, rather than small of its width; and
    // of a side within what the graphics take.
    let folder = folder("panorama", &[("wide", "9000x1000"), ("long", "100x30000")]);
    let of = |file: &str| of_image(unpadded(), &folder, file, "");
    let (mut fake, mut app, window, asked) = drawn(of("wide"));
    until(&mut fake, &mut app, window, true);
    app.apply(&mut fake, of("long"));
    fake.send(&mut app, window, WindowEvent::Frame);
    run_until(&mut fake, &mut app, |_, app| !app.wallpaper.is_loading());
    frames_until_drawn(&mut fake, &mut app, window);
    assert_eq!(*asked.lock().unwrap(), [(9000, 1000), (55, 16384)]);
}

#[test]
fn a_file_that_shows_no_image_is_told_and_one_that_does_or_none_resolves_it() {
    let folder = folder("wrong", &[("text", "a text"), ("hills", "400x300")]);
    // A file larger than any image, of no blocks on the disk, and a pipe
    // that no one writes to, which a read would wait on.
    let large = std::fs::File::create(folder.join("large")).unwrap();
    large.set_len((256 << 20) + 1).unwrap();
    let pipe = std::process::Command::new("mkfifo")
        .arg(folder.join("pipe"))
        .status();
    assert!(pipe.unwrap().success());
    let (mut fake, mut app, window, asked) = drawn(unpadded());
    fake.send(&mut app, window, WindowEvent::Frame);
    let of = |file: &str| of_image(unpadded(), &folder, file, "");
    for (file, why) in [
        ("missing", "No such file or directory (os error 2)"),
        ("", "it is no file"),
        ("pipe", "it is no file"),
        ("large", "it is larger than 256 MiB"),
        ("text", "it is no image that the system opens"),
    ] {
        app.apply(&mut fake, of(file));
        let path = folder.join(file);
        let text = format!(
            "`background-image` of `[window]` shows no image: {}: {why}",
            path.display()
        );
        run_until_or(
            &mut fake,
            &mut app,
            |_, app| told(app) == Some(&text),
            |app| format!("{:?} rather than {text}", told(app)),
        );
        // Not read again at each frame.
        frames_until_drawn(&mut fake, &mut app, window);
        assert!(!app.wallpaper.is_loading());
        assert_eq!(shown(&app, window), []);
    }
    assert_eq!(asked.lock().unwrap().len(), 0);
    // An image, and it is told no more.
    app.apply(&mut fake, of("hills"));
    until(&mut fake, &mut app, window, true);
    assert_eq!(told(&app), None);
    // Another file that shows none takes the image away; a config of none
    // resolves its notice.
    app.apply(&mut fake, of("text"));
    run_until(&mut fake, &mut app, |_, app| told(app).is_some());
    until(&mut fake, &mut app, window, false);
    assert_eq!(let_go(&app).len(), 1);
    app.apply(&mut fake, unpadded());
    assert_eq!(told(&app), None);
}

#[test]
fn a_file_that_showed_none_is_read_again_as_the_config_is_saved() {
    let folder = folder("saved", &[("hills", "a text")]);
    let config = of_image(unpadded(), &folder, "hills", "");
    let (mut fake, mut app, window, _) = drawn(config.clone());
    fake.send(&mut app, window, WindowEvent::Frame);
    run_until(&mut fake, &mut app, |_, app| told(app).is_some());
    // Its watch aside, whose events a busy system delays.
    app.wallpaper.stop_watch();
    std::fs::write(folder.join("hills"), "400x300").unwrap();
    app.apply(&mut fake, config);
    until(&mut fake, &mut app, window, true);
    assert_eq!(told(&app), None);
}

#[test]
fn another_file_takes_the_image_s_place_once_it_is_read_and_none_takes_it_away_at_once() {
    let folder = folder("another", &[("hills", "400x300"), ("sea", "800x300")]);
    let of = |file: &str| of_image(unpadded(), &folder, file, "");
    let (mut fake, mut app, window, _) = drawn(of("hills"));
    until(&mut fake, &mut app, window, true);
    let hills = shown(&app, window)[0].1.1;
    // The one that shows stays until the other is there.
    app.apply(&mut fake, of("sea"));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(shown(&app, window)[0].1.1, hills);
    assert_eq!(let_go(&app), []);
    run_until(&mut fake, &mut app, |_, app| {
        shown(app, window)[0].1.1 != hills
    });
    let sea = shown(&app, window)[0].1.1;
    assert_eq!(let_go(&app), [hills]);
    app.apply(&mut fake, unpadded());
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(shown(&app, window), []);
    assert_eq!(let_go(&app), [hills, sea]);
    assert_eq!(app.drawing.as_ref().unwrap().renderer.stale, 0);
}

/// Waits until the image's file is watched, which a thread sees to.
#[track_caller]
fn watched(app: &App) {
    let deadline = Instant::now() + WAIT;
    while !app.wallpaper.is_watching() {
        assert!(Instant::now() < deadline, "the file not watched in time");
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn a_changed_file_shows_anew_through_its_watch() {
    let folder = folder("changed", &[("hills", "400x300")]);
    let config = of_image(unpadded(), &folder, "hills", "");
    let (mut fake, mut app, window, _) = drawn(config);
    until(&mut fake, &mut app, window, true);
    let first = shown(&app, window)[0].1.1;
    watched(&app);
    // As an app that starts with it does once it is up.
    let config = of_image(unpadded(), &folder, "hills", "");
    let (_, other, _) = super::scrollbars::drawn(config, quiet());
    watched(&other);
    std::fs::write(folder.join("hills"), "300x400").unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        shown(app, window)[0].1.1 != first && !app.wallpaper.is_loading()
    });
    // Of its new shape.
    let (.., copy, _, _) = shown(&app, window)[0].1;
    assert_eq!((copy.width, copy.height), (1600, 2133));
    assert!(let_go(&app).contains(&first));
}

/// Waits, as the main thread does something else, until `left` readings of
/// the image's file are under way.
#[track_caller]
fn readings_left(app: &App, left: usize) {
    let deadline = Instant::now() + WAIT;
    while app.wallpaper.readings() > left {
        assert!(Instant::now() < deadline, "the readings not over in time");
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn a_file_changed_again_as_it_is_read_shows_what_its_last_change_left_whichever_reading_ends_first()
{
    let folder = folder("again", &[]);
    let config = of_image(unpadded(), &folder, "hills", "");
    // The first reading ends before the change is told, before the second
    // starts, before it ends, or after.
    for (order, first) in [("told", 0), ("before", 0), ("within", 0), ("after", 1)] {
        std::fs::write(folder.join("hills"), "400x300").unwrap();
        let (mut fake, mut app, window, _) = drawn(unpadded());
        // A decoder that waits for the test at each image, each its own way.
        let (gates, waits): (Vec<_>, Vec<_>) = (0..2).map(|_| mpsc::channel::<()>()).unzip();
        let (began, begins) = mpsc::channel::<()>();
        let (waits, inner) = (Mutex::new(waits.into_iter()), sizer(&Asked::default()));
        fake.set_image_sizer(Arc::new(move |data, size| {
            let wait = waits.lock().unwrap().next()?;
            began.send(()).ok()?;
            wait.recv_timeout(WAIT).ok()?;
            inner(data, size)
        }));
        app.apply(&mut fake, config.clone());
        app.wallpaper.stop_watch();
        fake.send(&mut app, window, WindowEvent::Frame);
        begins.recv_timeout(WAIT).unwrap();
        // Read, not decoded yet, as the file changes: the next frame starts
        // its next reading.
        std::fs::write(folder.join("hills"), "300x300").unwrap();
        if order == "told" {
            gates[0].send(()).unwrap();
            readings_left(&app, 0);
        }
        app.reload_wallpaper(&mut fake);
        app.wallpaper.stop_watch();
        if order == "before" {
            gates[0].send(()).unwrap();
            readings_left(&app, 0);
        }
        fake.deliver_wake(&mut app);
        fake.send(&mut app, window, WindowEvent::Frame);
        begins.recv_timeout(WAIT).unwrap();
        assert!(app.wallpaper.is_loading(), "{order}");
        if ["within", "after"].contains(&order) {
            gates[first].send(()).unwrap();
            readings_left(&app, 1);
        }
        if order == "within" {
            fake.deliver_wake(&mut app);
            fake.send(&mut app, window, WindowEvent::Frame);
        }
        assert_eq!(shown(&app, window), [], "{order}");
        gates[1 - first].send(()).unwrap();
        readings_left(&app, 0);
        until(&mut fake, &mut app, window, true);
        let (.., copy, _, _) = shown(&app, window)[0].1;
        assert_eq!((copy.width, copy.height), (1600, 1600), "{order}");
        assert_eq!(told(&app), None);
    }
}

#[test]
fn a_platform_that_decodes_no_files_shows_none_and_tells_nothing() {
    let folder = folder("none", &[("hills", "400x300")]);
    let config = of_image(unpadded(), &folder, "hills", "");
    let (mut fake, mut app, window) = super::scrollbars::drawn(config, quiet());
    frames_until_drawn(&mut fake, &mut app, window);
    assert_eq!(shown(&app, window), []);
    assert!(!app.wallpaper.is_loading());
    assert_eq!(told(&app), None);
}

#[test]
fn an_opaque_titlebar_goes_over_the_image() {
    let folder = folder("titlebar", &[("hills", "400x300")]);
    let mut config = of_image(unpadded(), &folder, "hills", "");
    config.window.background_opacity = 0.5.try_into().unwrap();
    config.window.opaque_titlebar = true;
    let drawing = Drawing::new(lokyr_text_core::FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    fake.set_bar(28.0);
    fake.set_image_sizer(sizer(&Asked::default()));
    let mut app = App::new(Some(drawing), config, None).with_program(quiet());
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    app.windows.get_mut(&window).unwrap().surface = Some(fakes::Surface::default());
    until(&mut fake, &mut app, window, true);
    let state = &app.windows[&window];
    let items = &state.shown.as_ref().unwrap().items;
    assert_eq!(shown(&app, window)[0].0, 0);
    let bar = items
        .iter()
        .position(|item| matches!(item, Item::Rect { rect, color } if rect.y == 0 && rect.height == 56 && color.alpha == 1.0));
    assert_eq!(bar, Some(1));
}

#[test]
fn each_card_shows_its_part_of_the_image_over_its_box() {
    let folder = folder("cards", &[("hills", "400x300")]);
    let (mut fake, mut app, window, (a, b), started) = two_at_rest(false);
    fake.set_image_sizer(sizer(&Asked::default()));
    let config = of_image(app.config.clone(), &folder, "hills", "");
    app.apply(&mut fake, config);
    until(&mut fake, &mut app, window, true);
    let rooms: Vec<Rect> = [a, b]
        .iter()
        .map(|pane| {
            let tiles = &app.windows[&window].tiles;
            tiles.iter().find(|(of, _)| of == pane).unwrap().1
        })
        .collect();
    let images = shown(&app, window);
    let places: Vec<(usize, Rect)> = images.iter().map(|(at, shown)| (*at, shown.0)).collect();
    // The cards' boxes first, all in one, then each part.
    assert_eq!(places, [(1, rooms[0]), (2, rooms[1])]);
    // Of one image across the window, wherever the cards are.
    assert_eq!(images[0].1.2, images[1].1.2);
    // A third pane that comes and one that slides: each its part over its
    // box, before its cells, and the one at rest its own.
    let c = split(&mut fake, &mut app, window, b, Direction::Vertical);
    until_shown(&mut fake, &mut app, window, c, "ready");
    frame_at(
        &mut fake,
        &mut app,
        window,
        started + Duration::from_millis(40),
    );
    let tiles = app.windows[&window].tiles.clone();
    let of = |pane| tiles.iter().find(|(of, _)| *of == pane).unwrap().1;
    let places: Vec<Rect> = shown(&app, window)
        .iter()
        .map(|(_, shown)| shown.0)
        .collect();
    assert_eq!(places[0], rooms[0]);
    for pane in [b, c] {
        assert!(places[1..].contains(&of(pane)), "{places:?} {tiles:?}");
        let (over_box, _) = within(&app, window, of(pane));
        assert!(matches!(over_box, Item::Wallpaper { rect, .. } if rect == of(pane)));
    }
}

#[test]
fn a_pane_that_slides_in_the_plain_look_takes_its_part_of_the_image_with_it() {
    let folder = folder("slides", &[("hills", "400x300")]);
    let (mut fake, mut app, window, (_, b), started) = two_at_rest(true);
    fake.set_image_sizer(sizer(&Asked::default()));
    let config = of_image(app.config.clone(), &folder, "hills", "");
    app.apply(&mut fake, config);
    until(&mut fake, &mut app, window, true);
    // At rest, one image under both.
    assert_eq!(shown(&app, window).len(), 1);
    let c = split(&mut fake, &mut app, window, b, Direction::Vertical);
    until_shown(&mut fake, &mut app, window, c, "ready");
    frame_at(
        &mut fake,
        &mut app,
        window,
        started + Duration::from_millis(40),
    );
    let tiles = app.windows[&window].tiles.clone();
    assert_eq!(shown(&app, window).len(), 3);
    for pane in [b, c] {
        let room = tiles.iter().find(|(of, _)| *of == pane).unwrap().1;
        let (over_box, _) = within(&app, window, room);
        assert!(matches!(over_box, Item::Wallpaper { rect, .. } if rect == room));
    }
}

#[test]
fn a_floating_pane_and_the_settings_keep_their_own_background() {
    let folder = folder("own", &[("hills", "400x300")]);
    let (mut fake, mut app, window, _) = at_rest(Config::default());
    fake.set_image_sizer(sizer(&Asked::default()));
    app.animates = false;
    let config = of_image(app.config.clone(), &folder, "hills", "");
    app.apply(&mut fake, config);
    fake.send_app(&mut app, AppEvent::Command(NEW_FLOATING.to_owned()));
    let pane = app.focused(window).unwrap();
    until(&mut fake, &mut app, window, true);
    until_shown(&mut fake, &mut app, window, pane, "ready");
    // One image, under the floating pane's box, which covers it.
    let [(at, _)] = shown(&app, window)[..] else {
        panic!("one image: {:?}", shown(&app, window));
    };
    let room = box_of(&app, window, pane);
    let items = &app.windows[&window].shown.as_ref().unwrap().items;
    let boxed = items.iter().position(|item| {
        matches!(item, Item::Shapes(shapes) if shapes.iter().any(|shape| shape.rect == room))
    });
    assert!(boxed.is_some_and(|boxed| boxed > at), "{boxed:?}");
    // The settings, in a window of their own look.
    let settings = super::settings_tab::open(&mut fake, &mut app, SETTINGS_TAB);
    assert_eq!(shown(&app, settings), []);
}

#[test]
fn a_man_page_s_window_shows_none() {
    let folder = folder("man", &[("hills", "400x300")]);
    let config = of_image(unpadded(), &folder, "hills", "");
    let (mut fake, mut app, window, _) = drawn(config);
    until(&mut fake, &mut app, window, true);
    let page = app.open_window_running(&mut fake, &quiet(), Some("man ls".to_owned()), None);
    let page = page.expect("the page's window");
    app.windows.get_mut(&page).unwrap().surface = Some(fakes::Surface::default());
    fake.send(&mut app, page, WindowEvent::Frame);
    assert_eq!(shown(&app, page), []);
    assert_eq!(shown(&app, window).len(), 1);
}

#[test]
fn the_pinned_prompt_rows_show_their_part_of_the_image_over_their_band() {
    let folder = folder("pinned", &[("hills", "400x300")]);
    let program = shell(concat!(
        "m() { printf '\\033]133;%s\\007' \"$1\"; }\n",
        "m A; printf 'user ~/dir\\r\\n$ '; m B; echo 'seq 80'; m C; seq 80; m 'D;0'; ",
        "m A; printf '$ '; m B; sleep 30\n",
    ));
    let config = of_image(all_plugins(""), &folder, "hills", "");
    let (mut fake, mut app, window) = super::scrollbars::drawn(config, program);
    fake.set_image_sizer(sizer(&Asked::default()));
    fake.send(&mut app, window, WindowEvent::Resized(points(800.0, 496.0)));
    until(&mut fake, &mut app, window, true);
    let pane = app.windows[&window].views[0].pane;
    super::marks::framed_until(&mut fake, &mut app, window, |app| {
        let pane = app.workspace.pane(pane).unwrap();
        pane.snapshot().sticky().is_some() && shown(app, window).len() == 2
    });
    let [(first, _), (at, (band, .., copy, _, _))] = shown(&app, window)[..] else {
        panic!("two images");
    };
    // The window's, then that of the two rows at its top, over the band
    // that takes the rows' place under them, and under their cells.
    assert_eq!((first, copy.width), (0, 1600));
    assert_eq!((band.x, band.y), (0, 0));
    let items = &app.windows[&window].shown.as_ref().unwrap().items;
    assert!(
        matches!(&items[at - 1], Item::Shapes(shapes) if shapes[0].rect == band && shapes[0].knockout)
    );
    assert!(matches!(items[at + 1], Item::Cells(_)));
}

#[test]
fn a_tab_s_picture_holds_the_part_of_the_image_behind_its_panes() {
    let folder = folder("picture", &[("hills", "400x300")]);
    let config = of_image(Config::default(), &folder, "hills", "");
    let (mut fake, mut app, window, _) = drawn(config);
    until(&mut fake, &mut app, window, true);
    let tab = app
        .workspace
        .window(app.windows[&window].window)
        .unwrap()
        .active_tab();
    let (_, _, copy, ..) = shown(&app, window)[0].1;
    let room = app.windows[&window].panes_room.unwrap();
    let (picture, size, _) = app.tab_picture(&fake, window, tab).unwrap();
    let renderer = &app.drawing.as_ref().unwrap().renderer;
    let (_, _, list) = renderer.made.iter().find(|made| made.0 == picture).unwrap();
    let [(0, (place, _, moved, ..))] = images(&list.items)[..] else {
        panic!("one image first: {:?}", images(&list.items));
    };
    assert_eq!(place, rect(0, 0, size.0, size.1));
    assert_eq!(
        moved,
        Rect {
            x: copy.x - room.x,
            y: copy.y - room.y,
            ..copy
        }
    );
}
