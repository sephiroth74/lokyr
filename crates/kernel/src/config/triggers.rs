//! The `[triggers]` section: patterns of the programs' output, each a table
//! of a name of the user's choice, `[triggers.<name>]`, of its regex, its
//! case and its action, read with its places from the file's document, so
//! that a trigger that is wrong is refused alone, of a notice at its line,
//! and the others hold.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use lokyr_plugin_sdk::host::MOST_ENTRY_NAME;
use lokyr_search::{Case, Query, Triggers};
use serde::{Deserialize, Deserializer};
use toml_edit::{Item, TableLike, Value};

use super::{ArgValue, Error, Position, Span, nearest};

/// The most characters of a trigger's texts: its pattern, its color, its
/// title and its command.
pub const MOST_TEXT: usize = 256;

/// The theme's token that a highlight takes of no color of its own.
pub const HIGHLIGHT: &str = "trigger.highlight";

/// The keys of a trigger's table.
const KEYS: [&str; 8] = [
    "pattern", "action", "case", "enabled", "color", "title", "command", "args",
];

/// The `[triggers]` section: each trigger by its name, in the order of
/// their names, and the patterns of those that match, compiled as the
/// file is read, which every new pane takes.
#[derive(Clone, Debug, Default)]
pub struct TriggersConfig {
    triggers: BTreeMap<String, Trigger>,
    compiled: Option<Arc<Triggers>>,
}

impl PartialEq for TriggersConfig {
    /// The same triggers, whose patterns compile alike.
    fn eq(&self, other: &Self) -> bool {
        self.triggers == other.triggers
    }
}

/// A trigger: what it matches, and what it does with each line that it
/// matches.
#[derive(Clone, Debug, PartialEq)]
pub struct Trigger {
    /// The regex that it matches.
    pub pattern: String,
    /// Whether case counts.
    pub case: TriggerCase,
    /// What it does with a match.
    pub action: TriggerAction,
    /// Whether it matches at all.
    pub enabled: bool,
}

/// The most triggers that the config holds, past which each is refused.
pub const MOST_TRIGGERS: usize = 128;

/// Whether case counts in a trigger's pattern.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TriggerCase {
    /// Only where the pattern has a capital letter, as the find bar's.
    #[default]
    Smart,
    /// Always.
    Sensitive,
    /// Never.
    Insensitive,
}

/// What a trigger does with a match.
#[derive(Clone, Debug, PartialEq)]
pub enum TriggerAction {
    /// Draws the match's cells under a color: a theme's token, by its name,
    /// or `#rrggbb`.
    Highlight {
        /// The color.
        color: String,
    },
    /// Tells it in a notification, of its title, or of the matched line.
    Notify {
        /// The notification's title, of the match's groups as `$1`.
        title: Option<String>,
    },
    /// Marks its line in the gutter, as a command's.
    Mark,
    /// Runs a command, of its arguments.
    Command {
        /// The command's name, `namespace.action`.
        command: String,
        /// Its arguments.
        args: BTreeMap<String, ArgValue>,
    },
}

impl TriggerCase {
    /// The case of `pattern`: smart, sensitive only where it has a capital
    /// letter of its own, not an escape's, as `\S` or `\P{Greek}`, as
    /// [`Case::smart`] tells it.
    pub fn of(self, pattern: &str) -> Case {
        match self {
            Self::Sensitive => Case::Sensitive,
            Self::Insensitive => Case::Insensitive,
            Self::Smart => Case::smart(pattern, true),
        }
    }
}

impl<'de> Deserialize<'de> for TriggersConfig {
    /// Nothing of the section, which [`TriggersConfig::read`] reads with
    /// its places, of the file's document.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        serde::de::IgnoredAny::deserialize(deserializer)?;
        Ok(Self::default())
    }
}

impl TriggersConfig {
    /// The `[triggers]` section of `root`, the document of `text`, the file
    /// at `path`, and what refused each trigger that is wrong, at its
    /// place: a table of a table of each trigger.
    pub fn read(root: &dyn TableLike, text: &str, path: &Path) -> (Self, Vec<Error>) {
        Self::read_within(root, text, path, lokyr_search::SET_NFA)
    }

    /// [`TriggersConfig::read`], of a set of the patterns of `set_nfa`
    /// bytes at most.
    fn read_within(
        root: &dyn TableLike,
        text: &str,
        path: &Path,
        set_nfa: usize,
    ) -> (Self, Vec<Error>) {
        let error = |span: Span, message: String| Error {
            path: path.to_owned(),
            position: span.map(|span| Position::at(text, span.start)),
            message,
        };
        let mut config = Self::default();
        let mut told = Vec::new();
        let Some(item) = root.get("triggers") else {
            return (config, told);
        };
        let Some(section) = item.as_table_like() else {
            let message = "`triggers` is a section of a table of each trigger, as `[triggers.errors]`; the triggers are ignored".to_owned();
            told.push(error(item.span(), message));
            return (config, told);
        };
        let mut spans = BTreeMap::new();
        for (name, item) in section.iter() {
            let span = section.key(name).and_then(toml_edit::Key::span);
            if config.triggers.len() >= MOST_TRIGGERS {
                told.push(error(
                    span,
                    format!("`[triggers.{name}]` is ignored, as {MOST_TRIGGERS} triggers come before it, the most"),
                ));
                continue;
            }
            match trigger(name, item) {
                Ok(trigger) => {
                    config.triggers.insert(name.to_owned(), trigger);
                    spans.insert(name.to_owned(), span.clone().or_else(|| item.span()));
                }
                Err((at, why)) => {
                    told.push(error(
                        at.or(span),
                        format!("`[triggers.{name}]` is ignored, as it {why}"),
                    ));
                }
            }
        }
        // The set of the patterns, which may be past its size together
        // where each reads alone: the first trigger whose pattern makes it
        // so, found by halves, is refused alone, told, again until the
        // others hold.
        loop {
            config.compiled = config.compile(set_nfa);
            if config.compiled.is_some() || config.enabled().next().is_none() {
                break;
            }
            let held: Vec<(String, Case)> = config
                .enabled()
                .map(|(name, trigger)| (name.to_owned(), trigger.case.of(&trigger.pattern)))
                .collect();
            let fits = |count: usize| {
                let patterns: Vec<(&str, Case)> = held[..count]
                    .iter()
                    .map(|(name, case)| (config.triggers[name].pattern.as_str(), *case))
                    .collect();
                Triggers::within(&patterns, set_nfa).is_ok()
            };
            // The most of the first ones that fit, by halves.
            let (mut fit, mut over) = (0, held.len());
            while fit + 1 < over {
                let middle = fit.midpoint(over);
                if fits(middle) {
                    fit = middle;
                } else {
                    over = middle;
                }
            }
            let name = held[over - 1].0.clone();
            config.triggers.remove(&name);
            told.push(error(
                spans.get(&name).cloned().flatten(),
                format!("`[triggers.{name}]` is ignored, as its pattern and those before it are too large to match together"),
            ));
        }
        (config, told)
    }

    /// The triggers, by their names, in their order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Trigger)> {
        self.triggers
            .iter()
            .map(|(name, trigger)| (name.as_str(), trigger))
    }

    /// The triggers that match, by their names, in their order: those of
    /// [`TriggersConfig::compiled`], whose indexes are theirs.
    pub fn enabled(&self) -> impl Iterator<Item = (&str, &Trigger)> {
        self.iter().filter(|(_, trigger)| trigger.enabled)
    }

    /// Writes each trigger to `out`, a table of each, of every key that it
    /// has, as the file would hold it.
    pub(super) fn write(&self, out: &mut String) {
        use std::fmt::Write as _;
        use toml_edit::{InlineTable, Key};

        for (name, trigger) in &self.triggers {
            let mut lines = vec![
                ("pattern", Value::from(trigger.pattern.as_str())),
                (
                    "case",
                    Value::from(match trigger.case {
                        TriggerCase::Smart => "smart",
                        TriggerCase::Sensitive => "sensitive",
                        TriggerCase::Insensitive => "insensitive",
                    }),
                ),
                ("enabled", Value::from(trigger.enabled)),
            ];
            match &trigger.action {
                TriggerAction::Highlight { color } => {
                    lines.push(("action", Value::from("highlight")));
                    lines.push(("color", Value::from(color.as_str())));
                }
                TriggerAction::Notify { title } => {
                    lines.push(("action", Value::from("notify")));
                    if let Some(title) = title {
                        lines.push(("title", Value::from(title.as_str())));
                    }
                }
                TriggerAction::Mark => lines.push(("action", Value::from("mark"))),
                TriggerAction::Command { command, args } => {
                    lines.push(("action", Value::from("command")));
                    lines.push(("command", Value::from(command.as_str())));
                    let mut table = InlineTable::new();
                    for (arg, value) in args {
                        let value = match value {
                            ArgValue::Boolean(on) => Value::from(*on),
                            ArgValue::Integer(number) => Value::from(*number),
                            ArgValue::Number(number) => Value::from(*number),
                            ArgValue::String(text) => Value::from(text.as_str()),
                        };
                        table.insert(arg, value);
                    }
                    lines.push(("args", Value::InlineTable(table)));
                }
            }
            let _ = writeln!(out, "\n[triggers.{}]", Key::new(name.as_str()));
            for (key, value) in lines {
                let _ = writeln!(out, "{key} = {value}");
            }
        }
    }

    /// The patterns of the triggers that match, compiled, in their order;
    /// none of no trigger that matches, which matches nothing at no cost.
    pub fn compiled(&self) -> Option<Arc<Triggers>> {
        self.compiled.clone()
    }

    /// The patterns of the triggers that match, compiled, in their order;
    /// none of none.
    fn compile(&self, set_nfa: usize) -> Option<Arc<Triggers>> {
        let patterns: Vec<(&str, Case)> = self
            .enabled()
            .map(|(_, trigger)| (trigger.pattern.as_str(), trigger.case.of(&trigger.pattern)))
            .collect();
        if patterns.is_empty() {
            return None;
        }
        // Each pattern compiled as it was read.
        Triggers::within(&patterns, set_nfa).ok().map(Arc::new)
    }
}

/// What makes a trigger wrong, of its place, if it has one, and why.
type Wrong = (Span, String);

/// The trigger `name` of its table, `item`, or why it is wrong.
fn trigger(name: &str, item: &Item) -> Result<Trigger, Wrong> {
    if name.is_empty() || name.chars().count() > MOST_ENTRY_NAME {
        return Err((
            None,
            format!("has a name of 1 to {MOST_ENTRY_NAME} characters"),
        ));
    }
    let Some(table) = item.as_table_like() else {
        return Err((
            item.span(),
            "is a table of a `pattern` and an `action`".to_owned(),
        ));
    };
    for (key, _) in table.iter() {
        if !KEYS.contains(&key) {
            let span = table.key(key).and_then(toml_edit::Key::span);
            return Err((
                span,
                format!("has no key `{key}`{}", nearest(key, &KEYS, "", "")),
            ));
        }
    }
    let pattern = text(table, "pattern")?
        .ok_or_else(|| (item.span(), "has no `pattern`, its regex".to_owned()))?;
    if pattern.is_empty() {
        return Err((
            value_span(table, "pattern"),
            "has an empty `pattern`".to_owned(),
        ));
    }
    let case = match text(table, "case")?.as_deref() {
        None | Some("smart") => TriggerCase::Smart,
        Some("sensitive") => TriggerCase::Sensitive,
        Some("insensitive") => TriggerCase::Insensitive,
        Some(other) => {
            return Err((
                value_span(table, "case"),
                format!("has no case `{other}`: `smart`, `sensitive` or `insensitive`"),
            ));
        }
    };
    if let Err(why) = Query::regex(&pattern, case.of(&pattern)) {
        return Err((
            value_span(table, "pattern"),
            format!("has a `pattern` of which {why}"),
        ));
    }
    let enabled = match table.get("enabled").and_then(Item::as_value) {
        None => true,
        Some(Value::Boolean(on)) => *on.value(),
        Some(other) => {
            return Err((
                other.span(),
                "has an `enabled` of `true` or `false`".to_owned(),
            ));
        }
    };
    let action = match text(table, "action")?.as_deref() {
        None => {
            return Err((
                item.span(),
                "has no `action`: `highlight`, `notify`, `mark` or `command`".to_owned(),
            ));
        }
        Some("highlight") => {
            let color = text(table, "color")?.unwrap_or_else(|| HIGHLIGHT.to_owned());
            if !is_color(&color) {
                return Err((
                    value_span(table, "color"),
                    format!(
                        "has no color `{color}`: a theme's token, as `{HIGHLIGHT}`, or `#rrggbb`"
                    ),
                ));
            }
            TriggerAction::Highlight { color }
        }
        Some("notify") => TriggerAction::Notify {
            title: text(table, "title")?,
        },
        Some("mark") => TriggerAction::Mark,
        Some("command") => {
            let command = text(table, "command")?.ok_or_else(|| {
                (
                    item.span(),
                    "has no `command`, the command that it runs, as `pane.send-text`".to_owned(),
                )
            })?;
            if !lokyr_plugin_sdk::command::is_name(&command) {
                return Err((
                    value_span(table, "command"),
                    format!(
                        "has a `command` of a command's name, `namespace.action`, not `{command}`"
                    ),
                ));
            }
            TriggerAction::Command {
                command,
                args: args(table)?,
            }
        }
        Some(other) => {
            return Err((
                value_span(table, "action"),
                format!("has no action `{other}`: `highlight`, `notify`, `mark` or `command`"),
            ));
        }
    };
    Ok(Trigger {
        pattern,
        case,
        action,
        enabled,
    })
}

/// The text of `key` of `table`, if it has one, or why it is wrong: not a
/// text, or longer than [`MOST_TEXT`].
fn text(table: &dyn TableLike, key: &str) -> Result<Option<String>, Wrong> {
    let Some(value) = table.get(key).and_then(Item::as_value) else {
        if let Some(item) = table.get(key) {
            return Err((item.span(), format!("has a `{key}` of a text")));
        }
        return Ok(None);
    };
    let Some(text) = value.as_str() else {
        return Err((value.span(), format!("has a `{key}` of a text")));
    };
    if text.chars().count() > MOST_TEXT {
        return Err((
            value.span(),
            format!("has a `{key}` of {MOST_TEXT} characters at most"),
        ));
    }
    Ok(Some(text.to_owned()))
}

/// The place of the value of `key` of `table`.
fn value_span(table: &dyn TableLike, key: &str) -> Span {
    table.get(key).and_then(Item::span)
}

/// Whether `color` is a theme's token, by its name, as `trigger.highlight`,
/// or `#rrggbb`.
fn is_color(color: &str) -> bool {
    if let Some(hex) = color.strip_prefix('#') {
        return hex.len() == 6 && hex.bytes().all(|byte| byte.is_ascii_hexdigit());
    }
    !color.is_empty()
        && color.split('.').all(|part| {
            part.starts_with(|c: char| c.is_ascii_lowercase())
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        })
}

/// The arguments of a command's trigger, `args`, a table of texts, numbers
/// and booleans, or why they are wrong.
fn args(table: &dyn TableLike) -> Result<BTreeMap<String, ArgValue>, Wrong> {
    let Some(item) = table.get("args") else {
        return Ok(BTreeMap::new());
    };
    let Some(args) = item.as_table_like() else {
        return Err((item.span(), "has `args` of a table".to_owned()));
    };
    args.iter()
        .map(|(name, item)| {
            let value = match item.as_value() {
                Some(Value::String(text)) => ArgValue::String(text.value().clone()),
                Some(Value::Integer(number)) => ArgValue::Integer(*number.value()),
                Some(Value::Float(number)) if number.value().is_finite() => {
                    ArgValue::Number(*number.value())
                }
                Some(Value::Boolean(on)) => ArgValue::Boolean(*on.value()),
                _ => {
                    return Err((
                        item.span(),
                        format!("has an argument `{name}` of a text, a number or a boolean"),
                    ));
                }
            };
            Ok((name.to_owned(), value))
        })
        .collect()
}

#[cfg(test)]
mod tests;
