//! What a pane's program drags out of it: the program told that the user
//! drags from its pane, its drag given to the platform, and how it ends.

use std::io::Write as _;

use lokyr_platform_core::{DragAnswer, DragOut, DragOutEnd, Pixels};
use lokyr_ui_core::pointer::DRAG_THRESHOLD;

use super::drops::{answered, dropped_files, files_at, told, until_told};
use super::panes::{middle_of, two_panes, two_panes_of};
use super::*;

/// What a program says, a line of `printf`'s format after the other, which
/// it reads of a pipe of the test's.
struct Says {
    folder: PathBuf,
    pipe: Option<std::fs::File>,
}

impl Says {
    /// A program that says what the test has it say, after `modes` and
    /// that it has something to drag, then `ready-` and `name`, and shows
    /// what it is told: the first of it that runs, of several windows'.
    fn program(name: &str, modes: &str) -> (Self, Program) {
        static LAST: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let last = LAST.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let folder =
            std::env::temp_dir().join(format!("lokyr-app-drag-{}-{last}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let program = shell(&format!(
            "stty raw -echo; if mkfifo '{0}/says' 2>/dev/null; then \
             (while IFS= read -r line; do printf \"$line\"; done < '{0}/says') & fi; \
             printf '{OFFERS}{modes}'; echo ready-{name} ready; cat -v",
            folder.display()
        ));
        (Self { folder, pipe: None }, program)
    }

    /// The program says `message` of the protocol.
    fn says(&mut self, message: &str) {
        let path = self.folder.join("says");
        // Which waits until the program reads it.
        let pipe = self
            .pipe
            .get_or_insert_with(|| std::fs::OpenOptions::new().write(true).open(path).unwrap());
        writeln!(pipe, "\\033]72;{message}\\033\\\\").unwrap();
    }

    /// The program offers a file and a text, which it does not send ahead,
    /// with `picture`, and asks for its drag to start.
    fn starts(&mut self, picture: &str) {
        self.says("t=o:o=3;text/uri-list text/plain");
        self.says(&format!("t=p:x=0;{LIST}"));
        self.says("t=p:x=0:m=0;");
        if !picture.is_empty() {
            self.says(picture);
        }
        self.says("t=P:x=-1");
    }
}

impl Drop for Says {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// What a program tells that has something to drag.
const OFFERS: &str = "\\033]72;t=o:x=1\\033\\\\";

/// `file:///tmp/a%20file.txt`, in base64.
const LIST: &str = "ZmlsZTovLy90bXAvYSUyMGZpbGUudHh0";

/// The window of a program that has something to drag, told of the mouse of
/// `modes`.
fn started(modes: &str) -> (Fake, App, WindowId, PaneId, Says) {
    let (says, program) = Says::program("a", modes);
    let (mut fake, mut app, window) = started_with(program);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let pane = app.focused(window).unwrap();
    (fake, app, window, pane, says)
}

fn left(pressed: bool, at: Point, mods: Modifiers) -> WindowEvent {
    click(pressed, at, mods, 1)
}

fn moved(position: Point) -> WindowEvent {
    WindowEvent::MouseMoved {
        position,
        mods: Modifiers::NONE,
    }
}

/// The user presses the left button at `at`, of `mods`, and moves to
/// `past`.
fn drags(fake: &mut Fake, app: &mut App, window: WindowId, (at, past): (Point, Point)) {
    fake.send(app, window, left(true, at, Modifiers::NONE));
    fake.send(app, window, moved(past));
}

/// Waits until `window` drags `many` things out, and gives the last.
fn until_dragged(fake: &mut Fake, app: &mut App, window: WindowId, many: usize) -> DragOut {
    run_until_or(
        fake,
        app,
        |fake, _| fake.window(window).unwrap().drags_out.len() == many,
        |app| {
            let screens = app.workspace.panes().map(screen_of);
            format!("{:?}", screens.collect::<Vec<_>>())
        },
    );
    fake.window(window).unwrap().drags_out[many - 1].clone()
}

/// A program that drags its file, the window's, once it goes.
fn going(modes: &str) -> (Fake, App, WindowId, PaneId, Says) {
    let (mut fake, mut app, window, pane, mut says) = started(modes);
    drags(&mut fake, &mut app, window, (cell(3, 2), cell(9, 2)));
    until_told(&mut fake, &mut app, pane, "t=o:x=3:y=2");
    says.starts("");
    until_dragged(&mut fake, &mut app, window, 1);
    (fake, app, window, pane, says)
}

/// Waits until what `pane` shows of `before` it shows, and asserts that it
/// comes before `after`, which it shows too.
#[track_caller]
fn until_told_in_order(
    (fake, app): (&mut Fake, &mut App),
    pane: PaneId,
    before: &str,
    after: &str,
) {
    until_told(fake, app, pane, before);
    until_told(fake, app, pane, after);
    let told = told(app, pane);
    assert!(told.find(before) < told.find(after), "{told:?}");
}

#[test]
fn a_program_drags_what_the_user_drags_from_its_pane() {
    let (mut fake, mut app, window, pane, mut says) = started("");
    let at = cell(3, 2);
    fake.send(&mut app, window, left(true, at, Modifiers::NONE));
    // A click's tremor is no drag.
    let near = Point {
        x: at.x + 3.0,
        ..at
    };
    fake.send(&mut app, window, moved(near));
    app.workspace.pane(pane).unwrap().send_text("then");
    until_told(&mut fake, &mut app, pane, "then");
    assert!(!told(&app, pane).contains("]72;"));
    // Past it, the program is told of where the button went down.
    let past = Point {
        x: at.x + f64::from(DRAG_THRESHOLD),
        ..at
    };
    fake.send(&mut app, window, moved(past));
    until_told(&mut fake, &mut app, pane, "^[]72;t=o:x=3:y=2:X=26:Y=34^[\\");
    fake.send(&mut app, window, moved(cell(9, 9)));
    says.starts("");
    let drag = until_dragged(&mut fake, &mut app, window, 1);
    assert_eq!((drag.copies, drag.moves), (true, true));
    assert_eq!(drag.files, [PathBuf::from("/tmp/a file.txt")]);
    assert_eq!((drag.links.len(), &drag.picture), (0, &None));
    let [(kind, data)] = &drag.data[..] else {
        panic!("{drag:?}");
    };
    assert_eq!(kind, "text/plain");
    until_told(&mut fake, &mut app, pane, "t=E;OK");
    until_told(&mut fake, &mut app, pane, "t=e:x=5:y=1");
    // No plugin moves the keyboard until its end.
    assert!(app.keyboard_taken(window));
    says.says("t=e:y=1:m=0;aGVsbG8=");
    says.says("t=e:y=1:m=0;");
    assert_eq!(data().as_deref(), Some(&b"hello"[..]));
    // Told once, of no other place.
    assert_eq!(told(&app, pane).matches("t=o:").count(), 1);
    let end = WindowEvent::DragOutEnded(DragOutEnd::Copied);
    fake.send(&mut app, window, end);
    assert!(!app.keyboard_taken(window));
    until_told_in_order((&mut fake, &mut app), pane, "t=e:x=3", "t=e:x=4:y=0:o=1");
    // The next drag of the same program, which another end tells.
    for (many, (end, told_of_it)) in [
        (DragOutEnd::Moved, "t=e:x=4:y=0:o=2"),
        (DragOutEnd::Taken, "t=e:x=4:y=0^"),
        (DragOutEnd::Nothing, "t=e:x=4:y=1^"),
    ]
    .into_iter()
    .enumerate()
    {
        let from = 20 + u16::try_from(many).unwrap();
        drags(&mut fake, &mut app, window, (cell(from, 1), cell(9, 9)));
        until_told(&mut fake, &mut app, pane, &format!("t=o:x={from}:y=1"));
        says.starts("");
        until_dragged(&mut fake, &mut app, window, many + 2);
        assert!(!told(&app, pane).contains(told_of_it));
        fake.send(&mut app, window, WindowEvent::DragOutEnded(end));
        until_told(&mut fake, &mut app, pane, told_of_it);
    }
    assert_eq!(told(&app, pane).matches("t=e:x=3").count(), 3);
}

#[test]
fn the_button_s_release_is_told_after_the_drag_s_end() {
    let mouse = "\\033[?1002h\\033[?1006h";
    let (mut fake, mut app, window, pane, _says) = going(mouse);
    until_told(&mut fake, &mut app, pane, "^[[<0;4;3M");
    // Its application may take the focus as it goes over it.
    fake.send(&mut app, window, WindowEvent::Focused(false));
    app.workspace.pane(pane).unwrap().send_text("then");
    until_told(&mut fake, &mut app, pane, "then");
    assert!(!told(&app, pane).contains("[<0;10;3m"));
    // Nor does a release that the window hears of end it.
    app.let_drag_out_go(window);
    assert!(app.drags_out(window));
    let end = WindowEvent::DragOutEnded(DragOutEnd::Nothing);
    fake.send(&mut app, window, end);
    until_told_in_order((&mut fake, &mut app), pane, "t=e:x=4:y=1", "^[[<0;10;3m");
}

#[test]
fn a_press_that_drags_nothing_tells_the_program_nothing() {
    let (mut fake, mut app, window, pane, mut says) = started("");
    let (at, past) = (cell(3, 2), cell(9, 9));
    let shift = Modifiers {
        shift: true,
        ..Modifiers::NONE
    };
    // Of Shift, which selects.
    fake.send(&mut app, window, left(true, at, shift));
    fake.send(&mut app, window, moved(past));
    fake.send(&mut app, window, left(false, past, shift));
    // Let go before it moves, and as the window loses the focus.
    fake.send(&mut app, window, left(true, at, Modifiers::NONE));
    fake.send(&mut app, window, left(false, at, Modifiers::NONE));
    fake.send(&mut app, window, moved(past));
    fake.send(&mut app, window, left(true, at, Modifiers::NONE));
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, moved(past));
    // Of another button.
    fake.send(
        &mut app,
        window,
        press(MouseButton::Middle, true, at, Modifiers::NONE),
    );
    fake.send(&mut app, window, moved(past));
    fake.send(
        &mut app,
        window,
        press(MouseButton::Middle, false, past, Modifiers::NONE),
    );
    // Of a pane that takes no input.
    assert!(app.workspace.set_read_only(pane, true));
    drags(&mut fake, &mut app, window, (at, past));
    fake.send(&mut app, window, left(false, past, Modifiers::NONE));
    assert!(app.workspace.set_read_only(pane, false));
    app.workspace.pane(pane).unwrap().send_text("then");
    until_told(&mut fake, &mut app, pane, "then");
    assert!(!told(&app, pane).contains("t=o:"));
    // A program that starts one all the same is refused, though it learned
    // of a drag, while the press has not moved.
    says.starts("");
    until_told(&mut fake, &mut app, pane, "t=E:y=0;EPERM:nothing is being");
    fake.send(&mut app, window, left(true, at, Modifiers::NONE));
    assert!(app.workspace.pane(pane).unwrap().pull_drag((7, 7), (0, 0)));
    says.starts("");
    until_told(&mut fake, &mut app, pane, "t=E:y=0;EPERM:the user drags");
    fake.send(&mut app, window, left(false, at, Modifiers::NONE));
    // Nor of one that says it has nothing more.
    says.says("t=o:x=2");
    run_until(&mut fake, &mut app, |_, app| {
        !app.workspace.pane(pane).unwrap().offers_drags()
    });
    drags(&mut fake, &mut app, window, (at, past));
    app.workspace.pane(pane).unwrap().send_text("again");
    until_told(&mut fake, &mut app, pane, "again");
    assert!(!told(&app, pane).contains("t=o:x=3"));
    assert!(fake.window(window).unwrap().drags_out.is_empty());
}

#[test]
fn a_press_beside_another_button_s_drags_nothing() {
    let (mut fake, mut app, window, pane, _says) = started("\\033[?1002h\\033[?1006h");
    let (at, past) = (cell(3, 2), cell(9, 2));
    fake.send(
        &mut app,
        window,
        press(MouseButton::Middle, true, at, Modifiers::NONE),
    );
    drags(&mut fake, &mut app, window, (at, past));
    // The program is told of the buttons and of the move, and of no drag.
    app.workspace.pane(pane).unwrap().send_text("then");
    until_told(&mut fake, &mut app, pane, "then");
    let told = told(&app, pane);
    assert!(
        told.contains("[<1;4;3M") && !told.contains("t=o:"),
        "{told}"
    );
}

#[test]
fn a_password_s_prompt_lets_nothing_be_dragged() {
    let (says, _) = Says::program("a", "");
    let hidden = shell(&format!(
        "stty -echo icanon; printf '{OFFERS}'; echo ready; cat -v"
    ));
    let (_fake, app, window) = started_with(hidden);
    let pane = app.workspace.pane(app.focused(window).unwrap()).unwrap();
    assert!(pane.hides_input());
    assert!(!pane.offers_drags());
    assert!(!pane.pull_drag((0, 0), (0, 0)));
    drop(says);
}

#[test]
fn a_kept_pane_s_program_drags_nothing() {
    let (mut fake, mut app, window) = focused_with(reader(""));
    let offers = format!("printf '{OFFERS}'; read line; exit 3");
    app.popup_shell = Some(std::path::PathBuf::from("/bin/sh"));
    let popup = super::floating::popup_of(&offers, &[]);
    app.run(&mut fake, crate::app::POPUP, popup);
    let popup = app.focused(window).unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(popup).is_some_and(Pane::offers_drags)
    });
    app.workspace.pane(popup).unwrap().send_text("\r");
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(popup).is_some_and(Pane::is_kept)
    });
    assert!(!app.workspace.pane(popup).unwrap().offers_drags());
}

#[test]
fn what_shift_selected_stays_as_a_program_that_takes_the_mouse_drags() {
    let (mut fake, mut app, window, pane, mut says) = started("\\033[?1002h\\033[?1006h");
    let shift = Modifiers {
        shift: true,
        ..Modifiers::NONE
    };
    fake.send(&mut app, window, left(true, cell(0, 0), shift));
    let over = WindowEvent::MouseMoved {
        position: cell(5, 0),
        mods: shift,
    };
    fake.send(&mut app, window, over);
    fake.send(&mut app, window, left(false, cell(5, 0), shift));
    let selected = |app: &App| app.workspace.pane(pane).unwrap().selection_text();
    assert_eq!(selected(&app).as_deref(), Some("ready"));
    drags(&mut fake, &mut app, window, (cell(3, 2), cell(9, 2)));
    until_told(&mut fake, &mut app, pane, "t=o:x=3:y=2");
    let before = selected(&app);
    says.starts("");
    until_dragged(&mut fake, &mut app, window, 1);
    assert_eq!(selected(&app), before);
    assert!(before.is_some());
}

#[test]
fn a_drag_let_go_before_it_starts_does_not() {
    let (mut fake, mut app, window, pane, mut says) = started("");
    drags(&mut fake, &mut app, window, (cell(3, 2), cell(9, 2)));
    until_told(&mut fake, &mut app, pane, "t=o:x=3:y=2");
    fake.send(&mut app, window, left(false, cell(9, 2), Modifiers::NONE));
    says.starts("");
    until_told(&mut fake, &mut app, pane, "t=E:y=0;EPERM:nothing is being");
    // Nor does one that the platform does not start.
    fake.refuse_drags_out(window, true);
    drags(&mut fake, &mut app, window, (cell(4, 2), cell(9, 2)));
    until_told(&mut fake, &mut app, pane, "t=o:x=4:y=2");
    says.starts("");
    until_told(&mut fake, &mut app, pane, "t=E;OK");
    run_until(&mut fake, &mut app, |_, app| {
        told(app, pane).matches("EPERM:").count() == 2
    });
    fake.refuse_drags_out(window, false);
    fake.send(&mut app, window, left(false, cell(9, 2), Modifiers::NONE));
    assert!(fake.window(window).unwrap().drags_out.is_empty());
}

#[test]
fn a_drag_that_its_program_no_longer_asks_for_does_not_start() {
    let (mut fake, mut app, window, pane, mut says) = started("");
    drags(&mut fake, &mut app, window, (cell(3, 2), cell(9, 2)));
    until_told(&mut fake, &mut app, pane, "t=o:x=3:y=2");
    says.starts("");
    // As another start took it, before the app looks at the ask.
    let asked = Instant::now();
    while !app.workspace.pane(pane).unwrap().start_drag() {
        assert!(asked.elapsed() < Duration::from_secs(20), "it asks none");
        std::thread::yield_now();
    }
    until_told(&mut fake, &mut app, pane, "t=E;OK");
    app.workspace.pane(pane).unwrap().send_text("then");
    until_told(&mut fake, &mut app, pane, "then");
    assert!(fake.window(window).unwrap().drags_out.is_empty());
    assert!(!app.drags_out(window));
}

#[test]
fn what_the_press_selected_goes_as_the_drag_starts() {
    let (says, program) = Says::program("a", "");
    let mut says = says;
    let mut config = unpadded();
    config.clipboard.copy_on_select = true;
    let (mut fake, mut app, window) = started_with_config(config, program);
    let pane = app.focused(window).unwrap();
    drags(&mut fake, &mut app, window, (cell(0, 0), cell(5, 0)));
    // Until it does, the text is selected as of any program.
    let selected = |app: &App| app.workspace.pane(pane).unwrap().selection_text();
    assert_eq!(selected(&app).as_deref(), Some("ready"));
    until_told(&mut fake, &mut app, pane, "t=o:x=0:y=0");
    says.starts("");
    until_dragged(&mut fake, &mut app, window, 1);
    assert_eq!(selected(&app), None);
    assert!(app.windows[&window].selecting.is_none());
    let end = WindowEvent::DragOutEnded(DragOutEnd::Copied);
    fake.send(&mut app, window, end);
    fake.send(&mut app, window, moved(cell(9, 9)));
    assert_eq!(selected(&app), None);
    assert_eq!(fake.clipboard_text(), None);
    // A program that starts none leaves the selection.
    drags(&mut fake, &mut app, window, (cell(0, 0), cell(5, 0)));
    fake.send(&mut app, window, left(false, cell(5, 0), Modifiers::NONE));
    assert_eq!(selected(&app).as_deref(), Some("ready"));
    assert_eq!(fake.clipboard_text().as_deref(), Some("ready"));
}

#[test]
fn what_a_program_drags_drops_on_every_pane_but_its_own() {
    let (mut says, program) = Says::program("a", "\\033]72;t=a;text/uri-list\\033\\\\");
    let (mut fake, mut app, window, a, b) = two_panes(program, &reader("ready-b "));
    app.workspace.focus_pane(a);
    let (from, over) = (
        middle_of(&fake, &app, window, a),
        middle_of(&fake, &app, window, b),
    );
    let near = Point {
        y: from.y + 20.0,
        ..from
    };
    drags(&mut fake, &mut app, window, (from, near));
    until_told(&mut fake, &mut app, a, "t=o:x=");
    says.starts("");
    until_dragged(&mut fake, &mut app, window, 1);
    // Its program takes drops, and none of its own.
    let answer = answered(&mut fake, &mut app, window, files_at(near));
    assert_eq!(answer, DragAnswer::Refuse);
    fake.send(&mut app, window, dropped_files());
    app.workspace.pane(a).unwrap().send_text("then");
    until_told(&mut fake, &mut app, a, "then");
    assert!(!told(&app, a).contains("t=m"));
    assert!(!told(&app, a).contains("/usr/bin"));
    // The other pastes them, and takes the keyboard.
    let answer = answered(&mut fake, &mut app, window, files_at(over));
    assert_eq!(answer, DragAnswer::Copy);
    fake.send(&mut app, window, dropped_files());
    until_told(&mut fake, &mut app, b, "'/tmp/a file.txt' /usr/bin");
    assert_eq!(app.focused(window), Some(b));
    let end = WindowEvent::DragOutEnded(DragOutEnd::Copied);
    fake.send(&mut app, window, end);
    until_told(&mut fake, &mut app, a, "t=e:x=4:y=0:o=1");
    // Once it ended, its pane takes the next drag.
    answered(&mut fake, &mut app, window, files_at(near));
    until_told(&mut fake, &mut app, a, "t=m:x=");
}

#[test]
fn a_program_shows_its_pictures_and_gives_its_drag_up() {
    let (mut says, program) = Says::program("a", "");
    let (mut fake, mut app, window, a, _) =
        two_panes_of(unpadded(), program, &reader("ready-b "), true);
    app.workspace.focus_pane(a);
    let from = middle_of(&fake, &app, window, a);
    let near = Point {
        y: from.y + 20.0,
        ..from
    };
    drags(&mut fake, &mut app, window, (from, near));
    until_told(&mut fake, &mut app, a, "t=o:x=");
    // A pixel of half red, a PNG, a text and an empty one.
    says.says("t=o:o=1;text/plain");
    says.says("t=p:x=-1:y=32:X=1:Y=1;/wAAgA==");
    says.says("t=p:x=-1:m=0;");
    says.says(&format!("t=p:x=-2:y=100;{ONE_PIXEL}"));
    says.says("t=p:x=-2:m=0;");
    says.says("t=p:x=-3:y=0:X=2:Y=1;YSBmaWxl");
    says.says("t=p:x=-3:m=0;");
    says.says("t=p:x=-4:y=0;");
    says.says("t=P:x=-1");
    let drag = until_dragged(&mut fake, &mut app, window, 1);
    assert_eq!((drag.copies, drag.moves), (true, false));
    let half = Pixels {
        width: 1,
        height: 1,
        rgba: vec![128, 0, 0, 128],
    };
    assert_eq!(drag.picture, Some(half.clone()));
    let mut shown = Vec::new();
    for place in ["1", "2", "3", "0", "4"] {
        says.says(&format!("t=P:x={place}"));
        run_until(&mut fake, &mut app, |fake, _| {
            fake.window(window).unwrap().drag_out_pictures.len() > shown.len()
        });
        shown.clone_from(&fake.window(window).unwrap().drag_out_pictures);
    }
    // As the platform decodes any PNG.
    assert_eq!(shown[0].as_ref().map(|png| png.width), Some(2));
    // A card of its cells, in one row, with room around them.
    let text = shown[1].as_ref().unwrap();
    assert!(text.width > text.height && text.height >= 32, "{text:?}");
    assert_eq!(
        text.rgba.len(),
        text.width as usize * text.height as usize * 4
    );
    assert_eq!(shown[2..], [None, Some(half), None]);
    // Given up, the platform's goes on until the user lets go.
    says.says("t=E:y=-1");
    run_until(&mut fake, &mut app, |fake, _| {
        fake.window(window).unwrap().drags_out_cancelled == 1
    });
    assert!(app.drags_out(window));
    let end = WindowEvent::DragOutEnded(DragOutEnd::Nothing);
    fake.send(&mut app, window, end);
    assert!(!app.drags_out(window));
    app.workspace.pane(a).unwrap().send_text("then");
    until_told(&mut fake, &mut app, a, "then");
    assert!(!told(&app, a).contains("t=e:x=4"));
}

#[test]
fn a_drag_is_of_its_window_and_of_its_pane() {
    let (mut fake, mut app, window, pane, mut says) = started("");
    fake.send_app(&mut app, AppEvent::Command("window.new".to_owned()));
    let other = fake.windows().find(|&other| other != window).unwrap();
    let (at, past) = (cell(3, 2), cell(9, 2));
    fake.send(&mut app, window, left(true, at, Modifiers::NONE));
    // What the pointer does over another window is not the press's.
    fake.send(&mut app, other, moved(past));
    fake.send(&mut app, other, left(false, past, Modifiers::NONE));
    app.workspace.pane(pane).unwrap().send_text("then");
    until_told(&mut fake, &mut app, pane, "then");
    assert!(!told(&app, pane).contains("t=o:"));
    fake.send(&mut app, window, moved(past));
    until_told(&mut fake, &mut app, pane, "t=o:x=3:y=2");
    says.starts("");
    until_dragged(&mut fake, &mut app, window, 1);
    let end = WindowEvent::DragOutEnded(DragOutEnd::Nothing);
    fake.send(&mut app, other, end);
    assert!(app.drags_out(window) && !app.drags_out(other));
}

#[test]
fn a_program_of_another_pane_has_nothing_of_a_drag() {
    let (mut says, program) = Says::program("a", "");
    let (mut others, other) = Says::program("b", "");
    let (mut fake, mut app, window, a, b) = two_panes(program, &other);
    app.workspace.focus_pane(a);
    let from = middle_of(&fake, &app, window, a);
    let near = Point {
        y: from.y + 20.0,
        ..from
    };
    drags(&mut fake, &mut app, window, (from, near));
    until_told(&mut fake, &mut app, a, "t=o:x=");
    // It starts none, as the user drags from the first.
    let pulls = |app: &App| {
        let pane = app.workspace.pane(b).unwrap();
        assert!(pane.pull_drag((0, 0), (0, 0)));
    };
    pulls(&app);
    others.starts("");
    until_told(&mut fake, &mut app, b, "t=E:y=0;EPERM:the user drags");
    assert!(fake.window(window).unwrap().drags_out.is_empty());
    says.starts("");
    until_dragged(&mut fake, &mut app, window, 1);
    // One that it had all the same, which it shows and gives up, leaves
    // the first's.
    pulls(&app);
    others.starts("");
    let asked = Instant::now();
    while app.workspace.pane(b).unwrap().take_drag_asks().is_empty() {
        assert!(asked.elapsed() < Duration::from_secs(20), "it asks none");
        std::thread::yield_now();
    }
    assert!(app.workspace.pane(b).unwrap().start_drag());
    until_told(&mut fake, &mut app, b, "t=E;OK");
    others.says("t=P:x=1");
    others.says("t=o:o=1;a/b");
    until_told(&mut fake, &mut app, b, "goes on");
    app.workspace.pane(b).unwrap().send_text("shown");
    until_told(&mut fake, &mut app, b, "shown");
    others.says("t=E:y=-1");
    others.says("t=o:x=2");
    run_until(&mut fake, &mut app, |_, app| {
        !app.workspace.pane(b).unwrap().offers_drags()
    });
    app.workspace.pane(b).unwrap().send_text("then");
    until_told(&mut fake, &mut app, b, "then");
    let shown = fake.window(window).unwrap();
    assert!(shown.drag_out_pictures.is_empty());
    assert_eq!((shown.drags_out.len(), shown.drags_out_cancelled), (1, 0));
    assert!(app.drags_out_of(a) && !app.drags_out_of(b));
}

/// A PNG of a pixel, in base64.
const ONE_PIXEL: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

#[test]
fn a_drag_goes_with_its_program_its_pane_and_its_window() {
    // Its program left the foreground, as one that was stopped.
    let (mut fake, mut app, window, pane, _says) = going("");
    assert!(app.workspace.set_pane_running(pane, true, false));
    assert!(app.workspace.set_pane_running(pane, false, false));
    run_until(&mut fake, &mut app, |fake, _| {
        fake.window(window).unwrap().drags_out_cancelled == 1
    });
    // Its pane closed.
    let (mut says, program) = Says::program("a", "");
    let (mut fake, mut app, window, a, b) = two_panes(program, &reader("ready-b "));
    app.workspace.focus_pane(a);
    let from = middle_of(&fake, &app, window, a);
    let near = Point {
        y: from.y + 20.0,
        ..from
    };
    drags(&mut fake, &mut app, window, (from, near));
    until_told(&mut fake, &mut app, a, "t=o:x=");
    says.starts("");
    let drag = until_dragged(&mut fake, &mut app, window, 1);
    app.workspace.close_pane(a);
    run_until(&mut fake, &mut app, |fake, _| {
        fake.window(window).unwrap().drags_out_cancelled == 1
    });
    assert!(!app.drags_out(window));
    // The data that did not come never does.
    assert_eq!(drag.data[0].1(), None);
    fake.send(
        &mut app,
        window,
        WindowEvent::DragOutEnded(DragOutEnd::Nothing),
    );
    assert_eq!(app.focused(window), Some(b));
    // Its window closed: given up before the window goes.
    let (mut fake, mut app, window, _, _says) = going("");
    app.leave_drag_out(&mut fake, window);
    assert_eq!(fake.window(window).unwrap().drags_out_cancelled, 1);
    assert!(!app.drags_out(window));
    let (mut fake, mut app, window, _, _says) = going("");
    app.close(&mut fake, window);
    assert!(!app.drags_out(window));
}
