//! What completes the word at a prompt: found off the main thread, which
//! wakes for it, in the folder of the pane's shell.

use std::cell::RefCell;
use std::rc::Rc;

use lokyr_kernel::commands::{Category, Command};
use lokyr_kernel::plugins::host::{Completion, CompletionKind};
use lokyr_kernel::plugins::{Cx, Plugin};

use super::floating::command;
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
        cx.completions(pane, 10).map(drop)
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
