//! The plugin against the SDK's fake host, whose pane holds the commands
//! run before in the order that the host would give them.

use std::collections::BTreeMap;

use lokyr_plugin_sdk::fake::FakeHost;

use super::*;

/// The plugin's name, as its calls give it.
const NAME: &str = "lokyr/suggestions";

/// The pane of the tests.
const PANE: PaneId = PaneId(1);

/// A host of a pane whose shell ran `lines`, the best first, and the
/// plugin, activated.
fn host(lines: &[&str]) -> (FakeHost, Suggestions) {
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.pane(PANE).past_commands = past(lines);
    let mut plugin = Suggestions::default();
    host.activate(&mut plugin).unwrap();
    (host, plugin)
}

/// The commands of `lines`, run before in the shell's folder.
fn past(lines: &[&str]) -> Vec<PastCommand> {
    lines
        .iter()
        .map(|line| PastCommand {
            line: (*line).to_owned(),
            here: true,
            time: None,
        })
        .collect()
}

/// The line typed at the prompt, `before` and `after` the cursor.
fn line(before: &str, after: &str) -> Option<TypedLine> {
    Some(TypedLine {
        before: before.to_owned(),
        after: after.to_owned(),
        below: false,
        host: None,
    })
}

/// Tells the plugin of `line` alone: whether it asked for commands.
fn told(host: &mut FakeHost, plugin: &mut Suggestions, line: Option<TypedLine>) -> bool {
    host.events(plugin, &[Event::LineChanged { pane: PANE, line }])
        .unwrap();
    plugin
        .panes
        .get(&PANE)
        .is_some_and(|typing| typing.asked.is_some())
}

/// Tells the plugin that `before` is typed, gives it what it asked for, and
/// tells the line that it suggests then.
fn typed(host: &mut FakeHost, plugin: &mut Suggestions, before: &str) -> Option<String> {
    told(host, plugin, line(before, ""));
    host.deliver(plugin).unwrap();
    suggested(host)
}

/// The line that the plugin suggests.
fn suggested(host: &FakeHost) -> Option<String> {
    host.suggestion(PANE)
        .map(|suggestion| suggestion.line.clone())
}

#[test]
fn the_best_command_that_goes_on_from_the_typed_text_is_suggested() {
    let (mut host, mut plugin) = host(&["git status", "git stash", "make"]);
    assert_eq!(
        typed(&mut host, &mut plugin, "g").as_deref(),
        Some("git status")
    );
    // Typed on toward it, it stays, with no new ask.
    assert!(!told(&mut host, &mut plugin, line("git st", "")));
    assert_eq!(suggested(&host).as_deref(), Some("git status"));
    // Away from it, the next one comes.
    assert_eq!(
        typed(&mut host, &mut plugin, "git sta").as_deref(),
        Some("git status")
    );
    assert_eq!(
        typed(&mut host, &mut plugin, "git stas").as_deref(),
        Some("git stash")
    );
    // Then none, which a longer text does not ask about again, a shorter
    // one does.
    assert_eq!(typed(&mut host, &mut plugin, "git stasi"), None);
    assert!(!told(&mut host, &mut plugin, line("git stasis", "")));
    assert_eq!(
        typed(&mut host, &mut plugin, "git").as_deref(),
        Some("git status")
    );
    // Typed whole, it suggests no more of itself.
    assert_eq!(typed(&mut host, &mut plugin, "git status"), None);
}

#[test]
fn an_empty_line_and_one_that_starts_with_a_blank_take_no_suggestion() {
    let (mut host, mut plugin) = host(&["make", " make secret"]);
    assert_eq!(typed(&mut host, &mut plugin, "ma").as_deref(), Some("make"));
    assert!(!told(&mut host, &mut plugin, line("", "")));
    assert_eq!(suggested(&host), None);
    assert!(!told(&mut host, &mut plugin, line(" ma", "")));
    assert_eq!(suggested(&host), None);
    assert!(!told(&mut host, &mut plugin, line("  ", "")));
    // As the line ends, so does its suggestion.
    assert!(typed(&mut host, &mut plugin, "m").is_some());
    assert!(!told(&mut host, &mut plugin, None));
    assert_eq!(suggested(&host), None);
    assert!(plugin.panes.is_empty());
}

#[test]
fn a_cursor_within_the_line_keeps_the_suggestion_of_its_end() {
    let (mut host, mut plugin) = host(&["git status"]);
    assert!(typed(&mut host, &mut plugin, "git st").is_some());
    assert!(!told(&mut host, &mut plugin, line("git", " st")));
    assert_eq!(suggested(&host).as_deref(), Some("git status"));
    // One typed there first asks nothing until its end.
    let (mut other, mut fresh) = self::host(&["git status"]);
    assert!(!told(&mut other, &mut fresh, line("git", " st")));
    assert!(told(&mut other, &mut fresh, line("git st", "")));
}

#[test]
fn text_typed_on_before_the_answer_takes_it_or_asks_again() {
    let (mut host, mut plugin) = host(&["git status", "go build"]);
    // The answer for `g` suits `git` too, of no second ask.
    assert!(told(&mut host, &mut plugin, line("g", "")));
    let asked = plugin.panes[&PANE].asked.clone();
    assert!(told(&mut host, &mut plugin, line("git", "")));
    assert_eq!(plugin.panes[&PANE].asked, asked);
    host.deliver(&mut plugin).unwrap();
    assert_eq!(suggested(&host).as_deref(), Some("git status"));
    // It does not suit `go`: the plugin asks for that.
    assert!(!told(&mut host, &mut plugin, line("", "")));
    assert!(told(&mut host, &mut plugin, line("g", "")));
    assert!(told(&mut host, &mut plugin, line("go", "")));
    host.deliver(&mut plugin).unwrap();
    host.deliver(&mut plugin).unwrap();
    assert_eq!(suggested(&host).as_deref(), Some("go build"));
    assert!(plugin.panes[&PANE].asked.is_none());
}

#[test]
fn a_command_that_the_host_would_refuse_gives_way_to_the_next() {
    let (mut host, mut plugin) = host(&["echo a\u{202e}b", "echo whole"]);
    assert_eq!(
        typed(&mut host, &mut plugin, "echo").as_deref(),
        Some("echo whole")
    );
}

#[test]
fn its_key_shows_as_the_config_says_at_once() {
    let (mut host, mut plugin) = host(&["make all"]);
    assert!(typed(&mut host, &mut plugin, "make").is_some());
    assert!(host.suggestion(PANE).unwrap().key_cap);
    host.set_config(Data::Map(BTreeMap::from([(
        "key-cap".to_owned(),
        Data::Boolean(false),
    )])));
    host.deliver(&mut plugin).unwrap();
    assert!(!host.suggestion(PANE).unwrap().key_cap);
    // A pane that closed is forgotten.
    host.post(Event::Workspace(WorkspaceEvent::PaneClosed {
        pane: PANE,
        tab: lokyr_plugin_sdk::host::TabId(1),
    }));
    host.deliver(&mut plugin).unwrap();
    assert!(plugin.panes.is_empty());
}

#[test]
fn the_shells_own_suggestions_rest_as_the_config_says_at_once() {
    let (mut host, mut plugin) = host(&["make all"]);
    assert!(!host.replaces_shell_suggestions());
    for on in [true, false] {
        host.set_config(Data::Map(BTreeMap::from([(
            "replace-zsh-autosuggestions".to_owned(),
            Data::Boolean(on),
        )])));
        host.deliver(&mut plugin).unwrap();
        assert_eq!(host.replaces_shell_suggestions(), on);
    }
}
