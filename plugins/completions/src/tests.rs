//! The plugin against the SDK's fake host, whose pane holds the line typed
//! at its prompt, what completes it and the commands run before.

use std::collections::BTreeMap;

use lokyr_plugin_sdk::fake::{FakeHost, snapshot};
use lokyr_plugin_sdk::host::CompletionKind;
use lokyr_plugin_sdk::message::Request;

use super::*;

/// The plugin's name, as its calls give it.
const NAME: &str = "lokyr/completions";

/// The pane of the tests, the focused one.
const PANE: PaneId = PaneId(1);

/// The row of its prompt.
const ROW: i64 = 7;

/// The columns of its prompt before the line.
const PROMPT: usize = 2;

/// A plugin and its host, whose pane shows a prompt.
struct At {
    host: FakeHost,
    plugin: Completions,
}

/// A host of a pane at an empty prompt, and the plugin of the setting
/// `as_you_type`, activated.
fn at(as_you_type: &str) -> At {
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    let mut plugin = Completions::default();
    host.set_config(config(as_you_type, false));
    host.pane(PANE);
    host.focus(Some(PANE));
    host.activate(&mut plugin).unwrap();
    let mut at = At { host, plugin };
    at.told("", "");
    at.host.take_done();
    at
}

/// The config's section of `as_you_type`, of Tab in zsh's place or not.
fn config(as_you_type: &str, replaces_tab: bool) -> Data {
    Data::Map(BTreeMap::from([
        ("as-you-type".to_owned(), Data::Text(as_you_type.to_owned())),
        ("replace-zsh-tab".to_owned(), Data::Boolean(replaces_tab)),
    ]))
}

/// A name of `kind` that types `insert`.
fn name(kind: CompletionKind, name: &str, insert: &str) -> Completion {
    Completion {
        kind,
        name: name.to_owned(),
        erase: 0,
        insert: insert.to_owned(),
        goes_on: kind == CompletionKind::Folder,
        description: None,
    }
}

/// A command's.
fn command(text: &str, insert: &str) -> Completion {
    name(CompletionKind::Command, text, insert)
}

/// A file's.
fn file(text: &str, insert: &str) -> Completion {
    name(CompletionKind::File, text, insert)
}

/// A folder's.
fn folder(text: &str, insert: &str) -> Completion {
    name(CompletionKind::Folder, text, insert)
}

/// An option's or an argument's, of what the shell tells of it.
fn told_of(text: &str, insert: &str, description: Option<&str>) -> Completion {
    let kind = if text.starts_with('-') {
        CompletionKind::Option
    } else {
        CompletionKind::Argument
    };
    Completion {
        goes_on: insert.ends_with('='),
        description: description.map(str::to_owned),
        ..name(kind, text, insert)
    }
}

impl At {
    /// What the pane's shell itself completes the next line with.
    fn shell_tells(&mut self, completions: &[Completion]) -> &mut Self {
        self.host.pane(PANE).shell_completions = completions.to_vec();
        self
    }

    /// How the shell was asked since the last look, of each ask of the
    /// host's.
    fn asks(&mut self) -> Vec<AskShell> {
        self.host
            .take_reads()
            .into_iter()
            .filter_map(|read| match read {
                Request::Completions { shell, .. } => Some(shell),
                _ => None,
            })
            .collect()
    }

    /// Gives the look under way what the host found for `line`, by hand,
    /// and whether the shell has still to tell its own; no command run
    /// before.
    fn comes(&mut self, line: &str, completions: &[Completion], pending: bool) -> &mut Self {
        let look = self.plugin.look.as_ref().unwrap();
        let Asked::Waits(id) = look.names else {
            panic!("{look:?}");
        };
        let mut events = vec![Event::Completions {
            id,
            pane: PANE,
            line: line.to_owned(),
            command: false,
            start: line.rfind(' ').unwrap() + 1,
            cell: Some((5, ROW)),
            completions: completions.to_vec(),
            complete: true,
            pending,
        }];
        if let Asked::Waits(id) = look.past {
            events.push(Event::PastCommands {
                id,
                pane: PANE,
                commands: Vec::new(),
            });
        }
        self.host.events(&mut self.plugin, &events).unwrap();
        self
    }

    /// What the host finds that completes the next line.
    fn finds(&mut self, completions: &[Completion]) -> &mut Self {
        self.host.pane(PANE).completions = completions.to_vec();
        self
    }

    /// The commands run before, the first the one to suggest.
    fn ran(&mut self, lines: &[&str]) -> &mut Self {
        self.host.pane(PANE).past_commands = lines
            .iter()
            .map(|line| PastCommand {
                line: (*line).to_owned(),
                here: true,
                time: None,
            })
            .collect();
        self
    }

    /// Puts `before` and `after` the cursor at the prompt, and tells the
    /// plugin of it, its answers not given yet.
    fn told(&mut self, before: &str, after: &str) -> &mut Self {
        self.line(TypedLine {
            before: before.to_owned(),
            after: after.to_owned(),
            suggested: false,
            below: false,
            host: None,
        })
    }

    /// The line `before` with the cursor at its end, after which the shell
    /// itself suggests `after`, and what the plugin asks for answered.
    fn suggested(&mut self, before: &str, after: &str) -> &mut Self {
        self.line(TypedLine {
            before: before.to_owned(),
            after: after.to_owned(),
            suggested: true,
            below: false,
            host: None,
        })
        .answered()
    }

    /// Puts `line` at the prompt, and tells the plugin of it.
    fn line(&mut self, line: TypedLine) -> &mut Self {
        let column = PROMPT + line.before.chars().count();
        let pane = self.host.pane(PANE);
        pane.cursor = (u16::try_from(column).unwrap(), ROW);
        pane.typed_line = Some(line.clone());
        let changed = Event::LineChanged {
            pane: PANE,
            line: Some(line),
        };
        self.host.events(&mut self.plugin, &[changed]).unwrap();
        self
    }

    /// Gives the plugin what it asked for.
    fn answered(&mut self) -> &mut Self {
        self.host.deliver(&mut self.plugin).unwrap();
        self
    }

    /// Types `before`, with the answers that come of it.
    fn typed(&mut self, before: &str) -> &mut Self {
        self.told(before, "").answered()
    }

    /// Runs the plugin's command `name` of the argument `argument`.
    fn run(&mut self, name: &str, argument: Option<(&str, Value)>) -> &mut Self {
        let args = argument
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect();
        self.host.run_command(&mut self.plugin, name, args).unwrap();
        self
    }

    /// ⌃Space, with the answers that come of it.
    fn key(&mut self) -> &mut Self {
        self.run(SHOW, None).answered()
    }

    /// ↓, or ↑ of a number below zero, as many times.
    fn arrow(&mut self, by: i64) -> &mut Self {
        self.run(MOVE, Some(("delta", Value::Integer(by))))
    }

    /// Tab at zsh's prompt, as the config gives it to the plugin, with the
    /// answers that come of it.
    fn zsh_tab(&mut self) -> &mut Self {
        self.run(COMPLETE, None).answered()
    }

    /// The texts that the plugin gave the shell since the last look, as the
    /// user's keys reach it, and those that it completed.
    fn typed_out(&mut self) -> (Vec<String>, Vec<String>) {
        let (mut keys, mut completed) = (Vec::new(), Vec::new());
        for done in self.host.take_done() {
            match done {
                Request::SendTextBroadcast { pane: PANE, text } => keys.push(text),
                Request::CompleteLine { insert, .. } => completed.push(insert),
                _ => {}
            }
        }
        (keys, completed)
    }

    /// Return.
    fn enter(&mut self) -> &mut Self {
        self.run(INSERT, None)
    }

    /// Tab.
    fn tab(&mut self) -> &mut Self {
        self.run(INSERT, Some(("goes-on", Value::Boolean(true))))
    }

    /// The popup's items as it shows them, a `>` before the selected one
    /// and a `#` before a heading; none of a popup that does not show.
    fn shown(&mut self) -> Option<Vec<String>> {
        if !self.host.panels().contains_key(&PanelId::from(POPUP)) {
            assert!(self.plugin.popup.is_none(), "a popup of no panel");
            return None;
        }
        let view = ViewId::Panel(PanelId::from(POPUP));
        let tree = self.host.render(&mut self.plugin, &view).unwrap();
        let lokyr_plugin_sdk::view::Kind::List(list) = &tree.children[0].kind else {
            panic!("no list in {}", snapshot(&tree));
        };
        let selected = self.plugin.popup.as_ref().unwrap().selected;
        assert_eq!(list.unselected, selected.is_none());
        Some(
            list.items
                .iter()
                .enumerate()
                .map(|(at, item)| {
                    // Past its icon, its description after it.
                    let text = item.texts[usize::from(!item.heading)..].join(" ");
                    let text = text.trim_end();
                    if item.heading {
                        format!("# {text}")
                    } else if selected == Some(at) {
                        format!("> {text}")
                    } else {
                        format!("  {text}")
                    }
                })
                .collect(),
        )
    }

    /// What the plugin typed since the last look: the line that it
    /// completed, the characters erased and those typed.
    fn inserted(&mut self) -> Vec<(String, usize, String)> {
        self.host
            .take_done()
            .into_iter()
            .filter_map(|done| match done {
                Request::CompleteLine {
                    line,
                    erase,
                    insert,
                    ..
                } => Some((line, erase, insert)),
                _ => None,
            })
            .collect()
    }

    /// The cell that the popup shows under.
    fn cell(&self) -> (u16, i64) {
        match self.host.panels()[&PanelId::from(POPUP)].anchor {
            Anchor::Cell {
                pane: PANE,
                column,
                row,
            } => (column, row),
            ref anchor => panic!("{anchor:?}"),
        }
    }
}

/// The texts of `items`, as [`At::shown`] tells them.
fn items<const N: usize>(items: [&str; N]) -> Option<Vec<String>> {
    Some(items.iter().map(|&item| item.to_owned()).collect())
}

/// What an insertion of `insert` after `line` is, as [`At::inserted`]
/// tells it.
fn after(line: &str, insert: &str) -> Vec<(String, usize, String)> {
    vec![(line.to_owned(), 0, insert.to_owned())]
}

#[test]
fn the_key_opens_the_names_and_the_history_under_the_word() {
    let mut at = at("never");
    at.finds(&[file("ab.txt", ".txt"), folder("abc", "c/")])
        .ran(&["ls ab --all", "make"])
        .typed("ls ab");
    // Typing opens nothing.
    assert_eq!(at.shown(), None);
    at.key();
    assert_eq!(
        at.shown(),
        items(["> ab.txt", "  abc/", "# History", "  ls ab --all"])
    );
    assert_eq!(at.cell(), (5, ROW));
    let options = &at.host.panels()[&PanelId::from(POPUP)];
    assert_eq!((options.role, options.close_outside), (Role::Overlay, true));
    assert!(!options.takes_keys && !options.close_typing);
    // The selection is the host's too, whose context the keys take.
    let selected =
        at.host.take_done().into_iter().any(
            |done| matches!(done, Request::Select { key, item: 0, .. } if key.0 == popup::LIST),
        );
    assert!(selected);
    // The key again closes it.
    at.key();
    assert_eq!(at.shown(), None);
    // The commands alone, as of no names, with no heading.
    at.finds(&[]).key();
    assert_eq!(at.shown(), items(["> ls ab --all"]));
}

#[test]
fn the_view_is_a_menu_of_icons_and_of_the_terminals_font() {
    let mut at = at("never");
    at.finds(&[
        command("make", "ke"),
        folder("maps", "ps/"),
        file("main.rs", "in.rs"),
    ])
    .ran(&["ma"])
    .ran(&["make all"])
    .typed("ma")
    .key();
    let view = ViewId::Panel(PanelId::from(POPUP));
    let tree = at.host.render(&mut at.plugin, &view).unwrap();
    let lokyr_plugin_sdk::view::Kind::List(list) = &tree.children[0].kind else {
        panic!("{}", snapshot(&tree));
    };
    let icons: Vec<&str> = list
        .items
        .iter()
        .map(|item| item.texts[0].as_str())
        .collect();
    assert_eq!(icons, ["terminal", "folder", "file", "History", "history"]);
    assert!(list.menu);
    // Its height is of its rows, and of eight at most, and its width of its
    // texts, within its bounds.
    let sizes = |at: &mut At| {
        let tree = at.host.render(&mut at.plugin, &view).unwrap();
        (tree.layout.width, tree.children[0].layout.height)
    };
    use lokyr_plugin_sdk::view::Length;
    assert_eq!(
        sizes(&mut at),
        (Length::Points(220.0), Length::Points(5.0 * 26.0))
    );
    let long = "a".repeat(200);
    let many: Vec<Completion> = (0..20)
        .map(|at| file(&format!("{at}{long}"), "x"))
        .collect();
    at.finds(&many).ran(&[]).typed("cat ").key();
    assert_eq!(
        sizes(&mut at),
        (Length::Points(480.0), Length::Points(8.0 * 26.0))
    );
}

#[test]
fn the_popup_grows_with_the_terminals_text() {
    use lokyr_plugin_sdk::view::{Kind, Length};
    let view = ViewId::Panel(PanelId::from(POPUP));
    // The height of a row, the list's, the names' column's width and the
    // popup's, over a text of `size` points.
    let look = |size: f32| {
        let mut at = at("never");
        at.host.set_font_size(size);
        at.shell_tells(&[
            told_of("--exec-path", "--exec-path", Some("the folder of programs")),
            told_of("-C", "-C", None),
        ])
        .typed("git ")
        .key();
        let tree = at.host.render(&mut at.plugin, &view).unwrap();
        let Kind::List(list) = &tree.children[0].kind else {
            panic!("{}", snapshot(&tree));
        };
        let of = |length| match length {
            Length::Points(points) => points,
            other => panic!("{other:?}"),
        };
        let row = list.row_height.unwrap();
        let height = of(tree.children[0].layout.height);
        assert_eq!(height, 2.0 * row);
        let names = of(list.row.children[1].layout.min_width);
        (row, names.round(), of(tree.layout.width).round())
    };
    assert_eq!(look(13.0), (26.0, 88.0, 314.0));
    // Of a line of the text and the same room about it, and of its
    // characters.
    assert_eq!(look(18.0), (33.0, 122.0, 348.0));
    // A small text leaves the rows the room of the interface's.
    assert_eq!(look(8.0), (26.0, 88.0, 314.0));
}

#[test]
fn the_arrows_go_round_and_pass_the_heading_by() {
    let mut at = at("never");
    at.finds(&[file("a", "a"), file("b", "b")])
        .ran(&["cat x", "cat y"])
        .typed("cat ")
        .key();
    let selected = |at: &mut At| {
        let shown = at.shown().unwrap();
        shown
            .iter()
            .find_map(|item| item.strip_prefix("> ").map(str::to_owned))
            .unwrap()
    };
    let mut passed = Vec::new();
    for _ in 0..4 {
        at.arrow(1);
        passed.push(selected(&mut at));
    }
    assert_eq!(passed, ["b", "cat x", "cat y", "a"]);
    passed.clear();
    for _ in 0..4 {
        at.arrow(-1);
        passed.push(selected(&mut at));
    }
    assert_eq!(passed, ["cat y", "cat x", "b", "a"]);
    // Many at once, no more than once round.
    at.arrow(i64::MAX);
    assert_eq!(selected(&mut at), "b");
    // Of no popup, nothing.
    at.run(CLOSE, None).arrow(1).enter().tab();
    assert_eq!(at.inserted(), []);
}

#[test]
fn return_inserts_the_selected_item_and_closes() {
    let mut at = at("never");
    at.finds(&[file("ab.txt", ".txt"), folder("abc", "c/")])
        .typed("ls ab")
        .key()
        .arrow(1)
        .enter();
    assert_eq!(at.inserted(), after("ls ab", "c/"));
    assert_eq!(at.shown(), None);
    // The line that comes of it opens nothing.
    at.typed("ls abc").typed("ls abc/");
    assert_eq!(at.shown(), None);
    // A word that ends gets a space, at the line's end alone.
    at.finds(&[file("ab.txt", ".txt")])
        .typed("ls ab")
        .key()
        .enter();
    assert_eq!(at.inserted(), after("ls ab", ".txt "));
    at.told("ls ab", " | wc").key().enter();
    assert_eq!(at.inserted(), after("ls ab", ".txt"));
    at.typed("ls abc/");
    // A command run before types what the line lacks of it.
    at.finds(&[]).ran(&["ls abc/ -l"]).key().enter();
    assert_eq!(at.inserted(), after("ls abc/", " -l"));
    // A name of another case erases what was typed of it.
    let mut other = folder("Desktop", "Desktop/");
    other.erase = 2;
    at.finds(&[other]).typed("cd de").key().enter();
    assert_eq!(
        at.inserted(),
        [("cd de".to_owned(), 2, "Desktop/".to_owned())]
    );
}

#[test]
fn tab_types_a_space_after_a_name_and_goes_on_into_a_folder() {
    let mut at = at("never");
    at.finds(&[command("make", "ke")]).typed("ma").key().tab();
    assert_eq!(at.inserted(), after("ma", "ke "));
    assert_eq!(at.shown(), None);
    // Before some text, no space.
    at.finds(&[file("ab.txt", ".txt")])
        .told("ls ab", " | wc")
        .key()
        .tab();
    assert_eq!(at.inserted(), after("ls ab", ".txt"));
    // Nor after a command run before.
    at.finds(&[]).ran(&["ls -l"]).typed("ls ").key().tab();
    assert_eq!(at.inserted(), after("ls ", "-l"));
    // Into a folder, the popup stays until the folder's names come, under
    // the new word, of none selected, so that Return runs the line.
    at.finds(&[folder("src", "rc/")])
        .ran(&[])
        .typed("ls s")
        .key()
        .tab();
    assert_eq!(at.inserted(), after("ls s", "rc/"));
    at.told("ls sr", "");
    assert_eq!(at.shown(), items(["> src/"]));
    at.finds(&[file("lib.rs", "lib.rs"), file("tests.rs", "tests.rs")])
        .told("ls src/", "")
        .answered();
    assert_eq!(at.shown(), items(["  lib.rs", "  tests.rs"]));
    assert_eq!(at.cell(), (9, ROW));
    // The closing of the one before left it alone.
    at.answered();
    assert!(at.shown().is_some());
    // Tab again takes the first.
    at.tab();
    assert_eq!(at.inserted(), after("ls src/", "lib.rs "));
}

#[test]
fn a_folder_of_nothing_closes_the_popup() {
    let mut at = at("never");
    at.finds(&[folder("empty", "mpty/")]).typed("cd e").key();
    at.tab()
        .finds(&[])
        .ran(&["cd empty/ && ls"])
        .typed("cd empty/");
    assert_eq!(at.shown(), None);
    // Nor does it tell that it found none, as nobody asked.
    assert!(at.host.panels().is_empty());
}

#[test]
fn typing_on_narrows_the_popup_down_in_its_place() {
    let mut at = at("never");
    at.finds(&[file("aa", "a"), file("ab", "b"), file("abc", "bc")])
        .typed("ls a")
        .key()
        .arrow(2);
    assert_eq!(at.shown(), items(["  aa", "  ab", "> abc"]));
    at.host.take_done();
    // Until its items come, those before stay.
    at.finds(&[file("abc", "c"), file("abd", "d")])
        .told("ls ab", "");
    assert_eq!(at.shown(), items(["  aa", "  ab", "> abc"]));
    at.answered();
    // The one that the user chose stays chosen.
    assert_eq!(at.shown(), items(["> abc", "  abd"]));
    let done = at.host.take_done();
    let moved = |done: &Request| matches!(done, Request::OpenPanel { .. } | Request::ClosePanel(_));
    assert!(!done.iter().any(moved), "{done:?}");
    // Once it goes, the first.
    at.finds(&[file("abd", "")]).typed("ls abd");
    assert_eq!(at.shown(), items(["> abd"]));
    // Back to the word's start, all of them.
    at.finds(&[file("aa", "aa"), file("b", "b")]).typed("ls ");
    assert_eq!(at.shown(), items(["> aa", "  b"]));
    // Past it, and the popup closes.
    at.typed("ls");
    assert_eq!(at.shown(), None);
}

#[test]
fn the_popup_follows_its_prompt() {
    let mut at = at("never");
    at.finds(&[file("ab", "b"), file("ac", "c")])
        .typed("ls a")
        .key()
        .arrow(1);
    let (column, row) = at.cell();
    let shown = at.shown();
    // The same line, whose prompt went to the screen's first row, as ⌃L
    // has it, and back: the popup, of the item selected, under it.
    for to in [0, ROW] {
        let line = at.host.pane(PANE).typed_line.clone();
        at.host.pane(PANE).cursor.1 = to;
        let changed = Event::LineChanged { pane: PANE, line };
        at.host.events(&mut at.plugin, &[changed]).unwrap();
        assert_eq!(at.cell(), (column, row - ROW + to));
        assert_eq!(at.shown(), shown);
    }
    at.enter();
    assert_eq!(at.inserted(), after("ls a", "c "));
}

#[test]
fn the_popup_closes_with_its_word() {
    // The word ended: of a space, but one that the shell reads as its own.
    let mut at = at("never");
    at.finds(&[file("a b", "\\ b")]).typed("ls a").key();
    at.typed("ls a\\ ");
    assert!(at.shown().is_some());
    at.told("ls a ", "");
    assert_eq!(at.shown(), None);
    at.answered();
    assert_eq!(at.shown(), None);
    // Another line, as of the shell's history.
    at.typed("ls a").key();
    assert!(at.shown().is_some());
    at.typed("make");
    assert_eq!(at.shown(), None);
    // Lines that the shell shows under it.
    at.typed("ls a").key();
    at.line(TypedLine {
        before: "ls a".to_owned(),
        after: String::new(),
        suggested: false,
        below: true,
        host: None,
    });
    assert_eq!(at.shown(), None);
    // The command that runs.
    at.typed("ls a").key();
    assert!(at.shown().is_some());
    let ended = Event::LineChanged {
        pane: PANE,
        line: None,
    };
    at.host.events(&mut at.plugin, &[ended]).unwrap();
    assert_eq!(at.shown(), None);
    assert!(at.plugin.lines.is_empty() && at.plugin.look.is_none());
}

#[test]
fn a_history_alone_goes_on_over_the_words() {
    let mut at = at("never");
    at.ran(&["git status", "git stash", "git log"])
        .typed("git")
        .key();
    assert_eq!(
        at.shown(),
        items(["> git status", "  git stash", "  git log"])
    );
    at.typed("git ").typed("git s");
    assert_eq!(at.shown(), items(["> git status", "  git stash"]));
    at.enter();
    assert_eq!(at.inserted(), after("git s", "tatus"));
    // Of an empty line, the latest commands.
    at.typed("").key();
    assert_eq!(
        at.shown(),
        items(["> git status", "  git stash", "  git log"])
    );
}

#[test]
fn nothing_found_is_told_for_a_while() {
    let mut at = at("never");
    let shows = |at: &At| at.host.panels().contains_key(&PanelId::from(NOTHING));
    at.typed("xyz").key();
    assert!(shows(&at) && at.shown().is_none());
    let view = ViewId::Panel(PanelId::from(NOTHING));
    let tree = at.host.render(&mut at.plugin, &view).unwrap();
    assert!(snapshot(&tree).contains("No Completions"));
    let options = &at.host.panels()[&PanelId::from(NOTHING)];
    assert_eq!(options.anchor, Anchor::Cursor(PANE));
    assert!(options.close_typing && options.role == Role::Tooltip);
    // The key again holds it for as long again.
    at.host.advance(Duration::from_millis(1500));
    at.answered().key();
    at.host.advance(Duration::from_millis(1500));
    at.answered();
    assert!(shows(&at));
    at.host.advance(Duration::from_millis(500));
    at.answered();
    assert!(!shows(&at));
    assert!(at.host.timers().is_empty());
    // One that a key typed closes lets its timer go.
    at.key();
    assert!(shows(&at));
    at.host.close_panel(&PanelId::from(NOTHING));
    at.answered();
    assert!(at.host.timers().is_empty());
    at.key();
    assert!(shows(&at));
}

#[test]
fn a_command_typed_after_a_space_looks_for_no_history() {
    let mut at = at("never");
    at.ran(&[" ls -l"]).typed(" ls").key();
    assert_eq!(at.shown(), None);
    // Nor a word in the middle of the line.
    at.ran(&["ls -l"]).told("ls", " -a").key();
    assert_eq!(at.shown(), None);
}

#[test]
fn a_line_of_another_machine_or_of_no_prompt_shows_nothing() {
    let mut at = at("always");
    at.finds(&[command("ls", "s")]).ran(&["ls -l"]);
    let remote = TypedLine {
        before: "l".to_owned(),
        after: String::new(),
        suggested: false,
        below: false,
        host: Some("mini".to_owned()),
    };
    at.line(remote).answered();
    assert_eq!(at.shown(), None);
    at.host.pane(PANE).typed_line = None;
    at.key();
    assert_eq!(at.shown(), None);
    assert!(at.host.panels().contains_key(&PanelId::from(NOTHING)));
}

#[test]
fn typing_opens_it_with_no_item_selected_where_the_config_says() {
    let mut at = at("always");
    at.finds(&[command("make", "ake")])
        .ran(&["make all"])
        .typed("m");
    assert_eq!(at.shown(), items(["  make", "# History", "  make all"]));
    // Tab takes the first, whose line opens it no more.
    at.tab();
    assert_eq!(at.inserted(), after("m", "ake "));
    at.finds(&[file("a.txt", "a.txt")]).typed("make ");
    assert_eq!(at.shown(), None);
    // The next word opens it anew; ↓ selects its first item.
    at.finds(&[file("a.txt", ".txt")]).ran(&[]).typed("make a");
    assert_eq!(at.shown(), items(["  a.txt"]));
    at.arrow(1);
    assert_eq!(at.shown(), items(["> a.txt"]));
    at.enter();
    assert_eq!(at.inserted(), after("make a", ".txt "));
    at.typed("make a.txt ");
    assert_eq!(at.shown(), None);
    // ⌃Space makes one that typing opened the key's: its first item
    // selected, then closed.
    at.typed("make ").typed("make b");
    assert_eq!(at.shown(), items(["  a.txt"]));
    at.run(SHOW, None);
    assert_eq!(at.shown(), items(["> a.txt"]));
    at.run(SHOW, None);
    assert_eq!(at.shown(), None);
}

#[test]
fn typing_opens_it_for_the_parameters_alone_where_the_config_says() {
    let mut at = at("parameters");
    at.finds(&[command("make", "ake")]).typed("m");
    assert_eq!(at.shown(), None);
    // The key, for the command's name too.
    at.key();
    assert_eq!(at.shown(), items(["> make"]));
    at.run(CLOSE, None);
    at.finds(&[file("ab", "b")]).typed("ls ").typed("ls a");
    assert_eq!(at.shown(), items(["  ab"]));
    // Of the commands run before alone, none.
    at.finds(&[]).ran(&["ls abc"]).typed("ls ab");
    assert_eq!(at.shown(), None);
    // The config's change, at once.
    at.host.set_config(Data::Map(BTreeMap::from([(
        "as-you-type".to_owned(),
        Data::Text("never".to_owned()),
    )])));
    at.finds(&[file("x", "")])
        .answered()
        .typed("ls ")
        .typed("ls x");
    assert_eq!(at.shown(), None);
}

#[test]
fn typing_opens_it_for_keys_alone_at_the_lines_end() {
    let mut at = at("always");
    at.finds(&[file("x", "x")]);
    // A line of the shell's history, or a paste.
    at.typed("ls abc");
    assert_eq!(at.shown(), None);
    // A character erased.
    at.typed("ls ab");
    assert_eq!(at.shown(), None);
    // One typed before some text.
    at.told("ls abc", "d").answered();
    assert_eq!(at.shown(), None);
    // A space.
    at.typed("ls").typed("ls ");
    assert_eq!(at.shown(), None);
    // Two keys at once.
    at.typed("ls ab");
    assert!(at.shown().is_some());
    // The word erased, it goes.
    at.typed("ls ");
    assert_eq!(at.shown(), None);
    // But a folder's, whose names are all it shows then.
    at.typed("ls a")
        .typed("ls a/")
        .typed("ls a/b")
        .typed("ls a/");
    assert!(at.shown().is_some());
    // Another pane's, which has no keyboard, opens none.
    at.typed("ls");
    at.host.pane(PaneId(2));
    at.host.focus(Some(PaneId(2)));
    at.typed("ls ").typed("ls a");
    assert_eq!(at.shown(), None);
}

#[test]
fn a_popup_that_the_user_closed_stays_closed_for_its_word() {
    let mut at = at("always");
    at.finds(&[file("x", "x")]).typed("ls ").typed("ls a");
    assert!(at.shown().is_some());
    at.run(CLOSE, None).typed("ls ab").typed("ls abc");
    assert_eq!(at.shown(), None);
    // Its next part opens it.
    at.typed("ls abc/");
    assert!(at.shown().is_some());
    // A click outside it closes it as Escape does.
    at.host.close_panel(&PanelId::from(POPUP));
    at.answered();
    assert_eq!(at.shown(), None);
    at.typed("ls abc/d");
    assert_eq!(at.shown(), None);
    // The next word does, and the next line.
    at.typed("ls abc/d ").typed("ls abc/d e");
    assert!(at.shown().is_some());
    at.run(CLOSE, None);
    let ended = Event::LineChanged {
        pane: PANE,
        line: None,
    };
    at.host.events(&mut at.plugin, &[ended]).unwrap();
    at.typed("").typed("l");
    assert!(at.shown().is_some());
}

#[test]
fn the_popup_goes_as_its_pane_loses_the_keyboard() {
    let mut at = at("never");
    at.finds(&[file("x", "x")]).typed("ls ").key();
    assert!(at.shown().is_some());
    at.host.pane(PaneId(2));
    // Another pane's line changes nothing of it.
    let other = Event::LineChanged {
        pane: PaneId(2),
        line: None,
    };
    at.host.events(&mut at.plugin, &[other]).unwrap();
    assert!(at.shown().is_some());
    let focused = |pane| {
        Event::Workspace(WorkspaceEvent::PaneFocused {
            pane,
            tab: lokyr_plugin_sdk::host::TabId(1),
        })
    };
    at.host.events(&mut at.plugin, &[focused(PANE)]).unwrap();
    assert!(at.shown().is_some());
    at.host.focus(Some(PaneId(2)));
    at.host
        .events(&mut at.plugin, &[focused(PaneId(2))])
        .unwrap();
    assert_eq!(at.shown(), None);
    // A look under way of it too.
    at.host.focus(Some(PANE));
    at.run(SHOW, None);
    at.host.focus(Some(PaneId(2)));
    at.host
        .events(&mut at.plugin, &[focused(PaneId(2))])
        .unwrap();
    at.answered();
    assert_eq!(at.shown(), None);
    // And a pane that closes.
    at.host.focus(Some(PANE));
    at.key();
    assert!(at.shown().is_some());
    let closed = Event::Workspace(WorkspaceEvent::PaneClosed {
        pane: PANE,
        tab: lokyr_plugin_sdk::host::TabId(1),
    });
    at.host.events(&mut at.plugin, &[closed]).unwrap();
    assert_eq!(at.shown(), None);
    assert!(at.plugin.lines.is_empty());
}

#[test]
fn a_line_typed_on_before_its_items_come_is_looked_at_again() {
    let mut at = at("never");
    at.finds(&[file("ab", "b")]).typed("ls a");
    at.run(SHOW, None);
    at.finds(&[file("abc", "c")]).told("ls ab", "").answered();
    assert_eq!(at.shown(), items(["> abc"]));
    // Of another line by now, whose completions are on their way, an item
    // types nothing, and the popup waits.
    at.host.pane(PANE).typed_line.as_mut().unwrap().before = "ls abx".to_owned();
    at.host.take_done();
    at.enter();
    assert_eq!(at.inserted(), []);
    assert!(at.shown().is_some());
    // One typed back to the popup's line leaves the look between.
    at.finds(&[])
        .told("ls abx", "")
        .told("ls ab", "")
        .answered();
    assert_eq!(at.shown(), items(["> abc"]));
}

#[test]
fn a_click_inserts_an_item() {
    let mut at = at("always");
    at.finds(&[file("ab", "b"), file("ac", "c")])
        .typed("ls ")
        .typed("ls a");
    let on = |kind| UiEvent {
        view: ViewId::Panel(PanelId::from(POPUP)),
        key: popup::LIST.into(),
        kind,
    };
    at.host
        .ui_event(&mut at.plugin, &on(UiEventKind::Activate { item: 1 }))
        .unwrap();
    assert_eq!(at.inserted(), after("ls a", "c "));
    assert_eq!(at.shown(), None);
}

#[test]
fn a_long_words_popup_goes_under_the_cursors_row() {
    let mut at = at("never");
    at.finds(&[file("ab", "b")]).typed("ls a");
    // The line wraps after the word's start.
    let took = at.plugin.look.is_none();
    assert!(took);
    at.run(SHOW, None);
    at.host.pane(PANE).cursor = (1, ROW + 1);
    at.answered();
    assert_eq!(at.cell(), (5, ROW + 1));
}

#[test]
fn a_prompt_drawn_again_as_the_host_looks_keeps_the_popup() {
    let mut at = at("never");
    // What the host found for the look under way, of no cell.
    let untold = |at: &mut At, line: &str| {
        let look = at.plugin.look.as_ref().unwrap();
        let (Asked::Waits(names), Asked::Waits(past)) = (&look.names, &look.past) else {
            panic!("{look:?}");
        };
        let answers = [
            Event::Completions {
                id: *names,
                pane: PANE,
                line: line.to_owned(),
                command: false,
                start: 3,
                cell: None,
                completions: at.host.pane(PANE).completions.clone(),
                complete: true,
                pending: false,
            },
            Event::PastCommands {
                id: *past,
                pane: PANE,
                commands: Vec::new(),
            },
        ];
        at.host.events(&mut at.plugin, &answers).unwrap();
    };
    at.finds(&[file("ab", "b")]).typed("ls a");
    at.run(SHOW, None);
    untold(&mut at, "ls a");
    assert_eq!(at.shown(), items(["> ab"]));
    // Under the cursor, as none is told.
    assert_eq!(at.cell(), (6, ROW));
    at.finds(&[file("abc", "c")]).told("ls ab", "");
    untold(&mut at, "ls ab");
    assert_eq!(at.shown(), items(["> abc"]));
    assert_eq!(at.cell(), (6, ROW));
}

#[test]
fn a_key_asks_the_shell_and_typing_alone_never_does() {
    let mut at = at("always");
    at.finds(&[file("add", "dd")])
        .shell_tells(&[
            told_of("add", "dd", Some("a file")),
            told_of("am", "m", None),
        ])
        .typed("git ")
        .typed("git a");
    assert_eq!(at.shown(), items(["  add"]));
    at.typed("git ad");
    let asks = at.asks();
    assert!(!asks.is_empty() && asks.iter().all(|ask| *ask == AskShell::Never));
    // The key asks it for the popup that typing opened, at once of what
    // shows.
    at.run(SHOW, None);
    assert_eq!(at.asks(), [AskShell::Now]);
    assert_eq!(at.shown(), items(["> add"]));
    at.answered();
    assert_eq!(at.shown(), items(["> add a file", "  am"]));
    // Then typing goes on from what it told.
    at.typed("git add").typed("git ad");
    assert_eq!(at.asks(), [AskShell::Again, AskShell::Again]);
    // The next popup of typing asks it nothing.
    at.run(CLOSE, None).typed("git add ").typed("git add n");
    let asks = at.asks();
    assert!(!asks.is_empty() && asks.iter().all(|ask| *ask == AskShell::Never));
    // A key's asks it from the start.
    at.run(CLOSE, None).key();
    assert_eq!(at.asks(), [AskShell::Now]);
}

#[test]
fn tab_ends_an_option_with_a_space_and_goes_on_into_one_of_a_value() {
    let mut at = at("never");
    at.shell_tells(&[
        told_of("--amend", "amend", Some("amend the last commit")),
        told_of("--author", "author=", Some("override the author")),
    ])
    .typed("git commit --")
    .key()
    .tab();
    assert_eq!(at.inserted(), after("git commit --", "amend "));
    assert_eq!(at.shown(), None);
    at.typed("git commit --").key().arrow(1).tab();
    assert_eq!(at.inserted(), after("git commit --", "author="));
    at.asks();
    // Its values are another word's, of which the shell is asked anew.
    at.shell_tells(&[told_of("Ada", "Ada", None)])
        .typed("git commit --author=");
    assert_eq!(at.asks(), [AskShell::Now]);
    assert_eq!(at.shown(), items(["  Ada"]));
    // One that typing alone opened goes on without it.
    let mut at = self::at("always");
    at.finds(&[folder("src", "rc/")]).typed("ls ").typed("ls s");
    at.asks();
    at.tab().typed("ls src/");
    assert_eq!(at.asks(), [AskShell::Never]);
}

#[test]
fn the_shell_s_names_take_the_place_of_those_that_showed_while_it_looked() {
    let mut at = at("never");
    let own = [file("ab", "b"), file("ac", "c")];
    let told = [
        told_of("ab", "b", None),
        told_of("ad", "d", Some("another")),
        file("ac", "c"),
    ];
    at.typed("x a").run(SHOW, None);
    at.comes("x a", &own, true);
    assert_eq!(at.shown(), items(["> ab", "  ac"]));
    // The item that the user chose meanwhile stays chosen.
    at.arrow(1).comes("x a", &told, false);
    assert_eq!(at.shown(), items(["  ab", "  ad another", "> ac"]));
    assert!(at.plugin.look.is_none());
    // Typed on before the shell told: what comes is of the new line alone.
    at.run(CLOSE, None).run(SHOW, None);
    at.comes("x a", &own, true).told("x ab", "");
    at.comes("x ab", &[told_of("abc", "c", None)], false);
    assert_eq!(at.shown(), items(["> abc"]));
    // Typed on and back, the shell is waited for still.
    at.typed("x a").run(CLOSE, None).run(SHOW, None);
    at.comes("x a", &own, true).told("x ab", "").told("x a", "");
    assert!(at.plugin.look.is_some());
    at.comes("x a", &told[..1], false);
    assert_eq!(at.shown(), items(["> ab"]));
    // Found nothing yet, then nothing at all, which is told then alone.
    at.run(CLOSE, None).run(SHOW, None);
    at.comes("x a", &[], true);
    let nothing = |at: &At| at.host.panels().contains_key(&PanelId::from(NOTHING));
    assert!(at.shown().is_none() && !nothing(&at));
    at.comes("x a", &[], false);
    assert!(at.shown().is_none() && nothing(&at));
    // An inserted item leaves the shell's answer.
    at.typed("x a").run(CLOSE, None).run(SHOW, None);
    at.comes("x a", &own, true).enter();
    assert!(at.plugin.look.is_none() && at.shown().is_none());
}

/// The Tab that went to the shell.
fn to_zsh() -> (Vec<String>, Vec<String>) {
    (vec!["\t".to_owned()], Vec::new())
}

/// The completion `text` that Tab inserted.
fn completed(text: &str) -> (Vec<String>, Vec<String>) {
    (Vec::new(), vec![text.to_owned()])
}

/// Nothing typed.
fn untyped() -> (Vec<String>, Vec<String>) {
    (Vec::new(), Vec::new())
}

#[test]
fn zsh_s_tab_inserts_the_only_one_and_opens_the_popup_of_several() {
    let mut at = at("never");
    // What the host finds is never its own.
    at.finds(&[file("chart.txt", "art.txt"), file("chi", "i")])
        .ran(&["git checkout main"])
        .shell_tells(&[told_of("checkout", "eckout", Some("switch branches"))])
        .typed("git ch")
        .zsh_tab();
    assert_eq!(at.asks(), [AskShell::Alone]);
    assert_eq!(at.shown(), None);
    assert_eq!(at.typed_out(), completed("eckout "));
    // Its line comes, and nothing more.
    at.typed("git checkout ");
    assert_eq!((at.shown(), at.asks()), (None, Vec::new()));
    // Into a folder, or an option of a value, without a space.
    at.shell_tells(&[folder("src", "rc/")])
        .typed("cd s")
        .zsh_tab();
    assert_eq!(at.typed_out(), completed("rc/"));
    at.typed("cd src/");
    assert_eq!((at.shown(), at.asks()), (None, vec![AskShell::Alone]));
    // Several: the popup, of the first selected, with the commands run
    // before.
    at.shell_tells(&[
        told_of("checkout", "eckout", Some("switch branches")),
        told_of("cherry", "erry", None),
    ])
    .typed("git ch")
    .zsh_tab();
    assert_eq!(at.typed_out(), untyped());
    assert_eq!(
        at.shown(),
        items([
            "> checkout switch branches",
            "  cherry",
            "# History",
            "  git checkout main",
        ])
    );
    // Whose keys are the popup's, and typing narrows it.
    at.asks();
    at.shell_tells(&[told_of("cherry", "rry", None)])
        .typed("git che");
    assert_eq!(at.asks(), [AskShell::Again]);
    let history = ["> cherry", "# History", "  git checkout main"];
    assert_eq!(at.shown(), items(history));
    at.tab();
    assert_eq!(at.typed_out(), completed("rry "));
    assert_eq!(at.shown(), None);
}

#[test]
fn zsh_s_tab_goes_to_zsh_where_it_finds_nothing_or_knows_better() {
    let mut at = at("never");
    at.finds(&[file("chart.txt", "art.txt")])
        .ran(&["git ch"])
        .typed("git ch")
        .zsh_tab();
    assert_eq!(at.typed_out(), to_zsh());
    assert_eq!(at.shown(), None);
    // No panel tells of nothing: the shell has its turn.
    assert!(at.host.panels().is_empty());
    // At once, asking for nothing: a line of nothing, a cursor within a
    // word, a list under the line, none of the shell's.
    at.shell_tells(&[told_of("checkout", "eckout", None)]);
    at.asks();
    for (before, after, below) in [
        ("", "", false),
        ("  ", "", false),
        ("git ch", "eck", false),
        ("git ch", "", true),
    ] {
        at.line(TypedLine {
            before: before.to_owned(),
            after: after.to_owned(),
            suggested: false,
            below,
            host: None,
        })
        .run(COMPLETE, None);
        assert_eq!(at.typed_out(), to_zsh(), "{before:?} {after:?} {below}");
        assert_eq!(at.asks(), [], "{before:?} {after:?} {below}");
    }
    at.host.pane(PANE).typed_line = None;
    at.run(COMPLETE, None);
    assert_eq!(at.typed_out(), to_zsh());
    // Before a space, the word ends at the cursor.
    at.told("git ch", " --quiet").zsh_tab();
    assert_eq!(at.typed_out(), completed("eckout "));
    // Panes that take the keys together have each its own Tab.
    at.typed("git ch");
    let window = lokyr_plugin_sdk::host::WindowId(1);
    at.host.set_broadcast(window, BroadcastTo::Window);
    at.run(COMPLETE, None);
    assert_eq!(at.typed_out(), to_zsh());
    at.host.set_broadcast(window, BroadcastTo::Off);
    at.zsh_tab();
    assert_eq!(at.typed_out(), completed("eckout "));
}

#[test]
fn what_the_shell_suggests_after_the_cursor_is_no_text_of_the_word() {
    let mut at = at("always");
    at.shell_tells(&[told_of("checkout", "eckout", None)])
        .finds(&[file("chart.txt", "art.txt")])
        .ran(&["git checkout main"]);
    // Tab completes the word, with the space of a line's end.
    at.suggested("git ch", "erry-pick").zsh_tab();
    assert_eq!(at.typed_out(), completed("eckout "));
    // The popup opens as one types, with the commands run before.
    at.typed("git checkout ").typed("git c");
    at.suggested("git ch", "erry-pick");
    let all = ["  chart.txt", "# History", "  git checkout main"];
    assert_eq!(at.shown(), items(all));
    // Within a word that is there, neither.
    let mut at = self::at("always");
    at.shell_tells(&[told_of("checkout", "eckout", None)])
        .finds(&[file("chart.txt", "art.txt")]);
    at.told("git ch", "erry-pick").answered();
    assert_eq!(at.shown(), None);
    at.zsh_tab();
    assert_eq!(at.typed_out(), to_zsh());
}

#[test]
fn zsh_s_tab_is_of_the_word_that_it_was_pressed_at() {
    let mut at = at("never");
    at.shell_tells(&[told_of("checkout", "eckout", None)])
        .typed("git ch");
    // Pressed again before the answer: one.
    at.run(COMPLETE, None).run(COMPLETE, None).answered();
    assert_eq!(at.asks(), [AskShell::Alone]);
    assert_eq!(at.typed_out(), completed("eckout "));
    // Typed on in the word: what completes it now.
    at.typed("git ch").run(COMPLETE, None);
    at.asks();
    at.shell_tells(&[told_of("checkout", "ckout", None)])
        .typed("git che");
    assert_eq!(at.asks(), [AskShell::Alone]);
    assert_eq!(at.typed_out(), completed("ckout "));
    // Past it, back before it, or entered: none, nor the shell's Tab.
    at.shell_tells(&[]);
    for next in ["git ch ", "git ch/", "git c", "cd ch"] {
        at.typed("git ch").run(COMPLETE, None);
        at.asks();
        at.typed(next);
        assert_eq!(at.typed_out(), untyped(), "{next:?}");
        assert_eq!(at.asks(), [], "{next:?}");
        assert!(at.plugin.look.is_none(), "{next:?}");
    }
    at.typed("git ch").run(COMPLETE, None);
    let entered = Event::LineChanged {
        pane: PANE,
        line: None,
    };
    at.host.events(&mut at.plugin, &[entered]).unwrap();
    at.answered();
    assert_eq!(at.typed_out(), untyped());
}

#[test]
fn zsh_s_tab_is_the_plugin_s_as_the_config_says() {
    let mut at = at("never");
    let bound = |at: &At| {
        let bindings = at.host.bindings().iter();
        bindings
            .map(|binding| (binding.keys.clone(), binding.command.clone()))
            .collect::<Vec<_>>()
    };
    let tab = [(TAB.to_owned(), COMPLETE.to_owned())];
    let set = |at: &mut At, on: bool| {
        at.host.set_config(config("never", on));
        let changed = [Event::ConfigChanged];
        at.host.events(&mut at.plugin, &changed).unwrap();
    };
    assert_eq!(bound(&at), []);
    for _ in 0..2 {
        set(&mut at, true);
        assert_eq!(bound(&at), tab);
        set(&mut at, true);
        assert_eq!(bound(&at), tab);
        set(&mut at, false);
        assert_eq!(bound(&at), []);
    }
    set(&mut at, true);
    assert_eq!(
        at.host.bindings()[0].when.as_deref(),
        Some("pane.zsh && !pane.read-only && pane.focused && !completions.popup.open")
    );
}

#[test]
fn descriptions_come_after_the_names_in_a_column_of_their_own() {
    use lokyr_plugin_sdk::view::{Kind, Length};
    let view = ViewId::Panel(PanelId::from(POPUP));
    let mut at = at("never");
    // The names' column's width, the popup's, and each item's texts.
    let look = |at: &mut At| {
        let tree = at.host.render(&mut at.plugin, &view).unwrap();
        let Kind::List(list) = &tree.children[0].kind else {
            panic!("{}", snapshot(&tree));
        };
        let row = &list.row;
        let texts: Vec<Vec<String>> = list.items.iter().map(|item| item.texts.clone()).collect();
        (row.children[1].layout.min_width, tree.layout.width, texts)
    };
    at.shell_tells(&[
        told_of("commit", "commit", Some("record changes")),
        told_of("-C", "-C", None),
    ])
    .ran(&["git log --oneline"])
    .typed("git ")
    .key();
    let (names, width, texts) = look(&mut at);
    assert_eq!(
        (names, width),
        (Length::Points(48.0), Length::Points(220.0))
    );
    let of = |texts: &[&str]| {
        texts
            .iter()
            .map(|&text| text.to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        texts,
        [
            of(&["symbol-constant", "commit", "record changes"]),
            of(&["settings", "-C", ""]),
            of(&["History"]),
            of(&["history", "git log --oneline", ""]),
        ]
    );
    // Wide ones, up to the most of the popup.
    at.run(CLOSE, None)
        .shell_tells(&[told_of(
            &"n".repeat(60),
            "n",
            Some("what it does, at length, and then some, past what a popup shows of it"),
        )])
        .key();
    let (names, width, _) = look(&mut at);
    assert_eq!(
        (names, width),
        (Length::Points(280.0), Length::Points(640.0))
    );
}

#[test]
fn a_word_ends_at_a_space_that_the_shell_parts_words_at() {
    for (typed, ends) in [
        ("", false),
        ("a", false),
        ("a ", true),
        (" ", true),
        ("a\\ ", false),
        ("a\\\\ ", true),
        ("'a ", false),
        ("'a' ", true),
        ("\"a ", false),
        ("\"a\\\" ", false),
        ("\"a\" ", true),
        ("'\\' ", true),
        ("'\"' ", true),
        ("a b", false),
    ] {
        assert_eq!(ends_word(typed), ends, "{typed:?}");
    }
}

#[test]
fn the_lines_are_followed_from_the_first_popup_or_where_typing_opens_them() {
    let follows = |at: &At| {
        let names = at.host.subscriptions();
        names.iter().any(|name| name == "line-changed")
    };
    let started = |as_you_type: &str| {
        let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
        let mut plugin = Completions::default();
        host.set_config(Data::Map(BTreeMap::from([(
            "as-you-type".to_owned(),
            Data::Text(as_you_type.to_owned()),
        )])));
        host.pane(PANE).typed_line = Some(TypedLine::default());
        host.focus(Some(PANE));
        host.activate(&mut plugin).unwrap();
        At { host, plugin }
    };
    let mut never = started("never");
    assert!(!follows(&never));
    never.key();
    assert!(follows(&never));
    for typing in ["always", "parameters"] {
        assert!(follows(&started(typing)), "{typing}");
    }
}

#[test]
fn its_commands_hold_in_their_contexts() {
    let at = at("never");
    let commands: Vec<(&str, &str)> = at
        .host
        .commands()
        .iter()
        .map(|command| (command.name.as_str(), command.when.as_deref().unwrap()))
        .collect();
    assert_eq!(
        commands,
        [
            (SHOW, "pane.prompt && !pane.fish && !pane.read-only"),
            (MOVE, "completions.popup.open"),
            (INSERT, "completions.popup.open"),
            (CLOSE, "completions.popup.open"),
            (COMPLETE, "pane.zsh && !pane.read-only"),
        ]
    );
    // Every text of the plugin is in both catalogs.
    for (_, catalog) in CATALOGS {
        for id in ["show", "move", "insert", "close", "complete"] {
            assert!(catalog.contains(&format!("command-completions-{id} = ")));
        }
        for (id, _) in ENGLISH {
            assert!(catalog.contains(&format!("{id} = ")));
        }
    }
    // Lokyr keeps the commands run for the popup too.
    assert!(
        at.host
            .subscriptions()
            .iter()
            .any(|name| name == lokyr_plugin_sdk::message::PAST_COMMANDS)
    );
}
