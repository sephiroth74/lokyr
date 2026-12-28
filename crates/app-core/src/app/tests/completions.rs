//! What completes the word at a prompt: found off the main thread, which
//! wakes for it, in the folder of the pane's shell; shown in the popup of
//! the plugin of the completions, whose keys go to the program elsewhere;
//! and typed at the prompt, after what the line already has of it.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use lokyr_kernel::commands::{Category, Command};
use lokyr_kernel::plugins::host::{AskShell, BroadcastTo, Completion, CompletionKind, Suggestion};
use lokyr_kernel::plugins::ui::{PanelId, ViewId};
use lokyr_kernel::plugins::view::Key as NodeKey;
use lokyr_kernel::plugins::view::Kind as Node;
use lokyr_kernel::plugins::{Cx, Plugin};
use lokyr_kernel::workspace::{Direction, Environment, Side};

use super::floating::command;
use super::suggestions::{
    ESCAPE, PROMPT, Suggests, drawn, echoing, echoing_script, read, suggested, tap, until_typed,
};
use super::*;

/// A plugin whose command asks for what completes the word at the focused
/// pane's prompt, and that keeps what it hears of it.
struct Completes(Rc<RefCell<Vec<plugins::Event>>>);

impl Plugin for Completes {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        cx.register_command(Command {
            name: "completes.ask".to_owned(),
            title: "Ask".to_owned(),
            category: Category::Edit,
            capabilities: Vec::new(),
            params: Vec::new(),
            when: None,
        })
    }

    fn on_command(&mut self, cx: &mut Cx<'_>, _: &str, _: Args) -> Result<(), Error> {
        let pane = cx.focused_pane().unwrap();
        cx.completions(pane, 10, AskShell::Never).map(drop)
    }

    fn on_event(&mut self, _: &mut Cx<'_>, events: &[plugins::Event]) -> Result<(), Error> {
        self.0.borrow_mut().extend(events.iter().cloned());
        Ok(())
    }
}

#[test]
fn what_completes_a_word_is_found_in_the_folder_of_the_pane_s_shell() {
    let base = real_directory("completions");
    std::fs::create_dir_all(base.join("my folder")).unwrap();
    std::fs::write(base.join("my file"), "").unwrap();
    let heard = Rc::new(RefCell::new(Vec::new()));
    let script = format!(
        "cd '{}'; stty -icanon -echo; m() {{ printf \"\\033]133;$1;lokyr_token=t\\007\"; }}; \
         m A; printf '$ '; m B; printf 'cat \"my f'; read line",
        base.display()
    );
    let mut fake = Fake::default();
    let mut app = app(without_suggestions(), shell(&script))
        .with_plugin("lokyr/completes", Box::new(Completes(Rc::clone(&heard))));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let terminal = app.pane(window).terminal();
    terminal.unwrap().set_shell_token(Some("t"));
    run_until(&mut fake, &mut app, |_, app| {
        let line = app.pane(window).typed_line();
        line.is_some_and(|line| line.before == "cat \"my f")
    });
    command(&mut fake, &mut app, "completes.ask");
    run_until(&mut fake, &mut app, |_, _| !heard.borrow().is_empty());
    let heard = heard.borrow();
    let [
        plugins::Event::Completions {
            line,
            command,
            completions,
            complete,
            ..
        },
    ] = &heard[..]
    else {
        panic!("one answer: {heard:?}");
    };
    assert_eq!(
        (line.as_str(), *command, *complete),
        ("cat \"my f", false, true)
    );
    let of = |kind, name: &str, insert: &str| Completion {
        kind,
        name: name.to_owned(),
        erase: 0,
        insert: insert.to_owned(),
        goes_on: kind == CompletionKind::Folder,
        description: None,
    };
    assert_eq!(
        *completions,
        [
            of(CompletionKind::File, "my file", "ile\""),
            of(CompletionKind::Folder, "my folder", "older/"),
        ]
    );
    drop(app);
    std::fs::remove_dir_all(base).unwrap();
}

/// The keys of the popup: their code and their text.
const RETURN: (KeyCode, &str, Modifiers) = (KeyCode::Enter, "\r", Modifiers::NONE);
const DOWN: (KeyCode, &str, Modifiers) = (KeyCode::ArrowDown, "\u{f701}", Modifiers::NONE);
const TAB: (KeyCode, &str, Modifiers) = (KeyCode::Tab, "\t", Modifiers::NONE);
const CTRL_SPACE: (KeyCode, &str, Modifiers) = (KeyCode::Space, " ", CTRL);

/// The app of the built-in plugins, but the suggestions, of the
/// completions' keys `config`, whose shell is `program`, drawn, once its
/// prompt shows.
fn completing(config: &str, program: Program) -> (Fake, App, WindowId) {
    drawn(completes(config, program))
}

/// The app of [`completing`], not started yet.
fn completes(config: &str, program: Program) -> App {
    let text = format!("[plugins.suggestions]\nenabled = false\n[plugins.completions]\n{config}");
    let mut config = Config::parse(&text, std::path::Path::new("config.toml")).unwrap();
    config.window = unpadded().window;
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    App::new(Some(drawing), config, None).with_program(program)
}

/// The panel `id` of the completions' plugin in `window`, if it shows.
fn panel<'a>(app: &'a App, window: WindowId, id: &str) -> Option<&'a crate::app::chrome::SlotView> {
    app.windows[&window].chrome.iter().find(|view| {
        view.plugin == "lokyr/completions" && view.view == ViewId::Panel(PanelId::from(id))
    })
}

/// The items of `window`'s popup, a `>` before the selected one; none of a
/// popup that does not show.
fn items(app: &App, window: WindowId) -> Option<Vec<String>> {
    let popup = panel(app, window, "popup")?;
    popup.frame?;
    let key = NodeKey::from("list");
    let tree = &popup.surface.tree;
    let Some(Node::List(list)) = tree.by_key(&key).and_then(|node| tree.kind(node)) else {
        return None;
    };
    let selected = popup.surface.lists.state(&key)?.selected();
    let marked = |(at, text): (usize, &String)| {
        let mark = if selected == Some(at) { "> " } else { "" };
        format!("{mark}{text}")
    };
    Some(
        list.items
            .iter()
            // Past its icon, its description after it.
            .map(|item| &item.texts[usize::from(!item.heading)])
            .enumerate()
            .map(marked)
            .collect(),
    )
}

/// Waits until `window`'s popup shows `expected`.
#[track_caller]
fn until_items(fake: &mut Fake, app: &mut App, window: WindowId, expected: Option<&[&str]>) {
    let expected: Option<Vec<String>> =
        expected.map(|items| items.iter().map(|&item| item.to_owned()).collect());
    let shown = |_: &Fake, app: &App| items(app, window) == expected;
    run_until_or(fake, app, shown, |app| {
        format!(
            "{expected:?} rather than {:?}, of the screen\n{}",
            items(app, window),
            screen(app, window).join("\n").trim_end()
        )
    });
}

/// A folder of `test`, which holds the folder `films` of the file `old`,
/// and the files `final draft` and `first`.
fn shelf(test: &str) -> PathBuf {
    let base = real_directory(test);
    std::fs::create_dir_all(base.join("films")).unwrap();
    for file in ["films/old", "final draft", "first"] {
        std::fs::write(base.join(file), "").unwrap();
    }
    base
}

#[test]
fn the_keys_open_the_popup_at_the_prompt_and_go_to_the_program_elsewhere() {
    let base = shelf("completions-keys");
    // A shell of the prompt `cat fi`, whose command shows the bytes of the
    // keys that it reads.
    let program = shell(&format!(
        "cd '{}'; stty -icanon echo; {PROMPT} p 'cat fi'; read -r line; m C; stty -echo; \
         printf '\\ngot:%s.\\n' \"$line\"; dd bs=1 count=5 2>/dev/null | od -An -tx1 | tr -s ' '; read line",
        base.display()
    ));
    let (mut fake, mut app, window) = completing("", program);
    until_typed(&mut fake, &mut app, window, "cat fi");
    // Nothing opens it but its key, or its item of the Edit menu, which is
    // enabled at the prompt alone.
    assert_eq!(items(&app, window), None);
    assert!(fake.command_enabled("completions.show"));
    let all = ["> films/", "final draft", "first"];
    tap(&mut fake, &mut app, window, CTRL_SPACE);
    until_items(&mut fake, &mut app, window, Some(&all));
    // Under the word, on the row after the prompt's; the keyboard stays the
    // pane's.
    let view = app.windows[&window].views[0];
    let frame = panel(&app, window, "popup").unwrap().frame.unwrap();
    assert_eq!(
        (frame.x, frame.y),
        (
            view.rect.x as f32 + 6.0 * f32::from(view.grid.cell_width),
            view.rect.y as f32 + f32::from(view.grid.cell_height),
        )
    );
    // Escape closes it, and either of its keys opens it again.
    tap(&mut fake, &mut app, window, ESCAPE);
    until_items(&mut fake, &mut app, window, None);
    let alt = Modifiers {
        left_alt: true,
        ..Modifiers::NONE
    };
    tap(&mut fake, &mut app, window, (ESCAPE.0, ESCAPE.1, alt));
    until_items(&mut fake, &mut app, window, Some(&all));
    // The arrow goes to the next item, and Return types it, the keys that
    // come right after one another each of the selection before it.
    tap(&mut fake, &mut app, window, DOWN);
    tap(&mut fake, &mut app, window, RETURN);
    until_typed(&mut fake, &mut app, window, "cat final\\ draft ");
    until_items(&mut fake, &mut app, window, None);
    // With no popup, Return is the shell's, which reads what was typed, and
    // the program has the keys.
    assert_eq!(read(&mut fake, &mut app, window), "nal\\ draft");
    run_until(&mut fake, &mut app, |fake, app| {
        app.pane(window).shown_line().is_none() && !fake.command_enabled("completions.show")
    });
    for key in [CTRL_SPACE, DOWN, TAB] {
        tap(&mut fake, &mut app, window, key);
    }
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "00 1b 5b 42 09")
    });
    assert_eq!(items(&app, window), None);
    drop(app);
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn the_keys_are_the_shells_at_a_prompt_of_one_that_completes_itself() {
    // A shell that notes itself as fish, whose prompt shows the bytes of the
    // keys that it reads.
    let program = shell(&format!(
        "stty -icanon -echo; {PROMPT} p; read -r line; m 'E;pid=1;shell=fish'; p 'ma'; \
         dd bs=1 count=2 2>/dev/null | od -An -tx1 | tr -s ' '; read -r line"
    ));
    let (mut fake, mut app, window) = completing("as-you-type = \"always\"\n", program);
    app.pane(window).text("\n");
    until_typed(&mut fake, &mut app, window, "ma");
    assert!(!fake.command_enabled("completions.show"));
    tap(&mut fake, &mut app, window, CTRL_SPACE);
    let alt = Modifiers {
        left_alt: true,
        ..Modifiers::NONE
    };
    tap(&mut fake, &mut app, window, (ESCAPE.0, ESCAPE.1, alt));
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| shows(app, window, "ma 00 1b"),
        |app| screen(app, window)[..4].join("\n"),
    );
    assert_eq!(panel(&app, window, "popup").map(|_| ()), None);
    assert_eq!(panel(&app, window, "nothing").map(|_| ()), None);
}

#[test]
fn a_popup_of_typing_selects_nothing_and_leaves_return_to_the_shell() {
    let base = shelf("completions-typing");
    let program = || {
        let script = format!("cd '{}'; ", base.display());
        shell(&(script + &echoing_script("cat f")))
    };
    let typing = "as-you-type = \"always\"\n";
    let (mut fake, mut app, window) = completing(typing, program());
    until_typed(&mut fake, &mut app, window, "cat f");
    let i = (KeyCode::KeyI, "i", Modifiers::NONE);
    tap(&mut fake, &mut app, window, i);
    let all = ["films/", "final draft", "first"];
    until_items(&mut fake, &mut app, window, Some(&all));
    assert_eq!(read(&mut fake, &mut app, window), "i");
    until_items(&mut fake, &mut app, window, None);
    // Tab goes on into its first item, a folder, whose files it lists; the
    // arrow then selects one, which Return types.
    let (mut fake, mut app, window) = completing(typing, program());
    until_typed(&mut fake, &mut app, window, "cat f");
    tap(&mut fake, &mut app, window, i);
    until_items(&mut fake, &mut app, window, Some(&all));
    tap(&mut fake, &mut app, window, TAB);
    until_items(&mut fake, &mut app, window, Some(&["old"]));
    tap(&mut fake, &mut app, window, DOWN);
    until_items(&mut fake, &mut app, window, Some(&["> old"]));
    tap(&mut fake, &mut app, window, RETURN);
    until_typed(&mut fake, &mut app, window, "cat films/old ");
    assert_eq!(read(&mut fake, &mut app, window), "ilms/old");
    drop(app);
    std::fs::remove_dir_all(base).unwrap();
}

/// The zsh that the machine has, if it has one.
fn zsh() -> Option<PathBuf> {
    ["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"]
        .iter()
        .map(PathBuf::from)
        .find(|path| path.is_file())
}

/// The app of the completions' keys `config` and a window of a zsh in the
/// folder `base`, of its own files alone: a prompt, and a command `greet` of
/// a completion of its own, `more` the rest of its file; drawn, once its
/// prompt shows; and the socket that zsh tells its completions by.
fn of_zsh(zsh: PathBuf, base: &Path, config: &str, more: &str) -> (Fake, App, WindowId, PathBuf) {
    let app = completes(config, shell("read line"));
    app_of_zsh(app, zsh, base, more)
}

/// As [`of_zsh`], the window of `app`, not started yet.
fn app_of_zsh(app: App, zsh: PathBuf, base: &Path, more: &str) -> (Fake, App, WindowId, PathBuf) {
    // Of no history's file, which a zsh that goes would write there as the
    // test takes the folder away.
    let file = "PS1='> '\nunset HISTFILE\nbindkey -e\nautoload -Uz compinit && compinit -i -d \"$HOME/dump\"\n\
         greet() { : }\n\
         _greet() { _arguments '--loud[raise the voice]' '--name=[whom to greet]:name:(Ada)' }\n\
         compdef _greet greet\n";
    std::fs::write(base.join(".zshrc"), format!("{file}{more}")).unwrap();
    let mut app = app.with_state(Some(base.join("state")));
    app.environment.shell_integration =
        Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../pty/shell-integration"));
    let socket = app.environment.shell_completions.clone().unwrap();
    let mut fake = Fake::default();
    fake.start(&mut app);
    // The shell of a second window, of the test's files alone.
    let first = fake.windows().next().unwrap();
    let of_home = ["HOME", "ZDOTDIR"].map(|name| {
        let home = base.to_str().unwrap().to_owned();
        (name.to_owned(), home)
    });
    app.open_window_running_with(
        &mut fake,
        &Program::command(zsh, [""; 0]),
        None,
        Some(base.to_owned()),
        of_home.into(),
    );
    let window = fake.windows().find(|&window| window != first).unwrap();
    app.windows.get_mut(&window).unwrap().surface = Some(fakes::Surface::default());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    until_typed(&mut fake, &mut app, window, "");
    (fake, app, window, socket)
}

#[test]
fn the_key_shows_what_zsh_itself_completes_the_word_with() {
    let Some(zsh) = zsh() else {
        return;
    };
    let base = shelf("completions-zsh");
    let (mut fake, mut app, window, socket) = of_zsh(zsh, &base, "", "");
    // The key's names of a line that a look at the disk finds nothing for:
    // asked again on a machine so busy that the shell's time was too short.
    app.pane(window).text("greet --");
    until_typed(&mut fake, &mut app, window, "greet --");
    let options = ["> --loud", "--name"];
    let start = Instant::now();
    while items(&app, window).is_none() {
        assert!(start.elapsed() < Duration::from_secs(60), "the options");
        let there = |app: &App, id| panel(app, window, id).is_some_and(|it| it.frame.is_some());
        run_until(&mut fake, &mut app, |_, app| !there(app, "nothing"));
        tap(&mut fake, &mut app, window, CTRL_SPACE);
        run_until(&mut fake, &mut app, |_, app| {
            there(app, "popup") || there(app, "nothing")
        });
    }
    until_items(&mut fake, &mut app, window, Some(&options));
    // The word typed on narrows them, and Tab goes on from an option of a
    // value to its values.
    app.pane(window).text("n");
    until_items(&mut fake, &mut app, window, Some(&["> --name"]));
    tap(&mut fake, &mut app, window, TAB);
    until_items(&mut fake, &mut app, window, Some(&["Ada"]));
    tap(&mut fake, &mut app, window, TAB);
    until_typed(&mut fake, &mut app, window, "greet --name=Ada ");
    // The socket goes as the app quits, with its folder.
    assert!(socket.exists());
    app.leave(&mut fake);
    assert!(!socket.exists() && !socket.parent().unwrap().exists());
    drop(app);
    std::fs::remove_dir_all(base).unwrap();
}

/// Presses Tab at the line `line` of `window`'s zsh, typed there after
/// what it holds is erased.
fn tab_at(fake: &mut Fake, app: &mut App, window: WindowId, line: &str) {
    app.pane(window).text(&format!("\u{15}{line}"));
    until_typed(fake, app, window, line);
    tap(fake, app, window, TAB);
}

#[test]
fn tab_at_zsh_s_prompt_completes_the_word_where_the_config_says() {
    let Some(zsh) = zsh() else {
        return;
    };
    let base = shelf("completions-tab");
    // zsh's own Tab shows that it came.
    let own = "_own() { LBUFFER+='[zsh]' }\nzle -N _own\nbindkey '^I' _own\n";
    let on = "replace-zsh-tab = true\n";
    let (mut fake, mut app, window, _) = of_zsh(zsh.clone(), &base, on, own);
    // The only one, inserted, the popup never shown.
    tab_at(&mut fake, &mut app, window, "greet --l");
    until_typed(&mut fake, &mut app, window, "greet --loud ");
    assert_eq!(items(&app, window), None);
    // Several, in the popup, whose Tab inserts.
    tab_at(&mut fake, &mut app, window, "greet --");
    until_items(&mut fake, &mut app, window, Some(&["> --loud", "--name"]));
    tap(&mut fake, &mut app, window, DOWN);
    tap(&mut fake, &mut app, window, TAB);
    until_items(&mut fake, &mut app, window, Some(&["Ada"]));
    tap(&mut fake, &mut app, window, ESCAPE);
    until_items(&mut fake, &mut app, window, None);
    // None, and an empty line: zsh's own.
    tab_at(&mut fake, &mut app, window, "greet --x");
    until_typed(&mut fake, &mut app, window, "greet --x[zsh]");
    tab_at(&mut fake, &mut app, window, "");
    until_typed(&mut fake, &mut app, window, "[zsh]");
    assert_eq!(items(&app, window), None);
    drop(app);
    // Off, as by default.
    let (mut fake, mut app, window, _) = of_zsh(zsh, &base, "", own);
    tab_at(&mut fake, &mut app, window, "greet --l");
    until_typed(&mut fake, &mut app, window, "greet --l[zsh]");
    drop(app);
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn the_popup_goes_with_the_prompt_that_a_cleared_screen_moves() {
    let Some(zsh) = zsh() else {
        return;
    };
    let base = shelf("completions-clear");
    let (mut fake, mut app, window, _) = of_zsh(zsh, &base, "", "");
    app.pane(window).text("print -l one two three\r");
    until_typed(&mut fake, &mut app, window, "");
    app.pane(window).text("greet --");
    until_typed(&mut fake, &mut app, window, "greet --");
    tap(&mut fake, &mut app, window, CTRL_SPACE);
    let all = ["> --loud", "--name"];
    until_items(&mut fake, &mut app, window, Some(&all));
    // The rows of the pane above the popup: those of the prompt and of what
    // is above it, then the prompt's alone.
    let above = |app: &App| {
        let view = app.windows[&window].views[0];
        let frame = panel(app, window, "popup").and_then(|popup| popup.frame);
        frame.map(|it| (it.y - view.rect.y as f32) / f32::from(view.grid.cell_height))
    };
    assert_eq!(above(&app), Some(5.0));
    app.pane(window).text("\u{c}");
    run_until(&mut fake, &mut app, |_, app| above(app) == Some(1.0));
    until_items(&mut fake, &mut app, window, Some(&all));
    drop(app);
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn a_plugin_s_suggestion_after_zsh_s_line_is_no_text_of_the_word() {
    let Some(zsh) = zsh() else {
        return;
    };
    let base = shelf("completions-suggested");
    // zsh's own Tab shows that it came; and a plugin of zsh's suggests the
    // rest of the line after the cursor, as it draws the line.
    let own = "_own() { LBUFFER+='[zsh]' }\nzle -N _own\nbindkey '^I' _own\n\
               _rest() { POSTDISPLAY=; [[ $BUFFER == ('greet --l'|'cat fil') ]] && POSTDISPLAY='x y' }\n\
               zle -N zle-line-pre-redraw _rest\n";
    let on = "replace-zsh-tab = true\nas-you-type = \"always\"\n";
    let (mut fake, mut app, window, _) = of_zsh(zsh, &base, on, own);
    app.pane(window).text("greet --l");
    let shows_it = |app: &App| {
        let line = app.pane(window).typed_line();
        line.is_some_and(|line| line.suggested && line.after == "x y")
    };
    run_until(&mut fake, &mut app, |_, app| shows_it(app));
    tap(&mut fake, &mut app, window, TAB);
    until_typed(&mut fake, &mut app, window, "greet --loud ");
    // The popup of typing comes too.
    app.pane(window).text("\u{15}cat fi");
    until_typed(&mut fake, &mut app, window, "cat fi");
    app.pane(window).text("l");
    until_items(&mut fake, &mut app, window, Some(&["films/"]));
    assert!(shows_it(&app));
    drop(app);
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn escape_hides_a_suggestion_and_leaves_zsh_s_keys_as_they_were() {
    let Some(zsh) = zsh() else {
        return;
    };
    let base = shelf("completions-hides");
    let start = |more: &str| {
        let line = Suggestion::new("greet --loud Ada");
        let suggests = Suggests(Rc::new(RefCell::new((Some(line), 0))));
        let app = completes("replace-zsh-tab = true\n", shell("read line"))
            .with_plugin("lokyr/suggests", Box::new(suggests));
        let (mut fake, mut app, window, _) = app_of_zsh(app, zsh.clone(), &base, more);
        app.pane(window).text("greet --");
        until_typed(&mut fake, &mut app, window, "greet --");
        assert!(suggested(&app, window).is_some());
        (fake, app, window)
    };
    // zsh, which would type the next key as it is after Escape, sees none:
    // Tab is the popup's at once.
    let (mut fake, mut app, window) = start("");
    tap(&mut fake, &mut app, window, ESCAPE);
    tap(&mut fake, &mut app, window, TAB);
    until_items(&mut fake, &mut app, window, Some(&["> --loud", "--name"]));
    assert_eq!(suggested(&app, window), None);
    // Escape closes the popup, and then is zsh's: a prefix, of the word
    // before here.
    tap(&mut fake, &mut app, window, ESCAPE);
    until_items(&mut fake, &mut app, window, None);
    tap(&mut fake, &mut app, window, ESCAPE);
    tap(
        &mut fake,
        &mut app,
        window,
        (KeyCode::KeyB, "b", Modifiers::NONE),
    );
    run_until(&mut fake, &mut app, |_, app| {
        let line = app.pane(window).typed_line();
        line.is_some_and(|line| line.before.len() < "greet --".len())
    });
    drop(app);
    // Of vi's keys, it is zsh's at once, whose line's keys are commands.
    let (mut fake, mut app, window) = start("bindkey -v\nKEYTIMEOUT=1\n");
    tap(&mut fake, &mut app, window, ESCAPE);
    run_until(&mut fake, &mut app, |_, app| {
        app.pane(window).typed_line().is_none() && suggested(app, window).is_none()
    });
    app.pane(window).text("A");
    until_typed(&mut fake, &mut app, window, "greet --");
    assert!(suggested(&app, window).is_some());
    drop(app);
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn the_keys_are_zsh_s_while_it_waits_for_the_rest_of_one() {
    let Some(zsh) = zsh() else {
        return;
    };
    let base = shelf("completions-waits");
    // zsh's own Tab shows that it came.
    let own = "_own() { LBUFFER+='[zsh]' }\nzle -N _own\nbindkey '^I' _own\n";
    let (mut fake, mut app, window, _) = of_zsh(zsh, &base, "replace-zsh-tab = true\n", own);
    let ctrl_v = (KeyCode::KeyV, "\u{16}", CTRL);
    let ctrl_x = (KeyCode::KeyX, "\u{18}", CTRL);
    // Right after the key, and once a frame showed that it came.
    for waits in [false, true] {
        for first in [ESCAPE, ctrl_x] {
            app.pane(window).text("\u{15}greet --l");
            until_typed(&mut fake, &mut app, window, "greet --l");
            tap(&mut fake, &mut app, window, first);
            if waits {
                run_until(&mut fake, &mut app, |fake, app| {
                    app.pane(window).shown_line().is_none()
                        && !fake.command_enabled("completions.show")
                });
            }
            // Lokyr's key asks zsh for nothing, whose own it ends, unless it
            // comes before the frame, as the next letter does then.
            tap(&mut fake, &mut app, window, CTRL_SPACE);
            app.pane(window).text("o");
            app.pane(window).text("o");
            run_until_or(
                &mut fake,
                &mut app,
                |_, app| {
                    let line = app.pane(window).shown_line();
                    line.is_some_and(|line| {
                        line.before == "greet --loo" || (!waits && line.before == "greet --lo")
                    })
                },
                |app| format!("{first:?} {waits}: {}", screen(app, window)[0]),
            );
            assert_eq!(items(&app, window), None, "{first:?} {waits}");
        }
    }
    // Control-V types the next key as it is, Tab too.
    app.pane(window).text("\u{15}greet --l");
    until_typed(&mut fake, &mut app, window, "greet --l");
    tap(&mut fake, &mut app, window, ctrl_v);
    tap(&mut fake, &mut app, window, TAB);
    app.pane(window).text(".");
    run_until(&mut fake, &mut app, |_, app| {
        let line = app.pane(window).shown_line();
        line.is_some_and(|line| {
            let typed = line.before.strip_prefix("greet --l");
            typed.is_some_and(|typed| typed.len() > 1 && typed.trim() == ".")
        })
    });
    drop(app);
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn the_keys_are_zsh_s_where_its_line_s_keys_are_commands() {
    let Some(zsh) = zsh() else {
        return;
    };
    let base = shelf("completions-vi");
    let own = "bindkey -v\nKEYTIMEOUT=1\n";
    let (mut fake, mut app, window, _) = of_zsh(zsh, &base, "", own);
    app.pane(window).text("greet --");
    until_typed(&mut fake, &mut app, window, "greet --");
    assert!(fake.command_enabled("completions.show"));
    app.pane(window).text("\u{1b}");
    run_until(&mut fake, &mut app, |fake, app| {
        app.pane(window).typed_line().is_none() && !fake.command_enabled("completions.show")
    });
    tap(&mut fake, &mut app, window, CTRL_SPACE);
    // Typed in again, its line comes back.
    app.pane(window).text("A");
    until_typed(&mut fake, &mut app, window, "greet --");
    assert_eq!(items(&app, window), None);
    tap(&mut fake, &mut app, window, CTRL_SPACE);
    until_items(&mut fake, &mut app, window, Some(&["> --loud", "--name"]));
    drop(app);
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn tab_stays_the_program_s_away_from_zsh_s_prompt() {
    // The byte of the key read, in its place.
    let read = "dd bs=1 count=1 2>/dev/null | od -An -tx1 | tr -s ' '";
    // A zsh that tells its completions, whose line ran.
    let zsh = "m 'E;pid=1;shell=zsh;completes=1'; m C; echo";
    // What shows the text `ma`, then the byte of the key that it reads:
    // the prompts of other shells, and of a zsh that tells no completions; a
    // program that zsh runs; and the prompt of another machine's shell, of a
    // program that zsh runs as well.
    for script in [
        format!("m 'E;pid=1;shell=bash'; p 'ma'; {read}"),
        format!("m 'E;pid=1;shell=fish'; p 'ma'; {read}"),
        format!("m 'E;pid=1;shell=zsh'; p 'ma'; {read}"),
        format!("{zsh}; printf 'ma'; {read}"),
        format!(
            "{zsh}; exec perl -e '$| = 1; \
             print \"\\e]7;file://far.example/srv\\a\\e]133;A\\a> \\e]133;B\\ama\"; \
             sysread STDIN, my $key, 1; printf \" %02x\", ord $key; <STDIN>'"
        ),
    ] {
        let program = shell(&format!(
            "stty -icanon -echo; {PROMPT} p; read -r line; {script}; read -r line"
        ));
        let (mut fake, mut app, window) = completing("replace-zsh-tab = true\n", program);
        app.pane(window).text("\n");
        run_until(&mut fake, &mut app, |_, app| shows(app, window, "ma"));
        if script.contains("p 'ma'") || script.contains("far") {
            until_typed(&mut fake, &mut app, window, "ma");
        }
        tap(&mut fake, &mut app, window, TAB);
        run_until_or(
            &mut fake,
            &mut app,
            |_, app| shows(app, window, "ma 09"),
            |app| format!("{script}: {}", screen(app, window)[..4].join("\n")),
        );
        assert_eq!(items(&app, window), None);
    }
}

/// A plugin that keeps the keys of the commands that it is told, as the
/// quick tips and the palette show them.
struct Keys(Rc<RefCell<Vec<Option<String>>>>);

impl Plugin for Keys {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        cx.subscribe(&["keys-changed"])
    }

    fn on_event(&mut self, cx: &mut Cx<'_>, _: &[plugins::Event]) -> Result<(), Error> {
        *self.0.borrow_mut() = ["completions.show", "completions.close", "completions.move"]
            .into_iter()
            .map(|command| cx.keys_of(command, Args::new()).unwrap())
            .collect();
        Ok(())
    }
}

#[test]
fn a_plugin_is_told_the_keys_of_a_command_of_the_prompt() {
    let keys = Rc::new(RefCell::new(Vec::new()));
    let app =
        completes("", echoing("ma")).with_plugin("lokyr/keys", Box::new(Keys(Rc::clone(&keys))));
    let (mut fake, mut app, _) = drawn(app);
    run_until(&mut fake, &mut app, |_, _| !keys.borrow().is_empty());
    let keys = keys.borrow();
    let told: Vec<Option<&str>> = keys.iter().map(Option::as_deref).collect();
    // The first of its two; and none of a key of an argument.
    assert_eq!(told, [Some("⌥⎋"), Some("⎋"), None]);
}

/// A plugin whose command types `insert` at the focused pane's prompt of
/// the line `line`, `erase` characters of it gone.
struct Types {
    line: &'static str,
    erase: usize,
    insert: &'static str,
}

impl Plugin for Types {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        cx.register_command(Command {
            name: "types.it".to_owned(),
            title: "Type".to_owned(),
            category: Category::Edit,
            capabilities: Vec::new(),
            params: Vec::new(),
            when: None,
        })
    }

    fn on_command(&mut self, cx: &mut Cx<'_>, _: &str, _: Args) -> Result<(), Error> {
        let pane = cx.focused_pane().unwrap();
        cx.complete_line(pane, self.line, self.erase, self.insert)
    }
}

/// The app of a prompt of the text `ma`, of `program`, and of the plugin
/// that types `insert` there in place of its last `erase` characters.
fn typing((erase, insert): (usize, &'static str), program: Program) -> (Fake, App, WindowId) {
    let types = Types {
        line: "ma",
        erase,
        insert,
    };
    drawn(completes("", program).with_plugin("lokyr/types", Box::new(types)))
}

#[test]
fn a_completion_erases_and_types_in_every_pane_of_the_broadcast() {
    let (mut fake, mut app, window) = typing((1, "AKE"), echoing("ma"));
    until_typed(&mut fake, &mut app, window, "ma");
    let first = app.focused(window).unwrap();
    let grid = app.pane(window).grid();
    let pane = app.spawn_pane(
        &fake,
        &shell("stty -icanon -echo; printf 'here '; read -r line; printf '%s.' \"$line\" | cat -v; read line"),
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
    command(&mut fake, &mut app, "types.it");
    assert_eq!(read(&mut fake, &mut app, window), "^?AKE");
    run_until(&mut fake, &mut app, |_, app| text(app) == "here ^?AKE.");
}

#[test]
fn a_completion_types_after_the_keys_that_do_not_show_yet() {
    // A shell that shows none of what is typed, as one whose echo is late.
    let late = || {
        shell(&format!(
            "stty -icanon -echo; {PROMPT} p ma; read -r line; m C; \
             printf '\\ngot:%s.\\n' \"$line\" | cat -v; read -r line"
        ))
    };
    let k = (KeyCode::KeyK, "k", Modifiers::NONE);
    let x = (KeyCode::KeyX, "x", Modifiers::NONE);
    let left = (KeyCode::ArrowLeft, "\u{f702}", Modifiers::NONE);
    for (keys, reads) in [
        // One that goes on toward it, which it does not type again.
        (vec![k], "ke"),
        // Another word, or a key whose effect is not known yet: nothing.
        (vec![x], "x"),
        (vec![left], "^[[D"),
    ] {
        let (mut fake, mut app, window) = typing((0, "ke"), late());
        until_typed(&mut fake, &mut app, window, "ma");
        for key in keys {
            tap(&mut fake, &mut app, window, key);
        }
        command(&mut fake, &mut app, "types.it");
        assert_eq!(read(&mut fake, &mut app, window), reads);
    }
}
