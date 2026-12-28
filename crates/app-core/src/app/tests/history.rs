//! The history of the commands: kept while a plugin follows it, for this
//! run and the next, found by what is typed at a prompt, and forgotten as
//! the user asks.

use std::cell::RefCell;
use std::rc::Rc;

use lokyr_kernel::commands::{Category, Command};
use lokyr_kernel::history::FILE;
use lokyr_kernel::plugins::{Cx, Plugin};

use super::floating::command;
use super::*;

/// What the plugin heard.
#[derive(Default)]
struct Heard {
    /// The lines of each answer.
    found: Vec<Vec<String>>,
    /// How many commands ended.
    ended: usize,
}

/// A plugin that asks for the commands run before: `past.follow`
/// subscribes to them, and `past.ask` asks for those that go on after the
/// line typed at the focused pane's prompt.
struct Past(Rc<RefCell<Heard>>);

impl Plugin for Past {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        for name in ["past.follow", "past.ask"] {
            cx.register_command(Command {
                name: name.to_owned(),
                title: name.to_owned(),
                category: Category::Edit,
                capabilities: Vec::new(),
                params: Vec::new(),
                when: None,
            })?;
        }
        cx.subscribe(&["command-ended"])
    }

    fn on_command(&mut self, cx: &mut Cx<'_>, name: &str, _: Args) -> Result<(), Error> {
        if name == "past.follow" {
            return cx.subscribe(&[plugins::PAST_COMMANDS]);
        }
        let pane = cx.focused_pane().unwrap();
        let line = cx.typed_line(pane)?.expect("a prompt");
        cx.past_commands(pane, &line.before, 10).map(drop)
    }

    fn on_event(&mut self, _: &mut Cx<'_>, events: &[plugins::Event]) -> Result<(), Error> {
        let mut heard = self.0.borrow_mut();
        for event in events {
            match event {
                plugins::Event::PastCommands { commands, .. } => {
                    let lines = commands.iter().map(|past| past.line.clone());
                    heard.found.push(lines.collect());
                }
                plugins::Event::CommandEnded { .. } => heard.ended += 1,
                _ => {}
            }
        }
        Ok(())
    }
}

/// A shell of the token `t` that shows a prompt of `make ` typed, and runs
/// one of `lines` at each line that it reads, of its status, or of no end.
fn prompts(lines: &[(&str, Option<i32>)]) -> Program {
    let mut script = String::from(
        "stty -icanon -echo; m() { printf \"\\033]133;$1;lokyr_token=t\\007\"; }; \
         p() { m A; printf '$ '; m B; printf \"$1\"; }; p 'make '; read line; ",
    );
    for (line, status) in lines {
        script.push_str(&format!(
            "printf '\\r\\n'; p '{line}\\r\\n'; m C; echo out; "
        ));
        if let Some(status) = status {
            script.push_str(&format!("m 'D;{status}'; p 'make '; "));
        }
        script.push_str("read line; ");
    }
    shell(&script)
}

/// What the plugin that keeps what it hears in `heard` finds next.
fn found(fake: &mut Fake, app: &mut App, heard: &Rc<RefCell<Heard>>) -> Vec<String> {
    let before = heard.borrow().found.len();
    command(fake, app, "past.ask");
    run_until(fake, app, |_, _| heard.borrow().found.len() > before);
    heard.borrow().found.last().unwrap().clone()
}

#[test]
fn the_commands_that_ran_are_found_again_in_this_run_and_in_the_next() {
    let base = real_directory("history");
    let state = base.join("state");
    let file = state.join(FILE);
    let heard = Rc::new(RefCell::new(Heard::default()));
    let types = |app: &App, window| {
        let line = app.pane(window).typed_line();
        line.is_some_and(|line| line.before == "make ")
    };
    let started = |program: Program| {
        let mut fake = Fake::default();
        let mut app = app(without_suggestions(), program)
            .with_state(Some(state.clone()))
            .with_plugin("lokyr/past", Box::new(Past(Rc::clone(&heard))));
        fake.start(&mut app);
        let window = fake.windows().next().unwrap();
        fake.send(&mut app, window, WindowEvent::Focused(true));
        let terminal = app.pane(window).terminal();
        terminal.unwrap().set_shell_token(Some("t"));
        run_until(&mut fake, &mut app, |_, app| types(app, window));
        (fake, app, window)
    };
    let (mut fake, mut app, window) = started(prompts(&[
        ("make before", Some(0)),
        ("make test", Some(0)),
        ("make tset", Some(2)),
        (" make secret", Some(0)),
        ("make serve", None),
    ]));
    let next = |fake: &mut Fake, app: &mut App, ended: usize| {
        app.pane(window).text("\n");
        run_until(fake, app, |_, app| {
            heard.borrow().ended == ended && types(app, window)
        });
    };
    // While no plugin follows the commands, none is kept.
    next(&mut fake, &mut app, 1);
    command(&mut fake, &mut app, "past.follow");
    assert_eq!(found(&mut fake, &mut app, &heard), [""; 0]);
    // Those that ran since, but the one that failed and the one that a
    // space hides.
    for ended in 2..5 {
        next(&mut fake, &mut app, ended);
    }
    assert_eq!(found(&mut fake, &mut app, &heard), ["make test"]);
    // One that runs, as the app quits, is found in the next run.
    app.pane(window).text("\n");
    run_until(&mut fake, &mut app, |_, app| {
        let commands = app.pane(window).commands_meeting(-1000, 1000);
        commands.last().is_some_and(|last| last.output.is_some())
            && app.pane(window).typed_line().is_none()
    });
    app.quit(&mut fake);
    let kept = std::fs::read_to_string(&file).unwrap();
    assert!(
        !kept.contains("secret") && !kept.contains("before"),
        "{kept}"
    );
    drop(app);
    let (mut fake, mut app, _) = started(prompts(&[]));
    assert_eq!(
        found(&mut fake, &mut app, &heard),
        ["make serve", "make test"]
    );
    // One forgotten goes, by the user's command.
    let line = Args::from([("line".to_owned(), Value::String("make serve".to_owned()))]);
    app.run(&mut fake, FORGET_COMMAND, line);
    assert_eq!(found(&mut fake, &mut app, &heard), ["make test"]);
    // Every one, once the user confirms it: asked once at a time.
    command(&mut fake, &mut app, CLEAR_HISTORY);
    command(&mut fake, &mut app, CLEAR_HISTORY);
    let [asked] = fake.alerts() else {
        panic!("one question: {:?}", fake.alerts());
    };
    let asked = asked.id;
    fake.answer_alert(&mut app, asked, 1);
    assert_eq!(found(&mut fake, &mut app, &heard), ["make test"]);
    command(&mut fake, &mut app, CLEAR_HISTORY);
    let asked = fake.alerts()[0].id;
    fake.answer_alert(&mut app, asked, 0);
    assert_eq!(found(&mut fake, &mut app, &heard), [""; 0]);
    let kept = std::fs::read_to_string(&file).unwrap();
    assert!(!kept.contains("make"), "{kept}");
    drop(app);
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn a_history_that_cannot_be_written_is_told_in_a_notice() {
    let base = real_directory("history-unwritten");
    let state = base.join("state");
    // A folder in the file's place.
    std::fs::create_dir_all(state.join(FILE)).unwrap();
    let mut fake = Fake::default();
    let mut app = app(Config::default(), quiet()).with_state(Some(state));
    fake.start(&mut app);
    command(&mut fake, &mut app, CLEAR_HISTORY);
    let asked = fake.alerts()[0].id;
    fake.answer_alert(&mut app, asked, 0);
    run_until(&mut fake, &mut app, |_, app| {
        app.diagnostics.shown_diagnostic().is_some_and(|shown| {
            shown
                .text
                .starts_with("The command history cannot be written: ")
        })
    });
    drop(app);
    std::fs::remove_dir_all(base).unwrap();
}
