//! Built-in plugin of the quick tips: at the app's start, once a week at
//! most, a card at the focused window's bottom right tells one tip, a
//! shortcut as the keymap binds it now, a feature that shows nowhere, or a
//! command of an installed plugin, each once before any comes again.
//!
//! The card waits a moment after the start, so that the window and its
//! prompt show first, and shows only while no notice of the app's does. Its
//! text takes two lines; a longer one shows whole as the card or its More
//! button is clicked. It goes after a while, held while the pointer rests
//! on it, at the first key typed into a pane, or by its button; its
//! checkbox stops the tips for good, which its plugin's state keeps. The
//! days between two tips at the start are its config's. Like every
//! built-in plugin, it depends only on the plugin SDK.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::time::Duration;

use lokyr_plugin_sdk::command::{Args, Category, Command, Error, Value};
use lokyr_plugin_sdk::host::WindowId;
use lokyr_plugin_sdk::message::{Data, Event};
use lokyr_plugin_sdk::plugin::{Cx, Plugin};
use lokyr_plugin_sdk::ui::{
    Anchor, Corner, PanelId, PanelOptions, Role as PanelRole, UiEvent, ViewId,
};
use lokyr_plugin_sdk::view::{
    Align, Border, Direction, Edges, FontWeight, Hover, Justify, Kind, Layout, Length, Node,
    PointerShape, Role, Shadow, Style, TextSize, Toggle, Token, Transition, UiEventKind,
};

lokyr_plugin_sdk::export_plugin!(Tips);

static CATALOGS: [(&str, &str); 2] = [
    ("en", include_str!("../locales/en/quick-tips.ftl")),
    ("it", include_str!("../locales/it/quick-tips.ftl")),
];

/// The card's panel.
const PANEL: &str = "quick-tips";

/// The command that shows the next tip at once, whatever the week.
const SHOW: &str = "quick-tips.show";

/// The command palette's command, whose keys a tip of a command of no keys
/// of its own names.
const PALETTE: &str = "command-palette.open";

/// How long after the start the tip shows: the window and its prompt first,
/// and a notice of the start before it, which it then gives way to.
const DELAY: Duration = Duration::from_secs(2);

/// How long the card shows, unless the pointer rests on it.
const SHOWS: Duration = Duration::from_secs(12);

/// How long after its first render the card slides into place.
const ENTERS: Duration = Duration::from_millis(50);

/// The days between two tips at the start, unless the config gives others.
const EVERY: u64 = 7;

/// The lines of the card's text until it shows whole.
const LINES: u16 = 2;

/// The most commands of installed plugins that the tips name.
const MOST_PLUGIN_TIPS: usize = 32;

/// The card's width, its padding, the room below it that it rises through,
/// and the checkbox's side, in points.
const CARD: f32 = 340.0;
const PADDING: f32 = 12.0;
const RISE: f32 = 8.0;
const BOX: f32 = 14.0;

/// The keys of the plugin's state: the day of the last tip at the start,
/// the tips shown since all were last, and whether the tips stopped.
const STATE_LAST: &str = "last";
const STATE_SHOWN: &str = "shown";
const STATE_NEVER: &str = "never";

/// The namespaces of the app's commands and of its own plugins', whose
/// tips are the curated ones: a command of another is an installed
/// plugin's.
const FIRST_PARTY: [&str; 15] = [
    "app",
    "blocks",
    "command-palette",
    "completions",
    "copy-mode",
    "font",
    "history",
    "links",
    "pane",
    "plugin-manager",
    "quick-tips",
    "search",
    "splits",
    "tabs",
    "window",
];

/// The argument of a tip's command, of its keys.
#[derive(Clone, Copy, Debug)]
enum Arg {
    /// None.
    None,
    /// A text, by its name.
    Text(&'static str, &'static str),
    /// A whole number, by its name.
    Integer(&'static str, i64),
}

impl Arg {
    fn args(self) -> Args {
        match self {
            Self::None => Args::new(),
            Self::Text(name, value) => {
                Args::from([(name.to_owned(), Value::String(value.to_owned()))])
            }
            Self::Integer(name, value) => Args::from([(name.to_owned(), Value::Integer(value))]),
        }
    }
}

/// A curated tip: its id, which the state keeps, its text's message, and
/// the command whose keys it names, as `$keys`, with its argument, which
/// shows it only while they are bound; or none, of a feature that needs no
/// keys; a second command whose keys it names too, as `$also`, which shows
/// it only while they are bound as well; and a command that shows it only
/// while it is there, of a plugin that may be off, as Blocks, which starts
/// off.
#[derive(Clone, Copy, Debug)]
struct Curated {
    id: &'static str,
    message: &'static str,
    command: Option<(&'static str, Arg)>,
    also: Option<(&'static str, Arg)>,
    needs: Option<&'static str>,
}

/// The curated tips, the most useful first: a new action, feature or
/// shortcut of the app adds its own, its message in every catalog.
const CURATED: [Curated; 100] = [
    command("palette", "tip-palette", PALETTE, Arg::None),
    plain("agents", "tip-agents"),
    plain("agent-status", "tip-agent-status"),
    plain("claude-code", "tip-claude-code"),
    command(
        "next-agent",
        "tip-next-agent",
        "window.next-agent",
        Arg::None,
    ),
    command(
        "cycle-windows",
        "tip-cycle-windows",
        "window.next",
        Arg::None,
    ),
    command(
        "agents-list",
        "tip-agents-list",
        "command-palette.agents",
        Arg::None,
    ),
    command("switch-tab", "tip-switch-tab", "tabs.switch", Arg::None),
    command("reopen-tab", "tip-reopen-tab", "tabs.reopen", Arg::None),
    command(
        "suggestions",
        "tip-suggestions",
        "pane.hide-suggestion",
        Arg::None,
    ),
    plain("zsh-autosuggestions", "tip-zsh-autosuggestions"),
    command(
        "completions",
        "tip-completions",
        "completions.show",
        Arg::None,
    ),
    needing(
        "completions.show",
        plain("completions-as-you-type", "tip-completions-as-you-type"),
    ),
    needing("completions.show", plain("zsh-tab", "tip-zsh-tab")),
    plain("command-history", "tip-command-history"),
    command("search", "tip-search", "search.open", Arg::None),
    plain("search-filter", "tip-search-filter"),
    plain("triggers", "tip-triggers"),
    command("find-all", "tip-find-all", "search.find-all", Arg::None),
    command(
        "split",
        "tip-split",
        "splits.split",
        Arg::Text("direction", "right"),
    ),
    needing("splits.split", plain("pane-cards", "tip-pane-cards")),
    needing("splits.split", plain("card-buttons", "tip-card-buttons")),
    plain("links", "tip-links"),
    needing(
        "links.smart-select",
        plain("smart-select", "tip-smart-select"),
    ),
    plain("pattern-links", "tip-pattern-links"),
    command(
        "quick-look",
        "tip-quick-look",
        "links.quick-look",
        Arg::None,
    ),
    needing(
        "links.reveal",
        plain("show-in-finder", "tip-show-in-finder"),
    ),
    plain("prompt-click", "tip-prompt-click"),
    plain("editor-line", "tip-editor-line"),
    plain("remote-editor-line", "tip-remote-editor-line"),
    command(
        "connect-to-host",
        "tip-connect-to-host",
        "command-palette.hosts",
        Arg::None,
    ),
    plain("program-drop", "tip-program-drop"),
    plain("program-drag", "tip-program-drag"),
    plain("taildrop", "tip-taildrop"),
    plain("ssh-terminfo", "tip-ssh-terminfo"),
    plain("ssh-shells", "tip-ssh-shells"),
    plain("ssh-remove", "tip-ssh-remove"),
    command(
        "copy-output",
        "tip-copy-output",
        "pane.copy-output",
        Arg::None,
    ),
    command("prompts", "tip-prompts", "pane.prompt-previous", Arg::None),
    and(
        command(
            "select-block",
            "tip-select-block",
            "blocks.select-previous",
            Arg::None,
        ),
        "pane.copy",
        Arg::None,
    ),
    needing(BLOCKS, plain("block-header", "tip-block-header")),
    needing(BLOCKS, plain("block-copy", "tip-block-copy")),
    needing(BLOCKS, plain("block-details", "tip-block-details")),
    needing(BLOCKS, plain("block-rerun", "tip-block-rerun")),
    needing(BLOCKS, plain("block-spacing", "tip-block-spacing")),
    command("copy-mode", "tip-copy-mode", "copy-mode.toggle", Arg::None),
    plain("tab-drag", "tip-tab-drag"),
    command("zoom", "tip-zoom", "splits.zoom-toggle", Arg::None),
    command(
        "focus-pane",
        "tip-focus-pane",
        "splits.focus",
        Arg::Text("direction", "right"),
    ),
    plain("tab-menu", "tip-tab-menu"),
    command("pin-tab", "tip-pin-tab", "tabs.close", Arg::None),
    plain("tab-groups", "tip-tab-groups"),
    plain("restore-scrollback", "tip-restore-scrollback"),
    plain("sessions", "tip-sessions"),
    plain("layouts", "tip-layouts"),
    command(
        "session-switcher",
        "tip-session-switcher",
        "command-palette.sessions",
        Arg::None,
    ),
    command(
        "last-session",
        "tip-last-session",
        "window.switch-to-last-session",
        Arg::None,
    ),
    and(
        command(
            "broadcast",
            "tip-broadcast",
            "window.broadcast-to-tab",
            Arg::None,
        ),
        "window.broadcast-to-window",
        Arg::None,
    ),
    and(
        command("floating", "tip-floating", "pane.new-floating", Arg::None),
        "pane.toggle-floating",
        Arg::None,
    ),
    plain("popup", "tip-popup"),
    plain("tmux", "tip-tmux"),
    plain("tmux-quit", "tip-tmux-quit"),
    plain("read-only", "tip-read-only"),
    plain("annotate", "tip-annotate"),
    command("hints", "tip-hints", "links.hints", Arg::None),
    command(
        "goto-tab",
        "tip-goto-tab",
        "tabs.goto",
        Arg::Integer("index", 1),
    ),
    plain("themes", "tip-themes"),
    plain("themes-folder", "tip-themes-folder"),
    plain("new-theme", "tip-new-theme"),
    plain("import-themes", "tip-import-themes"),
    plain("rename-theme", "tip-rename-theme"),
    command(
        "quick-terminal",
        "tip-quick-terminal",
        "window.toggle-quick-terminal",
        Arg::None,
    ),
    plain("double-tap", "tip-double-tap"),
    plain("long-command", "tip-long-command"),
    command("clear", "tip-clear", "pane.clear", Arg::None),
    plain("look-up", "tip-look-up"),
    plain("services", "tip-services"),
    plain("shortcuts", "tip-shortcuts"),
    plain("applescript", "tip-applescript"),
    command("font-size", "tip-font-size", "font.bigger", Arg::None),
    plain("itermcolors", "tip-itermcolors"),
    plain("float", "tip-float"),
    plain("smooth-scroll", "tip-smooth-scroll"),
    plain("animations", "tip-animations"),
    plain("press-and-hold", "tip-press-and-hold"),
    command(
        "cursor-guide",
        "tip-cursor-guide",
        "window.toggle-cursor-guide",
        Arg::None,
    ),
    plain("cursor-trail", "tip-cursor-trail"),
    plain("background-image", "tip-background-image"),
    plain("list-fonts", "tip-list-fonts"),
    plain("password-lock", "tip-password-lock"),
    command(
        "transparency",
        "tip-transparency",
        "window.toggle-opacity",
        Arg::None,
    ),
    plain("sleip", "tip-sleip"),
    plain("plugins", "tip-plugins"),
    plain("settings-window", "tip-settings-window"),
    plain("settings-search", "tip-settings-search"),
    plain("settings-plugin-on", "tip-settings-plugin-on"),
    plain("settings-keys", "tip-settings-keys"),
    plain("settings-themes", "tip-settings-themes"),
    plain("theme-editor", "tip-theme-editor"),
    plain("theme-editor-online", "tip-theme-editor-online"),
];

/// A command of Blocks, which shows its tips while it runs.
const BLOCKS: &str = "blocks.copy-command";

/// A curated tip of a command's keys.
const fn command(id: &'static str, message: &'static str, name: &'static str, arg: Arg) -> Curated {
    Curated {
        id,
        message,
        command: Some((name, arg)),
        also: None,
        needs: None,
    }
}

/// `tip`, which names the keys of the command `name` of `arg` too, as
/// `$also`, shown only while they are bound.
const fn and(tip: Curated, name: &'static str, arg: Arg) -> Curated {
    Curated {
        also: Some((name, arg)),
        ..tip
    }
}

/// `tip`, shown only while the command `name` is there.
const fn needing(name: &'static str, tip: Curated) -> Curated {
    Curated {
        needs: Some(name),
        ..tip
    }
}

/// A curated tip of a feature that needs no keys.
const fn plain(id: &'static str, message: &'static str) -> Curated {
    Curated {
        id,
        message,
        command: None,
        also: None,
        needs: None,
    }
}

/// A tip that can show now: its id, which the state keeps, and its text's
/// message with the message's arguments.
#[derive(Clone, Debug, PartialEq)]
struct Ready {
    id: String,
    message: &'static str,
    args: Vec<(&'static str, String)>,
}

/// The state that the plugin keeps between the app's runs.
#[derive(Clone, Debug, Default, PartialEq)]
struct Saved {
    last: Option<u64>,
    shown: Vec<String>,
    never: bool,
}

impl Saved {
    /// The state that the host keeps for the plugin; none of a value that
    /// it does not read.
    fn read(cx: &mut Cx<'_>) -> Self {
        let Ok(Data::Map(state)) = cx.state() else {
            return Self::default();
        };
        let last = match state.get(STATE_LAST) {
            Some(Data::Integer(day)) => u64::try_from(*day).ok(),
            _ => None,
        };
        let shown = match state.get(STATE_SHOWN) {
            Some(Data::List(ids)) => ids
                .iter()
                .filter_map(|id| match id {
                    Data::Text(id) => Some(id.clone()),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        };
        let never = matches!(state.get(STATE_NEVER), Some(Data::Boolean(true)));
        Self { last, shown, never }
    }

    /// Gives the state to the host, which writes it.
    fn write(&self, cx: &mut Cx<'_>) {
        let mut state = BTreeMap::from([
            (
                STATE_SHOWN.to_owned(),
                Data::List(self.shown.iter().cloned().map(Data::Text).collect()),
            ),
            (STATE_NEVER.to_owned(), Data::Boolean(self.never)),
        ]);
        if let Some(day) = self.last.and_then(|day| i64::try_from(day).ok()) {
            state.insert(STATE_LAST.to_owned(), Data::Integer(day));
        }
        let _ = cx.set_state(Data::Map(state));
    }
}

/// The card that shows: its tip's text, whether its checkbox is on, whether
/// it is still to slide into place, whether its text is cut and whether it
/// shows whole, and its timers, of its slide and of its going.
#[derive(Debug)]
struct Card {
    text: String,
    never: bool,
    entering: bool,
    cut: bool,
    whole: bool,
    enters: Option<u64>,
    goes: Option<u64>,
}

/// The plugin of the quick tips: the days between two tips at the start,
/// of its config, the timer of the start's tip until it fires, the card
/// that shows, and the closings of the card that it asked for, whose
/// events tell nothing more.
#[derive(Debug)]
pub struct Tips {
    every: u64,
    start: Option<u64>,
    card: Option<Card>,
    closing: usize,
}

impl Default for Tips {
    fn default() -> Self {
        Self {
            every: EVERY,
            start: None,
            card: None,
            closing: 0,
        }
    }
}

/// The days between two tips at the start of `config`, its section, which
/// the host checked against the schema and gave its defaults.
fn every(config: &Data) -> u64 {
    match config {
        Data::Map(config) => match config.get("every") {
            Some(Data::Integer(days)) => u64::try_from(*days).unwrap_or(EVERY),
            _ => EVERY,
        },
        _ => EVERY,
    }
}

impl Plugin for Tips {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        cx.register_command(Command {
            name: SHOW.to_owned(),
            title: "Show a Tip".to_owned(),
            category: Category::App,
            capabilities: Vec::new(),
            params: Vec::new(),
            when: None,
        })?;
        self.every = every(&cx.config()?);
        // A start of no tip due waits for nothing, and wakes the app for
        // nothing.
        if due(cx, self.every).is_some() {
            self.start = Some(cx.start_timer(DELAY, false)?);
        }
        Ok(())
    }

    fn catalogs(&self) -> lokyr_plugin_sdk::plugin::Catalogs {
        lokyr_plugin_sdk::plugin::built_in(&CATALOGS)
    }

    fn config_schema(&self) -> Option<std::borrow::Cow<'static, str>> {
        Some(include_str!("../quick-tips.schema.json").into())
    }

    fn on_command(&mut self, cx: &mut Cx<'_>, name: &str, _args: Args) -> Result<(), Error> {
        if name == SHOW {
            let saved = Saved::read(cx);
            self.show(cx, saved, None);
        }
        Ok(())
    }

    fn on_event(&mut self, cx: &mut Cx<'_>, events: &[Event]) -> Result<(), Error> {
        for event in events {
            match event {
                Event::Timer { id } if self.start == Some(*id) => {
                    self.start = None;
                    self.at_start(cx);
                }
                Event::Timer { id } => {
                    let Some(card) = self.card.as_mut() else {
                        continue;
                    };
                    if card.enters == Some(*id) {
                        card.enters = None;
                        card.entering = false;
                        cx.request_render(view())?;
                    } else if card.goes == Some(*id) {
                        self.close(cx);
                    }
                }
                Event::ConfigChanged => self.every = every(&cx.config()?),
                Event::PanelClosed(id) if id.0 == PANEL => {
                    if self.closing > 0 {
                        self.closing -= 1;
                    } else if let Some(card) = self.card.take() {
                        // A key typed, or its window closed.
                        stop_timers(cx, &card);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn render(&mut self, cx: &mut Cx<'_>, view: &ViewId) -> Option<Node> {
        let ViewId::Panel(id) = view else {
            return None;
        };
        let card = self.card.as_ref().filter(|_| id.0 == PANEL)?;
        let texts = Texts {
            title: cx.message("card-title", &[]).unwrap_or_default(),
            dismiss: cx.message("card-dismiss", &[]).unwrap_or_default(),
            more: cx.message("card-more", &[]).unwrap_or_default(),
            never: cx.message("card-never", &[]).unwrap_or_default(),
        };
        Some(card_tree(&texts, card))
    }

    fn on_ui_event(&mut self, cx: &mut Cx<'_>, event: &UiEvent) -> Result<(), Error> {
        if event.view != view() {
            return Ok(());
        }
        match (&event.kind, event.key.0.as_str()) {
            (UiEventKind::Click, "dismiss") => self.close(cx),
            // Its text, cut or whole again, which its More button tells.
            (UiEventKind::Cut { cut }, "text") => {
                if let Some(card) = self.card.as_mut()
                    && card.cut != *cut
                {
                    card.cut = *cut;
                    cx.request_render(view())?;
                }
            }
            // Its text whole, of as many lines as it needs.
            (UiEventKind::Click, "more" | "card" | "text") => {
                if let Some(card) = self.card.as_mut()
                    && card.cut
                    && !card.whole
                {
                    card.whole = true;
                    cx.request_render(view())?;
                }
            }
            (UiEventKind::Toggle { on }, "never" | "never-label") => {
                let Some(card) = self.card.as_mut() else {
                    return Ok(());
                };
                card.never = *on;
                let mut saved = Saved::read(cx);
                saved.never = *on;
                saved.write(cx);
                cx.request_render(view())?;
            }
            (UiEventKind::HoverEnter, "card") => {
                if let Some(card) = self.card.as_mut()
                    && let Some(goes) = card.goes.take()
                {
                    let _ = cx.cancel_timer(goes);
                }
            }
            (UiEventKind::HoverLeave, "card") => {
                if let Some(card) = self.card.as_mut()
                    && card.goes.is_none()
                {
                    card.goes = cx.start_timer(SHOWS, false).ok();
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl Tips {
    /// The start's tip, if one is due and no notice of the app's shows.
    fn at_start(&mut self, cx: &mut Cx<'_>) {
        let Some((saved, day)) = due(cx, self.every) else {
            return;
        };
        if cx.notice_shows().unwrap_or(true) {
            return;
        }
        self.show(cx, saved, Some(day));
    }

    /// Shows the first tip that can show now and has not shown since all
    /// did, in the focused window, of the state `saved`, which keeps it,
    /// and `day` as the last tip's at the start, of one.
    fn show(&mut self, cx: &mut Cx<'_>, mut saved: Saved, day: Option<u64>) {
        if self.card.is_some() {
            return;
        }
        let Some(window) = cx.focused_window() else {
            return;
        };
        let tips = ready(cx);
        // The tips that went, as a plugin removed, leave the round.
        saved
            .shown
            .retain(|id| tips.iter().any(|tip| tip.id == *id));
        let next = tips
            .iter()
            .find(|tip| !saved.shown.contains(&tip.id))
            .or_else(|| {
                saved.shown.clear();
                tips.first()
            });
        let Some(tip) = next.cloned() else {
            return;
        };
        let args: Vec<(&str, Data)> = tip
            .args
            .iter()
            .map(|(name, value)| (*name, Data::Text(value.clone())))
            .collect();
        let Ok(text) = cx.message(tip.message, &args) else {
            return;
        };
        if open(cx, window).is_err() {
            return;
        }
        saved.shown.push(tip.id);
        if day.is_some() {
            saved.last = day;
        }
        saved.write(cx);
        self.card = Some(Card {
            text,
            never: saved.never,
            entering: true,
            cut: false,
            whole: false,
            enters: cx.start_timer(ENTERS, false).ok(),
            goes: cx.start_timer(SHOWS, false).ok(),
        });
    }

    /// Closes the card that shows.
    fn close(&mut self, cx: &mut Cx<'_>) {
        let Some(card) = self.card.take() else {
            return;
        };
        stop_timers(cx, &card);
        if cx.close_panel(PANEL).is_ok() {
            self.closing += 1;
        }
    }
}

/// The state and the day of a tip due at the start: the host keeps the
/// state, as it does not without a state's folder, where a tip would show
/// at every start; the tips did not stop; and `every` days passed since
/// the last one, or none showed yet, a tip at every start of 0.
fn due(cx: &mut Cx<'_>, every: u64) -> Option<(Saved, u64)> {
    if !cx.keeps_state().unwrap_or(false) {
        return None;
    }
    let saved = Saved::read(cx);
    if saved.never {
        return None;
    }
    let day = cx.day().ok()?;
    if saved
        .last
        .is_some_and(|last| day < last.saturating_add(every))
    {
        return None;
    }
    Some((saved, day))
}

/// The card's view.
fn view() -> ViewId {
    ViewId::Panel(PanelId::from(PANEL))
}

/// Opens the card's panel at `window`'s bottom right, over the panes,
/// which takes no keyboard and goes at the first key typed into a pane.
fn open(cx: &mut Cx<'_>, window: WindowId) -> Result<(), Error> {
    cx.open_panel(
        PANEL,
        PanelOptions {
            anchor: Anchor::WindowCorner {
                window,
                corner: Corner::BottomRight,
            },
            role: PanelRole::Overlay,
            close_outside: false,
            close_escape: false,
            takes_keys: false,
            close_typing: true,
        },
    )
}

/// Stops `card`'s timers.
fn stop_timers(cx: &mut Cx<'_>, card: &Card) {
    for timer in [card.enters, card.goes].into_iter().flatten() {
        let _ = cx.cancel_timer(timer);
    }
}

/// The tips that can show now, in their order: the curated ones whose
/// commands' keys are bound, or of none, then the installed plugins'
/// commands of no parameters, of their keys or, of none, of the palette's.
fn ready(cx: &mut Cx<'_>) -> Vec<Ready> {
    let mut tips = Vec::new();
    let commands = cx.commands().unwrap_or_default();
    for tip in CURATED {
        if let Some(needed) = tip.needs
            && !commands.iter().any(|command| command.name == needed)
        {
            continue;
        }
        let message = tip.message;
        match tip.command {
            None => tips.push(Ready {
                id: tip.id.to_owned(),
                message,
                args: Vec::new(),
            }),
            Some((name, arg)) => {
                let Ok(Some(keys)) = cx.keys_of(name, arg.args()) else {
                    continue;
                };
                let mut args = vec![("keys", keys)];
                if let Some((also, arg)) = tip.also {
                    let Ok(Some(keys)) = cx.keys_of(also, arg.args()) else {
                        continue;
                    };
                    args.push(("also", keys));
                }
                tips.push(Ready {
                    id: tip.id.to_owned(),
                    message,
                    args,
                });
            }
        }
    }
    let palette = cx.keys_of(PALETTE, Args::new()).ok().flatten();
    let mut plugins = 0;
    for command in commands {
        if plugins == MOST_PLUGIN_TIPS {
            break;
        }
        let namespace = command.name.split('.').next().unwrap_or_default();
        if !command.params.is_empty() || FIRST_PARTY.contains(&namespace) {
            continue;
        }
        let keys = cx.keys_of(&command.name, Args::new()).ok().flatten();
        let (message, args) = match (keys, &palette) {
            (Some(keys), _) => ("tip-plugin-keys", vec![("keys", keys)]),
            (None, Some(palette)) => ("tip-plugin-palette", vec![("keys", palette.clone())]),
            (None, None) => continue,
        };
        let mut args = args;
        args.push(("title", command.title.clone()));
        tips.push(Ready {
            id: format!("command:{}", command.name),
            message,
            args,
        });
        plugins += 1;
    }
    tips
}

/// The card's texts in the language that the app shows.
struct Texts {
    title: String,
    dismiss: String,
    more: String,
    never: String,
}

/// The card of `card`'s tip: a lightbulb of the accent's color, its title
/// of the same color and its text, of two lines until it shows whole;
/// below, the checkbox that stops the tips, the button that shows the
/// whole text while it is cut, and the button that dismisses it. A click
/// on a cut text's card shows it whole too, under a pointing hand. It
/// rises into place from a little lower, faded, as it first shows.
fn card_tree(texts: &Texts, card: &Card) -> Node {
    let more = card.cut && !card.whole;
    let title = Node::text(texts.title.as_str()).style(Style {
        font_weight: Some(FontWeight::Semibold),
        color: Some(Token::from("accent")),
        ..Style::default()
    });
    let text = Node::text(card.text.as_str()).key("text").layout(Layout {
        lines: Some(if card.whole { 0 } else { LINES }),
        ..Layout::default()
    });
    let words = Node::container(vec![title, text]).layout(Layout {
        direction: Direction::Column,
        gap: 4.0,
        grow: 1.0,
        width: Length::Points(CARD - 2.0 * PADDING - 16.0 - 10.0),
        ..Layout::default()
    });
    let bulb = Node::icon("lightbulb").style(Style {
        color: Some(Token::from("accent")),
        ..Style::default()
    });
    let top = Node::container(vec![bulb, words]).layout(Layout {
        direction: Direction::Row,
        gap: 10.0,
        align: Align::Start,
        ..Layout::default()
    });
    let small = || Style {
        text_size: Some(TextSize::Small),
        ..Style::default()
    };
    let mut buttons = vec![
        checkbox(card.never, &texts.never),
        never_label(card.never, &texts.never),
        Node::spacer(),
    ];
    if more {
        buttons.push(Node::button(texts.more.as_str()).key("more").style(small()));
    }
    buttons.push(
        Node::button(texts.dismiss.as_str())
            .key("dismiss")
            .style(small()),
    );
    let bottom = Node::container(buttons).layout(Layout {
        direction: Direction::Row,
        gap: 6.0,
        align: Align::Center,
        padding: Edges {
            left: 26.0,
            ..Edges::default()
        },
        ..Layout::default()
    });
    let body = Node::container(vec![top, bottom])
        .key("card")
        .role(Role::Status)
        .label(format!("{}: {}", texts.title, card.text))
        .layout(Layout {
            direction: Direction::Column,
            gap: 10.0,
            width: Length::Points(CARD),
            padding: Edges::all(PADDING),
            ..Layout::default()
        })
        .style(Style {
            background: Some(Token::from("panel.bg")),
            border: Some(Border {
                color: Token::from("accent"),
                width: 1.0,
            }),
            radius: 12.0,
            shadow: Some(Shadow::default()),
            opacity: Some(if card.entering { 0.0 } else { 1.0 }),
            transition: Some(Transition::default()),
            hover: Some(Hover::default()),
            pointer: more.then_some(PointerShape::PointingHand),
            ..Style::default()
        });
    // The room below it, which it rises through as it shows.
    Node::container(vec![body]).key("tip").layout(Layout {
        padding: Edges {
            bottom: if card.entering { 0.0 } else { RISE },
            ..Edges::default()
        },
        ..Layout::default()
    })
}

/// The checkbox that stops the tips, `on` or off, which `label` names: a
/// small square, of a tick on the accent where on.
fn checkbox(on: bool, label: &str) -> Node {
    Node::new(Kind::Toggle(Toggle {
        icon: if on { "check" } else { "" }.to_owned(),
        on,
        ..Toggle::default()
    }))
    .key("never")
    .label(label)
    .layout(Layout {
        width: Length::Points(BOX),
        height: Length::Points(BOX),
        justify: Justify::Center,
        align: Align::Center,
        ..Layout::default()
    })
    .style(Style {
        background: Some(Token::from(if on { "accent" } else { "field.bg" })),
        color: on.then(|| Token::from("list.selection.fg")),
        border: Some(Border {
            color: Token::from(if on { "accent" } else { "field.border" }),
            width: 1.0,
        }),
        radius: 3.5,
        text_size: Some(TextSize::Small),
        ..Style::default()
    })
}

/// The checkbox's label, which a click toggles as the box's, as the
/// system's checkboxes have it.
fn never_label(on: bool, label: &str) -> Node {
    Node::new(Kind::Toggle(Toggle {
        label: label.to_owned(),
        on,
        ..Toggle::default()
    }))
    .key("never-label")
    .style(Style {
        background: Some(Token::from("transparent")),
        color: Some(Token::from("text.secondary")),
        text_size: Some(TextSize::Small),
        ..Style::default()
    })
}

#[cfg(test)]
mod tests;
