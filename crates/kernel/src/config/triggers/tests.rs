//! The `[triggers]` section as the file has it.

use std::collections::BTreeMap;
use std::path::Path;

use lokyr_search::Case;

use super::super::{ArgValue, Config};
use super::*;

fn parsed(text: &str) -> Config {
    Config::parse(text, Path::new("config.toml")).expect("the config reads")
}

/// The triggers of `text`, by their names.
fn triggers(text: &str) -> Vec<(String, Trigger)> {
    parsed(text)
        .triggers
        .iter()
        .map(|(name, trigger)| (name.to_owned(), trigger.clone()))
        .collect()
}

/// What refused the triggers of `text`, each of its line and its message.
fn told(text: &str) -> Vec<(usize, String)> {
    parsed(text)
        .triggers_told
        .into_iter()
        .map(|error| (error.position.expect("a place").line, error.message))
        .collect()
}

#[test]
fn a_file_of_no_trigger_has_none_and_compiles_none() {
    let config = parsed("");
    assert_eq!(config.triggers.iter().count(), 0);
    assert!(config.triggers.compiled().is_none());
    assert!(config.triggers_told.is_empty());
}

#[test]
fn each_action_reads_of_its_keys_and_the_defaults() {
    let text = r#"
[triggers.errors]
pattern = 'error(\[E\d+\])?:'
action = "highlight"

[triggers.done]
pattern = "^Done in (\\d+)"
action = "notify"
title = "Built in $1"
case = "sensitive"

[triggers.marks]
pattern = "FAILED"
action = "mark"
enabled = false

[triggers.run]
pattern = "password:"
action = "command"
command = "pane.send-text"
args = { text = "no", times = 2, ratio = 0.5, on = true }
"#;
    let found = triggers(text);
    let names: Vec<&str> = found.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["done", "errors", "marks", "run"]);
    let by_name: BTreeMap<String, Trigger> = found.into_iter().collect();
    assert_eq!(
        by_name["errors"],
        Trigger {
            pattern: r"error(\[E\d+\])?:".to_owned(),
            case: TriggerCase::Smart,
            action: TriggerAction::Highlight {
                color: HIGHLIGHT.to_owned()
            },
            enabled: true,
        }
    );
    assert_eq!(
        by_name["done"].action,
        TriggerAction::Notify {
            title: Some("Built in $1".to_owned())
        }
    );
    assert_eq!(by_name["done"].case, TriggerCase::Sensitive);
    assert_eq!(by_name["marks"].action, TriggerAction::Mark);
    assert!(!by_name["marks"].enabled);
    assert_eq!(
        by_name["run"].action,
        TriggerAction::Command {
            command: "pane.send-text".to_owned(),
            args: BTreeMap::from([
                ("on".to_owned(), ArgValue::Boolean(true)),
                ("ratio".to_owned(), ArgValue::Number(0.5)),
                ("text".to_owned(), ArgValue::String("no".to_owned())),
                ("times".to_owned(), ArgValue::Integer(2)),
            ]),
        }
    );
    // The enabled ones compile, in their names' order.
    let config = parsed(text);
    let enabled: Vec<&str> = config.triggers.enabled().map(|(name, _)| name).collect();
    assert_eq!(enabled, ["done", "errors", "run"]);
    assert_eq!(config.triggers.compiled().expect("compiled").len(), 3);
    assert!(
        config.triggers_told.is_empty(),
        "{:?}",
        config.triggers_told
    );
}

#[test]
fn a_wrong_trigger_is_refused_alone_of_a_notice_at_its_line() {
    let text = r#"
[triggers.good]
pattern = "ok"
action = "mark"

[triggers.bad-regex]
pattern = "error("
action = "mark"

[triggers.no-action]
pattern = "x"

[triggers.unknown-key]
pattern = "x"
action = "mark"
colour = "accent"

[triggers.bad-color]
pattern = "x"
action = "highlight"
color = "Not A Token"

[triggers.no-command]
pattern = "x"
action = "command"
"#;
    let names: Vec<String> = triggers(text).into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["good"]);
    let told = told(text);
    let lines: Vec<usize> = told.iter().map(|(line, _)| *line).collect();
    // The pattern's line, the table's, the key's, the color's and the
    // table's, in the file's order.
    assert_eq!(lines, [7, 10, 16, 21, 23], "{told:?}");
    assert!(
        told[0].1.starts_with(
            "`[triggers.bad-regex]` is ignored, as it has a `pattern` of which the regex does not compile"
        ),
        "{}",
        told[0].1
    );
    assert!(told[1].1.contains("has no `action`"), "{}", told[1].1);
    assert!(
        told[2]
            .1
            .ends_with("has no key `colour`; did you mean `color`?"),
        "{}",
        told[2].1
    );
    assert!(
        told[3].1.contains("has no color `Not A Token`"),
        "{}",
        told[3].1
    );
    assert!(told[4].1.contains("has no `command`"), "{}", told[4].1);
    assert!(
        told.iter()
            .all(|(_, message)| message.contains("` is ignored, as it "))
    );
}

#[test]
fn values_of_another_kind_are_told() {
    let text = r#"
[triggers.a]
pattern = 3
action = "mark"

[triggers.b]
pattern = "x"
action = "mark"
enabled = "yes"

[triggers.c]
pattern = "x"
action = "flash"

[triggers.d]
pattern = "x"
action = "command"
command = "Not a command"

[triggers.e]
pattern = "x"
action = "command"
command = "pane.send-text"
args = { text = [1] }
"#;
    assert!(triggers(text).is_empty());
    let messages: Vec<String> = told(text).into_iter().map(|(_, message)| message).collect();
    assert!(
        messages[0].contains("has a `pattern` of a text"),
        "{messages:?}"
    );
    assert!(
        messages[1].contains("`enabled` of `true` or `false`"),
        "{messages:?}"
    );
    assert!(
        messages[2].contains("has no action `flash`"),
        "{messages:?}"
    );
    assert!(messages[3].contains("`namespace.action`"), "{messages:?}");
    assert!(
        messages[4].contains("argument `text` of a text"),
        "{messages:?}"
    );
}

#[test]
fn a_section_that_is_no_table_and_a_long_pattern_are_told() {
    let told_of = told("triggers = 3\n");
    assert_eq!(told_of.len(), 1);
    assert!(
        told_of[0]
            .1
            .contains("is a section of a table of each trigger")
    );
    let long = format!(
        "[triggers.long]\npattern = \"{}\"\naction = \"mark\"\n",
        "a".repeat(MOST_TEXT + 1)
    );
    let told_of = told(&long);
    assert_eq!(told_of.len(), 1);
    assert!(
        told_of[0].1.contains("of 256 characters at most"),
        "{told_of:?}"
    );
}

#[test]
fn a_smart_case_counts_only_of_a_capital_letter() {
    assert_eq!(TriggerCase::Smart.of("error"), Case::Insensitive);
    assert_eq!(TriggerCase::Smart.of("Error"), Case::Sensitive);
    // An escape's capital letter is none of its own: `\S`, `\D`, `\W`, a
    // class's name.
    for pattern in [
        r"error:\s+\S+",
        r"\d+\D",
        r"\w\W",
        r"\P{Greek}x",
        r"\p{Lu}x",
    ] {
        assert_eq!(
            TriggerCase::Smart.of(pattern),
            Case::Insensitive,
            "{pattern}"
        );
    }
    assert_eq!(TriggerCase::Smart.of(r"[A-Z]\S"), Case::Sensitive);
    assert_eq!(TriggerCase::Sensitive.of("error"), Case::Sensitive);
    assert_eq!(TriggerCase::Insensitive.of("Error"), Case::Insensitive);
}

#[test]
fn colors_are_tokens_or_hex() {
    for good in [
        "trigger.highlight",
        "accent",
        "search.match-current",
        "#ff00AA",
    ] {
        assert!(is_color(good), "{good}");
    }
    for bad in ["", "#fff", "#gg0000", "Accent", "a..b", ".a", "1a"] {
        assert!(!is_color(bad), "{bad}");
    }
}

#[test]
fn a_trigger_whose_pattern_makes_the_set_too_large_is_refused_alone() {
    // Patterns of Unicode's `\w` that each read alone and make a set past
    // a small limit together: the first that passes it refused, told at
    // its line, and the one after that fits kept.
    let text = concat!(
        "[triggers.one]\npattern = '\\w{64}1'\naction = \"mark\"\n",
        "[triggers.two]\npattern = '\\w{64}2'\naction = \"mark\"\n",
        "[triggers.three]\npattern = '\\w{64}3'\naction = \"mark\"\n",
        "[triggers.small]\npattern = 'error'\naction = \"mark\"\n",
    );
    let document = toml_edit::Document::parse(text).unwrap();
    let path = Path::new("config.toml");
    let one = TriggersConfig::read_within(document.as_table(), text, path, 1 << 30)
        .0
        .compiled()
        .expect("a set of all of them");
    let limit = 6 << 20;
    assert!(
        lokyr_search::Triggers::within(&[(r"\w{64}1", Case::Insensitive)], limit).is_ok()
            && one.len() == 4
    );
    let (config, told) = TriggersConfig::read_within(document.as_table(), text, path, limit);
    let names: Vec<&str> = config.iter().map(|(name, _)| name).collect();
    assert!(config.compiled().is_some());
    assert!(!names.is_empty() && names.contains(&"small"), "{names:?}");
    assert_eq!(told.len(), 4 - names.len(), "{told:?}");
    for error in &told {
        assert!(
            error.message.contains("too large to match together"),
            "{}",
            error.message
        );
        assert!(error.position.is_some());
    }
}

#[test]
fn triggers_past_the_most_are_refused_each() {
    let text: String = (0..=MOST_TRIGGERS)
        .map(|at| format!("[triggers.t{at:03}]\npattern = 'x{at}'\naction = \"mark\"\n"))
        .collect();
    let config = parsed(&text);
    assert_eq!(config.triggers.iter().count(), MOST_TRIGGERS);
    assert_eq!(config.triggers_told.len(), 1);
    assert!(
        config.triggers_told[0].message.contains("t128"),
        "{}",
        config.triggers_told[0].message
    );
}
