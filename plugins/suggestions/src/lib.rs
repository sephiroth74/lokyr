//! Built-in plugin of the command line's suggestions: as the user types at
//! a prompt, the line that they most likely mean, of the commands run
//! before that start as the typed text does, which the host draws after the
//! cursor, faint, and which the user takes with a key. The host finds the
//! commands, those of the shell's folder first; the plugin asks for the
//! best one, and keeps it while the typed text still goes on toward it, as
//! the best of a text is the best of a longer one that it starts with.
//! Like every built-in plugin, it depends only on the plugin SDK.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use lokyr_plugin_sdk::command::Error;
use lokyr_plugin_sdk::event::WorkspaceEvent;
use lokyr_plugin_sdk::host::{PaneId, PastCommand, Suggestion, TypedLine};
use lokyr_plugin_sdk::message::{Data, Event};
use lokyr_plugin_sdk::plugin::{Cx, Plugin};

lokyr_plugin_sdk::export_plugin!(Suggestions);

/// How many commands an ask takes: the best, or, where the host would
/// refuse its line, as one of a character that hides, the next.
const ASKED: usize = 4;

/// The plugin: whether the key shows after a suggestion, whether the
/// suggestions of zsh-autosuggestions rest, and the lines typed at the
/// panes' prompts.
#[derive(Debug)]
pub struct Suggestions {
    key_cap: bool,
    replaces: bool,
    panes: BTreeMap<PaneId, Typing>,
}

impl Default for Suggestions {
    fn default() -> Self {
        Self {
            key_cap: true,
            replaces: false,
            panes: BTreeMap::new(),
        }
    }
}

/// What the user types at a pane's prompt.
#[derive(Debug, Default)]
struct Typing {
    /// The text before the cursor.
    typed: String,
    /// The ask under way, by its id, and what its commands start with.
    asked: Option<(u64, String)>,
    /// What came of the last ask that was answered.
    found: Found,
}

/// What an ask of the commands run before found.
#[derive(Debug, Default)]
enum Found {
    /// Nothing asked yet.
    #[default]
    Unasked,
    /// The best line, which the host has.
    Line(String),
    /// No command that starts with this text, so none that starts with a
    /// longer one.
    Nothing(String),
}

impl Found {
    /// Whether it tells what suits `typed` too, with no new ask.
    fn suits(&self, typed: &str) -> bool {
        match self {
            Self::Unasked => false,
            Self::Line(line) => line.len() > typed.len() && line.starts_with(typed),
            Self::Nothing(start) => typed.starts_with(start.as_str()),
        }
    }
}

impl Suggestions {
    /// Takes the config's section, and tells the host whether the shells'
    /// own suggestions rest; gives whether the suggestions show anew.
    fn configure(&mut self, cx: &mut Cx<'_>) -> Result<bool, Error> {
        let config = cx.config()?;
        let given = |key: &str| match &config {
            Data::Map(config) => match config.get(key) {
                Some(Data::Boolean(on)) => Some(*on),
                _ => None,
            },
            _ => None,
        };
        let replaces = given("replace-zsh-autosuggestions").unwrap_or(false);
        if std::mem::replace(&mut self.replaces, replaces) != replaces {
            cx.replace_shell_suggestions(replaces)?;
        }
        let key_cap = given("key-cap").unwrap_or(true);
        Ok(std::mem::replace(&mut self.key_cap, key_cap) != key_cap)
    }

    /// The line typed at `pane`'s prompt changed to `line`, or ended.
    fn typed(&mut self, cx: &mut Cx<'_>, pane: PaneId, line: Option<&TypedLine>) {
        let Some(line) = line.filter(|line| suggests(&line.before)) else {
            if let Some(typing) = self.panes.remove(&pane)
                && matches!(typing.found, Found::Line(_))
            {
                suggest(cx, pane, None);
            }
            return;
        };
        // Elsewhere than at the line's end, the suggestion waits for the
        // cursor to come back.
        if !line.after.is_empty() || line.below {
            return;
        }
        let typing = self.panes.entry(pane).or_default();
        typing.typed.clone_from(&line.before);
        let waits = typing
            .asked
            .as_ref()
            .is_some_and(|(_, start)| line.before.starts_with(start.as_str()));
        if !typing.found.suits(&line.before) && !waits {
            typing.ask(cx, pane);
        }
    }

    /// The commands of the ask `id` of `pane` came, the best first.
    fn found(&mut self, cx: &mut Cx<'_>, (pane, id): (PaneId, u64), commands: &[PastCommand]) {
        let Some(typing) = self.panes.get_mut(&pane) else {
            return;
        };
        // An answer that a later ask took the place of tells nothing.
        let Some((_, start)) = typing.asked.take_if(|(asked, _)| *asked == id) else {
            return;
        };
        let had = matches!(typing.found, Found::Line(_));
        let best = commands
            .iter()
            .map(|command| Suggestion {
                line: command.line.clone(),
                key_cap: self.key_cap,
            })
            .find(|suggestion| suggestion.check().is_ok());
        match best {
            Some(best) => {
                typing.found = Found::Line(best.line.clone());
                suggest(cx, pane, Some(best));
            }
            None => {
                typing.found = Found::Nothing(start);
                if had {
                    suggest(cx, pane, None);
                }
            }
        }
        // The user typed on meanwhile, away from it.
        if !typing.found.suits(&typing.typed) {
            typing.ask(cx, pane);
        }
    }
}

impl Typing {
    /// Asks for the commands that start with the typed text; of a pane that
    /// shows no prompt any more, nothing, as its line's end comes.
    fn ask(&mut self, cx: &mut Cx<'_>, pane: PaneId) {
        self.asked = cx
            .past_commands(pane, &self.typed, ASKED)
            .ok()
            .map(|id| (id, self.typed.clone()));
    }
}

/// Suggests `line` at `pane`'s prompt, or none; nothing at a pane that
/// closed meanwhile.
fn suggest(cx: &mut Cx<'_>, pane: PaneId, line: Option<Suggestion>) {
    let _ = cx.suggest_line(pane, line);
}

/// Whether a line typed up to `before` takes a suggestion: not of blanks
/// alone, nor one that starts with a blank, as a command that the user
/// keeps out of the history.
fn suggests(before: &str) -> bool {
    before
        .chars()
        .next()
        .is_some_and(|first| !first.is_whitespace())
}

impl Plugin for Suggestions {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        self.configure(cx)?;
        cx.subscribe(&["line-changed", "past-commands", "pane-closed"])
    }

    fn config_schema(&self) -> Option<std::borrow::Cow<'static, str>> {
        Some(include_str!("../suggestions.schema.json").into())
    }

    fn on_event(&mut self, cx: &mut Cx<'_>, events: &[Event]) -> Result<(), Error> {
        for event in events {
            match event {
                Event::LineChanged { pane, line } => self.typed(cx, *pane, line.as_ref()),
                Event::PastCommands { id, pane, commands } => {
                    self.found(cx, (*pane, *id), commands);
                }
                Event::ConfigChanged => {
                    if self.configure(cx)? {
                        for (&pane, typing) in &self.panes {
                            if let Found::Line(line) = &typing.found {
                                let suggestion = Suggestion {
                                    line: line.clone(),
                                    key_cap: self.key_cap,
                                };
                                suggest(cx, pane, Some(suggestion));
                            }
                        }
                    }
                }
                Event::Workspace(WorkspaceEvent::PaneClosed { pane, .. }) => {
                    self.panes.remove(pane);
                }
                _ => {}
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
