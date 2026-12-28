//! Built-in plugin with the default shortcuts of macOS.
//!
//! It binds the keys of the app's commands and of the built-in plugins' as
//! macOS's apps and iTerm2 have them: ⌘N opens a window, ⌘C copies, a
//! ⌘-click opens a link. It registers no command of its own, and a binding
//! of a command that no plugin registers, as one of a plugin turned off,
//! takes no key. The user's `[keys]` come after its bindings, and win. Like
//! every built-in plugin, it depends only on the plugin SDK.

#![forbid(unsafe_code)]

use lokyr_plugin_sdk::command::{Args, Error, Value};
use lokyr_plugin_sdk::host::Binding;
use lokyr_plugin_sdk::plugin::{Cx, Plugin};

lokyr_plugin_sdk::export_plugin!(KeymapMacos);

/// The bindings, each of its keys and of the command that they run, in
/// their order: a menu's item shows the first of its command's keys that no
/// later binding takes.
pub const BINDINGS: [(&str, &str); 60] = [
    // The application's.
    ("cmd+,", "app.settings"),
    ("cmd+q", "app.quit"),
    // The windows'.
    ("cmd+n", "window.new"),
    ("cmd+w", "window.close"),
    ("cmd+shift+w", "window.close"),
    ("cmd+shift+i", "window.set-title"),
    // From a window to the next, of the key left of 1 by its place, as
    // macOS's: ⌘\ on the Italian layout.
    ("cmd+`", "window.next"),
    ("cmd+shift+`", "window.previous"),
    // The sessions' switcher, and the session used before the active
    // one, as the last two toggle.
    ("ctrl+cmd+s", "command-palette.sessions"),
    ("ctrl+cmd+l", "window.switch-to-last-session"),
    // The hosts' picker, of the tailnet's hosts and the ssh config's.
    ("cmd+shift+k", "command-palette.hosts"),
    // The typed input broadcast to the tab's panes, or to the window's.
    ("alt+cmd+i", "window.broadcast-to-tab"),
    ("shift+alt+cmd+i", "window.broadcast-to-window"),
    // A floating pane over the tab's, and the tab's floating panes shown or
    // hidden.
    ("shift+alt+cmd+f", "pane.new-floating"),
    ("alt+cmd+f", "pane.toggle-floating"),
    // The next AI agent that waits, near the windows' numbers.
    ("alt+cmd+a", "window.next-agent"),
    ("shift+alt+cmd+a", "command-palette.agents"),
    ("shift+cmd+a", "pane.select-output"),
    ("shift+alt+cmd+c", "pane.copy-output"),
    // The clipboard's and the editing's.
    ("cmd+c", "pane.copy"),
    ("cmd+v", "pane.paste"),
    ("cmd+a", "pane.select-all"),
    ("cmd+k", "pane.clear"),
    // The text's size: ⌘+, of a layout's own `+` key, as the Italian, or
    // with Shift on the US layout's `=`, as `cmd+shift+=` reads too.
    ("cmd+=", "font.bigger"),
    ("cmd++", "font.bigger"),
    ("cmd+-", "font.smaller"),
    ("cmd+0", "font.reset"),
    // The cursor guide, as iTerm2's.
    ("alt+cmd+;", "window.toggle-cursor-guide"),
    // A translucent window shown opaque, and back.
    ("cmd+u", "window.toggle-opacity"),
    // The scrollback's.
    ("shift+cmd+up", "pane.scroll-line-up"),
    ("shift+cmd+down", "pane.scroll-line-down"),
    // The prompts that the shell marks, as Terminal's marks.
    ("cmd+up", "pane.prompt-previous"),
    ("cmd+down", "pane.prompt-next"),
    ("cmd+pageup", "pane.scroll-page-up"),
    ("shift+pageup", "pane.scroll-page-up"),
    ("cmd+pagedown", "pane.scroll-page-down"),
    ("shift+pagedown", "pane.scroll-page-down"),
    ("cmd+home", "pane.scroll-top"),
    ("cmd+end", "pane.scroll-bottom"),
    // The links'.
    ("cmd+click", "links.open"),
    // The system's preview of what is under the pointer, as the system's
    // own gesture and the Finder's key show it.
    ("force-click", "links.quick-look"),
    ("cmd+y", "links.quick-look"),
    // Past a double click's word and a triple click's line.
    ("quadruple-click", "links.smart-select"),
    // The search's, and its Find in All Tabs.
    ("cmd+f", "search.open"),
    ("cmd+g", "search.next"),
    ("cmd+shift+g", "search.previous"),
    ("cmd+shift+f", "search.find-all"),
    // The command palette's.
    ("cmd+shift+p", "command-palette.open"),
    // The copy mode's, as iTerm2's.
    ("cmd+shift+c", "copy-mode.toggle"),
    // The hints of the links, of what the pane shows.
    ("cmd+shift+e", "links.hints"),
    // The tabs': Command-W closes the tab, or its pane, once a tab bar
    // runs, the window's close keeping Command-Shift-W.
    ("cmd+t", "tabs.new"),
    ("cmd+shift+t", "tabs.reopen"),
    ("cmd+w", "tabs.close"),
    ("cmd+shift+]", "tabs.next"),
    ("cmd+shift+[", "tabs.prev"),
    ("ctrl+tab", "tabs.switch"),
    ("ctrl+shift+tab", "tabs.switch-back"),
    // The splits'.
    ("cmd+]", "splits.focus-next"),
    ("cmd+[", "splits.focus-prev"),
    ("cmd+shift+enter", "splits.zoom-toggle"),
];

/// The bindings of a command of an argument, a whole number, after the
/// others: each of its keys, the command, the argument's name and its
/// value.
pub const ARGUED: [(&str, &str, &str, i64); 20] = [
    // A tab a place to the left or to the right.
    ("cmd+shift+left", "tabs.move", "delta", -1),
    ("cmd+shift+right", "tabs.move", "delta", 1),
    // The tabs of the numbers from 1 to 9.
    ("cmd+1", "tabs.goto", "index", 1),
    ("cmd+2", "tabs.goto", "index", 2),
    ("cmd+3", "tabs.goto", "index", 3),
    ("cmd+4", "tabs.goto", "index", 4),
    ("cmd+5", "tabs.goto", "index", 5),
    ("cmd+6", "tabs.goto", "index", 6),
    ("cmd+7", "tabs.goto", "index", 7),
    ("cmd+8", "tabs.goto", "index", 8),
    ("cmd+9", "tabs.goto", "index", 9),
    // The windows of the numbers from 1 to 9.
    ("alt+cmd+1", "window.goto", "index", 1),
    ("alt+cmd+2", "window.goto", "index", 2),
    ("alt+cmd+3", "window.goto", "index", 3),
    ("alt+cmd+4", "window.goto", "index", 4),
    ("alt+cmd+5", "window.goto", "index", 5),
    ("alt+cmd+6", "window.goto", "index", 6),
    ("alt+cmd+7", "window.goto", "index", 7),
    ("alt+cmd+8", "window.goto", "index", 8),
    ("alt+cmd+9", "window.goto", "index", 9),
];

/// The bindings of a command of a direction, after the others: each of its
/// keys, the command, and the direction, `left`, `right`, `up` or `down`,
/// as iTerm2 binds its splits' keys.
pub const DIRECTED: [(&str, &str, &str); 10] = [
    // A pane split right or down.
    ("cmd+d", "splits.split", "right"),
    ("cmd+shift+d", "splits.split", "down"),
    // The keyboard to the pane beside.
    ("alt+cmd+left", "splits.focus", "left"),
    ("alt+cmd+right", "splits.focus", "right"),
    ("alt+cmd+up", "splits.focus", "up"),
    ("alt+cmd+down", "splits.focus", "down"),
    // A divider a cell along.
    ("ctrl+cmd+left", "splits.resize", "left"),
    ("ctrl+cmd+right", "splits.resize", "right"),
    ("ctrl+cmd+up", "splits.resize", "up"),
    ("ctrl+cmd+down", "splits.resize", "down"),
];

/// The bindings of a command of an argument, a whole number, that hold
/// while a plugin's panel has the keyboard, after the others: each of its
/// keys, the command, the argument's name and its value, and the context.
pub const IN_PANELS: [(&str, &str, &str, i64, &str); 6] = [
    // The command palette's arrows, through its list while its field has
    // the keys.
    (
        "up",
        "command-palette.move",
        "delta",
        -1,
        "command-palette.focused",
    ),
    (
        "down",
        "command-palette.move",
        "delta",
        1,
        "command-palette.focused",
    ),
    // Find in All Tabs' arrows, through its list while its field has the
    // keys, of its own panel alone, as the find bar's field keeps its own.
    ("up", "search.move", "delta", -1, "search.find-all.focused"),
    ("down", "search.move", "delta", 1, "search.find-all.focused"),
    // The hints' action, through open, copy, type and select, while their
    // field has the keys.
    ("tab", "links.hints-action", "delta", 1, "links.focused"),
    (
        "shift+tab",
        "links.hints-action",
        "delta",
        -1,
        "links.focused",
    ),
];

/// The bindings of the selection of a block of Blocks', after the prompts'
/// jumps of the same keys, which they take the place of while Blocks runs,
/// as a binding of a command that no plugin registers takes no key: ⌘↑ and
/// ⌘↓ jump to the prompt before or after and select its block.
pub const BLOCKS: [(&str, &str); 2] = [
    ("cmd+up", "blocks.select-previous"),
    ("cmd+down", "blocks.select-next"),
];

/// The context of a selected block's keys: while Blocks selects a block of
/// the pane that has the keyboard, not a panel's field.
pub const IN_BLOCK: &str = "blocks.selected && pane.focused";

/// The bindings that hold while a block is selected, after the others: ↑
/// and ↓ move the selection, Escape ends it.
pub const BLOCK_SELECTED: [(&str, &str); 3] = [
    ("up", "blocks.select-previous"),
    ("down", "blocks.select-next"),
    ("escape", "blocks.deselect"),
];

/// The context of the keys of the line suggested at the prompt: while it
/// shows in the pane that has the keyboard.
pub const IN_SUGGESTION: &str = "suggestion && pane.focused";

/// The bindings that hold while a line is suggested, after the others: →
/// takes it, ⌥→ its next word, and Escape hides it.
pub const SUGGESTION: [(&str, &str); 3] = [
    ("right", "pane.take-suggestion"),
    ("alt+right", "pane.take-suggestion-word"),
    ("escape", "pane.hide-suggestion"),
];

/// The context of the keys that open the completions' popup: at a prompt
/// whose line Lokyr completes, as fish has its own; elsewhere they go to
/// the program.
pub const AT_PROMPT: &str = "pane.prompt && !pane.fish && !pane.read-only && pane.focused";

/// The context of the keys of that popup, while it shows: the keyboard
/// stays the pane's.
pub const IN_COMPLETIONS: &str = "completions.popup.open && pane.focused";

/// The context of those of its selected item.
pub const ON_COMPLETION: &str = "completions.popup.selected && pane.focused";

/// A binding of the completions': its keys, its command, its argument, if it
/// has one, and its context.
pub type OfCompletions = (
    &'static str,
    &'static str,
    Option<(&'static str, Value)>,
    &'static str,
);

/// The bindings of the completions' popup, after the others. ⌥Escape opens
/// it, and ⌃Space, second, as macOS keeps it for the input sources where
/// there are several; ↓ and ↑ move in it, ↑ and Return only once an item is
/// selected, as the shell takes them otherwise; Tab inserts the first item
/// where none is.
pub const COMPLETIONS: [OfCompletions; 7] = [
    ("alt+escape", "completions.show", None, AT_PROMPT),
    ("ctrl+space", "completions.show", None, AT_PROMPT),
    (
        "down",
        "completions.move",
        Some(("delta", Value::Integer(1))),
        IN_COMPLETIONS,
    ),
    (
        "up",
        "completions.move",
        Some(("delta", Value::Integer(-1))),
        ON_COMPLETION,
    ),
    ("enter", "completions.insert", None, ON_COMPLETION),
    (
        "tab",
        "completions.insert",
        Some(("goes-on", Value::Boolean(true))),
        IN_COMPLETIONS,
    ),
    ("escape", "completions.close", None, IN_COMPLETIONS),
];

/// The context of the copy mode's keys: while its badge shows, and the pane
/// has the keyboard, not a panel's field.
pub const IN_COPY_MODE: &str = "copy-mode.open && pane.focused";

/// The bindings of the copy mode, which hold in its context, after the
/// others: each of its keys, the command, its argument's name and its
/// value, a text, as vi's keys move and select, and tmux's copy mode has
/// them, of the US layout's characters, as `shift+4` for `$`.
pub const COPY_MODE: [(&str, &str, &str, &str); 41] = [
    // A cell, or a row, at a time.
    ("h", "copy-mode.move", "to", "left"),
    ("left", "copy-mode.move", "to", "left"),
    ("l", "copy-mode.move", "to", "right"),
    ("right", "copy-mode.move", "to", "right"),
    ("k", "copy-mode.move", "to", "up"),
    ("up", "copy-mode.move", "to", "up"),
    ("j", "copy-mode.move", "to", "down"),
    ("down", "copy-mode.move", "to", "down"),
    // By words, and by big words, of all but blanks.
    ("w", "copy-mode.move", "to", "word-next"),
    ("b", "copy-mode.move", "to", "word-previous"),
    ("e", "copy-mode.move", "to", "word-end"),
    ("shift+w", "copy-mode.move", "to", "big-word-next"),
    ("shift+b", "copy-mode.move", "to", "big-word-previous"),
    ("shift+e", "copy-mode.move", "to", "big-word-end"),
    // To a line's start, its first character, its last.
    ("home", "copy-mode.move", "to", "line-start"),
    ("shift+6", "copy-mode.move", "to", "line-first"),
    ("shift+4", "copy-mode.move", "to", "line-end"),
    ("end", "copy-mode.move", "to", "line-end"),
    // To the scrollback's top, and to the last row that shows something.
    ("g>g", "copy-mode.move", "to", "top"),
    ("shift+g", "copy-mode.move", "to", "bottom"),
    // To the view's top, middle and bottom rows.
    ("shift+h", "copy-mode.move", "to", "view-top"),
    ("shift+m", "copy-mode.move", "to", "view-middle"),
    ("shift+l", "copy-mode.move", "to", "view-bottom"),
    // By half a page, and by a page, the view with the cursor.
    ("ctrl+u", "copy-mode.move", "to", "half-page-up"),
    ("ctrl+d", "copy-mode.move", "to", "half-page-down"),
    ("ctrl+b", "copy-mode.move", "to", "page-up"),
    ("pageup", "copy-mode.move", "to", "page-up"),
    ("ctrl+f", "copy-mode.move", "to", "page-down"),
    ("pagedown", "copy-mode.move", "to", "page-down"),
    // By paragraphs, to the blank lines between them.
    ("shift+[", "copy-mode.move", "to", "paragraph-previous"),
    ("shift+]", "copy-mode.move", "to", "paragraph-next"),
    // A selection of cells, of lines, of a block.
    ("v", "copy-mode.select", "kind", "cells"),
    ("shift+v", "copy-mode.select", "kind", "lines"),
    ("ctrl+v", "copy-mode.select", "kind", "block"),
    // The selection's ends swapped, a copy, and the end.
    ("o", "copy-mode.act", "action", "swap"),
    ("y", "copy-mode.act", "action", "copy"),
    ("enter", "copy-mode.act", "action", "copy"),
    ("shift+y", "copy-mode.act", "action", "copy-line"),
    ("escape", "copy-mode.act", "action", "back"),
    ("q", "copy-mode.act", "action", "exit"),
    ("ctrl+c", "copy-mode.act", "action", "exit"),
];

/// The digits of a count in the copy mode, after its other keys: each of
/// its keys, and its value.
pub const COPY_MODE_COUNTS: [(&str, i64); 10] = [
    ("0", 0),
    ("1", 1),
    ("2", 2),
    ("3", 3),
    ("4", 4),
    ("5", 5),
    ("6", 6),
    ("7", 7),
    ("8", 8),
    ("9", 9),
];

/// The plugin of macOS's default shortcuts.
#[derive(Debug, Default)]
pub struct KeymapMacos;

impl Plugin for KeymapMacos {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        for (keys, command) in BINDINGS {
            cx.bind(Binding {
                keys: keys.to_owned(),
                command: command.to_owned(),
                args: Args::new(),
                when: None,
            })?;
        }
        for (keys, command, name, value) in ARGUED {
            cx.bind(Binding {
                keys: keys.to_owned(),
                command: command.to_owned(),
                args: Args::from([(name.to_owned(), Value::Integer(value))]),
                when: None,
            })?;
        }
        for (keys, command, direction) in DIRECTED {
            cx.bind(Binding {
                keys: keys.to_owned(),
                command: command.to_owned(),
                args: Args::from([("direction".to_owned(), Value::String(direction.to_owned()))]),
                when: None,
            })?;
        }
        for (keys, command) in BLOCKS {
            cx.bind(Binding {
                keys: keys.to_owned(),
                command: command.to_owned(),
                args: Args::new(),
                when: None,
            })?;
        }
        for (keys, command) in BLOCK_SELECTED {
            cx.bind(Binding {
                keys: keys.to_owned(),
                command: command.to_owned(),
                args: Args::new(),
                when: Some(IN_BLOCK.to_owned()),
            })?;
        }
        for (keys, command) in SUGGESTION {
            cx.bind(Binding {
                keys: keys.to_owned(),
                command: command.to_owned(),
                args: Args::new(),
                when: Some(IN_SUGGESTION.to_owned()),
            })?;
        }
        for (keys, command, argument, when) in COMPLETIONS {
            cx.bind(Binding {
                keys: keys.to_owned(),
                command: command.to_owned(),
                args: argument
                    .into_iter()
                    .map(|(name, value)| (name.to_owned(), value))
                    .collect(),
                when: Some(when.to_owned()),
            })?;
        }
        for (keys, command, name, value, when) in IN_PANELS {
            cx.bind(Binding {
                keys: keys.to_owned(),
                command: command.to_owned(),
                args: Args::from([(name.to_owned(), Value::Integer(value))]),
                when: Some(when.to_owned()),
            })?;
        }
        for (keys, command, name, value) in COPY_MODE {
            cx.bind(Binding {
                keys: keys.to_owned(),
                command: command.to_owned(),
                args: Args::from([(name.to_owned(), Value::String(value.to_owned()))]),
                when: Some(IN_COPY_MODE.to_owned()),
            })?;
        }
        for (keys, digit) in COPY_MODE_COUNTS {
            cx.bind(Binding {
                keys: keys.to_owned(),
                command: "copy-mode.count".to_owned(),
                args: Args::from([("digit".to_owned(), Value::Integer(digit))]),
                when: Some(IN_COPY_MODE.to_owned()),
            })?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
