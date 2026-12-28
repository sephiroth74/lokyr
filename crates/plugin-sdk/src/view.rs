//! The plugins' UI as data: a view tree of nodes, which a plugin renders
//! and the host lays out, draws and keeps, plain data that crosses the
//! plugins' boundary alike from the main thread, a worker or a Luau VM.
//!
//! A node is a container of others, a text, an icon, a spacer, a separator,
//! a progress or a widget, a field, a button, a toggle, a list or a scroll
//! area, with the properties of its
//! layout and of its style, whose colors are the theme's tokens, so that a
//! theme restyles every plugin's UI. A node
//! keeps its place from one render to the next by its key, unique in its
//! whole tree, as `tab-3.close`, or, without one, by its order among its
//! siblings of its kind; a node that holds state, as a widget whose state
//! the host keeps, that takes the keyboard's focus, or that has a tooltip,
//! needs its key. A
//! node of a key learns of the pointer over it, as [`UiEventKind`] names
//! what it did, by its key alone, wherever a render puts it.
//! The host refuses a tree that nests past 64 levels, or of a number that
//! is none or infinite, a length, a gap, a padding, a grow, a radius, a
//! border or a blur below 0, or a fraction past 0 to 1, keeping the last.

use serde::{Deserialize, Serialize};

use crate::host::{Edge, PaneId, TabId, WindowId};

/// A node's key, unique in its whole tree: what keeps the node, and the
/// state that the host keeps of it, from one render to the next, and what
/// its events tell it by.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Key(pub String);

impl From<&str> for Key {
    fn from(key: &str) -> Self {
        Self(key.to_owned())
    }
}

/// Drops `node`'s tree a level at a time, without recursion, as a tree
/// too deep for a recursive drop.
pub fn dismantle(node: Node) {
    let mut left = vec![node];
    while let Some(mut node) = left.pop() {
        left.append(&mut node.children);
        if let Kind::List(list) = &mut node.kind {
            left.push(std::mem::replace(&mut *list.row, Node::new(Kind::Spacer)));
        }
    }
}

/// The names of the host's icons, in their order, which a node's icon
/// names: the codicons of Symbols Nerd Font, the marks of programs,
/// languages and AI agents of its devicons, codicons and a few of its other
/// sets, as `rust`, `python`, `git`, `docker`, `vim` or `claude`, and two that the host draws as
/// macOS 27's search field draws them, `magnifying-glass` and
/// `clear-circle`, its button's cross knocked out of a disc.
pub const ICONS: [&str; 128] = [
    "add",
    "android",
    "apple",
    "arrow-down",
    "arrow-up",
    "bell",
    "bold",
    "book",
    "browser",
    "bun",
    "c",
    "case-sensitive",
    "check",
    "chevron-down",
    "chevron-left",
    "chevron-right",
    "chevron-up",
    "circle",
    "circle-filled",
    "claude",
    "clear-circle",
    "clippy",
    "clojure",
    "close",
    "cloud-download",
    "coffee",
    "copilot",
    "copy",
    "cplusplus",
    "cursor",
    "dart",
    "database",
    "debug",
    "docker",
    "dotnet",
    "edit",
    "elixir",
    "ellipsis",
    "emacs",
    "erlang",
    "error",
    "extensions",
    "eye-closed",
    "file",
    "filter",
    "flutter",
    "folder",
    "freebsd",
    "git",
    "git-branch",
    "github",
    "gitlab",
    "go",
    "google",
    "gradle",
    "haskell",
    "history",
    "homebrew",
    "hubot",
    "info",
    "java",
    "javascript",
    "julia",
    "key",
    "keyboard",
    "kotlin",
    "kubernetes",
    "layout",
    "layout-panel",
    "lightbulb",
    "link",
    "linux",
    "lock",
    "lua",
    "magnifying-glass",
    "maven",
    "megaphone",
    "mongodb",
    "mysql",
    "nano",
    "neovim",
    "nodejs",
    "npm",
    "ocaml",
    "openai",
    "perl",
    "php",
    "pin",
    "pinned",
    "pnpm",
    "postgresql",
    "pulse",
    "python",
    "r",
    "redis",
    "regex",
    "remote",
    "remove",
    "replace",
    "rocket",
    "ruby",
    "rust",
    "scala",
    "screen-full",
    "search",
    "server",
    "settings",
    "sparkle",
    "split-horizontal",
    "split-vertical",
    "sqlite",
    "swift",
    "symbol-color",
    "symbol-constant",
    "terminal",
    "terraform",
    "text-size",
    "tmux",
    "trash",
    "typescript",
    "vim",
    "warning",
    "whole-word",
    "window",
    "windows",
    "yarn",
    "zap",
    "zig",
];

/// The icon of the host's own titlebar button, which lists the buttons
/// that find no room: no plugin's button takes it.
pub const ELLIPSIS: &str = "ellipsis";

/// Whether `name` is one of the host's icons, [`ICONS`].
pub fn is_icon(name: &str) -> bool {
    ICONS.binary_search(&name).is_ok()
}

/// A node of a view tree.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    /// Its key, if it has one.
    pub key: Option<Key>,
    /// What it is.
    pub kind: Kind,
    /// Its place and size among its siblings, and its children's.
    #[serde(default)]
    pub layout: Layout,
    /// How it draws.
    #[serde(default)]
    pub style: Style,
    /// Whether it takes the keyboard's focus, which Tab and Shift-Tab move
    /// among its panel's nodes that take it, in the tree's order: a node of
    /// a key alone, as the host keeps the focus by it.
    #[serde(default)]
    pub focusable: bool,
    /// Whether the user drags it among its siblings that are reorderable
    /// too, along its parent's direction, as a tab bar's tabs: the host
    /// moves it under the pointer within their room, slides the others out
    /// of its way, and scrolls a scroll area around them at its ends;
    /// Escape puts it back. A drop at another place gives it a `reorder`,
    /// of its index among them, which its plugin's next render shows, the
    /// siblings sliding back where a render keeps their order. A node of a
    /// key alone, as the host follows the drag by it.
    #[serde(default)]
    pub reorderable: bool,
    /// The tab that it carries, a reorderable node's, as a tab bar's tab:
    /// dragged across its parent past a margin, or out of its window, it
    /// leaves its siblings, which close its room, and the host shows the
    /// tab's panes as they showed under the pointer, its window showing
    /// another of its tabs meanwhile; over the bar of another window, the
    /// nodes that carry tabs there open a room for it. A drop there gives
    /// it a `drop-on-bar`, outside every window of the app a
    /// `drop-outside`, before its drag's end, of which its plugin makes the
    /// tab's move; Escape, or a drop elsewhere, puts it back.
    #[serde(default)]
    pub carries: Option<TabId>,
    /// What a tooltip tells of it, as the pointer rests over it: a node of
    /// a key alone, as the host follows the pointer by it.
    #[serde(default)]
    pub tooltip: Option<String>,
    /// What accessibility, as VoiceOver, calls it, in place of its own
    /// text, a button's or a toggle's label, or its tooltip: what a button
    /// of an icon alone gives, or a container that is a group of meaning.
    #[serde(default)]
    pub label: Option<String>,
    /// What accessibility takes it for, in place of what its kind is: a
    /// container a group, a toolbar, a status or an alert, a text a
    /// heading, an icon an image.
    #[serde(default)]
    pub role: Option<Role>,
    /// Its children, a container's, a scroll area's, and a view of tabs',
    /// its page, alone.
    #[serde(default)]
    pub children: Vec<Node>,
}

/// What accessibility takes a node for, in place of what its kind is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    /// A group of nodes of one meaning, of its label, as a find bar's
    /// options.
    Group,
    /// A row of buttons and toggles.
    Toolbar,
    /// What tells a state that changes, as a count of matches, which a
    /// client reads as it changes.
    Status,
    /// What tells of something that needs the user's attention, which a
    /// client reads at once.
    Alert,
    /// A text that heads what follows it.
    Heading,
    /// An icon of a meaning, of its label; without one, an icon is left out
    /// as a decoration.
    Image,
}

/// What a node is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// A box that lays out its children in a row or a column.
    Container,
    /// A text.
    Text(String),
    /// An icon of the host's, by its name.
    Icon(String),
    /// A shortcut drawn as key caps, as the platform writes it, as `⇧⌘N`
    /// on macOS: each of its modifiers' symbols and its key in a cap of its
    /// own, of `keycap.bg` and `keycap.fg`, of the node's text's size; a
    /// sequence's combinations, written apart, as `⌃A N`, each of its caps.
    /// A list's row takes one, of an item's text, as it takes a text.
    Keys(String),
    /// Room, which grows by default, as between the left and the right of a
    /// bar.
    Spacer,
    /// A field of one line of text, whose text, caret and selection the
    /// host keeps by the node's key, which its plugin learns of through
    /// `input-changed` and `submit`, and sets through a request.
    Field(Field),
    /// A button, of a label, an icon or both, which a click, Space or
    /// Return presses: its plugin learns of it as a `click`.
    Button(Button),
    /// A button that stays on or off, as a find bar's case-sensitive
    /// option, which a click, Space or Return switches: its plugin learns
    /// of the state asked as a `toggle`, and gives it in its next render.
    Toggle(Toggle),
    /// A switch of a state that is on or off, as macOS's: a track of the
    /// accent when it is on, whose knob slides across as its state changes,
    /// its label after it, which a click on either, Space or Return
    /// switches: its plugin learns of the state asked as a `toggle`, as a
    /// toggle's, and gives it in its next render, from which the host
    /// slides the knob.
    Switch(Switch),
    /// A checkbox, as macOS's: a box of the accent's fill and a white check
    /// while it is on, or a dash while it is mixed, its label after it,
    /// which a click on either, Space or Return switches: its plugin learns
    /// of the state asked as a `toggle`, as a toggle's, on of a mixed one,
    /// and gives it in its next render.
    Checkbox(Checkbox),
    /// A group of radio buttons, as macOS's, of one choice among its
    /// options, in a column or across a row: a click on an option, or an
    /// arrow while the group has the focus, chooses one, past those that
    /// are disabled, which its plugin learns of by `select`, and gives in
    /// its next render.
    Radios(Radios),
    /// A pop-up button, as macOS's: the text of its choice chosen and a
    /// pair of chevrons, up and down, from which a click, Space or an arrow
    /// while it has the focus opens the system's menu of its choices, the
    /// one chosen ticked over the button: its plugin learns of the choice
    /// that the menu highlights by `highlight`, of none as it closes, and
    /// of the choice made by `select`, which it gives in its next render.
    PopUp(PopUp),
    /// A slider, as macOS's: a bar of round ends, of the accent's as far as
    /// its knob, which a drag, a press on the bar, or an arrow, Home or End
    /// while it has the focus moves along its range: its plugin learns of
    /// each value as a `slide`, which it gives in its next render, the host
    /// showing the value asked until then.
    Slider(Slider),
    /// A group box, as macOS 27's grouped rows of a form, as System
    /// Settings shows them: a container of its rows, down a column, whose
    /// box the host draws where its style gives none, a rounded fill of
    /// `group.bg`, and a hairline of `group.separator` between each two
    /// rows, as wide as their content, inside their padding.
    Group,
    /// A line across its container, a point thick: upright in a row, flat
    /// in a column.
    Separator,
    /// A list of many rows, of flat items and a row's template, whose rows
    /// the host lays out and draws as they show alone, and whose scroll and
    /// selection it keeps by the node's key: its plugin gives the items
    /// that the host asks for, by `list-range`, and learns of its selection
    /// by `select` and `activate`. It takes the room that its layout gives
    /// it, a height or a grow.
    List(List),
    /// A container that scrolls its children along its direction, down a
    /// column or across a row, as a wheel or a trackpad moves them, whose scroll the host keeps by the node's key.
    /// It takes the room that its layout gives it.
    Scroll,
    /// A progress, a bar or a ring, of a state and how far it is, of the
    /// size that its layout gives it; its track of its style's background
    /// and its fill of its style's color, its state's tokens without them.
    /// An indeterminate one moves without the app's frames, as the window
    /// server moves it.
    Progress(Progress),
    /// A view of several pages, as a settings panel's, of a tab each: a
    /// control of its tabs' labels over the box of its page, its child, the
    /// tab chosen's, as macOS's tab views draw them; a click on a tab, or
    /// an arrow while it has the focus, chooses one, which its plugin
    /// learns of by `select`, and gives in its next render with its page.
    Tabs(Tabs),
    /// An image that the host keeps of the plugin's, by its id, as a render
    /// of an image's answers it, drawn whole within the room that its
    /// layout gives it, in the middle, of its own proportions; nothing of an
    /// id that the host does not keep.
    Image(u64),
    /// A sample terminal in the colors of a theme, by its name, which the
    /// host draws within the room that its layout gives it: its
    /// background, a prompt, an `ls` of colors and the sixteen colors;
    /// nothing of a name that names no theme.
    ThemePreview(String),
    /// A terminal's specimen of the theme in force, which the host draws
    /// as the panes draw theirs, from its top left corner within the room
    /// that its layout gives it: prompts and commands of the gutter's
    /// states, the 16 colors as text and as backgrounds, every style, a
    /// selection, the find's matches, and a cursor on the cursor guide's
    /// row. Within a part of a theme of a name, [`Kind::Themed`], that
    /// theme's.
    TerminalSpecimen,
    /// A container whose box and children the host draws in the theme of a
    /// name, as the theme resolves, of its tokens and its terminal's
    /// colors, whatever the window's theme: a hover's and a press's colors,
    /// a field's, a list's, a progress's and a terminal's specimen's among
    /// them; of the window's own of a name that names no theme. A tooltip
    /// of a node within it is the window's.
    Themed(String),
}

/// A view of tabs' own properties.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Tabs {
    /// Its tabs, in their order.
    pub tabs: Vec<Tab>,
    /// The tab chosen, by its index, whose page is its child.
    pub chosen: usize,
    /// How its tabs share its control's width.
    pub distribution: Distribution,
    /// The size of its control.
    #[serde(skip_serializing_if = "ControlSize::is_regular")]
    pub size: ControlSize,
}

/// How a view of tabs' tabs share its control's width, as macOS's
/// segmented controls' distributions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Distribution {
    /// Each of its content's width, the control in the middle of the view.
    #[default]
    Fit,
    /// The control of the view's width, each tab of its content's width
    /// and of an equal share of the room left.
    Fill,
    /// The control of the view's width, the tabs of equal widths.
    FillEqually,
    /// The control of the view's width, each tab of its share of it as
    /// its content's of theirs.
    FillProportionally,
}

/// A tab of a view of tabs.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Tab {
    /// Its label.
    pub label: String,
    /// Its icon of the host's, by its name, if it has one, before its
    /// label.
    pub icon: String,
    /// Whether it is dimmed, and no click or key chooses it.
    pub disabled: bool,
}

impl Tab {
    /// A tab of `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }
}

/// A progress's own properties.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Progress {
    /// Its state.
    pub state: ProgressState,
    /// How far it is, from 0 to 1, but of an indeterminate one.
    pub value: f32,
    /// Its shape.
    pub shape: ProgressShape,
    /// The radius of a bar's corners, in points: half its height, a pill's,
    /// without it; 0 for square ones. Of an outline, its parent's corners'
    /// without it.
    pub radius: Option<f32>,
    /// The thickness of a ring's line, or an outline's, in points.
    pub thickness: f32,
    /// The part of an indeterminate one that moves, of a bar's width, of a
    /// ring's turn or of an outline's length, from 0 to 1.
    pub segment: f32,
    /// How long an indeterminate one's sweep across, turn round or run
    /// along takes, in seconds, or its dots' round: 1.5 for a bar, 1 for a
    /// ring, 2 for an outline, 1.2 for dots, without it.
    pub period: Option<f32>,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            state: ProgressState::Normal,
            value: 0.0,
            shape: ProgressShape::Bar,
            radius: None,
            thickness: 2.0,
            segment: 0.3,
            period: None,
        }
    }
}

/// A progress's state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProgressState {
    /// Under way, as far as its value, of the accent's color.
    #[default]
    Normal,
    /// Failed, as far as it went, red.
    Error,
    /// Paused, as far as it went, yellow.
    Paused,
    /// Under way, of no known end: a part of it moves.
    Indeterminate,
}

/// A progress's shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProgressShape {
    /// A bar, filled from the left.
    #[default]
    Bar,
    /// A ring, filled clockwise from the top, as a spinner of macOS's.
    Ring,
    /// Its parent's outline: a line along the parent's edges, inside them,
    /// of the parent's corners' radius, filled from its left end along its
    /// top and its bottom at once as far as its value, as a tab shows its
    /// program's progress. It takes its parent's whole box, over the
    /// children before it, and none of their room.
    Outline,
    /// Three dots in a triangle, one over two, in the middle of its box,
    /// as a small spinner: an indeterminate one lights them in turn,
    /// clockwise from the top, each fading as the next lights; one of a
    /// value, as many as its thirds, from the top. Its track's color is
    /// the dots' that are not lit.
    Dots,
}

/// A list's own properties.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct List {
    /// The template of a row: its texts and its icons, in the tree's order,
    /// take an item's texts by their places, the first the first; one
    /// that the item lacks keeps its own. Containers, texts, icons, spacers
    /// and separators alone.
    pub row: Box<Node>,
    /// How many items the list has.
    pub count: usize,
    /// The place of the first of `items` among them all.
    #[serde(default)]
    pub first: usize,
    /// The items from `first`, as many as the host asked for, or more.
    #[serde(default)]
    pub items: Vec<ListItem>,
    /// The height of every row, in points, a point at least; without it,
    /// each row takes its own, which the host measures as it shows, a point
    /// at least.
    #[serde(default)]
    pub row_height: Option<f32>,
    /// Whether it looks as a menu's items do: the row under the pointer
    /// hovered, and the selection a band of rounded corners inset from its
    /// edges, of the accent's whether the list has the keyboard or not, its
    /// first item selected as it shows, as a palette's list, whose field
    /// takes the keys; and a row activated of a click, the selected one's
    /// too, as a menu's item is, where another list's takes a double click.
    #[serde(default)]
    pub menu: bool,
    /// Whether no item is selected as it shows, a menu's first one neither:
    /// each render that says so lets the selection go, as of a list that
    /// waits for the first arrow, until the plugin selects an item of a
    /// render that does not.
    #[serde(default)]
    pub unselected: bool,
}

/// A list's item: the texts that its row's template shows, by their
/// places in it. Its index among the list's items tells it apart.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ListItem {
    /// Its texts.
    pub texts: Vec<String>,
    /// Whether a line above its row divides the items before it from it
    /// and those after, as a sidebar's groups.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub divider: bool,
    /// Whether its row is the title of the items after it, as a sidebar's
    /// groups have: its first text alone, small and of the secondary
    /// color, at the bottom of its row, in line with the template's own
    /// edge; the selection, the pointer and the keys pass it by, and
    /// accessibility tells it as a heading.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub heading: bool,
}

/// A text field's own properties.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Field {
    /// What it shows while it is empty, as `Find`.
    pub placeholder: String,
    /// The text that it holds, as its plugin gives it: the host takes it as
    /// the field first shows, and again as a render gives another, over
    /// what was typed; of none, the host keeps what it holds, as typed or
    /// set by a request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Whether the arrow keys step its value, as a number's field: ↑ and ↓
    /// tell its plugin a `step` rather than move its caret.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub stepped: bool,
    /// Whether it records a shortcut: while it has the keyboard, the keys
    /// pressed, the menus' key equivalents too, are its own, of no
    /// binding's command run, the host showing them as the platform writes
    /// them, as `⇧⌘Y`, and telling its plugin a `recorded`; Delete takes
    /// them away, and Tab and Escape do as elsewhere. Of Lokyr's own
    /// plugins alone: another's is a plain field.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub records: bool,
    /// Whether it is a search field, as macOS's: a capsule, of no box of
    /// its own where its style gives it one, a magnifying glass inside at
    /// its left, and, while it holds text, a button inside at its right
    /// that empties it, telling `input-changed`, as Escape does first
    /// while it has the keyboard, but in a panel that Escape closes.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub search: bool,
    /// Its size.
    #[serde(skip_serializing_if = "ControlSize::is_regular")]
    pub size: ControlSize,
    /// Whether it is disabled: dimmed, as a disabled control is, it takes
    /// neither the pointer's presses, the focus, nor accessibility's
    /// value, so that nothing types into it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub disabled: bool,
}

/// A button's own properties.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Button {
    /// Its label, if it has one.
    pub label: String,
    /// Its icon of the host's, by its name, if it has one, before its
    /// label.
    pub icon: String,
    /// Whether it is dimmed, and takes neither a click nor the focus.
    pub disabled: bool,
    /// Whether it looks as a link: its label underlined, of the accent's
    /// color, of no box.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub link: bool,
    /// Its size.
    #[serde(skip_serializing_if = "ControlSize::is_regular")]
    pub size: ControlSize,
    /// What its press does, which its look tells.
    #[serde(skip_serializing_if = "ButtonVariant::is_plain")]
    pub variant: ButtonVariant,
    /// Whether its label is a shortcut, as the platform writes it, drawn
    /// as key caps, as [`Kind::Keys`]'s, as a binding's keys that a click
    /// lets change.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub keycaps: bool,
}

/// What a button's press does, as macOS's buttons tell it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ButtonVariant {
    /// A plain button.
    #[default]
    Plain,
    /// The view's main action, as a dialog's OK, of the accent's fill,
    /// which Return presses wherever the view's focus is, but in a field or
    /// a list, which take Return themselves.
    Default,
    /// An action that removes or loses something, as Remove, its label
    /// red.
    Destructive,
}

impl ButtonVariant {
    /// Whether it is a plain button's, which a node of it leaves out.
    pub fn is_plain(&self) -> bool {
        *self == Self::Plain
    }
}

/// A toggle's own properties.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Toggle {
    /// Its label, if it has one.
    pub label: String,
    /// Its icon of the host's, by its name, if it has one, before its
    /// label.
    pub icon: String,
    /// Whether it is on.
    pub on: bool,
    /// Whether it is dimmed, and takes neither a click nor the focus.
    pub disabled: bool,
    /// Its size.
    #[serde(skip_serializing_if = "ControlSize::is_regular")]
    pub size: ControlSize,
}

/// A switch's own properties.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Switch {
    /// Its label, after it, if it has one.
    pub label: String,
    /// Whether it is on.
    pub on: bool,
    /// Whether it is dimmed, and takes neither a click nor the focus.
    pub disabled: bool,
    /// Its size.
    #[serde(skip_serializing_if = "ControlSize::is_regular")]
    pub size: ControlSize,
}

/// A checkbox's own properties.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Checkbox {
    /// Its label, after it, if it has one.
    pub label: String,
    /// Whether it is on.
    pub on: bool,
    /// Whether it shows mixed, of a choice of several that differ, as a
    /// checkbox of a group whose items are some on and some off: a dash in
    /// place of its check, whatever `on` says; a click asks for it on.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub mixed: bool,
    /// Whether it is dimmed, and takes neither a click nor the focus.
    pub disabled: bool,
    /// Its size.
    #[serde(skip_serializing_if = "ControlSize::is_regular")]
    pub size: ControlSize,
}

/// A group of radio buttons' own properties.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Radios {
    /// Its options, in their order.
    pub options: Vec<RadioOption>,
    /// The option chosen, by its index, if one is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen: Option<usize>,
    /// Whether its options go across a row, rather than down a column.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub across: bool,
    /// Whether the whole group is dimmed, and takes neither a click nor
    /// the focus.
    pub disabled: bool,
    /// Its size.
    #[serde(skip_serializing_if = "ControlSize::is_regular")]
    pub size: ControlSize,
}

/// A pop-up button's own properties.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct PopUp {
    /// Its choices' texts, in their order, its menu's items.
    pub choices: Vec<String>,
    /// The choice chosen, by its index, whose text it shows, if one is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen: Option<usize>,
    /// What it shows while no choice is chosen, as of a value that none of
    /// its choices is.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub placeholder: String,
    /// Whether it is dimmed, and takes neither a click nor the focus.
    pub disabled: bool,
    /// Its size, which its menu's text follows.
    #[serde(skip_serializing_if = "ControlSize::is_regular")]
    pub size: ControlSize,
}

impl PopUp {
    /// What it shows: its choice chosen's text, or its placeholder.
    pub fn shown(&self) -> &str {
        self.chosen
            .and_then(|chosen| self.choices.get(chosen))
            .map_or(self.placeholder.as_str(), String::as_str)
    }
}

/// A slider's own properties.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Slider {
    /// Its value, from `min` to `max`.
    pub value: f64,
    /// Its value at its left end.
    pub min: f64,
    /// Its value at its right end, above `min`.
    pub max: f64,
    /// The step between two values that it takes, from `min`, the length of
    /// its range at most; 0, as by default, for any value.
    #[serde(skip_serializing_if = "is_zero")]
    pub step: f64,
    /// Whether it is dimmed, and takes neither a press nor the focus.
    pub disabled: bool,
    /// Its size.
    #[serde(skip_serializing_if = "ControlSize::is_regular")]
    pub size: ControlSize,
}

impl Default for Slider {
    fn default() -> Self {
        Self {
            value: 0.0,
            min: 0.0,
            max: 1.0,
            step: 0.0,
            disabled: false,
            size: ControlSize::Regular,
        }
    }
}

/// Whether `value` is 0, which a node leaves out where it is the default.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde gives the field by reference"
)]
fn is_zero(value: &f64) -> bool {
    *value == 0.0
}

/// The decimals that `value` is written of, as 2 of 0.05.
fn decimals(value: f64) -> usize {
    value
        .to_string()
        .split_once('.')
        .map_or(0, |(_, decimals)| decimals.len())
}

impl Slider {
    /// The share of its steps of a key where it has no `step`: a twentieth
    /// of its range.
    const KEY_STEPS: f64 = 20.0;

    /// The value that it takes nearest `value`: one of its steps, or an end
    /// of its range, written of no more decimals than its step and its
    /// start are, as 0.3 rather than 0.30000000000000004.
    #[must_use]
    pub fn nearest(&self, value: f64) -> f64 {
        let value = value.clamp(self.min, self.max);
        if self.step <= 0.0 {
            return value;
        }
        let stop = self.min + ((value - self.min) / self.step).round() * self.step;
        // The last of its steps may fall short of its end, or past it.
        if stop >= self.max || self.max - value < (value - stop).abs() {
            return self.max;
        }
        let places = decimals(self.step).max(decimals(self.min));
        format!("{stop:.places$}").parse().unwrap_or(stop)
    }

    /// The value that it takes as far along its range as `share`, from 0,
    /// at its left end, to 1, at its right.
    #[must_use]
    pub fn at(&self, share: f64) -> f64 {
        self.nearest(self.min + (self.max - self.min) * share)
    }

    /// How far along its range `value` is, from 0, at its left end, to 1,
    /// at its right.
    #[must_use]
    pub fn share(&self, value: f64) -> f64 {
        ((value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
    }

    /// The value a step above `value`, or below it unless `up`, within its
    /// range: a twentieth of its range where it has no `step`.
    #[must_use]
    pub fn stepped(&self, value: f64, up: bool) -> f64 {
        let step = if self.step > 0.0 {
            self.step
        } else {
            (self.max - self.min) / Self::KEY_STEPS
        };
        self.nearest(if up { value + step } else { value - step })
    }
}

/// An option of a group of radio buttons.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct RadioOption {
    /// Its label.
    pub label: String,
    /// Whether it is dimmed, and cannot be chosen.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub disabled: bool,
}

impl RadioOption {
    /// An option of `label`, which can be chosen.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            disabled: false,
        }
    }
}

/// The tone of a callout or a tag, of its colors: of a notice's level, or
/// neutral, of a button's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tone {
    /// Of no level, of a button's fill and the secondary text.
    #[default]
    Neutral,
    /// Of something to know, of the accent.
    Info,
    /// Of something that went well, green.
    Success,
    /// Of something to look at, yellow.
    Warning,
    /// Of something that failed, red.
    Error,
}

impl Tone {
    /// Its tokens: its fill's, and its text's and icon's.
    pub fn tokens(self) -> (&'static str, &'static str) {
        match self {
            Self::Neutral => ("button.bg", "text.secondary"),
            Self::Info => ("callout.info.bg", "callout.info.fg"),
            Self::Success => ("callout.success.bg", "callout.success.fg"),
            Self::Warning => ("callout.warning.bg", "callout.warning.fg"),
            Self::Error => ("callout.error.bg", "callout.error.fg"),
        }
    }

    /// The host's icon of its level.
    pub fn icon(self) -> &'static str {
        match self {
            Self::Neutral | Self::Info => "info",
            Self::Success => "check",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

/// The size of a control, as macOS 27's controls have their sizes: a
/// button, a toggle, a field or a segmented control 28, 24, 20 or 16
/// points high, of the interface's text, the small's smaller and the
/// mini's smaller still.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ControlSize {
    /// Taller, as a window's main action.
    Large,
    /// Of the interface's text, as by default.
    #[default]
    Regular,
    /// Smaller, of the small text, as a find bar's.
    Small,
    /// Smaller still, of the mini text, for a dense list.
    Mini,
}

impl ControlSize {
    /// Whether it is the regular size, which a node of it leaves out.
    pub fn is_regular(&self) -> bool {
        *self == Self::Regular
    }
}

impl Kind {
    /// Whether a node of the kind holds state that the host keeps, which
    /// needs the node's key.
    pub fn holds_state(&self) -> bool {
        match self {
            Self::Container
            | Self::Text(_)
            | Self::Icon(_)
            | Self::Keys(_)
            | Self::Spacer
            | Self::Separator
            | Self::Group
            | Self::Progress(_)
            | Self::Image(_)
            | Self::ThemePreview(_)
            | Self::TerminalSpecimen
            | Self::Themed(_) => false,
            Self::Field(_)
            | Self::Button(_)
            | Self::Toggle(_)
            | Self::Switch(_)
            | Self::Checkbox(_)
            | Self::Radios(_)
            | Self::PopUp(_)
            | Self::Slider(_)
            | Self::List(_)
            | Self::Scroll
            | Self::Tabs(_) => true,
        }
    }

    /// Whether a node of the kind takes the keyboard's focus of its own, as
    /// a field, a list, a button, a toggle, a switch and a view of tabs do,
    /// unless they are disabled, a view of tabs of every tab, whatever its
    /// node says.
    pub fn takes_focus(&self) -> bool {
        match self {
            Self::Field(field) => !field.disabled,
            Self::List(_) => true,
            Self::Button(button) => !button.disabled,
            Self::Toggle(toggle) => !toggle.disabled,
            Self::Switch(switch) => !switch.disabled,
            Self::Checkbox(checkbox) => !checkbox.disabled,
            Self::PopUp(pop_up) => !pop_up.disabled,
            Self::Slider(slider) => !slider.disabled,
            Self::Radios(radios) => {
                !radios.disabled && radios.options.iter().any(|option| !option.disabled)
            }
            Self::Tabs(tabs) => tabs.tabs.iter().any(|tab| !tab.disabled),
            _ => false,
        }
    }

    /// Whether a node of the kind is a control, as macOS has them, a button,
    /// a toggle, a switch, a slider or a view of tabs: a click gives it no focus,
    /// which stays where it was, and Tab reaches it only as the system's
    /// keyboard navigation reaches every control.
    pub fn is_control(&self) -> bool {
        matches!(
            self,
            Self::Button(_)
                | Self::Toggle(_)
                | Self::Switch(_)
                | Self::Checkbox(_)
                | Self::Radios(_)
                | Self::PopUp(_)
                | Self::Slider(_)
                | Self::Tabs(_)
        )
    }

    /// Whether a node of the kind is a widget that a click, Space or Return
    /// presses: a button, which clicks, and a toggle, a switch or a
    /// checkbox, which switches.
    pub fn presses(&self) -> bool {
        matches!(
            self,
            Self::Button(_) | Self::Toggle(_) | Self::Switch(_) | Self::Checkbox(_)
        )
    }

    /// The size of a node of the kind, of a control that has one: a button,
    /// a toggle, a switch, a field or a view of tabs' control.
    pub fn control_size(&self) -> Option<ControlSize> {
        match self {
            Self::Button(button) => Some(button.size),
            Self::Toggle(toggle) => Some(toggle.size),
            Self::Switch(switch) => Some(switch.size),
            Self::Checkbox(checkbox) => Some(checkbox.size),
            Self::Radios(radios) => Some(radios.size),
            Self::PopUp(pop_up) => Some(pop_up.size),
            Self::Slider(slider) => Some(slider.size),
            Self::Field(field) => Some(field.size),
            Self::Tabs(tabs) => Some(tabs.size),
            _ => None,
        }
    }

    /// Whether a node of the kind is a widget that is disabled, which takes
    /// neither the pointer's presses nor the focus.
    pub fn disabled(&self) -> bool {
        match self {
            Self::Button(button) => button.disabled,
            Self::Toggle(toggle) => toggle.disabled,
            Self::Switch(switch) => switch.disabled,
            Self::Checkbox(checkbox) => checkbox.disabled,
            Self::Radios(radios) => radios.disabled,
            Self::PopUp(pop_up) => pop_up.disabled,
            Self::Slider(slider) => slider.disabled,
            Self::Field(field) => field.disabled,
            _ => false,
        }
    }

    /// Whether a node of the kind has children.
    pub fn has_children(&self) -> bool {
        matches!(
            self,
            Self::Container | Self::Group | Self::Scroll | Self::Tabs(_) | Self::Themed(_)
        )
    }
}

/// How a node lays out its children, and takes its room among its
/// siblings, of flexbox's properties, and of even columns where a row
/// wraps.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Layout {
    /// The direction of its children.
    pub direction: Direction,
    /// The room between its children, in points.
    pub gap: f32,
    /// The room inside its edges, in points.
    pub padding: Edges,
    /// Its children's place across its direction.
    pub align: Align,
    /// Its children's place along its direction.
    pub justify: Justify,
    /// Its width.
    pub width: Length,
    /// Its height.
    pub height: Length,
    /// Its least width, which it keeps as its siblings share less room,
    /// as a tab among many: of its content's by default.
    pub min_width: Length,
    /// How much of the room left along its parent's direction it takes, in
    /// proportion to its siblings'.
    pub grow: f32,
    /// Of a text node, the most lines that its text takes, broken between
    /// its words at its width, the last cut of an ellipsis where the text
    /// goes on; 0 for as many as it needs; `None` for one line, cut of an
    /// ellipsis where it is too long, as by default. A text of a key and of
    /// lines hears `cut` as its layout first cuts it, and each time that
    /// changes. A list's rows keep one line.
    pub lines: Option<u16>,
    /// Of a row, the least width of its children, in points, which go
    /// onto as many lines as its width takes: as many to a line as fit,
    /// each as wide as the others, on a short last line too, of the room
    /// between them and between the lines of its `gap`, their own `grow`
    /// of no effect; `None` for one line, as by default.
    pub wrap: Option<f32>,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            direction: Direction::Row,
            gap: 0.0,
            padding: Edges::default(),
            align: Align::Stretch,
            justify: Justify::Start,
            width: Length::Auto,
            height: Length::Auto,
            min_width: Length::Auto,
            grow: 0.0,
            lines: None,
            wrap: None,
        }
    }
}

/// A color of the theme, by its token's name, as `tabs.active.bg` or
/// `search.match`, which the theme gives in the light and the dark
/// appearance. A name that the theme lacks takes the color of the name
/// without its last part, `tabs.active` for `tabs.active.bg`, then `tabs`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Token(pub String);

impl From<&str> for Token {
    fn from(token: &str) -> Self {
        Self(token.to_owned())
    }
}

/// How a node draws: its box, of a background, a border, rounded corners
/// and a shadow, and the color of its texts and icons.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Style {
    /// What fills its box; `None` for nothing.
    pub background: Option<Token>,
    /// Its border, inside its edges; `None` for none.
    pub border: Option<Border>,
    /// The radius of its box's corners, in points.
    pub radius: f32,
    /// Its box's shadow; `None` for none.
    pub shadow: Option<Shadow>,
    /// The color of its text or icon, and of its children's that name none;
    /// `None` for its parent's, and at the root the theme's `text`.
    pub color: Option<Token>,
    /// Whether its children draw within its box alone, as a list's rows
    /// within the list, and the pointer finds them there alone.
    pub clip: bool,
    /// Of a scroll area, whether it shows no indicator of its scroll, as a
    /// bar of tabs whose ends tell it.
    pub hides_indicator: bool,
    /// Whether the ring of the keyboard's focus of a node inside it goes
    /// round its box instead, as a search field's box, which holds its
    /// text field, its glass and its toggles, shows the ring of its text.
    pub holds_ring: bool,
    /// Whether it shows no ring of the keyboard's focus, as a palette's
    /// field, whose caret alone tells that it takes the keys.
    pub hides_ring: bool,
    /// The size of its text, a field's too, and of its children's that
    /// name none; `None` for its parent's, and at the root the interface's.
    pub text_size: Option<TextSize>,
    /// The size of its text in points, from 4 to 200, in place of
    /// `text_size`'s, and of its children's that name none.
    pub font_size: Option<f32>,
    /// The weight of its text, a field's too, and of its children's that
    /// name none, as near as its family has it; `None` for its parent's,
    /// and at the root the regular one.
    pub font_weight: Option<FontWeight>,
    /// The family of its text, a field's too, and of its children's that
    /// name none: the interface's or the terminal's; `None` for its
    /// parent's, and at the root the interface's.
    pub font_family: Option<FontFamily>,
    /// How the pointer looks over its box, and over its children's that
    /// name none; `None` for its parent's, and at the root the arrow.
    pub pointer: Option<PointerShape>,
    /// How opaque it draws, with its children, from 0 to 1; `None` for
    /// opaque.
    pub opacity: Option<f32>,
    /// How its changes of place and of opacity go, as a render moves it or
    /// changes its opacity, and its hover's, as the pointer goes over it
    /// and away: over a time, of a curve; `None` at once.
    pub transition: Option<Transition>,
    /// What a node of a key takes while the pointer is over it, its
    /// children's boxes too, as the hover's events have it, which the host
    /// applies as the pointer moves, with no render, fading it as its
    /// `transition` says, its colors drawn over the style's own, as the
    /// theme's veils are; `None` for nothing.
    pub hover: Option<Hover>,
    /// What it takes while the pointer is over its nearest node of a key
    /// around it, as a tab's close button shows under the pointer over its
    /// tab, fading as that node's transition says; `None` for nothing.
    pub parent_hover: Option<Hover>,
    /// What a node of a key takes while the primary button that went down
    /// over it is down and the pointer is still over it, as a button's
    /// press shows, over its hover, which the host applies with no render,
    /// fading it as its `transition` says; `None` for nothing.
    pub pressed: Option<Hover>,
}

/// What a node takes under the pointer, hovered or pressed, in place of
/// its style's: a part left `None` stays the style's.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Hover {
    /// What fills its box.
    pub background: Option<Token>,
    /// The color of its text or icon, and of its children's that name
    /// none.
    pub color: Option<Token>,
    /// Its border, inside its edges.
    pub border: Option<Border>,
    /// How opaque it draws, with its children, from 0 to 1.
    pub opacity: Option<f32>,
}

/// How a node's changes of place and of opacity go.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Transition {
    /// How long they take, in seconds.
    pub duration: f32,
    /// Their curve.
    pub easing: Easing,
}

impl Default for Transition {
    fn default() -> Self {
        Self {
            duration: 0.2,
            easing: Easing::EaseOut,
        }
    }
}

/// How a transition goes, from its start to its end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Easing {
    /// At a constant rate.
    Linear,
    /// Slow at its start.
    EaseIn,
    /// Slow at its end.
    #[default]
    EaseOut,
    /// Slow at its start and at its end.
    EaseInOut,
}

/// The size of a node's text, as the interface's text has it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TextSize {
    /// The interface's own size.
    #[default]
    Regular,
    /// Smaller, as macOS's small controls have it: eleven thirteenths of
    /// the interface's size, as a find bar's count and field save room.
    Small,
    /// Larger, as a palette's field: eighteen thirteenths of the
    /// interface's size.
    Large,
    /// Smaller still, as macOS's mini controls have it: nine thirteenths of
    /// the interface's size.
    Mini,
    /// A little smaller, as a description under a setting: twelve
    /// thirteenths of the interface's size.
    Callout,
    /// A little larger, as a setting's name and a sidebar's items:
    /// fourteen thirteenths of the interface's size.
    Title,
}

/// The family of a node's text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FontFamily {
    /// The interface's, as `[interface]` names it, of its size.
    #[default]
    Interface,
    /// The terminal's, as `[font]` names it, of its size and its regular
    /// face, as a command's line shows in the terminal.
    Terminal,
}

/// The weight of a node's text, of its family's faces, the nearest that it
/// has: the regular one of the terminal's family its regular face as
/// `[font]` names it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FontWeight {
    /// Lighter than the regular face.
    Light,
    /// The regular face.
    #[default]
    Regular,
    /// A little heavier.
    Medium,
    /// Between the medium face and the bold one.
    Semibold,
    /// The bold face.
    Bold,
    /// Heavier than the bold face.
    Heavy,
}

impl FontWeight {
    /// The weight as CSS numbers them: 400 regular, 700 bold.
    pub fn css(self) -> f32 {
        match self {
            Self::Light => 300.0,
            Self::Regular => 400.0,
            Self::Medium => 500.0,
            Self::Semibold => 600.0,
            Self::Bold => 700.0,
            Self::Heavy => 800.0,
        }
    }
}

/// How the pointer looks over a node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PointerShape {
    /// The arrow.
    #[default]
    Arrow,
    /// The text's I-beam, as over text to select or to edit.
    Text,
    /// The pointing hand, as over a link or a button.
    PointingHand,
}

/// What happened to a node of a key, as the host tells the node's plugin:
/// what the pointer did over it, its keyboard's focus, and what
/// accessibility asked of it. It crosses the boundary as a flat table, of
/// its `kind` and its values, as `{ kind = "drag-move", x = 12, y = 0 }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum UiEventKind {
    /// The primary button pressed and released over it, or accessibility's
    /// press, as a button's.
    Click,
    /// The second click of a double click, which comes after its click.
    DoubleClick,
    /// The middle button pressed and released over it, as a tab closes.
    MiddleClick,
    /// The secondary button pressed over it, or the primary one with
    /// Control, which opens a context menu.
    ContextMenu,
    /// The pointer came over its box, or over one of its children's.
    HoverEnter,
    /// The pointer left its box and its children's.
    HoverLeave,
    /// The primary button went down over it and the pointer moved past the
    /// threshold of a drag: its moves come to it alone until the button
    /// goes up, wherever the pointer goes, and no click.
    DragStart,
    /// The pointer moved in a drag, `x` rightwards and `y` downwards of
    /// where the drag started, in points.
    DragMove {
        /// Rightwards, in points.
        x: f32,
        /// Downwards, in points.
        y: f32,
    },
    /// The button went up, and the drag ended there, `x` and `y` of where
    /// it started, in points.
    DragEnd {
        /// Rightwards, in points.
        x: f32,
        /// Downwards, in points.
        y: f32,
    },
    /// The drag ended without its end: the window lost the keyboard's
    /// focus, Tab moved it, Escape put a reorderable node back, or the app
    /// took the pointer back.
    DragCancel,
    /// A reorderable node was dragged and dropped at another place among
    /// its siblings that are reorderable too, before its drag's end: its
    /// index among them, from 0, which its plugin's next render puts it
    /// at.
    Reorder {
        /// Its index among its reorderable siblings, itself among them.
        index: usize,
    },
    /// A node that carries a tab was dragged out of its bar and dropped on
    /// another window's, before its drag's end: the window, and the tab's
    /// index among the nodes that carry tabs there, from 0, where the room
    /// that they opened for it was, which the tab's move takes.
    DropOnBar {
        /// The window.
        window: WindowId,
        /// The tab's index among the window's.
        index: usize,
    },
    /// A node that carries a tab was dragged out of its bar and dropped on
    /// a pane of another tab, of its window or of another, before its
    /// drag's end: the pane, and its edge nearest the pointer, whose half
    /// lit up, where the tab's layout goes beside it.
    DropOnPane {
        /// The pane.
        pane: PaneId,
        /// Its edge nearest the pointer.
        edge: Edge,
    },
    /// A node that carries a tab was dragged out of its bar and dropped
    /// outside every window of the app, before its drag's end: where a
    /// window of the tab alone puts its content's top left corner on the
    /// screens, in points from the menu bar's screen's top left corner, so
    /// that the tab shows under the pointer, which the tab's move takes.
    DropOutside {
        /// From the left, rightwards.
        x: f64,
        /// From the top, downwards.
        y: f64,
    },
    /// A wheel or a trackpad scrolled over it, `x` and `y` in points, a
    /// positive `y` towards the content above, as the system's natural
    /// scrolling has it.
    Scroll {
        /// Across, in points.
        x: f32,
        /// Up and down, in points.
        y: f32,
    },
    /// It took the keyboard's focus.
    Focus,
    /// It lost the keyboard's focus.
    Blur,
    /// Accessibility set its value, as VoiceOver does of a field.
    SetValue {
        /// The value.
        value: String,
    },
    /// A field's text changed, as its user edited it.
    InputChanged {
        /// Its text now.
        text: String,
        /// The text's revision, one more at each of its user's edits,
        /// which a request that sets the field's text of this one gives
        /// back, so that the host sets it over no keys typed since.
        #[serde(default)]
        revision: u64,
    },
    /// Return pressed in a field.
    Submit {
        /// Its text.
        text: String,
        /// Whether Shift was held, as Shift-Return goes the other way.
        #[serde(default)]
        shift: bool,
        /// Whether Option was held, Alt elsewhere, as Option-Return opens
        /// in a split what Return opens in a tab.
        #[serde(default)]
        alt: bool,
    },
    /// A toggle or a switch clicked, or pressed by Space or Return: the
    /// state asked of it, the other than its render's.
    Toggle {
        /// Whether it is to be on.
        on: bool,
    },
    /// A field of steps' arrow key pressed: ↑ a step up, ↓ a step down.
    Step {
        /// Whether it is a step up.
        up: bool,
    },
    /// A slider's knob moved, by a drag, a press on its bar, a key or
    /// accessibility: each value that it takes on the way, and the last
    /// once more as the button goes up.
    Slide {
        /// The value, one of its steps or an end of its range.
        value: f64,
        /// Whether the move ended there, as the button went up, or a key
        /// moved it, rather than a drag under way.
        ended: bool,
    },
    /// A field that records a shortcut recorded one, as a config writes
    /// keys, as `cmd+shift+y`, or none as Delete took it away.
    Recorded {
        /// The keys, or none.
        #[serde(default)]
        keys: Option<String>,
    },
    /// A list's selection moved to an item, by a click or the keys; a view
    /// of tabs' tab chosen, by a click or the arrows; or a pop-up button's
    /// item chosen in its menu, which its next render gives.
    Select {
        /// The item's index.
        item: usize,
    },
    /// A pop-up button's menu highlighted one of its items, by the pointer
    /// or the arrows, or none, as the pointer left its items or the menu
    /// closed: so that its plugin may show what the item would do, as a
    /// font's preview, until the next.
    Highlight {
        /// The item's index, or none.
        #[serde(default)]
        item: Option<usize>,
    },
    /// A list's item chosen, by a double click or Return.
    Activate {
        /// The item's index.
        item: usize,
    },
    /// The host asks for a list's items from `first`, `count` of them, or
    /// as many as the list has, about the rows that show: the next render
    /// gives them.
    ListRange {
        /// The first item's index.
        first: usize,
        /// How many.
        count: usize,
    },
    /// A text of lines, as its layout's `lines` gives them, was cut, of
    /// more lines than they or of a word wider than its width, or shows
    /// whole again: as its layout first cuts it, and each time that
    /// changes.
    Cut {
        /// Whether it is cut.
        cut: bool,
    },
}

impl UiEventKind {
    /// Whether it is the user's act, a click, a choice or a key that
    /// submits, rather than a hover, a move or the typing of a field: what
    /// the user asks of the plugin, as a command run by hand.
    #[must_use]
    pub fn is_act(&self) -> bool {
        matches!(
            self,
            Self::Click
                | Self::DoubleClick
                | Self::MiddleClick
                | Self::ContextMenu
                | Self::Submit { .. }
                | Self::Toggle { .. }
                | Self::Step { .. }
                | Self::Slide { ended: true, .. }
                | Self::Select { .. }
                | Self::Activate { .. }
                | Self::SetValue { .. }
                | Self::Reorder { .. }
                | Self::DragEnd { .. }
                | Self::DropOnBar { .. }
                | Self::DropOnPane { .. }
                | Self::DropOutside { .. }
        )
    }
}

/// A node's border.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Border {
    /// Its color.
    pub color: Token,
    /// Its width, in points.
    pub width: f32,
}

/// A node's shadow: its box moved, blurred and filled with its color.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Shadow {
    /// Its color, of an opacity that makes it lighter.
    pub color: Token,
    /// How far right it is moved, in points.
    pub x: f32,
    /// How far down it is moved, in points.
    pub y: f32,
    /// How far its edge blurs, in points.
    pub blur: f32,
}

impl Default for Shadow {
    fn default() -> Self {
        Self {
            color: Token::from("shadow"),
            x: 0.0,
            y: 2.0,
            blur: 8.0,
        }
    }
}

/// The direction of a container's children.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Direction {
    /// Left to right.
    #[default]
    Row,
    /// Top to bottom.
    Column,
}

/// The room inside a node's four edges, in points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Edges {
    /// At the top.
    pub top: f32,
    /// At the right.
    pub right: f32,
    /// At the bottom.
    pub bottom: f32,
    /// At the left.
    pub left: f32,
}

impl Edges {
    /// The same room at every edge.
    pub fn all(points: f32) -> Self {
        Self {
            top: points,
            right: points,
            bottom: points,
            left: points,
        }
    }
}

/// A container's children's place across its direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Align {
    /// At the start, the top of a row, the left of a column.
    Start,
    /// In the middle.
    Center,
    /// At the end.
    End,
    /// Across the whole container.
    #[default]
    Stretch,
}

/// A container's children's place along its direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Justify {
    /// From the start.
    #[default]
    Start,
    /// In the middle.
    Center,
    /// To the end.
    End,
    /// The room left between them.
    SpaceBetween,
}

/// A node's width or height.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Length {
    /// Of its content.
    #[default]
    Auto,
    /// Of points.
    Points(f32),
    /// A fraction of its parent's, from 0 to 1.
    Fraction(f32),
    /// The height of the window's titlebar over its content's top, which a
    /// slot's view that runs under it leaves to the window's buttons, as
    /// the host gives it; 0 without one, as in full screen, and in a
    /// panel.
    Titlebar,
    /// The width of the room at the titlebar's left that the window's
    /// buttons take, as the host gives it, and, to a tab bar through the
    /// titlebar, a sidebar or a title, the plugins' titlebar buttons right
    /// after them too; 0 without them, as in full screen, and in a panel.
    Buttons,
}

impl Node {
    /// The most levels that a view tree nests, its root the first and a
    /// list's row its own, which the host takes: a deeper one it refuses,
    /// as it walks the trees recursively, on the main thread.
    pub const DEEPEST: usize = 64;

    /// Whether the tree nests [`Node::DEEPEST`] levels at most, which it
    /// tells without recursion, of a tree of any depth.
    pub fn nests_within_deepest(&self) -> bool {
        let mut left = vec![(self, 1)];
        while let Some((node, depth)) = left.pop() {
            if depth > Self::DEEPEST {
                return false;
            }
            left.extend(node.children.iter().map(|child| (child, depth + 1)));
            if let Kind::List(list) = &node.kind {
                left.push((&list.row, depth + 1));
            }
        }
        true
    }

    /// Makes every field of the tree that records a shortcut a plain one,
    /// as the host takes a tree of a plugin that is not one of Lokyr's own:
    /// a field that holds every key, the menus' too, while it has the
    /// keyboard, is theirs alone.
    pub fn plain_recorders(&mut self) {
        let mut left = vec![self];
        while let Some(node) = left.pop() {
            match &mut node.kind {
                Kind::Field(field) => field.records = false,
                Kind::List(list) => left.push(&mut list.row),
                _ => {}
            }
            left.extend(node.children.iter_mut());
        }
    }

    /// Whether the tree is a button of the titlebar's, as the host takes
    /// one: a button of an icon alone, one of the host's, [`ICONS`], but
    /// the ellipsis, the host's own button's, of no label nor children, of
    /// a key, and named by its tooltip or its label, which VoiceOver and
    /// the menu of the buttons that find no room tell, each a label, as
    /// [`crate::text::check_label`] tells; the reason where it is not.
    pub fn check_title_button(&self) -> Result<(), String> {
        let named =
            |text: &Option<String>| text.as_deref().is_some_and(|text| !text.trim().is_empty());
        match &self.kind {
            Kind::Button(button) if button.label.is_empty() && !button.icon.is_empty() => {
                if !is_icon(&button.icon) {
                    return Err(format!(
                        "a titlebar button's icon is one of the host's, not `{}`",
                        button.icon
                    ));
                }
                if button.icon == ELLIPSIS {
                    return Err("the ellipsis is the host's own titlebar button's icon".to_owned());
                }
            }
            _ => return Err("a titlebar button's view is a button of an icon alone".to_owned()),
        }
        for text in [&self.tooltip, &self.label].into_iter().flatten() {
            crate::text::check_label(text, "a titlebar button's name")
                .map_err(|error| error.message)?;
        }
        if !self.children.is_empty() {
            return Err("a titlebar button has no children".to_owned());
        }
        if self.key.is_none() {
            return Err("a titlebar button has a key".to_owned());
        }
        if !named(&self.tooltip) && !named(&self.label) {
            return Err("a titlebar button has a tooltip or a label that names it".to_owned());
        }
        Ok(())
    }

    /// A node of `kind`, without a key, of the default layout, and with no
    /// children.
    pub fn new(kind: Kind) -> Self {
        Self {
            key: None,
            kind,
            layout: Layout::default(),
            style: Style::default(),
            focusable: false,
            reorderable: false,
            carries: None,
            tooltip: None,
            label: None,
            role: None,
            children: Vec::new(),
        }
    }

    /// A container of `children`.
    pub fn container(children: Vec<Node>) -> Self {
        Self {
            children,
            ..Self::new(Kind::Container)
        }
    }

    /// A text.
    pub fn text(text: impl Into<String>) -> Self {
        Self::new(Kind::Text(text.into()))
    }

    /// An icon of the host's, by its name.
    pub fn icon(name: impl Into<String>) -> Self {
        Self::new(Kind::Icon(name.into()))
    }

    /// A shortcut of key caps, `keys` as the platform writes them, as `⇧⌘N`
    /// on macOS: [`crate::keys::macos_text`] writes a binding's so.
    pub fn keys(keys: impl Into<String>) -> Self {
        Self::new(Kind::Keys(keys.into()))
    }

    /// An empty state, as macOS's: its icon `icon` large, its title, and
    /// its line `line`, of as many lines as it needs, of the secondary
    /// text, down a column in the middle of the room that its parent gives
    /// it, as a search that finds nothing tells it.
    pub fn empty_state(
        icon: impl Into<String>,
        title: impl Into<String>,
        line: impl Into<String>,
    ) -> Self {
        let secondary = || Some(Token::from("text.secondary"));
        Node::container(vec![
            Node::icon(icon).style(Style {
                color: secondary(),
                font_size: Some(32.0),
                ..Style::default()
            }),
            Node::text(title).style(Style {
                font_weight: Some(FontWeight::Semibold),
                ..Style::default()
            }),
            Node::text(line)
                .style(Style {
                    color: secondary(),
                    text_size: Some(TextSize::Small),
                    ..Style::default()
                })
                .layout(Layout {
                    lines: Some(0),
                    ..Layout::default()
                }),
        ])
        .layout(Layout {
            direction: Direction::Column,
            gap: 6.0,
            justify: Justify::Center,
            align: Align::Center,
            width: Length::Fraction(1.0),
            grow: 1.0,
            padding: Edges::all(24.0),
            ..Layout::default()
        })
    }

    /// A callout of `tone`, as macOS's: a box tinted of its fill, its
    /// level's icon of its color at its left, and `text` beside it, of as
    /// many lines as it needs, across its parent, as a file that does not
    /// read or a value refused tells it.
    pub fn callout(tone: Tone, text: impl Into<String>) -> Self {
        let (fill, color) = tone.tokens();
        Node::container(vec![
            Node::icon(tone.icon()).style(Style {
                color: Some(Token::from(color)),
                ..Style::default()
            }),
            Node::text(text).layout(Layout {
                lines: Some(0),
                grow: 1.0,
                min_width: Length::Points(0.0),
                ..Layout::default()
            }),
        ])
        .layout(Layout {
            gap: 8.0,
            align: Align::Start,
            width: Length::Fraction(1.0),
            padding: Edges {
                top: 8.0,
                right: 10.0,
                bottom: 8.0,
                left: 10.0,
            },
            ..Layout::default()
        })
        .style(Style {
            background: Some(Token::from(fill)),
            radius: 8.0,
            ..Style::default()
        })
    }

    /// A tag of `tone`, as macOS's: `text`, small, in a capsule of its
    /// fill, of its color, as a plugin's state.
    pub fn tag(tone: Tone, text: impl Into<String>) -> Self {
        let (fill, color) = tone.tokens();
        Node::container(vec![Node::text(text).style(Style {
            color: Some(Token::from(color)),
            text_size: Some(TextSize::Small),
            ..Style::default()
        })])
        .layout(Layout {
            padding: Edges {
                top: 1.0,
                right: 7.0,
                bottom: 1.0,
                left: 7.0,
            },
            ..Layout::default()
        })
        .style(Style {
            background: Some(Token::from(fill)),
            // A capsule: the host keeps a radius within half the height.
            radius: 100.0,
            ..Style::default()
        })
    }

    /// A text field, of its placeholder; its key, which it needs, follows.
    pub fn field(placeholder: impl Into<String>) -> Self {
        Self::new(Kind::Field(Field {
            placeholder: placeholder.into(),
            text: None,
            stepped: false,
            records: false,
            search: false,
            size: Default::default(),
            disabled: false,
        }))
    }

    /// The node, a field, that records a shortcut, as [`Field::records`]
    /// has it; any other node as it is.
    #[must_use]
    pub fn records(mut self) -> Self {
        if let Kind::Field(field) = &mut self.kind {
            field.records = true;
        }
        self
    }

    /// The node, a field, of steps, as [`Field::stepped`] has it; any other
    /// node as it is.
    #[must_use]
    pub fn stepped(mut self) -> Self {
        if let Kind::Field(field) = &mut self.kind {
            field.stepped = true;
        }
        self
    }

    /// The node, a field, a search field, as [`Field::search`] has it; any
    /// other node as it is.
    #[must_use]
    pub fn search(mut self) -> Self {
        if let Kind::Field(field) = &mut self.kind {
            field.search = true;
        }
        self
    }

    /// The node, a button, of a link's look, as [`Button::link`] has it; any
    /// other node as it is.
    #[must_use]
    pub fn as_link(mut self) -> Self {
        if let Kind::Button(button) = &mut self.kind {
            button.link = true;
        }
        self
    }

    /// The node, a field, holding `text`, as [`Field::text`] has it; any
    /// other node as it is.
    #[must_use]
    pub fn holding(mut self, text: impl Into<String>) -> Self {
        if let Kind::Field(field) = &mut self.kind {
            field.text = Some(text.into());
        }
        self
    }

    /// A button of `label`; its key, which it needs, follows.
    pub fn button(label: impl Into<String>) -> Self {
        Self::new(Kind::Button(Button {
            label: label.into(),
            ..Button::default()
        }))
    }

    /// A button of the icon `name` alone, which its tooltip names; its
    /// key, which it needs, follows.
    pub fn icon_button(name: impl Into<String>) -> Self {
        Self::new(Kind::Button(Button {
            icon: name.into(),
            ..Button::default()
        }))
    }

    /// A toggle of the icon `name`, on or off; its key, which it needs,
    /// follows.
    pub fn toggle(name: impl Into<String>, on: bool) -> Self {
        Self::new(Kind::Toggle(Toggle {
            icon: name.into(),
            on,
            ..Toggle::default()
        }))
    }

    /// A switch of `label`, which may be empty, on or off; its key, which
    /// it needs, follows.
    pub fn switch(label: impl Into<String>, on: bool) -> Self {
        Self::new(Kind::Switch(Switch {
            label: label.into(),
            on,
            ..Switch::default()
        }))
    }

    /// A checkbox of `label`, which may be empty, on or off; its key, which
    /// it needs, follows.
    pub fn checkbox(label: impl Into<String>, on: bool) -> Self {
        Self::new(Kind::Checkbox(Checkbox {
            label: label.into(),
            on,
            ..Checkbox::default()
        }))
    }

    /// A group of radio buttons of `options`, of the option `chosen` if
    /// one is, in a column; its key, which it needs, follows.
    pub fn radios(options: Vec<RadioOption>, chosen: Option<usize>) -> Self {
        Self::new(Kind::Radios(Radios {
            options,
            chosen,
            ..Radios::default()
        }))
    }

    /// A pop-up button of `choices`, of the choice `chosen` if one is; its
    /// key, which it needs, follows.
    pub fn pop_up(choices: Vec<String>, chosen: Option<usize>) -> Self {
        Self::new(Kind::PopUp(PopUp {
            choices,
            chosen,
            ..PopUp::default()
        }))
    }

    /// A slider of `value`, along the range from `min` to `max`, of `step`,
    /// 0 for any value; its key, which it needs, follows.
    pub fn slider(value: f64, (min, max): (f64, f64), step: f64) -> Self {
        Self::new(Kind::Slider(Slider {
            value,
            min,
            max,
            step,
            ..Slider::default()
        }))
    }

    /// A group box of `rows`, down a column, as wide as its parent gives
    /// it room: its box, a rounded fill, and the hairlines between its
    /// rows, the host's.
    pub fn group(rows: Vec<Node>) -> Self {
        Self {
            children: rows,
            layout: Layout {
                direction: Direction::Column,
                width: Length::Fraction(1.0),
                ..Layout::default()
            },
            ..Self::new(Kind::Group)
        }
    }

    /// A view of `tabs`, of the tab `chosen`, whose page is `page`; its key,
    /// which it needs, follows.
    pub fn tabs(tabs: Vec<Tab>, chosen: usize, page: Node) -> Self {
        Self {
            children: vec![page],
            ..Self::new(Kind::Tabs(Tabs {
                tabs,
                chosen,
                distribution: Distribution::Fit,
                size: Default::default(),
            }))
        }
    }

    /// A line across its container.
    pub fn separator() -> Self {
        Self::new(Kind::Separator)
    }

    /// An image that the host keeps, by its id, within the room that its
    /// layout gives it.
    pub fn image(id: u64) -> Self {
        Self::new(Kind::Image(id))
    }

    /// A sample terminal in the colors of the theme `name`, within the room
    /// that its layout gives it.
    pub fn theme_preview(name: impl Into<String>) -> Self {
        Self::new(Kind::ThemePreview(name.into()))
    }

    /// A terminal's specimen of the theme in force, or of the theme of the
    /// part that it is within, [`Node::themed`], within the room that its
    /// layout gives it.
    pub fn terminal_specimen() -> Self {
        Self::new(Kind::TerminalSpecimen)
    }

    /// A container of `children` that the host draws in the theme `name`,
    /// whatever the window's theme.
    pub fn themed(name: impl Into<String>, children: Vec<Node>) -> Self {
        Self {
            children,
            ..Self::new(Kind::Themed(name.into()))
        }
    }

    /// A list of `count` items, of rows of `row`'s template, which gives
    /// `items` from `first`; its key, which it needs, follows.
    pub fn list(row: Node, count: usize, (first, items): (usize, Vec<ListItem>)) -> Self {
        Self::new(Kind::List(List {
            row: Box::new(row),
            count,
            first,
            items,
            row_height: None,
            menu: false,
            unselected: false,
        }))
    }

    /// A progress of `state`, as far as `value`, from 0 to 1, in `shape`.
    pub fn progress(shape: ProgressShape, state: ProgressState, value: f32) -> Self {
        Self::new(Kind::Progress(Progress {
            state,
            value,
            shape,
            ..Progress::default()
        }))
    }

    /// A container of `children` that scrolls them; its key, which it
    /// needs, follows.
    pub fn scroll(children: Vec<Node>) -> Self {
        Self {
            children,
            ..Self::new(Kind::Scroll)
        }
    }

    /// Room that grows.
    pub fn spacer() -> Self {
        let mut spacer = Self::new(Kind::Spacer);
        spacer.layout.grow = 1.0;
        spacer
    }

    /// The node with its key.
    #[must_use]
    pub fn key(mut self, key: impl Into<Key>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// The node with its layout.
    #[must_use]
    pub fn layout(mut self, layout: Layout) -> Self {
        self.layout = layout;
        self
    }

    /// The node with its style.
    #[must_use]
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// The node, taking the keyboard's focus.
    #[must_use]
    pub fn focusable(mut self) -> Self {
        self.focusable = true;
        self
    }

    /// The node, dragged among its siblings that are reorderable too.
    #[must_use]
    pub fn reorderable(mut self) -> Self {
        self.reorderable = true;
        self
    }

    /// The node, reorderable, carrying `tab` out of its bar as it is
    /// dragged out.
    #[must_use]
    pub fn carries(mut self, tab: TabId) -> Self {
        self.reorderable = true;
        self.carries = Some(tab);
        self
    }

    /// The node with its tooltip.
    #[must_use]
    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// The node of what accessibility calls it.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The node of what accessibility takes it for.
    #[must_use]
    pub fn role(mut self, role: Role) -> Self {
        self.role = Some(role);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A chain of containers `depth` levels deep, a text at its end, made
    /// without recursion.
    fn chain(depth: usize) -> Node {
        (1..depth).fold(Node::text("leaf"), |inner, _| Node::container(vec![inner]))
    }

    /// A slider of `value` from `min` to `max`, of `step`.
    fn slider(value: f64, (min, max): (f64, f64), step: f64) -> Slider {
        match Node::slider(value, (min, max), step).kind {
            Kind::Slider(slider) => slider,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_slider_takes_its_steps_and_its_ends_of_no_more_decimals_than_they_are_written_of() {
        let share = slider(0.3, (0.0, 1.0), 0.05);
        // 6 steps of 0.05 are 0.30000000000000004.
        for (asked, value) in [
            (0.31, 0.3),
            (0.324, 0.3),
            (0.326, 0.35),
            (0.7, 0.7),
            (0.99, 1.0),
            (-3.0, 0.0),
            (7.0, 1.0),
        ] {
            assert_eq!(share.nearest(asked), value, "{asked}");
        }
        // Its steps from its start, of its start's decimals too.
        let off = slider(0.1, (0.125, 1.0), 0.25);
        assert_eq!(off.nearest(0.4), 0.375);
        assert_eq!(off.nearest(0.2), 0.125);
        // A range that no whole number of steps fills ends at its end, not
        // at its last step.
        let uneven = slider(0.0, (0.0, 1.0), 0.3);
        assert_eq!(uneven.nearest(0.92), 0.9);
        assert_eq!(uneven.nearest(0.96), 1.0);
        assert_eq!(uneven.stepped(0.9, true), 1.0);
        assert_eq!(uneven.stepped(1.0, true), 1.0);
        // Of no step, any value within its range.
        let any = slider(0.0, (-1.0, 1.0), 0.0);
        assert_eq!(any.nearest(0.123_456), 0.123_456);
        assert_eq!(any.nearest(-2.0), -1.0);
    }

    #[test]
    fn a_slider_tells_a_value_s_place_along_its_range_and_the_value_of_a_place() {
        let slider = slider(10.0, (10.0, 30.0), 5.0);
        assert_eq!(slider.share(10.0), 0.0);
        assert_eq!(slider.share(15.0), 0.25);
        assert_eq!(slider.share(99.0), 1.0);
        assert_eq!(slider.share(-99.0), 0.0);
        assert_eq!(slider.at(0.0), 10.0);
        assert_eq!(slider.at(0.3), 15.0);
        assert_eq!(slider.at(0.4), 20.0);
        assert_eq!(slider.at(1.0), 30.0);
        // A key's step, which its ends hold.
        assert_eq!(slider.stepped(15.0, true), 20.0);
        assert_eq!(slider.stepped(15.0, false), 10.0);
        assert_eq!(slider.stepped(10.0, false), 10.0);
    }

    #[test]
    fn a_slider_is_a_control_of_its_defaults_which_its_json_leaves_out() {
        let node = Node::slider(0.5, (0.0, 1.0), 0.0).key("opacity");
        assert!(node.kind.is_control() && node.kind.takes_focus() && node.kind.holds_state());
        assert_eq!(node.kind.control_size(), Some(ControlSize::Regular));
        let mut disabled = node.kind.clone();
        if let Kind::Slider(slider) = &mut disabled {
            slider.disabled = true;
            slider.size = ControlSize::Mini;
        }
        assert!(disabled.disabled() && !disabled.takes_focus());
        assert_eq!(disabled.control_size(), Some(ControlSize::Mini));
        let json = |slider: &Slider| serde_json::to_value(slider).unwrap();
        let own = slider(0.5, (0.0, 1.0), 0.0);
        assert_eq!(
            json(&own),
            serde_json::json!({"value": 0.5, "min": 0.0, "max": 1.0, "disabled": false})
        );
        let full = Slider {
            step: 0.25,
            size: ControlSize::Small,
            disabled: true,
            ..own
        };
        assert_eq!(json(&full)["step"], 0.25);
        assert_eq!(json(&full)["size"], "small");
        for slider in [Slider::default(), full] {
            let read: Slider = serde_json::from_value(json(&slider)).unwrap();
            assert_eq!(read, slider);
        }
        let read: Slider = serde_json::from_str("{}").unwrap();
        assert_eq!(read, Slider::default());
        assert_eq!(
            (read.value, read.min, read.max, read.step),
            (0.0, 0.0, 1.0, 0.0)
        );
    }

    #[test]
    fn a_tree_s_depth_is_told_and_a_deep_one_dropped_without_recursion() {
        assert!(chain(Node::DEEPEST).nests_within_deepest());
        assert!(!chain(Node::DEEPEST + 1).nests_within_deepest());
        // A list's row is a level of its own.
        let list = |row: Node| Node::list(row, 0, (0, Vec::new()));
        assert!(!list(chain(Node::DEEPEST)).nests_within_deepest());
        assert!(list(chain(Node::DEEPEST - 1)).nests_within_deepest());
        // A million levels, told and dropped of no recursion.
        let deep = chain(1_000_000);
        assert!(!deep.nests_within_deepest());
        dismantle(deep);
    }

    #[test]
    fn a_titlebar_button_is_a_named_button_of_an_icon_alone() {
        let button = || Node::icon_button("circle").key("b");
        assert!(button().tooltip("Stay awake").check_title_button().is_ok());
        assert!(button().label("Stay awake").check_title_button().is_ok());
        // Unnamed, or of a blank name.
        assert!(button().check_title_button().is_err());
        assert!(button().tooltip("  ").check_title_button().is_err());
        // Of no key.
        let keyless = Node::icon_button("circle").tooltip("Stay awake");
        assert!(keyless.check_title_button().is_err());
        // Of a text, or of no icon.
        let worded = Node::button("Awake").key("b").tooltip("Stay awake");
        assert!(worded.check_title_button().is_err());
        let mut both = button().tooltip("Stay awake");
        if let Kind::Button(inner) = &mut both.kind {
            inner.label = "Awake".to_owned();
        }
        assert!(both.check_title_button().is_err());
        // Another kind, or a button of children.
        let icon = Node::icon("circle").key("b").tooltip("Stay awake");
        assert!(icon.check_title_button().is_err());
        let mut parent = button().tooltip("Stay awake");
        parent.children.push(Node::text("x"));
        assert!(parent.check_title_button().is_err());
        // An icon that the host has not, or the host's own ellipsis.
        let unknown = Node::icon_button("zzz").key("b").tooltip("Stay awake");
        assert!(unknown.check_title_button().unwrap_err().contains("`zzz`"));
        let more = Node::icon_button(ELLIPSIS).key("b").tooltip("More");
        assert!(more.check_title_button().unwrap_err().contains("ellipsis"));
        // A name that hides characters, or too long.
        assert!(
            button()
                .tooltip("Mo\u{200B}re")
                .check_title_button()
                .is_err()
        );
        let long = "x".repeat(crate::text::LONGEST_LABEL + 1);
        assert!(button().label(long.as_str()).check_title_button().is_err());
        assert!(ICONS.is_sorted() && is_icon("coffee") && !is_icon("Coffee"));
    }

    #[test]
    fn a_tree_crosses_the_boundary_as_it_is() {
        let tree = Node::container(vec![
            Node::icon("terminal")
                .key("icon")
                .focusable()
                .label("Terminal")
                .role(Role::Image),
            Node::text("~/Projects"),
            Node::spacer(),
        ])
        .layout(Layout {
            direction: Direction::Row,
            gap: 4.0,
            padding: Edges::all(2.0),
            ..Layout::default()
        })
        .style(Style {
            background: Some(Token::from("panel.bg")),
            border: Some(Border {
                color: Token::from("panel.border"),
                width: 1.0,
            }),
            radius: 6.0,
            shadow: Some(Shadow::default()),
            color: Some(Token::from("text.secondary")),
            clip: true,
            hides_indicator: true,
            holds_ring: true,
            hides_ring: true,
            text_size: Some(TextSize::Small),
            font_size: Some(12.5),
            font_weight: Some(FontWeight::Semibold),
            font_family: Some(FontFamily::Terminal),
            pointer: Some(PointerShape::PointingHand),
            opacity: Some(0.5),
            transition: Some(Transition::default()),
            hover: Some(Hover {
                background: Some(Token::from("tabs.hover.bg")),
                opacity: Some(1.0),
                ..Hover::default()
            }),
            parent_hover: Some(Hover {
                border: Some(Border {
                    color: Token::from("accent"),
                    width: 2.0,
                }),
                ..Hover::default()
            }),
            pressed: Some(Hover {
                color: Some(Token::from("tabs.active.fg")),
                ..Hover::default()
            }),
        });
        let json = serde_json::to_string(&tree).unwrap();
        assert_eq!(serde_json::from_str::<Node>(&json).unwrap(), tree);
        // A transition of its curve alone, of the default time.
        let style: Style =
            serde_json::from_str(r#"{"opacity":0.25,"transition":{"easing":"ease-in-out"}}"#)
                .unwrap();
        assert_eq!(style.opacity, Some(0.25));
        assert_eq!(
            style.transition,
            Some(Transition {
                duration: 0.2,
                easing: Easing::EaseInOut
            })
        );
        // A layout's properties left out take their defaults, and a style
        // left out the default style.
        let node: Node = serde_json::from_str(
            r#"{"key":null,"kind":"spacer","layout":{"grow":1.0},"children":[]}"#,
        )
        .unwrap();
        assert_eq!(node, Node::spacer());
        // A leaf without its layout and its children, as Luau's tables can
        // leave them out.
        let leaf: Node = serde_json::from_str(r#"{"key":null,"kind":{"text":"a"}}"#).unwrap();
        assert_eq!(leaf, Node::text("a"));
        // A field, of its placeholder or without it.
        let field: Node =
            serde_json::from_str(r#"{"key":"find","kind":{"field":{"placeholder":"Find"}}}"#)
                .unwrap();
        assert_eq!(field, Node::field("Find").key("find"));
        let field: Node = serde_json::from_str(r#"{"key":"find","kind":{"field":{}}}"#).unwrap();
        assert_eq!(field, Node::field("").key("find"));
        // A button, a toggle and a separator, of their properties left out
        // as their defaults; a tooltip.
        let button: Node = serde_json::from_str(
            r#"{"key":"add","kind":{"button":{"icon":"add"}},"tooltip":"New Tab"}"#,
        )
        .unwrap();
        assert_eq!(
            button,
            Node::icon_button("add").key("add").tooltip("New Tab")
        );
        let toggle: Node =
            serde_json::from_str(r#"{"key":"regex","kind":{"toggle":{"icon":"regex","on":true}}}"#)
                .unwrap();
        assert_eq!(toggle, Node::toggle("regex", true).key("regex"));
        // A switch of its label and state, of the regular size left out;
        // a small one, of its size; it presses, and takes the focus and a
        // control's click unless it is disabled.
        let switch: Node =
            serde_json::from_str(r#"{"key":"wrap","kind":{"switch":{"label":"Wrap","on":true}}}"#)
                .unwrap();
        assert_eq!(switch, Node::switch("Wrap", true).key("wrap"));
        assert_eq!(
            serde_json::to_string(&switch.kind).unwrap(),
            r#"{"switch":{"label":"Wrap","on":true,"disabled":false}}"#
        );
        let small: Kind =
            serde_json::from_str(r#"{"switch":{"size":"small","disabled":true}}"#).unwrap();
        assert_eq!(
            small,
            Kind::Switch(Switch {
                disabled: true,
                size: ControlSize::Small,
                ..Switch::default()
            })
        );
        assert!(switch.kind.presses() && switch.kind.takes_focus() && switch.kind.is_control());
        assert!(switch.kind.holds_state() && !switch.kind.disabled());
        assert!(small.disabled() && !small.takes_focus());
        // A checkbox presses as a switch does; a group of radio buttons of
        // its options, of no choice left out, takes the focus while one
        // can be chosen.
        let checkbox: Kind =
            serde_json::from_str(r#"{"checkbox":{"label":"Verify","on":true}}"#).unwrap();
        assert_eq!(checkbox, Node::checkbox("Verify", true).kind);
        assert!(checkbox.presses() && checkbox.is_control());
        // Mixed, of its key, which a checkbox that is not leaves out.
        let mixed: Kind = serde_json::from_str(r#"{"checkbox":{"mixed":true}}"#).unwrap();
        let Kind::Checkbox(some) = &mixed else {
            panic!("{mixed:?}");
        };
        assert!(some.mixed && !some.on);
        assert!(
            serde_json::to_string(&mixed)
                .unwrap()
                .contains(r#""mixed":true"#)
        );
        assert!(!serde_json::to_string(&checkbox).unwrap().contains("mixed"));
        let radios = Node::radios(vec![RadioOption::new("Daily")], None).kind;
        assert_eq!(
            serde_json::to_string(&radios).unwrap(),
            r#"{"radios":{"options":[{"label":"Daily"}],"disabled":false}}"#
        );
        assert!(radios.takes_focus() && !radios.presses() && radios.holds_state());
        let none = Node::radios(
            vec![RadioOption {
                label: "Off".to_owned(),
                disabled: true,
            }],
            None,
        )
        .kind;
        assert!(!none.takes_focus());
        // A pop-up button, of its choices and its choice, which a click opens
        // and does not press; its placeholder of no choice.
        let pop_up = Node::pop_up(vec!["SF Mono".to_owned(), "Menlo".to_owned()], Some(1)).kind;
        assert_eq!(
            serde_json::to_string(&pop_up).unwrap(),
            r#"{"pop-up":{"choices":["SF Mono","Menlo"],"chosen":1,"disabled":false}}"#
        );
        assert!(pop_up.takes_focus() && pop_up.is_control() && !pop_up.presses());
        assert!(pop_up.holds_state());
        let Kind::PopUp(fonts) = &pop_up else {
            panic!("{pop_up:?}");
        };
        assert_eq!(fonts.shown(), "Menlo");
        let unset: Kind = serde_json::from_str(
            r#"{"pop-up":{"choices":["SF Mono"],"placeholder":"Unset","size":"small","disabled":true}}"#,
        )
        .unwrap();
        let Kind::PopUp(unset_pop_up) = &unset else {
            panic!("{unset:?}");
        };
        assert_eq!(unset_pop_up.shown(), "Unset");
        assert_eq!(unset.control_size(), Some(ControlSize::Small));
        assert!(unset.disabled() && !unset.takes_focus());
        // A shortcut of key caps, of its keys as macOS writes them; a
        // button's label of key caps.
        assert_eq!(
            serde_json::to_string(&Node::keys("⇧⌘P").kind).unwrap(),
            r#"{"keys":"⇧⌘P"}"#
        );
        let caps: Kind =
            serde_json::from_str(r#"{"button":{"label":"⌘K","keycaps":true}}"#).unwrap();
        assert!(matches!(&caps, Kind::Button(button) if button.keycaps));
        // The tones' tokens and icons, a callout's and a tag's.
        assert_eq!(
            Tone::Error.tokens(),
            ("callout.error.bg", "callout.error.fg")
        );
        assert_eq!(
            (Tone::Warning.icon(), Tone::Neutral.tokens().0),
            ("warning", "button.bg")
        );
        let callout = Node::callout(Tone::Success, "Saved");
        assert_eq!(
            callout.style.background,
            Some(Token::from("callout.success.bg"))
        );
        assert_eq!(callout.children[0].kind, Kind::Icon("check".to_owned()));
        let tag = Node::tag(Tone::Info, "Replaced");
        assert_eq!(
            tag.children[0].style.color,
            Some(Token::from("callout.info.fg"))
        );
        let empty = Node::empty_state("search", "No match", "Try other words.");
        assert_eq!(empty.children.len(), 3);
        let separator: Node = serde_json::from_str(r#"{"key":null,"kind":"separator"}"#).unwrap();
        assert_eq!(separator, Node::separator());
        // A list, of its window of items and its row's template; a scroll
        // area.
        let list: Node = serde_json::from_str(concat!(
            r#"{"key":"rows","kind":{"list":{"row":{"key":null,"kind":{"text":""}},"#,
            r#""count":100000,"first":20,"items":[{"texts":["row 20"]}],"row-height":22.0}}}"#
        ))
        .unwrap();
        let mut expected = Node::list(
            Node::text(""),
            100_000,
            (
                20,
                vec![ListItem {
                    texts: vec!["row 20".to_owned()],
                    ..ListItem::default()
                }],
            ),
        )
        .key("rows");
        if let Kind::List(list) = &mut expected.kind {
            list.row_height = Some(22.0);
        }
        assert_eq!(list, expected);
        let scroll: Node =
            serde_json::from_str(r#"{"key":"area","kind":"scroll","children":[]}"#).unwrap();
        assert_eq!(scroll, Node::scroll(vec![]).key("area"));
        // A progress, of its properties left out as their defaults.
        let ring: Node = serde_json::from_str(
            r#"{"key":null,"kind":{"progress":{"state":"indeterminate","shape":"ring","period":0.7}}}"#,
        )
        .unwrap();
        let mut expected = Node::progress(ProgressShape::Ring, ProgressState::Indeterminate, 0.0);
        if let Kind::Progress(progress) = &mut expected.kind {
            progress.period = Some(0.7);
        }
        assert_eq!(ring, expected);
        let bar: Node =
            serde_json::from_str(r#"{"key":null,"kind":{"progress":{"value":0.4,"radius":0.0}}}"#)
                .unwrap();
        let Kind::Progress(bar) = bar.kind else {
            panic!("no progress");
        };
        assert_eq!(
            (
                bar.state,
                bar.shape,
                bar.value,
                bar.radius,
                bar.thickness,
                bar.segment
            ),
            (
                ProgressState::Normal,
                ProgressShape::Bar,
                0.4,
                Some(0.0),
                2.0,
                0.3
            )
        );
        // A view of tabs, of its page.
        let tabs: Node = serde_json::from_str(concat!(
            r#"{"key":"settings","kind":{"tabs":{"tabs":[{"label":"General"},"#,
            r#"{"label":"Keys","icon":"terminal","disabled":true}],"chosen":0}},"#,
            r#""children":[{"key":null,"kind":{"text":"page"}}]}"#
        ))
        .unwrap();
        let expected = Node::tabs(
            vec![
                Tab::new("General"),
                Tab {
                    icon: "terminal".to_owned(),
                    disabled: true,
                    ..Tab::new("Keys")
                },
            ],
            0,
            Node::text("page"),
        )
        .key("settings");
        assert_eq!(tabs, expected);
        assert!(tabs.kind.holds_state() && tabs.kind.is_control() && tabs.kind.has_children());
        assert!(tabs.kind.takes_focus());
        let all_disabled = Kind::Tabs(Tabs {
            tabs: vec![Tab {
                disabled: true,
                ..Tab::new("Off")
            }],
            chosen: 0,
            distribution: Distribution::Fit,
            size: Default::default(),
        });
        let filled: Tabs =
            serde_json::from_str(r#"{"tabs":[],"distribution":"fill-proportionally"}"#).unwrap();
        assert_eq!(filled.distribution, Distribution::FillProportionally);
        assert!(!all_disabled.takes_focus());
        let events = [
            UiEventKind::DoubleClick,
            UiEventKind::DragMove { x: 12.0, y: -1.5 },
            UiEventKind::Reorder { index: 2 },
            UiEventKind::DropOnBar {
                window: WindowId(3),
                index: 1,
            },
            UiEventKind::DropOnPane {
                pane: PaneId(4),
                edge: Edge::Bottom,
            },
            UiEventKind::DropOutside { x: 640.0, y: -20.5 },
            UiEventKind::SetValue {
                value: "main".to_owned(),
            },
            UiEventKind::InputChanged {
                text: "ma".to_owned(),
                revision: 2,
            },
            UiEventKind::Submit {
                text: "main".to_owned(),
                shift: true,
                alt: false,
            },
            UiEventKind::Toggle { on: true },
            UiEventKind::Slide {
                value: 0.35,
                ended: false,
            },
            UiEventKind::Select { item: 3 },
            UiEventKind::Highlight { item: Some(2) },
            UiEventKind::Highlight { item: None },
            UiEventKind::Activate { item: 3 },
            UiEventKind::ListRange {
                first: 10,
                count: 105,
            },
            UiEventKind::Cut { cut: true },
        ];
        let json = serde_json::to_string(&events).unwrap();
        assert_eq!(
            json,
            concat!(
                r#"[{"kind":"double-click"},{"kind":"drag-move","x":12.0,"y":-1.5},"#,
                r#"{"kind":"reorder","index":2},"#,
                r#"{"kind":"drop-on-bar","window":3,"index":1},"#,
                r#"{"kind":"drop-on-pane","pane":4,"edge":"bottom"},"#,
                r#"{"kind":"drop-outside","x":640.0,"y":-20.5},"#,
                r#"{"kind":"set-value","value":"main"},{"kind":"input-changed","text":"ma","revision":2},"#,
                r#"{"kind":"submit","text":"main","shift":true,"alt":false},{"kind":"toggle","on":true},"#,
                r#"{"kind":"slide","value":0.35,"ended":false},"#,
                r#"{"kind":"select","item":3},{"kind":"highlight","item":2},"#,
                r#"{"kind":"highlight","item":null},{"kind":"activate","item":3},"#,
                r#"{"kind":"list-range","first":10,"count":105},{"kind":"cut","cut":true}]"#
            )
        );
        assert_eq!(
            serde_json::from_str::<Vec<UiEventKind>>(&json).unwrap(),
            events
        );
    }

    #[test]
    fn a_node_that_carries_a_tab_is_reorderable_and_crosses_of_the_tab_s_id() {
        let tab = Node::container(vec![]).key("tab-4").carries(TabId(4));
        assert!(tab.reorderable);
        let json = serde_json::to_value(&tab).unwrap();
        assert_eq!(json["carries"], serde_json::json!(4));
        assert_eq!(serde_json::from_value::<Node>(json).unwrap(), tab);
        // A node of no `carries` carries none.
        let mut plain = serde_json::to_value(Node::container(vec![]).key("x")).unwrap();
        plain.as_object_mut().unwrap().remove("carries");
        assert_eq!(serde_json::from_value::<Node>(plain).unwrap().carries, None);
    }
}
