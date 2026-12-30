//! The tests of what a plugin asks of the app for its tabs and panes: a
//! close that asks the user first, a title of a tab's own, and a text that
//! the user is asked for, whose answer comes to the plugin.

use std::cell::RefCell;
use std::rc::Rc;

use super::*;

/// The answers that the plugin heard, of its questions' ids.
type Answers = Rc<RefCell<Vec<(u64, Option<String>)>>>;

/// A plugin that opens a tab, closes the focused tab or pane asking
/// first, names the focused tab, asks for a text, and reads the tabs'
/// titles and the first tab's keys, keeping the answers that it hears, its
/// questions' ids, and what it read and heard.
struct Parts(Answers, Rc<RefCell<Vec<u64>>>, Rc<RefCell<Vec<String>>>);

impl plugins::Plugin for Parts {
    fn activate(&mut self, cx: &mut plugins::Cx<'_>) -> Result<(), Error> {
        cx.subscribe(&["keys-changed"])?;
        for name in [
            "parts.tab",
            "parts.close-tab",
            "parts.close-pane",
            "parts.name",
            "parts.ask",
            "parts.choose",
            "parts.read",
        ] {
            cx.register_command(Command {
                name: name.to_owned(),
                title: name.to_owned(),
                category: Category::Tabs,
                capabilities: Vec::new(),
                params: Vec::new(),
                when: None,
            })?;
        }
        Ok(())
    }

    fn on_command(&mut self, cx: &mut plugins::Cx<'_>, name: &str, _: Args) -> Result<(), Error> {
        let window = cx.focused_window().unwrap();
        let tab = cx.tabs(window)?.into_iter().find(|tab| tab.active).unwrap();
        match name {
            "parts.tab" => {
                let (tab, _) = cx.new_tab(window, None)?;
                cx.activate_tab(tab)
            }
            "parts.close-tab" => cx.close_tab(tab.id, true),
            "parts.close-pane" => cx.close_pane(tab.focused, true),
            "parts.name" => cx.set_tab_title(tab.id, Some("named")),
            "parts.read" => {
                let titles = cx.tabs(window)?.into_iter().map(|tab| tab.title);
                let first = Args::from([(
                    "index".to_owned(),
                    lokyr_kernel::commands::Value::Integer(1),
                )]);
                let keys = cx.keys_of("tabs.goto", first)?.unwrap_or_default();
                let mut read = self.2.borrow_mut();
                read.extend(titles);
                read.push(keys);
                Ok(())
            }
            "parts.choose" => {
                let id = cx.ask_choice(
                    None,
                    ("Close the tab?", "It runs a program."),
                    &["Close", "Keep", "Cancel"],
                )?;
                self.1.borrow_mut().push(id);
                Ok(())
            }
            _ => {
                let id = cx.ask_text(None, "The tab's title", "", "old")?;
                self.1.borrow_mut().push(id);
                Ok(())
            }
        }
    }

    fn on_event(
        &mut self,
        _: &mut plugins::Cx<'_>,
        events: &[plugins::Event],
    ) -> Result<(), Error> {
        for event in events {
            match event {
                plugins::Event::Answered { id, text } => {
                    self.0.borrow_mut().push((*id, text.clone()));
                }
                plugins::Event::Chosen { id, button } => {
                    let button = button.map(|button| format!("button {button}"));
                    self.0.borrow_mut().push((*id, button));
                }
                plugins::Event::KeysChanged => self.2.borrow_mut().push("keys-changed".to_owned()),
                _ => {}
            }
        }
        Ok(())
    }
}

/// The app of the plugin, each pane running `program`, its window
/// focused once it shows `ready`; the answers that the plugin hears, and
/// its questions' ids.
fn with_parts(program: Program) -> (Fake, App, WindowId, Answers, Rc<RefCell<Vec<u64>>>) {
    let (fake, app, window, answers, asked, _) = with_parts_reading(program);
    (fake, app, window, answers, asked)
}

/// [`with_parts`], and what the plugin read and heard.
#[allow(clippy::type_complexity)]
fn with_parts_reading(
    program: Program,
) -> (
    Fake,
    App,
    WindowId,
    Answers,
    Rc<RefCell<Vec<u64>>>,
    Rc<RefCell<Vec<String>>>,
) {
    let answers = Answers::default();
    let asked = Rc::new(RefCell::new(Vec::new()));
    let read = Rc::new(RefCell::new(Vec::new()));
    let mut fake = Fake::default();
    let plugin = Parts(Rc::clone(&answers), Rc::clone(&asked), Rc::clone(&read));
    let mut app = app(unpadded(), program).with_plugin("parts", Box::new(plugin));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    (fake, app, window, answers, asked, read)
}

/// Runs `command` of the plugin's.
fn run(fake: &mut Fake, app: &mut App, command: &str) {
    fake.send_app(app, AppEvent::Command(command.to_owned()));
}

/// The tabs of `window`, as the workspace has them.
fn tabs(app: &App, window: WindowId) -> usize {
    let shown = app.windows[&window].window;
    app.workspace
        .window(shown)
        .map_or(0, |shown| shown.tabs().len())
}

#[test]
fn a_plugin_s_close_of_a_running_tab_asks_first_as_a_window_s_does() {
    let (mut fake, mut app, window, ..) = with_parts(shell("echo ready; exec sleep 30"));
    run(&mut fake, &mut app, "parts.tab");
    assert_eq!(tabs(&app, window), 2);
    let pane = app.focused(window).unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(pane).and_then(Pane::running).as_deref() == Some("sleep")
    });
    // Cancelled, the tab stays; asked again meanwhile, one question.
    run(&mut fake, &mut app, "parts.close-tab");
    run(&mut fake, &mut app, "parts.close-tab");
    let [question] = fake.alerts() else {
        panic!("one question: {:?}", fake.alerts());
    };
    assert_eq!(
        question.alert.message,
        app.texts.text("close-tab-running-message")
    );
    assert_eq!(question.window, Some(window));
    let id = question.id;
    fake.answer_alert(&mut app, id, 1);
    assert_eq!(tabs(&app, window), 2);
    // Confirmed, it closes, and the window shows the other.
    run(&mut fake, &mut app, "parts.close-tab");
    let id = fake.alerts()[0].id;
    fake.answer_alert(&mut app, id, 0);
    assert_eq!(tabs(&app, window), 1);
    assert!(app.workspace.pane(pane).is_none());
    assert_eq!(fake.windows().count(), 1);
    // The last pane's close closes the window, which asks as its own
    // close does.
    run(&mut fake, &mut app, "parts.close-pane");
    assert_eq!(
        fake.alerts()[0].alert.message,
        app.texts.text("close-running-message")
    );
    let id = fake.alerts()[0].id;
    fake.answer_alert(&mut app, id, 0);
    assert_eq!(fake.windows().count(), 0);
}

#[test]
fn a_close_s_question_whose_tab_closed_by_itself_closes_nothing_and_goes() {
    let (mut fake, mut app, window, ..) = with_parts(shell("echo ready; exec sleep 30"));
    run(&mut fake, &mut app, "parts.tab");
    let pane = app.focused(window).unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(pane).and_then(Pane::running).as_deref() == Some("sleep")
    });
    let tab = app.workspace.tab_of(pane).unwrap();
    // Asked, then the tab closes before the answer, as its program's end
    // closes it: the answer closes neither the window nor its other tab.
    run(&mut fake, &mut app, "parts.close-tab");
    let id = fake.alerts()[0].id;
    app.workspace.close_tab(tab);
    fake.answer_alert(&mut app, id, 0);
    assert_eq!(fake.windows().count(), 1);
    assert_eq!(tabs(&app, window), 1);
    // Asked of a pane that goes as the app takes the workspace's events:
    // the question goes with it, and asks nothing more.
    run(&mut fake, &mut app, "parts.tab");
    let pane = app.focused(window).unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(pane).and_then(Pane::running).as_deref() == Some("sleep")
    });
    run(&mut fake, &mut app, "parts.close-pane");
    assert_eq!(fake.alerts().len(), 1);
    let tab = app.workspace.tab_of(pane).unwrap();
    app.workspace.close_tab(tab);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(fake.alerts().is_empty(), "{:?}", fake.alerts());
    assert_eq!((fake.windows().count(), tabs(&app, window)), (1, 1));
}

#[test]
fn a_shell_at_its_prompt_closes_at_once_and_a_tab_takes_a_title_of_its_own() {
    let (mut fake, mut app, window, ..) = with_parts(idle());
    run(&mut fake, &mut app, "parts.tab");
    run(&mut fake, &mut app, "parts.name");
    // The window's title is the tab's own.
    assert!(
        fake.window(window).unwrap().title.starts_with("named"),
        "{}",
        fake.window(window).unwrap().title
    );
    run(&mut fake, &mut app, "parts.close-tab");
    assert!(fake.alerts().is_empty());
    assert_eq!(tabs(&app, window), 1);
}

#[test]
fn a_text_that_a_plugin_asks_for_comes_to_it_or_none() {
    let (mut fake, mut app, window, answers, asked) = with_parts(idle());
    run(&mut fake, &mut app, "parts.ask");
    let [question] = fake.alerts() else {
        panic!("one question: {:?}", fake.alerts());
    };
    assert_eq!(question.alert.message, "The tab's title");
    assert_eq!(question.alert.input.as_deref(), Some("old"));
    assert_eq!(question.window, Some(window));
    let id = question.id;
    fake.answer_alert_typed(&mut app, id, (0, false), Some("new"));
    let first = asked.borrow()[0];
    run_until(&mut fake, &mut app, |_, _| !answers.borrow().is_empty());
    assert_eq!(answers.borrow()[0], (first, Some("new".to_owned())));
    // Cancelled, none.
    run(&mut fake, &mut app, "parts.ask");
    let id = fake.alerts()[0].id;
    fake.answer_alert(&mut app, id, 1);
    run_until(&mut fake, &mut app, |_, _| answers.borrow().len() == 2);
    assert_eq!(answers.borrow()[1], (asked.borrow()[1], None));
    // A question whose window closes has no answer.
    run(&mut fake, &mut app, "parts.ask");
    app.close(&mut fake, window);
    run_until(&mut fake, &mut app, |_, _| answers.borrow().len() == 3);
    assert_eq!(answers.borrow()[2], (asked.borrow()[2], None));
}

#[test]
fn a_question_of_buttons_that_a_plugin_asks_tells_it_the_button_or_none() {
    let (mut fake, mut app, window, answers, asked) = with_parts(idle());
    run(&mut fake, &mut app, "parts.choose");
    let [question] = fake.alerts() else {
        panic!("one question: {:?}", fake.alerts());
    };
    assert_eq!(question.alert.message, "Close the tab?");
    assert_eq!(question.alert.detail, "It runs a program.");
    assert_eq!(question.alert.buttons, ["Close", "Keep", "Cancel"]);
    assert_eq!(question.alert.input, None);
    assert_eq!(question.window, Some(window));
    let id = question.id;
    fake.answer_alert(&mut app, id, 1);
    run_until(&mut fake, &mut app, |_, _| !answers.borrow().is_empty());
    assert_eq!(
        answers.borrow()[0],
        (asked.borrow()[0], Some("button 1".to_owned()))
    );
    // A question whose window closes has no answer.
    run(&mut fake, &mut app, "parts.choose");
    app.close(&mut fake, window);
    run_until(&mut fake, &mut app, |_, _| answers.borrow().len() == 2);
    assert_eq!(answers.borrow()[1], (asked.borrow()[1], None));
}

#[test]
fn control_tab_steps_through_the_tabs_used_while_control_is_held() {
    let (mut fake, mut app, window, ..) = with_parts(idle());
    let active = |app: &App| {
        let shown = app.workspace.window(app.windows[&window].window).unwrap();
        shown
            .tabs()
            .iter()
            .position(|&tab| tab == shown.active_tab())
    };
    let key = |fake: &mut Fake, app: &mut App, code, text: &str, mods, pressed| {
        fake.send(app, window, key_event(code, text, mods, pressed));
    };
    // Three tabs, the third shown last, then the second.
    key(&mut fake, &mut app, KeyCode::KeyT, "t", CMD, true);
    key(&mut fake, &mut app, KeyCode::KeyT, "t", CMD, true);
    key(&mut fake, &mut app, KeyCode::Digit2, "2", CMD, true);
    assert_eq!(active(&app), Some(1));
    // Control held, Tab twice: the third, used before the second, then
    // the first, used before the third.
    key(&mut fake, &mut app, KeyCode::ControlLeft, "", CTRL, true);
    key(&mut fake, &mut app, KeyCode::Tab, "\t", CTRL, true);
    assert_eq!(active(&app), Some(2));
    key(&mut fake, &mut app, KeyCode::Tab, "\t", CTRL, true);
    assert_eq!(active(&app), Some(0));
    // Control released: the first is the tab used last, the second before
    // it, which Control-Tab brings back.
    key(
        &mut fake,
        &mut app,
        KeyCode::ControlLeft,
        "",
        Modifiers::NONE,
        false,
    );
    key(&mut fake, &mut app, KeyCode::ControlLeft, "", CTRL, true);
    key(&mut fake, &mut app, KeyCode::Tab, "\t", CTRL, true);
    key(
        &mut fake,
        &mut app,
        KeyCode::ControlLeft,
        "",
        Modifiers::NONE,
        false,
    );
    assert_eq!(active(&app), Some(1));
}

#[test]
fn a_closed_tab_comes_back_by_shift_command_t() {
    let (mut fake, mut app, window, ..) = with_parts(idle());
    let tabs = |app: &App| {
        let shown = app.workspace.window(app.windows[&window].window).unwrap();
        (shown.tabs().to_vec(), shown.active_tab())
    };
    let key = |fake: &mut Fake, app: &mut App, code, text: &str, mods| {
        fake.send(app, window, key_event(code, text, mods, true));
    };
    let shifted = Modifiers { shift: true, ..CMD };
    key(&mut fake, &mut app, KeyCode::KeyT, "t", CMD);
    key(&mut fake, &mut app, KeyCode::KeyT, "t", CMD);
    let (opened, third) = tabs(&app);
    assert_eq!(opened.len(), 3);
    // Closed, of a shell at its prompt: kept, out of the window.
    key(&mut fake, &mut app, KeyCode::KeyW, "w", CMD);
    run_until(&mut fake, &mut app, |_, app| tabs(app).0.len() == 2);
    assert!(app.workspace.keeps_closed_tabs());
    // Given back at its place, shown.
    key(&mut fake, &mut app, KeyCode::KeyT, "t", shifted);
    run_until(&mut fake, &mut app, |_, app| tabs(app).0.len() == 3);
    assert_eq!(tabs(&app), (opened.clone(), third));
    assert!(!app.workspace.keeps_closed_tabs());
}

#[test]
fn the_tabs_keys_open_select_move_and_close_tabs() {
    let (mut fake, mut app, window, ..) = with_parts(idle());
    let active = |app: &App| {
        let shown = app.workspace.window(app.windows[&window].window).unwrap();
        let at = shown
            .tabs()
            .iter()
            .position(|&tab| tab == shown.active_tab());
        (shown.tabs().to_vec(), at)
    };
    let press = |fake: &mut Fake, app: &mut App, code, text: &str, mods| {
        fake.send(app, window, key_event(code, text, mods, true));
    };
    press(&mut fake, &mut app, KeyCode::KeyT, "t", CMD);
    press(&mut fake, &mut app, KeyCode::KeyT, "t", CMD);
    let (opened, at) = active(&app);
    assert_eq!((opened.len(), at), (3, Some(2)));
    // By their numbers, then round.
    press(&mut fake, &mut app, KeyCode::Digit1, "1", CMD);
    assert_eq!(active(&app).1, Some(0));
    let shifted = Modifiers { shift: true, ..CMD };
    press(&mut fake, &mut app, KeyCode::BracketLeft, "[", shifted);
    assert_eq!(active(&app).1, Some(2));
    press(&mut fake, &mut app, KeyCode::Tab, "\t", CTRL);
    assert_eq!(active(&app).1, Some(0));
    // The first moves a place right.
    press(&mut fake, &mut app, KeyCode::ArrowRight, "", shifted);
    let (moved, at) = active(&app);
    assert_eq!((moved[1], at), (opened[0], Some(1)));
    // Command-W closes the tab, of a shell at its prompt, and the window
    // with its last.
    press(&mut fake, &mut app, KeyCode::KeyW, "w", CMD);
    assert_eq!(active(&app).0.len(), 2);
    press(&mut fake, &mut app, KeyCode::KeyW, "w", CMD);
    press(&mut fake, &mut app, KeyCode::KeyW, "w", CMD);
    assert_eq!(fake.windows().count(), 0);
}

#[test]
fn a_tab_s_title_is_its_folder_and_its_program_and_a_plugin_reads_its_keys() {
    let (mut fake, mut app, window, _, _, read) =
        with_parts_reading(shell("echo ready; exec sleep 30"));
    let pane = app.focused(window).unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(pane).and_then(Pane::running).as_deref() == Some("sleep")
    });
    // As the titles look again: its folder and its program.
    app.look_at_place(window);
    let tab = app.workspace.tab_of(pane).unwrap();
    assert!(
        app.workspace
            .tab(tab)
            .unwrap()
            .label()
            .ends_with(" — sleep"),
        "{}",
        app.workspace.tab(tab).unwrap().label()
    );
    // A program other than a shell runs there, which its tab is marked of.
    assert!(app.workspace.tab(tab).unwrap().marks().running);
    read.borrow_mut().clear();
    run(&mut fake, &mut app, "parts.read");
    let shown = read.borrow().clone();
    assert_eq!(shown.len(), 2, "{shown:?}");
    assert!(shown[0].ends_with(" — sleep"), "{shown:?}");
    // The first tab's keys, of the keymap, as the platform writes them.
    assert_eq!(shown[1], "⌘1");
    // A change of the keys, as the config binds others, is told.
    read.borrow_mut().clear();
    let config = Config::parse(
        "[keys]\n\"ctrl+1\" = { command = \"tabs.goto\", args = { index = 1 } }\n\"cmd+1\" = false\n",
        std::path::Path::new("config.toml"),
    )
    .unwrap();
    app.apply(&mut fake, config);
    run_until(&mut fake, &mut app, |_, _| !read.borrow().is_empty());
    assert_eq!(read.borrow()[0], "keys-changed");
    read.borrow_mut().clear();
    run(&mut fake, &mut app, "parts.read");
    assert_eq!(read.borrow().last().map(String::as_str), Some("⌃1"));
}

#[test]
fn a_shell_script_marks_its_tab_running_and_a_shell_typed_does_not() {
    // A shell at its prompt, a script of its shell's own commands, and a
    // shell typed within the shell.
    let folder = std::env::temp_dir().join(format!("lokyr-app-script-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let script = folder.join("build.sh");
    std::fs::write(&script, "echo built-$((1 + 1)); read line\n").unwrap();
    let mut fake = Fake::default();
    let mut app = app(
        Config::default(),
        Program::command("/bin/bash", ["--norc", "--noprofile", "-i"]),
    );
    app.title_look = Some(Duration::from_millis(100));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    let tab = app.workspace.tab_of(app.focused(window).unwrap()).unwrap();
    let running = |app: &App| app.workspace.tab(tab).unwrap().marks().running;
    let type_line = |fake: &mut Fake, app: &mut App, line: &str| {
        let line = format!("{line}\r");
        fake.send(
            app,
            window,
            typed(lokyr_platform_core::KeyCode::KeyA, &line, false),
        );
    };
    let shows = |app: &App, wanted: &str| {
        let pane = app.pane(window);
        (0..24).any(|row| {
            pane.line_text(row, 0)
                .is_some_and(|(text, _)| text.trim_end() == wanted)
        })
    };
    type_line(&mut fake, &mut app, "PS1=; echo own-$((1 + 1))");
    run_until(&mut fake, &mut app, |_, app| shows(app, "own-2"));
    assert!(!running(&app));
    type_line(&mut fake, &mut app, &format!("bash '{}'", script.display()));
    run_until(&mut fake, &mut app, |_, app| running(app));
    // Its end, as its line is read, leaves the shell at its prompt.
    type_line(&mut fake, &mut app, "");
    run_until(&mut fake, &mut app, |_, app| !running(app));
    // A shell typed there is at its prompt too.
    type_line(&mut fake, &mut app, "bash --norc --noprofile");
    type_line(&mut fake, &mut app, "PS1=; echo typed-$((1 + 1)) $SHLVL");
    run_until(&mut fake, &mut app, |_, app| {
        (0..24).any(|row| {
            app.pane(window)
                .line_text(row, 0)
                .is_some_and(|(text, _)| text.starts_with("typed-2"))
        })
    });
    assert!(!running(&app));
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_program_started_without_a_word_marks_its_tab_running_as_the_titles_look_again() {
    let mut fake = Fake::default();
    let mut app = app(
        Config::default(),
        Program::command("/bin/sh", [] as [&str; 0]),
    );
    app.title_look = Some(Duration::from_millis(100));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    let pane = app.focused(window).unwrap();
    let tab = app.workspace.tab_of(pane).unwrap();
    let running = |app: &App| app.workspace.tab(tab).unwrap().marks().running;
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(pane).and_then(Pane::running).is_none()
    });
    assert!(!running(&app));
    // `sleep` echoes its command, then says nothing: the titles' look, a
    // while after the echo, finds it.
    fake.send(
        &mut app,
        window,
        typed(lokyr_platform_core::KeyCode::KeyS, "sleep 3\r", false),
    );
    run_until(&mut fake, &mut app, |_, app| running(app));
}
