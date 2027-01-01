//! The line that a plugin suggests for the one typed at a prompt: each
//! frame draws what the typed text lacks of it after the cursor, faint,
//! while the pane with the keyboard shows a line that it still goes on
//! from, and the key that takes it after it, as key caps whose click opens
//! its menu. Its commands take it whole or a word of it, typed for the
//! user into the panes that take their keys, of the line as it is then, or
//! hide it until that line changes; a key of theirs goes to the shell while
//! no suggestion shows.

use std::time::{Duration, Instant};

use lokyr_kernel::commands::{Args, Code, Error, Value};
use lokyr_kernel::keymap::{self, Keymap};
use lokyr_kernel::l10n::Arg;
use lokyr_kernel::plugins::{self, Plugins, host};
use lokyr_kernel::workspace::{Pane, PaneId};
use lokyr_platform_core::{
    ContextMenu, KeyCode, KeyEvent, KeyState, MenuItem, MouseButton, Platform, Point, WindowId,
};
use lokyr_render_core::{CellBatch, Item, Rect};
use lokyr_text_core::FontBackend;
use lokyr_ui_core::font::Font;
use lokyr_ui_core::pane as cells;
use lokyr_ui_core::theme::Tokens;
use lokyr_vt_core::terminal::Snapshot;

use super::menus::shortcut;
use super::{
    App, CLEAR_HISTORY, FORGET_COMMAND, HIDE_SUGGESTION, TAKE_SUGGESTION, TAKE_SUGGESTION_WORD,
};
use crate::Backend;
use crate::window::{NativeMenu, Window};

/// The keys' context while a suggestion shows in the pane with the
/// keyboard, which its commands' keys take.
pub(super) const CONTEXT: &str = "suggestion";

/// The item of the menu that turns off the plugin which suggests.
const TURN_OFF: &str = "suggestion:turn-off";

/// The file of the app's state that is there while a plugin's suggestions
/// show in place of the shells' own, which rest: the shells' integration
/// looks for it before each prompt.
pub(super) const REST: &str = "shell-suggestions-rest";

/// How long what the user typed counts before the line shows it: past it,
/// the line is what shows, as of keys that the shell made something else
/// of.
const AWAITED: Duration = Duration::from_secs(1);

/// The suggestion that a window shows, as its last frame drew it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Shown {
    /// The pane at whose prompt it shows.
    pub(crate) pane: PaneId,
    /// The namespace of the plugin that suggests it.
    pub(crate) plugin: String,
    /// The whole line.
    pub(crate) line: String,
    /// Where it draws, in pixels: the rows from the cursor's cell to its
    /// end, the key's caps too.
    pub(crate) area: Rect,
    /// Where the caps of the key that takes it draw, in pixels, if they do.
    pub(crate) caps: Option<Rect>,
}

/// The line typed at a pane's prompt at which the user hid what a window
/// suggested for it: none shows there until the line is another.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Hidden {
    pane: PaneId,
    /// The line up to the cursor.
    typed: String,
    /// Whether the prompt has shown it, which lags behind what is typed.
    seen: bool,
}

/// What the user typed at a pane's prompt that its line does not show yet,
/// as over a slow connection.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Ahead {
    pane: PaneId,
    /// The line up to the cursor once it shows them; none of a key whose
    /// effect only the shell knows, as Delete.
    line: Option<String>,
    /// When the user typed last.
    pub(super) at: Instant,
}

/// A suggestion as a frame draws it.
pub(super) struct Drawn<'a> {
    /// The namespace of the plugin that suggests it.
    pub(super) plugin: &'a str,
    /// The whole line.
    pub(super) line: &'a str,
    /// What the typed text lacks of it.
    pub(super) rest: &'a str,
    /// Whether the key that takes it shows after it.
    pub(super) key_cap: bool,
}

/// The suggestion that the window of `state` shows at the prompt of
/// `pane`, its pane with the keyboard: while the line typed there, as the
/// frame shows it, ends at the cursor and an active plugin's line goes on
/// from it, on the terminal's screen, neither scrolled back nor held by a
/// mode of the keyboard's; none while an input method composes, in a pane
/// that takes no input or hides it, nor of a shell that suggests its own.
pub(super) fn shown<'a, B: Backend>(
    plugins: &'a Plugins,
    state: &Window<B>,
    pane: &Pane,
) -> Option<Drawn<'a>> {
    let line = pane.shown_line()?;
    if line.below || !line.after.is_empty() || line.before.is_empty() {
        return None;
    }
    if hides(state, pane, &line.before) {
        return None;
    }
    let id = host::PaneId::from(pane.id());
    let (plugin, suggestion) = plugins.suggestion(id, &line.before)?;
    let snapshot = pane.snapshot();
    let takes_keys = state.pane_has_focus()
        && state.preedit.is_none()
        && !pane.read_only()
        && !pane.is_kept()
        && !plugins.holds_cursor(id)
        && snapshot.offset() == 0
        && snapshot.fraction() == 0.0;
    (takes_keys && !pane.hides_input() && !pane.shell_suggests()).then(|| Drawn {
        plugin,
        line: &suggestion.line,
        rest: &suggestion.line[line.before.len()..],
        key_cap: suggestion.key_cap,
    })
}

/// Whether the user hid what the window of `state` suggested for `typed` at
/// the prompt of `pane`.
fn hides<B: Backend>(state: &Window<B>, pane: &Pane, typed: &str) -> bool {
    let hidden = state.hidden_suggestion.as_ref();
    hidden.is_some_and(|hidden| hidden.pane == pane.id() && hidden.typed == typed)
}

/// Lets go of the line at which the user hid a suggestion in the window of
/// `state` once `pane`, its pane with the keyboard, shows another.
pub(super) fn settle_hidden<B: Backend>(state: &mut Window<B>, pane: &Pane) {
    let other = |hidden: &mut Hidden| {
        if hidden.pane != pane.id() {
            return false;
        }
        let Some(line) = pane.shown_line() else {
            return true;
        };
        let shows = line.before == hidden.typed;
        let comes = !hidden.seen && hidden.typed.starts_with(&line.before);
        hidden.seen |= shows;
        !shows && !comes
    };
    state.hidden_suggestion.take_if(other);
}

/// Draws `shown`, the suggestion of the prompt of `pane`, over `batch`, the
/// cells of its `snapshot`, whose grid's corner is `corner`, in pixels:
/// faint, of `opacity`, with the caps of `keys` after it, of `tokens`, at
/// `scale`, of thin strokes where the window is `dark`. What shows, and the
/// caps' items, over the cells; `None` where it has no room.
pub(super) fn draw<F: FontBackend>(
    (batch, snapshot): (&mut CellBatch, &Snapshot),
    (pane, shown, keys): (PaneId, &Drawn<'_>, Option<&str>),
    corner: (i32, i32),
    opacity: f32,
    (tokens, scale, dark): (&Tokens, f32, bool),
    font: &mut Font<F>,
) -> Option<(Shown, Vec<Item>)> {
    let cell = *font.cell();
    let width = keys.map_or(0.0, |keys| cells::key_width(font, keys, scale));
    let columns = (width / cell.width as f32).ceil() as u16;
    let drew = cells::suggest(batch, snapshot, &cell, shown.rest, (opacity, columns), font)?;
    let cursor = snapshot.cursor().position;
    let at = |column: u16, row: u16| {
        (
            corner.0 + (u32::from(column) * cell.width) as i32,
            corner.1 + (u32::from(row) * cell.height) as i32,
        )
    };
    let (items, caps) = drew
        .key
        .zip(keys)
        .map(|((column, row), keys)| {
            let (left, top) = at(column, row);
            let place = (left, top, cell.height);
            cells::key_caps(font, tokens, keys, place, (scale, dark))
        })
        .unzip();
    // From the cursor's cell to the end of its last one, across the grid
    // where it goes on to the next row.
    let caps: Option<Rect> = caps;
    let (first, last) = if drew.end.1 == cursor.y {
        (cursor.x, drew.end.0)
    } else {
        (0, batch.columns)
    };
    let (left, top) = at(first, cursor.y);
    let (right, bottom) = at(last, drew.end.1 + 1);
    let right = caps.map_or(right, |caps| right.max(caps.x + caps.width as i32));
    let shown = Shown {
        pane,
        plugin: shown.plugin.to_owned(),
        line: shown.line.to_owned(),
        area: Rect {
            x: left,
            y: top,
            width: right.saturating_sub(left).max(0) as u32,
            height: bottom.saturating_sub(top).max(0) as u32,
        },
        caps,
    };
    Some((shown, items.unwrap_or_default()))
}

/// What `pane`, whose window's `state` shows a suggestion there, still
/// lacks of it, of the line as it is now, with what the user typed that it
/// does not show yet: none of a line that the suggestion does not go on
/// from any more, nor right after a key whose effect did not show yet.
fn to_take<B: Backend>(state: &Window<B>, pane: &Pane, now: Instant) -> Option<String> {
    let shown = state.suggestion.as_ref()?;
    if shown.pane != pane.id() || pane.read_only() {
        return None;
    }
    let live = pane.typed_line()?;
    if live.below || !live.after.is_empty() {
        return None;
    }
    let typed = typed_before(state, pane, &live, now)?;
    if hides(state, pane, typed) {
        return None;
    }
    let rest = shown.line.strip_prefix(typed)?;
    (!rest.is_empty()).then(|| rest.to_owned())
}

/// The text before the cursor of the prompt of `pane`, whose terminal shows
/// `live`, with what the user typed in its window, of `state`, that it does
/// not show yet; none right after a key whose effect did not show yet, or a
/// paste.
fn typed_before<'a, B: Backend>(
    state: &'a Window<B>,
    pane: &Pane,
    live: &'a host::TypedLine,
    now: Instant,
) -> Option<&'a str> {
    if sent_unseen(pane, now) {
        return None;
    }
    let ahead = state
        .ahead
        .as_ref()
        .filter(|ahead| ahead.pane == pane.id() && now.duration_since(ahead.at) < AWAITED);
    match ahead {
        Some(ahead) => {
            let line = ahead.line.as_deref()?;
            Some(if line.starts_with(&live.before) {
                line
            } else {
                &live.before
            })
        }
        None => Some(&live.before),
    }
}

/// Whether the line that `pane` shows may lack a paste, or a text that a
/// key sends, that went less than [`AWAITED`] before `now`.
fn sent_unseen(pane: &Pane, now: Instant) -> bool {
    pane.sent_unseen()
        .is_some_and(|at| now.saturating_duration_since(at) < AWAITED)
}

/// Whether the command `name` takes a suggestion or hides it, whose key goes
/// to the shell while there is none.
pub(super) fn takes(name: &str) -> bool {
    [TAKE_SUGGESTION, TAKE_SUGGESTION_WORD, HIDE_SUGGESTION].contains(&name)
}

/// What a key of a command that takes a suggestion, or hides it, does in
/// the pane with the keyboard.
pub(super) enum Takes {
    /// It takes it.
    It,
    /// Nothing, as the key was held since before the suggestion came, as
    /// Right is to go to the line's end.
    Nothing,
    /// It goes to the shell, as there is nothing to take.
    Shell,
}

/// What `key`, bound to `command`, which takes a suggestion or hides it,
/// does in `pane`: Escape hides one at a prompt where it does nothing else
/// alone, and is the shell's elsewhere, as in vi's keys, which it ends the
/// typing of.
pub(super) fn key_takes<B: Backend>(
    state: &Window<B>,
    pane: Option<&Pane>,
    (command, key): (&str, &KeyEvent),
) -> Takes {
    let is_free = |pane: &&Pane| {
        command != HIDE_SUGGESTION || key.code != KeyCode::Escape || pane.shown_line_idle_escape()
    };
    let takes = pane
        .filter(is_free)
        .is_some_and(|pane| to_take(state, pane, Instant::now()).is_some());
    match takes {
        true if key.state == KeyState::Repeated && !state.taken.contains(&key.code) => {
            Takes::Nothing
        }
        true => Takes::It,
        false => Takes::Shell,
    }
}

/// Notes in `state` that the user typed `text` in `pane`, or, of none, a
/// key whose effect on its line only the shell knows.
pub(super) fn typed<B: Backend>(state: &mut Window<B>, pane: &Pane, text: Option<&str>) {
    let Some(told) = pane.shown_line() else {
        state.ahead = None;
        return;
    };
    let now = Instant::now();
    let before = match state.ahead.take() {
        Some(ahead) if ahead.pane == pane.id() && now.duration_since(ahead.at) < AWAITED => {
            ahead.line
        }
        _ => (told.at_end() && !sent_unseen(pane, now)).then(|| told.before.clone()),
    };
    state.ahead = Some(Ahead {
        pane: pane.id(),
        line: before.zip(text).map(|(before, text)| before + text),
        at: now,
    });
}

/// Lets go of what the user typed in `state`'s window as output of `pane`
/// shows it, or shows a line that it did not go on from.
pub(super) fn settle_typed<B: Backend>(state: &mut Window<B>, pane: &Pane) {
    let awaited = state.ahead.as_ref().is_some_and(|ahead| {
        ahead.pane == pane.id()
            && ahead.line.as_ref().is_some_and(|line| {
                pane.shown_line().is_some_and(|shown| {
                    line.len() > shown.before.len() && line.starts_with(&shown.before)
                })
            })
    });
    if !awaited {
        state.ahead = None;
    }
}

/// The keys of `command` that `keymap` holds while a suggestion shows, as
/// `writer` writes them.
pub(super) fn keys(
    keymap: &Keymap,
    command: &str,
    writer: fn(lokyr_platform_core::Shortcut) -> String,
) -> Option<String> {
    keymap
        .key_in(command, &["pane.focused", CONTEXT])
        .and_then(shortcut)
        .map(writer)
}

impl<B: Backend> App<B> {
    /// Types what the pane with the keyboard of the window that acts, or
    /// has the focus, lacks of the suggestion that it shows, or its next
    /// word alone, into it and the panes that its input goes to.
    pub(super) fn take_suggestion(
        &mut self,
        platform: &mut dyn Platform,
        whole: bool,
    ) -> Result<(), Error> {
        let none = || Error::new(Code::Failed, "no suggestion shows at the prompt");
        let window = self
            .acting
            .or_else(|| platform.focused_window())
            .ok_or_else(none)?;
        let now = Instant::now();
        let state = self.windows.get_mut(&window).ok_or_else(none)?;
        let pane = self.workspace.focused(state.window).ok_or_else(none)?;
        let rest = to_take(state, pane, now).ok_or_else(none)?;
        let taken = if whole {
            rest.as_str()
        } else {
            &rest[..lokyr_ui_core::field::word_end(&rest)]
        };
        typed(state, pane, Some(taken));
        for pane in self.workspace.broadcast_panes(pane.id()) {
            if let Some(pane) = self.workspace.pane(pane) {
                pane.text(taken);
            }
        }
        state.blink.restart(now);
        self.close_typing_panels(platform, window);
        self.typed_into(window);
        platform.request_frame(window);
        Ok(())
    }

    /// Hides the suggestion that the window that acts, or has the focus,
    /// shows in its pane with the keyboard, until the line typed there is
    /// another.
    pub(super) fn hide_suggestion(&mut self, platform: &mut dyn Platform) -> Result<(), Error> {
        let none = || Error::new(Code::Failed, "no suggestion shows at the prompt");
        let window = self
            .acting
            .or_else(|| platform.focused_window())
            .ok_or_else(none)?;
        let now = Instant::now();
        let state = self.windows.get_mut(&window).ok_or_else(none)?;
        let pane = self.workspace.focused(state.window).ok_or_else(none)?;
        to_take(state, pane, now).ok_or_else(none)?;
        let live = pane.typed_line().ok_or_else(none)?;
        let typed = typed_before(state, pane, &live, now).ok_or_else(none)?;
        state.hidden_suggestion = Some(Hidden {
            pane: pane.id(),
            typed: typed.to_owned(),
            seen: live.before == typed,
        });
        platform.request_frame(window);
        Ok(())
    }

    /// Types at the prompt of `pane` what its line lacks of `completion`,
    /// as a plugin asks for the user, into it and the panes that its input
    /// goes to: the characters that go, each of a Backspace, then the text;
    /// nothing of a line that is another by now.
    pub(super) fn complete_line(
        &mut self,
        platform: &mut dyn Platform,
        pane: PaneId,
        completion: &host::LineCompletion<'_>,
    ) {
        let Some(window) = self.window_of(pane) else {
            return;
        };
        let now = Instant::now();
        let (Some(state), Some(found)) = (self.windows.get_mut(&window), self.workspace.pane(pane))
        else {
            return;
        };
        let left = found.typed_line().and_then(|live| {
            typed_before(state, found, &live, now).and_then(|typed| completion.left(typed))
        });
        let Some((erase, insert)) = left.filter(|_| !found.read_only()) else {
            return;
        };
        typed(state, found, (erase == 0).then_some(insert.as_str()));
        let backspace = keymap::Combo {
            mods: keymap::Mods::default(),
            press: keymap::Press::Named(keymap::Named::Backspace),
        };
        for pane in self.workspace.broadcast_panes(pane) {
            if let Some(pane) = self.workspace.pane(pane) {
                for _ in 0..erase {
                    lokyr_kernel::typed::send(pane, backspace);
                }
                pane.text(&insert);
            }
        }
        state.blink.restart(now);
        let focused = self.workspace.focused(state.window).map(Pane::id);
        if focused == Some(pane) {
            self.close_typing_panels(platform, window);
            self.typed_into(window);
        }
        platform.request_frame(window);
    }

    /// Has the shells' own suggestions rest, or come back, from each
    /// shell's next prompt on, as the plugins ask it now.
    pub(super) fn settle_shell_suggestions(&mut self) {
        let rest = self.plugins.replaces_shell_suggestions();
        let Some(file) = self
            .environment
            .shell_suggestions
            .as_ref()
            .filter(|_| self.shell_suggestions_rest != Some(rest) && !self.benched)
        else {
            return;
        };
        self.shell_suggestions_rest = Some(rest);
        let done = if rest {
            file.parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| std::fs::write(file, ""))
        } else {
            match std::fs::remove_file(file) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                done => done,
            }
        };
        if let Err(error) = done {
            eprintln!("lokyr: {}: {error}", file.display());
        }
    }

    /// A press of `button` at `position` in `window` over the key caps of
    /// the suggestion that it shows opens the suggestion's menu there.
    /// Whether it did.
    pub(super) fn suggestion_button(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        button: MouseButton,
        position: Point,
    ) -> bool {
        if !matches!(button, MouseButton::Left | MouseButton::Right) {
            return false;
        }
        let Some(scale) = platform.window_scale(window) else {
            return false;
        };
        let Some(state) = self.windows.get(&window) else {
            return false;
        };
        let Some(shown) = state.suggestion.as_ref().filter(|shown| {
            // A floating pane's box in front of it takes the press.
            let front = super::floating::front_at(&state.floating_rooms, position, scale);
            front.is_none_or(|(pane, _)| pane == shown.pane)
                && shown
                    .caps
                    .is_some_and(|caps| super::scrollbars::holds(caps, position, scale))
        }) else {
            return false;
        };
        let shown = shown.clone();
        let item = |text: &str, command: &str| MenuItem::Command {
            title: self.texts.text(text),
            command: command.to_owned(),
            shortcut: self
                .keymap
                .key_in(command, &["pane.focused", CONTEXT])
                .and_then(shortcut),
        };
        let menu = ContextMenu {
            items: vec![
                item("command-pane-take-suggestion", TAKE_SUGGESTION),
                item("command-pane-take-suggestion-word", TAKE_SUGGESTION_WORD),
                item("command-pane-hide-suggestion", HIDE_SUGGESTION),
                MenuItem::Separator,
                item("suggestion-forget", FORGET_COMMAND),
                item("command-history-clear", CLEAR_HISTORY),
                MenuItem::Separator,
                item("suggestion-turn-off", TURN_OFF),
            ],
            ..ContextMenu::default()
        };
        platform.show_context_menu(window, position, &menu);
        if let Some(state) = self.windows.get_mut(&window) {
            state.native.push_back(NativeMenu::Suggestion {
                line: shown.line,
                plugin: shown.plugin,
            });
        }
        true
    }

    /// The item `command` of the menu of the suggestion `line`, of the
    /// plugin of the namespace `plugin`, was chosen in `window`.
    pub(super) fn suggestion_chosen(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        (line, plugin): (&str, &str),
        command: &str,
    ) {
        match command {
            TURN_OFF => self.set_plugin_enabled(platform, plugin, false),
            TAKE_SUGGESTION | TAKE_SUGGESTION_WORD => {
                let acting = self.acting.replace(window);
                // The suggestion may have gone while the menu was open.
                let _ = self.take_suggestion(platform, command == TAKE_SUGGESTION);
                self.acting = acting;
            }
            HIDE_SUGGESTION => {
                let acting = self.acting.replace(window);
                let _ = self.hide_suggestion(platform);
                self.acting = acting;
            }
            FORGET_COMMAND => {
                let line = Value::String(line.to_owned());
                self.run(
                    platform,
                    FORGET_COMMAND,
                    Args::from([("line".to_owned(), line)]),
                );
            }
            CLEAR_HISTORY => self.run(platform, CLEAR_HISTORY, Args::new()),
            _ => {}
        }
    }

    /// Lets go every pane's suggestion as the user forgot commands that it
    /// may be of, and tells the plugins the lines typed again, for those
    /// that they suggest now.
    pub(super) fn forget_suggestions(&mut self, platform: &mut dyn Platform) {
        for pane in self.workspace.panes_mut() {
            if pane.shown_line().is_some() {
                self.plugins.post(plugins::Event::LineChanged {
                    pane: pane.id().into(),
                    line: None,
                });
                pane.tell_line_again();
            }
        }
        self.request_frames(platform);
    }

    /// What a client of accessibility reads of the suggestion `shown`, as
    /// VoiceOver does as it comes: its line, and the key that takes it.
    pub(super) fn suggestion_label(&self, platform: &dyn Platform, shown: &Shown) -> String {
        let keys = keys(&self.keymap, TAKE_SUGGESTION, platform.shortcut_writer());
        match keys {
            Some(keys) => self.texts.text_with(
                "access-suggestion-keys",
                &[("line", Arg::Text(&shown.line)), ("keys", Arg::Text(&keys))],
            ),
            None => self
                .texts
                .text_with("access-suggestion", &[("line", Arg::Text(&shown.line))]),
        }
    }
}
