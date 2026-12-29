//! The tests of the windows' input: keys, the input method's
//! composition, the mouse's gestures and the selection, and drops.

use super::floating::{pane_row, pane_rows, popup_of};
use super::*;

/// Return, for the program's next numbers, and their drawing.
fn more_output(fake: &mut Fake, app: &mut App, window: WindowId, last: &str) {
    fake.send(app, window, typed(KeyCode::Enter, "\r", false));
    run_until(fake, app, |_, app| shows(app, window, last));
}

fn wheel(delta: ScrollDelta, mods: Modifiers) -> WindowEvent {
    WindowEvent::Scroll {
        delta,
        phase: None,
        momentum: false,
        position: cell(0, 0),
        mods,
    }
}

#[test]
fn a_held_key_s_repeats_go_to_the_pane_that_took_its_press_and_to_no_other() {
    let (mut fake, mut app, window) = focused_with(shell("echo ready; cat"));
    let first = app.focused(window).unwrap();
    let down = |code, text: &str| key_event(code, text, Modifiers::NONE, true);
    let up = |code, text: &str| key_event(code, text, Modifiers::NONE, false);
    let typed = |app: &App| row_of(app.workspace.pane(first).unwrap(), 1);
    // A key held in a pane repeats there.
    let a = down(KeyCode::KeyA, "a");
    fake.send(&mut app, window, a.clone());
    for _ in 0..2 {
        fake.send(&mut app, window, repeated(a.clone()));
    }
    run_until(&mut fake, &mut app, |_, app| typed(app) == "aaa");
    // Released, a repeat of it that no press came before, as of a key
    // whose press a menu or a dialog of the system's took, types nothing;
    // a press after it is taken.
    fake.send(&mut app, window, up(KeyCode::KeyA, "a"));
    fake.send(&mut app, window, repeated(a));
    fake.send(&mut app, window, down(KeyCode::KeyB, "b"));
    run_until(&mut fake, &mut app, |_, app| typed(app).ends_with('b'));
    assert_eq!(typed(&app), "aaab");
    // A window that loses the focus forgets the key that is down: as it
    // comes back, its repeats type nothing, until a press.
    let c = down(KeyCode::KeyC, "c");
    fake.send(&mut app, window, c.clone());
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, repeated(c));
    fake.send(&mut app, window, down(KeyCode::KeyD, "d"));
    run_until(&mut fake, &mut app, |_, app| typed(app).ends_with('d'));
    assert_eq!(typed(&app), "aaabcd");
    // A key whose release never came, as to a dialog of the system's, and
    // that goes down again for a command, the font's size: its repeats
    // are of that press, and type nothing.
    let equal = down(KeyCode::Equal, "=");
    fake.send(&mut app, window, equal.clone());
    fake.send(&mut app, window, key_event(KeyCode::Equal, "=", CMD, true));
    fake.send(&mut app, window, repeated(equal));
    // Nor does a repeat that goes nowhere count as the user's typing,
    // which what waits for the keyboard, and an agent that waits for an
    // answer, look at: the command was the last that the user did.
    let shown = app.windows[&window].window;
    assert!(!app.workspace.keyboard_held(shown, Instant::now()));
    fake.send(&mut app, window, down(KeyCode::KeyF, "f"));
    run_until(&mut fake, &mut app, |_, app| typed(app).ends_with('f'));
    assert_eq!(typed(&app), "aaabcd=f");
    // A key held as another pane takes the keyboard, a popup's, types
    // nothing there: its press went to the first.
    let e = down(KeyCode::KeyE, "e");
    fake.send(&mut app, window, e.clone());
    app.popup_shell = Some(std::path::PathBuf::from("/bin/sh"));
    app.run(&mut fake, POPUP, popup_of("echo ready; cat", &[]));
    let popup = app.focused(window).unwrap();
    assert_ne!(popup, first);
    for _ in 0..3 {
        fake.send(&mut app, window, repeated(e.clone()));
    }
    let told = |app: &App| {
        format!(
            "the popup's rows {:?}, the first pane's typed {:?}, the focus {:?} of {popup:?}",
            pane_rows(app, popup),
            typed(app),
            app.focused(window),
        )
    };
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| pane_rows(app, popup) == ["ready"],
        told,
    );
    // Released and pressed again, a key types there, and repeats.
    fake.send(&mut app, window, up(KeyCode::KeyE, "e"));
    fake.send(&mut app, window, e.clone());
    fake.send(&mut app, window, repeated(e));
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| pane_rows(app, popup) == ["ready", "ee"],
        told,
    );
    // The first pane's echo of its press may come after the popup's.
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| typed(app).ends_with('e'),
        told,
    );
    assert_eq!(typed(&app), "aaabcd=fe");
}

#[test]
fn a_return_held_as_it_chooses_a_menu_s_item_types_nothing_into_the_pane_that_opens() {
    let (mut fake, mut app, window) = focused_with(shell("echo ready; cat"));
    let first = app.focused(window).unwrap();
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    // The menu bar's item, chosen by Return: the system's menu takes the
    // key's press, which the app never sees, and gives the item's command.
    let item = AppEvent::Command(NEW_FLOATING.to_owned());
    fake.send_app(&mut app, item);
    let floating = app.focused(window).unwrap();
    assert_ne!(floating, first);
    // The key held still, its repeats come to the window, whose keyboard
    // the new pane has: they type nothing there.
    let enter = key_event(KeyCode::Enter, "\r", Modifiers::NONE, true);
    for _ in 0..3 {
        fake.send(&mut app, window, repeated(enter.clone()));
    }
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, floating) == ["ready"]
    });
    // Released, a key typed there is typed on the line after its
    // program's own, of no line that the held key left before it.
    let released = key_event(KeyCode::Enter, "\r", Modifiers::NONE, false);
    fake.send(&mut app, window, released);
    let x = key_event(KeyCode::KeyX, "x", Modifiers::NONE, true);
    fake.send(&mut app, window, x);
    run_until(&mut fake, &mut app, |_, app| {
        pane_rows(app, floating).iter().any(|row| row == "x")
    });
    assert_eq!(pane_row(&app, floating, 0), "ready");
    assert_eq!(pane_row(&app, floating, 1), "x");
}

#[test]
fn a_pane_kept_at_its_program_s_end_closes_of_a_key_s_press_and_of_no_repeat() {
    let (mut fake, mut app, window) = focused_with(shell("echo ready; cat"));
    let first = app.focused(window).unwrap();
    let enter = key_event(KeyCode::Enter, "\r", Modifiers::NONE, true);
    // A popup whose command fails as Return ends its read, the key held
    // still: it keeps its screen under the key's repeats, which would
    // close what the user has not read.
    app.popup_shell = Some(std::path::PathBuf::from("/bin/sh"));
    app.run(&mut fake, POPUP, popup_of("read line; exit 3", &[]));
    let failed = app.focused(window).unwrap();
    assert_ne!(failed, first);
    fake.send(&mut app, window, enter.clone());
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(failed).is_some_and(Pane::is_kept)
    });
    for _ in 0..3 {
        fake.send(&mut app, window, repeated(enter.clone()));
    }
    assert!(app.workspace.pane(failed).is_some_and(Pane::is_kept));
    assert_eq!(app.focused(window), Some(failed));
    // The key released, a press closes it.
    let released = key_event(KeyCode::Enter, "\r", Modifiers::NONE, false);
    fake.send(&mut app, window, released);
    assert!(app.workspace.pane(failed).is_some());
    fake.send(&mut app, window, enter);
    assert!(app.workspace.pane(failed).is_none());
    assert_eq!(app.focused(window), Some(first));
}

#[test]
fn the_pointer_is_the_text_s_but_over_a_program_that_takes_the_mouse() {
    // A program that takes the mouse's clicks at a key, and gives them
    // back at the next.
    let (mut fake, mut app, window) = started_with(shell(concat!(
        "stty raw -echo; echo ready; head -c1 >/dev/null; ",
        "printf '\\033[?1000h'; head -c1 >/dev/null; printf '\\033[?1000l'; cat"
    )));
    let pointer = |fake: &Fake| fake.window(window).unwrap().pointer;
    run_until(&mut fake, &mut app, |fake, _| {
        pointer(fake) == PointerShape::Text
    });
    let a = key_event(KeyCode::KeyA, "a", Modifiers::NONE, true);
    fake.send(&mut app, window, a.clone());
    run_until(&mut fake, &mut app, |fake, _| {
        pointer(fake) == PointerShape::Arrow
    });
    fake.send(&mut app, window, a);
    run_until(&mut fake, &mut app, |fake, _| {
        pointer(fake) == PointerShape::Text
    });
}

#[test]
fn a_drag_selects_the_cells_between_its_ends_and_a_click_selects_none() {
    let (mut fake, mut app, window) = selecting("", "");
    let none = Modifiers::NONE;
    select_drag(&mut fake, &mut app, window, (cell(0, 0), cell(5, 0)), none);
    assert_eq!(selected_text(&app, window).as_deref(), Some("hello"));
    // Backwards, across rows.
    select_drag(&mut fake, &mut app, window, (cell(6, 1), cell(6, 0)), none);
    assert_eq!(
        selected_text(&app, window).as_deref(),
        Some("world\nsecond")
    );
    // The view shows it at its next frame.
    run_until(&mut fake, &mut app, |_, app| {
        app.pane(window).snapshot().selection().is_some()
    });
    assert!(fake.window(window).is_some());
    // A click takes it away.
    fake.send(&mut app, window, click(true, cell(2, 1), none, 1));
    fake.send(&mut app, window, click(false, cell(2, 1), none, 1));
    assert_eq!(selected_text(&app, window), None);
}

#[test]
fn clicks_select_a_word_and_a_line_and_option_a_rectangle() {
    let (mut fake, mut app, window) = selecting("", "");
    let none = Modifiers::NONE;
    fake.send(&mut app, window, click(true, cell(8, 0), none, 2));
    assert_eq!(selected_text(&app, window).as_deref(), Some("world"));
    // Dragged, a word's selection goes on by words.
    fake.send(&mut app, window, moved(cell(1, 1), none));
    assert_eq!(
        selected_text(&app, window).as_deref(),
        Some("world\nsecond")
    );
    fake.send(&mut app, window, click(false, cell(1, 1), none, 2));
    fake.send(&mut app, window, click(true, cell(3, 1), none, 3));
    fake.send(&mut app, window, click(false, cell(3, 1), none, 3));
    assert_eq!(selected_text(&app, window).as_deref(), Some("second line"));
    let option = Modifiers {
        left_alt: true,
        ..Modifiers::NONE
    };
    select_drag(
        &mut fake,
        &mut app,
        window,
        (cell(1, 0), cell(4, 1)),
        option,
    );
    assert_eq!(selected_text(&app, window).as_deref(), Some("ell\neco"));
}

#[test]
fn shift_s_click_extends_the_selection() {
    let (mut fake, mut app, window) = selecting("", "");
    select_drag(
        &mut fake,
        &mut app,
        window,
        (cell(0, 0), cell(5, 0)),
        Modifiers::NONE,
    );
    fake.send(&mut app, window, click(true, cell(3, 1), SHIFT, 1));
    fake.send(&mut app, window, click(false, cell(3, 1), SHIFT, 1));
    assert_eq!(
        selected_text(&app, window).as_deref(),
        Some("hello world\nsec")
    );
}

#[test]
fn a_selection_copies_its_text_as_it_ends_when_the_config_says() {
    let (mut fake, mut app, window) = selecting("", "");
    select_drag(
        &mut fake,
        &mut app,
        window,
        (cell(0, 0), cell(5, 0)),
        Modifiers::NONE,
    );
    assert_eq!(fake.clipboard_text(), None);
    let (mut fake, mut app, window) = selecting("copy-on-select = true\n", "");
    fake.send(
        &mut app,
        window,
        click(true, cell(0, 0), Modifiers::NONE, 1),
    );
    fake.send(&mut app, window, moved(cell(5, 0), Modifiers::NONE));
    // Not before the button goes up.
    assert_eq!(fake.clipboard_text(), None);
    fake.send(
        &mut app,
        window,
        click(false, cell(5, 0), Modifiers::NONE, 1),
    );
    assert_eq!(fake.clipboard_text().as_deref(), Some("hello"));
    // A click, which selects nothing, copies nothing.
    fake.send(
        &mut app,
        window,
        click(true, cell(2, 1), Modifiers::NONE, 1),
    );
    fake.send(
        &mut app,
        window,
        click(false, cell(2, 1), Modifiers::NONE, 1),
    );
    assert_eq!(fake.clipboard_text().as_deref(), Some("hello"));
    // Nor do empty cells, whose text is empty.
    select_drag(
        &mut fake,
        &mut app,
        window,
        (cell(0, 6), cell(5, 6)),
        Modifiers::NONE,
    );
    assert_eq!(selected_text(&app, window).as_deref(), Some(""));
    assert_eq!(fake.clipboard_text().as_deref(), Some("hello"));
}

#[test]
fn a_program_that_takes_the_mouse_has_the_clicks_but_shift_s() {
    let (mut fake, mut app, window) = selecting("", "\\033[?1000h\\033[?1006h");
    select_drag(
        &mut fake,
        &mut app,
        window,
        (cell(0, 0), cell(5, 0)),
        Modifiers::NONE,
    );
    assert_eq!(selected_text(&app, window), None);
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "[<0;1;1M"));
    select_drag(&mut fake, &mut app, window, (cell(0, 0), cell(5, 0)), SHIFT);
    assert_eq!(selected_text(&app, window).as_deref(), Some("hello"));
}

#[test]
fn a_program_that_takes_the_clicks_has_the_right_button_but_with_shift() {
    let (mut fake, mut app, window) = selecting("", "\\033[?1000h\\033[?1006h");
    right_click(&mut fake, &mut app, window, cell(2, 0), Modifiers::NONE);
    let control = Modifiers {
        control: true,
        ..Modifiers::NONE
    };
    fake.send(&mut app, window, click(true, cell(4, 0), control, 1));
    fake.send(&mut app, window, click(false, cell(4, 0), control, 1));
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "^[[<2;3;1M^[[<2;3;1m^[[<16;5;1M^[[<16;5;1m")
    });
    assert!(fake.context_menus().is_empty());
    // With Shift, the menu opens, and the program learns of nothing.
    right_click(&mut fake, &mut app, window, cell(8, 0), SHIFT);
    assert_eq!(selected_text(&app, window).as_deref(), Some("world"));
    assert_eq!(context_menu(&fake, window).0, cell(8, 0));
    fake.send(&mut app, window, typed(KeyCode::KeyX, "x", false));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "1mx"));
}

#[test]
fn output_during_a_drag_leaves_its_anchor_on_its_text() {
    let (mut fake, mut app, window, ninety) = numbers();
    let none = Modifiers::NONE;
    fake.send(&mut app, window, click(true, cell(0, ninety), none, 1));
    fake.send(&mut app, window, moved(cell(2, ninety), none));
    assert_eq!(selected_text(&app, window).as_deref(), Some("90"));
    // Three lines scroll `90` up; the pointer, on the same row of the
    // screen, now over `93`.
    more_output(&mut fake, &mut app, window, "103");
    fake.send(&mut app, window, moved(cell(2, ninety), none));
    assert_eq!(
        selected_text(&app, window).as_deref(),
        Some("90\n91\n92\n93")
    );
    fake.send(&mut app, window, click(false, cell(2, ninety), none, 1));
    // Shift's click after more output extends from `90` too.
    more_output(&mut fake, &mut app, window, "106");
    fake.send(&mut app, window, click(true, cell(2, ninety), SHIFT, 1));
    fake.send(&mut app, window, click(false, cell(2, ninety), SHIFT, 1));
    let text = selected_text(&app, window).unwrap();
    assert!(
        text.starts_with("90\n91") && text.ends_with("\n96"),
        "{text:?}"
    );
}

#[test]
fn a_drag_past_the_bottom_scrolls_the_view_down_and_a_release_stops_it() {
    let mut fake = Fake::default();
    let mut app = app(
        unpadded(),
        shell("seq 1 200; echo ready; stty raw -echo; cat -v"),
    );
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    app.pane(window).scroll(Scroll::Up(10));
    let none = Modifiers::NONE;
    fake.send(&mut app, window, click(true, cell(3, 2), none, 1));
    // Two rows below the window's bottom.
    let rows = f64::from(app.pane(window).grid().rows);
    let below = Point {
        x: 1.0,
        y: 8.0 * (rows + 2.0),
    };
    fake.send(&mut app, window, moved(below, none));
    assert!(app.scroll_timer.is_some());
    fake.fire_timers(&mut app, Instant::now() + SELECTION_SCROLL);
    assert!(app.pane(window).view_offset() < 10);
    // The release, past the edge, stops it.
    fake.send(&mut app, window, click(false, below, none, 1));
    fake.fire_timers(&mut app, Instant::now() + SELECTION_SCROLL);
    assert!(app.scroll_timer.is_none());
    let offset = app.pane(window).view_offset();
    fake.fire_timers(&mut app, Instant::now() + SELECTION_SCROLL * 2);
    assert_eq!(app.pane(window).view_offset(), offset);
}

#[test]
fn a_double_click_copies_its_word_on_select() {
    let (mut fake, mut app, window) = selecting("copy-on-select = true\n", "");
    let none = Modifiers::NONE;
    fake.send(&mut app, window, click(true, cell(7, 0), none, 2));
    fake.send(&mut app, window, click(false, cell(7, 0), none, 2));
    assert_eq!(fake.clipboard_text().as_deref(), Some("world"));
}

/// The app of the config `text`, its window of the focus running a program
/// that shows a path and its line from the column 3 of its first row, a mail
/// address from the column 4 of the second, words alone on the third, and
/// a path of characters of two columns on the fourth, after `modes`.
fn with_things(text: &str, modes: &str) -> (Fake, App, WindowId) {
    let (mut fake, mut app, window) = configured(
        text,
        shell(&format!(
            "stty raw -echo; printf '{modes}in src/main.rs:42:7 now\\r\\nto (me@example.com)\\r\\n\
             plain words\\r\\n日本/メモ, ok\\r\\n'; echo ready; cat -v"
        )),
    );
    fake.send(&mut app, window, WindowEvent::Focused(true));
    (fake, app, window)
}

/// The left button's clicks at `at` with `mods`, one after the other: each
/// one's press and release, of those in `clicks` in a row.
fn clicks_in_a_row(
    fake: &mut Fake,
    app: &mut App,
    window: WindowId,
    (at, mods): (Point, Modifiers),
    clicks: std::ops::RangeInclusive<u32>,
) {
    for count in clicks {
        fake.send(app, window, click(true, at, mods, count));
        fake.send(app, window, click(false, at, mods, count));
    }
}

#[test]
fn four_clicks_select_the_whole_thing_under_the_pointer() {
    let (mut fake, mut app, window) = with_things("", "");
    let none = Modifiers::NONE;
    // A word, a line, then the path and its line, whole.
    clicks_in_a_row(&mut fake, &mut app, window, (cell(8, 0), none), 1..=2);
    let word = selected_text(&app, window).unwrap();
    assert!(word.contains("main") && !word.contains(' '), "{word}");
    for (count, selected) in [
        (3, "in src/main.rs:42:7 now"),
        (4, "src/main.rs:42:7"),
        // One more in the row is the same.
        (5, "src/main.rs:42:7"),
    ] {
        let place = (cell(8, 0), none);
        clicks_in_a_row(&mut fake, &mut app, window, place, count..=count);
        assert_eq!(selected_text(&app, window).as_deref(), Some(selected));
    }
    // The view shows it at its next frame.
    run_until(&mut fake, &mut app, |_, app| {
        app.pane(window).snapshot().selection().is_some()
    });
    // Another thing, of its own four clicks.
    clicks_in_a_row(&mut fake, &mut app, window, (cell(9, 1), none), 1..=4);
    assert_eq!(
        selected_text(&app, window).as_deref(),
        Some("me@example.com")
    );
    // Where nothing is, the line of the third click stays.
    clicks_in_a_row(&mut fake, &mut app, window, (cell(2, 2), none), 1..=4);
    assert_eq!(selected_text(&app, window).as_deref(), Some("plain words"));
    // Of characters of two columns, from either of a character's.
    for column in [0, 1, 4, 5, 8] {
        let place = (cell(column, 3), none);
        clicks_in_a_row(&mut fake, &mut app, window, place, 1..=4);
        assert_eq!(selected_text(&app, window).as_deref(), Some("日本/メモ"));
    }
    // A click then takes it away.
    clicks_in_a_row(&mut fake, &mut app, window, (cell(2, 2), none), 1..=1);
    assert_eq!(selected_text(&app, window), None);
    // Nothing copied without `copy-on-select`.
    assert_eq!(fake.clipboard_text(), None);
}

#[test]
fn what_four_clicks_select_is_copied_as_the_button_goes_up() {
    let (mut fake, mut app, window) = with_things("[clipboard]\ncopy-on-select = true\n", "");
    let none = Modifiers::NONE;
    let at = cell(8, 0);
    clicks_in_a_row(&mut fake, &mut app, window, (at, none), 1..=3);
    let line = Some("in src/main.rs:42:7 now");
    assert_eq!(fake.clipboard_text().as_deref(), line);
    fake.send(&mut app, window, click(true, at, none, 4));
    assert_eq!(fake.clipboard_text().as_deref(), line);
    // The pointer that moves while the button is down selects no more.
    fake.send(&mut app, window, moved(cell(15, 1), none));
    fake.send(&mut app, window, click(false, cell(15, 1), none, 4));
    assert_eq!(fake.clipboard_text().as_deref(), Some("src/main.rs:42:7"));
    // A window that loses the focus before the button goes up copies it
    // then, and waits for no release.
    let mail = cell(9, 1);
    clicks_in_a_row(&mut fake, &mut app, window, (mail, none), 1..=3);
    fake.send(&mut app, window, click(true, mail, none, 4));
    assert!(app.windows[&window].pressing());
    fake.send(&mut app, window, WindowEvent::Focused(false));
    assert!(!app.windows[&window].pressing());
    assert_eq!(fake.clipboard_text().as_deref(), Some("me@example.com"));
}

#[test]
fn what_a_command_of_four_clicks_copies_stays_copied_as_the_button_goes_up() {
    let (mut fake, mut app, window) = with_things(
        "[clipboard]\ncopy-on-select = true\n[keys]\n\"quadruple-click\" = \"links.copy\"\n",
        "\\033]8;;https://lokyr.dev/x\\033\\\\at\\033]8;;\\033\\\\ ",
    );
    // The command copies the address of the mail link that the pane shows;
    // the line of the third click stays selected.
    let place = (cell(1, 0), Modifiers::NONE);
    clicks_in_a_row(&mut fake, &mut app, window, place, 1..=3);
    let line = selected_text(&app, window);
    assert_eq!(fake.clipboard_text(), line);
    fake.send(&mut app, window, click(true, place.0, place.1, 4));
    let copied = Some("https://lokyr.dev/x".to_owned());
    assert_eq!(fake.clipboard_text(), copied);
    assert!(app.windows[&window].pressing());
    fake.send(&mut app, window, click(false, place.0, place.1, 4));
    assert!(!app.windows[&window].pressing());
    assert_eq!(fake.clipboard_text(), copied);
    assert_eq!(selected_text(&app, window), line);
}

#[test]
fn shift_s_click_extends_what_four_clicks_selected() {
    let (mut fake, mut app, window) = with_things("", "");
    clicks_in_a_row(
        &mut fake,
        &mut app,
        window,
        (cell(8, 0), Modifiers::NONE),
        1..=4,
    );
    clicks_in_a_row(&mut fake, &mut app, window, (cell(2, 1), SHIFT), 1..=1);
    assert_eq!(
        selected_text(&app, window).as_deref(),
        Some("src/main.rs:42:7 now\nto")
    );
}

/// The app of the config `text`, its window of the focus on a command's
/// output of two rows, from the row 1, between its marks.
fn with_output(text: &str) -> (Fake, App, WindowId) {
    let (mut fake, mut app, window) = configured(
        text,
        shell(concat!(
            "printf '\\033]133;A\\007$ \\033]133;B\\007ls\\r\\n\\033]133;C\\007one\\r\\ntwo\\r\\n",
            "\\033]133;D;0\\007\\033]133;A\\007$ \\033]133;B\\007last\\r\\n'; echo ready; sleep 30"
        )),
    );
    fake.send(&mut app, window, WindowEvent::Focused(true));
    (fake, app, window)
}

#[test]
fn what_the_context_menu_s_command_selects_is_the_mouse_s_selection() {
    let (mut fake, mut app, window) = with_output("");
    right_click(&mut fake, &mut app, window, cell(1, 2), Modifiers::NONE);
    assert_eq!(selected_text(&app, window).as_deref(), Some("two"));
    let chosen = WindowEvent::ContextCommand("pane.select-output".to_owned());
    fake.send(&mut app, window, chosen);
    // It selects once it has read the output's last row, off the main
    // thread.
    run_until(&mut fake, &mut app, |_, app| {
        selected_text(app, window).is_some_and(|text| text.trim_end() == "one\ntwo")
    });
    // Shift's click extends it from its first cell, not from the word that
    // the menu's click selected.
    clicks_in_a_row(&mut fake, &mut app, window, (cell(4, 3), SHIFT), 1..=1);
    assert_eq!(
        selected_text(&app, window).as_deref(),
        Some("one\ntwo\n$ la")
    );
    // Nothing copied without `copy-on-select`.
    assert_eq!(fake.clipboard_text(), None);
}

#[test]
fn what_the_context_menu_s_command_selects_is_copied_with_copy_on_select() {
    let chosen = |id: &str| WindowEvent::ContextCommand(id.to_owned());
    let (mut fake, mut app, window) = with_output("[clipboard]\ncopy-on-select = true\n");
    let all = "$ ls\none\ntwo\n$ last\nready";
    for (command, copied) in [("pane.select-output", "one\ntwo"), ("pane.select-all", all)] {
        // Not the word that the menu's click selects, which a paste from the
        // menu would take.
        fake.set_clipboard_text("before");
        right_click(&mut fake, &mut app, window, cell(9, 0), Modifiers::NONE);
        right_click(&mut fake, &mut app, window, cell(1, 1), Modifiers::NONE);
        assert_eq!(selected_text(&app, window).as_deref(), Some("one"));
        assert_eq!(fake.clipboard_text().as_deref(), Some("before"));
        fake.send(&mut app, window, chosen(command));
        run_until(&mut fake, &mut app, |fake, _| {
            fake.clipboard_text()
                .is_some_and(|text| text.trim_end() == copied)
        });
    }
}

#[test]
fn what_a_key_or_a_press_selects_after_the_context_menu_is_not_copied() {
    let (mut fake, mut app, window) = with_things("[clipboard]\ncopy-on-select = true\n", "");
    // The menu's command finds nothing there to select.
    let nothing = |fake: &mut Fake, app: &mut App| {
        for x in [20, 8] {
            right_click(fake, app, window, cell(x, 2), Modifiers::NONE);
        }
        let chosen = WindowEvent::ContextCommand("links.smart-select".to_owned());
        fake.send(app, window, chosen);
        assert!(app.menu_selects.is_some());
    };
    let whole = |app: &App| {
        selected_text(app, window).is_some_and(|text| text.starts_with("in src/main.rs:42:7 now"))
    };
    // The menu bar's command then selects; or a key's; or a key goes to a
    // panel or to the program, which may select after it; or a drag, which
    // copies only as the button goes up.
    nothing(&mut fake, &mut app);
    app.run(&mut fake, "pane.select-all", Args::new());
    assert!(whole(&app) && app.menu_selects.is_none());
    nothing(&mut fake, &mut app);
    fake.send(&mut app, window, command_key(KeyCode::KeyA, "a"));
    assert!(whole(&app) && app.menu_selects.is_none());
    nothing(&mut fake, &mut app);
    fake.send(&mut app, window, key());
    assert!(app.menu_selects.is_none());
    nothing(&mut fake, &mut app);
    fake.send(
        &mut app,
        window,
        click(true, cell(0, 0), Modifiers::NONE, 1),
    );
    assert!(app.menu_selects.is_none());
    assert_eq!(fake.clipboard_text(), None);
}

#[test]
fn the_context_menu_selects_the_thing_that_it_opened_on_and_shows_its_file() {
    let (mut fake, mut app, window) = with_things("[clipboard]\ncopy-on-select = true\n", "");
    let items = ["links.smart-select", "links.reveal"].map(str::to_owned);
    let chosen = |id: &str| WindowEvent::ContextCommand(id.to_owned());
    let listed = |fake: &Fake| {
        let (_, _, menu) = fake.context_menus().last().unwrap();
        let ids: Vec<String> = commands_of(&menu.items)
            .map(|(_, command)| command.clone())
            .collect();
        assert!(items.iter().all(|item| ids.contains(item)));
        context_menu(fake, window).2
    };
    // On `42`, the word that the menu's click selects: the path and its line
    // whole in its place, and no file there to show.
    right_click(&mut fake, &mut app, window, cell(16, 0), Modifiers::NONE);
    let dimmed = listed(&fake);
    assert!(!dimmed.contains(&items[0]) && dimmed.contains(&items[1]));
    assert_eq!(selected_text(&app, window).as_deref(), Some("42"));
    fake.send(&mut app, window, chosen("links.smart-select"));
    assert_eq!(
        selected_text(&app, window).as_deref(),
        Some("src/main.rs:42:7")
    );
    // Copied, as `copy-on-select` says; again too, of a menu opened on what
    // is selected already, which it keeps.
    assert_eq!(fake.clipboard_text().as_deref(), Some("src/main.rs:42:7"));
    fake.set_clipboard_text("other");
    right_click(&mut fake, &mut app, window, cell(5, 0), Modifiers::NONE);
    assert_eq!(fake.clipboard_text().as_deref(), Some("other"));
    fake.send(&mut app, window, chosen("links.smart-select"));
    assert_eq!(fake.clipboard_text().as_deref(), Some("src/main.rs:42:7"));
    // Where nothing is, both dimmed, and the word stays.
    right_click(&mut fake, &mut app, window, cell(8, 2), Modifiers::NONE);
    let dimmed = listed(&fake);
    assert!(items.iter().all(|item| dimmed.contains(item)));
    fake.send(&mut app, window, chosen("links.smart-select"));
    assert_eq!(selected_text(&app, window).as_deref(), Some("words"));
    assert_eq!(fake.clipboard_text().as_deref(), Some("src/main.rs:42:7"));
}

#[test]
fn a_program_that_takes_the_mouse_has_the_four_clicks_but_shift_s() {
    let (mut fake, mut app, window) = with_things("", "\\033[?1000h\\033[?1006h");
    let at = cell(8, 0);
    clicks_in_a_row(&mut fake, &mut app, window, (at, Modifiers::NONE), 1..=4);
    assert_eq!(selected_text(&app, window), None);
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, &"^[[<0;9;1M^[[<0;9;1m".repeat(4))
    });
    // Shift, which keeps them for the terminal, is no part of the binding.
    clicks_in_a_row(&mut fake, &mut app, window, (at, SHIFT), 1..=4);
    assert_eq!(
        selected_text(&app, window).as_deref(),
        Some("src/main.rs:42:7")
    );
}

#[test]
fn four_clicks_select_the_line_without_their_binding() {
    for text in [
        "[keys]\n\"quadruple-click\" = false\n",
        "[plugins.links]\nenabled = false\n",
        // Of another modifier, not of none.
        "[keys]\n\"quadruple-click\" = false\n\"alt+quadruple-click\" = \"links.smart-select\"\n",
    ] {
        let (mut fake, mut app, window) = with_things(text, "");
        clicks_in_a_row(
            &mut fake,
            &mut app,
            window,
            (cell(8, 0), Modifiers::NONE),
            1..=4,
        );
        assert_eq!(
            selected_text(&app, window).as_deref(),
            Some("in src/main.rs:42:7 now"),
            "{text}"
        );
        assert!(!app.windows[&window].pressing());
    }
    // A window without the focus selects the line too.
    let (mut fake, mut app, window) = with_things("", "");
    fake.send(&mut app, window, WindowEvent::Focused(false));
    clicks_in_a_row(
        &mut fake,
        &mut app,
        window,
        (cell(8, 0), Modifiers::NONE),
        1..=4,
    );
    assert_eq!(
        selected_text(&app, window).as_deref(),
        Some("in src/main.rs:42:7 now")
    );
}

#[test]
fn four_clicks_run_the_command_that_the_config_binds_them_to() {
    let (mut fake, mut app, window) =
        with_things("[keys]\n\"alt+quadruple-click\" = \"window.new\"\n", "");
    let alt = Modifiers {
        left_alt: true,
        ..Modifiers::NONE
    };
    clicks_in_a_row(&mut fake, &mut app, window, (cell(8, 0), alt), 1..=3);
    assert_eq!(fake.windows().count(), 1);
    clicks_in_a_row(&mut fake, &mut app, window, (cell(8, 0), alt), 4..=4);
    assert_eq!(fake.windows().count(), 2);
}

#[test]
fn a_key_takes_the_place_of_what_four_clicks_selected_on_the_command_line() {
    let (mut fake, mut app, window) = configured(
        "[plugins.links.smart-selection.half]\npattern = \"hel\"\n",
        prompt_shell(";cl=line"),
    );
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "$ echo hello")
    });
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let row = prompt_row(&app, window);
    // From the second click on, as the first moves the shell's cursor.
    clicks_in_a_row(
        &mut fake,
        &mut app,
        window,
        (cell(8, row), Modifiers::NONE),
        2..=4,
    );
    assert_eq!(selected_text(&app, window).as_deref(), Some("hel"));
    // Two left arrows from the end, then three Backspaces, as DEL.
    fake.send(&mut app, window, typed(KeyCode::Backspace, "\u{7f}", false));
    let sent = format!("sent {}{}", "1b5b44".repeat(2), "7f".repeat(3));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, &sent));
    assert_eq!(selected_text(&app, window), None);
}

#[test]
fn a_drag_past_the_top_scrolls_the_view_under_the_selection() {
    let mut fake = Fake::default();
    let mut app = app(
        unpadded(),
        shell("seq 1 200; echo ready; stty raw -echo; cat -v"),
    );
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    let none = Modifiers::NONE;
    fake.send(&mut app, window, click(true, cell(3, 2), none, 1));
    // Two rows above the window's top.
    let above = Point { x: 1.0, y: -12.0 };
    fake.send(&mut app, window, moved(above, none));
    assert!(app.scroll_timer.is_some());
    for _ in 0..3 {
        fake.fire_timers(&mut app, Instant::now() + SELECTION_SCROLL);
    }
    // Three steps of two rows; the selection goes up with the view.
    assert_eq!(app.pane(window).view_offset(), 6);
    // From where the view brought the pointer, six rows above the
    // screen's top row, `141`, to the press's, after `143`.
    let text = selected_text(&app, window).unwrap();
    assert_eq!(text.lines().count(), 9, "{text:?}");
    assert!(text.starts_with("135\n136"), "{text:?}");
    assert!(text.ends_with("142\n143"), "{text:?}");
    // Back within the grid, the scrolling stops.
    fake.send(&mut app, window, moved(cell(0, 0), none));
    fake.fire_timers(&mut app, Instant::now() + SELECTION_SCROLL);
    assert_eq!(app.pane(window).view_offset(), 6);
    assert!(app.scroll_timer.is_none());
    fake.send(&mut app, window, click(false, cell(0, 0), none, 1));
}

#[test]
fn a_click_reaches_a_program_that_tracks_the_mouse_but_with_shift() {
    let (mut fake, mut app, window) = started_with(reader("\\033[?1000h\\033[?1006h"));
    // Shift keeps the click for the terminal.
    fake.send(
        &mut app,
        window,
        press(MouseButton::Left, true, cell(2, 1), SHIFT),
    );
    fake.send(
        &mut app,
        window,
        press(MouseButton::Left, false, cell(2, 1), SHIFT),
    );
    fake.send(
        &mut app,
        window,
        press(MouseButton::Left, true, cell(4, 2), Modifiers::NONE),
    );
    fake.send(
        &mut app,
        window,
        press(MouseButton::Left, false, cell(4, 2), Modifiers::NONE),
    );
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "^[[<0;5;3M^[[<0;5;3m")
    });
    assert!(!shows(&app, window, ";3;2"), "{:?}", screen(&app, window));
}

#[test]
fn a_release_with_shift_reaches_a_program_that_learned_of_the_press() {
    let (mut fake, mut app, window) = started_with(reader("\\033[?1000h\\033[?1006h"));
    fake.send(
        &mut app,
        window,
        press(MouseButton::Left, true, cell(4, 2), Modifiers::NONE),
    );
    fake.send(
        &mut app,
        window,
        press(MouseButton::Left, false, cell(4, 2), SHIFT),
    );
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "^[[<0;5;3M^[[<4;5;3m")
    });
}

#[test]
fn a_release_goes_nowhere_when_the_program_did_not_learn_of_the_press() {
    // The mouse's tracking from the first key on.
    let program = shell(
        "stty raw -echo; echo ready; head -c 1 >/dev/null; printf '\\033[?1000h\\033[?1006h'; echo on; cat -v",
    );
    let (mut fake, mut app, window) = started_with(program);
    let at = cell(4, 2);
    fake.send(
        &mut app,
        window,
        press(MouseButton::Left, true, at, Modifiers::NONE),
    );
    fake.send(&mut app, window, key());
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "on"));
    for pressed in [false, true, false] {
        let event = press(MouseButton::Left, pressed, at, Modifiers::NONE);
        fake.send(&mut app, window, event);
    }
    run_until(&mut fake, &mut app, |_, app| {
        screen(app, window)
            .iter()
            .any(|line| line.trim() == "^[[<0;5;3M^[[<0;5;3m")
    });
}

#[test]
fn a_click_in_a_scrolled_view_reaches_the_program_at_the_screen_s_row() {
    let program =
        shell("seq 1 100; printf '\\033[?1003h\\033[?1006h'; stty raw -echo; echo ready; cat -v");
    let (mut fake, mut app, window) = started_with(program);
    let offset = |app: &App| app.pane(window).snapshot().offset();
    // Shift's wheel moves the view, which the program takes otherwise.
    let up = ScrollDelta::Lines { x: 0.0, y: 3.0 };
    fake.send(&mut app, window, wheel(up, SHIFT));
    run_until(&mut fake, &mut app, |_, app| offset(app) == 3);
    // A move and a click above the screen go nowhere; those on its
    // fifth row, the view's eighth, at its row.
    for at in [cell(3, 2), cell(3, 7)] {
        let moved = WindowEvent::MouseMoved {
            position: at,
            mods: Modifiers::NONE,
        };
        fake.send(&mut app, window, moved);
    }
    for row in [2, 7] {
        for pressed in [true, false] {
            let event = press(MouseButton::Left, pressed, cell(1, row), Modifiers::NONE);
            fake.send(&mut app, window, event);
        }
    }
    // The view stays up as the program writes: down to read it.
    let down = ScrollDelta::Lines { x: 0.0, y: -3.0 };
    fake.send(&mut app, window, wheel(down, SHIFT));
    run_until(&mut fake, &mut app, |_, app| {
        screen(app, window)
            .iter()
            .any(|line| line.trim() == "^[[<35;4;5M^[[<0;2;5M^[[<0;2;5m")
    });
}

#[test]
fn a_composition_brings_the_view_back_to_the_screen() {
    let mut fake = Fake::default();
    let mut app = app(unpadded(), shell("seq 1 100; echo ready; sleep 10"));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    let offset = |app: &App| app.pane(window).snapshot().offset();
    let up = ScrollDelta::Lines { x: 0.0, y: 3.0 };
    fake.send(&mut app, window, wheel(up, Modifiers::NONE));
    run_until(&mut fake, &mut app, |_, app| offset(app) == 3);
    let composing = Ime::Preedit {
        text: "に".to_owned(),
        selection: 3..3,
    };
    fake.send(&mut app, window, WindowEvent::Ime(composing));
    run_until(&mut fake, &mut app, |_, app| offset(app) == 0);
}

#[test]
fn the_candidates_go_at_a_composition_moved_left_of_the_cursor() {
    // The cursor in the last column.
    let mut fake = Fake::default();
    let mut app = app(unpadded(), shell("printf 'ready\\033[999G'; sleep 10"));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    let columns = app.pane(window).snapshot().cols();
    let area = |fake: &mut Fake, app: &mut App| {
        fake.send(app, window, WindowEvent::Frame);
        fake.window(window).unwrap().text_area.unwrap().0.x
    };
    run_until(&mut fake, &mut app, |_, app| {
        app.pane(window).snapshot().cursor().position.x == columns - 1
    });
    // A column is 4 points: the cursor's, then the composition's, of
    // four cells, as far left as it takes.
    assert_eq!(area(&mut fake, &mut app), f64::from(columns - 1) * 4.0);
    let composing = Ime::Preedit {
        text: "日本".to_owned(),
        selection: 6..6,
    };
    fake.send(&mut app, window, WindowEvent::Ime(composing));
    assert_eq!(area(&mut fake, &mut app), f64::from(columns - 4) * 4.0);
}

#[test]
fn the_wheel_moves_the_view_through_the_scrollback() {
    let mut fake = Fake::default();
    let mut app = app(unpadded(), shell("seq 1 100; echo ready; sleep 10"));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    let offset = |app: &App| app.pane(window).snapshot().offset();
    fake.send(
        &mut app,
        window,
        wheel(ScrollDelta::Lines { x: 0.0, y: 3.0 }, Modifiers::NONE),
    );
    run_until(&mut fake, &mut app, |_, app| offset(app) == 3);
    // A trackpad's points, by rows of 8: a row and a half down, and the
    // half that makes a row with the next.
    let points = |y| wheel(ScrollDelta::Points { x: 0.0, y }, Modifiers::NONE);
    fake.send(&mut app, window, points(-12.0));
    run_until(&mut fake, &mut app, |_, app| offset(app) == 2);
    fake.send(&mut app, window, points(-4.0));
    run_until(&mut fake, &mut app, |_, app| offset(app) == 1);
    // Shift turns a mouse's wheel sideways, which still scrolls the view.
    fake.send(
        &mut app,
        window,
        wheel(ScrollDelta::Lines { x: 2.0, y: 0.0 }, SHIFT),
    );
    run_until(&mut fake, &mut app, |_, app| offset(app) == 3);
}

#[test]
fn the_wheel_goes_to_a_program_that_takes_it_but_with_shift() {
    let (mut fake, mut app, window) = started_with(reader("\\033[?1000h\\033[?1006h"));
    let up = ScrollDelta::Lines { x: 0.0, y: 1.0 };
    fake.send(&mut app, window, wheel(up, Modifiers::NONE));
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "^[[<64;1;1M")
    });
    // With Shift, the view moves, without the program.
    fake.send(&mut app, window, wheel(up, SHIFT));
    let offset = |app: &App| app.pane(window).snapshot().offset();
    // The screen has no scrollback yet: the view stays, and the program
    // learns nothing more, a while after.
    let pause = Instant::now() + Duration::from_millis(300);
    run_until(&mut fake, &mut app, |_, _| Instant::now() > pause);
    assert_eq!(offset(&app), 0);
    assert_eq!(
        screen(&app, window).concat().matches("^[[<").count(),
        1,
        "{:?}",
        screen(&app, window)
    );
}

#[test]
fn the_wheel_sends_the_cursor_keys_on_the_alternate_screen() {
    let (mut fake, mut app, window) = started_with(reader("\\033[?1049h"));
    let down = ScrollDelta::Lines { x: 0.0, y: -2.0 };
    fake.send(&mut app, window, wheel(down, Modifiers::NONE));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "^[[B^[[B"));
}

#[test]
fn a_trackpad_s_swipe_keeps_to_its_axis_and_its_momentum_too() {
    use lokyr_platform_core::ScrollPhase::{Ended, Moved, Started};
    let (mut fake, mut app, window) = started_with(reader("\\033[?1000h\\033[?1006h"));
    let gesture = |x, y, phase, momentum| WindowEvent::Scroll {
        delta: ScrollDelta::Points { x, y },
        phase: Some(phase),
        momentum,
        position: cell(0, 0),
        mods: Modifiers::NONE,
    };
    // Rows of 8 points. A swipe up that drifts right, 4 rows up and more
    // than 2 across, then its momentum, a row up and most of one across:
    // steps up alone.
    fake.send(&mut app, window, gesture(0.0, 0.0, Started, false));
    fake.send(&mut app, window, gesture(3.0, 12.0, Moved, false));
    for _ in 0..3 {
        fake.send(&mut app, window, gesture(6.0, 8.0, Moved, false));
    }
    fake.send(&mut app, window, gesture(0.0, 0.0, Ended, false));
    fake.send(&mut app, window, gesture(6.0, 8.0, Started, true));
    fake.send(&mut app, window, gesture(0.0, 0.0, Ended, true));
    // A swipe left that drifts up, then its momentum: steps across alone.
    fake.send(&mut app, window, gesture(12.0, 3.0, Started, false));
    for _ in 0..3 {
        fake.send(&mut app, window, gesture(8.0, 6.0, Moved, false));
    }
    fake.send(&mut app, window, gesture(0.0, 0.0, Ended, false));
    fake.send(&mut app, window, gesture(8.0, 6.0, Started, true));
    fake.send(&mut app, window, gesture(0.0, 0.0, Ended, true));
    let reports = |app: &App, button: &str| {
        screen(app, window)
            .concat()
            .matches(&format!("^[[<{button};"))
            .count()
    };
    run_until(&mut fake, &mut app, |_, app| reports(app, "66") == 5);
    let pause = Instant::now() + Duration::from_millis(300);
    run_until(&mut fake, &mut app, |_, _| Instant::now() > pause);
    let all = ["64", "65", "66", "67"].map(|button| reports(&app, button));
    assert_eq!(all, [5, 0, 5, 0], "{:?}", screen(&app, window));
}

/// The app without padding, scrolling by pixels, its window running
/// `program`, once it shows `ready`: rows of 8 points, of 16 pixels.
fn smooth(program: Program) -> (Fake, App, WindowId) {
    let mut config = unpadded();
    config.window.smooth_scroll = true;
    let mut fake = Fake::default();
    let mut app = app(config, program);
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    (fake, app, window)
}

/// A trackpad's scroll of `y` points, of its fingers or, with `momentum`,
/// of the momentum after they lifted, with `mods`.
fn swiped(y: f64, momentum: bool, mods: Modifiers) -> WindowEvent {
    WindowEvent::Scroll {
        delta: ScrollDelta::Points { x: 0.0, y },
        phase: Some(lokyr_platform_core::ScrollPhase::Moved),
        momentum,
        position: cell(0, 0),
        mods,
    }
}

/// Where the view of `window` is, as the frames draw it once a trackpad's
/// ease is done: its offset above the screen and its share of a row, to
/// the fourth decimal, past the rounding of the steps that add up to it.
fn drawn_view(fake: &mut Fake, app: &mut App, window: WindowId) -> (usize, f32) {
    fake.send(app, window, WindowEvent::Frame);
    run_until(fake, app, |fake, _| {
        !fake.window(window).unwrap().frame_requested
    });
    let snapshot = app.pane(window).snapshot();
    (snapshot.offset(), (snapshot.fraction() * 1e4).round() / 1e4)
}

/// The rows that the view of `window` is up from the screen, of its share.
fn rows_up_of(app: &App, window: WindowId) -> f64 {
    let snapshot = app.pane(window).snapshot();
    // Far fewer rows than an `f64` holds exactly.
    snapshot.offset() as f64 - f64::from(snapshot.fraction())
}

#[test]
fn a_trackpad_scrolls_the_view_by_pixels_with_smooth_scroll() {
    let (mut fake, mut app, window) = smooth(shell("seq 1 100; echo ready; sleep 30"));
    let none = Modifiers::NONE;
    // Up a row and a half: the view a share of a row up, of a frame asked
    // for at once, as its ease ends.
    fake.send(&mut app, window, swiped(12.0, false, none));
    assert!(fake.window(window).unwrap().frame_requested);
    assert_eq!(drawn_view(&mut fake, &mut app, window), (2, 0.5));
    // A quarter of a row more moves the share alone.
    fake.send(&mut app, window, swiped(2.0, false, none));
    assert_eq!(drawn_view(&mut fake, &mut app, window), (2, 0.25));
    // The momentum, as macOS sends it after the fingers lift.
    fake.send(&mut app, window, swiped(-6.0, true, none));
    assert_eq!(drawn_view(&mut fake, &mut app, window), (1, 0.0));
    // The view stops at the screen and at the scrollback's top, of no
    // share and no bounce.
    fake.send(&mut app, window, swiped(-100.0, true, none));
    assert_eq!(drawn_view(&mut fake, &mut app, window), (0, 0.0));
    // There, the momentum's scroll asks for no frame.
    fake.send(&mut app, window, swiped(-6.0, true, none));
    assert!(!fake.window(window).unwrap().frame_requested);
    fake.send(&mut app, window, swiped(100_000.0, true, none));
    let top = app.pane(window).snapshot().scrollback();
    assert_eq!(drawn_view(&mut fake, &mut app, window), (top, 0.0));
}

#[test]
fn a_trackpad_s_scroll_eases_the_view_a_frame_at_every_refresh() {
    let (mut fake, mut app, window) = smooth(shell("seq 1 100; echo ready; sleep 30"));
    let none = Modifiers::NONE;
    let requested = |fake: &Fake| fake.window(window).unwrap().frame_requested;
    // Two rows up: the frame at once moves the view half of them, and asks
    // for the next.
    let before = Instant::now();
    fake.send(&mut app, window, swiped(16.0, false, none));
    fake.send(&mut app, window, WindowEvent::Frame);
    let first = rows_up_of(&app, window);
    assert!((0.95..1.3).contains(&first), "{first}");
    assert!(requested(&fake));
    // The next at its own pace, a little quicker than the display's
    // refresh, of a sixtieth of a second.
    let next = fake.window(window).unwrap().frame_at.unwrap();
    let refresh = Duration::from_secs(1) / 60;
    assert!(next > before + refresh - Duration::from_millis(1));
    assert!(next < Instant::now() + refresh);
    // The frames after, at their refreshes, take it to the two rows, a
    // share of them each, then ask for none.
    let mut frames = 0;
    let mut last = first;
    run_until(&mut fake, &mut app, |fake, app| {
        let up = rows_up_of(app, window);
        if up != last {
            assert!(up > last && up <= 2.0, "{last} then {up}");
            frames += 1;
            last = up;
        }
        !requested(fake)
    });
    assert_eq!(drawn_view(&mut fake, &mut app, window), (2, 0.0));
    assert!(frames > 1, "{frames}");
    // An event while it eases adds to where it goes, of either way.
    fake.send(&mut app, window, swiped(16.0, false, none));
    fake.send(&mut app, window, WindowEvent::Frame);
    fake.send(&mut app, window, swiped(-8.0, true, none));
    assert_eq!(drawn_view(&mut fake, &mut app, window), (3, 0.0));
    // At the oldest row the rest goes, and no frame comes after; up
    // there, a scroll up asks for none.
    fake.send(&mut app, window, swiped(100_000.0, true, none));
    let top = app.pane(window).snapshot().scrollback();
    assert_eq!(drawn_view(&mut fake, &mut app, window), (top, 0.0));
    assert!(app.windows[&window].mouse.ease.is_none());
    fake.send(&mut app, window, swiped(8.0, true, none));
    assert!(!requested(&fake));
    // Turned off, the ease goes, and a scroll moves the view at once.
    fake.send(&mut app, window, swiped(-16.0, true, none));
    let mut config = app.config.clone();
    config.window.smooth_scroll = false;
    app.apply(&mut fake, config);
    assert!(app.windows[&window].mouse.ease.is_none());
}

#[test]
fn a_wheel_s_step_glides_over_its_rows_with_smooth_scroll() {
    let (mut fake, mut app, window) = smooth(shell("seq 1 100; echo ready; sleep 30"));
    let lines = |y| wheel(ScrollDelta::Lines { x: 0.0, y }, Modifiers::NONE);
    let view = |app: &App| {
        let snapshot = app.pane(window).snapshot();
        (snapshot.offset(), snapshot.fraction())
    };
    // Three rows up: none at once, the frames on the way of a share of a
    // row, then the rows whole, and no frame after.
    fake.send(&mut app, window, lines(3.0));
    assert!(fake.window(window).unwrap().frame_requested);
    assert_eq!(app.pane(window).view_offset(), 0);
    let mut shares = 0;
    run_until(&mut fake, &mut app, |fake, app| {
        let (offset, share) = view(app);
        shares += usize::from(share > 0.0);
        (offset, share) == (3, 0.0) && !fake.window(window).unwrap().frame_requested
    });
    assert!(shares > 0, "no frame between the rows");
    // A step during a glide adds to where it goes.
    fake.send(&mut app, window, lines(2.0));
    fake.send(&mut app, window, WindowEvent::Frame);
    fake.send(&mut app, window, lines(2.0));
    run_until(&mut fake, &mut app, |fake, app| {
        view(app) == (7, 0.0) && !fake.window(window).unwrap().frame_requested
    });
    // A key, which brings the view back to the screen, ends a glide.
    fake.send(&mut app, window, lines(3.0));
    fake.send(&mut app, window, WindowEvent::Frame);
    fake.send(&mut app, window, typed(KeyCode::KeyX, "x", false));
    let after = Instant::now() + crate::mouse::GLIDE * 2;
    run_until(&mut fake, &mut app, |_, _| Instant::now() > after);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(view(&app), (0, 0.0));
    assert!(app.windows[&window].mouse.glide.is_none());
    // Turned off, the wheel's steps move whole rows at once.
    let mut config = app.config.clone();
    config.window.smooth_scroll = false;
    app.apply(&mut fake, config);
    fake.send(&mut app, window, lines(3.0));
    assert_eq!(app.pane(window).view_offset(), 3);
}

#[test]
fn a_glide_down_ends_at_the_screen_while_output_comes() {
    let (mut fake, mut app, window) = smooth(shell(
        "seq 1 100; echo ready; while :; do echo tick; sleep 0.02; done",
    ));
    let lines = |y| wheel(ScrollDelta::Lines { x: 0.0, y }, Modifiers::NONE);
    let glides = |app: &App| app.windows[&window].mouse.glide.is_some();
    let wait = |fake: &mut Fake, app: &mut App| {
        let after = Instant::now() + crate::mouse::GLIDE * 2;
        run_until(fake, app, |_, _| Instant::now() > after);
    };
    // At the screen, a step down is none: the view follows the output.
    fake.send(&mut app, window, lines(-3.0));
    assert!(!glides(&app));
    wait(&mut fake, &mut app);
    assert_eq!(app.pane(window).view_offset(), 0);
    // Up, then down as far as the screen was at the step, while rows
    // come: at the screen, which the view then follows.
    fake.send(&mut app, window, lines(3.0));
    run_until(&mut fake, &mut app, |_, app| {
        !glides(app) && app.pane(window).view_offset() > 0
    });
    // Of the rows that come between a look and its step too, each of a step
    // more, before a frame moves the view.
    let mut asked = 0;
    loop {
        let below = app.pane(window).view_offset();
        if below == asked {
            break;
        }
        // Far fewer rows than an `f64` holds exactly.
        fake.send(&mut app, window, lines(-((below - asked) as f64)));
        asked = below;
    }
    run_until(&mut fake, &mut app, |_, app| !glides(app));
    assert_eq!(app.pane(window).view_offset(), 0);
    wait(&mut fake, &mut app);
    assert_eq!(app.pane(window).view_offset(), 0);
    assert_eq!(app.pane(window).snapshot().fraction(), 0.0);
}

#[test]
fn a_glide_at_the_view_s_ends_is_none_of_no_frame() {
    let (mut fake, mut app, window) = smooth(shell("seq 1 100; echo ready; sleep 30"));
    let lines = |y| wheel(ScrollDelta::Lines { x: 0.0, y }, Modifiers::NONE);
    // Down at the screen.
    fake.send(&mut app, window, WindowEvent::Frame);
    fake.send(&mut app, window, lines(-3.0));
    assert!(app.windows[&window].mouse.glide.is_none());
    assert!(!fake.window(window).unwrap().frame_requested);
    // Up at the oldest row.
    app.pane(window).scroll(Scroll::Top);
    fake.send(&mut app, window, WindowEvent::Frame);
    fake.send(&mut app, window, lines(3.0));
    assert!(app.windows[&window].mouse.glide.is_none());
    assert!(!fake.window(window).unwrap().frame_requested);
    // A row short of it, the glide stops there, before its time is out.
    app.pane(window).scroll(Scroll::Down(1));
    fake.send(&mut app, window, WindowEvent::Frame);
    let top = app.pane(window).snapshot().scrollback();
    fake.send(&mut app, window, lines(3.0));
    run_until(&mut fake, &mut app, |_, app| {
        app.windows[&window].mouse.glide.is_none()
    });
    assert_eq!(app.pane(window).view_offset(), top);
}

#[test]
fn with_smooth_scroll_a_program_that_takes_the_wheel_gets_whole_steps() {
    let program =
        shell("seq 1 100; printf '\\033[?1000h\\033[?1006h'; stty raw -echo; echo ready; cat -v");
    let (mut fake, mut app, window) = smooth(program);
    // A row and a half makes a step, which the program takes.
    fake.send(&mut app, window, swiped(12.0, false, Modifiers::NONE));
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "^[[<64;1;1M")
    });
    assert_eq!(drawn_view(&mut fake, &mut app, window), (0, 0.0));
    // With Shift, the view takes it by pixels, and the program nothing.
    fake.send(&mut app, window, swiped(12.0, false, SHIFT));
    assert_eq!(drawn_view(&mut fake, &mut app, window), (2, 0.5));
    let pause = Instant::now() + Duration::from_millis(300);
    run_until(&mut fake, &mut app, |_, _| Instant::now() > pause);
    fake.send(&mut app, window, swiped(-100.0, false, SHIFT));
    assert_eq!(drawn_view(&mut fake, &mut app, window), (0, 0.0));
    assert_eq!(
        screen(&app, window).concat().matches("^[[<").count(),
        1,
        "{:?}",
        screen(&app, window)
    );
    // On the alternate screen, a wheel's steps are the cursor keys still.
    let (mut fake, mut app, window) = smooth(reader("\\033[?1049h"));
    let down = ScrollDelta::Lines { x: 0.0, y: -2.0 };
    fake.send(&mut app, window, wheel(down, Modifiers::NONE));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "^[[B^[[B"));
    assert!(app.windows[&window].mouse.glide.is_none());
}

#[test]
fn at_a_share_of_a_row_the_pointer_takes_the_cell_drawn_under_it() {
    let (mut fake, mut app, window) = smooth(shell("seq 1 100; echo ready; sleep 30"));
    // Up a row and a half: the rows drawn 4 points up, `ready` on the row
    // past the view's last.
    fake.send(&mut app, window, swiped(12.0, false, Modifiers::NONE));
    assert_eq!(drawn_view(&mut fake, &mut app, window), (2, 0.5));
    let none = Modifiers::NONE;
    let word = |fake: &mut Fake, app: &mut App, at: Point| {
        fake.send(app, window, click(true, at, none, 2));
        fake.send(app, window, click(false, at, none, 2));
        selected_text(app, window)
    };
    // Past half the band's fourth row, the view's fifth row's word.
    let fifth = row(&app, window, 4).trim().to_owned();
    let at = Point {
        x: 1.0,
        y: 8.0 * 3.0 + 5.0,
    };
    assert_eq!(word(&mut fake, &mut app, at), Some(fifth));
    // Above half of it, the fourth's.
    let fourth = row(&app, window, 3).trim().to_owned();
    let at = Point {
        x: 1.0,
        y: 8.0 * 3.0 + 3.0,
    };
    assert_eq!(word(&mut fake, &mut app, at), Some(fourth));
    // At the band's bottom, the row past the view's last.
    let rows = app.pane(window).grid().rows;
    let below = row(&app, window, rows).trim().to_owned();
    assert_eq!(below, "ready");
    let at = Point {
        x: 1.0,
        y: 8.0 * f64::from(rows) - 1.0,
    };
    assert_eq!(word(&mut fake, &mut app, at), Some(below));
}

#[test]
fn a_drag_past_the_bottom_at_a_share_of_a_row_keeps_it_and_takes_the_row_below() {
    let (mut fake, mut app, window) =
        smooth(shell("seq 1 200; echo ready; stty raw -echo; cat -v"));
    // `131` at the view's top, half a row past it.
    app.pane(window).scroll_by(9.5);
    assert_eq!(drawn_view(&mut fake, &mut app, window), (10, 0.5));
    let none = Modifiers::NONE;
    // From after `133`, to three columns of the row below the window.
    fake.send(&mut app, window, click(true, cell(3, 2), none, 1));
    let rows = f64::from(app.pane(window).grid().rows);
    let below = Point {
        x: 13.0,
        y: 8.0 * (rows + 2.0),
    };
    fake.send(&mut app, window, moved(below, none));
    fake.fire_timers(&mut app, Instant::now() + SELECTION_SCROLL);
    // Three rows down, a row for each that the pointer is past the edge,
    // the share kept, and the selection to the row past the view's last,
    // `196`.
    assert_eq!(
        app.pane(window).scrolled_place().map(|(_, share)| share),
        Some(0.5)
    );
    assert_eq!(app.pane(window).view_offset(), 7);
    let text = selected_text(&app, window).unwrap();
    assert!(text.starts_with("\n134\n"), "{text:?}");
    assert!(text.ends_with("\n195\n196"), "{text:?}");
    fake.send(&mut app, window, click(false, below, none, 1));
}

#[test]
fn moves_come_for_a_program_that_asked_for_them_once_a_cell() {
    let (mut fake, mut app, window) = started_with(reader("\\033[?1003h\\033[?1006h"));
    run_until(&mut fake, &mut app, |fake, _| {
        fake.window(window).unwrap().mouse_moves
    });
    for at in [cell(1, 0), Point { x: 6.0, y: 2.0 }, cell(3, 0)] {
        let event = WindowEvent::MouseMoved {
            position: at,
            mods: Modifiers::NONE,
        };
        fake.send(&mut app, window, event);
    }
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "^[[<35;4;1M")
    });
    // The second move, in the first's cell, reported nothing.
    let shown = screen(&app, window).concat();
    assert_eq!(shown.matches("^[[<35;").count(), 2, "{shown:?}");
    assert!(shown.contains("^[[<35;2;1M^[[<35;4;1M"), "{shown:?}");
}

#[test]
fn a_bound_key_runs_its_command_and_its_release_goes_nowhere() {
    let keys = "\"cmd+shift+n\" = \"window.new\"\n";
    let (mut fake, mut app, window) = bound(keys, reader("\\033[>3u"));
    let shifted = Modifiers { shift: true, ..CMD };
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::KeyN, "n", shifted, true),
    );
    assert_eq!(fake.windows().count(), 2);
    // The release reaches nothing, though the program asked for
    // releases, as the kitty protocol's flags have it.
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::KeyN, "n", shifted, false),
    );
    // The default too.
    fake.send(&mut app, window, key_event(KeyCode::KeyN, "n", CMD, true));
    assert_eq!(fake.windows().count(), 3);
    let pause = Instant::now() + Duration::from_millis(300);
    run_until(&mut fake, &mut app, |_, _| Instant::now() > pause);
    let shown = screen(&app, window).concat();
    assert!(!shown.contains("^["), "{shown:?}");
}

#[test]
fn a_sequence_holds_its_keys_back_until_it_runs_or_gives_them_to_the_program() {
    let keys = "\"ctrl+a>n\" = \"window.new\"\n";
    let (mut fake, mut app, window) = bound(keys, reader(""));
    fake.send(&mut app, window, key_event(KeyCode::KeyA, "a", CTRL, true));
    fake.send(&mut app, window, key_event(KeyCode::KeyA, "a", CTRL, false));
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::KeyN, "n", Modifiers::NONE, true),
    );
    assert_eq!(fake.windows().count(), 2);
    // A key that goes on with no sequence: both reach the program.
    fake.send(&mut app, window, key_event(KeyCode::KeyA, "a", CTRL, true));
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::KeyE, "e", Modifiers::NONE, true),
    );
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "^Ae"));
    let shown = screen(&app, window).concat();
    assert_eq!(shown.matches("^A").count(), 1, "{shown:?}");
    assert!(!shown.contains('n'), "{shown:?}");
}

#[test]
fn a_cmd_click_opens_the_link_under_it_rather_than_selecting() {
    let (mut fake, mut app, window, _) = pasting(
        "click",
        "[links]\nurls = \"open\"\n",
        shell(concat!(
            "stty raw -echo; cd /usr; printf 'https://lokyr.dev/x bin/\\r\\n",
            "\\033]8;;https://lokyr.dev/osc\\033\\\\here\\033]8;;\\033\\\\\\r\\n'; ",
            "echo ready; cat -v"
        )),
    );
    let cmd_click = |fake: &mut Fake, app: &mut App, col, row| {
        fake.send(app, window, click(true, cell(col, row), CMD, 1));
        fake.send(app, window, click(false, cell(col, row), CMD, 1));
        resolved(fake, app);
    };
    // A URL, a path from the program's directory, an OSC 8 link, and
    // nothing on a space.
    for (col, row) in [(2, 0), (21, 0), (1, 1), (10, 2)] {
        cmd_click(&mut fake, &mut app, col, row);
    }
    assert_eq!(
        fake.opened(),
        ["https://lokyr.dev/x", "/usr/bin", "https://lokyr.dev/osc"]
    );
    assert_eq!(selected_text(&app, window), None);
    assert!(app.windows[&window].selecting.is_none());
    // A window without the focus takes the click as a click.
    fake.send(&mut app, window, WindowEvent::Focused(false));
    cmd_click(&mut fake, &mut app, 2, 0);
    assert_eq!(fake.opened().len(), 3);
    assert!(app.windows[&window].selecting.is_some());
}

#[test]
fn a_default_of_a_command_that_is_not_there_takes_no_click() {
    let (mut fake, mut app, window, _) = pasting(
        "click-off",
        "[links]\nurls = \"open\"\n[plugins.links]\nenabled = false\n",
        shell("stty raw -echo; printf 'https://lokyr.dev/x\\r\\n'; echo ready; cat -v"),
    );
    // The system's keymap binds the click, of the links that are off.
    let bound = |app: &App| {
        app.keymap
            .bindings()
            .iter()
            .any(|binding| binding.invocation.command == "links.open")
    };
    assert!(!bound(&app));
    fake.send(&mut app, window, click(true, cell(2, 0), CMD, 1));
    fake.send(&mut app, window, click(false, cell(2, 0), CMD, 1));
    assert!(fake.opened().is_empty());
    assert!(app.windows[&window].selecting.is_some());
}

#[test]
fn a_click_runs_the_command_that_the_config_binds_it_to() {
    let mut config = Config::parse(
        "[keys]\n\"alt+click\" = \"window.new\"\n",
        std::path::Path::new("config.toml"),
    )
    .unwrap();
    config.window = unpadded().window;
    let mut fake = Fake::default();
    let mut app = app(config, shell("echo ready; sleep 10"));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let alt = Modifiers {
        left_alt: true,
        ..Modifiers::NONE
    };
    // Without the arguments that it does not take; a double click is
    // not one.
    fake.send(&mut app, window, click(true, cell(1, 0), alt, 1));
    assert_eq!(fake.windows().count(), 2);
    fake.send(&mut app, window, click(false, cell(1, 0), alt, 1));
    fake.send(&mut app, window, click(true, cell(1, 0), alt, 2));
    fake.send(&mut app, window, click(false, cell(1, 0), alt, 2));
    assert_eq!(fake.windows().count(), 2);
}

#[test]
fn a_drop_pastes_its_files_paths_or_its_text() {
    let (mut fake, mut app, window) = focused_with(reader(""));
    let paths = ["/tmp/a file.txt", "/usr/bin"].map(PathBuf::from).to_vec();
    fake.send(
        &mut app,
        window,
        WindowEvent::Dropped(Dropped::Files(paths)),
    );
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "'/tmp/a file.txt' /usr/bin")
    });
    // Text pastes as a paste does: several lines ask first.
    fake.send(
        &mut app,
        window,
        WindowEvent::Dropped(Dropped::Text("x".to_owned())),
    );
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "/usr/bin x")
    });
    assert!(fake.alerts().is_empty());
    let lines = Dropped::Text("a\nb\n".to_owned());
    fake.send(&mut app, window, WindowEvent::Dropped(lines));
    assert_eq!(fake.alerts().len(), 1);
}

#[test]
fn a_key_s_release_reaches_the_program_after_its_binding_repeated() {
    let keys = "\"ctrl+a\" = \"window.new\"\n";
    let (mut fake, mut app, window) = bound(keys, reader("\\033[>3u"));
    let bound = key_event(KeyCode::KeyA, "a", CTRL, true);
    fake.send(&mut app, window, bound.clone());
    fake.send(&mut app, window, repeated(bound));
    fake.send(&mut app, window, key_event(KeyCode::KeyA, "a", CTRL, false));
    assert_eq!(fake.windows().count(), 3);
    // The key without Control is the program's, its release too.
    let plain = Modifiers::NONE;
    fake.send(&mut app, window, key_event(KeyCode::KeyA, "a", plain, true));
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::KeyA, "a", plain, false),
    );
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "a^[[97;1:3u")
    });
}

#[test]
fn a_sequence_s_keys_go_back_to_the_program_with_their_releases() {
    let keys = "\"ctrl+a>n\" = \"window.new\"\n";
    let (mut fake, mut app, window) = bound(keys, reader("\\033[>3u"));
    // Released while the sequence waits, and held while it repeats.
    let first = key_event(KeyCode::KeyA, "a", CTRL, true);
    fake.send(&mut app, window, first.clone());
    fake.send(&mut app, window, repeated(first));
    fake.send(&mut app, window, key_event(KeyCode::KeyA, "a", CTRL, false));
    let plain = Modifiers::NONE;
    fake.send(&mut app, window, key_event(KeyCode::KeyE, "e", plain, true));
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "^[[97;5u^[[97;5:3ue")
    });
    // Pressed, then given back, then released: the release follows.
    fake.send(&mut app, window, key_event(KeyCode::KeyA, "a", CTRL, true));
    fake.send(&mut app, window, key_event(KeyCode::KeyE, "e", plain, true));
    fake.send(&mut app, window, key_event(KeyCode::KeyA, "a", CTRL, false));
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "e^[[97;5ue^[[97;5:3u")
    });
    assert_eq!(fake.windows().count(), 1);
}

#[test]
fn a_commit_and_a_keypad_key_end_a_sequence() {
    let keys = "\"ctrl+a>n\" = \"window.new\"\n";
    let (mut fake, mut app, window) = bound(keys, reader(""));
    fake.send(&mut app, window, key_event(KeyCode::KeyA, "a", CTRL, true));
    fake.send(
        &mut app,
        window,
        WindowEvent::Ime(Ime::Commit("x".to_owned())),
    );
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "^Ax"));
    fake.send(&mut app, window, key_event(KeyCode::KeyA, "a", CTRL, true));
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::Numpad1, "1", Modifiers::NONE, true),
    );
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "^Ax^A1"));
    // The sequence ended: `n` types.
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::KeyN, "n", Modifiers::NONE, true),
    );
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "^Ax^A1n"));
    assert_eq!(fake.windows().count(), 1);
}

#[test]
fn losing_the_focus_forgets_the_keys_that_the_keymap_took() {
    let keys = "\"ctrl+a\" = \"window.new\"\n";
    let (mut fake, mut app, window) = bound(keys, reader("\\033[>3u"));
    fake.send(&mut app, window, key_event(KeyCode::KeyA, "a", CTRL, true));
    // The release comes to another window.
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let plain = Modifiers::NONE;
    fake.send(&mut app, window, key_event(KeyCode::KeyA, "a", plain, true));
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::KeyA, "a", plain, false),
    );
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "a^[[97;1:3u")
    });
}

#[test]
fn a_binding_holds_with_a_selection_or_without() {
    let keys = concat!(
        "\"cmd+e\" = [\n",
        "  { command = \"pane.send-text\", args = { text = \"S\" }, when = \"selection\" },\n",
        "  { command = \"pane.send-text\", args = { text = \"N\" }, when = \"!selection\" },\n",
        "]\n",
    );
    let (mut fake, mut app, window) = bound(keys, reader(""));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let cmd_e = || key_event(KeyCode::KeyE, "e", CMD, true);
    fake.send(&mut app, window, cmd_e());
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "N"));
    // Command-A selects everything.
    fake.send(&mut app, window, command_key(KeyCode::KeyA, "a"));
    fake.send(&mut app, window, cmd_e());
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "NS"));
}

#[test]
fn a_step_of_the_wheel_runs_its_binding() {
    let keys = "\"cmd+wheel-up\" = \"window.new\"\n";
    let (mut fake, mut app, window) = bound(keys, reader(""));
    let up = ScrollDelta::Lines { x: 0.0, y: 2.0 };
    fake.send(&mut app, window, wheel(up, CMD));
    assert_eq!(fake.windows().count(), 3, "a window a step");
    // Without Command, the wheel is the view's.
    fake.send(&mut app, window, wheel(up, Modifiers::NONE));
    assert_eq!(fake.windows().count(), 3);
}

#[test]
fn keys_reach_the_program_but_command_s_do_not() {
    use lokyr_platform_core::KeyCode;

    let (mut fake, mut app) = started();
    let window = fake.windows().next().unwrap();
    // `cat`, which the terminal echoes, and which writes back each line.
    fake.send(&mut app, window, typed(KeyCode::KeyH, "h", true));
    fake.send(&mut app, window, typed(KeyCode::KeyO, "o", false));
    fake.send(&mut app, window, typed(KeyCode::KeyK, "k", false));
    fake.send(&mut app, window, typed(KeyCode::Enter, "\r", false));
    run_until(&mut fake, &mut app, |_, app| row(app, window, 1) == "ok");
    assert_eq!(row(&app, window, 0), "ok");
}

#[test]
fn a_kept_window_closes_with_a_key_that_types_or_acts_alone() {
    use lokyr_platform_core::KeyCode;

    let (mut fake, mut app, window) = ended(CloseOnExit::Clean, "exit 3");
    // A lock, Fn, a modifier and a Command key leave it open.
    for key in [
        typed(KeyCode::CapsLock, "", false),
        typed(KeyCode::Fn, "", false),
        typed(KeyCode::ShiftLeft, "", false),
        typed(KeyCode::KeyH, "h", true),
    ] {
        fake.send(&mut app, window, key);
        assert_eq!(fake.windows().count(), 1);
    }
    // What an input method composes does not show; its commit closes.
    let composing = Ime::Preedit {
        text: "に".to_owned(),
        selection: 3..3,
    };
    fake.send(&mut app, window, WindowEvent::Ime(composing));
    assert_eq!(app.windows[&window].preedit, None);
    fake.send(
        &mut app,
        window,
        WindowEvent::Ime(Ime::Commit("日".to_owned())),
    );
    assert_eq!(fake.windows().count(), 0);
}
