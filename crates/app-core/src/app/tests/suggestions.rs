//! The line that a plugin suggests at a prompt: drawn after the cursor,
//! shorter in the frame of each key that goes on with it, hidden where the
//! typed line is not one to go on with, taken whole or a word at a time by
//! its keys, which go to the shell with nothing to take, and forgotten or
//! turned off from the menu of its key's caps.

use std::cell::RefCell;
use std::rc::Rc;

use lokyr_kernel::plugins::host::{BroadcastTo, Suggestion};
use lokyr_kernel::plugins::{Cx, Plugin};
use lokyr_kernel::workspace::{Direction, Environment, Side};
use lokyr_render_core::CellGlyph;

use lokyr_platform_core::ContextMenu;

use super::floating::command;
use super::*;

const LINE: &str = "make test --all";

const RIGHT: &str = "\u{f703}";

const OPTION: Modifiers = Modifiers {
    left_alt: true,
    ..Modifiers::NONE
};

/// A plugin that suggests [`LINE`], or what its cell holds, at each prompt
/// whose line changes, and counts the changes that it hears.
pub(super) struct Suggests(pub(super) Rc<RefCell<(Option<Suggestion>, usize)>>);

impl Plugin for Suggests {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        cx.subscribe(&["line-changed"])
    }

    fn on_event(&mut self, cx: &mut Cx<'_>, events: &[plugins::Event]) -> Result<(), Error> {
        for event in events {
            if let plugins::Event::LineChanged { pane, line } = event {
                let mut told = self.0.borrow_mut();
                told.1 += 1;
                if line.is_some() {
                    cx.suggest_line(*pane, told.0.clone())?;
                }
            }
        }
        Ok(())
    }
}

/// The start of a script of a shell of the token `t`: `p` prints a prompt
/// of the text typed at it, which a new size keeps, `m` a mark.
pub(super) const PROMPT: &str = "m() { printf \"\\033]133;$1;lokyr_token=t\\007\"; }; \
     p() { m 'A;redraw=0'; printf '$ '; m B; printf \"$1\"; }; ";

/// A shell whose prompt, of `before` typed, echoes what is typed, then
/// tells the line that it read, its control characters readable.
pub(super) fn echoing(before: &str) -> Program {
    shell(&echoing_script(before))
}

/// The script of the shell of [`echoing`].
pub(super) fn echoing_script(before: &str) -> String {
    format!(
        "stty -icanon echo; {PROMPT} p '{before}'; read -r line; m C; stty -echo; \
         printf '\\ngot:%s.\\n' \"$line\" | cat -v; read -r line"
    )
}

/// The app of `text`, its config, and `program`, which draws its frames,
/// and whose plugin suggests [`LINE`] unless `told` says something else;
/// once its prompt shows, with the focus.
fn suggesting(
    text: &str,
    program: Program,
    told: &Rc<RefCell<(Option<Suggestion>, usize)>>,
) -> (Fake, App, WindowId) {
    let mut config = Config::parse(
        &format!("[plugins.suggestions]\nenabled = false\n{text}"),
        std::path::Path::new("config.toml"),
    )
    .unwrap();
    config.window = unpadded().window;
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let app = App::new(Some(drawing), config, None)
        .with_program(program)
        .with_plugin("lokyr/suggests", Box::new(Suggests(Rc::clone(told))));
    drawn(app)
}

/// `app` started, its window drawn and of the focus, its first pane's shell
/// of the token `t`, once its prompt shows.
pub(super) fn drawn(mut app: App) -> (Fake, App, WindowId) {
    let mut fake = Fake::default();
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    app.windows.get_mut(&window).unwrap().surface = Some(fakes::Surface::default());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let terminal = app.pane(window).terminal();
    terminal.unwrap().set_shell_token(Some("t"));
    run_until(&mut fake, &mut app, |_, app| {
        app.pane(window).shown_line().is_some()
    });
    (fake, app, window)
}

/// What the plugin tells: [`LINE`], of its key's caps.
fn told() -> Rc<RefCell<(Option<Suggestion>, usize)>> {
    Rc::new(RefCell::new((Some(Suggestion::new(LINE)), 0)))
}

/// The line suggested in `window`, as its last frame drew it.
pub(super) fn suggested(app: &App, window: WindowId) -> Option<&str> {
    let shown = app.windows[&window].suggestion.as_ref();
    shown.map(|shown| shown.line.as_str())
}

/// Waits until `window` shows the line `before` typed at its prompt, with
/// nothing after the cursor, as a line that ends holds for a moment, and
/// the suggestion that the plugins tell for it.
#[track_caller]
pub(super) fn until_typed(fake: &mut Fake, app: &mut App, window: WindowId, before: &str) {
    let typed = |_: &Fake, app: &App| {
        let line = app.pane(window).shown_line();
        line.is_some_and(|line| line.before == before && line.after.is_empty())
    };
    run_until_or(fake, app, typed, |app| {
        let line = app.pane(window).shown_line();
        format!(
            "{before:?} rather than {line:?}, of the screen\n{}",
            screen(app, window).join("\n").trim_end()
        )
    });
    settled(fake, app, window);
}

/// The text before the cursor of `window`'s prompt, as its last frame
/// shows it.
fn line_of(app: &App, window: WindowId) -> Option<&str> {
    let line = app.pane(window).shown_line();
    line.map(|line| line.before.as_str())
}

/// Runs the app until `window` asks for no frame.
fn settled(fake: &mut Fake, app: &mut App, window: WindowId) {
    run_until(fake, app, |fake, _| {
        !fake.window(window).unwrap().frame_requested
    });
}

/// Presses and releases the key at `code`, of `plain` and `mods`.
pub(super) fn tap(
    fake: &mut Fake,
    app: &mut App,
    window: WindowId,
    (code, plain, mods): (KeyCode, &str, Modifiers),
) {
    fake.send(app, window, key_event(code, plain, mods, true));
    fake.send(app, window, key_event(code, plain, mods, false));
}

/// The glyphs of the grid's text that `window`'s last frame drew from
/// `column` on of its first row, in their columns' order, and their cells'
/// width and height.
fn glyphs_from(app: &App, window: WindowId, column: u16) -> (Vec<CellGlyph>, (u32, u32)) {
    let surface = app.windows[&window].surface.as_ref().unwrap();
    let list = surface.last.lock().unwrap().clone().expect("a frame");
    let batch = list
        .items
        .into_iter()
        .find_map(|item| match item {
            Item::Cells(cells) if !cells.glyphs.is_empty() => Some(cells),
            _ => None,
        })
        .expect("the grid's cells");
    let mut glyphs: Vec<CellGlyph> = batch
        .glyphs
        .iter()
        .filter(|glyph| glyph.row == 0 && glyph.column >= column)
        .copied()
        .collect();
    glyphs.sort_by_key(|glyph| glyph.column);
    (glyphs, (batch.cell_width, batch.cell_height))
}

/// The middle of the caps of the key that takes `window`'s suggestion, in
/// points.
fn caps_middle(fake: &Fake, app: &App, window: WindowId) -> Point {
    let scale = fake.window(window).unwrap().size.scale;
    let shown = app.windows[&window].suggestion.as_ref().expect("one shown");
    let caps = shown.caps.expect("the key's caps");
    Point {
        x: (f64::from(caps.x) + f64::from(caps.width) / 2.0) / scale,
        y: (f64::from(caps.y) + f64::from(caps.height) / 2.0) / scale,
    }
}

/// What the program of [`echoing`] read, once the user sends the line.
pub(super) fn read(fake: &mut Fake, app: &mut App, window: WindowId) -> String {
    fake.send(app, window, typed(KeyCode::Enter, "\r", false));
    run_until(fake, app, |_, app| shows(app, window, "got:"));
    screen(app, window)
        .iter()
        .find_map(|row| row.trim_end().strip_prefix("got:"))
        .and_then(|line| line.strip_suffix('.'))
        .expect("the line that the program read")
        .to_owned()
}

#[test]
fn a_suggestion_shows_faint_after_the_cursor_goes_on_with_each_key_and_right_takes_it() {
    let told = told();
    let (mut fake, mut app, window) = suggesting("", echoing(""), &told);
    // Of nothing typed, none.
    settled(&mut fake, &mut app, window);
    assert_eq!(suggested(&app, window), None);
    tap(
        &mut fake,
        &mut app,
        window,
        (KeyCode::KeyM, "m", Modifiers::NONE),
    );
    until_typed(&mut fake, &mut app, window, "m");
    assert_eq!(suggested(&app, window), Some(LINE));
    // What the typed text lacks of it, after the cursor, each glyph of its
    // character's cell, of one color, not that of what is typed; the
    // cursor's block holds the first.
    let (glyphs, (width, height)) = glyphs_from(&app, window, 3);
    let columns: Vec<u16> = LINE
        .bytes()
        .zip(2..)
        .skip(1)
        .filter_map(|(byte, column)| (byte != b' ').then_some(column))
        .collect();
    assert_eq!(
        glyphs.iter().map(|glyph| glyph.column).collect::<Vec<_>>(),
        columns
    );
    let (typed_glyphs, _) = glyphs_from(&app, window, 2);
    let faint = glyphs[1].color;
    assert!(glyphs[1..].iter().all(|glyph| glyph.color == faint));
    assert_ne!(typed_glyphs[0].color, faint);
    // The key's caps a cell after it, over which the pointer is an arrow.
    let shown = app.windows[&window].suggestion.clone().unwrap();
    let end = 2 + LINE.len() as u32;
    let caps = shown.caps.expect("the key's caps");
    assert_eq!(caps.x as u32, (end + 1) * width);
    assert_eq!((shown.area.x, shown.area.y), (3 * width as i32, 0));
    assert_eq!(shown.area.height, height);
    assert_eq!(
        shown.area.width,
        caps.x as u32 + caps.width - 3 * width,
        "to the end of its caps"
    );
    let middle = caps_middle(&fake, &app, window);
    let areas = &fake.window(window).unwrap().pointer_areas;
    let over = areas.iter().find(|area| {
        let (right, bottom) = (
            area.origin.x + area.size.width,
            area.origin.y + area.size.height,
        );
        (area.origin.x..right).contains(&middle.x) && (area.origin.y..bottom).contains(&middle.y)
    });
    assert_eq!(over.map(|area| area.shape), Some(PointerShape::Arrow));
    // None of it is the terminal's, nor a copy's.
    assert_eq!(row(&app, window, 0), "$ m");
    // Each key that goes on with it shortens it in the frame that shows the
    // key, before the plugin tells anything of it.
    for (key, typed, column) in [("a", "ma", 4), ("k", "mak", 5)] {
        app.pane(window).text(key);
        run_until(&mut fake, &mut app, |_, app| {
            line_of(app, window) == Some(typed)
        });
        let (glyphs, _) = glyphs_from(&app, window, column);
        assert_eq!(glyphs.len(), LINE.len() - 2 - typed.len(), "{typed}");
    }
    settled(&mut fake, &mut app, window);
    assert_eq!(suggested(&app, window), Some(LINE));
    // Right takes the rest, typed for the user, and nothing shows then.
    let right = (KeyCode::ArrowRight, RIGHT, Modifiers::NONE);
    tap(&mut fake, &mut app, window, right);
    until_typed(&mut fake, &mut app, window, LINE);
    assert_eq!(suggested(&app, window), None);
    // With nothing to take, it goes to the shell.
    tap(&mut fake, &mut app, window, right);
    assert_eq!(read(&mut fake, &mut app, window), format!("{LINE}^[[C"));
}

#[test]
fn option_and_right_take_a_suggestion_a_word_at_a_time() {
    let told = told();
    let (mut fake, mut app, window) = suggesting("", echoing(""), &told);
    app.pane(window).text("ma");
    until_typed(&mut fake, &mut app, window, "ma");
    let word = (KeyCode::ArrowRight, RIGHT, OPTION);
    tap(&mut fake, &mut app, window, word);
    until_typed(&mut fake, &mut app, window, "make");
    tap(&mut fake, &mut app, window, word);
    until_typed(&mut fake, &mut app, window, "make test");
    assert_eq!(suggested(&app, window), Some(LINE));
    // Two at once, before the prompt shows the first: each its own word.
    told.borrow_mut().0 = Some(Suggestion::new("make test and check it"));
    app.pane(window).text(" ");
    until_typed(&mut fake, &mut app, window, "make test ");
    tap(&mut fake, &mut app, window, word);
    tap(&mut fake, &mut app, window, word);
    assert_eq!(read(&mut fake, &mut app, window), "make test and check");
}

#[test]
fn a_key_held_since_before_a_suggestion_takes_nothing_of_it() {
    let told = told();
    told.borrow_mut().0 = None;
    let (mut fake, mut app, window) = suggesting("", echoing("make"), &told);
    let right = key_event(KeyCode::ArrowRight, RIGHT, Modifiers::NONE, true);
    // With none, its press and its repeats are the shell's.
    fake.send(&mut app, window, right.clone());
    fake.send(&mut app, window, repeated(right.clone()));
    // The keys echo nothing that a line shows but their own text: a
    // suggestion that goes on from it comes under the held key.
    run_until(&mut fake, &mut app, |_, app| {
        line_of(app, window) == Some("make^[[C^[[C")
    });
    told.borrow_mut().0 = Some(Suggestion::new("make^[[C^[[C test"));
    app.pane(window).text(" ");
    until_typed(&mut fake, &mut app, window, "make^[[C^[[C ");
    assert!(suggested(&app, window).is_some());
    for _ in 0..3 {
        fake.send(&mut app, window, repeated(right.clone()));
    }
    let released = key_event(KeyCode::ArrowRight, RIGHT, Modifiers::NONE, false);
    fake.send(&mut app, window, released);
    // Neither taken nor typed; pressed again, it takes it.
    assert!(suggested(&app, window).is_some());
    assert_eq!(app.windows[&window].ahead, None);
    tap(
        &mut fake,
        &mut app,
        window,
        (KeyCode::ArrowRight, RIGHT, Modifiers::NONE),
    );
    assert_eq!(read(&mut fake, &mut app, window), "^[[C^[[C test");
}

/// A window of a shell as [`echoing`]'s, at its second prompt, of `ma`
/// typed, which notes `escape` of itself before it; `text` its config.
fn noting(text: &str, escape: &str) -> (Fake, App, WindowId) {
    // Its first prompt shows before it has its token, whose note counts.
    let note = format!("stty -echo; p; read -r line; stty echo; m 'E;pid=1;shell=zsh{escape}'");
    let script = echoing_script("ma").replace("p 'ma'", &format!("{note}; p 'ma'"));
    let (mut fake, mut app, window) = suggesting(text, shell(&script), &told());
    app.pane(window).text("\n");
    until_typed(&mut fake, &mut app, window, "ma");
    assert_eq!(suggested(&app, window), Some(LINE));
    (fake, app, window)
}

/// The key that hides a suggestion.
pub(super) const ESCAPE: (KeyCode, &str, Modifiers) = (KeyCode::Escape, "\u{1b}", Modifiers::NONE);

#[test]
fn escape_hides_a_suggestion_until_the_line_changes() {
    let (mut fake, mut app, window) = noting("", ";idle_escape=1");
    // Held down, it hides it and goes on to no shell.
    let (code, text, mods) = ESCAPE;
    let press = key_event(code, text, mods, true);
    fake.send(&mut app, window, press.clone());
    for _ in 0..3 {
        settled(&mut fake, &mut app, window);
        assert_eq!(suggested(&app, window), None);
        fake.send(&mut app, window, repeated(press.clone()));
    }
    fake.send(&mut app, window, key_event(code, text, mods, false));
    assert_eq!(line_of(&app, window), Some("ma"));
    // The line another, it is back; and it hides after a key that the
    // prompt does not show yet, as it comes.
    app.pane(window).text("k");
    until_typed(&mut fake, &mut app, window, "mak");
    assert_eq!(suggested(&app, window), Some(LINE));
    let key = (KeyCode::KeyE, "e", Modifiers::NONE);
    tap(&mut fake, &mut app, window, key);
    tap(&mut fake, &mut app, window, ESCAPE);
    until_typed(&mut fake, &mut app, window, "make");
    assert_eq!(suggested(&app, window), None);
    // With none that shows, its keys are the shell's, Escape as well.
    let right = (KeyCode::ArrowRight, RIGHT, Modifiers::NONE);
    tap(&mut fake, &mut app, window, right);
    tap(&mut fake, &mut app, window, ESCAPE);
    assert_eq!(read(&mut fake, &mut app, window), "ke^[[C^[");
}

#[test]
fn escape_is_the_shell_s_where_it_does_something_there() {
    let text = "[keys]\n\"ctrl+g\" = \"pane.hide-suggestion\"\n";
    let (mut fake, mut app, window) = noting(text, "");
    // Another key hides it there.
    let control = Modifiers {
        control: true,
        ..Modifiers::NONE
    };
    let own = (KeyCode::KeyG, "g", control);
    tap(&mut fake, &mut app, window, own);
    settled(&mut fake, &mut app, window);
    assert_eq!(suggested(&app, window), None);
    app.pane(window).text("k");
    until_typed(&mut fake, &mut app, window, "mak");
    assert_eq!(suggested(&app, window), Some(LINE));
    tap(&mut fake, &mut app, window, ESCAPE);
    assert_eq!(read(&mut fake, &mut app, window), "k^[");
}

#[test]
fn a_suggestion_is_taken_after_what_is_typed_and_does_not_show_yet() {
    let told = told();
    // A shell that shows nothing of what is typed, as one far away.
    let program = shell(&format!(
        "stty -icanon -echo; {PROMPT} p 'ma'; for n in 1 2 3 4 5; do read -r line; \
         m C; printf '\\ngot:%s.\\n' \"$line\" | cat -v; p 'ma'; done; read -r line"
    ));
    let (mut fake, mut app, window) = suggesting("", program, &told);
    until_typed(&mut fake, &mut app, window, "ma");
    let right = (KeyCode::ArrowRight, RIGHT, Modifiers::NONE);
    let key = |code, text| (code, text, Modifiers::NONE);
    // The time of the last key, as if it were now however slow the
    // machine is, or long gone.
    let at = |app: &mut App, at: Instant| {
        let ahead = app.windows.get_mut(&window).unwrap().ahead.as_mut();
        ahead.expect("what is typed and not shown").at = at;
    };
    let later = Instant::now() + Duration::from_secs(3600);
    // `k` typed, then what comes after it alone.
    tap(&mut fake, &mut app, window, key(KeyCode::KeyK, "k"));
    at(&mut app, later);
    tap(&mut fake, &mut app, window, right);
    at(&mut app, later);
    let next = |fake: &mut Fake, app: &mut App, got: &str| {
        tap(fake, app, window, (KeyCode::Enter, "\r", Modifiers::NONE));
        run_until(fake, app, |_, app| shows(app, window, got));
        until_typed(fake, app, window, "ma");
        assert_eq!(app.windows[&window].ahead, None, "after {got}");
        assert_eq!(suggested(app, window), Some(LINE), "after {got}");
    };
    next(&mut fake, &mut app, "got:ke test --all.");
    // Right after a paste, whose text the line does not show yet, the
    // shell's, and so after the key typed next.
    let cmd = Modifiers {
        super_key: true,
        ..Modifiers::NONE
    };
    fake.set_clipboard_text("k");
    tap(&mut fake, &mut app, window, (KeyCode::KeyV, "v", cmd));
    assert!(app.pane(window).sent_unseen().is_some());
    app.pane(window).note_sent(later);
    tap(&mut fake, &mut app, window, right);
    next(&mut fake, &mut app, "got:k^[[C.");
    assert_eq!(app.pane(window).sent_unseen(), None);
    tap(&mut fake, &mut app, window, (KeyCode::KeyV, "v", cmd));
    app.pane(window).note_sent(later);
    tap(&mut fake, &mut app, window, key(KeyCode::KeyE, "e"));
    at(&mut app, later);
    tap(&mut fake, &mut app, window, right);
    next(&mut fake, &mut app, "got:ke^[[C.");
    // After a key that the shell alone knows, the shell's.
    tap(
        &mut fake,
        &mut app,
        window,
        key(KeyCode::ArrowLeft, "\u{f702}"),
    );
    at(&mut app, later);
    tap(&mut fake, &mut app, window, right);
    next(&mut fake, &mut app, "got:^[[D^[[C.");
    // Typed long ago and shown never, as a key that the shell takes for
    // itself: of what shows.
    tap(&mut fake, &mut app, window, key(KeyCode::KeyX, "x"));
    at(&mut app, Instant::now() - Duration::from_secs(2));
    tap(&mut fake, &mut app, window, right);
    next(&mut fake, &mut app, "got:xke test --all.");
}

#[test]
fn a_text_that_a_key_sends_and_that_draws_nothing_leaves_the_suggestion_to_take() {
    let told = told();
    // A shell that rings for a key and draws nothing of it, then one that
    // does nothing at all, and the prompt again.
    let program = shell(&format!(
        "stty -icanon -echo; {PROMPT} p 'ma'; read -r line; printf '\\007'; \
         read -r line; read -r line; m C; \
         printf '\\ngot:%s.\\n' \"$line\" | cat -v; p 'ma'; read -r line"
    ));
    let keys = "[keys]\n\"ctrl+g\" = { command = \"pane.send-text\", args = { text = \"\\n\" } }\n";
    let (mut fake, mut app, window) = suggesting(keys, program, &told);
    until_typed(&mut fake, &mut app, window, "ma");
    let control = Modifiers {
        control: true,
        ..Modifiers::NONE
    };
    let sends = (KeyCode::KeyG, "g", control);
    // The bell alone, which no row shows.
    tap(&mut fake, &mut app, window, sends);
    run_until(&mut fake, &mut app, |_, app| {
        app.pane(window).sent_unseen().is_none()
    });
    assert_eq!(line_of(&app, window), Some("ma"));
    // No output, however long ago it went.
    tap(&mut fake, &mut app, window, sends);
    let ago = Instant::now() - Duration::from_secs(2);
    app.pane(window).note_sent(ago);
    settled(&mut fake, &mut app, window);
    assert_eq!(app.pane(window).sent_unseen(), Some(ago));
    assert_eq!(suggested(&app, window), Some(LINE));
    let right = (KeyCode::ArrowRight, RIGHT, Modifiers::NONE);
    tap(&mut fake, &mut app, window, right);
    tap(
        &mut fake,
        &mut app,
        window,
        (KeyCode::Enter, "\r", Modifiers::NONE),
    );
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "got:ke test --all.")
    });
}

#[test]
fn a_suggestion_hides_where_the_typed_line_is_not_one_to_go_on_with() {
    let told = told();
    let lines = "\\r\\n".repeat(100);
    let program = shell(&format!(
        "printf '{lines}'; stty -icanon -echo; {PROMPT} p 'ma'; read -r line; \
         printf '\\033[D'; read -r line; printf '\\033[C'; read -r line; \
         printf 'x'; read -r line; printf '\\010 \\010'; read -r line; \
         stty echo icanon -echo; printf '\\007'; read -r line"
    ));
    let (mut fake, mut app, window) = suggesting("", program, &told);
    until_typed(&mut fake, &mut app, window, "ma");
    assert_eq!(suggested(&app, window), Some(LINE));
    let step = |fake: &mut Fake, app: &mut App, before: &str| {
        app.pane(window).text("\n");
        until_typed(fake, app, window, before);
    };
    // The cursor before the line's last character, then after it again.
    app.pane(window).text("\n");
    run_until(&mut fake, &mut app, |_, app| {
        line_of(app, window) == Some("m")
    });
    settled(&mut fake, &mut app, window);
    assert_eq!(suggested(&app, window), None);
    step(&mut fake, &mut app, "ma");
    assert_eq!(suggested(&app, window), Some(LINE));
    // A text that it does not go on from.
    step(&mut fake, &mut app, "max");
    assert_eq!(suggested(&app, window), None);
    step(&mut fake, &mut app, "ma");
    assert_eq!(suggested(&app, window), Some(LINE));
    // While an input method composes.
    let composing = |text: &str| {
        WindowEvent::Ime(Ime::Preedit {
            text: text.to_owned(),
            selection: 0..0,
        })
    };
    fake.send(&mut app, window, composing("に"));
    settled(&mut fake, &mut app, window);
    assert_eq!(suggested(&app, window), None);
    fake.send(&mut app, window, composing(""));
    settled(&mut fake, &mut app, window);
    assert_eq!(suggested(&app, window), Some(LINE));
    // In a pane of no input, and in the copy mode.
    for toggle in ["pane.toggle-read-only", "copy-mode.toggle"] {
        command(&mut fake, &mut app, toggle);
        run_until(&mut fake, &mut app, |_, app| {
            suggested(app, window).is_none()
        });
        settled(&mut fake, &mut app, window);
        assert_eq!(suggested(&app, window), None, "{toggle}");
        command(&mut fake, &mut app, toggle);
        run_until(&mut fake, &mut app, |_, app| {
            suggested(app, window).is_some()
        });
    }
    // Scrolled back, a row or a share of one.
    for rows in [1.0, 0.25] {
        app.pane(window).scroll_by(rows);
        fake.send(&mut app, window, WindowEvent::Frame);
        assert_eq!(suggested(&app, window), None, "{rows}");
        app.pane(window).scroll_by(-rows);
        fake.send(&mut app, window, WindowEvent::Frame);
        assert_eq!(suggested(&app, window), Some(LINE), "{rows}");
    }
    // The input hidden, as at a password.
    app.pane(window).text("\n");
    run_until(&mut fake, &mut app, |_, app| {
        app.pane(window).hides_input() && suggested(app, window).is_none()
    });
}

#[test]
fn a_shell_that_suggests_lines_of_its_own_shows_none_of_a_plugin_s() {
    let told = told();
    let program = shell(&format!(
        "stty -icanon -echo; {PROMPT} p; read -r line; m 'E;pid=1;shell=fish'; p 'ma'; read -r line; \
         m 'E;pid=1;shell=zsh'; m 'D;0'; printf '\\r\\n'; p 'make'; read -r line"
    ));
    let (mut fake, mut app, window) = suggesting("", program, &told);
    app.pane(window).text("\n");
    until_typed(&mut fake, &mut app, window, "ma");
    assert!(app.pane(window).shell_suggests());
    assert!(told.borrow().1 > 0);
    assert_eq!(suggested(&app, window), None);
    app.pane(window).text("\n");
    until_typed(&mut fake, &mut app, window, "make");
    assert_eq!(suggested(&app, window), Some(LINE));
}

#[test]
fn the_user_s_own_key_takes_a_suggestion_and_goes_to_the_shell_with_none() {
    let told = told();
    let text = "[keys]\n\"ctrl+f\" = \"pane.take-suggestion\"\n";
    let (mut fake, mut app, window) = suggesting(text, echoing("ma"), &told);
    until_typed(&mut fake, &mut app, window, "ma");
    let control = Modifiers {
        control: true,
        ..Modifiers::NONE
    };
    let own = (KeyCode::KeyF, "f", control);
    tap(&mut fake, &mut app, window, own);
    until_typed(&mut fake, &mut app, window, LINE);
    tap(&mut fake, &mut app, window, own);
    assert_eq!(
        read(&mut fake, &mut app, window),
        format!("{}^F", &LINE[2..])
    );
}

#[test]
fn a_taken_suggestion_goes_to_every_pane_of_the_broadcast() {
    let told = told();
    let (mut fake, mut app, window) = suggesting("", echoing("ma"), &told);
    until_typed(&mut fake, &mut app, window, "ma");
    let first = app.focused(window).unwrap();
    let grid = app.pane(window).grid();
    let pane = app.spawn_pane(
        &fake,
        &shell("stty -icanon echo; printf 'here '; read -r line"),
        &Environment::default(),
        grid,
        &lokyr_vt_core::terminal::Colors::default(),
    );
    let other = app
        .workspace
        .split(first, Direction::Horizontal, pane, Side::Second)
        .unwrap();
    let text = |app: &App| {
        let pane = app.workspace.pane(other).unwrap();
        let drawn = pane.snapshot().rows() > 0;
        if drawn {
            row_of(pane, 0)
        } else {
            String::new()
        }
    };
    run_until(&mut fake, &mut app, |_, app| text(app) == "here");
    let shown = app.windows[&window].window;
    assert!(app.workspace.set_broadcast(shown, BroadcastTo::Tab));
    let right = (KeyCode::ArrowRight, RIGHT, Modifiers::NONE);
    tap(&mut fake, &mut app, window, right);
    until_typed(&mut fake, &mut app, window, LINE);
    run_until(&mut fake, &mut app, |_, app| {
        text(app) == format!("here {}", &LINE[2..])
    });
}

#[test]
fn a_client_of_accessibility_reads_the_line_suggested_and_its_key() {
    let told = told();
    let (mut fake, mut app, window) = suggesting("", echoing(""), &told);
    assert!(fake.ask_accessibility(&mut app, window));
    // The label of the suggestion's node of the last tree given.
    let label = |fake: &Fake| {
        let trees = &fake.window(window).unwrap().accessibility;
        let nodes = &trees.last().unwrap().nodes;
        let mut nodes = nodes.iter().map(|(_, node)| node);
        let node = nodes.find(|node| node.role() == accesskit::Role::Status)?;
        assert_eq!(node.live(), Some(accesskit::Live::Polite));
        node.label().map(str::to_owned)
    };
    assert_eq!(label(&fake), None);
    app.pane(window).text("ma");
    let reads = |line: &str| Some(format!("Suggestion: {line}. Press → to accept it."));
    run_until(&mut fake, &mut app, |fake, _| label(fake) == reads(LINE));
    // Another line, then none.
    told.borrow_mut().0 = Some(Suggestion::new("make it"));
    app.pane(window).text("k");
    run_until(&mut fake, &mut app, |fake, _| {
        label(fake) == reads("make it")
    });
    app.pane(window).text("x");
    run_until(&mut fake, &mut app, |fake, _| label(fake).is_none());
}

#[test]
fn a_file_rests_the_shells_own_suggestions_while_the_plugin_s_take_their_place() {
    let base = real_directory("suggestions-rest");
    let (state, file) = (base.join("state"), base.join("config.toml"));
    // Left by a run before, of a config that no longer asks it.
    let rest = state.join(super::super::suggestions::REST);
    std::fs::create_dir_all(&state).unwrap();
    std::fs::write(&rest, "").unwrap();
    std::fs::write(&file, "").unwrap();
    let mut app = App::new(None, Config::default(), Some(file.clone()))
        .with_program(shell("read -r line"))
        .with_state(Some(state));
    assert_eq!(
        app.environment.shell_suggestions.as_deref(),
        Some(rest.as_path())
    );
    let mut fake = Fake::default();
    fake.start(&mut app);
    assert!(!rest.exists());
    let on = "[plugins.suggestions]\nreplace-zsh-autosuggestions = true\n";
    for (text, rests) in [
        (on.to_owned(), true),
        // The plugin off, the shells suggest again.
        (format!("{on}enabled = false\n"), false),
        (on.to_owned(), true),
        (String::new(), false),
    ] {
        std::fs::write(&file, &text).unwrap();
        app.reload(&mut fake);
        run_until(&mut fake, &mut app, |_, _| rest.exists() == rests);
    }
    drop(app);
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn a_click_on_the_key_opens_the_suggestion_s_menu_which_takes_forgets_and_turns_off() {
    let base = real_directory("suggestions");
    let (state, file) = (base.join("state"), base.join("config.toml"));
    std::fs::write(&file, "").unwrap();
    // Two commands that ran, then a prompt that echoes what is typed.
    let program = shell(&format!(
        "stty -icanon -echo; {PROMPT} p; read -r line; for run in 'make test' 'make tent'; do \
         p \"$run\"; printf '\\r\\n'; m C; m 'D;0'; p; read -r line; done; \
         stty echo; echo ready; p; read -r line"
    ));
    let mut config = Config::default();
    config.window = unpadded().window;
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let app = App::new(Some(drawing), config, Some(file.clone()))
        .with_program(program)
        .with_state(Some(state));
    let (mut fake, mut app, window) = drawn(app);
    for _ in 0..3 {
        app.pane(window).text("\n");
    }
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    until_typed(&mut fake, &mut app, window, "");
    // The last that ran of those that start so, of Lokyr's own plugin.
    app.pane(window).text("ma");
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| suggested(app, window) == Some("make tent"),
        |app| {
            let pane = app.pane(window);
            format!(
                "{:?} of {:?}, hides {}, at {:?}, rows {:?}",
                app.windows[&window].suggestion,
                pane.shown_line(),
                pane.hides_input(),
                app.plugins.suggestion(pane.id().into(), "ma"),
                (0..6).map(|row| row_of(pane, row)).collect::<Vec<_>>(),
            )
        },
    );
    let menu = |fake: &mut Fake, app: &mut App, button: MouseButton| {
        let at = caps_middle(fake, app, window);
        let menus = fake.context_menus().len();
        fake.send(app, window, press(button, true, at, Modifiers::NONE));
        fake.send(app, window, press(button, false, at, Modifiers::NONE));
        assert_eq!(fake.context_menus().len(), menus + 1);
        fake.context_menus().last().unwrap().2.clone()
    };
    let choose = |fake: &mut Fake, app: &mut App, menu: &ContextMenu, title: &str| {
        let command = commands_of(&menu.items)
            .find_map(|(shown, command)| (shown == title).then(|| command.clone()))
            .unwrap_or_else(|| panic!("{title}: {:?}", menu.items));
        fake.send(app, window, WindowEvent::ContextCommand(command));
        fake.send(app, window, WindowEvent::ContextMenuClosed);
    };
    let shown = menu(&mut fake, &mut app, MouseButton::Left);
    let titles: Vec<&str> = commands_of(&shown.items)
        .map(|(title, _)| title.as_str())
        .collect();
    assert_eq!(
        titles,
        [
            "Accept Suggestion",
            "Accept Next Word of Suggestion",
            "Hide Suggestion",
            "Forget This Command",
            "Clear Command History…",
            "Turn Off Suggestions"
        ]
    );
    // Closed with nothing chosen, nothing goes.
    fake.send(&mut app, window, WindowEvent::ContextMenuClosed);
    assert_eq!(suggested(&app, window), Some("make tent"));
    // Hidden, it is back as the line goes on.
    choose(&mut fake, &mut app, &shown, "Hide Suggestion");
    settled(&mut fake, &mut app, window);
    assert_eq!(suggested(&app, window), None);
    app.pane(window).text("k");
    until_typed(&mut fake, &mut app, window, "mak");
    assert_eq!(suggested(&app, window), Some("make tent"));
    // Forgotten, the next best takes its place.
    let shown = menu(&mut fake, &mut app, MouseButton::Right);
    choose(&mut fake, &mut app, &shown, "Forget This Command");
    run_until(&mut fake, &mut app, |_, app| {
        suggested(app, window) == Some("make test")
    });
    // Its next word taken from the menu, as its key takes it.
    let shown = menu(&mut fake, &mut app, MouseButton::Left);
    let word = "Accept Next Word of Suggestion";
    choose(&mut fake, &mut app, &shown, word);
    until_typed(&mut fake, &mut app, window, "make");
    assert_eq!(suggested(&app, window), Some("make test"));
    // Turned off, in the config's file too, nothing more is suggested.
    let shown = menu(&mut fake, &mut app, MouseButton::Left);
    choose(&mut fake, &mut app, &shown, "Turn Off Suggestions");
    let written = std::fs::read_to_string(&file).unwrap();
    assert_eq!(written, "[plugins.suggestions]\nenabled = false\n");
    run_until(&mut fake, &mut app, |_, app| {
        suggested(app, window).is_none()
    });
    drop(app);
    std::fs::remove_dir_all(base).unwrap();
}
