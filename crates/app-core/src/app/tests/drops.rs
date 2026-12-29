//! What is dragged over a window and dropped on it: the program under the
//! pointer that asked for it takes it; else a drop pastes, as a paste does.

use lokyr_kernel::workspace::drops::FILES;
use lokyr_platform_core::{DragAnswer, Dragged};

use super::held::{asked, with_taker};
use super::panels::frames;
use super::panes::{middle_of, two_panes, two_panes_of};
use super::scrollbars::drawn;
use super::*;

/// A program that asks for the files and the images dropped on it, and
/// shows what it is told.
fn asking() -> Program {
    reader(ASK)
}

/// What it asks, as `printf` writes it.
const ASK: &str = "\\033]72;t=a;text/uri-list image/png\\033\\\\";

/// The program of `pane` says `message` of the protocol.
fn says(app: &App, pane: PaneId, message: &str) {
    let mut terminal = app.workspace.pane(pane).unwrap().terminal().unwrap();
    let bytes = format!("\x1b]72;{message}\x1b\\");
    lokyr_vt_core::parser::Parser::new().advance(&mut *terminal, bytes.as_bytes());
}

/// Two files dragged at `position`.
pub(super) fn files_at(position: Point) -> Dragged {
    Dragged {
        position,
        mods: Modifiers::NONE,
        files: true,
        types: Vec::new(),
        copies: true,
        moves: true,
    }
}

/// An image dragged at `position`, of no file, and of a type that the
/// program does not take.
fn image_at(position: Point) -> Dragged {
    Dragged {
        files: false,
        types: vec!["image/png".to_owned(), "image/tiff".to_owned()],
        moves: false,
        ..files_at(position)
    }
}

/// What the app answers of `dragged` over `window`.
pub(super) fn answered(
    fake: &mut Fake,
    app: &mut App,
    window: WindowId,
    dragged: Dragged,
) -> DragAnswer {
    fake.send(app, window, WindowEvent::DragOver(dragged));
    fake.window(window).unwrap().drag_answer.unwrap()
}

/// Everything on `pane`'s screen, its rows joined.
pub(super) fn told(app: &App, pane: PaneId) -> String {
    screen_of(app.workspace.pane(pane).unwrap()).concat()
}

/// Waits until `pane`'s screen holds `text`.
#[track_caller]
pub(super) fn until_told(fake: &mut Fake, app: &mut App, pane: PaneId, text: &str) {
    run_until_or(
        fake,
        app,
        |_, app| told(app, pane).contains(text),
        |app| format!("{text:?} in {:?}", told(app, pane)),
    );
}

const PATHS: [&str; 2] = ["/tmp/a file.txt", "/usr/bin"];

pub(super) fn dropped_files() -> WindowEvent {
    WindowEvent::Dropped(Dropped::Files(PATHS.map(PathBuf::from).to_vec()))
}

#[test]
fn a_program_that_asks_takes_the_files_dropped_on_it() {
    let (mut fake, mut app, window) = started_with(asking());
    let pane = app.focused(window).unwrap();
    // It is told where they are, and takes none until it says so.
    let over = files_at(cell(3, 2));
    let answer = answered(&mut fake, &mut app, window, over.clone());
    assert_eq!(answer, DragAnswer::Refuse);
    until_told(
        &mut fake,
        &mut app,
        pane,
        "^[]72;t=m:x=3:y=2:X=26:Y=34:o=3:m=0;text/uri-list^[\\",
    );
    says(&app, pane, "t=m:o=2;text/uri-list");
    let answer = answered(&mut fake, &mut app, window, over.clone());
    assert_eq!(answer, DragAnswer::Move);
    says(&app, pane, "t=m:o=1;text/uri-list");
    let answer = answered(&mut fake, &mut app, window, over);
    assert_eq!(answer, DragAnswer::Copy);
    // The drop is told, and no path is pasted: the program asks for them.
    fake.send(&mut app, window, dropped_files());
    until_told(&mut fake, &mut app, pane, "^[]72;t=M:x=3:y=2:");
    says(&app, pane, "t=r:x=1");
    app.workspace.pane(pane).unwrap().send_text("then");
    let list = "ZmlsZTovLy90bXAvYSUyMGZpbGUudHh0DQpmaWxlOi8vL3Vzci9iaW4";
    until_told(&mut fake, &mut app, pane, list);
    until_told(&mut fake, &mut app, pane, "then");
    assert!(!told(&app, pane).contains("/usr/bin"));
    // Its drag is over: the next drop that comes with none pastes.
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, dropped_files());
    until_told(&mut fake, &mut app, pane, "'/tmp/a file.txt' /usr/bin");
}

#[test]
fn a_program_takes_the_data_of_the_types_that_it_says() {
    let (mut fake, mut app, window) = started_with(asking());
    let pane = app.focused(window).unwrap();
    let over = image_at(cell(0, 0));
    answered(&mut fake, &mut app, window, over.clone());
    until_told(
        &mut fake,
        &mut app,
        pane,
        "o=1:m=0;image/png image/tiff^[\\",
    );
    says(&app, pane, "t=m:o=1;image/png");
    let answer = answered(&mut fake, &mut app, window, over);
    assert_eq!(answer, DragAnswer::Copy);
    fake.set_dragged_data(window, &[("image/tiff", b"tiff"), ("image/png", b"png")]);
    fake.send(&mut app, window, WindowEvent::Dropped(Dropped::Other));
    until_told(&mut fake, &mut app, pane, "t=M:");
    says(&app, pane, "t=r:x=1");
    says(&app, pane, "t=r:x=2");
    app.workspace.pane(pane).unwrap().send_text("then");
    until_told(&mut fake, &mut app, pane, "t=r:x=1:m=0;cG5n^[\\");
    // The data that it did not want never left the platform.
    until_told(&mut fake, &mut app, pane, "t=R:x=2:m=0;EIO:");
}

#[test]
fn the_data_of_a_drop_s_types_is_bounded_together() {
    let (mut fake, mut app, window) = started_with(asking());
    let pane = app.focused(window).unwrap();
    let over = image_at(cell(0, 0));
    answered(&mut fake, &mut app, window, over.clone());
    says(&app, pane, "t=m:o=1");
    answered(&mut fake, &mut app, window, over);
    let data = [("image/png", &[b'a'; 40][..]), ("image/tiff", &[b'a'; 40])];
    fake.set_dragged_data(window, &data);
    fake.send(&mut app, window, WindowEvent::Dropped(Dropped::Other));
    until_told(&mut fake, &mut app, pane, "t=M:");
    says(&app, pane, "t=r:x=1");
    says(&app, pane, "t=r:x=2");
    app.workspace.pane(pane).unwrap().send_text("then");
    until_told(&mut fake, &mut app, pane, "t=r:x=1:m=0;YWFh");
    until_told(&mut fake, &mut app, pane, "t=R:x=2:m=0;EIO:");
    // The files go by their paths, which leave the others their room.
    // Once the first drop's end is taken, as the refusal of a request after
    // it tells.
    says(&app, pane, "t=r:o=1");
    says(&app, pane, "t=r:x=9");
    app.workspace.pane(pane).unwrap().send_text("end");
    until_told(&mut fake, &mut app, pane, "t=R:x=9:m=0;EPERM:");
    let over = Dragged {
        types: vec!["image/png".to_owned()],
        ..files_at(cell(0, 0))
    };
    answered(&mut fake, &mut app, window, over.clone());
    says(&app, pane, "t=m:o=1");
    answered(&mut fake, &mut app, window, over);
    let data = [(FILES, &[b'b'; 40][..]), ("image/png", &[b'b'; 40])];
    fake.set_dragged_data(window, &data);
    fake.send(&mut app, window, dropped_files());
    until_told(&mut fake, &mut app, pane, "0;text/uri-list image/png");
    says(&app, pane, "t=r:x=2");
    app.workspace.pane(pane).unwrap().send_text("then");
    until_told(&mut fake, &mut app, pane, "t=r:x=2:m=0;YmJi");
}

#[test]
fn a_program_of_another_machine_is_told_of_the_files_alone() {
    let ask = format!("{ASK}\\033]72;t=a:x=1;1:00ff\\033\\\\");
    let (mut fake, mut app, window) = started_with(reader(&ask));
    let pane = app.focused(window).unwrap();
    let over = Dragged {
        types: vec!["text/plain".to_owned()],
        ..files_at(cell(0, 0))
    };
    answered(&mut fake, &mut app, window, over);
    until_told(&mut fake, &mut app, pane, "o=3:m=0;text/uri-list^[\\");
}

#[test]
fn a_program_s_scroll_bar_and_its_card_s_padding_are_its_place_too() {
    let mut config = unpadded();
    config.window.scrollbar = lokyr_kernel::config::Scrollbar::Always;
    let (mut fake, mut app, window) = drawn(config, asking());
    let pane = app.focused(window).unwrap();
    frames(&mut fake, &mut app, window);
    let scale = fake.window(window).unwrap().size.scale;
    let bar = app.windows[&window].bars[0].area;
    let at = Point {
        x: (f64::from(bar.x) + f64::from(bar.width) / 2.0) / scale,
        y: (f64::from(bar.y) + f64::from(bar.height) / 2.0) / scale,
    };
    assert_eq!(app.pane_at(&fake, window, at), None);
    answered(&mut fake, &mut app, window, files_at(at));
    until_told(&mut fake, &mut app, pane, "text/uri-list^[\\");
    // In the padding at the left of the second pane's card.
    let mut config = unpadded();
    config.window.padding_x = 6.0.try_into().unwrap();
    let named = |name| reader(&format!("{ASK}ready-{name} "));
    let (mut fake, mut app, window, _, other) = two_panes_of(config, named("a"), &named("b"), true);
    let state = &app.windows[&window];
    let (_, card) = state.cards.iter().find(|&&(of, _)| of == other).unwrap();
    let at = Point {
        x: f64::from(card.x) / scale + 2.0,
        y: (f64::from(card.y) + f64::from(card.height) / 2.0) / scale,
    };
    assert_eq!(app.pane_at(&fake, window, at), None);
    answered(&mut fake, &mut app, window, files_at(at));
    until_told(&mut fake, &mut app, other, "text/uri-list^[\\");
}

#[test]
fn a_kept_pane_s_program_takes_no_drop() {
    let (mut fake, mut app, window) = focused_with(reader(""));
    app.popup_shell = Some(std::path::PathBuf::from("/bin/sh"));
    let asks = format!("printf '{ASK}'; read line; exit 3");
    app.run(
        &mut fake,
        crate::app::POPUP,
        super::floating::popup_of(&asks, &[]),
    );
    let popup = app.focused(window).unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(popup).is_some_and(Pane::takes_drops)
    });
    app.workspace.pane(popup).unwrap().send_text("\r");
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(popup).is_some_and(Pane::is_kept)
    });
    assert!(!app.workspace.pane(popup).unwrap().takes_drops());
}

#[test]
fn a_drop_that_its_program_refuses_pastes_nothing() {
    let (mut fake, mut app, window) = focused_with(asking());
    let pane = app.focused(window).unwrap();
    let over = files_at(cell(0, 0));
    answered(&mut fake, &mut app, window, over.clone());
    says(&app, pane, "t=m:o=0");
    let answer = answered(&mut fake, &mut app, window, over);
    assert_eq!(answer, DragAnswer::Refuse);
    fake.send(&mut app, window, dropped_files());
    until_told(&mut fake, &mut app, pane, "t=m:x=-1:y=-1");
    app.workspace.pane(pane).unwrap().send_text("then");
    until_told(&mut fake, &mut app, pane, "then");
    assert!(!told(&app, pane).contains("/usr/bin"));
    assert!(!told(&app, pane).contains("t=M"));
}

#[test]
fn a_drag_over_a_program_that_asks_for_none_pastes_its_files_or_its_text_alone() {
    let (mut fake, mut app, window) = focused_with(reader(""));
    let pane = app.focused(window).unwrap();
    let answer = answered(&mut fake, &mut app, window, image_at(cell(0, 0)));
    assert_eq!(answer, DragAnswer::Refuse);
    let text = Dragged {
        types: vec!["text/html".to_owned(), "text/plain".to_owned()],
        ..image_at(cell(0, 0))
    };
    let answer = answered(&mut fake, &mut app, window, text);
    assert_eq!(answer, DragAnswer::Copy);
    let answer = answered(&mut fake, &mut app, window, files_at(cell(0, 0)));
    assert_eq!(answer, DragAnswer::Copy);
    fake.send(&mut app, window, dropped_files());
    until_told(&mut fake, &mut app, pane, "ready");
    until_told(&mut fake, &mut app, pane, "'/tmp/a file.txt' /usr/bin");
    assert!(!told(&app, pane).contains("]72;"));
    // Neither files nor text, dropped all the same, pastes nothing.
    fake.send(&mut app, window, WindowEvent::Dropped(Dropped::Other));
    assert!(fake.alerts().is_empty());
}

#[test]
fn shift_keeps_a_drop_from_the_program_which_pastes() {
    let (mut fake, mut app, window) = focused_with(asking());
    let pane = app.focused(window).unwrap();
    let over = files_at(cell(0, 0));
    answered(&mut fake, &mut app, window, over.clone());
    let shifted = Dragged {
        mods: Modifiers {
            shift: true,
            ..Modifiers::NONE
        },
        ..over
    };
    // The program learns that the drag left, as Shift goes down.
    let answer = answered(&mut fake, &mut app, window, shifted);
    assert_eq!(answer, DragAnswer::Copy);
    until_told(&mut fake, &mut app, pane, "t=m:x=-1:y=-1");
    fake.send(&mut app, window, dropped_files());
    until_told(&mut fake, &mut app, pane, "'/tmp/a file.txt' /usr/bin");
}

#[test]
fn a_drag_goes_to_the_program_of_the_pane_under_it() {
    let named = |name| reader(&format!("{ASK}ready-{name} "));
    let (mut fake, mut app, window, focused, other) = two_panes(named("a"), &named("b"));
    // The one under it, whether it has the keyboard or not.
    let at = middle_of(&fake, &app, window, other);
    answered(&mut fake, &mut app, window, files_at(at));
    until_told(&mut fake, &mut app, other, "t=m:x=");
    assert!(!told(&app, focused).contains("t=m"));
    // Over the other, the first learns that it left.
    let at = middle_of(&fake, &app, window, focused);
    answered(&mut fake, &mut app, window, files_at(at));
    until_told(&mut fake, &mut app, other, "t=m:x=-1:y=-1");
    until_told(&mut fake, &mut app, focused, "o=3:m=0;text/uri-list");
    // Out of the window, that one does.
    fake.send(&mut app, window, WindowEvent::DragLeft);
    until_told(&mut fake, &mut app, focused, "t=m:x=-1:y=-1");
    assert_eq!(app.focused(window), Some(focused));
}

#[test]
fn a_panel_over_the_program_keeps_a_drag_from_it() {
    let (mut fake, mut app, window, _) = with_taker(false, asking());
    let pane = app.focused(window).unwrap();
    asked(&mut fake, &mut app, window, "taker.dialog");
    let frame = app.windows[&window]
        .chrome
        .iter()
        .filter_map(|view| view.frame)
        .next_back()
        .unwrap();
    let scale = lokyr_platform_core::fake::DEFAULT_SCALE;
    let over = files_at(Point {
        x: f64::from(frame.x + frame.width / 2.0) / scale,
        y: f64::from(frame.y + frame.height / 2.0) / scale,
    });
    let answer = answered(&mut fake, &mut app, window, over);
    assert_eq!(answer, DragAnswer::Copy);
    app.workspace.pane(pane).unwrap().send_text("then");
    until_told(&mut fake, &mut app, pane, "then");
    assert!(!told(&app, pane).contains("]72;"));
}

#[test]
fn a_program_that_goes_takes_what_it_asked_with_it() {
    let (mut fake, mut app, window) = focused_with(asking());
    let pane = app.focused(window).unwrap();
    assert!(app.workspace.pane(pane).unwrap().takes_drops());
    // Read-only, the pane's program takes nothing, and asks still.
    assert!(app.workspace.set_read_only(pane, true));
    assert!(!app.workspace.pane(pane).unwrap().takes_drops());
    assert!(app.workspace.set_read_only(pane, false));
    assert!(app.workspace.pane(pane).unwrap().takes_drops());
    // Stopped, it says nothing: the shell that comes back takes a paste.
    assert!(app.workspace.set_pane_running(pane, true, false));
    assert!(app.workspace.pane(pane).unwrap().takes_drops());
    assert!(app.workspace.set_pane_running(pane, false, false));
    let answer = answered(&mut fake, &mut app, window, files_at(cell(0, 0)));
    assert_eq!(answer, DragAnswer::Copy);
    fake.send(&mut app, window, dropped_files());
    until_told(&mut fake, &mut app, pane, "'/tmp/a file.txt' /usr/bin");
}

#[test]
fn a_drop_that_no_program_asked_for_goes_to_the_pane_under_it() {
    let (mut fake, mut app, window, a, b) = two_panes(reader("ready-a "), &reader("ready-b "));
    assert!(app.workspace.focus_pane(a));
    let over = middle_of(&fake, &app, window, b);
    let answer = answered(&mut fake, &mut app, window, files_at(over));
    assert_eq!(answer, DragAnswer::Copy);
    assert_eq!(app.focused(window), Some(a));
    fake.send(&mut app, window, dropped_files());
    until_told(&mut fake, &mut app, b, "'/tmp/a file.txt' /usr/bin");
    assert_eq!(app.focused(window), Some(b));
    assert!(!told(&app, a).contains("/usr/bin"));
    // One of no drag, to the pane with the keyboard, and text as files.
    assert!(app.workspace.focus_pane(a));
    let text = Dropped::Text("a text".to_owned());
    fake.send(&mut app, window, WindowEvent::Dropped(text.clone()));
    until_told(&mut fake, &mut app, a, "a text");
    let dragged = Dragged {
        types: vec!["text/plain".to_owned()],
        ..image_at(over)
    };
    answered(&mut fake, &mut app, window, dragged);
    fake.send(&mut app, window, WindowEvent::Dropped(text));
    until_told(&mut fake, &mut app, b, "a text");
}

#[test]
fn a_drop_on_a_panel_goes_to_the_pane_with_the_keyboard() {
    let (mut fake, mut app, window, _) = with_taker(false, reader(""));
    let a = app.focused(window).unwrap();
    let pane = app.spawn_pane(
        &fake,
        &reader(""),
        &lokyr_kernel::workspace::Environment::default(),
        app.pane(window).grid(),
        &lokyr_vt_core::terminal::Colors::default(),
    );
    let (across, second) = (
        lokyr_kernel::workspace::Direction::Horizontal,
        lokyr_kernel::workspace::Side::Second,
    );
    let b = app.workspace.split(a, across, pane, second).unwrap();
    assert!(app.workspace.focus_pane(a));
    frames(&mut fake, &mut app, window);
    asked(&mut fake, &mut app, window, "taker.dialog");
    let frame = app.windows[&window]
        .chrome
        .iter()
        .filter_map(|view| view.frame)
        .next_back()
        .unwrap();
    // In the panel, over the other pane.
    let scale = lokyr_platform_core::fake::DEFAULT_SCALE;
    let at = Point {
        x: f64::from(frame.x + frame.width - 2.0) / scale,
        y: f64::from(frame.y + frame.height / 2.0) / scale,
    };
    assert_eq!(app.pane_at(&fake, window, at), Some(b));
    answered(&mut fake, &mut app, window, files_at(at));
    fake.send(&mut app, window, dropped_files());
    until_told(&mut fake, &mut app, a, "'/tmp/a file.txt' /usr/bin");
    assert!(!told(&app, b).contains("/usr/bin"));
}
