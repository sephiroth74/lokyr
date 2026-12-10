//! Annotations: Annotate… of the selection, in the context menu and the
//! Edit menu, which asks for a note; a dotted line under the text, the note
//! in a tooltip over it once the pointer rests there; Edit and Remove
//! Annotation of the context menu over it; the annotation that follows its
//! rows as they scroll, and comes back with the scrollback kept at the quit.

use std::time::Duration;

use lokyr_kernel::config::RestoreWindows;
use lokyr_platform_core::ContextMenu;

use super::*;

/// A program that prints a line of an error, says `ready`, then prints a
/// hundred numbers at a Return, which scroll the line away.
fn erring() -> Program {
    shell(concat!(
        "printf 'build failed: error E0308\\n'; stty -echo; echo ready; ",
        "read line; seq 1 100; read line"
    ))
}

/// The view's row that shows the error's line.
fn error_row(app: &App, window: WindowId) -> u16 {
    let rows = app.pane(window).grid().rows;
    (0..rows)
        .find(|&r| row(app, window, r).starts_with("build failed"))
        .expect("the error's line")
}

/// The context menu of `window`'s pane, opened by a right click at `at`.
fn context_at(fake: &mut Fake, app: &mut App, window: WindowId, at: Point) -> ContextMenu {
    let menus = fake.context_menus().len();
    right_click(fake, app, window, at, Modifiers::NONE);
    run_until(fake, app, |fake, _| fake.context_menus().len() > menus);
    fake.context_menus().last().unwrap().2.clone()
}

/// The command of the item titled `title` of `menu`, if it has one.
fn item(menu: &ContextMenu, title: &str) -> Option<String> {
    commands_of(&menu.items).find_map(|(shown, command)| (shown == title).then(|| command.clone()))
}

/// The annotations that the last snapshot of `window`'s pane shows, after
/// a frame: each one's id, its row and its first and last columns.
fn spans(fake: &mut Fake, app: &mut App, window: WindowId) -> Vec<(u64, u16, u16, u16)> {
    fake.send(app, window, WindowEvent::Frame);
    app.pane(window)
        .snapshot()
        .annotations()
        .iter()
        .map(|span| (span.id, span.row, span.first, span.last))
        .collect()
}

/// The open question of a note: its id, its message and the text that its
/// field holds.
fn question(fake: &Fake) -> (lokyr_platform_core::AlertId, String, String) {
    let open = fake.alerts().last().expect("the note's question");
    (
        open.id,
        open.alert.message.clone(),
        open.alert.input.clone().expect("a field"),
    )
}

#[test]
fn an_annotation_shows_its_note_over_its_text_follows_it_and_is_edited_and_removed() {
    let (mut fake, mut app, window) = started_with(erring());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let pane = app.focused(window).unwrap();
    let at = error_row(&app, window);
    // `error`, of columns 14 to 18: Annotate… of the word that the right
    // click selects, and no Edit nor Remove Annotation.
    let over = cell(15, at);
    let menu = context_at(&mut fake, &mut app, window, over);
    let annotate = item(&menu, "Annotate…").expect("Annotate…");
    assert!(!menu.dimmed.contains(&annotate), "{:?}", menu.dimmed);
    let titles: Vec<&String> = commands_of(&menu.items).map(|(title, _)| title).collect();
    assert_eq!(
        titles.iter().filter(|title| **title == "Annotate…").count(),
        1
    );
    assert!(item(&menu, "Edit Annotation…").is_none());
    assert!(item(&menu, "Remove Annotation").is_none());
    // In the Edit menu too, after the selection's items, of no Edit nor
    // Remove Annotation.
    let edit = menu_items(&fake, 2);
    let placed = edit.iter().position(|title| title == "Annotate…");
    assert!(
        placed.is_some_and(|placed| edit[placed - 1].starts_with("Select Command Output")),
        "{edit:?}"
    );
    assert!(!edit.iter().any(|title| title.contains("Annotation")));
    // Chosen, it asks for the note of `error`, whose line shows already.
    fake.send(&mut app, window, WindowEvent::ContextCommand(annotate));
    let (asked, message, field) = question(&fake);
    assert!(message.contains("error"), "{message}");
    assert_eq!(field, "");
    let shown = spans(&mut fake, &mut app, window);
    assert_eq!(shown.len(), 1, "{shown:?}");
    let id = shown[0].0;
    assert_eq!(shown[0], (id, at, 14, 18));
    fake.answer_alert_typed(&mut app, asked, (0, false), Some(" mismatched types "));
    let note = |app: &App| app.workspace.pane(pane).unwrap().note(id);
    assert_eq!(note(&app).as_deref(), Some("mismatched types"));
    // The pointer that rests over it shows its note after the tooltips'
    // wait, and the note goes as it leaves the window.
    fake.send(&mut app, window, moved(over, Modifiers::NONE));
    let tip = |app: &App| app.windows[&window].note_tip.clone();
    let waiting = tip(&app).expect("the note waits");
    assert_eq!(
        (waiting.id, waiting.note.as_str(), waiting.shown),
        (id, "mismatched types", false)
    );
    let (_, due) = app.tooltip_timer.expect("the tooltips' timer");
    if let Some(tip) = &mut app.windows.get_mut(&window).unwrap().note_tip {
        tip.since -= Duration::from_secs(2);
    }
    fake.fire_timers(&mut app, due);
    assert!(tip(&app).is_some_and(|tip| tip.shown));
    fake.send(&mut app, window, WindowEvent::MouseExited);
    assert_eq!(tip(&app), None);
    // A blank cell holds none.
    fake.send(&mut app, window, moved(cell(30, at), Modifiers::NONE));
    assert_eq!(tip(&app), None);
    // The output that scrolls its line away keeps it, off the view; the
    // view scrolled back shows it on its text.
    fake.send(&mut app, window, typed(KeyCode::Enter, "\r", false));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "100"));
    assert!(spans(&mut fake, &mut app, window).is_empty());
    assert_eq!(note(&app).as_deref(), Some("mismatched types"));
    app.pane(window).scroll(Scroll::Top);
    fake.send(&mut app, window, WindowEvent::Frame);
    let at = error_row(&app, window);
    assert_eq!(spans(&mut fake, &mut app, window), [(id, at, 14, 18)]);
    // Over it, the context menu edits it or takes it away, and offers no
    // Annotate….
    let over = cell(16, at);
    let menu = context_at(&mut fake, &mut app, window, over);
    assert!(item(&menu, "Annotate…").is_none());
    let edit = item(&menu, "Edit Annotation…").expect("Edit Annotation…");
    fake.send(&mut app, window, WindowEvent::ContextCommand(edit));
    let (asked, message, field) = question(&fake);
    assert!(message.contains("error"), "{message}");
    assert_eq!(field, "mismatched types");
    fake.answer_alert_typed(&mut app, asked, (0, false), Some("expected u32"));
    assert_eq!(note(&app).as_deref(), Some("expected u32"));
    // Its question cancelled keeps it as it was.
    let menu = context_at(&mut fake, &mut app, window, over);
    let edit = item(&menu, "Edit Annotation…").expect("Edit Annotation…");
    fake.send(&mut app, window, WindowEvent::ContextCommand(edit));
    let (asked, ..) = question(&fake);
    fake.answer_alert_typed(&mut app, asked, (1, false), Some("lost"));
    assert_eq!(note(&app).as_deref(), Some("expected u32"));
    let menu = context_at(&mut fake, &mut app, window, over);
    let remove = item(&menu, "Remove Annotation").expect("Remove Annotation");
    fake.send(&mut app, window, WindowEvent::ContextCommand(remove));
    assert_eq!(note(&app), None);
    assert!(spans(&mut fake, &mut app, window).is_empty());
    let menu = context_at(&mut fake, &mut app, window, over);
    assert!(item(&menu, "Annotate…").is_some());
}

#[test]
fn a_new_annotation_whose_question_is_cancelled_or_left_empty_goes() {
    let (mut fake, mut app, window) = started_with(erring());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let at = error_row(&app, window);
    // The word `failed` selected by a double click, then Annotate… of the
    // command, whose question's cancel takes the annotation away.
    let word = cell(8, at);
    fake.send(&mut app, window, click(true, word, Modifiers::NONE, 2));
    fake.send(&mut app, window, click(false, word, Modifiers::NONE, 2));
    assert_eq!(selected_text(&app, window).as_deref(), Some("failed"));
    for (button, text) in [(1, "a note"), (0, "  ")] {
        fake.send_app(&mut app, AppEvent::Command(ANNOTATE.to_owned()));
        let (asked, ..) = question(&fake);
        let shown = spans(&mut fake, &mut app, window);
        assert_eq!(shown.len(), 1, "{shown:?}");
        let id = shown[0].0;
        assert_eq!(shown[0], (id, at, 6, 11));
        fake.answer_alert_typed(&mut app, asked, (button, false), Some(text));
        assert!(spans(&mut fake, &mut app, window).is_empty(), "{button}");
        assert_eq!(app.pane(window).note(id), None);
    }
    // A note edited empty goes too.
    fake.send_app(&mut app, AppEvent::Command(ANNOTATE.to_owned()));
    let (asked, ..) = question(&fake);
    fake.answer_alert_typed(&mut app, asked, (0, false), Some("kept"));
    let [(id, ..)] = spans(&mut fake, &mut app, window)[..] else {
        panic!("one annotation");
    };
    let menu = context_at(&mut fake, &mut app, window, word);
    let edit = item(&menu, "Edit Annotation…").expect("Edit Annotation…");
    fake.send(&mut app, window, WindowEvent::ContextCommand(edit));
    let (asked, ..) = question(&fake);
    fake.answer_alert_typed(&mut app, asked, (0, false), Some(""));
    assert_eq!(app.pane(window).note(id), None);
}

#[test]
fn annotate_is_dimmed_without_a_selection_over_another_and_on_the_alternate_screen() {
    let (mut fake, mut app, window) = started_with(erring());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let at = error_row(&app, window);
    // A right click on a blank cell selects nothing.
    let menu = context_at(&mut fake, &mut app, window, cell(40, at));
    let annotate = item(&menu, "Annotate…").expect("Annotate…");
    assert!(menu.dimmed.contains(&annotate), "{:?}", menu.dimmed);
    // A selection over another annotation takes none: dimmed, and the
    // command run of the Edit menu rings the bell.
    let number = i64::from(at);
    app.pane(window)
        .terminal()
        .unwrap()
        .annotate((14, number), (18, number), "taken")
        .unwrap();
    let (from, to) = (cell(6, at), cell(21, at));
    fake.send(&mut app, window, click(true, from, Modifiers::NONE, 1));
    fake.send(&mut app, window, moved(to, Modifiers::NONE));
    fake.send(&mut app, window, click(false, to, Modifiers::NONE, 1));
    assert_eq!(
        selected_text(&app, window).as_deref(),
        Some("failed: error E")
    );
    let menu = context_at(&mut fake, &mut app, window, cell(8, at));
    assert_eq!(
        selected_text(&app, window).as_deref(),
        Some("failed: error E")
    );
    let annotate = item(&menu, "Annotate…").expect("Annotate…");
    assert!(menu.dimmed.contains(&annotate), "{:?}", menu.dimmed);
    // The Edit menu's item dimmed alike, and the command run of its key
    // rings the bell alone, of no failure's card.
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(!fake.command_enabled(ANNOTATE));
    app.windows.get_mut(&window).unwrap().flash_until = None;
    fake.send_app(&mut app, AppEvent::Command(ANNOTATE.to_owned()));
    assert!(fake.alerts().is_empty());
    assert!(app.windows[&window].flash_until.is_some());
    assert!(app.diagnostics.shown().is_none());
    assert_eq!(spans(&mut fake, &mut app, window).len(), 1);
    // A selection that takes one: the Edit menu's item enabled.
    let word = cell(8, at);
    fake.send(&mut app, window, click(true, word, Modifiers::NONE, 2));
    fake.send(&mut app, window, click(false, word, Modifiers::NONE, 2));
    assert_eq!(selected_text(&app, window).as_deref(), Some("failed"));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(fake.command_enabled(ANNOTATE));
    // The alternate screen's text takes none, as it keeps no rows.
    let (mut fake, mut app, window) = started_with(reader("\\033[?1049h"));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let rows = app.pane(window).grid().rows;
    let ready = (0..rows)
        .find(|&r| row(&app, window, r).contains("ready"))
        .unwrap();
    let menu = context_at(&mut fake, &mut app, window, cell(1, ready));
    assert_eq!(selected_text(&app, window).as_deref(), Some("ready"));
    let annotate = item(&menu, "Annotate…").expect("Annotate…");
    assert!(menu.dimmed.contains(&annotate), "{:?}", menu.dimmed);
    let alerts = fake.alerts().len();
    fake.send_app(&mut app, AppEvent::Command(ANNOTATE.to_owned()));
    assert_eq!(fake.alerts().len(), alerts);
    assert!(spans(&mut fake, &mut app, window).is_empty());
}

#[test]
fn an_annotation_comes_back_with_the_scrollback_kept_at_the_quit() {
    let base = real_directory("annotations-restore");
    let state = base.join("state");
    let mut config = unpadded();
    config.app.restore_windows = RestoreWindows::Always;
    config.app.restore_scrollback = true;
    let program = shell("printf 'build failed: error E0308\\n'; echo ready; exec sleep 30");
    // A run that annotates `error`, kept as it quits.
    let mut fake = Fake::default();
    let mut app = app(config.clone(), program.clone()).with_state(Some(state.clone()));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let at = error_row(&app, window);
    let word = cell(15, at);
    fake.send(&mut app, window, click(true, word, Modifiers::NONE, 2));
    fake.send(&mut app, window, click(false, word, Modifiers::NONE, 2));
    fake.send_app(&mut app, AppEvent::Command(ANNOTATE.to_owned()));
    let (asked, ..) = question(&fake);
    fake.answer_alert_typed(&mut app, asked, (0, false), Some("mismatched types"));
    assert_eq!(spans(&mut fake, &mut app, window).len(), 1);
    app.quit(&mut fake);
    // The next start shows it on its text, of its note.
    let mut fake = Fake::default();
    let mut app = super::app(config, program).with_state(Some(state.clone()));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        screen(app, window)
            .iter()
            .filter(|line| line.contains("ready"))
            .count()
            == 2
    });
    let at = error_row(&app, window);
    let shown = spans(&mut fake, &mut app, window);
    assert_eq!(shown.len(), 1, "{shown:?}");
    let id = shown[0].0;
    assert_eq!(shown[0], (id, at, 14, 18));
    assert_eq!(
        app.pane(window).note(id).as_deref(),
        Some("mismatched types")
    );
    app.quit(&mut fake);
    let _ = std::fs::remove_dir_all(base);
}

/// The dotted lines of the cells of `window`'s last frame.
fn dotted(app: &App, window: WindowId) -> Vec<lokyr_render_core::CellLine> {
    let shown = app.windows[&window].shown.as_ref().unwrap();
    shown
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Cells(batch) => Some(&batch.lines),
            _ => None,
        })
        .flatten()
        .filter(|line| line.style == lokyr_render_core::LineStyle::Dotted)
        .copied()
        .collect()
}

#[test]
fn an_annotation_s_frame_draws_its_dotted_line_and_its_note_over_it() {
    let program = shell("printf 'build failed: error E0308\\n'; echo ready; exec sleep 30");
    let (mut fake, mut app, window) = super::scrollbars::drawn(unpadded(), program);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    let at = error_row(&app, window);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(dotted(&app, window).is_empty());
    let items = |app: &App| app.windows[&window].shown.as_ref().unwrap().items.len();
    let plain = items(&app);
    // `error`, of columns 14 to 18, annotated: a dotted line under its
    // five cells, of the theme's color, under the text.
    let row = i64::from(at);
    let id = app
        .pane(window)
        .terminal()
        .unwrap()
        .annotate((14, row), (18, row), "mismatched types")
        .unwrap();
    fake.send(&mut app, window, WindowEvent::Frame);
    let lines = dotted(&app, window);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(
        (lines[0].column, lines[0].row, lines[0].columns),
        (14, at, 5)
    );
    let shown = app.windows[&window].shown.as_ref().unwrap();
    let batch = shown
        .items
        .iter()
        .find_map(|item| match item {
            Item::Cells(batch) => Some(batch.clone()),
            _ => None,
        })
        .unwrap();
    assert!(lines[0].top + lines[0].thickness <= batch.cell_height);
    // The moves over its text wake the app, and over its text alone.
    let scale = fake.window(window).unwrap().size.scale;
    let point = |column: u16| Point {
        x: (f64::from(batch.x) + (f64::from(column) + 0.5) * f64::from(batch.cell_width)) / scale,
        y: (f64::from(batch.y) + (f64::from(at) + 0.5) * f64::from(batch.cell_height)) / scale,
    };
    let areas = fake.window(window).unwrap().move_areas.clone();
    assert!(
        areas.iter().any(|area| area.contains(point(16))),
        "{areas:?}"
    );
    assert!(
        !areas.iter().any(|area| area.contains(point(20))),
        "{areas:?}"
    );
    // The pointer that rests there shows its note over the frame, which
    // goes as the pointer leaves.
    fake.send(&mut app, window, moved(point(16), Modifiers::NONE));
    assert_eq!(
        app.windows[&window].note_tip.as_ref().map(|tip| tip.id),
        Some(id)
    );
    let (_, due) = app.tooltip_timer.expect("the tooltips' timer");
    if let Some(tip) = &mut app.windows.get_mut(&window).unwrap().note_tip {
        tip.since -= Duration::from_secs(2);
    }
    fake.fire_timers(&mut app, due);
    fake.send(&mut app, window, WindowEvent::Frame);
    let with_note = items(&app);
    assert!(with_note > plain, "{with_note} of {plain}");
    fake.send(&mut app, window, WindowEvent::MouseExited);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(items(&app), plain);
    // Taken away, its line and its areas go.
    app.pane(window).unannotate(id);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(dotted(&app, window).is_empty());
    let areas = &fake.window(window).unwrap().move_areas;
    assert!(
        !areas.iter().any(|area| area.contains(point(16))),
        "{areas:?}"
    );
}
