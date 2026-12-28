//! Built-in plugin of the command line's completions: a popup under the
//! word at the prompt's cursor, of what completes it: the files, folders
//! and commands that the host finds, or, as a key asks for them, what the
//! pane's zsh completes it with, then the commands run before that go on
//! from the typed line. A key opens it, or typing, as the config says;
//! ↑ and ↓ move in it, Return and Tab insert, and Escape closes it, while
//! the keyboard stays the pane's, so that the text typed still goes to the
//! shell and narrows it down. Where the config asks for it, Tab at zsh's
//! prompt inserts what completes the word, or opens the popup of several,
//! and goes to the shell where zsh finds nothing. Like every built-in
//! plugin, it depends only on the plugin SDK.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::time::Duration;

use lokyr_plugin_sdk::command::{Args, Category, Code, Command, Error, Kind, Param, Value};
use lokyr_plugin_sdk::event::WorkspaceEvent;
use lokyr_plugin_sdk::host::{
    AskShell, Binding, BroadcastTo, Completion, PaneId, PastCommand, TypedLine,
};
use lokyr_plugin_sdk::message::{Data, Event};
use lokyr_plugin_sdk::plugin::{Cx, Plugin};
use lokyr_plugin_sdk::ui::{Anchor, PanelId, PanelOptions, Role, UiEvent, ViewId};
use lokyr_plugin_sdk::view::{Node, UiEventKind};

mod popup;

use popup::{Popup, Texts, What};

lokyr_plugin_sdk::export_plugin!(Completions);

/// The command that opens the popup, or closes the one that it opened.
const SHOW: &str = "completions.show";

/// The command that moves the popup's selection.
const MOVE: &str = "completions.move";

/// The command that inserts the popup's selected item.
const INSERT: &str = "completions.insert";

/// The command that closes the popup.
const CLOSE: &str = "completions.close";

/// The command of Tab at zsh's prompt, in the shell's place.
const COMPLETE: &str = "completions.complete";

/// The key that runs it, as the config asks.
const TAB: &str = "tab";

/// The popup's panel, whose contexts the keys name:
/// `completions.popup.open` and `completions.popup.selected`.
const POPUP: &str = "popup";

/// The panel that tells that nothing completes the word.
const NOTHING: &str = "nothing";

/// How long that panel shows.
const NOTHING_SHOWS: Duration = Duration::from_secs(2);

/// How many names an ask takes.
const MOST_NAMES: usize = 256;

/// How many commands run before the popup shows, after the names.
const MOST_PAST: usize = 16;

/// How many characters typed between two looks of the host at the line
/// tell keys, rather than a paste or a line of the shell's history.
const MOST_TYPED: usize = 2;

/// The catalogs of the plugin's texts, by their languages.
const CATALOGS: [(&str, &str); 2] = [
    ("en", include_str!("../locales/en/completions.ftl")),
    ("it", include_str!("../locales/it/completions.ftl")),
];

/// The texts in English, for a host that gives none.
const ENGLISH: [(&str, &str); 3] = [
    ("completions-list", "Completions"),
    ("completions-history", "History"),
    ("completions-none", "No Completions"),
];

/// When the popup opens as the user types, as the config says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum AsYouType {
    /// Never: a key opens it.
    #[default]
    Never,
    /// For a command's name and what follows it.
    Always,
    /// For what follows a command's name alone.
    Parameters,
}

/// The plugin: when its popup opens, the lines typed at the panes'
/// prompts, the look under way and the popup.
#[derive(Debug, Default)]
pub struct Completions {
    as_you_type: AsYouType,
    /// Whether Tab at zsh's prompt is its own, as the config says.
    replaces_tab: bool,
    /// Whether it follows the lines typed at the prompts, which the host
    /// then tells it at each change: from its first popup on, or its start
    /// where typing opens them.
    follows: bool,
    lines: BTreeMap<PaneId, TypedLine>,
    look: Option<Look>,
    popup: Option<Popup>,
    /// The closings of the popup that it asked for, whose events it leaves,
    /// as it may have opened it anew since.
    closing: usize,
    /// The word that the user closed the popup of, or completed: it does
    /// not open for it again as they type on.
    dismissed: Option<Word>,
    /// The line that an item inserted makes, until the shell shows it.
    awaited: Option<Awaited>,
    /// The timer that closes the panel of nothing found, while it shows.
    nothing: Option<u64>,
}

/// A word of the line at a pane's prompt.
#[derive(Debug)]
struct Word {
    pane: PaneId,
    /// The line's text before it.
    before: String,
}

impl Word {
    /// Whether the line of `before` the cursor, at `pane`'s prompt, is still
    /// at this word: not past a space or a `/`, nor at one before it, nor
    /// once all of it was erased, as another comes in its place.
    fn holds(&self, pane: PaneId, before: &str) -> bool {
        self.pane == pane
            && before
                .strip_prefix(self.before.as_str())
                .is_some_and(|word| !word.is_empty() && !word.contains([' ', '/']))
    }
}

/// The line that an item inserted makes.
#[derive(Debug)]
struct Awaited {
    pane: PaneId,
    /// The text before the cursor that it was inserted at.
    from: String,
    /// The one that comes of it.
    target: String,
    /// Whether the popup goes on with that line, as into the folder
    /// inserted, and whether it asks the shell then.
    goes_on: bool,
    shell: bool,
}

/// A look at what completes a line: what the host finds, and the commands
/// run before that go on from it, each of an answer of its own.
#[derive(Debug)]
struct Look {
    pane: PaneId,
    /// The line's text before the cursor that it is for.
    line: String,
    by: By,
    names: Asked<Names>,
    /// The ask of the names, while the shell has still to tell its own
    /// after those that came.
    more: Option<u64>,
    past: Asked<Vec<PastCommand>>,
}

/// What asks for a look.
#[derive(Clone, Copy, Debug, Default)]
struct By {
    /// Whether the popup is one that the user's key opened, or opens.
    key: bool,
    /// Whether the user asks now, to whom a look that finds nothing tells
    /// so.
    asked: bool,
    /// Whether the pane's shell is asked too: at a key alone, as it may run
    /// programs, and as the popup that a key opened goes on.
    shell: AskShell,
    /// Whether it is Tab in the shell's place, which inserts the only one,
    /// and goes to the shell where there is none.
    tab: bool,
}

impl By {
    /// Tab at zsh's prompt.
    const TAB: Self = Self {
        key: true,
        asked: false,
        shell: AskShell::Alone,
        tab: true,
    };
}

/// An ask of the host's.
#[derive(Debug)]
enum Asked<T> {
    /// Under way, by its id.
    Waits(u64),
    /// Answered.
    Came(T),
}

impl<T> Asked<T> {
    /// The ask that `asked` made, or `none` of one refused.
    fn of(asked: Result<u64, Error>, none: T) -> Self {
        asked.map_or(Self::Came(none), Self::Waits)
    }

    /// Takes `answer` of the ask `id`, if it is this one.
    fn take(&mut self, id: u64, answer: impl FnOnce() -> T) -> bool {
        let is_it = matches!(self, Self::Waits(waits) if *waits == id);
        if is_it {
            *self = Self::Came(answer());
        }
        is_it
    }
}

/// What the host found that completes a word.
#[derive(Debug, Default)]
struct Names {
    /// The line's text before the cursor that they go on from.
    line: String,
    /// Whether the word is a command's name.
    command: bool,
    /// How many of the line's characters come before the name that they
    /// complete.
    start: usize,
    /// The cell where that name starts; none where Lokyr completes nothing.
    cell: Option<(u16, i64)>,
    completions: Vec<Completion>,
}

impl Completions {
    /// Takes the config's section.
    fn configure(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        let config = match cx.config()? {
            Data::Map(config) => config,
            _ => BTreeMap::new(),
        };
        self.as_you_type = match config.get("as-you-type") {
            Some(Data::Text(when)) if when == "always" => AsYouType::Always,
            Some(Data::Text(when)) if when == "parameters" => AsYouType::Parameters,
            _ => AsYouType::Never,
        };
        let replaces = config.get("replace-zsh-tab") == Some(&Data::Boolean(true));
        if replaces && !self.replaces_tab {
            cx.bind(Binding {
                keys: TAB.to_owned(),
                command: COMPLETE.to_owned(),
                args: Args::new(),
                when: Some(format!(
                    "{AT_ZSH} && pane.focused && !completions.{POPUP}.open"
                )),
            })?;
        } else if !replaces && self.replaces_tab {
            cx.unbind(TAB)?;
        }
        self.replaces_tab = replaces;
        match self.as_you_type {
            AsYouType::Never => Ok(()),
            AsYouType::Always | AsYouType::Parameters => self.follow(cx),
        }
    }

    /// Follows the lines typed at the prompts, if it does not yet.
    fn follow(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        if !self.follows {
            cx.subscribe(&["line-changed"])?;
            self.follows = true;
        }
        Ok(())
    }

    /// The user's key: the popup of the word at the prompt's cursor, of its
    /// first item selected, or closed where the key opened it.
    fn show(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        let Some(pane) = cx.focused_pane() else {
            return Ok(());
        };
        if let Some(popup) = self.popup.as_mut().filter(|popup| popup.pane == pane) {
            if popup.by_key {
                self.dismiss(cx);
                return Ok(());
            }
            // One that typing opened is the key's from here on.
            popup.by_key = true;
            popup.selected = popup.first();
            self.render(cx)?;
            if let Some(line) = cx.typed_line(pane)? {
                let by = By {
                    key: true,
                    shell: AskShell::Now,
                    ..By::default()
                };
                self.look_at(cx, pane, &line, by);
            }
            return Ok(());
        }
        self.follow(cx)?;
        self.dismissed = None;
        self.awaited = None;
        match cx.typed_line(pane)? {
            Some(line) => {
                let by = By {
                    key: true,
                    asked: true,
                    shell: AskShell::Now,
                    tab: false,
                };
                self.look_at(cx, pane, &line, by);
                self.finish(cx)
            }
            None => self.found_nothing(cx, pane),
        }
    }

    /// Tab at zsh's prompt, in the shell's place: the only completion that
    /// zsh finds, inserted, or the popup of several; and the shell's own
    /// Tab where it finds none, or where it knows better: a cursor within a
    /// word, a list under the line, and panes that take the keys together,
    /// each of its own folder.
    fn complete(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        let Some(pane) = cx.focused_pane() else {
            return Ok(());
        };
        if self.popup.as_ref().is_some_and(|popup| popup.pane == pane) {
            return self.insert(cx, None, true);
        }
        let line = cx.typed_line(pane)?.filter(|line| {
            let within = !line.at_end() && !line.after.starts_with(char::is_whitespace);
            !line.below && !within && !line.before.trim().is_empty()
        });
        let Some(line) = line.filter(|_| !broadcasts(cx, pane)) else {
            self.look.take_if(|look| look.pane == pane);
            return to_the_shell(cx, pane);
        };
        let of_it = |look: &Look| look.by.tab && look.pane == pane && look.line == line.before;
        if self.look.as_ref().is_some_and(of_it) {
            // Pressed again before the first was answered.
            return Ok(());
        }
        self.follow(cx)?;
        self.dismissed = None;
        self.awaited = None;
        self.look_at(cx, pane, &line, By::TAB);
        self.finish_tab(cx)
    }

    /// Does what Tab does with what zsh found, once it came: none, the only
    /// one, or the popup of several, which waits for the commands run
    /// before too.
    fn finish_tab(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        let Some(Look {
            names: Asked::Came(names),
            ..
        }) = &self.look
        else {
            return Ok(());
        };
        if names.completions.len() > 1 {
            return self.finish(cx);
        }
        let Some(Look {
            pane,
            line,
            names: Asked::Came(names),
            ..
        }) = self.look.take()
        else {
            return Ok(());
        };
        let Some(only) = names.completions.first() else {
            return to_the_shell(cx, pane);
        };
        let insert = if only.goes_on {
            only.insert.clone()
        } else {
            format!("{} ", only.insert)
        };
        self.type_in(cx, pane, &line, (only.erase, &insert), None)?;
        Ok(())
    }

    /// Asks for what completes `line` at `pane`'s prompt, in place of the
    /// look under way, as `by` asks.
    fn look_at(&mut self, cx: &mut Cx<'_>, pane: PaneId, line: &TypedLine, by: By) {
        let names = cx.completions(pane, MOST_NAMES, by.shell);
        // A command run before goes on from the whole line, so at its end
        // alone; one typed after a space is kept out of the history.
        let past = (line.at_end() && !line.below && !line.before.starts_with(' '))
            .then(|| cx.past_commands(pane, &line.before, MOST_PAST));
        self.look = Some(Look {
            pane,
            line: line.before.clone(),
            by,
            names: Asked::of(names, Names::default()),
            more: None,
            past: past.map_or(Asked::Came(Vec::new()), |past| Asked::of(past, Vec::new())),
        });
    }

    /// Shows what the look found, once both of its answers came: in the
    /// popup that shows, or in a new one; none of nothing found. The look
    /// goes on while the shell has still to tell its own.
    fn finish(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        let Some(Look {
            pane,
            line,
            by,
            names: Asked::Came(names),
            more,
            past: Asked::Came(past),
        }) = self
            .look
            .take_if(|look| matches!((&look.names, &look.past), (Asked::Came(_), Asked::Came(_))))
        else {
            return Ok(());
        };
        if let Some(id) = more {
            let none = names.completions.is_empty() && past.is_empty();
            let asked = by.asked && none;
            self.look = Some(Look {
                pane,
                line,
                by: By { asked, ..by },
                names: Asked::Waits(id),
                more: None,
                past: Asked::Came(past.clone()),
            });
        }
        let shown = self.popup.as_ref().filter(|popup| popup.pane == pane);
        // One that no key opened is of names, and opens for the words that
        // the config says.
        let other_word =
            || shown.is_none() && self.as_you_type == AsYouType::Parameters && names.command;
        let wanted = by.key || !(names.completions.is_empty() || other_word());
        let history = message(cx, "completions-history");
        let items = popup::items(&names, &past, &history);
        // The cell of a prompt that its shell draws again at that moment is
        // not told: the popup stays where it is, or goes under the cursor.
        let cell = names.cell.or_else(|| {
            let stays = shown.filter(|shown| shown.start == names.start);
            match stays {
                _ if names.line.is_empty() => None,
                Some(shown) => Some(shown.cell),
                None => cx.cursor_cell(pane).ok().flatten(),
            }
        });
        let Some(cell) = cell.filter(|_| wanted && !items.is_empty()) else {
            self.close(cx);
            return if by.asked && more.is_none() {
                self.found_nothing(cx, pane)
            } else {
                Ok(())
            };
        };
        let size = cx.font_size().unwrap_or(popup::SIZE);
        let mut popup = Popup::new(pane, by.key, &names, items, size);
        popup.shell = by.shell != AskShell::Never;
        popup.pending = more.is_some();
        if let Some(shown) = shown {
            popup.goes_on_from(shown);
        }
        // Under the word's start, and under the row of the cursor where the
        // word goes on in it.
        let cursor = cx.cursor_cell(pane).ok().flatten();
        popup.cell = (cell.0, cursor.map_or(cell.1, |(_, row)| row.max(cell.1)));
        popup.cursor = cursor.map(|(_, row)| row);
        let stays = shown.is_some_and(|shown| shown.cell == popup.cell);
        if !stays {
            self.close(cx);
            cx.open_panel(POPUP, options(popup.anchor(), Role::Overlay, true))?;
        }
        self.popup = Some(popup);
        self.render(cx)
    }

    /// Puts the popup under its word again, where the prompt moved to other
    /// rows with the same line, as Control-L clears the screen.
    fn follow_prompt(&mut self, cx: &mut Cx<'_>, pane: PaneId) -> Result<(), Error> {
        let Some((_, row)) = cx.cursor_cell(pane)? else {
            return Ok(());
        };
        let Some(popup) = &mut self.popup else {
            return Ok(());
        };
        let by = popup.cursor.map_or(0, |cursor| row - cursor);
        if by == 0 {
            return Ok(());
        }
        popup.cell.1 += by;
        popup.cursor = Some(row);
        let options = options(popup.anchor(), Role::Overlay, true);
        self.shut(cx);
        cx.open_panel(POPUP, options)?;
        self.render(cx)
    }

    /// Shows the popup as it is now, of its item selected.
    fn render(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        let Some(popup) = &self.popup else {
            return Ok(());
        };
        let view = ViewId::Panel(PanelId::from(POPUP));
        cx.request_render(view.clone())?;
        match popup.selected {
            Some(item) => cx.select(view, popup::LIST, item),
            None => Ok(()),
        }
    }

    /// Tells, for a while, that nothing completes the word at `pane`'s
    /// cursor.
    fn found_nothing(&mut self, cx: &mut Cx<'_>, pane: PaneId) -> Result<(), Error> {
        match self.nothing.take() {
            Some(timer) => cx.cancel_timer(timer)?,
            None => {
                let mut options = options(Anchor::Cursor(pane), Role::Tooltip, true);
                options.close_typing = true;
                cx.open_panel(NOTHING, options)?;
            }
        }
        self.nothing = Some(cx.start_timer(NOTHING_SHOWS, false)?);
        Ok(())
    }

    /// Closes the popup, if it shows.
    fn close(&mut self, cx: &mut Cx<'_>) {
        if self.popup.take().is_some() {
            self.shut(cx);
        }
    }

    /// Closes its panel, whose close that the host tells is the plugin's.
    fn shut(&mut self, cx: &mut Cx<'_>) {
        if cx.close_panel(POPUP).is_ok() {
            self.closing += 1;
        }
    }

    /// Closes the popup, or ends the look that would open it, for the word
    /// that it is of, as the user asks.
    fn dismiss(&mut self, cx: &mut Cx<'_>) {
        if let Some(popup) = &self.popup {
            self.dismissed = Some(popup.word());
        }
        self.look = None;
        self.close(cx);
    }

    /// Leaves everything of `pane`, whose prompt went, or whose keyboard
    /// did.
    fn leave(&mut self, cx: &mut Cx<'_>, pane: PaneId) {
        self.look.take_if(|look| look.pane == pane);
        self.awaited.take_if(|awaited| awaited.pane == pane);
        self.dismissed.take_if(|word| word.pane == pane);
        if self.popup.as_ref().is_some_and(|popup| popup.pane == pane) {
            self.close(cx);
        }
    }

    /// The line typed at `pane`'s prompt changed to `line`, or ended.
    fn typed(&mut self, cx: &mut Cx<'_>, pane: PaneId, line: Option<&TypedLine>) {
        let Some(line) = line else {
            self.lines.remove(&pane);
            self.leave(cx, pane);
            return;
        };
        let last = self.lines.insert(pane, line.clone());
        if self.comes(cx, pane, line) {
            return;
        }
        if self.popup.as_ref().is_some_and(|popup| popup.pane == pane) {
            self.keep(cx, line);
            return;
        }
        if let Some(look) = self.look.take_if(|look| look.pane == pane)
            && look.by.key
        {
            // Tab is of the word that it was pressed at, and of its line.
            let typed = line.before.strip_prefix(look.line.as_str());
            if look.by.tab {
                match typed {
                    Some("") => self.look = Some(look),
                    Some(typed) if !ends_word(typed) && !typed.contains('/') => {
                        self.look_at(cx, pane, line, look.by);
                    }
                    _ => {}
                }
                return;
            }
            // The key's popup, typed on before it came.
            let shell = AskShell::Again;
            self.look_at(cx, pane, line, By { shell, ..look.by });
            return;
        }
        let last = last.map_or_default(|last| last.before);
        if self.opens_as_typed(cx, pane, &last, line) {
            self.look_at(cx, pane, line, By::default());
        }
    }

    /// Whether `line`, at `pane`'s prompt, is on its way to the one that an
    /// item inserted makes, or is it, with which the popup goes on.
    fn comes(&mut self, cx: &mut Cx<'_>, pane: PaneId, line: &TypedLine) -> bool {
        let Some(awaited) = self.awaited.take_if(|awaited| awaited.pane == pane) else {
            return false;
        };
        if line.before == awaited.target {
            if awaited.goes_on {
                // Of no item selected, so that Return runs the line of the
                // folder.
                let by = By {
                    shell: if awaited.shell {
                        AskShell::Now
                    } else {
                        AskShell::Never
                    },
                    ..By::default()
                };
                self.look_at(cx, pane, line, by);
            }
            return true;
        }
        // The characters that it erases, then those that it types.
        let on_its_way = awaited.from.starts_with(line.before.as_str())
            || awaited.target.starts_with(line.before.as_str());
        if on_its_way {
            self.awaited = Some(awaited);
        }
        on_its_way
    }

    /// Keeps the popup up with `line`, which its pane's prompt shows now:
    /// what completes it in place of the items, once it comes, or closed
    /// where the line left its word.
    fn keep(&mut self, cx: &mut Cx<'_>, line: &TypedLine) {
        let Some(popup) = &self.popup else {
            return;
        };
        let (pane, by_key) = (popup.pane, popup.by_key);
        let by = By {
            key: by_key,
            shell: if popup.shell {
                AskShell::Again
            } else {
                AskShell::Never
            },
            ..By::default()
        };
        if line.before == popup.line && !line.below {
            let _ = self.follow_prompt(cx, pane);
            let Some(popup) = &self.popup else {
                return;
            };
            // What the shell has still to tell of it goes on.
            let of_another = |look: &Look| look.line != line.before;
            if !popup.pending {
                self.look = None;
            } else if self.look.as_ref().is_none_or(of_another) {
                self.look_at(cx, pane, line, by);
            }
            return;
        }
        let word = popup.word();
        let typed = line.before.strip_prefix(word.before.as_str());
        let ends = match typed {
            // Back before the word, or another line.
            None => true,
            // One that no key opened goes with the name, but a folder's.
            Some("") if !by_key && !word.before.ends_with('/') => true,
            // A history alone is of whole lines.
            Some(typed) => popup.names() && ends_word(typed),
        };
        if line.below || ends {
            self.look = None;
            self.close(cx);
            return;
        }
        self.look_at(cx, pane, line, by);
    }

    /// Whether the popup opens for `line` at `pane`'s prompt as the user
    /// types, where `last` was before the cursor: they typed a character or
    /// two of a word at the line's end, whose popup they did not close, of
    /// the pane that has the keyboard.
    fn opens_as_typed(
        &mut self,
        cx: &mut Cx<'_>,
        pane: PaneId,
        last: &str,
        line: &TypedLine,
    ) -> bool {
        let before = line.before.as_str();
        self.dismissed
            .take_if(|word| word.pane == pane && !word.holds(pane, before));
        self.as_you_type != AsYouType::Never
            && self.dismissed.is_none()
            && line.at_end()
            && !line.below
            && line.host.is_none()
            && !before.ends_with(char::is_whitespace)
            && before.strip_prefix(last).is_some_and(|typed| {
                let typed = typed.chars().count();
                (1..=MOST_TYPED).contains(&typed)
            })
            && cx.focused_pane() == Some(pane)
    }

    /// Moves the selection by `delta` items, round the ends, the headings
    /// passed by.
    fn step(&mut self, cx: &mut Cx<'_>, delta: i64) -> Result<(), Error> {
        let Some(popup) = &mut self.popup else {
            return Ok(());
        };
        popup.step(delta);
        self.render(cx)
    }

    /// Inserts the popup's item `item`, else the selected one, else, as Tab
    /// asks of a popup of none selected, the first, and a space after a
    /// word that ends, at the line's end; `goes_on` goes on with one that
    /// does not, as into a folder.
    fn insert(&mut self, cx: &mut Cx<'_>, item: Option<usize>, goes_on: bool) -> Result<(), Error> {
        let Some(popup) = &self.popup else {
            return Ok(());
        };
        let pane = popup.pane;
        let Some(item) = item
            .or(popup.selected)
            .or_else(|| popup.first())
            .and_then(|item| popup.items.get(item))
        else {
            return Ok(());
        };
        let ends = self.lines.get(&pane).is_none_or(TypedLine::at_end);
        let mut insert = item.insert.clone();
        let into = goes_on && item.goes_on;
        if ends && matches!(item.what, What::Name(_)) && !item.goes_on {
            insert.push(' ');
        }
        let (line, erase, shell) = (popup.line.clone(), item.erase, popup.shell);
        if !self.type_in(cx, pane, &line, (erase, &insert), into.then_some(shell))? {
            return Ok(());
        }
        if into {
            // Until the folder's items come.
            self.look = None;
        } else {
            self.dismiss(cx);
        }
        Ok(())
    }

    /// Types what completes `line` at `pane`'s prompt: `erase` characters
    /// erased, then `insert`; the popup goes on with the line that comes of
    /// it as `goes_on` says, asking the shell then or not. Whether it did:
    /// not where the line is another by now, whose completions are on their
    /// way.
    fn type_in(
        &mut self,
        cx: &mut Cx<'_>,
        pane: PaneId,
        line: &str,
        (erase, insert): (usize, &str),
        goes_on: Option<bool>,
    ) -> Result<bool, Error> {
        match cx.complete_line(pane, line, erase, insert) {
            Ok(()) => {}
            Err(error) if error.code == Code::Unavailable => return Ok(false),
            Err(error) => return Err(error),
        }
        let kept = line.chars().count().saturating_sub(erase);
        let mut target: String = line.chars().take(kept).collect();
        target.push_str(insert);
        self.awaited = Some(Awaited {
            pane,
            from: line.to_owned(),
            target,
            goes_on: goes_on.is_some(),
            shell: goes_on == Some(true),
        });
        Ok(true)
    }

    /// The panel `id` closed: of a click outside it, or a key.
    fn closed(&mut self, cx: &mut Cx<'_>, id: &PanelId) {
        if id.0 == NOTHING {
            if let Some(timer) = self.nothing.take() {
                let _ = cx.cancel_timer(timer);
            }
        } else if id.0 == POPUP {
            if self.closing > 0 {
                self.closing -= 1;
            } else if let Some(popup) = self.popup.take() {
                self.dismissed = Some(popup.word());
                self.look = None;
            }
        }
    }
}

/// Gives `pane`'s shell the Tab that it would have had, as the user's keys
/// reach it.
fn to_the_shell(cx: &mut Cx<'_>, pane: PaneId) -> Result<(), Error> {
    cx.send_text_broadcast(pane, "\t")
}

/// Whether the keys typed in `pane`, which has the keyboard, go to other
/// panes too.
fn broadcasts(cx: &mut Cx<'_>, pane: PaneId) -> bool {
    let window = cx.focused_window();
    window
        .and_then(|window| cx.broadcast(window).ok())
        .is_some_and(|broadcast| {
            broadcast.to != BroadcastTo::Off && !broadcast.left_out.contains(&pane)
        })
}

/// Whether the end of `typed`, a word as the shell reads it, is a space that
/// ends it: not one within quotes, nor after a `\`.
fn ends_word(typed: &str) -> bool {
    let mut quote = None;
    let mut escaped = false;
    let mut ends = false;
    for c in typed.chars() {
        ends = false;
        if std::mem::take(&mut escaped) {
            continue;
        }
        match (c, quote) {
            ('\\', None | Some('"')) => escaped = true,
            ('\'' | '"', None) => quote = Some(c),
            (_, Some(open)) if c == open => quote = None,
            (' ', None) => ends = true,
            _ => {}
        }
    }
    ends
}

/// The popup of a prompt of the text `line` before the cursor, as it shows
/// the names `completions` and the commands `past` run before, of its item
/// `selected`, if one is, over a terminal of a text of `size` points;
/// `list` and `history` are its texts.
pub fn popup_view(
    line: &str,
    completions: &[Completion],
    past: &[PastCommand],
    selected: Option<usize>,
    (list, history): (&str, &str),
    size: f32,
) -> Node {
    let names = Names {
        line: line.to_owned(),
        completions: completions.to_vec(),
        ..Names::default()
    };
    let items = popup::items(&names, past, history);
    let mut popup = Popup::new(PaneId(0), false, &names, items, size);
    popup.selected = selected;
    popup.view(&Texts {
        list: list.to_owned(),
    })
}

/// The options of a panel at `anchor`, of `role`, which a click outside it
/// closes, or not.
fn options(anchor: Anchor, role: Role, close_outside: bool) -> PanelOptions {
    PanelOptions {
        anchor,
        role,
        close_outside,
        close_escape: false,
        takes_keys: false,
        close_typing: false,
    }
}

/// The text of the message `id` in the language shown, or English's where
/// the host gives none.
fn message(cx: &mut Cx<'_>, id: &str) -> String {
    if let Ok(text) = cx.message(id, &[])
        && text != id
    {
        return text;
    }
    ENGLISH
        .iter()
        .find(|(english, _)| *english == id)
        .map_or_else(|| id.to_owned(), |(_, text)| (*text).to_owned())
}

/// The context of the prompts that Lokyr completes.
const AT_PROMPT: &str = "pane.prompt && !pane.fish && !pane.read-only";

/// The context of zsh's prompt, whose Tab Lokyr can take the place of.
const AT_ZSH: &str = "pane.zsh && !pane.read-only";

impl Plugin for Completions {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        self.configure(cx)?;
        // The host keeps the commands run while one follows them.
        cx.subscribe(&[
            "past-commands",
            "pane-focused",
            "pane-closed",
            "tab-activated",
        ])?;
        let command = |name: &str, title: &str, params, when: String| Command {
            name: name.to_owned(),
            title: title.to_owned(),
            category: Category::Edit,
            capabilities: Vec::new(),
            params,
            when: Some(when),
        };
        cx.register_command(command(
            SHOW,
            "Show Completions",
            Vec::new(),
            AT_PROMPT.to_owned(),
        ))?;
        cx.register_command(command(
            MOVE,
            "Move in the Completions",
            vec![Param {
                name: "delta".to_owned(),
                kind: Kind::Integer,
                default: None,
            }],
            format!("completions.{POPUP}.open"),
        ))?;
        cx.register_command(command(
            INSERT,
            "Insert the Completion",
            vec![Param {
                name: "goes-on".to_owned(),
                kind: Kind::Boolean,
                default: Some(Value::Boolean(false)),
            }],
            format!("completions.{POPUP}.open"),
        ))?;
        cx.register_command(command(
            CLOSE,
            "Close the Completions",
            Vec::new(),
            format!("completions.{POPUP}.open"),
        ))?;
        cx.register_command(command(
            COMPLETE,
            "Complete the Word",
            Vec::new(),
            AT_ZSH.to_owned(),
        ))
    }

    fn catalogs(&self) -> lokyr_plugin_sdk::plugin::Catalogs {
        lokyr_plugin_sdk::plugin::built_in(&CATALOGS)
    }

    fn config_schema(&self) -> Option<std::borrow::Cow<'static, str>> {
        Some(include_str!("../completions.schema.json").into())
    }

    fn on_command(&mut self, cx: &mut Cx<'_>, name: &str, args: Args) -> Result<(), Error> {
        match name {
            SHOW => self.show(cx),
            MOVE => match args.get("delta") {
                Some(&Value::Integer(delta)) => self.step(cx, delta),
                _ => Ok(()),
            },
            INSERT => {
                let goes_on = args.get("goes-on") == Some(&Value::Boolean(true));
                self.insert(cx, None, goes_on)
            }
            CLOSE => {
                self.dismiss(cx);
                Ok(())
            }
            COMPLETE => self.complete(cx),
            _ => Err(Error::new(
                Code::NotFound,
                format!("the plugin has no command `{name}`"),
            )),
        }
    }

    fn on_event(&mut self, cx: &mut Cx<'_>, events: &[Event]) -> Result<(), Error> {
        for event in events {
            match event {
                Event::LineChanged { pane, line } => self.typed(cx, *pane, line.as_ref()),
                Event::Completions {
                    id,
                    line,
                    command,
                    start,
                    cell,
                    completions,
                    pending,
                    ..
                } => {
                    let names = || Names {
                        line: line.clone(),
                        command: *command,
                        start: *start,
                        cell: *cell,
                        completions: completions.clone(),
                    };
                    let Some(look) = &mut self.look else {
                        continue;
                    };
                    if !look.names.take(*id, names) {
                        continue;
                    }
                    look.more = pending.then_some(*id);
                    if look.by.tab {
                        self.finish_tab(cx)?;
                    } else {
                        self.finish(cx)?;
                    }
                }
                Event::PastCommands { id, commands, .. } => {
                    let took = self
                        .look
                        .as_mut()
                        .is_some_and(|look| look.past.take(*id, || commands.clone()));
                    // Tab's names, which came, are several.
                    if took {
                        self.finish(cx)?;
                    }
                }
                // The popup is of the pane that has the keyboard.
                Event::Workspace(
                    WorkspaceEvent::PaneFocused { .. } | WorkspaceEvent::TabActivated { .. },
                ) => {
                    let keyboard = cx.focused_pane();
                    let of = |pane: PaneId| (Some(pane) != keyboard).then_some(pane);
                    let left = [
                        self.look.as_ref().and_then(|look| of(look.pane)),
                        self.popup.as_ref().and_then(|popup| of(popup.pane)),
                    ];
                    for pane in left.into_iter().flatten() {
                        self.leave(cx, pane);
                    }
                }
                Event::Workspace(WorkspaceEvent::PaneClosed { pane, .. }) => {
                    self.lines.remove(pane);
                    self.leave(cx, *pane);
                }
                Event::PanelClosed(id) => self.closed(cx, id),
                Event::Timer { id: timer } if self.nothing == Some(*timer) => {
                    self.nothing = None;
                    let _ = cx.close_panel(NOTHING);
                }
                Event::ConfigChanged => self.configure(cx)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn render(&mut self, cx: &mut Cx<'_>, view: &ViewId) -> Option<Node> {
        let ViewId::Panel(panel) = view else {
            return None;
        };
        if panel.0 == NOTHING {
            return Some(popup::nothing(&message(cx, "completions-none")));
        }
        let popup = self.popup.as_mut().filter(|_| panel.0 == POPUP)?;
        let texts = Texts {
            list: message(cx, "completions-list"),
        };
        Some(popup.view(&texts))
    }

    fn on_ui_event(&mut self, cx: &mut Cx<'_>, event: &UiEvent) -> Result<(), Error> {
        if event.view != ViewId::Panel(PanelId::from(POPUP)) || event.key.0 != popup::LIST {
            return Ok(());
        }
        match event.kind {
            UiEventKind::Activate { item } => self.insert(cx, Some(item), false),
            UiEventKind::Select { item } => {
                if let Some(popup) = &mut self.popup {
                    popup.selected = Some(item);
                    popup.moved = true;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests;
