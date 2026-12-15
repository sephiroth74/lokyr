//! Built-in plugin of the splits.
//!
//! Its commands split the focused pane, right or down; move the keyboard to
//! the pane beside it in a direction, or to the next or the previous of its
//! tab's; move a divider by cells; zoom the pane, or end the zoom; share
//! every split by its panes again; swap the pane with the one beside it;
//! and move it out to a tab or a window of its own. The system's keymap
//! binds their keys. Its config shows the panes of a tab as cards, of a
//! header each, its program's icon, its title and its folder, the buttons
//! of the pane's actions on the card that has the keyboard, or plain, of
//! their titles in their headers where asked; fades the panes that have
//! not the keyboard; and has the keyboard follow the pointer. The tabs' layouts are the host's, which the
//! commands change through the HostApi. Like every built-in plugin, it
//! depends only on the plugin SDK.

#![forbid(unsafe_code)]

mod geometry;
mod icons;

use lokyr_plugin_sdk::command::{
    Args, Capability, Category, Code, Command, Error, Kind, Param, Value,
};
use lokyr_plugin_sdk::event::WorkspaceEvent;
use lokyr_plugin_sdk::host::{
    BroadcastTo, Direction as Lie, Edge, LONGEST_NOTICE, MenuItem, MenuPlace, NoticeLevel, PaneId,
    PaneLabel, PaneLook, Side, TabInfo,
};
use lokyr_plugin_sdk::message::{Data, Event};
use lokyr_plugin_sdk::plugin::{Cx, Plugin};
use lokyr_plugin_sdk::ui::{Anchor, PanelId, PanelOptions, Role as PanelRole, UiEvent, ViewId};
use lokyr_plugin_sdk::view::{
    Align, Button, Edges, FontWeight, Hover, Justify, Key, Kind as NodeKind, Layout, Length, Node,
    PointerShape, Style, Toggle, Token, UiEventKind,
};

use crate::geometry::{Towards, rects};
pub use crate::icons::Icons;
pub use lokyr_plugin_sdk::host::short_folder;

lokyr_plugin_sdk::export_plugin!(Splits);

/// Splits the focused pane, `right`, `left`, `down` or `up`, the new pane
/// taking the keyboard on that side.
const SPLIT: &str = "splits.split";
/// Moves the keyboard to the pane beside the focused one, `left`, `right`,
/// `up` or `down`.
const FOCUS: &str = "splits.focus";
/// Moves the keyboard to the next pane of the tab, or the previous, round.
const FOCUS_NEXT: &str = "splits.focus-next";
const FOCUS_PREV: &str = "splits.focus-prev";
/// Moves a divider of the focused pane `cells` cells towards `direction`.
const RESIZE: &str = "splits.resize";
/// Zooms the focused pane, or ends the tab's zoom.
const ZOOM: &str = "splits.zoom-toggle";
/// Shares every split of the tab by its panes again.
const EQUALIZE: &str = "splits.equalize";
/// Swaps the focused pane with the one beside it towards `direction`.
const SWAP: &str = "splits.swap";
/// Moves the focused pane to a tab of its own, after its tab.
const MOVE_TO_TAB: &str = "splits.move-to-tab";
/// Moves the focused pane to a window of its own.
const MOVE_TO_WINDOW: &str = "splits.move-to-window";
/// Closes the focused pane of a tab of more than one, asking first while a
/// program other than the shell runs in it.
const CLOSE: &str = "splits.close";

static CATALOGS: [(&str, &str); 2] = [
    ("en", include_str!("../locales/en/splits.ftl")),
    ("it", include_str!("../locales/it/splits.ftl")),
];

/// A command: its name, its English title, and its parameters, each of its
/// name, its kind and its default.
type Spec = (
    &'static str,
    &'static str,
    &'static [(&'static str, Kind, Option<i64>)],
);

/// The commands, in the order of the menus.
const COMMANDS: [Spec; 11] = [
    (SPLIT, "Split Pane", &[("direction", Kind::String, None)]),
    (FOCUS, "Select Pane", &[("direction", Kind::String, None)]),
    (FOCUS_NEXT, "Select Next Pane", &[]),
    (FOCUS_PREV, "Select Previous Pane", &[]),
    (
        RESIZE,
        "Resize Pane",
        &[
            ("direction", Kind::String, None),
            ("cells", Kind::Integer, Some(1)),
        ],
    ),
    (ZOOM, "Zoom Pane", &[]),
    (EQUALIZE, "Equalize Panes", &[]),
    (SWAP, "Swap Pane", &[("direction", Kind::String, None)]),
    (MOVE_TO_TAB, "Move Pane to New Tab", &[]),
    (MOVE_TO_WINDOW, "Move Pane to New Window", &[]),
    (CLOSE, "Close Pane", &[]),
];

/// A menu's item: its menu, its command, its direction, its title's
/// message and its submenu's title's message.
type Item = (
    MenuPlace,
    &'static str,
    Option<&'static str>,
    Option<&'static str>,
    &'static str,
);

/// The menus' items: each one's menu, its command, its direction, if it
/// takes one, the message of its title, if not the command's, and the
/// message of the title of the submenu that it goes into. The Shell menu's
/// splits in a submenu of their own, and the other panes' commands in
/// another, whose items of the commands of no direction take the place of
/// their own items; the context menu's in one.
const ITEMS: [Item; 23] = [
    (
        BAR,
        SPLIT,
        Some("right"),
        Some("menu-split-right"),
        SPLIT_SUBMENU,
    ),
    (
        BAR,
        SPLIT,
        Some("left"),
        Some("menu-split-left"),
        SPLIT_SUBMENU,
    ),
    (
        BAR,
        SPLIT,
        Some("down"),
        Some("menu-split-down"),
        SPLIT_SUBMENU,
    ),
    (BAR, SPLIT, Some("up"), Some("menu-split-up"), SPLIT_SUBMENU),
    (BAR, FOCUS_NEXT, None, None, PANE_SUBMENU),
    (BAR, FOCUS_PREV, None, None, PANE_SUBMENU),
    (
        BAR,
        FOCUS,
        Some("left"),
        Some("menu-select-left"),
        PANE_SUBMENU,
    ),
    (
        BAR,
        FOCUS,
        Some("right"),
        Some("menu-select-right"),
        PANE_SUBMENU,
    ),
    (BAR, FOCUS, Some("up"), Some("menu-select-up"), PANE_SUBMENU),
    (
        BAR,
        FOCUS,
        Some("down"),
        Some("menu-select-down"),
        PANE_SUBMENU,
    ),
    (BAR, ZOOM, None, None, PANE_SUBMENU),
    (BAR, EQUALIZE, None, None, PANE_SUBMENU),
    (BAR, MOVE_TO_TAB, None, None, PANE_SUBMENU),
    (BAR, MOVE_TO_WINDOW, None, None, PANE_SUBMENU),
    (BAR, READ_ONLY_PANE, None, None, PANE_SUBMENU),
    (BAR, CLOSE, None, None, PANE_SUBMENU),
    (
        CONTEXT,
        SPLIT,
        Some("right"),
        Some("menu-split-right"),
        PANE_SUBMENU,
    ),
    (
        CONTEXT,
        SPLIT,
        Some("left"),
        Some("menu-split-left"),
        PANE_SUBMENU,
    ),
    (
        CONTEXT,
        SPLIT,
        Some("down"),
        Some("menu-split-down"),
        PANE_SUBMENU,
    ),
    (
        CONTEXT,
        SPLIT,
        Some("up"),
        Some("menu-split-up"),
        PANE_SUBMENU,
    ),
    (CONTEXT, MOVE_TO_TAB, None, None, PANE_SUBMENU),
    (CONTEXT, MOVE_TO_WINDOW, None, None, PANE_SUBMENU),
    (CONTEXT, CLOSE, None, None, PANE_SUBMENU),
];

/// The panes' menu of the menu bar, and the pane's context menu.
const BAR: MenuPlace = MenuPlace::Bar(Category::Panes);
const CONTEXT: MenuPlace = MenuPlace::PaneContext;

/// The message of the title of the submenus of the panes' items, the
/// context menu's and the Shell menu's, and of the Shell menu's of the
/// splits.
const PANE_SUBMENU: &str = "menu-pane";
const SPLIT_SUBMENU: &str = "menu-split";

/// The keys of a card's header: the header itself, which a click gives
/// its pane the keyboard, and its buttons.
const HEADER: &str = "header";
const SPLIT_RIGHT: &str = "split-right";
const SPLIT_DOWN: &str = "split-down";
const ZOOM_BUTTON: &str = "zoom";
const MORE: &str = "more";
const CLOSE_BUTTON: &str = "close";

/// The panel of a card's More menu.
const MENU: &str = "splits.more";

/// The keys of More's items: the pane's other actions, as its context
/// menu's Pane submenu has them.
const SPLIT_LEFT: &str = "split-left";
const SPLIT_UP: &str = "split-up";
const TO_TAB: &str = "move-to-tab";
const TO_WINDOW: &str = "move-to-window";
const FLOAT: &str = "float";
const LEAVE: &str = "leave-broadcast";
const JOIN: &str = "join-broadcast";
const READ_ONLY: &str = "read-only";

/// The app's commands that More's items run, which its manifest declares.
const FLOAT_PANE: &str = "pane.float";
const LEAVE_BROADCAST: &str = "pane.leave-broadcast";
const JOIN_BROADCAST: &str = "pane.join-broadcast";
const READ_ONLY_PANE: &str = "pane.toggle-read-only";

/// The side of a card's header's buttons, and of their room, in points.
const BUTTON: f32 = 22.0;

/// The height of a card's header, in points, under the pane's padding at
/// the card's top.
const HEADER_HEIGHT: f32 = 26.0;

/// The most characters of a card's header's title and folder, far more
/// than its room shows.
const MOST_SHOWN: usize = 256;

/// The plugin of the splits: its config, the icons of its programs, the
/// notice that told its icons that the host has not, the panes' headers
/// that it rendered, each of its last tree, which it renders again as
/// their trees change, and the pane whose More menu shows; the layouts are
/// the host's.
#[derive(Debug, Default)]
pub struct Splits {
    settings: Settings,
    icons: Icons,
    told: Option<String>,
    headers: Vec<(PaneId, Option<Node>)>,
    menu: Option<PaneId>,
}

/// Its config, as `[plugins.splits]` gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Settings {
    /// How the panes of a tab of more than one show.
    look: PaneLook,
    /// How much the panes that have not the keyboard fade, from 0 to 1.
    dim: f32,
    /// Whether each pane of a tab of more than one shows its title.
    titles: bool,
    /// Whether the keyboard follows the pointer.
    follows: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            look: PaneLook::Cards,
            dim: 0.15,
            titles: false,
            follows: false,
        }
    }
}

impl Settings {
    /// The settings of `config`, its section, which the host checked
    /// against the schema and gave its defaults.
    fn of(config: &Data) -> Self {
        let mut settings = Self::default();
        let Data::Map(config) = config else {
            return settings;
        };
        settings.dim = match config.get("dim-inactive") {
            Some(Data::Number(dim)) => *dim as f32,
            Some(Data::Integer(dim)) => *dim as f32,
            _ => settings.dim,
        }
        .clamp(0.0, 1.0);
        if let Some(Data::Text(look)) = config.get("look") {
            settings.look = match look.as_str() {
                "plain" => PaneLook::Plain,
                _ => PaneLook::Cards,
            };
        }
        let flag = |name: &str| matches!(config.get(name), Some(Data::Boolean(true)));
        settings.titles = flag("pane-titles");
        settings.follows = flag("focus-follows-mouse");
        settings
    }
}

impl Plugin for Splits {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        self.configure(cx)?;
        cx.subscribe(&WorkspaceEvent::NAMES)?;
        for (name, title, params) in COMMANDS {
            cx.register_command(Command {
                name: name.to_owned(),
                title: title.to_owned(),
                category: Category::Panes,
                // Each splits, closes, moves or focuses the tab's panes,
                // which a plugin that runs it takes the workspace's writes
                // of.
                capabilities: vec![Capability::WorkspaceWrite],
                params: params
                    .iter()
                    .map(|&(name, kind, default)| Param {
                        name: name.to_owned(),
                        kind,
                        default: default.map(Value::Integer),
                    })
                    .collect(),
                when: None,
            })?;
        }
        for (place, command, direction, title, submenu) in ITEMS {
            cx.add_menu_item(MenuItem {
                place,
                command: command.to_owned(),
                args: direction.map_or_default(towards),
                title: title.map(str::to_owned),
                submenu: Some(submenu.to_owned()),
                ticked: false,
            })?;
        }
        Ok(())
    }

    /// Whether a command would change the focused tab: a pane beside to
    /// select or swap with, a tab of more than one pane to zoom, equalize,
    /// close or move a pane out of, and a window of more than one pane to
    /// move one out of, but of tmux's, whose panes stay in tmux's window; a
    /// split, and a resize, always.
    fn applies(&mut self, cx: &mut Cx<'_>, name: &str, args: &Args) -> bool {
        let Ok(Some((tab, pane))) = focused(cx) else {
            return false;
        };
        let several = tab.panes.len() > 1;
        match name {
            FOCUS | SWAP => direction(args)
                .and_then(|towards| beside(cx, &tab, pane, towards))
                .is_ok_and(|beside| beside.is_some()),
            FOCUS_NEXT | FOCUS_PREV => several && tab.zoomed.is_none(),
            ZOOM => several || tab.zoomed.is_some(),
            EQUALIZE | MOVE_TO_TAB | CLOSE => several,
            MOVE_TO_WINDOW => {
                !tab.tmux && (several || cx.tabs(tab.window).is_ok_and(|tabs| tabs.len() > 1))
            }
            _ => true,
        }
    }

    fn catalogs(&self) -> lokyr_plugin_sdk::plugin::Catalogs {
        lokyr_plugin_sdk::plugin::built_in(&CATALOGS)
    }

    fn config_schema(&self) -> Option<std::borrow::Cow<'static, str>> {
        Some(include_str!("../splits.schema.json").into())
    }

    /// A pane's header: its card's, or its title, while the config shows
    /// them; and a card's More menu.
    fn render(&mut self, cx: &mut Cx<'_>, view: &ViewId) -> Option<Node> {
        if *view == ViewId::Panel(PanelId::from(MENU)) {
            return self.menu_tree(cx);
        }
        let ViewId::PaneHeader(pane) = view else {
            return None;
        };
        let node = self.header(cx, *pane);
        match self.headers.iter_mut().find(|(known, _)| known == pane) {
            Some((_, last)) => last.clone_from(&node),
            None => self.headers.push((*pane, node.clone())),
        }
        node
    }

    /// A change of its config takes it; a change of the workspace renders
    /// again the headers whose trees it changed.
    fn on_event(&mut self, cx: &mut Cx<'_>, events: &[Event]) -> Result<(), Error> {
        let mut again = false;
        for event in events {
            match event {
                Event::ConfigChanged => {
                    self.configure(cx)?;
                    again = true;
                }
                Event::Workspace(WorkspaceEvent::PaneClosed { pane, .. }) => {
                    self.headers.retain(|(known, _)| known != pane);
                    again = true;
                }
                Event::Workspace(_) => again = true,
                _ => {}
            }
        }
        if again {
            self.render_again(cx);
        }
        Ok(())
    }

    fn on_command(&mut self, cx: &mut Cx<'_>, name: &str, args: Args) -> Result<(), Error> {
        let Some((tab, pane)) = focused(cx)? else {
            return Ok(());
        };
        act(cx, &tab, pane, name, &args)
    }

    /// A click on a card's header gives its pane the keyboard; on one of
    /// its buttons, does the pane's action; on More's item, does the pane's
    /// other action.
    fn on_ui_event(&mut self, cx: &mut Cx<'_>, event: &UiEvent) -> Result<(), Error> {
        // More's items are buttons, and Read-Only a toggle.
        let chosen = match event.kind {
            UiEventKind::Click => true,
            UiEventKind::Toggle { .. } => event.view == ViewId::Panel(PanelId::from(MENU)),
            _ => false,
        };
        if !chosen {
            return Ok(());
        }
        if event.view == ViewId::Panel(PanelId::from(MENU)) {
            let _ = cx.close_panel(PanelId::from(MENU));
            let Some(pane) = self.menu.take() else {
                return Ok(());
            };
            return more(cx, pane, &event.key.0);
        }
        let ViewId::PaneHeader(pane) = event.view else {
            return Ok(());
        };
        let Some(tab) = tab_of(cx, pane) else {
            return Ok(());
        };
        match event.key.0.as_str() {
            HEADER if tab.focused != pane => cx.focus_pane(pane),
            SPLIT_RIGHT => act(cx, &tab, pane, SPLIT, &towards("right")),
            SPLIT_DOWN => act(cx, &tab, pane, SPLIT, &towards("down")),
            ZOOM_BUTTON => act(cx, &tab, pane, ZOOM, &Args::new()),
            CLOSE_BUTTON => act(cx, &tab, pane, CLOSE, &Args::new()),
            MORE => {
                self.menu = Some(pane);
                let _ = cx.close_panel(PanelId::from(MENU));
                cx.open_panel(
                    PanelId::from(MENU),
                    PanelOptions {
                        anchor: Anchor::Node {
                            view: event.view.clone(),
                            key: Key::from(MORE),
                        },
                        role: PanelRole::Menu,
                        close_outside: true,
                        close_escape: true,
                        takes_keys: false,
                        close_typing: false,
                    },
                )
            }
            _ => Ok(()),
        }
    }
}

/// Does the command `name` of `args` on `pane` of `tab`, as the keys run it
/// on the pane that has the keyboard, and a card's header's buttons on
/// their card's.
fn act(cx: &mut Cx<'_>, tab: &TabInfo, pane: PaneId, name: &str, args: &Args) -> Result<(), Error> {
    match name {
        SPLIT => {
            let (lie, side) = match direction(args)? {
                Towards::Right => (Lie::Horizontal, Side::Second),
                Towards::Left => (Lie::Horizontal, Side::First),
                Towards::Down => (Lie::Vertical, Side::Second),
                Towards::Up => (Lie::Vertical, Side::First),
            };
            let new = cx.split(pane, lie, side)?;
            cx.focus_pane(new)
        }
        FOCUS => match beside(cx, tab, pane, direction(args)?)? {
            Some(next) => cx.focus_pane(next),
            None => Ok(()),
        },
        // Zoomed, the keyboard stays with the pane that shows, as it
        // does by direction, rather than go to one that the zoom hides.
        FOCUS_NEXT | FOCUS_PREV if tab.zoomed.is_some() => Ok(()),
        FOCUS_NEXT | FOCUS_PREV => {
            let panes = &tab.panes;
            let Some(at) = panes.iter().position(|&shown| shown == pane) else {
                return Ok(());
            };
            let count = panes.len();
            let next = if name == FOCUS_NEXT {
                (at + 1) % count
            } else {
                (at + count - 1) % count
            };
            if panes[next] == pane {
                return Ok(());
            }
            cx.focus_pane(panes[next])
        }
        RESIZE => resize(cx, tab, pane, args),
        ZOOM => {
            let zoomed = if tab.zoomed.is_some() {
                None
            } else {
                Some(pane)
            };
            if zoomed.is_none() && tab.zoomed.is_none() {
                return Ok(());
            }
            // A tab of one pane has nothing to zoom.
            if zoomed.is_some() && tab.panes.len() < 2 {
                return Ok(());
            }
            cx.zoom(tab.id, zoomed)
        }
        EQUALIZE => cx.equalize(tab.id),
        SWAP => match beside(cx, tab, pane, direction(args)?)? {
            Some(other) => cx.swap_panes(pane, other),
            None => Ok(()),
        },
        MOVE_TO_TAB => {
            // A pane alone in its tab is a tab of its own already.
            if tab.panes.len() < 2 {
                return Ok(());
            }
            let index = cx
                .tabs(tab.window)?
                .iter()
                .position(|shown| shown.id == tab.id)
                .map_or(usize::MAX, |at| at + 1);
            cx.pane_to_new_tab(pane, tab.window, index)
        }
        MOVE_TO_WINDOW => {
            let alone = tab.panes.len() < 2 && cx.tabs(tab.window)?.len() < 2;
            if alone {
                return Ok(());
            }
            cx.pane_to_new_window(pane)
        }
        // A pane alone closes with its tab.
        CLOSE if tab.panes.len() < 2 => Ok(()),
        CLOSE => cx.close_pane(pane, true),
        _ => Err(Error::new(
            Code::NotFound,
            format!("splits has no command `{name}`"),
        )),
    }
}

impl Splits {
    /// Takes its section of the config, and gives the host the panes'
    /// look, their fade and the keyboard's following the pointer; tells
    /// the icons of the config that the host has not, once.
    fn configure(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        let config = cx.config()?;
        self.settings = Settings::of(&config);
        let icons = match &config {
            Data::Map(config) => config.get("icons"),
            _ => None,
        };
        let (icons, refused) = Icons::of(icons);
        self.tell_refused(cx, &refused);
        cx.set_program_icons(icons.own().clone())?;
        self.icons = icons;
        cx.set_pane_look(self.settings.look)?;
        cx.set_inactive_dim(self.settings.dim)?;
        cx.set_focus_follows_mouse(self.settings.follows)
    }

    /// The header of `pane`, a split pane, while its tab shows more than
    /// one split pane and none zoomed: of a card, its program's icon, its
    /// title and its folder, and the buttons of its actions on the card
    /// that has the keyboard; of a plain pane, where the config shows the titles, its
    /// title, in its middle, of the text's color in the pane that has the
    /// keyboard, of the secondary text's in the others, over the bar's
    /// background.
    fn header(&self, cx: &mut Cx<'_>, pane: PaneId) -> Option<Node> {
        let plain = self.settings.look == PaneLook::Plain;
        if plain && !self.settings.titles {
            return None;
        }
        let tab = tab_of(cx, pane)?;
        // The tab's floating panes, whose boxes the host draws of headers
        // of its own: none of them takes one, nor counts among the split
        // panes.
        let floating: Vec<PaneId> = cx
            .floating_panes(tab.id)
            .map_or_default(|floating| floating.panes.into_iter().map(|held| held.pane).collect());
        let split = tab
            .panes
            .iter()
            .filter(|held| !floating.contains(held))
            .count();
        if floating.contains(&pane) || split < 2 || tab.zoomed.is_some() {
            return None;
        }
        let focused = tab.focused == pane;
        if plain {
            let title = cx.pane_title(pane).ok().flatten().unwrap_or_default();
            return Some(title_header(&title, focused));
        }
        let label = cx.pane_label(pane).unwrap_or_default();
        let agents = cx.agents().unwrap_or_default();
        let agent = agents.iter().find(|agent| agent.pane == pane);
        let icon = self.icons.of_program(
            label.program.as_deref(),
            agent.map(|agent| agent.name.as_str()),
        );
        Some(card_header(
            &CardTitle::of(&label, icon),
            focused,
            &header_texts(cx),
        ))
    }

    /// Tells the entries of `[plugins.splits] icons` whose icon the host
    /// has not, `refused`, in a notice, unless the last told them; one
    /// that the host did not take, as it came too soon after another, is
    /// told at the next change.
    fn tell_refused(&mut self, cx: &mut Cx<'_>, refused: &[String]) {
        let told = (!refused.is_empty()).then(|| {
            let entries = refused
                .iter()
                .map(|entry| format!("`{entry}`"))
                .collect::<Vec<_>>()
                .join(", ");
            let text = cx
                .message("icons-refused", &[("entries", Data::Text(entries.clone()))])
                .ok()
                .filter(|text| !text.is_empty() && text != "icons-refused")
                .unwrap_or_else(|| {
                    format!(
                        "The icons of {entries} aren't Lokyr's, so their programs keep their own"
                    )
                });
            notice_text(&text)
        });
        if told == self.told {
            return;
        }
        match &told {
            Some(text) => {
                if cx.notify(text, NoticeLevel::Warning, None).is_ok() {
                    self.told = told;
                }
            }
            None => self.told = None,
        }
    }

    /// The More menu of the pane whose card's button opened it: its other
    /// actions, as its context menu's Pane submenu has them, each dimmed
    /// where it would do nothing, the broadcast's leave or join while its
    /// window broadcasts, and Read-Only, ticked while the pane is.
    fn menu_tree(&mut self, cx: &mut Cx<'_>) -> Option<Node> {
        let pane = self.menu?;
        let tab = tab_of(cx, pane)?;
        let several = tab.panes.len() > 1;
        let lone_window = !several && cx.tabs(tab.window).is_ok_and(|tabs| tabs.len() < 2);
        let mut items: Vec<(&str, &str, &str, bool)> = vec![
            (SPLIT_LEFT, "menu-split-left", "Split Left", true),
            (SPLIT_UP, "menu-split-up", "Split Up", true),
            (
                TO_TAB,
                "command-splits-move-to-tab",
                "Move Pane to New Tab",
                several,
            ),
            (
                TO_WINDOW,
                "command-splits-move-to-window",
                "Move Pane to New Window",
                !lone_window && !tab.tmux,
            ),
            (FLOAT, "menu-float", "Float Pane", several),
        ];
        let broadcast = cx.broadcast(tab.window).ok();
        if let Some(broadcast) = broadcast.filter(|shown| shown.to != BroadcastTo::Off) {
            items.push(if broadcast.left_out.contains(&pane) {
                (JOIN, "menu-join-broadcast", "Join Broadcast", true)
            } else {
                (LEAVE, "menu-leave-broadcast", "Leave Broadcast", true)
            });
        }
        let mut nodes = Vec::new();
        for (at, (key, message, english, applies)) in items.into_iter().enumerate() {
            // The splits, the moves out, then where the pane lies.
            if at == 2 || at == 4 {
                nodes.push(Node::separator());
            }
            nodes.push(
                Node::new(NodeKind::Button(Button {
                    label: text(cx, message, english),
                    disabled: !applies,
                    ..Button::default()
                }))
                .key(key),
            );
        }
        nodes.push(
            Node::new(NodeKind::Toggle(Toggle {
                label: text(cx, "menu-read-only", "Read-Only"),
                on: tab.read_only.contains(&pane),
                ..Toggle::default()
            }))
            .key(READ_ONLY),
        );
        Some(Node::container(nodes))
    }

    /// Renders again the headers whose trees changed, so that the host
    /// draws no frame of the same; those of panes gone go.
    fn render_again(&mut self, cx: &mut Cx<'_>) {
        let headers = std::mem::take(&mut self.headers);
        for (pane, last) in headers {
            let view = ViewId::PaneHeader(pane);
            if self.header(cx, pane) != last && cx.request_render(view).is_err() {
                continue;
            }
            self.headers.push((pane, last));
        }
    }
}

/// A pane's header of `title`, of the pane that has the keyboard or not.
#[doc(hidden)]
pub fn title_header(title: &str, focused: bool) -> Node {
    let color = if focused { "text" } else { "text.secondary" };
    Node::container(vec![Node::text(title).style(Style {
        color: Some(Token::from(color)),
        ..Style::default()
    })])
    .layout(Layout {
        align: Align::Center,
        justify: Justify::Center,
        padding: Edges {
            top: 3.0,
            right: 8.0,
            bottom: 3.0,
            left: 8.0,
        },
        grow: 1.0,
        ..Layout::default()
    })
    .style(Style {
        background: Some(Token::from("tabs.bar.bg")),
        clip: true,
        ..Style::default()
    })
}

/// Does More's item `key` on `pane`: a split left or up, a move out to a
/// tab or a window of its own, the app's float, its leave or join of its
/// window's broadcast, or its read-only, with the keyboard, as the app's
/// commands act on the pane that has it.
fn more(cx: &mut Cx<'_>, pane: PaneId, key: &str) -> Result<(), Error> {
    let Some(tab) = tab_of(cx, pane) else {
        return Ok(());
    };
    match key {
        SPLIT_LEFT => act(cx, &tab, pane, SPLIT, &towards("left")),
        SPLIT_UP => act(cx, &tab, pane, SPLIT, &towards("up")),
        TO_TAB => act(cx, &tab, pane, MOVE_TO_TAB, &Args::new()),
        TO_WINDOW => act(cx, &tab, pane, MOVE_TO_WINDOW, &Args::new()),
        FLOAT | LEAVE | JOIN | READ_ONLY => {
            if tab.focused != pane {
                cx.focus_pane(pane)?;
            }
            let command = match key {
                FLOAT => FLOAT_PANE,
                LEAVE => LEAVE_BROADCAST,
                JOIN => JOIN_BROADCAST,
                _ => READ_ONLY_PANE,
            };
            cx.run_command(command, Args::new())
        }
        _ => Ok(()),
    }
}

/// `text` as a notice shows it: each control character, and each that
/// hides the text around it, a space, the spaces of a run one, and cut to
/// the longest notice.
fn notice_text(text: &str) -> String {
    let words = text
        .split(|c: char| {
            c.is_whitespace() || c.is_control() || lokyr_plugin_sdk::text::is_hidden(c)
        })
        .filter(|word| !word.is_empty());
    let mut shown = words.collect::<Vec<_>>().join(" ");
    if shown.chars().count() > LONGEST_NOTICE {
        shown = shown.chars().take(LONGEST_NOTICE - 1).collect();
        shown.push('…');
    }
    shown
}

/// The text of the message `name` of the catalogs, or `english` where they
/// lack it.
fn text(cx: &mut Cx<'_>, name: &str, english: &str) -> String {
    cx.message(name, &[])
        .ok()
        .filter(|text| !text.is_empty() && text != name)
        .unwrap_or_else(|| english.to_owned())
}

/// The texts of a card's header's buttons, their tooltips and VoiceOver's
/// labels, of the catalogs.
fn header_texts(cx: &mut Cx<'_>) -> HeaderTexts {
    HeaderTexts {
        split_right: text(cx, "menu-split-right", "Split Right"),
        split_down: text(cx, "menu-split-down", "Split Down"),
        zoom: text(cx, "command-splits-zoom-toggle", "Zoom Pane"),
        more: text(cx, "header-more", "More"),
        close: text(cx, "command-splits-close", "Close Pane"),
    }
}

/// The texts of a card's header's buttons, their tooltips and VoiceOver's
/// labels.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeaderTexts {
    pub split_right: String,
    pub split_down: String,
    pub zoom: String,
    pub more: String,
    pub close: String,
}

impl Default for HeaderTexts {
    fn default() -> Self {
        Self {
            split_right: "Split Right".to_owned(),
            split_down: "Split Down".to_owned(),
            zoom: "Zoom Pane".to_owned(),
            more: "More".to_owned(),
            close: "Close Pane".to_owned(),
        }
    }
}

/// What a card's header shows of its pane: its program's icon, one of the
/// host's, its title, its program's own or else its program's name, and
/// its folder, shortened.
#[doc(hidden)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardTitle {
    pub icon: String,
    pub title: String,
    pub folder: Option<String>,
}

impl CardTitle {
    /// What a card's header shows of the pane of `label`, its program's
    /// icon `icon`.
    pub fn of(label: &PaneLabel, icon: &str) -> Self {
        // Of what the program told, of no character that hides or moves
        // the text around it, and of a header's room.
        let cleaned = |text: &str| lokyr_plugin_sdk::text::cleaned(text, MOST_SHOWN, false);
        let title = label
            .title
            .as_deref()
            .filter(|title| !title.trim().is_empty())
            .or(label.program.as_deref())
            .map_or_default(cleaned);
        Self {
            icon: icon.to_owned(),
            title,
            folder: label.shown_folder().as_deref().map(cleaned),
        }
    }
}

/// A card's header of `shown`, of the pane that has the keyboard or not, of
/// `texts`: its program's icon, its title bold and its folder after it in
/// the secondary text, left-aligned and cut of an ellipsis, of the text's
/// color in the card that has the keyboard, of the secondary text's in the
/// others; and the buttons of the pane that has the keyboard at its right,
/// Split Right, Split Down, Zoom, More and Close.
#[doc(hidden)]
pub fn card_header(shown: &CardTitle, focused: bool, texts: &HeaderTexts) -> Node {
    let color = if focused { "text" } else { "text.secondary" };
    let shrinks = Layout {
        min_width: Length::Points(0.0),
        ..Layout::default()
    };
    let mut title = vec![Node::icon(shown.icon.as_str()).style(Style {
        color: Some(Token::from(color)),
        ..Style::default()
    })];
    if !shown.title.is_empty() {
        title.push(
            Node::text(shown.title.as_str())
                .layout(shrinks)
                .style(Style {
                    color: Some(Token::from(color)),
                    font_weight: Some(FontWeight::Semibold),
                    ..Style::default()
                }),
        );
    }
    if let Some(folder) = &shown.folder {
        let folder = if shown.title.is_empty() {
            folder.clone()
        } else {
            format!("· {folder}")
        };
        title.push(Node::text(folder).layout(shrinks).style(Style {
            color: Some(Token::from("text.secondary")),
            ..Style::default()
        }));
    }
    let mut children = vec![
        Node::container(title)
            .layout(Layout {
                gap: 6.0,
                align: Align::Center,
                min_width: Length::Points(0.0),
                grow: 1.0,
                ..Layout::default()
            })
            .style(Style {
                clip: true,
                ..Style::default()
            }),
    ];
    if focused {
        children.extend([
            header_button("split-horizontal", SPLIT_RIGHT, &texts.split_right),
            header_button("split-vertical", SPLIT_DOWN, &texts.split_down),
            header_button("screen-full", ZOOM_BUTTON, &texts.zoom),
            header_button("ellipsis", MORE, &texts.more),
            header_button("close", CLOSE_BUTTON, &texts.close),
        ]);
    }
    Node::container(children)
        .key(HEADER)
        .layout(Layout {
            gap: 4.0,
            align: Align::Center,
            height: Length::Points(HEADER_HEIGHT),
            padding: Edges {
                top: 0.0,
                right: 2.0,
                bottom: 0.0,
                left: 8.0,
            },
            grow: 1.0,
            ..Layout::default()
        })
        .style(Style {
            clip: true,
            ..Style::default()
        })
}

/// A card's header's button of the host's icon `icon`, of `key`, its
/// tooltip and VoiceOver's label `label`: a square of no box at rest, of
/// the buttons' hover and press.
fn header_button(icon: &str, key: &str, label: &str) -> Node {
    Node::icon_button(icon)
        .key(key)
        .label(label)
        .tooltip(label)
        .layout(Layout {
            width: Length::Points(BUTTON),
            min_width: Length::Points(BUTTON),
            height: Length::Points(BUTTON),
            justify: Justify::Center,
            align: Align::Center,
            ..Layout::default()
        })
        .style(Style {
            background: Some(Token::from("transparent")),
            color: Some(Token::from("text.secondary")),
            radius: 4.0,
            pointer: Some(PointerShape::Arrow),
            hover: Some(Hover {
                background: Some(Token::from("button.hover.bg")),
                color: Some(Token::from("text")),
                ..Hover::default()
            }),
            pressed: Some(Hover {
                background: Some(Token::from("button.pressed.bg")),
                ..Hover::default()
            }),
            ..Style::default()
        })
}

/// The tab that holds `pane`, of the windows' tabs.
fn tab_of(cx: &mut Cx<'_>, pane: PaneId) -> Option<TabInfo> {
    let windows = cx.windows().ok()?;
    windows.into_iter().find_map(|window| {
        cx.tabs(window.id)
            .ok()?
            .into_iter()
            .find(|tab| tab.panes.contains(&pane))
    })
}

/// The focused window's shown tab and its pane with the keyboard, if a
/// window has the focus.
fn focused(cx: &mut Cx<'_>) -> Result<Option<(TabInfo, PaneId)>, Error> {
    let Some(window) = cx.focused_window() else {
        return Ok(None);
    };
    let tab = cx.tabs(window)?.into_iter().find(|tab| tab.active);
    Ok(tab.map(|tab| {
        let pane = tab.focused;
        (tab, pane)
    }))
}

/// The direction of `args`, as its `direction` names it.
fn direction(args: &Args) -> Result<Towards, Error> {
    match args.get("direction") {
        Some(Value::String(name)) => Towards::of(name).ok_or_else(|| {
            wrong(format!(
                "`{name}` is not a direction: left, right, up or down"
            ))
        }),
        _ => Err(wrong(
            "a direction is needed: left, right, up or down".to_owned(),
        )),
    }
}

/// The arguments of the direction `name`.
fn towards(name: &str) -> Args {
    Args::from([("direction".to_owned(), Value::String(name.to_owned()))])
}

fn wrong(message: String) -> Error {
    Error::new(Code::Failed, message)
}

/// The pane of `tab` beside `pane` towards `towards`, of the layout as it
/// lies: the nearest whose side faces the pane's, of the most room shared
/// along it; none at the tab's edge, or while a pane is zoomed.
fn beside(
    cx: &mut Cx<'_>,
    tab: &TabInfo,
    pane: PaneId,
    towards: Towards,
) -> Result<Option<PaneId>, Error> {
    if tab.zoomed.is_some() {
        return Ok(None);
    }
    let rooms = rects(&cx.layout(tab.id)?);
    Ok(geometry::beside(&rooms, pane, towards))
}

/// Moves the divider of `pane` towards `args`' direction by its `cells`
/// cells: the one on that side of the pane, or the other where the pane is
/// at that edge of its tab, as iTerm2 moves it, of the share of its split's
/// room that the cells take, as the pane's grid gives a cell.
fn resize(cx: &mut Cx<'_>, tab: &TabInfo, pane: PaneId, args: &Args) -> Result<(), Error> {
    let towards = direction(args)?;
    let cells = match args.get("cells") {
        Some(Value::Integer(cells)) => *cells,
        _ => 1,
    };
    if cells <= 0 || tab.zoomed.is_some() {
        return Ok(());
    }
    let layout = cx.layout(tab.id)?;
    let rooms = rects(&layout);
    let Some(room) = rooms
        .iter()
        .find(|(id, _)| *id == pane)
        .map(|&(_, room)| room)
    else {
        return Ok(());
    };
    // The divider on the pane's right, or its bottom, where it has one, as
    // iTerm2 moves it; on its left, or its top, otherwise.
    let across = matches!(towards, Towards::Left | Towards::Right);
    let (near, far) = if across {
        (Edge::Left, Edge::Right)
    } else {
        (Edge::Top, Edge::Bottom)
    };
    let Some((edge, split)) = [far, near]
        .into_iter()
        .find_map(|edge| Some((edge, geometry::split_of(&layout, pane, edge)?)))
    else {
        return Ok(());
    };
    // The split's room in cells, of the pane's grid along it.
    let (columns, rows) = cx.pane_grid(pane)?;
    let (pane_cells, pane_share) = if across {
        (f64::from(columns), room.width)
    } else {
        (f64::from(rows), room.height)
    };
    let split_share = if across { split.width } else { split.height };
    if pane_cells <= 0.0 || pane_share <= 0.0 {
        return Ok(());
    }
    let split_cells = pane_cells * split_share / pane_share;
    let by = (cells as f64 / split_cells).min(1.0);
    let by = match towards {
        Towards::Right | Towards::Down => by,
        Towards::Left | Towards::Up => -by,
    };
    cx.resize_pane(pane, edge, by)
}

#[cfg(test)]
mod tests;
