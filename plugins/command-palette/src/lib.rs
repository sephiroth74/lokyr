//! Built-in plugin of the command palette: Command-Shift-P opens a panel at
//! the top of the focused window, of a large field and, below a thin line,
//! of the list of the commands that run without arguments and that the
//! menus enable, then the menu bar's items that run a command of its
//! arguments, as Split Right, each of its title and its keys, which a fuzzy search ranks
//! as the user types, by their titles, their names,
//! their keys and their plugins, the recent ones first. The arrows move
//! through the list while the field takes the keys; Return, or a click,
//! runs the selected command as the user's, of `user-commands`, and closes
//! the palette; Escape, or a click outside it, closes it. Its theme picker
//! lists the themes of the appearance in force, previews each as it is
//! selected, and names the one chosen in the config's `[theme]` for that
//! appearance, Escape showing the config's again. Its agents' list shows
//! the AI agents of every window, the most urgent first, those that wait
//! for the user, then those done, then those at work, each of its program,
//! its message or its tab's title, its state and how long it has been in
//! it; Return brings the agent's pane, its tab and its window forward. Its
//! sessions' switcher lists the sessions open, in the order of their use,
//! then the layouts, then the folders of the config's `[sessions] folders`
//! and the recent ones, those of no session; Return switches to the
//! session, opens the layout as a new session, or opens one in the folder,
//! named after it. Its hosts' picker lists the tailnet's hosts, online
//! first, then the names of the ssh config's `Host` lines; Return connects
//! to the host chosen in a new tab, Option-Return in a split and
//! Shift-Return in a new window, by `ssh` run in the new pane's shell once
//! its prompt shows. Like every built-in plugin, it depends only on the
//! plugin SDK.

#![forbid(unsafe_code)]

mod rank;

use std::collections::BTreeMap;

use lokyr_plugin_sdk::command::{Args, Category, Command, Error, Kind, Param, Value};
use lokyr_plugin_sdk::event::WorkspaceEvent;
use lokyr_plugin_sdk::host::{
    AgentInfo, AgentState, CommandInfo, Direction as SplitDirection, PaneId, SessionId, Side,
    TabId, Tailnet, TailnetHost, TailnetState, WindowId,
};
use lokyr_plugin_sdk::message::{Data, Event, THEMES_CHANGED};
use lokyr_plugin_sdk::plugin::{Cx, Plugin};
use lokyr_plugin_sdk::theme::ThemeVariant;
use lokyr_plugin_sdk::ui::{Anchor, Corner, PanelId, PanelOptions, Role, UiEvent, ViewId};
use lokyr_plugin_sdk::view::{
    Align, Border, Direction, Edges, Layout, Length, ListItem, Node, Shadow, Style, TextSize,
    Token, UiEventKind,
};

use rank::Entry;

lokyr_plugin_sdk::export_plugin!(Palette);

/// Opens the palette in the focused window, its field taking the keys;
/// open, its field takes them again.
const OPEN: &str = "command-palette.open";

/// Opens the palette's theme picker, of the themes of the appearance in
/// force.
const THEME: &str = "command-palette.theme";

/// Opens the palette's list of the AI agents of every window.
const AGENTS: &str = "command-palette.agents";

/// Opens the sessions' switcher.
const SESSIONS: &str = "command-palette.sessions";

/// How often the sessions' switcher asks for its folders again while it
/// shows, as their listing, of the disks' time, fills them in.
const FOLDERS_AGAIN: std::time::Duration = std::time::Duration::from_millis(250);

/// How many times it asks again after it opens, [`FOLDERS_AGAIN`] apart:
/// five seconds, as long as a slow disk's listing takes; none after, as a
/// switcher left open, behind another app too, costs nothing at rest.
const FOLDERS_ASKS: u32 = 20;

/// Opens the hosts' picker, of the tailnet's hosts and the ssh config's.
const HOSTS: &str = "command-palette.hosts";

/// How often the hosts' picker asks for its hosts again while it shows,
/// Tailscale's state not known yet or no host of the ssh config come yet,
/// as the host looks at both on threads of their own, and how many times
/// at most: five seconds.
const HOSTS_AGAIN: std::time::Duration = std::time::Duration::from_millis(250);
const HOSTS_ASKS: u32 = 20;

/// How often the command line of a pane that connects to a host is looked
/// at until its shell shows its prompt, and how many times at most: three
/// seconds, past which a shell that marks no prompt has the command typed
/// ahead, and a window that never opened is forgotten.
const PROMPT_AGAIN: std::time::Duration = std::time::Duration::from_millis(50);
const PROMPT_LOOKS: u32 = 60;

/// The starts of the names of a switcher's entries: a session's, of its
/// id, a layout's, of its name, and a folder's, of its path.
const SESSION: &str = "session:";
const LAYOUT: &str = "layout:";
const FOLDER: &str = "folder:";

/// The app's command that opens a layout as a new session.
const OPEN_LAYOUT: &str = "window.open-layout";

/// The app's command that brings a window forward by its number.
const GOTO_WINDOW: &str = "window.goto";

/// Moves the list's selection by `delta` items, as the keymap's arrows do
/// while the palette has the keyboard: of an argument that it needs, the
/// menus and the palette list it not.
const MOVE: &str = "command-palette.move";

/// The palette's panel, and the keys of its nodes.
const PANEL: &str = "command-palette";
const FIELD: &str = "query";
const LIST: &str = "commands";
const NONE: &str = "none";

/// The key of the plugin's state that keeps the recent commands' names,
/// the latest first, and how many it keeps.
const STATE_RECENT: &str = "recent";
const MOST_RECENT: usize = 20;

/// The palette's width, a row's height, and the most rows that its list
/// shows at once, past which it scrolls, in points.
const WIDTH: f32 = 480.0;
const ROW: f32 = 30.0;
const MOST_ROWS: usize = 10;

/// The plugin's catalogs, of its commands' titles and its texts.
static CATALOGS: [(&str, &str); 2] = [
    ("en", include_str!("../locales/en/command-palette.ftl")),
    ("it", include_str!("../locales/it/command-palette.ftl")),
];

/// The palette's texts, in English, where the host gives none.
const ENGLISH: [(&str, &str); 31] = [
    ("palette-placeholder", "Execute Command…"),
    ("palette-none", "No commands"),
    ("palette-commands", "Commands"),
    ("palette-theme-placeholder", "Choose a Theme…"),
    ("palette-themes", "Themes"),
    ("palette-current", "Current"),
    ("palette-agents-placeholder", "Find an Agent…"),
    ("palette-agents-none", "No agents"),
    ("palette-agents", "Agents"),
    ("palette-agent-waiting", "Waiting"),
    ("palette-agent-error", "Failed"),
    ("palette-agent-done", "Done"),
    ("palette-agent-working", "Working"),
    ("palette-agent-idle", "Idle"),
    (
        "palette-sessions-placeholder",
        "Switch to a Session or a Folder…",
    ),
    ("palette-sessions-none", "No sessions nor folders"),
    ("palette-sessions", "Sessions"),
    ("palette-session-untitled", "Untitled Session"),
    ("palette-folder-recent", "Recent"),
    ("palette-layout", "Layout"),
    ("palette-hosts-placeholder", "Connect to a Host…"),
    ("palette-hosts", "Hosts"),
    ("palette-hosts-none", "No hosts"),
    ("palette-hosts-looking", "Looking for hosts…"),
    ("palette-hosts-stopped", "No hosts: Tailscale is stopped"),
    (
        "palette-hosts-logged-out",
        "No hosts: Tailscale is logged out",
    ),
    ("palette-hosts-failed", "No hosts: Tailscale didn't answer"),
    ("palette-host-tailscale-ssh", "Tailscale SSH"),
    ("palette-host-tailnet", "Tailnet"),
    ("palette-host-seen", "Seen { $ago } ago"),
    ("palette-host-config", "SSH Config"),
];

/// The text of the message `id`, in the language shown, or English's where
/// the host gives none.
fn message(cx: &mut Cx<'_>, id: &str) -> String {
    message_of(cx, id, &[])
}

/// The text of the message `id` of the texts `args`, by their names, in
/// the language shown, or English's where the host gives none.
fn message_of(cx: &mut Cx<'_>, id: &str, args: &[(&str, &str)]) -> String {
    let given: Vec<(&str, Data)> = args
        .iter()
        .map(|(name, value)| (*name, Data::Text((*value).to_owned())))
        .collect();
    if let Ok(text) = cx.message(id, &given)
        && text != id
    {
        return text;
    }
    let mut text = ENGLISH
        .iter()
        .find(|(english, _)| *english == id)
        .map_or_else(|| id.to_owned(), |(_, text)| (*text).to_owned());
    for (name, value) in args {
        text = text.replace(&format!("{{ ${name} }}"), value);
    }
    text
}

/// The palette's view.
/// The theme picker's appearance, the one in force, and its entries, of
/// its themes, the one in force first, selected as the picker opens.
fn theme_entries(cx: &mut Cx<'_>) -> Result<(ThemeVariant, Vec<Entry>), Error> {
    let themes = cx.themes()?;
    let current = message(cx, "palette-current");
    let mut entries: Vec<Entry> = themes
        .themes
        .into_iter()
        .filter(|theme| theme.variant == themes.appearance)
        .map(|theme| Entry {
            keys: (theme.name == themes.current).then(|| current.clone()),
            title: theme.name.clone(),
            name: theme.name,
            plugin: None,
            ..Entry::default()
        })
        .collect();
    if let Some(at) = entries.iter().position(|entry| entry.keys.is_some()) {
        let first = entries.remove(at);
        entries.insert(0, first);
    }
    Ok((themes.appearance, entries))
}

fn panel() -> ViewId {
    ViewId::Panel(PanelId::from(PANEL))
}

/// The plugin of the command palette.
#[derive(Debug, Default)]
pub struct Palette {
    /// The recent commands' names, the latest first.
    recent: Vec<String>,
    /// The palette, while it is open.
    open: Option<Open>,
    /// The closings of its panel that it asked for, as it ran a command,
    /// whose events it leaves, as the command may open it anew.
    closing: usize,
    /// The timer that asks for the switcher's folders again while it shows,
    /// as their listing fills them in, and how many times it asked since
    /// the switcher opened.
    folders_timer: Option<u64>,
    folders_asked: u32,
    /// The timer that asks for the tailnet again while the hosts' picker
    /// shows and Tailscale's state is not known yet, and how many times it
    /// asked since the picker opened.
    hosts_timer: Option<u64>,
    hosts_asked: u32,
    /// The panes that connect to a host once their shells show their
    /// prompts, and the timer that looks at them while there are some.
    connecting: Vec<Connecting>,
    connect_timer: Option<u64>,
}

/// A pane that connects to a host: its command line, which its shell runs
/// once it shows its prompt, and how many times it was looked at.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Connecting {
    /// The pane, or none while the window that holds it opens.
    pane: Option<PaneId>,
    line: String,
    looks: u32,
}

/// Where the hosts' picker connects: in a new tab, of Return, in a split,
/// of Option-Return, or in a new window, of Shift-Return.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Opening {
    Tab,
    Split,
    Window,
}

/// What an open palette lists: the commands, or the themes of an
/// appearance, whose picker previews the selected one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Commands,
    Themes(ThemeVariant),
    Agents,
    Sessions,
    Hosts,
}

/// An open palette: its commands, as the registry gave them as it opened,
/// the field's text, the commands' places that it ranks, the best first,
/// and the place among them of the selected one.
#[derive(Debug)]
struct Open {
    mode: Mode,
    commands: Vec<Entry>,
    /// The arguments of the entries of the menu bar's items, by their ids.
    calls: BTreeMap<String, Args>,
    /// The agents of the agents' list, each of its entry's place.
    agents: Vec<AgentInfo>,
    /// Of the hosts' picker, the tailnet as the host told it last, whose
    /// state its line of no host tells: once known, the picker's later
    /// asks are of the ssh config's hosts alone.
    tailnet: Tailnet,
    query: String,
    ranked: Vec<usize>,
    selected: usize,
}

impl Open {
    /// The palette of `mode`, of `commands`, of no text, of the recent ones
    /// `recent`.
    fn new(mode: Mode, commands: Vec<Entry>, recent: &[String]) -> Self {
        let mut open = Self {
            mode,
            commands,
            calls: BTreeMap::new(),
            agents: Vec::new(),
            tailnet: Tailnet::default(),
            query: String::new(),
            ranked: Vec::new(),
            selected: 0,
        };
        open.rank(recent);
        open
    }

    /// Ranks the entries for the field's text, of the recent commands'
    /// names `recent`: of the sessions' switcher, its sessions, layouts and
    /// folders together, by how well each matches, a tie of the groups in
    /// that order.
    fn rank(&mut self, recent: &[String]) {
        self.ranked = if self.mode == Mode::Sessions {
            rank::rank_switcher(&self.commands, &self.query)
        } else {
            rank::rank(&self.commands, &self.query, recent)
        };
    }

    /// The selected command, if one is.
    fn chosen(&self) -> Option<&Entry> {
        self.ranked.get(self.selected).map(|&at| &self.commands[at])
    }
}

/// The id of a menu bar's item of `command` of `args`, which the recent
/// commands keep: its name, then each argument's name and value, in the
/// arguments' order, as `splits.split direction=right`.
fn call_id(command: &str, args: &Args) -> String {
    let mut id = command.to_owned();
    for (name, value) in args {
        let value = match value {
            Value::String(text) => text.clone(),
            Value::Integer(number) => number.to_string(),
            Value::Number(number) => number.to_string(),
            Value::Boolean(yes) => yes.to_string(),
        };
        id.push_str(&format!(" {name}={value}"));
    }
    id
}

/// Whether `command` is one that the palette lists: of no argument that
/// it needs, enabled by the menus, and not the palette's own opening.
fn listed(command: &CommandInfo) -> bool {
    command.params.iter().all(|param| param.default.is_some())
        && command.enabled != Some(false)
        && command.name != OPEN
}

impl Plugin for Palette {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        if let Ok(Data::Map(state)) = cx.state()
            && let Some(Data::List(recent)) = state.get(STATE_RECENT)
        {
            self.recent = recent
                .iter()
                .filter_map(|name| match name {
                    Data::Text(name) if !name.is_empty() => Some(name.clone()),
                    _ => None,
                })
                .take(MOST_RECENT)
                .collect();
        }
        // The themes' list, which the app reads off its main thread, the
        // picker's own as it comes.
        cx.subscribe(&[THEMES_CHANGED])?;
        cx.register_command(Command {
            name: OPEN.to_owned(),
            title: "Command Palette…".to_owned(),
            category: Category::View,
            capabilities: Vec::new(),
            params: Vec::new(),
            when: None,
        })?;
        cx.register_command(Command {
            name: THEME.to_owned(),
            title: "Choose Theme…".to_owned(),
            category: Category::View,
            capabilities: Vec::new(),
            params: Vec::new(),
            when: None,
        })?;
        cx.register_command(Command {
            name: AGENTS.to_owned(),
            title: "Show Agents…".to_owned(),
            category: Category::Windows,
            capabilities: Vec::new(),
            params: Vec::new(),
            when: None,
        })?;
        cx.register_command(Command {
            name: SESSIONS.to_owned(),
            title: "Switch Session…".to_owned(),
            category: Category::Windows,
            capabilities: Vec::new(),
            params: Vec::new(),
            when: None,
        })?;
        cx.register_command(Command {
            name: HOSTS.to_owned(),
            title: "Connect to Host…".to_owned(),
            category: Category::Tabs,
            capabilities: Vec::new(),
            params: Vec::new(),
            when: None,
        })?;
        // A window that the hosts' picker opened tells its pane once it
        // opens.
        cx.subscribe(&["window-opened"])?;
        cx.register_command(Command {
            name: MOVE.to_owned(),
            title: "Move in the Command Palette".to_owned(),
            category: Category::View,
            capabilities: Vec::new(),
            params: vec![Param {
                name: "delta".to_owned(),
                kind: Kind::Integer,
                default: None,
            }],
            when: Some(format!("{PANEL}.focused")),
        })?;
        Ok(())
    }

    fn catalogs(&self) -> lokyr_plugin_sdk::plugin::Catalogs {
        lokyr_plugin_sdk::plugin::built_in(&CATALOGS)
    }

    fn on_command(&mut self, cx: &mut Cx<'_>, name: &str, args: Args) -> Result<(), Error> {
        match name {
            OPEN => self.open(cx),
            THEME => self.open_themes(cx),
            AGENTS => self.open_agents(cx),
            SESSIONS => self.open_sessions(cx),
            HOSTS => self.open_hosts(cx),
            MOVE => {
                let delta = match args.get("delta") {
                    Some(Value::Integer(delta)) => *delta,
                    _ => 0,
                };
                self.step(cx, delta)
            }
            _ => Ok(()),
        }
    }

    fn render(&mut self, cx: &mut Cx<'_>, view: &ViewId) -> Option<Node> {
        if *view != panel() {
            return None;
        }
        let open = self.open.as_ref()?;
        let texts = match open.mode {
            Mode::Commands => Texts {
                placeholder: message(cx, "palette-placeholder"),
                none: message(cx, "palette-none"),
                commands: message(cx, "palette-commands"),
            },
            Mode::Themes(_) => Texts {
                placeholder: message(cx, "palette-theme-placeholder"),
                none: message(cx, "palette-none"),
                commands: message(cx, "palette-themes"),
            },
            Mode::Agents => Texts {
                placeholder: message(cx, "palette-agents-placeholder"),
                none: message(cx, "palette-agents-none"),
                commands: message(cx, "palette-agents"),
            },
            Mode::Sessions => Texts {
                placeholder: message(cx, "palette-sessions-placeholder"),
                none: message(cx, "palette-sessions-none"),
                commands: message(cx, "palette-sessions"),
            },
            Mode::Hosts => Texts {
                placeholder: message(cx, "palette-hosts-placeholder"),
                none: message(
                    cx,
                    match open.tailnet.state {
                        TailnetState::Unknown => "palette-hosts-looking",
                        TailnetState::Stopped => "palette-hosts-stopped",
                        TailnetState::LoggedOut => "palette-hosts-logged-out",
                        TailnetState::Failed => "palette-hosts-failed",
                        TailnetState::Running | TailnetState::Missing => "palette-hosts-none",
                    },
                ),
                commands: message(cx, "palette-hosts"),
            },
        };
        Some(palette(open, &texts))
    }

    /// The field's text ranks the commands as it changes, and Return runs
    /// the selected one; a click on the list runs its command, and the
    /// keys move its selection alone while the list has the keyboard.
    fn on_ui_event(&mut self, cx: &mut Cx<'_>, event: &UiEvent) -> Result<(), Error> {
        if event.view != panel() {
            return Ok(());
        }
        let Some(open) = &mut self.open else {
            return Ok(());
        };
        match (&event.kind, event.key.0.as_str()) {
            (UiEventKind::InputChanged { text, .. }, FIELD) => {
                open.query.clone_from(text);
                let recent: &[String] = match open.mode {
                    Mode::Commands => &self.recent,
                    Mode::Themes(_) | Mode::Agents | Mode::Sessions | Mode::Hosts => &[],
                };
                open.rank(recent);
                open.selected = 0;
                cx.request_render(panel())?;
                if !open.ranked.is_empty() {
                    cx.select(panel(), LIST, 0)?;
                }
                self.preview(cx)
            }
            (UiEventKind::Submit { shift, alt, .. }, FIELD) => self.run(
                cx,
                if *alt {
                    Opening::Split
                } else if *shift {
                    Opening::Window
                } else {
                    Opening::Tab
                },
            ),
            // The list's own keys, while it has the keyboard, and a click
            // move the selection, which a theme previews; a click, which
            // leaves the keyboard where it is, Return and a double click run
            // the command, as the list's menu activates its row.
            (UiEventKind::Select { item }, LIST) => {
                open.selected = (*item).min(open.ranked.len().saturating_sub(1));
                self.preview(cx)
            }
            (UiEventKind::Activate { item }, LIST) => {
                open.selected = (*item).min(open.ranked.len().saturating_sub(1));
                self.run(cx, Opening::Tab)
            }
            _ => Ok(()),
        }
    }

    /// The palette's closing, as Escape or a click outside it closes it.
    fn on_event(&mut self, cx: &mut Cx<'_>, events: &[Event]) -> Result<(), Error> {
        for event in events {
            // The themes' list read, or anew: the picker that shows takes
            // it, of its text as typed.
            if *event == Event::ThemesChanged
                && let Some(open) = &mut self.open
                && matches!(open.mode, Mode::Themes(_))
            {
                let (_, entries) = theme_entries(cx)?;
                open.commands = entries;
                open.ranked = rank::rank(&open.commands, &open.query, &[]);
                open.selected = open.selected.min(open.ranked.len().saturating_sub(1));
                cx.request_render(panel())?;
                continue;
            }
            if let Event::Timer { id } = event
                && self.folders_timer == Some(*id)
            {
                self.refresh_sessions(cx)?;
                continue;
            }
            if let Event::Timer { id } = event
                && self.hosts_timer == Some(*id)
            {
                self.refresh_hosts(cx)?;
                continue;
            }
            if let Event::Timer { id } = event
                && self.connect_timer == Some(*id)
            {
                self.look_at_prompts(cx)?;
                continue;
            }
            // A window that the hosts' picker opened: its pane, the first
            // tab's, whose shell connects.
            if let Event::Workspace(WorkspaceEvent::WindowOpened { window }) = event
                && let Some(connecting) = self
                    .connecting
                    .iter_mut()
                    .find(|connecting| connecting.pane.is_none())
                && let Some(tab) = cx
                    .tabs(*window)
                    .ok()
                    .and_then(|tabs| tabs.into_iter().next())
            {
                connecting.pane = Some(tab.focused);
                connecting.looks = 0;
                continue;
            }
            if let Event::PanelClosed(id) = event
                && *id == PanelId::from(PANEL)
            {
                if self.closing > 0 {
                    self.closing -= 1;
                    continue;
                }
                // Closed without a choice, a theme's preview ends.
                if let Some(Open {
                    mode: Mode::Themes(_),
                    ..
                }) = self.open.take()
                {
                    cx.preview_theme(None)?;
                }
            }
        }
        Ok(())
    }
}

impl Palette {
    /// Opens the palette in the focused window, of the commands that it
    /// lists, as the registry gives them now, the recent ones first; open,
    /// its field takes the keys again.
    fn open(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        if self.open.is_some() {
            return cx.focus_node(panel(), FIELD);
        }
        let mut commands: Vec<Entry> = cx
            .commands()?
            .into_iter()
            .filter(listed)
            .map(|command| Entry {
                name: command.name,
                title: command.title,
                keys: command.keys,
                plugin: command.plugin,
                ..Entry::default()
            })
            .collect();
        // The menu bar's items of the commands that need arguments, which
        // the items give, and of the others' arguments, each once; an item
        // of a command listed already, of no arguments, is that command.
        let mut calls = BTreeMap::new();
        for item in cx.menu_bar_items().unwrap_or_default() {
            if !item.enabled
                || (item.args.is_empty() && commands.iter().any(|entry| entry.name == item.command))
            {
                continue;
            }
            let id = call_id(&item.command, &item.args);
            if calls.contains_key(&id) {
                continue;
            }
            commands.push(Entry {
                name: item.command,
                title: item.title,
                keys: item.keys,
                plugin: Some(item.plugin),
                id: id.clone(),
                ..Entry::default()
            });
            calls.insert(id, item.args);
        }
        self.show(cx, Mode::Commands, commands)?;
        if let Some(open) = &mut self.open {
            open.calls = calls;
        }
        Ok(())
    }

    /// Opens the theme picker in the focused window, of the themes of the
    /// appearance in force, its theme first, which it shows; open, its
    /// field takes the keys again.
    fn open_themes(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        if self.open.is_some() {
            return cx.focus_node(panel(), FIELD);
        }
        let (appearance, entries) = theme_entries(cx)?;
        self.show(cx, Mode::Themes(appearance), entries)
    }

    /// Opens the palette's list of the AI agents of every window, the most
    /// urgent first; open, its field takes the keys again.
    fn open_agents(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        if self.open.is_some() {
            return cx.focus_node(panel(), FIELD);
        }
        let mut agents = cx.agents()?;
        agents.sort_by_key(|agent| (urgency(agent.state), std::cmp::Reverse(agent.since)));
        // Each agent's tab's title, by which it is found too.
        let mut titles = std::collections::BTreeMap::new();
        for window in cx.windows()? {
            for tab in cx.tabs(window.id)? {
                titles.insert(tab.id, tab.title);
            }
        }
        let states = [
            message(cx, "palette-agent-waiting"),
            message(cx, "palette-agent-error"),
            message(cx, "palette-agent-done"),
            message(cx, "palette-agent-working"),
            message(cx, "palette-agent-idle"),
        ];
        let entries = agents
            .iter()
            .enumerate()
            .map(|(at, agent)| {
                let tab = titles.get(&agent.tab).cloned().unwrap_or_default();
                let state = &states[urgency(agent.state)];
                Entry {
                    name: at.to_string(),
                    title: match &agent.message {
                        Some(message) => format!("{}: {message}", agent.name),
                        None if tab.is_empty() => agent.name.clone(),
                        None => format!("{} — {tab}", agent.name),
                    },
                    keys: Some(format!("{state} · {}", elapsed(agent.since))),
                    plugin: Some(tab),
                    ..Entry::default()
                }
            })
            .collect();
        self.show(cx, Mode::Agents, entries)?;
        if let Some(open) = &mut self.open {
            open.agents = agents;
        }
        Ok(())
    }

    /// Opens the sessions' switcher: the sessions open, in the order of
    /// their use, the active one marked, then the folders of the config's
    /// `[sessions] folders` and the recent ones, those of no session, each
    /// of its parent folder; open, its field takes the keys again.
    fn open_sessions(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        if self.open.is_some() {
            return cx.focus_node(panel(), FIELD);
        }
        let entries = session_entries(cx)?;
        self.show(cx, Mode::Sessions, entries)?;
        self.folders_asked = 0;
        if self.open.is_some() && self.folders_timer.is_none() {
            self.folders_timer = Some(cx.start_timer(FOLDERS_AGAIN, true)?);
        }
        Ok(())
    }

    /// Of the sessions' switcher that shows, its list anew, as the folders
    /// come of their listing, which takes the disks' time: its text as
    /// typed, its selection on the same entry; of none that shows, or once
    /// it asked [`FOLDERS_ASKS`] times, the timer that asks stops.
    fn refresh_sessions(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        self.folders_asked += 1;
        if self.folders_asked > FOLDERS_ASKS
            || !self
                .open
                .as_ref()
                .is_some_and(|open| open.mode == Mode::Sessions)
        {
            if let Some(timer) = self.folders_timer.take() {
                cx.cancel_timer(timer)?;
            }
            return Ok(());
        }
        let entries = session_entries(cx)?;
        self.renew(cx, entries)
    }

    /// Of the switcher or the picker that shows, its list of `entries`, as
    /// they came anew: its text as typed, its selection on the same entry.
    fn renew(&mut self, cx: &mut Cx<'_>, entries: Vec<Entry>) -> Result<(), Error> {
        let Some(open) = &mut self.open else {
            return Ok(());
        };
        if entries == open.commands {
            return Ok(());
        }
        let chosen = open.chosen().map(|entry| entry.name.clone());
        open.commands = entries;
        open.rank(&[]);
        open.selected = chosen
            .and_then(|name| {
                open.ranked
                    .iter()
                    .position(|&at| open.commands[at].name == name)
            })
            .unwrap_or(0);
        cx.request_render(panel())?;
        if !open.ranked.is_empty() {
            cx.select(panel(), LIST, open.selected)?;
        }
        Ok(())
    }
}

/// The sessions' switcher's entries: the sessions open, in the order of
/// their use, the active one marked, then the layouts, then the folders of
/// the config's `[sessions] folders` and the recent ones, those of no
/// session, each of its parent folder.
fn session_entries(cx: &mut Cx<'_>) -> Result<Vec<Entry>, Error> {
    let sessions = cx.sessions()?;
    let folders = cx.session_folders()?;
    let untitled = message(cx, "palette-session-untitled");
    let current = message(cx, "palette-current");
    let recent_mark = message(cx, "palette-folder-recent");
    let home = folders.home.clone();
    // The sessions of no name, numbered in the order they were made, as
    // their ids follow it: the first of none, then 2 and on.
    let mut unnamed: Vec<u64> = sessions
        .iter()
        .filter(|session| session.name.is_empty())
        .map(|session| session.id.0)
        .collect();
    unnamed.sort_unstable();
    let mut entries: Vec<Entry> = sessions
        .iter()
        .map(|session| Entry {
            name: format!("{SESSION}{}", session.id.0),
            title: if session.name.is_empty() {
                match unnamed.iter().position(|&id| id == session.id.0) {
                    Some(0) | None => untitled.clone(),
                    Some(at) => format!("{untitled} {}", at + 1),
                }
            } else {
                session.name.clone()
            },
            keys: session.active.then(|| current.clone()),
            plugin: session.folder.clone(),
            ..Entry::default()
        })
        .collect();
    let layout_mark = message(cx, "palette-layout");
    entries.extend(folders.layouts.iter().map(|name| Entry {
        name: format!("{LAYOUT}{name}"),
        title: name.clone(),
        keys: Some(layout_mark.clone()),
        plugin: None,
        ..Entry::default()
    }));
    let taken: Vec<&str> = sessions
        .iter()
        .filter_map(|session| session.folder.as_deref())
        .collect();
    let mut seen: Vec<String> = Vec::new();
    let listed = folders
        .configured
        .iter()
        .map(|folder| (folder, false))
        .chain(folders.recent.iter().map(|folder| (folder, true)));
    for (folder, recent) in listed {
        if taken.contains(&folder.as_str()) || seen.contains(folder) {
            continue;
        }
        seen.push(folder.clone());
        let (parent, name) = parts(folder, home.as_deref());
        let keys = match (recent, parent.is_empty()) {
            (true, true) => Some(recent_mark.clone()),
            (true, false) => Some(format!("{recent_mark} · {parent}")),
            (false, true) => None,
            (false, false) => Some(parent),
        };
        entries.push(Entry {
            name: format!("{FOLDER}{folder}"),
            title: name,
            keys,
            plugin: Some(folder.clone()),
            ..Entry::default()
        });
    }
    Ok(entries)
}

impl Palette {
    /// Opens the hosts' picker: the tailnet's hosts, online first, then the
    /// ssh config's; open, its field takes the keys again. Of Tailscale's
    /// state not known yet, or of no host of the ssh config yet, as the
    /// host reads both on threads of their own, it asks again while it
    /// shows.
    fn open_hosts(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        if self.open.is_some() {
            return cx.focus_node(panel(), FIELD);
        }
        let (tailnet, configured, entries) = host_entries(cx, None);
        self.show(cx, Mode::Hosts, entries)?;
        let Some(open) = &mut self.open else {
            return Ok(());
        };
        let settled = tailnet.state != TailnetState::Unknown && configured;
        open.tailnet = tailnet;
        self.hosts_asked = 0;
        if !settled && self.hosts_timer.is_none() {
            self.hosts_timer = Some(cx.start_timer(HOSTS_AGAIN, true)?);
        }
        Ok(())
    }

    /// Of the hosts' picker that shows, its list anew, as the host's look
    /// at the tailnet or its read of the ssh config ends: of the tailnet as
    /// it was told last once its state is known, so that Tailscale's
    /// command line runs no more for it. Of none that shows, once both are
    /// told, or once it asked [`HOSTS_ASKS`] times, the timer that asks
    /// stops.
    fn refresh_hosts(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        self.hosts_asked += 1;
        let known = self
            .open
            .as_ref()
            .filter(|open| open.mode == Mode::Hosts)
            .map(|open| {
                (open.tailnet.state != TailnetState::Unknown).then(|| open.tailnet.clone())
            });
        let showing = known.is_some();
        let mut settled = false;
        if let Some(known) = known {
            let (tailnet, configured, entries) = host_entries(cx, known);
            settled = tailnet.state != TailnetState::Unknown && configured;
            if let Some(open) = &mut self.open
                && open.tailnet != tailnet
            {
                open.tailnet = tailnet;
                cx.request_render(panel())?;
            }
            self.renew(cx, entries)?;
        }
        if (!showing || settled || self.hosts_asked >= HOSTS_ASKS)
            && let Some(timer) = self.hosts_timer.take()
        {
            cx.cancel_timer(timer)?;
        }
        Ok(())
    }

    /// Connects to `destination` where `opening` says: a new tab of the
    /// focused window, a split of its focused pane, or a new window, whose
    /// shell runs `ssh` once it shows its prompt, as the shell's own `ssh`
    /// takes the terminal's name that the host knows.
    fn connect(
        &mut self,
        cx: &mut Cx<'_>,
        destination: &str,
        opening: Opening,
    ) -> Result<(), Error> {
        let line = format!("ssh {destination}");
        let pane = match opening {
            Opening::Window => {
                cx.open_window()?;
                None
            }
            // The new pane takes the keyboard, and the new tab shows, as
            // a split's and a new tab's of the user's own.
            Opening::Split => match cx.focused_pane() {
                Some(pane) => {
                    let new = cx.split(pane, SplitDirection::Horizontal, Side::Second)?;
                    cx.focus_pane(new)?;
                    Some(new)
                }
                None => return Ok(()),
            },
            Opening::Tab => match cx.focused_window() {
                Some(window) => {
                    let (tab, new) = cx.new_tab(window, None)?;
                    cx.activate_tab(tab)?;
                    Some(new)
                }
                None => return Ok(()),
            },
        };
        self.connecting.push(Connecting {
            pane,
            line,
            looks: 0,
        });
        if self.connect_timer.is_none() {
            self.connect_timer = Some(cx.start_timer(PROMPT_AGAIN, true)?);
        }
        Ok(())
    }

    /// Looks at the command lines of the panes that connect: a shell that
    /// edits an empty one runs the pane's `ssh`; past [`PROMPT_LOOKS`], a
    /// shell that marks no prompt has it typed ahead, one whose line the
    /// user began, or a pane gone, has it not, and a window that never
    /// opened is forgotten. Of none left, the timer stops.
    fn look_at_prompts(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        for mut connecting in std::mem::take(&mut self.connecting) {
            connecting.looks += 1;
            let late = connecting.looks >= PROMPT_LOOKS;
            let Some(pane) = connecting.pane else {
                if !late {
                    self.connecting.push(connecting);
                }
                continue;
            };
            match cx.edited_line(pane) {
                Ok(Some(edited)) if edited.is_empty() => {
                    // A shell that left its prompt as this looked: typed
                    // ahead, as it takes it at the next.
                    if cx.run_line(pane, &connecting.line).is_err() {
                        let _ = cx.send_text(pane, &format!("{}\r", connecting.line));
                    }
                }
                _ if !late => self.connecting.push(connecting),
                Ok(None) => {
                    let _ = cx.send_text(pane, &format!("{}\r", connecting.line));
                }
                _ => {}
            }
        }
        if self.connecting.is_empty()
            && let Some(timer) = self.connect_timer.take()
        {
            cx.cancel_timer(timer)?;
        }
        Ok(())
    }
}

/// The hosts' picker's entries, the tailnet, of `known` where it was told
/// already, else as the host tells it, and whether the ssh config named a
/// host: the tailnet's hosts, online first, then by their names, each of
/// its system's icon, a mark of Tailscale SSH and, offline, when it was
/// seen last; then the ssh config's hosts. A host whose name a shell would
/// read as more than a name is left out.
fn host_entries(cx: &mut Cx<'_>, known: Option<Tailnet>) -> (Tailnet, bool, Vec<Entry>) {
    let tailnet = known.unwrap_or_else(|| {
        cx.tailnet_hosts().unwrap_or_else(|_| Tailnet {
            state: TailnetState::Missing,
            ..Tailnet::default()
        })
    });
    let configured = cx.ssh_hosts().unwrap_or_default();
    let any_configured = !configured.is_empty();
    let now = cx.now().ok().map(|now| now.time);
    let ssh = message(cx, "palette-host-tailscale-ssh");
    let plain = message(cx, "palette-host-tailnet");
    let config = message(cx, "palette-host-config");
    let mut entries = Vec::new();
    for host in &tailnet.hosts {
        let Some(destination) = destination(host) else {
            continue;
        };
        let mut keys = if host.ssh { ssh.clone() } else { plain.clone() };
        if !host.online
            && let Some(seen) = host.last_seen
            && let Some(now) = now
        {
            let ago = ago(now.saturating_sub(seen));
            keys = format!(
                "{keys} · {}",
                message_of(cx, "palette-host-seen", &[("ago", &ago)])
            );
        }
        // Its addresses and its system find it too; its destination, its
        // MagicDNS name of most, finds it as the entry's name.
        let found: Vec<&str> = host
            .addresses
            .iter()
            .chain(&host.os)
            .map(String::as_str)
            .collect();
        entries.push(Entry {
            name: destination,
            title: if host.name.is_empty() {
                host.dns_name.clone().unwrap_or_default()
            } else {
                host.name.clone()
            },
            keys: Some(keys),
            plugin: Some(found.join(" ")),
            icon: Some(system_icon(host.os.as_deref()).to_owned()),
            ..Entry::default()
        });
    }
    entries.extend(
        configured
            .into_iter()
            .filter(|alias| is_destination(alias))
            .map(|alias| Entry {
                name: alias.clone(),
                title: alias,
                keys: Some(config.clone()),
                icon: Some("remote".to_owned()),
                ..Entry::default()
            }),
    );
    (tailnet, any_configured, entries)
}

/// Where `ssh` reaches `host`: its MagicDNS name, or else its first
/// address, or else its name, of those that [`is_destination`] takes.
fn destination(host: &TailnetHost) -> Option<String> {
    host.dns_name
        .iter()
        .chain(host.addresses.first())
        .chain(std::iter::once(&host.name))
        .find(|name| is_destination(name))
        .cloned()
}

/// Whether `name` is a destination that a shell reads as one word of
/// itself alone, and `ssh` as no option: a letter or a digit, then those,
/// dots, hyphens, underscores and `@`, `:`, `%`, `+`, `=` and `,`, of an
/// address of IPv6 or a user's name too; 255 characters at most.
fn is_destination(name: &str) -> bool {
    name.len() <= 255
        && name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-@:%+=,".contains(c))
}

/// The icon of a host of the system `os`, as Tailscale names it.
fn system_icon(os: Option<&str>) -> &'static str {
    match os.map(str::to_ascii_lowercase).as_deref() {
        Some("linux") => "linux",
        Some("macos" | "ios" | "tvos") => "apple",
        Some("windows") => "windows",
        Some("android") => "android",
        Some("freebsd") => "freebsd",
        _ => "server",
    }
}

/// How long `since` milliseconds are, short: seconds, minutes, hours, and
/// days past one.
fn ago(since: u64) -> String {
    let days = since / 86_400_000;
    if days > 0 {
        format!("{days} d")
    } else {
        elapsed(since)
    }
}

impl Palette {
    /// Opens the palette's panel in the focused window, of `mode` and
    /// `entries`.
    fn show(&mut self, cx: &mut Cx<'_>, mode: Mode, entries: Vec<Entry>) -> Result<(), Error> {
        let Some(window) = cx.focused_window() else {
            return Ok(());
        };
        cx.open_panel(
            PANEL,
            PanelOptions {
                anchor: Anchor::WindowCorner {
                    window,
                    corner: Corner::Top,
                },
                role: Role::Dialog,
                close_outside: true,
                close_escape: true,
                takes_keys: false,
                close_typing: false,
            },
        )?;
        let recent: &[String] = match mode {
            Mode::Commands => &self.recent,
            Mode::Themes(_) | Mode::Agents | Mode::Sessions | Mode::Hosts => &[],
        };
        self.open = Some(Open::new(mode, entries, recent));
        Ok(())
    }

    /// Of the theme picker, previews the selected theme, or the config's
    /// of none.
    fn preview(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        let Some(open) = &self.open else {
            return Ok(());
        };
        if !matches!(open.mode, Mode::Themes(_)) {
            return Ok(());
        }
        cx.preview_theme(open.chosen().map(|entry| entry.name.as_str()))
    }

    /// Moves the selection by `delta` places, within the list.
    fn step(&mut self, cx: &mut Cx<'_>, delta: i64) -> Result<(), Error> {
        let Some(open) = &mut self.open else {
            return Ok(());
        };
        let Some(last) = open.ranked.len().checked_sub(1) else {
            return Ok(());
        };
        let at = i64::try_from(open.selected)
            .unwrap_or(0)
            .saturating_add(delta);
        open.selected = usize::try_from(at.max(0)).unwrap_or(0).min(last);
        cx.select(panel(), LIST, open.selected)?;
        self.preview(cx)
    }

    /// Runs the selected command as the user's, once the palette closes,
    /// and puts it first among the recent ones, which the state keeps; of
    /// the hosts' picker, connects to the host chosen where `opening` says.
    fn run(&mut self, cx: &mut Cx<'_>, opening: Opening) -> Result<(), Error> {
        let Some((mode, name, key, args)) = self.open.as_ref().and_then(|open| {
            let chosen = open.chosen()?;
            let args = open.calls.get(&chosen.id).cloned().unwrap_or_default();
            Some((
                open.mode,
                chosen.name.clone(),
                chosen.recent_key().to_owned(),
                args,
            ))
        }) else {
            return Ok(());
        };
        cx.close_panel(PANEL)?;
        self.closing += 1;
        let open = self.open.take();
        // Of the agents' list, the agent's pane, its tab and its window.
        if mode == Mode::Agents {
            let agent =
                open.and_then(|open| open.agents.into_iter().nth(name.parse::<usize>().ok()?));
            return match agent {
                Some(agent) => bring_forward(cx, &agent),
                None => Ok(()),
            };
        }
        // Of the theme picker, the theme named for its appearance.
        if let Mode::Themes(variant) = mode {
            return cx.set_theme(variant, &name);
        }
        // Of the sessions' switcher, the session, or one of the folder.
        if mode == Mode::Sessions {
            return switch_to(cx, &name);
        }
        // Of the hosts' picker, the host, in a new tab, a split or a new
        // window.
        if mode == Mode::Hosts {
            return self.connect(cx, &name, opening);
        }
        self.recent.retain(|kept| *kept != key);
        self.recent.insert(0, key);
        self.recent.truncate(MOST_RECENT);
        let recent = self.recent.iter().cloned().map(Data::Text).collect();
        // Without a state directory, they stay for this run.
        let _ = cx.set_state(Data::Map(
            [(STATE_RECENT.to_owned(), Data::List(recent))].into(),
        ));
        cx.run_command(&name, args)
    }
}

/// The place of an agent of `state` in the list: waiting first, then
/// failed, done, at work, and of no state last.
fn urgency(state: Option<AgentState>) -> usize {
    match state {
        Some(AgentState::Waiting) => 0,
        Some(AgentState::Error) => 1,
        Some(AgentState::Done) => 2,
        Some(AgentState::Working) => 3,
        None => 4,
    }
}

/// How long `since` milliseconds are, short: seconds, minutes, hours.
fn elapsed(since: u64) -> String {
    let seconds = since / 1000;
    match seconds {
        0..60 => format!("{seconds} s"),
        60..3600 => format!("{} min", seconds / 60),
        _ => format!("{} h", seconds / 3600),
    }
}

/// Brings `agent`'s pane forward: its tab, the pane, and its window,
/// unless it has the focus.
fn bring_forward(cx: &mut Cx<'_>, agent: &AgentInfo) -> Result<(), Error> {
    bring(cx, agent.window, agent.tab, agent.pane)
}

/// Brings the pane `pane` of the tab `tab` of the window `window` forward:
/// its tab, the pane, and its window, unless it has the focus.
fn bring(cx: &mut Cx<'_>, window: WindowId, tab: TabId, pane: PaneId) -> Result<(), Error> {
    cx.activate_tab(tab)?;
    cx.focus_pane(pane)?;
    if cx.focused_window() == Some(window) {
        return Ok(());
    }
    let number = cx
        .windows()?
        .into_iter()
        .find(|each| each.id == window)
        .and_then(|window| window.number);
    if let Some(number) = number {
        let mut args = Args::new();
        args.insert("index".to_owned(), Value::Integer(i64::from(number)));
        cx.run_command(GOTO_WINDOW, args)?;
    }
    Ok(())
}

/// Switches to the session of the switcher's entry `name`, or, of a
/// folder's, to the session opened there, or to one that it opens there,
/// named after the folder.
fn switch_to(cx: &mut Cx<'_>, name: &str) -> Result<(), Error> {
    if let Some(layout) = name.strip_prefix(LAYOUT) {
        let mut args = Args::new();
        args.insert("name".to_owned(), Value::String(layout.to_owned()));
        return cx.run_command(OPEN_LAYOUT, args);
    }
    if let Some(id) = name.strip_prefix(SESSION) {
        let Ok(id) = id.parse::<u64>() else {
            return Ok(());
        };
        return cx.switch_session(SessionId(id));
    }
    let Some(folder) = name.strip_prefix(FOLDER) else {
        return Ok(());
    };
    let opened = cx
        .sessions()?
        .into_iter()
        .find(|session| session.folder.as_deref() == Some(folder));
    if let Some(session) = opened {
        return cx.switch_session(session.id);
    }
    let (_, title) = parts(folder, None);
    cx.new_session(&title, Some(folder)).map(|_| ())
}

/// The folder that holds `folder`, an absolute path, of `~` for `home`,
/// and its own name: `~/src` and `api` of `/Users/me/src/api`; none and
/// `~` of the home folder itself, and none and `/` of the root.
fn parts(folder: &str, home: Option<&str>) -> (String, String) {
    let trimmed = folder.trim_end_matches('/');
    // A home of a last `/`, as `HOME` may be written, the same.
    let home = home
        .map(|home| home.trim_end_matches('/'))
        .filter(|home| !home.is_empty());
    if home == Some(trimmed) {
        return (String::new(), "~".to_owned());
    }
    let (parent, name) = match trimmed.rsplit_once('/') {
        Some(("", name)) => ("/".to_owned(), name.to_owned()),
        Some((parent, name)) => (parent.to_owned(), name.to_owned()),
        None => (String::new(), trimmed.to_owned()),
    };
    let parent = match home {
        Some(home) if parent == home => "~".to_owned(),
        Some(home) => match parent
            .strip_prefix(home)
            .filter(|rest| rest.starts_with('/'))
        {
            Some(rest) => format!("~{rest}"),
            None => parent,
        },
        None => parent,
    };
    (
        parent,
        if name.is_empty() {
            "/".to_owned()
        } else {
            name
        },
    )
}

/// The palette's texts, in the language shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Texts {
    placeholder: String,
    none: String,
    commands: String,
}

/// The palette's view of `open`: its field, a search field, large, of no
/// box and no ring, a thin line, and the list of the commands that it
/// ranks, each of its title and its keys at its end, as key caps, of a
/// menu's look, or a line of none.
fn palette(open: &Open, texts: &Texts) -> Node {
    let field = Node::container(vec![
        Node::field(texts.placeholder.as_str())
            .key(FIELD)
            .search()
            .layout(Layout {
                width: Length::Fraction(1.0),
                ..Layout::default()
            })
            .style(Style {
                background: Some(Token::from("transparent")),
                text_size: Some(TextSize::Large),
                hides_ring: true,
                ..Style::default()
            }),
    ])
    .layout(Layout {
        // Its glass nearer the panel's edge than its text's room.
        padding: Edges {
            top: 10.0,
            right: 14.0,
            bottom: 10.0,
            left: 8.0,
        },
        ..Layout::default()
    });
    let secondary = |text: &str| {
        Node::text(text).style(Style {
            color: Some(Token::from("text.secondary")),
            text_size: Some(TextSize::Small),
            ..Style::default()
        })
    };
    // A row: its title, and its keys at its end, as key caps of the
    // commands', a secondary text of the themes' and the agents'.
    let end = match open.mode {
        Mode::Commands => Node::keys("").style(Style {
            text_size: Some(TextSize::Small),
            ..Style::default()
        }),
        Mode::Themes(_) | Mode::Agents | Mode::Sessions | Mode::Hosts => secondary(""),
    };
    // A host's row, its system's icon before its name.
    let mut parts = vec![Node::text(""), Node::spacer(), end];
    if open.mode == Mode::Hosts {
        parts.insert(
            0,
            Node::icon("").style(Style {
                color: Some(Token::from("text.secondary")),
                ..Style::default()
            }),
        );
    }
    let row = Node::container(parts).layout(Layout {
        gap: 8.0,
        align: Align::Center,
        padding: Edges {
            top: 4.0,
            right: 16.0,
            bottom: 4.0,
            left: 16.0,
        },
        ..Layout::default()
    });
    let items = open
        .ranked
        .iter()
        .map(|&at| {
            let entry = &open.commands[at];
            let mut texts = vec![entry.title.clone(), entry.keys.clone().unwrap_or_default()];
            if open.mode == Mode::Hosts {
                texts.insert(0, entry.icon.clone().unwrap_or_default());
            }
            ListItem {
                texts,
                ..ListItem::default()
            }
        })
        .collect();
    let shown = open.ranked.len().min(MOST_ROWS);
    let mut list = Node::list(row, open.ranked.len(), (0, items))
        .key(LIST)
        .label(texts.commands.as_str())
        .layout(Layout {
            width: Length::Fraction(1.0),
            height: Length::Points(shown as f32 * ROW),
            ..Layout::default()
        });
    if let lokyr_plugin_sdk::view::Kind::List(list) = &mut list.kind {
        list.row_height = Some(ROW);
        list.menu = true;
    }
    let below = if open.ranked.is_empty() {
        Node::container(vec![list, secondary(&texts.none).key(NONE)]).layout(Layout {
            direction: Direction::Column,
            padding: Edges {
                top: 10.0,
                right: 20.0,
                bottom: 12.0,
                left: 20.0,
            },
            ..Layout::default()
        })
    } else {
        Node::container(vec![list]).layout(Layout {
            direction: Direction::Column,
            padding: Edges {
                top: 6.0,
                right: 0.0,
                bottom: 6.0,
                left: 0.0,
            },
            ..Layout::default()
        })
    };
    Node::container(vec![field, Node::separator(), below])
        .layout(Layout {
            direction: Direction::Column,
            width: Length::Points(WIDTH),
            ..Layout::default()
        })
        .style(Style {
            background: Some(Token::from("panel.bg")),
            border: Some(Border {
                color: Token::from("panel.border"),
                width: 1.0,
            }),
            radius: 10.0,
            shadow: Some(Shadow::default()),
            clip: true,
            ..Style::default()
        })
}

#[cfg(test)]
mod tests;
