//! Built-in plugin of the tabs.
//!
//! Its commands open a tab in the focused window, close the focused one,
//! or its pane while it has splits, asking first while a program other
//! than a shell runs there, select the next, the previous or one by its
//! number, move it, rename it, give it a color, and move it out to a
//! window of its own; the system's keymap binds their keys. Its tab bar
//! shows each window's tabs, as its section of the config, `[plugins.tabs]`,
//! lays them out, a click selecting a tab or closing it. Like every
//! built-in plugin, it depends only on the plugin SDK.

#![forbid(unsafe_code)]

mod bar;

use std::collections::{BTreeMap, BTreeSet};

use lokyr_plugin_sdk::command::{
    Args, Capability, Category, Code, Command, Error, Kind, Param, Value,
};
use lokyr_plugin_sdk::event::WorkspaceEvent;
use lokyr_plugin_sdk::host::{
    BarPlace, Color, GroupId, GroupInfo, MenuItem, MenuPlace, ScreenPoint, TabId, TabInfo, WindowId,
};
use lokyr_plugin_sdk::message::{Data, Event, KEYS_CHANGED, WINDOW_FOCUS};
use lokyr_plugin_sdk::plugin::{Cx, Plugin};
use lokyr_plugin_sdk::ui::{Anchor, PanelId, PanelOptions, Role, UiEvent, ViewId};
use lokyr_plugin_sdk::view::{self, Node, UiEventKind};

use crate::bar::Settings;

lokyr_plugin_sdk::export_plugin!(Tabs);

/// Opens a tab in the focused window, after its others, which it shows.
const NEW: &str = "tabs.new";

/// Closes the focused tab, or its focused pane while it has others.
const CLOSE: &str = "tabs.close";

/// Shows the next tab, the first after the last.
const NEXT: &str = "tabs.next";

/// Shows the previous tab, the last before the first.
const PREV: &str = "tabs.prev";

/// Shows the tab used before the one that shows, and, as Control stays held,
/// the one before that, as `control-tab` says; or the next tab, of its
/// `order`.
const SWITCH: &str = "tabs.switch";

/// Shows the tab used longest ago, the other way through the order of use;
/// or the previous tab, of `control-tab`'s `order`.
const SWITCH_BACK: &str = "tabs.switch-back";

/// Shows the tab of its `index`, from 1.
const GOTO: &str = "tabs.goto";

/// Moves the focused tab by its `delta` among its window's tabs.
const MOVE: &str = "tabs.move";

/// Gives the focused tab its `title`, or asks for one without it.
const RENAME: &str = "tabs.rename";

/// Gives the focused tab its `color`, as `#rrggbb`, or its program's back
/// with an empty one.
const SET_COLOR: &str = "tabs.set-color";

/// Moves the focused tab out to a window of its own.
const DETACH: &str = "tabs.detach";

/// Pins the focused tab, at its window's start, narrow, or unpins it.
const TOGGLE_PIN: &str = "tabs.toggle-pin";

/// Gives back the tab closed last, which the host keeps for
/// `reopen-seconds`.
const REOPEN: &str = "tabs.reopen";

/// Makes a group of the focused tab alone, of a system color that the
/// window's groups have not, and asks for its name.
const NEW_GROUP: &str = "tabs.new-group";

/// Puts the focused tab at the end of the group of its `group` id; of none,
/// the nearest group before it, or after it.
const ADD_TO_GROUP: &str = "tabs.add-to-group";

/// Takes the focused tab out of its group.
const REMOVE_FROM_GROUP: &str = "tabs.remove-from-group";

/// Gives the focused tab's group its `title`, or asks for one without it.
const RENAME_GROUP: &str = "tabs.rename-group";

/// Gives the focused tab's group its `color`, as `#rrggbb`, or none with an
/// empty one.
const SET_GROUP_COLOR: &str = "tabs.set-group-color";

/// Folds the focused tab's group, the window showing the tab after it.
const FOLD_GROUP: &str = "tabs.fold-group";

/// Takes the focused tab's group apart.
const UNGROUP: &str = "tabs.ungroup";

/// The plugin's catalogs, of its commands' titles and its question's
/// texts.
/// A tab's context menu, a panel, and its items' keys; and the message of
/// its close of the other tabs.
const MENU: &str = "tab-menu";
const MENU_RENAME: &str = "menu-rename";
const MENU_DETACH: &str = "menu-detach";
const MENU_PIN: &str = "menu-pin";
const MENU_CLOSE: &str = "menu-close";
const MENU_CLOSE_OTHERS: &str = "menu-close-others";
/// The context menu's submenu of the tab's color: its title's message, its
/// items' keys' start, and the item of no color.
const MENU_COLOR: &str = "menu-color";
const MENU_COLOR_NONE: &str = "menu-color-none";
/// The context menu's items of the tab's group: a new one, its leave, and
/// the submenu of the window's other groups, whose items' keys end in
/// their ids.
const MENU_NEW_GROUP: &str = "menu-new-group";
const MENU_REMOVE_GROUP: &str = "menu-remove-group";
const MENU_ADD_GROUP: &str = "menu-add-group";

/// A group's pill's context menu, a panel, and its items' keys: its
/// rename, its colors, its fold and its taking apart.
const GROUP_MENU: &str = "group-menu";
const GROUP_RENAME: &str = "group-menu-rename";
const GROUP_COLOR: &str = "group-menu-color";
const GROUP_COLOR_NONE: &str = "group-menu-color-none";
const GROUP_FOLD: &str = "group-menu-fold";
const GROUP_UNGROUP: &str = "group-menu-ungroup";
/// The message of the group menu's item that unfolds a folded group.
const MENU_UNFOLD: &str = "menu-unfold-group";

/// A color of a tab's context menu: its name, of its item's key and its
/// message, its English title, the dot before it, as a menu of the system's
/// shows no swatch, and its red, green and blue.
type MenuColor = (&'static str, &'static str, &'static str, (u8, u8, u8));

/// The colors of a tab's context menu, macOS's system colors.
const COLORS: [MenuColor; 7] = [
    ("red", "Red", "🔴", (0xFF, 0x3B, 0x30)),
    ("orange", "Orange", "🟠", (0xFF, 0x95, 0x00)),
    ("yellow", "Yellow", "🟡", (0xFF, 0xCC, 0x00)),
    ("green", "Green", "🟢", (0x34, 0xC7, 0x59)),
    ("blue", "Blue", "🔵", (0x00, 0x7A, 0xFF)),
    ("purple", "Purple", "🟣", (0xAF, 0x52, 0xDE)),
    ("gray", "Gray", "⚫", (0x8E, 0x8E, 0x93)),
];
const CLOSE_OTHERS: &str = "bar-close-others";

/// The context menu's item that unpins a pinned tab.
const MENU_UNPIN: &str = "menu-unpin";

/// The messages of the bar's own texts: the button of a new tab's, a
/// tab's close button's, and the title of a tab of none, of its number.
const NEW_TAB: &str = "bar-new-tab";
const CLOSE_TAB: &str = "bar-close-tab";
const UNTITLED: &str = "bar-untitled";
const PINNED: &str = "bar-pinned";
const GROUP: &str = "bar-group";

/// The messages of what accessibility calls a tab's marks.
const MARKS: [&str; 10] = [
    "bar-mark-activity",
    "bar-mark-bell",
    "bar-mark-running",
    "bar-mark-secure",
    "bar-mark-working",
    "bar-mark-waiting",
    "bar-mark-done",
    "bar-mark-error",
    "bar-mark-broadcast",
    "bar-mark-read-only",
];

static CATALOGS: [(&str, &str); 2] = [
    ("en", include_str!("../locales/en/tabs.ftl")),
    ("it", include_str!("../locales/it/tabs.ftl")),
];

/// A command: its name, its English title, and its parameter, if it has
/// one: its name, its kind, and its default.
type Spec = (
    &'static str,
    &'static str,
    Option<(&'static str, Kind, Option<Value>)>,
);

/// The commands, in the order of the menus.
fn commands() -> [Spec; 20] {
    let empty = || Some(Value::String(String::new()));
    [
        (NEW, "New Tab", None),
        (CLOSE, "Close Tab", None),
        (NEXT, "Select Next Tab", None),
        (PREV, "Select Previous Tab", None),
        (SWITCH, "Switch Tab", None),
        (SWITCH_BACK, "Switch Tab Back", None),
        (GOTO, "Select Tab", Some(("index", Kind::Integer, None))),
        (MOVE, "Move Tab", Some(("delta", Kind::Integer, None))),
        (
            RENAME,
            "Rename Tab…",
            Some(("title", Kind::String, empty())),
        ),
        (
            SET_COLOR,
            "Set Tab Color",
            Some(("color", Kind::String, None)),
        ),
        (DETACH, "Move Tab to New Window", None),
        (TOGGLE_PIN, "Pin Tab", None),
        (REOPEN, "Reopen Closed Tab", None),
        (NEW_GROUP, "New Group with Tab", None),
        (
            ADD_TO_GROUP,
            "Add Tab to Group",
            Some(("group", Kind::Integer, Some(Value::Integer(0)))),
        ),
        (REMOVE_FROM_GROUP, "Remove Tab from Group", None),
        (
            RENAME_GROUP,
            "Rename Group…",
            Some(("title", Kind::String, empty())),
        ),
        (
            SET_GROUP_COLOR,
            "Set Group Color",
            Some(("color", Kind::String, None)),
        ),
        (FOLD_GROUP, "Fold Group", None),
        (UNGROUP, "Ungroup", None),
    ]
}

/// The capabilities that the command `name` takes of a plugin that runs
/// it, of what it does: a tab's title and color, its look; the others open,
/// close, move, select, pin or group the tabs, the workspace's writes.
fn capabilities(name: &str) -> Vec<Capability> {
    match name {
        RENAME | SET_COLOR => vec![Capability::PaneView],
        _ => vec![Capability::WorkspaceWrite],
    }
}

/// The most tabs whose keys a tab bar shows, from the first.
const NUMBERED: usize = 9;

/// The tab bar of `tabs`, each of the keys that select it of `keys`, and of
/// the keys that bring its window forward, `window`, as the section of the
/// config `config` lays it out, and its place: as a window shows it, for
/// the golden images of its looks.
#[doc(hidden)]
pub fn tab_bar(
    tabs: &[TabInfo],
    groups: &[GroupInfo],
    keys: &[Option<String>],
    window: Option<&str>,
    config: &Data,
) -> (Option<Node>, BarPlace) {
    let settings = Settings::of(config);
    let place = if bar::titled(tabs.len(), &settings) {
        BarPlace::Title
    } else {
        settings.place(None)
    };
    let window = bar::WindowOf {
        keys: window,
        ..bar::WindowOf::default()
    };
    (
        bar::bar_with(
            tabs,
            groups,
            keys,
            window,
            (&settings, &bar::BarTexts::default()),
        ),
        place,
    )
}

/// The plugin of the tabs: the tabs whose titles it asked the user for, by
/// their questions; its bar's config, the width that the user's drag left
/// its column, and the config's width that the drag took the place of; and
/// the views that it rendered, each of its last tree, which it renders
/// again as their trees change.
#[derive(Debug, Default)]
pub struct Tabs {
    renaming: BTreeMap<u64, (TabId, String)>,
    /// The groups whose names it asked the user for, by their questions,
    /// and the name that it asked with.
    naming: BTreeMap<u64, (GroupId, String)>,
    /// The group whose pill's context menu is open, of its window.
    group_menu: Option<(WindowId, GroupId)>,
    /// The tab whose context menu is open, of its window.
    menu: Option<(WindowId, TabId)>,
    settings: Settings,
    width: Option<f32>,
    dragged_over: Option<f32>,
    views: Vec<(ViewId, Option<Node>)>,
    /// The windows whose bar shows their single tab's title in their
    /// titlebar.
    titled: BTreeSet<WindowId>,
    /// The windows that lost the focus, whose single tab's title dims, as
    /// the system's title of an inactive window does.
    inactive: BTreeSet<WindowId>,
}

/// The keys of the plugin's state: the column's width of the user's last
/// drag, and the config's width that it took the place of.
const DRAGGED: &str = "column-width";
const DRAGGED_OVER: &str = "config-width";

impl Plugin for Tabs {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        // The column's width of the user's last drag, as its state keeps it,
        // and the config's width that it took the place of.
        if let Ok(Data::Map(state)) = cx.state() {
            let width = |key: &str| match state.get(key) {
                Some(Data::Number(width)) => Some(*width as f32),
                Some(Data::Integer(width)) => Some(*width as f32),
                _ => None,
            };
            self.width = width(DRAGGED);
            self.dragged_over = width(DRAGGED_OVER);
        }
        self.configure(cx)?;
        let mut names: Vec<&str> = WorkspaceEvent::NAMES.to_vec();
        names.push(KEYS_CHANGED);
        names.push(WINDOW_FOCUS);
        cx.subscribe(&names)?;
        for (name, title, param) in commands() {
            cx.register_command(Command {
                name: name.to_owned(),
                title: title.to_owned(),
                category: Category::Tabs,
                capabilities: capabilities(name),
                params: param
                    .into_iter()
                    .map(|(name, kind, default)| Param {
                        name: name.to_owned(),
                        kind,
                        default,
                    })
                    .collect(),
                when: None,
            })?;
        }
        // The pane's context menu renames its tab.
        cx.add_menu_item(MenuItem {
            place: MenuPlace::PaneContext,
            command: RENAME.to_owned(),
            args: Args::new(),
            title: None,
            submenu: None,
            ticked: false,
        })?;
        Ok(())
    }

    fn catalogs(&self) -> lokyr_plugin_sdk::plugin::Catalogs {
        lokyr_plugin_sdk::plugin::built_in(&CATALOGS)
    }

    fn config_schema(&self) -> Option<std::borrow::Cow<'static, str>> {
        Some(include_str!("../tabs.schema.json").into())
    }

    /// A window's tab bar, of its tabs, each of the keys that select it;
    /// and a tab's context menu.
    fn render(&mut self, cx: &mut Cx<'_>, view: &ViewId) -> Option<Node> {
        if *view == ViewId::Panel(PanelId::from(MENU)) {
            return Some(self.menu_tree(cx));
        }
        if *view == ViewId::Panel(PanelId::from(GROUP_MENU)) {
            return Some(self.group_menu_tree(cx));
        }
        let node = self.tree(cx, view);
        if let ViewId::TabBar(window) = view {
            self.place_window(cx, *window);
        }
        match self.views.iter_mut().find(|(known, _)| known == view) {
            Some((_, last)) => last.clone_from(&node),
            None => self.views.push((view.clone(), node.clone())),
        }
        node
    }

    /// A click on a tab selects it; on its close button, closes it, asking
    /// first while a program other than a shell runs there; on the button
    /// of a new tab, opens one.
    /// A click selects a tab, closes it on its close button, and opens one
    /// on the button of a new tab; a middle click closes a tab, a double
    /// click renames it, and the context's button opens its menu, whose
    /// items act on it; a tab dropped goes to the bar, into the pane or to
    /// the place where it fell.
    fn on_ui_event(&mut self, cx: &mut Cx<'_>, event: &UiEvent) -> Result<(), Error> {
        let key = event.key.0.as_str();
        // A context menu's item chosen, of its click or a color's toggle;
        // the pointer's moves over the platform's menu tell hovers, which
        // choose nothing.
        if event.view == ViewId::Panel(PanelId::from(MENU)) {
            if !matches!(event.kind, UiEventKind::Click | UiEventKind::Toggle { .. }) {
                return Ok(());
            }
            return self.chosen(cx, key);
        }
        if event.view == ViewId::Panel(PanelId::from(GROUP_MENU)) {
            if !matches!(event.kind, UiEventKind::Click | UiEventKind::Toggle { .. }) {
                return Ok(());
            }
            return self.group_chosen(cx, key);
        }
        let ViewId::TabBar(window) = &event.view else {
            return Ok(());
        };
        let window = *window;
        let id = |prefix: &str| key.strip_prefix(prefix)?.parse::<u64>().ok();
        let tab = id("tab-").map(TabId);
        match (&event.kind, tab) {
            (UiEventKind::Click, _) if key == bar::NEW_KEY => {
                let (tab, _) = cx.new_tab(window, None)?;
                cx.activate_tab(tab)
            }
            (UiEventKind::Click, _) if let Some(id) = id("close-") => {
                cx.close_tab_kept(TabId(id), true, self.settings.reopen_seconds)
            }
            (UiEventKind::Click, _) if let Some(id) = id("group-") => {
                let groups = cx.groups(window)?;
                match groups.iter().find(|group| group.id == GroupId(id)) {
                    Some(group) => cx.fold_group(group.id, !group.folded),
                    None => Ok(()),
                }
            }
            (UiEventKind::Click, Some(tab)) => cx.activate_tab(tab),
            (UiEventKind::MiddleClick, Some(tab)) => {
                cx.close_tab_kept(tab, true, self.settings.reopen_seconds)
            }
            // A tab dragged to another place in its bar, which the bar's
            // next render shows, into a group or out of one as it falls;
            // a group's pill dragged moves nothing.
            (UiEventKind::Reorder { index }, Some(tab)) => {
                let tabs = cx.tabs(window)?;
                let groups = cx.groups(window)?;
                let (at, group) = bar::drop_place(&tabs, &groups, tab, *index);
                let shown = tabs.iter().find(|shown| shown.id == tab);
                let pinned = shown.is_some_and(|shown| shown.pinned);
                let group = group.filter(|_| !pinned);
                let was = shown.and_then(|shown| shown.group);
                if was != group {
                    if was.is_some() {
                        cx.remove_from_group(tab)?;
                    }
                    if let Some(group) = group {
                        cx.add_to_group(tab, group)?;
                    }
                }
                cx.move_tab(tab, window, at)
            }
            // A tab dragged out of its bar, into another window's, which
            // shows it, into a group there as it falls, or out of every
            // window, into one of its own under the pointer, its window
            // moving there of a tab alone.
            (UiEventKind::DropOnBar { window, index }, Some(tab)) => {
                let tabs = cx.tabs(*window)?;
                let groups = cx.groups(*window)?;
                let (at, group) = bar::drop_place(&tabs, &groups, tab, *index);
                // A pinned tab, of the window that it comes from, joins no
                // group.
                let mut pinned = false;
                for shown in cx.windows()? {
                    if let Some(found) = cx.tabs(shown.id)?.into_iter().find(|info| info.id == tab)
                    {
                        pinned = found.pinned;
                        break;
                    }
                }
                let group = group.filter(|_| !pinned);
                cx.move_tab(tab, *window, at)?;
                if let Some(group) = group {
                    cx.add_to_group(tab, group)?;
                    cx.move_tab(tab, *window, at)?;
                }
                cx.activate_tab(tab)
            }
            // Into a pane of another tab, beside it, at its edge.
            (UiEventKind::DropOnPane { pane, edge }, Some(tab)) => {
                cx.tab_into_pane(tab, *pane, *edge)
            }
            (UiEventKind::DropOutside { x, y }, Some(tab)) => {
                cx.tab_to_new_window_at(tab, ScreenPoint { x: *x, y: *y })
            }
            (UiEventKind::DoubleClick, Some(tab)) => {
                match cx.tabs(window)?.into_iter().find(|shown| shown.id == tab) {
                    Some(shown) => self.rename(cx, window, &shown, &Args::new()),
                    None => Ok(()),
                }
            }
            (UiEventKind::ContextMenu, _) if let Some(id) = id("group-") => {
                self.group_menu = Some((window, GroupId(id)));
                let _ = cx.close_panel(GROUP_MENU);
                cx.open_panel(
                    GROUP_MENU,
                    PanelOptions {
                        anchor: Anchor::Pointer(window),
                        role: Role::Menu,
                        close_outside: true,
                        close_escape: true,
                        takes_keys: false,
                        close_typing: false,
                    },
                )
            }
            (UiEventKind::ContextMenu, Some(tab)) => {
                self.menu = Some((window, tab));
                // A menu of another tab's, open still, gives way.
                let _ = cx.close_panel(MENU);
                cx.open_panel(
                    MENU,
                    PanelOptions {
                        anchor: Anchor::Pointer(window),
                        role: Role::Menu,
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

    fn on_command(&mut self, cx: &mut Cx<'_>, name: &str, args: Args) -> Result<(), Error> {
        // Without a focused window, there is nothing to do.
        let Some(window) = cx.focused_window() else {
            return Ok(());
        };
        if name == NEW {
            let (tab, _) = cx.new_tab(window, None)?;
            return cx.activate_tab(tab);
        }
        let tabs = cx.tabs(window)?;
        let Some(at) = tabs.iter().position(|tab| tab.active) else {
            return Ok(());
        };
        let tab = &tabs[at];
        // The tab's panes, its floating ones hidden too, which a tab's read
        // lists while they show alone: the pane closes while it has others.
        let several = tab.panes.len() > 1
            || cx
                .floating_panes(tab.id)
                .is_ok_and(|floating| !floating.panes.is_empty());
        match name {
            CLOSE if several => cx.close_pane(tab.focused, true),
            // A pinned tab stays, as its key closes no pinned tab.
            CLOSE if tab.pinned => Ok(()),
            CLOSE => cx.close_tab_kept(tab.id, true, self.settings.reopen_seconds),
            REOPEN => cx.reopen_tab(window),
            TOGGLE_PIN => cx.set_tab_pinned(tab.id, !tab.pinned),
            NEXT => cx.activate_tab(tabs[(at + 1) % tabs.len()].id),
            PREV => cx.activate_tab(tabs[(at + tabs.len() - 1) % tabs.len()].id),
            // Through the order of use, which holds while Control is held,
            // from the tab that shows; or through the tabs' own.
            SWITCH | SWITCH_BACK => {
                let back = name == SWITCH_BACK;
                let order = if self.settings.control_tab_recent {
                    cx.recent_tabs(window)?
                } else {
                    tabs.clone()
                };
                let Some(at) = order.iter().position(|shown| shown.id == tab.id) else {
                    return Ok(());
                };
                let step = if back { order.len() - 1 } else { 1 };
                cx.activate_tab(order[(at + step) % order.len()].id)
            }
            GOTO => {
                let index = integer(&args, "index");
                match index
                    .checked_sub(1)
                    .and_then(|index| usize::try_from(index).ok())
                    .and_then(|index| tabs.get(index))
                {
                    Some(shown) => cx.activate_tab(shown.id),
                    None => Ok(()),
                }
            }
            MOVE => self.move_by(cx, window, &tabs, at, integer(&args, "delta")),
            RENAME => self.rename(cx, window, tab, &args),
            SET_COLOR => {
                let text = match args.get("color") {
                    Some(Value::String(text)) => text.trim(),
                    _ => "",
                };
                let color = if text.is_empty() {
                    None
                } else {
                    Some(color(text).ok_or_else(|| {
                        Error::new(
                            Code::Failed,
                            format!("`{text}` is not a color, as `#ff8800`"),
                        )
                    })?)
                };
                cx.set_tab_color(tab.id, color)
            }
            DETACH if tabs.len() > 1 => cx.tab_to_new_window(tab.id),
            DETACH => Ok(()),
            NEW_GROUP if !tab.pinned => self.new_group(cx, window, tab.id),
            ADD_TO_GROUP if !tab.pinned => {
                let asked = integer(&args, "group");
                let group = match u64::try_from(asked).ok().filter(|&id| id > 0) {
                    Some(id) => Some(GroupId(id)),
                    // The nearest group before it, or after it.
                    None => tabs[..at]
                        .iter()
                        .rev()
                        .chain(&tabs[at + 1..])
                        .find_map(|other| other.group.filter(|&id| Some(id) != tab.group)),
                };
                match group {
                    Some(group) => cx.add_to_group(tab.id, group),
                    None => Ok(()),
                }
            }
            NEW_GROUP | ADD_TO_GROUP => Ok(()),
            REMOVE_FROM_GROUP | RENAME_GROUP | SET_GROUP_COLOR | FOLD_GROUP | UNGROUP => {
                let Some(group) = tab.group else {
                    return Ok(());
                };
                match name {
                    REMOVE_FROM_GROUP => cx.remove_from_group(tab.id),
                    RENAME_GROUP => self.rename_group(cx, window, group, &args),
                    SET_GROUP_COLOR => {
                        let text = match args.get("color") {
                            Some(Value::String(text)) => text.trim(),
                            _ => "",
                        };
                        let color = if text.is_empty() {
                            None
                        } else {
                            Some(color(text).ok_or_else(|| {
                                Error::new(
                                    Code::Failed,
                                    format!("`{text}` is not a color, as `#ff8800`"),
                                )
                            })?)
                        };
                        cx.set_group_color(group, color)
                    }
                    FOLD_GROUP => cx.fold_group(group, true),
                    _ => cx.ungroup(group),
                }
            }
            _ => Err(Error::new(
                Code::NotFound,
                format!("tabs has no command `{name}`"),
            )),
        }
    }

    /// The user's title of a tab that it asked for, which the tab takes;
    /// an empty one gives it its program's back, and none leaves it as it
    /// was.
    fn on_event(&mut self, cx: &mut Cx<'_>, events: &[Event]) -> Result<(), Error> {
        let mut again = false;
        let mut shown = Vec::new();
        for event in events {
            match event {
                // A group's name, which it asked for, empty for none; none
                // leaves it as it was.
                Event::Answered { id, text } if self.naming.contains_key(id) => {
                    let (Some((group, asked)), Some(text)) = (self.naming.remove(id), text) else {
                        continue;
                    };
                    let name = text.trim();
                    if name != asked.trim() {
                        // A group that went meanwhile takes nothing.
                        let _ = cx.rename_group(group, name);
                    }
                }
                Event::Answered { id, text } => {
                    let (Some((tab, asked)), Some(text)) = (self.renaming.remove(id), text) else {
                        continue;
                    };
                    let title = text.trim();
                    // The text that it asked with, unchanged, leaves the
                    // tab as it was, its folder and program its own.
                    if title == asked.trim() {
                        continue;
                    }
                    // A tab that closed meanwhile takes nothing.
                    let _ = cx.set_tab_title(tab, (!title.is_empty()).then_some(title));
                }
                Event::ConfigChanged => {
                    self.configure(cx)?;
                    again = true;
                }
                // The user's drag of the column's edge, which the state
                // keeps for the next start, with the config's width that it
                // takes the place of.
                Event::TabBarResized { width } => {
                    self.width = Some(*width);
                    self.dragged_over = Some(self.settings.column_width);
                    let state = Data::Map(BTreeMap::from([
                        (DRAGGED.to_owned(), Data::Number(f64::from(*width))),
                        (
                            DRAGGED_OVER.to_owned(),
                            Data::Number(f64::from(self.settings.column_width)),
                        ),
                    ]));
                    // Without a state directory, the width stays for this run.
                    let _ = cx.set_state(state);
                }
                // A tab shown, which its bar scrolls to, as its render
                // has it.
                Event::Workspace(WorkspaceEvent::TabActivated { tab, window }) => {
                    shown.push((*window, *tab));
                    again = true;
                }
                // A closed window's view goes.
                Event::Workspace(WorkspaceEvent::WindowClosed { window }) => {
                    let closed = ViewId::TabBar(*window);
                    self.views.retain(|(view, _)| *view != closed);
                    self.titled.remove(window);
                    self.inactive.remove(window);
                }
                // A window's focus, which its single tab's title shows.
                Event::WindowFocus { window, focused } => {
                    let changed = if *focused {
                        self.inactive.remove(window)
                    } else {
                        self.inactive.insert(*window)
                    };
                    again |= changed && self.titled.contains(window);
                }
                Event::Workspace(_) | Event::KeysChanged => again = true,
                _ => {}
            }
        }
        if again {
            self.render_again(cx);
        }
        for (window, tab) in shown {
            // A bar of no view, as of a single tab, has nothing to show.
            let _ = cx.reveal(ViewId::TabBar(window), bar::tab_key(tab.0).as_str());
        }
        Ok(())
    }
}

impl Tabs {
    /// Takes its section of the config, and puts its bar at its place: the
    /// user's drag's width stands while the config's is the one that the
    /// drag took the place of, at a start too, as the file may change while
    /// Lokyr is closed; a new one takes the drag's place, which the state
    /// forgets.
    fn configure(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        let settings = Settings::of(&cx.config()?);
        if self.width.is_some() {
            // A state of a drag, from before its config's width was kept,
            // was of the config of now.
            let over = *self.dragged_over.get_or_insert(settings.column_width);
            if over != settings.column_width {
                self.width = None;
                self.dragged_over = None;
                // Without a state directory, nothing was kept.
                let _ = cx.set_state(Data::Map(BTreeMap::new()));
            }
        }
        self.settings = settings;
        cx.set_tab_bar_place(self.settings.place(self.width))
    }

    /// The tree of `view`, a window's tab bar: its tabs, each of the keys
    /// that select it; none of another view, or of a window that closed.
    fn tree(&self, cx: &mut Cx<'_>, view: &ViewId) -> Option<Node> {
        let ViewId::TabBar(window) = view else {
            return None;
        };
        let mut tabs = cx.tabs(*window).ok()?;
        let groups = cx.groups(*window).unwrap_or_default();
        let shown = cx
            .windows()
            .ok()?
            .into_iter()
            .find(|shown| shown.id == *window);
        // The keys that bring the window forward, which a bar in the
        // titlebar shows after its buttons.
        let shortcut = shown.as_ref().and_then(|shown| shown.keys.clone());
        // A single tab's title shows the window's bell in the system
        // title's place, as the app marks that title; of a bar, each tab
        // shows its own bell, the shown one's too while the window has not
        // the focus.
        if bar::titled(tabs.len(), &self.settings)
            && let Some(tab) = tabs.iter_mut().find(|tab| tab.active)
        {
            tab.bell = shown.as_ref().is_some_and(|shown| shown.bell);
        }
        let keys: Vec<Option<String>> = (1..=NUMBERED)
            .take(tabs.len())
            .map(|index| {
                let args = Args::from([("index".to_owned(), Value::Integer(index as i64))]);
                cx.keys_of(GOTO, args).ok().flatten()
            })
            .collect();
        // Its own texts, of its catalogs in the language shown, English's
        // where a host gives none.
        let message = |cx: &mut Cx<'_>, id: &str, args: &[(&str, Data)]| {
            cx.message(id, args).ok().filter(|text| text != id)
        };
        let english = bar::BarTexts::default();
        let marked = |cx: &mut Cx<'_>, at: usize, english: String| {
            message(cx, MARKS[at], &[]).unwrap_or(english)
        };
        let marks = english.marks.clone();
        let marks = bar::MarkTexts {
            activity: marked(cx, 0, marks.activity),
            bell: marked(cx, 1, marks.bell),
            running: marked(cx, 2, marks.running),
            secure: marked(cx, 3, marks.secure),
            working: marked(cx, 4, marks.working),
            waiting: marked(cx, 5, marks.waiting),
            done: marked(cx, 6, marks.done),
            error: marked(cx, 7, marks.error),
            broadcast: marked(cx, 8, marks.broadcast),
            read_only: marked(cx, 9, marks.read_only),
        };
        let texts = bar::BarTexts {
            marks,
            new_tab: message(cx, NEW_TAB, &[]).unwrap_or(english.new_tab),
            close_tab: message(cx, CLOSE_TAB, &[]).unwrap_or(english.close_tab),
            pinned: message(cx, PINNED, &[]).unwrap_or(english.pinned),
            group: message(cx, GROUP, &[]).unwrap_or(english.group),
            untitled: (1..)
                .zip(&tabs)
                .filter(|(_, tab)| tab.title.is_empty())
                .filter_map(|(number, _)| {
                    let index = Data::Integer(i64::try_from(number).unwrap_or(i64::MAX));
                    Some((number, message(cx, UNTITLED, &[("index", index)])?))
                })
                .collect(),
        };
        let window_of = bar::WindowOf {
            keys: shortcut.as_deref(),
            title: shown.as_ref().map(|shown| shown.title.as_str()),
            inactive: self.inactive.contains(window),
        };
        bar::bar_with(&tabs, &groups, &keys, window_of, (&self.settings, &texts))
    }

    /// The context menu of a tab: its rename, its color, its move to a
    /// window of its own, its close and the others', of their titles in the
    /// language shown.
    fn menu_tree(&self, cx: &mut Cx<'_>) -> Node {
        // The color of the tab that the menu opened over, which its item
        // ticks.
        let current = self.menu.and_then(|(window, tab)| {
            cx.tabs(window)
                .ok()?
                .into_iter()
                .find(|shown| shown.id == tab)
        });
        let pinned = current.as_ref().is_some_and(|shown| shown.pinned);
        // A tab of tmux's windows stays in tmux's window.
        let of_tmux = current.as_ref().is_some_and(|shown| shown.tmux);
        let own_group = current.as_ref().and_then(|shown| shown.group);
        let groups = self
            .menu
            .and_then(|(window, _)| cx.groups(window).ok())
            .unwrap_or_default();
        let current = current.and_then(|shown| shown.color);
        let mut title = |id: &str, english: &str| {
            cx.message(id, &[])
                .ok()
                .filter(|text| text != id)
                .unwrap_or_else(|| english.to_owned())
        };
        let ticked = |label: String, on: bool, key: &str| {
            Node::new(view::Kind::Toggle(view::Toggle {
                label,
                on,
                ..view::Toggle::default()
            }))
            .key(key)
        };
        let mut colors = vec![Node::text(title(MENU_COLOR, "Color"))];
        for (name, english, dot, (red, green, blue)) in COLORS {
            let key = format!("{MENU_COLOR}-{name}");
            let label = format!("{dot} {}", title(&key, english));
            let on = current == Some(Color::Rgb(red, green, blue));
            colors.push(ticked(label, on, &key));
        }
        colors.push(Node::separator());
        let none = title(MENU_COLOR_NONE, "No Color");
        colors.push(ticked(none, current.is_none(), MENU_COLOR_NONE));
        let pin = if pinned {
            title(MENU_UNPIN, "Unpin Tab")
        } else {
            title("command-tabs-toggle-pin", "Pin Tab")
        };
        // Its group's items, of no pinned tab: a new group or its leave,
        // and the window's other groups to go to.
        let mut grouping = Vec::new();
        if !pinned {
            grouping.push(Node::separator());
            match own_group {
                Some(_) => grouping.push(
                    Node::button(title(
                        "command-tabs-remove-from-group",
                        "Remove Tab from Group",
                    ))
                    .key(MENU_REMOVE_GROUP),
                ),
                None => grouping.push(
                    Node::button(title("command-tabs-new-group", "New Group with Tab"))
                        .key(MENU_NEW_GROUP),
                ),
            }
            let unnamed = title(GROUP, "Group");
            let others: Vec<Node> = groups
                .iter()
                .filter(|group| Some(group.id) != own_group)
                .map(|group| {
                    let name = if group.name.is_empty() {
                        unnamed.clone()
                    } else {
                        group.name.clone()
                    };
                    Node::button(name).key(format!("{MENU_ADD_GROUP}-{}", group.id.0).as_str())
                })
                .collect();
            if !others.is_empty() {
                let mut submenu = vec![Node::text(title(MENU_ADD_GROUP, "Add to Group"))];
                submenu.extend(others);
                grouping.push(Node::container(submenu));
            }
        }
        let mut items = vec![
            Node::button(pin).key(MENU_PIN),
            Node::button(title("command-tabs-rename", "Rename Tab…")).key(MENU_RENAME),
            Node::container(colors),
            Node::new(view::Kind::Button(view::Button {
                label: title("command-tabs-detach", "Move Tab to New Window"),
                disabled: of_tmux,
                ..view::Button::default()
            }))
            .key(MENU_DETACH),
        ];
        items.extend(grouping);
        items.extend([
            Node::separator(),
            Node::button(title("command-tabs-close", "Close Tab")).key(MENU_CLOSE),
            Node::button(title(CLOSE_OTHERS, "Close Other Tabs")).key(MENU_CLOSE_OTHERS),
        ]);
        Node::container(items)
    }

    /// The context menu of a group's pill: its rename, its color, its fold
    /// and its taking apart, of their titles in the language shown.
    fn group_menu_tree(&self, cx: &mut Cx<'_>) -> Node {
        let group = self.group_menu.and_then(|(window, group)| {
            cx.groups(window)
                .ok()?
                .into_iter()
                .find(|shown| shown.id == group)
        });
        let folded = group.as_ref().is_some_and(|shown| shown.folded);
        let current = group.and_then(|shown| shown.color);
        let mut title = |id: &str, english: &str| {
            cx.message(id, &[])
                .ok()
                .filter(|text| text != id)
                .unwrap_or_else(|| english.to_owned())
        };
        let ticked = |label: String, on: bool, key: &str| {
            Node::new(view::Kind::Toggle(view::Toggle {
                label,
                on,
                ..view::Toggle::default()
            }))
            .key(key)
        };
        let mut colors = vec![Node::text(title(MENU_COLOR, "Color"))];
        for (name, english, dot, (red, green, blue)) in COLORS {
            let label = format!("{dot} {}", title(&format!("{MENU_COLOR}-{name}"), english));
            let on = current == Some(Color::Rgb(red, green, blue));
            colors.push(ticked(label, on, &format!("{GROUP_COLOR}-{name}")));
        }
        colors.push(Node::separator());
        let none = title(MENU_COLOR_NONE, "No Color");
        colors.push(ticked(none, current.is_none(), GROUP_COLOR_NONE));
        let fold = if folded {
            title(MENU_UNFOLD, "Unfold Group")
        } else {
            title("command-tabs-fold-group", "Fold Group")
        };
        Node::container(vec![
            Node::button(title("command-tabs-rename-group", "Rename Group…")).key(GROUP_RENAME),
            Node::container(colors),
            Node::button(fold).key(GROUP_FOLD),
            Node::separator(),
            Node::button(title("command-tabs-ungroup", "Ungroup")).key(GROUP_UNGROUP),
        ])
    }

    /// The item `key` of a group's pill's context menu, chosen: of the
    /// group that the menu opened over, if it is there still.
    fn group_chosen(&mut self, cx: &mut Cx<'_>, key: &str) -> Result<(), Error> {
        let Some((window, group)) = self.group_menu.take() else {
            return Ok(());
        };
        let _ = cx.close_panel(GROUP_MENU);
        let Some(shown) = cx
            .groups(window)?
            .into_iter()
            .find(|shown| shown.id == group)
        else {
            return Ok(());
        };
        match key {
            GROUP_RENAME => self.rename_group(cx, window, group, &Args::new()),
            GROUP_FOLD => cx.fold_group(group, !shown.folded),
            GROUP_UNGROUP => cx.ungroup(group),
            GROUP_COLOR_NONE => cx.set_group_color(group, None),
            _ => match COLORS.iter().find(|(name, ..)| {
                key.strip_prefix(GROUP_COLOR)
                    .and_then(|rest| rest.strip_prefix('-'))
                    == Some(name)
            }) {
                Some(&(.., (red, green, blue))) => {
                    cx.set_group_color(group, Some(Color::Rgb(red, green, blue)))
                }
                None => Ok(()),
            },
        }
    }

    /// Makes a group of `tab` alone, in `window`, of the first of the
    /// system's colors that none of the window's groups has, and asks for
    /// its name, unless another question waits.
    fn new_group(&mut self, cx: &mut Cx<'_>, window: WindowId, tab: TabId) -> Result<(), Error> {
        let taken: Vec<Option<Color>> = cx
            .groups(window)?
            .into_iter()
            .map(|group| group.color)
            .collect();
        let free = COLORS
            .iter()
            .map(|&(.., (red, green, blue))| Color::Rgb(red, green, blue))
            .find(|color| !taken.contains(&Some(*color)))
            .unwrap_or(Color::Rgb(COLORS[0].3.0, COLORS[0].3.1, COLORS[0].3.2));
        let group = cx.new_group(&[tab], "", Some(free))?;
        self.ask_group_name(cx, window, group, "");
        Ok(())
    }

    /// Gives `group` the `title` of `args`, or asks for one without it.
    fn rename_group(
        &mut self,
        cx: &mut Cx<'_>,
        window: WindowId,
        group: GroupId,
        args: &Args,
    ) -> Result<(), Error> {
        let title = match args.get("title") {
            Some(Value::String(title)) => title.trim(),
            _ => "",
        };
        if !title.is_empty() {
            return cx.rename_group(group, title);
        }
        let name = cx
            .groups(window)?
            .into_iter()
            .find(|shown| shown.id == group)
            .map_or_default(|shown| shown.name);
        self.ask_group_name(cx, window, group, &name);
        Ok(())
    }

    /// Asks for `group`'s name, which is `name` now, in `window`; nothing
    /// while another question waits.
    fn ask_group_name(&mut self, cx: &mut Cx<'_>, window: WindowId, group: GroupId, name: &str) {
        if let Ok(id) = cx.ask_text(
            Some(window),
            "group-rename-message",
            "group-rename-detail",
            name,
        ) {
            self.naming.insert(id, (group, name.to_owned()));
        }
    }

    /// The item `key` of a tab's context menu, chosen: of the tab that the
    /// menu opened over, if it is open still.
    fn chosen(&mut self, cx: &mut Cx<'_>, key: &str) -> Result<(), Error> {
        let Some((window, tab)) = self.menu.take() else {
            return Ok(());
        };
        let _ = cx.close_panel(MENU);
        let Ok(tabs) = cx.tabs(window) else {
            return Ok(());
        };
        let Some(shown) = tabs.iter().find(|shown| shown.id == tab) else {
            return Ok(());
        };
        match key {
            MENU_PIN => cx.set_tab_pinned(tab, !shown.pinned),
            MENU_RENAME => self.rename(cx, window, shown, &Args::new()),
            MENU_DETACH if tabs.len() > 1 => cx.tab_to_new_window(tab),
            MENU_CLOSE => cx.close_tab_kept(tab, true, self.settings.reopen_seconds),
            // The others but the pinned ones, as their key closes no pinned
            // tab.
            MENU_CLOSE_OTHERS => {
                for other in tabs.iter().filter(|other| other.id != tab && !other.pinned) {
                    cx.close_tab_kept(other.id, true, self.settings.reopen_seconds)?;
                }
                Ok(())
            }
            MENU_COLOR_NONE => cx.set_tab_color(tab, None),
            MENU_NEW_GROUP if !shown.pinned => self.new_group(cx, window, tab),
            MENU_REMOVE_GROUP => cx.remove_from_group(tab),
            _ if let Some(id) = key
                .strip_prefix(MENU_ADD_GROUP)
                .and_then(|rest| rest.strip_prefix('-'))
                .and_then(|id| id.parse::<u64>().ok()) =>
            {
                cx.add_to_group(tab, GroupId(id))
            }
            _ => match COLORS.iter().find(|(name, ..)| {
                key.strip_prefix(MENU_COLOR)
                    .and_then(|rest| rest.strip_prefix('-'))
                    == Some(name)
            }) {
                Some(&(.., (red, green, blue))) => {
                    cx.set_tab_color(tab, Some(Color::Rgb(red, green, blue)))
                }
                None => Ok(()),
            },
        }
    }

    /// Puts the bar of `window` in its titlebar as its title while it has a
    /// single tab whose bar hides, at the bar's place otherwise, as its
    /// tree, which this render gives, shows it, so that the place and the
    /// tree come together.
    fn place_window(&mut self, cx: &mut Cx<'_>, window: WindowId) {
        let count = cx.tabs(window).map_or(0, |tabs| tabs.len());
        let titled = count > 0 && bar::titled(count, &self.settings);
        if titled == self.titled.contains(&window) {
            return;
        }
        let place = titled.then_some(BarPlace::Title);
        // A window that closed meanwhile keeps nothing.
        if cx.set_window_tab_bar_place(window, place).is_ok() && titled {
            self.titled.insert(window);
        } else {
            self.titled.remove(&window);
        }
    }

    /// Renders again its views whose trees changed, so that the host draws
    /// no frame of the same; those of windows that closed go.
    fn render_again(&mut self, cx: &mut Cx<'_>) {
        let views = std::mem::take(&mut self.views);
        for (view, last) in views {
            if self.tree(cx, &view) != last && cx.request_render(view.clone()).is_err() {
                continue;
            }
            self.views.push((view, last));
        }
    }

    /// Moves the tab at `at` of `window`'s `tabs` by `delta`, as far as
    /// their ends.
    fn move_by(
        &mut self,
        cx: &mut Cx<'_>,
        window: WindowId,
        tabs: &[TabInfo],
        at: usize,
        delta: i64,
    ) -> Result<(), Error> {
        let last = i64::try_from(tabs.len() - 1).unwrap_or(i64::MAX);
        let from = i64::try_from(at).unwrap_or(i64::MAX);
        let to = from.saturating_add(delta).clamp(0, last);
        if to == from {
            return Ok(());
        }
        // Within the window's tabs, which a `usize` counts.
        cx.move_tab(tabs[at].id, window, to as usize)
    }

    /// Gives `tab` the title of `args`, or, without one, asks the user
    /// for it, in a field of its title as it is.
    fn rename(
        &mut self,
        cx: &mut Cx<'_>,
        window: WindowId,
        tab: &TabInfo,
        args: &Args,
    ) -> Result<(), Error> {
        let title = match args.get("title") {
            Some(Value::String(title)) => title.trim(),
            _ => "",
        };
        if !title.is_empty() {
            return cx.set_tab_title(tab.id, Some(title));
        }
        let id = cx.ask_text(Some(window), "rename-message", "rename-detail", &tab.title)?;
        self.renaming.insert(id, (tab.id, tab.title.clone()));
        Ok(())
    }
}

/// The whole number `name` of `args`, which the registry checked; 0
/// without it.
fn integer(args: &Args, name: &str) -> i64 {
    match args.get(name) {
        Some(&Value::Integer(value)) => value,
        _ => 0,
    }
}

/// The color that `text` writes, as `#ff8800` or `ff8800`, or of a digit
/// a channel, as `#f80`, if it writes one.
fn color(text: &str) -> Option<Color> {
    let hex = text.strip_prefix('#').unwrap_or(text);
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let digits = match hex.len() {
        3 => 1,
        6 => 2,
        _ => return None,
    };
    let part = |at: usize| {
        let channel = &hex[at * digits..(at + 1) * digits];
        u8::from_str_radix(channel, 16)
            .ok()
            .map(|value| if digits == 1 { value * 17 } else { value })
    };
    Some(Color::Rgb(part(0)?, part(1)?, part(2)?))
}

#[cfg(test)]
mod tests;
