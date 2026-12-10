//! The tab bar: a window's tabs, each of its title, its color, the keys
//! that select it and its close button, and the button of a new tab, of
//! the theme's tokens, across the window or down a column; and its config,
//! of `[plugins.tabs]`.
//!
//! Its looks, after macOS's tabs and the terminal's own colors:
//!
//! - `standard` and `unified`: the tabs side by side in a rounded track, of
//!   equal widths, each its title and its keys in its middle, the active
//!   one a pill over the track, raised of a border and a shadow in
//!   `standard`, of its background alone in `unified`, where the one border
//!   that shows is a program's progress round the tab; the button of a new
//!   tab a circle past the track. `standard` puts them in a strip
//!   below the titlebar, or at the window's bottom; `unified`, in the
//!   titlebar, after the window's shortcut.
//! - `seamless`: the tabs as cells of the bar's whole height, a line
//!   between two, the active one of no background, the window's showing
//!   through it as it does through the terminal, translucent and blurred
//!   as the config makes it, open to the terminal below it, and the others
//!   darker, of a veil, over a line; its title in its middle, its color and
//!   its keys at its end, and the button of a new tab a cell of its own.
//! - Down a column: a row each, its title at its start and its keys at its
//!   end, the active one raised, of rounded corners and a border in
//!   `standard`, a stadium's round ends of its background alone in
//!   `unified`, or of the window's background in
//!   `seamless`, the rest of the column under the veil; the button of a new
//!   tab a row of its sign in its middle, and a line along the column's
//!   edge by the panes. On the left, in `unified` and `seamless`, the
//!   column runs up through the titlebar, as macOS's sidebars: the window's
//!   buttons over its top, and the window's keys after them.
//!
//! A tab's background lightens under the pointer and darkens as it is
//! pressed, which the host draws and fades, with no render; its close
//! button shows at its start under the pointer over the tab, as the config
//! says.
//!
//! A group of tabs shows as a pill of its name and its color before its
//! tabs, which take a tint of its color but the active one; a folded
//! group, its pill alone, of the count of its tabs; down a column, a row of
//! its color's dot and its name. A click on it folds or unfolds it; a tab
//! dropped right after it, between two of its tabs or after its last joins
//! it, and one dropped elsewhere leaves it.

use std::collections::BTreeMap;

use lokyr_plugin_sdk::host::{
    AgentState, BarPlace, COLUMN_WIDTHS, Color, GroupId, GroupInfo, TabId, TabInfo, TabProgress,
};
use lokyr_plugin_sdk::message::Data;
use lokyr_plugin_sdk::view::{
    Align, Border, Direction, Easing, Edges, FontWeight, Hover, Justify, Kind, Layout, Length,
    Node, PointerShape, Progress, ProgressShape, ProgressState, Shadow, Style, Token, Transition,
};

/// Where the bar goes, of the config's `position`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Position {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

/// The bar's look, of the config's `style`: `Standard`, below a titlebar of
/// the window's title; `Unified` and `Seamless`, in the titlebar at the top,
/// `Seamless` of the terminal's colors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Look {
    Standard,
    #[default]
    Unified,
    Seamless,
}

/// When a tab shows its close button, of the config's `close-button`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum CloseButton {
    Always,
    #[default]
    Hover,
    Never,
}

/// The bar's config, of `[plugins.tabs]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Settings {
    pub(crate) position: Position,
    pub(crate) look: Look,
    pub(crate) hide_when_single: bool,
    pub(crate) show_index: bool,
    pub(crate) close_button: CloseButton,
    /// The column's width, in points, on the left or the right.
    pub(crate) column_width: f32,
    /// Whether Control-Tab steps through the tabs in the order of their
    /// use, rather than in their own.
    pub(crate) control_tab_recent: bool,
    /// How many seconds a closed tab is kept to give back, 0 for none.
    pub(crate) reopen_seconds: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            position: Position::Top,
            look: Look::Unified,
            hide_when_single: true,
            show_index: true,
            close_button: CloseButton::Hover,
            column_width: 200.0,
            control_tab_recent: true,
            reopen_seconds: 10,
        }
    }
}

impl Settings {
    /// The settings of `config`, its section, which the host checked
    /// against the schema and gave its defaults.
    pub(crate) fn of(config: &Data) -> Self {
        let mut settings = Self::default();
        let Data::Map(config) = config else {
            return settings;
        };
        let text = |name: &str| match config.get(name) {
            Some(Data::Text(text)) => Some(text.as_str()),
            _ => None,
        };
        let flag = |name: &str, default: bool| match config.get(name) {
            Some(Data::Boolean(value)) => *value,
            _ => default,
        };
        settings.position = match text("position") {
            Some("bottom") => Position::Bottom,
            Some("left") => Position::Left,
            Some("right") => Position::Right,
            _ => Position::Top,
        };
        settings.look = match text("style") {
            Some("standard") => Look::Standard,
            Some("seamless") => Look::Seamless,
            _ => Look::Unified,
        };
        settings.close_button = match text("close-button") {
            Some("always") => CloseButton::Always,
            Some("never") => CloseButton::Never,
            _ => CloseButton::Hover,
        };
        settings.control_tab_recent = text("control-tab") != Some("order");
        settings.reopen_seconds = match config.get("reopen-seconds") {
            Some(Data::Integer(seconds)) => u32::try_from(*seconds).unwrap_or(0).min(86_400),
            _ => settings.reopen_seconds,
        };
        settings.hide_when_single = flag("hide-when-single", true);
        settings.show_index = flag("show-index", true);
        settings.column_width = match config.get("column-width") {
            Some(Data::Number(width)) => *width as f32,
            Some(Data::Integer(width)) => *width as f32,
            _ => settings.column_width,
        };
        settings
    }

    /// The bar's place: at the top in the titlebar, of a unified or a
    /// seamless look, or below it, of a standard one; at the bottom; or down a
    /// column of `width` points, the user's drag's, or the config's, on the
    /// left through the titlebar, as a sidebar, but of a standard look.
    pub(crate) fn place(&self, width: Option<f32>) -> BarPlace {
        let (narrowest, widest) = COLUMN_WIDTHS;
        let width = width.unwrap_or(self.column_width).clamp(narrowest, widest);
        match (self.position, self.look) {
            (Position::Top, Look::Standard) => BarPlace::BelowTitlebar,
            (Position::Top, _) => BarPlace::Titlebar,
            (Position::Bottom, _) => BarPlace::Bottom,
            (Position::Left, Look::Standard) => BarPlace::Left { width },
            (Position::Left, _) => BarPlace::Sidebar { width },
            (Position::Right, _) => BarPlace::Right { width },
        }
    }

    /// Whether the bar goes down a column.
    fn column(&self) -> bool {
        matches!(self.position, Position::Left | Position::Right)
    }
}

/// The key of the node of tab `id`.
pub(crate) fn tab_key(id: u64) -> String {
    format!("tab-{id}")
}

/// The key of the pill of group `id`.
pub(crate) fn group_key(id: u64) -> String {
    format!("group-{id}")
}

/// The key of the close button of tab `id`.
pub(crate) fn close_key(id: u64) -> String {
    format!("close-{id}")
}

/// The key of the button of a new tab.
pub(crate) const NEW_KEY: &str = "new";

/// The key of a column's rows, which scroll.
pub(crate) const ROWS_KEY: &str = "rows";

/// The key of the tabs across the bar, which scroll past their least
/// widths.
pub(crate) const TRACK_KEY: &str = "track";

/// The key of a single tab's title in the titlebar.
pub(crate) const TITLE_KEY: &str = "title";

/// A tab's least width across the bar, in points, as a pill and as a
/// cell: of its close button, its room that balances it, its paddings, and
/// a few of its title's letters.
const LEAST_PILL: f32 = 120.0;
const LEAST_CELL: f32 = 120.0;

/// How long a tab's hover and press fade, in seconds.
const FADE: f32 = 0.15;

/// A pill's height, in points: a tab's, across a bar of the standard or the
/// unified look.
const PILL: f32 = 24.0;

/// The width of a pinned tab in a bar across the window, in points: its
/// pin and its title's first letters.
const PINNED: f32 = 56.0;

/// The thickness of a tab's outline of its program's progress, in points.
const OUTLINE: f32 = 2.0;

/// The side of the spinner of a program that runs, in points, and of a
/// single tab's ring of its program's progress.
const SPINNER: f32 = 10.0;

/// The thickness of a single tab's ring of its program's progress, in
/// points.
const RING_LINE: f32 = 2.0;

/// The room between the track's edge and its pills, and between two, in
/// points.
const INSET: f32 = 2.0;

/// The room around the track in a strip, above it and below it, in points.
const MARGIN: f32 = 6.0;

/// The room of a tab's close button, and of its balance at its other end,
/// which keeps its title in its middle, in points: its icon a little
/// smaller than a text's line.
const BUTTON: f32 = 14.0;

/// A seamless bar's height across the bottom, and at the top where the
/// window has no titlebar, as in full screen, in points; in the titlebar,
/// the titlebar's.
const CELL: f32 = 30.0;

/// The width of a seamless bar's cell of a new tab, in points.
const NEW_CELL: f32 = 32.0;

/// A row's height down a column, in points.
const ROW: f32 = 28.0;

/// The token of the veil that darkens the window's background in the
/// seamless look, under its tabs but the active one.
const VEIL: &str = "tabs.seamless.veil";

/// A tab as the bar shows it: its own, its title, or `Tab N` of none, and
/// the keys that select it, as the config shows them.
struct Shown<'a> {
    tab: &'a TabInfo,
    title: String,
    keys: Option<&'a str>,
    /// The group that it is in, which tints it.
    group: Option<&'a GroupInfo>,
}

/// The bar's own texts, in the language that the app shows, of the
/// plugin's catalogs: the button of a new tab's label and tooltip, a tab's
/// close button's label, and the titles of the tabs of none, by their
/// numbers; English's by default.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BarTexts {
    pub(crate) new_tab: String,
    pub(crate) close_tab: String,
    pub(crate) untitled: BTreeMap<usize, String>,
    pub(crate) marks: MarkTexts,
    /// What accessibility calls a pinned tab's pin.
    pub(crate) pinned: String,
    /// What accessibility calls a group of no name.
    pub(crate) group: String,
}

impl Default for BarTexts {
    fn default() -> Self {
        Self {
            new_tab: "New Tab".to_owned(),
            close_tab: "Close Tab".to_owned(),
            untitled: BTreeMap::new(),
            marks: MarkTexts::default(),
            pinned: "Pinned".to_owned(),
            group: "Group".to_owned(),
        }
    }
}

/// What accessibility calls a tab's marks: the output that came while it
/// did not show, its bell, a program that runs, the protected input, its
/// agent's states, the broadcast and a read-only pane; English's by
/// default.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MarkTexts {
    pub(crate) activity: String,
    pub(crate) bell: String,
    pub(crate) running: String,
    pub(crate) secure: String,
    pub(crate) working: String,
    pub(crate) waiting: String,
    pub(crate) error: String,
    pub(crate) done: String,
    pub(crate) broadcast: String,
    pub(crate) read_only: String,
}

impl Default for MarkTexts {
    fn default() -> Self {
        Self {
            activity: "New Output".to_owned(),
            bell: "Bell".to_owned(),
            running: "Running".to_owned(),
            secure: "Secure Keyboard Entry".to_owned(),
            working: "Agent Working".to_owned(),
            waiting: "Agent Waiting".to_owned(),
            error: "Agent Failed".to_owned(),
            done: "Agent Done".to_owned(),
            broadcast: "Broadcasting Input".to_owned(),
            read_only: "Read-Only".to_owned(),
        }
    }
}

impl BarTexts {
    /// The title of the tab of `number`, from 1, of none of its own.
    fn untitled(&self, number: usize) -> String {
        self.untitled
            .get(&number)
            .cloned()
            .unwrap_or_else(|| format!("Tab {number}"))
    }
}

/// The bar's look and its texts, which its parts take.
type BarOf<'a> = (&'a Settings, &'a BarTexts);

/// What a bar shows of its window: the keys that bring it forward, which a
/// bar in the titlebar shows after the window's buttons; its title as the
/// system's titlebar would show it, which a single tab's title in the
/// titlebar shows in its place; and whether it lost the focus, which dims
/// that title as the system dims its own.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct WindowOf<'a> {
    pub(crate) keys: Option<&'a str>,
    pub(crate) title: Option<&'a str>,
    pub(crate) inactive: bool,
}

/// The bar of `tabs`, as [`bar_with`] gives it, of English's texts.
#[cfg(test)]
pub(crate) fn bar(
    tabs: &[TabInfo],
    keys: &[Option<String>],
    window: Option<&str>,
    settings: &Settings,
) -> Option<Node> {
    let window = WindowOf {
        keys: window,
        ..WindowOf::default()
    };
    bar_with(tabs, &[], keys, window, (settings, &BarTexts::default()))
}

/// The bar of `tabs`, a window's, each of the keys that select it of
/// `keys`, and of what it shows of its window, `window`, as `settings` lay
/// it out, of `texts`; of one tab while the config hides the bar then, its
/// title, which goes in the titlebar, as [`titled`] tells, the window's
/// own as the system's would show it; `None` of no tabs.
pub(crate) fn bar_with(
    tabs: &[TabInfo],
    groups: &[GroupInfo],
    keys: &[Option<String>],
    window_of: WindowOf<'_>,
    (settings, texts): BarOf<'_>,
) -> Option<Node> {
    if tabs.is_empty() {
        return None;
    }
    let window = window_of.keys;
    if titled(tabs.len(), settings) {
        let tab = &tabs[0];
        let shown = Shown {
            tab,
            title: match window_of.title {
                Some(title) if !title.is_empty() => title.to_owned(),
                _ if tab.title.is_empty() => texts.untitled(1),
                _ => tab.title.clone(),
            },
            keys: None,
            group: None,
        };
        return Some(told(title(&shown, texts, window_of.inactive), shown.tab));
    }
    let shown: Vec<Shown<'_>> = tabs
        .iter()
        .enumerate()
        .map(|(at, tab)| Shown {
            tab,
            title: if tab.title.is_empty() {
                texts.untitled(at + 1)
            } else {
                tab.title.clone()
            },
            keys: keys
                .get(at)
                .and_then(Option::as_deref)
                .filter(|_| settings.show_index),
            group: tab
                .group
                .and_then(|id| groups.iter().find(|group| group.id == id)),
        })
        .collect();
    let window = window.filter(|_| {
        matches!(
            settings.place(None),
            BarPlace::Titlebar | BarPlace::Sidebar { .. }
        )
    });
    Some(match settings.look {
        _ if settings.column() => column(&shown, window, (settings, texts)),
        Look::Seamless => cells(&shown, window, (settings, texts)),
        Look::Standard | Look::Unified => pills(&shown, window, (settings, texts)),
    })
}

/// Whether a window of `count` tabs shows its title in its titlebar, in
/// place of its bar, as `settings` hide the bar of a single tab: its place
/// then [`BarPlace::Title`].
pub(crate) fn titled(count: usize, settings: &Settings) -> bool {
    count == 1 && settings.hide_when_single
}

/// The title of a window of a single tab, across its titlebar in place of
/// the window's own: the tab's marks and its title in the titlebar's
/// middle, between the room of the window's buttons on either side, so
/// that it stands in the window's middle, as the system's title does, of
/// its look: bold, of the text's colour, dimmed where the window is
/// `inactive`.
fn title(tab: &Shown<'_>, texts: &BarTexts, inactive: bool) -> Node {
    let mut middle = marks(tab.tab, &texts.marks, ProgressAt::Ring);
    // The title of the system title's look, its marks of their own.
    middle.push(Node::text(tab.title.as_str()).style(Style {
        color: Some(Token::from(if inactive {
            "text.secondary"
        } else {
            "text"
        })),
        font_weight: Some(FontWeight::Bold),
        ..Style::default()
    }));
    let middle = Node::container(middle)
        .layout(Layout {
            gap: 6.0,
            align: Align::Center,
            justify: Justify::Center,
            width: Length::Points(0.0),
            grow: 1.0,
            ..Layout::default()
        })
        .style(Style {
            clip: true,
            ..Style::default()
        });
    let side = || {
        Node::container(vec![]).layout(Layout {
            width: Length::Buttons,
            min_width: Length::Buttons,
            ..Layout::default()
        })
    };
    Node::container(vec![side(), middle, side()])
        .key(TITLE_KEY)
        .label(tab.title.as_str())
        .layout(Layout {
            align: Align::Center,
            grow: 1.0,
            ..Layout::default()
        })
}

/// A bar of the standard or the unified look: its pills in their track,
/// and the button of a new tab; in a strip of a line by the panes, or in
/// the titlebar, after the window's keys.
fn pills(tabs: &[Shown<'_>], window: Option<&str>, (settings, texts): BarOf<'_>) -> Node {
    // Of the row's room, which scrolls past its tabs' least widths.
    let track = Node::scroll(
        items(tabs)
            .into_iter()
            .map(|item| match item {
                Item::Group(group, count) => keyed_group(badge(group, count, PILL), group, texts),
                Item::Tab(tab) => tip(pill(tab, (settings, texts)), tab),
            })
            .collect(),
    )
    .key(TRACK_KEY)
    .layout(Layout {
        gap: INSET,
        padding: Edges::all(INSET),
        align: Align::Stretch,
        width: Length::Points(0.0),
        grow: 1.0,
        ..Layout::default()
    })
    .style(Style {
        background: Some(Token::from("tabs.track.bg")),
        radius: PILL / 2.0 + INSET,
        hides_indicator: true,
        ..Style::default()
    });
    let mut children = Vec::new();
    if let Some(keys) = window {
        children.push(secondary(keys));
    }
    children.push(track);
    children.push(new_circle(texts));
    let row = Node::container(children).layout(Layout {
        gap: 8.0,
        align: Align::Center,
        padding: Edges {
            top: MARGIN,
            right: 8.0,
            bottom: MARGIN,
            left: 8.0,
        },
        grow: 1.0,
        ..Layout::default()
    });
    // In the titlebar, over its own background, the track in its middle.
    if settings.place(None) == BarPlace::Titlebar {
        return row;
    }
    let children = match settings.position {
        Position::Bottom => vec![Node::separator(), row],
        _ => vec![row, Node::separator()],
    };
    Node::container(children)
        .layout(Layout {
            direction: Direction::Column,
            align: Align::Stretch,
            grow: 1.0,
            ..Layout::default()
        })
        .style(Style {
            background: Some(Token::from("tabs.bar.bg")),
            ..Style::default()
        })
}

/// The pill of `tab`: its title and its keys in its middle, its close
/// button at its start; the active one raised over the track.
fn pill(tab: &Shown<'_>, (settings, texts): BarOf<'_>) -> Node {
    let pinned = tab.tab.pinned;
    let mut middle = Vec::new();
    if pinned {
        middle.push(pin(texts));
    } else {
        middle.extend(dot(tab.tab.color));
    }
    middle.extend(narrow_marks(tab.tab, &texts.marks));
    middle.push(Node::text(short_title(tab).as_str()));
    if !pinned {
        middle.extend(tab.keys.map(keys));
    }
    let middle = Node::container(middle)
        .layout(Layout {
            gap: 6.0,
            align: Align::Center,
            justify: Justify::Center,
            width: Length::Points(0.0),
            grow: 1.0,
            ..Layout::default()
        })
        .style(Style {
            clip: true,
            ..Style::default()
        });
    let active = tab.tab.active;
    let style = if active {
        raised_in(settings.look)
    } else {
        Style {
            background: tint(tab.group),
            color: Some(Token::from("tabs.inactive.fg")),
            ..Style::default()
        }
    };
    let ends = settings.close_button != CloseButton::Never && !pinned;
    let mut children = if ends {
        vec![
            close_button(tab.tab.id.0, settings.close_button, texts),
            middle,
            balance(),
        ]
    } else {
        vec![middle]
    };
    children.extend(outline(tab.tab));
    let (width, least, grow) = if pinned {
        (PINNED, PINNED, 0.0)
    } else {
        (0.0, LEAST_PILL, 1.0)
    };
    pinned_label(
        Node::container(children)
            .key(tab_key(tab.tab.id.0).as_str())
            .carries(tab.tab.id)
            .layout(Layout {
                gap: 4.0,
                align: Align::Center,
                padding: Edges {
                    top: 0.0,
                    right: 6.0,
                    bottom: 0.0,
                    left: 6.0,
                },
                width: Length::Points(width),
                min_width: Length::Points(least),
                height: Length::Points(PILL),
                grow,
                ..Layout::default()
            })
            .style(tab_style(style, PILL / 2.0, active)),
        tab,
    )
}

/// A pinned tab's pin, of `texts`' label to accessibility.
fn pin(texts: &BarTexts) -> Node {
    Node::icon("pinned").label(texts.pinned.as_str())
}

/// The title that `tab` shows: its whole title, or of a pinned tab, the
/// first letters of its title's first two words, or a word's first two.
fn short_title(tab: &Shown<'_>) -> String {
    if !tab.tab.pinned {
        return tab.title.clone();
    }
    let words: Vec<&str> = tab
        .title
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    match words.as_slice() {
        [] => tab.title.chars().take(2).collect(),
        [word] => word.chars().take(2).collect(),
        [first, second, ..] => first
            .chars()
            .take(1)
            .chain(second.chars().take(1))
            .collect(),
    }
}

/// `node`, of a pinned `tab`, of its whole title as its label to
/// accessibility, in place of the first letters that it shows.
fn pinned_label(node: Node, tab: &Shown<'_>) -> Node {
    if tab.tab.pinned {
        node.label(tab.title.as_str())
    } else {
        node
    }
}

/// A bar of the seamless look: its cells of the bar's height, a line
/// between two, the active one of the window's background and open to the
/// terminal, the others under the veil and over a line, at the bar's bottom
/// at the top and at its top at the bottom; after the window's keys in the
/// titlebar, of the titlebar's background and of no line, as the room of
/// the window's buttons is. The bar draws no background of its own.
fn cells(tabs: &[Shown<'_>], window: Option<&str>, (settings, texts): BarOf<'_>) -> Node {
    let top = settings.position != Position::Bottom;
    let mut children = Vec::new();
    if let Some(keys) = window {
        let content = Node::container(vec![secondary(keys)]).layout(Layout {
            align: Align::Center,
            padding: Edges {
                top: 0.0,
                right: 8.0,
                bottom: 0.0,
                left: 4.0,
            },
            grow: 1.0,
            ..Layout::default()
        });
        children.push(lined(content, top, false, Layout::default()));
        children.push(Node::separator());
    }
    // The cells, a line between two, of the room left, which scrolls past
    // their least widths.
    let mut strip = Vec::new();
    for (at, item) in items(tabs).into_iter().enumerate() {
        if at > 0 {
            strip.push(Node::separator());
        }
        strip.push(match item {
            Item::Group(group, count) => {
                let content = Node::container(vec![badge(group, count, BADGE)]).layout(Layout {
                    align: Align::Center,
                    padding: Edges {
                        top: 0.0,
                        right: 8.0,
                        bottom: 0.0,
                        left: 8.0,
                    },
                    grow: 1.0,
                    ..Layout::default()
                });
                keyed_group(
                    lined(content, top, true, Layout::default()).style(veiled()),
                    group,
                    texts,
                )
            }
            Item::Tab(tab) => tip(cell(tab, top, (settings, texts)), tab),
        });
    }
    children.push(
        Node::scroll(strip)
            .key(TRACK_KEY)
            .layout(Layout {
                align: Align::Stretch,
                width: Length::Points(0.0),
                grow: 1.0,
                ..Layout::default()
            })
            .style(Style {
                hides_indicator: true,
                ..Style::default()
            }),
    );
    children.push(Node::separator());
    let plus = Node::icon_button("add")
        .key(NEW_KEY)
        .label(texts.new_tab.as_str())
        .tooltip(texts.new_tab.as_str())
        .layout(Layout {
            grow: 1.0,
            ..Layout::default()
        })
        .style(tab_style(
            Style {
                background: Some(Token::from("transparent")),
                ..Style::default()
            },
            0.0,
            false,
        ));
    children.push(
        lined(
            plus,
            top,
            true,
            Layout {
                width: Length::Points(NEW_CELL),
                ..Layout::default()
            },
        )
        .style(veiled()),
    );
    // In the titlebar, of its height; past it, as in full screen, of the
    // cells' own.
    Node::container(children).layout(Layout {
        align: Align::Stretch,
        height: Length::Points(CELL),
        grow: 1.0,
        ..Layout::default()
    })
}

/// The style of a seamless bar's room that no active tab takes: under the
/// veil, which darkens the window's background.
fn veiled() -> Style {
    Style {
        background: Some(Token::from(VEIL)),
        ..Style::default()
    }
}

/// The cell of `tab` in a seamless bar, at its top or not: its close button
/// at its start, its title in its middle, its color and its keys at its
/// end.
fn cell(tab: &Shown<'_>, top: bool, (settings, texts): BarOf<'_>) -> Node {
    let active = tab.tab.active;
    let pinned = tab.tab.pinned;
    let title = Node::container(vec![Node::text(short_title(tab).as_str())])
        .layout(Layout {
            align: Align::Center,
            justify: Justify::Center,
            width: Length::Points(0.0),
            grow: 1.0,
            ..Layout::default()
        })
        .style(Style {
            clip: true,
            ..Style::default()
        });
    let mut children = Vec::new();
    if pinned {
        children.push(pin(texts));
    } else if settings.close_button != CloseButton::Never {
        children.push(close_button(tab.tab.id.0, settings.close_button, texts));
    }
    children.extend(narrow_marks(tab.tab, &texts.marks));
    children.push(title);
    if !pinned {
        children.extend(dot(tab.tab.color));
        children.extend(tab.keys.map(keys));
    }
    children.extend(outline(tab.tab));
    let content = Node::container(children).layout(Layout {
        gap: 6.0,
        align: Align::Center,
        padding: Edges {
            top: 0.0,
            right: 10.0,
            bottom: 0.0,
            left: 8.0,
        },
        grow: 1.0,
        ..Layout::default()
    });
    let (background, color) = if active {
        (None, "terminal.fg")
    } else {
        (
            tint(tab.group).or_else(|| Some(Token::from(VEIL))),
            "tabs.inactive.fg",
        )
    };
    let (width, least, grow) = if pinned {
        (PINNED, PINNED, 0.0)
    } else {
        (0.0, LEAST_CELL, 1.0)
    };
    pinned_label(
        lined(
            content,
            top,
            !active,
            Layout {
                width: Length::Points(width),
                min_width: Length::Points(least),
                grow,
                ..Layout::default()
            },
        )
        .key(tab_key(tab.tab.id.0).as_str())
        .carries(tab.tab.id)
        .style(tab_style(
            Style {
                background,
                color: Some(Token::from(color)),
                ..Style::default()
            },
            0.0,
            active,
        )),
        tab,
    )
}

/// `content` over a line at its bottom, or under one at its top where
/// `top` is false, as `lined` asks, in a container of `layout`, its
/// direction a column's; of no line, the room of one.
fn lined(content: Node, top: bool, lined: bool, layout: Layout) -> Node {
    let line = Node::container(Vec::new())
        .layout(Layout {
            height: Length::Points(1.0),
            ..Layout::default()
        })
        .style(Style {
            background: lined.then(|| Token::from("tabs.seamless.line")),
            ..Style::default()
        });
    let children = if top {
        vec![content, line]
    } else {
        vec![line, content]
    };
    Node::container(children).layout(Layout {
        direction: Direction::Column,
        align: Align::Stretch,
        ..layout
    })
}

/// A bar down a column: a row of each tab, and one of a new tab, its
/// sign in its middle, and a line along the column's edge by the panes; in
/// the seamless look, of no background of its own, the room that no active
/// tab takes under the veil, down to the column's bottom; as a sidebar,
/// below the room of the window's buttons, which shows the window's keys,
/// `window`, after them.
fn column(tabs: &[Shown<'_>], window: Option<&str>, (settings, texts): BarOf<'_>) -> Node {
    let seamless = settings.look == Look::Seamless;
    let mut rows: Vec<Node> = items(tabs)
        .into_iter()
        .map(|item| match item {
            Item::Group(group, count) => group_row(group, count, (settings, texts)),
            Item::Tab(tab) => told(row(tab, (settings, texts)), tab.tab),
        })
        .collect();
    rows.push(
        Node::container(vec![Node::icon("add")])
            .key(NEW_KEY)
            .label(texts.new_tab.as_str())
            .tooltip(texts.new_tab.as_str())
            .layout(Layout {
                align: Align::Center,
                justify: Justify::Center,
                height: Length::Points(ROW),
                ..Layout::default()
            })
            .style(tab_style(
                Style {
                    background: seamless.then(|| Token::from(VEIL)),
                    color: Some(Token::from("tabs.inactive.fg")),
                    ..Style::default()
                },
                row_radius(settings.look),
                false,
            )),
    );
    if seamless {
        rows.push(
            Node::container(Vec::new())
                .layout(Layout {
                    grow: 1.0,
                    ..Layout::default()
                })
                .style(veiled()),
        );
    }
    // Of the column's width, whatever its titles' widths; its rows of
    // their height, which scroll past the column's.
    let sidebar = matches!(settings.place(None), BarPlace::Sidebar { .. });
    let list = Node::scroll(rows).key(ROWS_KEY).layout(Layout {
        direction: Direction::Column,
        width: if sidebar {
            Length::Auto
        } else {
            Length::Points(0.0)
        },
        gap: if seamless { 0.0 } else { 2.0 },
        padding: if seamless {
            Edges::default()
        } else {
            Edges::all(6.0)
        },
        align: Align::Stretch,
        grow: 1.0,
        ..Layout::default()
    });
    let body = if sidebar {
        Node::container(vec![buttons_room(window, seamless), list]).layout(Layout {
            direction: Direction::Column,
            width: Length::Points(0.0),
            align: Align::Stretch,
            grow: 1.0,
            ..Layout::default()
        })
    } else {
        list
    };
    let children = match settings.position {
        Position::Right => vec![Node::separator(), body],
        _ => vec![body, Node::separator()],
    };
    Node::container(children)
        .layout(Layout {
            align: Align::Stretch,
            grow: 1.0,
            ..Layout::default()
        })
        .style(Style {
            background: (!seamless).then(|| Token::from("tabs.bar.bg")),
            ..Style::default()
        })
}

/// The room at a sidebar's top under the window's buttons, the titlebar's
/// height, the window's keys, `window`, past the buttons, under the veil in
/// the seamless look: the window's, whose drag moves it, as no node of it
/// has a key.
fn buttons_room(window: Option<&str>, seamless: bool) -> Node {
    let mut children = vec![Node::container(Vec::new()).layout(Layout {
        width: Length::Buttons,
        ..Layout::default()
    })];
    children.extend(window.map(secondary));
    Node::container(children)
        .layout(Layout {
            align: Align::Center,
            height: Length::Titlebar,
            ..Layout::default()
        })
        .style(Style {
            clip: true,
            ..if seamless { veiled() } else { Style::default() }
        })
}

/// The row of `tab` down a column: its close button at its start, its
/// title, its color and its keys at its end; the active one raised, of a
/// border in the standard look, a pill's in the unified one, or of the
/// window's background in a seamless column, and the others under its
/// veil.
fn row(tab: &Shown<'_>, (settings, texts): BarOf<'_>) -> Node {
    let seamless = settings.look == Look::Seamless;
    let active = tab.tab.active;
    let mut children = Vec::new();
    // A pinned tab's pin in place of its close button.
    if tab.tab.pinned {
        children.push(pin(texts));
    } else if settings.close_button != CloseButton::Never {
        children.push(close_button(tab.tab.id.0, settings.close_button, texts));
    }
    children.extend(marks(tab.tab, &texts.marks, ProgressAt::Outline));
    let mut title = Node::text(tab.title.as_str());
    title.layout.grow = 1.0;
    children.push(title);
    children.extend(dot(tab.tab.color));
    children.extend(tab.keys.map(keys));
    children.extend(outline(tab.tab));
    let style = match (active, settings.look) {
        (true, Look::Seamless) => Style {
            color: Some(Token::from("terminal.fg")),
            ..Style::default()
        },
        (true, Look::Unified) => raised_in(Look::Unified),
        (true, Look::Standard) => Style {
            shadow: None,
            ..raised()
        },
        (false, _) => Style {
            background: tint(tab.group).or_else(|| seamless.then(|| Token::from(VEIL))),
            color: Some(Token::from("tabs.inactive.fg")),
            ..Style::default()
        },
    };
    // A stadium's ends round further in.
    let inset = if settings.look == Look::Unified {
        4.0
    } else {
        0.0
    };
    Node::container(children)
        .key(tab_key(tab.tab.id.0).as_str())
        .carries(tab.tab.id)
        .layout(Layout {
            gap: 6.0,
            align: Align::Center,
            padding: Edges {
                top: 0.0,
                right: 10.0 + inset,
                bottom: 0.0,
                left: 6.0 + inset,
            },
            height: Length::Points(ROW),
            ..Layout::default()
        })
        .style(tab_style(style, row_radius(settings.look), active))
}

/// The color of a group of none of its own, macOS's system gray, which
/// reads in either appearance.
const NO_GROUP_COLOR: &str = "#8e8e93";

/// The alpha of a group's tint over its tabs, of 255.
const TINT: &str = "33";

/// A group's pill's height in a seamless cell, in points.
const BADGE: f32 = 20.0;

/// An item of a bar's row of tabs, in its order: a group's pill, of the
/// count of its tabs, before them, or a tab.
enum Item<'s, 'a> {
    Group(&'a GroupInfo, usize),
    Tab(&'s Shown<'a>),
}

/// The items of the row of `tabs`: a group's pill before its first tab,
/// and the tabs, but those of a folded group, as [`placed`] lists them.
fn items<'s, 'a>(tabs: &'s [Shown<'a>]) -> Vec<Item<'s, 'a>> {
    let mut found = Vec::new();
    let mut last: Option<GroupId> = None;
    for (at, tab) in tabs.iter().enumerate() {
        let Some(group) = tab.group else {
            last = None;
            found.push(Item::Tab(tab));
            continue;
        };
        if last != Some(group.id) {
            let count = tabs[at..]
                .iter()
                .take_while(|next| next.group.is_some_and(|of| of.id == group.id))
                .count();
            found.push(Item::Group(group, count));
        }
        last = Some(group.id);
        if !group.folded {
            found.push(Item::Tab(tab));
        }
    }
    found
}

/// An item of a bar's row, as a drop's index counts them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Placed {
    Group(GroupId),
    Tab(TabId),
}

/// The items of a bar's row of `tabs`, of their `groups`, as the bar shows
/// them: a group's pill before its first tab, and the tabs, but those of a
/// folded group.
pub(crate) fn placed(tabs: &[TabInfo], groups: &[GroupInfo]) -> Vec<Placed> {
    let group_of = |tab: &TabInfo| {
        tab.group
            .and_then(|id| groups.iter().find(|group| group.id == id))
    };
    let mut found = Vec::new();
    let mut last: Option<GroupId> = None;
    for tab in tabs {
        let Some(group) = group_of(tab) else {
            last = None;
            found.push(Placed::Tab(tab.id));
            continue;
        };
        if last != Some(group.id) {
            found.push(Placed::Group(group.id));
        }
        last = Some(group.id);
        if !group.folded {
            found.push(Placed::Tab(tab.id));
        }
    }
    found
}

/// Where `dragged`, dropped at `index` of the row of `tabs` and `groups`
/// among its other items, goes: its place among the window's other tabs,
/// and the group that it goes in. Right after a group's pill, between two
/// of its tabs or after its last, it is in the group; elsewhere, in none,
/// and after a folded group's pill, past the group's tabs.
pub(crate) fn drop_place(
    tabs: &[TabInfo],
    groups: &[GroupInfo],
    dragged: TabId,
    index: usize,
) -> (usize, Option<GroupId>) {
    let items: Vec<Placed> = placed(tabs, groups)
        .into_iter()
        .filter(|item| *item != Placed::Tab(dragged))
        .collect();
    let others: Vec<&TabInfo> = tabs.iter().filter(|tab| tab.id != dragged).collect();
    let folded = |id: GroupId| groups.iter().any(|group| group.id == id && group.folded);
    let before = index.checked_sub(1).and_then(|at| items.get(at)).copied();
    match before {
        None => (0, None),
        Some(Placed::Tab(tab)) => {
            let at = others.iter().position(|other| other.id == tab);
            let group = others
                .iter()
                .find(|other| other.id == tab)
                .and_then(|other| other.group);
            (at.map_or(0, |at| at + 1), group)
        }
        Some(Placed::Group(group)) if folded(group) => {
            let last = others.iter().rposition(|other| other.group == Some(group));
            (last.map_or(0, |at| at + 1), None)
        }
        // A group of the dragged tab alone keeps its place.
        Some(Placed::Group(group)) => {
            let first = others
                .iter()
                .position(|other| other.group == Some(group))
                .unwrap_or_else(|| tabs.iter().take_while(|tab| tab.id != dragged).count());
            (first, Some(group))
        }
    }
}

/// The color of `group`, as a token: its own, or a gray of none.
fn group_color(group: &GroupInfo) -> String {
    match group.color {
        Some(Color::Rgb(red, green, blue)) => format!("#{red:02x}{green:02x}{blue:02x}"),
        _ => NO_GROUP_COLOR.to_owned(),
    }
}

/// The tint of a tab of `group`, of its color, translucent; none of a tab
/// of no group.
fn tint(group: Option<&GroupInfo>) -> Option<Token> {
    group.map(|group| Token::from(format!("{}{TINT}", group_color(group)).as_str()))
}

/// A group's pill of `height`: its name, and the count of its tabs while
/// it is folded, white over its color; a dot of its color of neither.
fn badge(group: &GroupInfo, count: usize, height: f32) -> Node {
    let mut children = Vec::new();
    if !group.name.is_empty() {
        children.push(Node::text(group.name.as_str()));
    }
    if group.folded {
        children.push(Node::text(count.to_string().as_str()).style(Style {
            color: Some(Token::from("#ffffffb3")),
            ..Style::default()
        }));
    }
    Node::container(children)
        .layout(Layout {
            gap: 4.0,
            align: Align::Center,
            justify: Justify::Center,
            padding: Edges {
                top: 0.0,
                right: 8.0,
                bottom: 0.0,
                left: 8.0,
            },
            min_width: Length::Points(height),
            height: Length::Points(height),
            ..Layout::default()
        })
        .style(Style {
            background: Some(Token::from(group_color(group).as_str())),
            color: Some(Token::from("#ffffff")),
            radius: height / 2.0,
            font_weight: Some(FontWeight::Semibold),
            clip: true,
            ..Style::default()
        })
}

/// `node`, the item of `group` in its bar: of its key, which a click
/// folds or unfolds, among the tabs that a drag reorders, and of its name
/// to accessibility, or `texts`' word of none.
fn keyed_group(node: Node, group: &GroupInfo, texts: &BarTexts) -> Node {
    let label = if group.name.is_empty() {
        texts.group.as_str()
    } else {
        group.name.as_str()
    };
    let node = node
        .key(group_key(group.id.0).as_str())
        .reorderable()
        .label(label);
    Node {
        style: Style {
            pointer: Some(PointerShape::Arrow),
            ..node.style
        },
        ..node
    }
}

/// The row of `group` down a column: its color's dot, its name, and the
/// count of its tabs while it is folded.
fn group_row(group: &GroupInfo, count: usize, (settings, texts): BarOf<'_>) -> Node {
    let seamless = settings.look == Look::Seamless;
    let mut children = vec![
        Node::container(Vec::new())
            .style(Style {
                background: Some(Token::from(group_color(group).as_str())),
                radius: 4.0,
                ..Style::default()
            })
            .layout(Layout {
                width: Length::Points(8.0),
                min_width: Length::Points(8.0),
                height: Length::Points(8.0),
                ..Layout::default()
            }),
    ];
    let mut name = Node::text(if group.name.is_empty() {
        texts.group.as_str()
    } else {
        group.name.as_str()
    });
    name.layout.grow = 1.0;
    children.push(name);
    if group.folded {
        children.push(secondary(count.to_string().as_str()));
    }
    let inset = if settings.look == Look::Unified {
        4.0
    } else {
        0.0
    };
    keyed_group(
        Node::container(children)
            .layout(Layout {
                gap: 6.0,
                align: Align::Center,
                padding: Edges {
                    top: 0.0,
                    right: 10.0 + inset,
                    bottom: 0.0,
                    left: 8.0 + inset,
                },
                height: Length::Points(ROW),
                ..Layout::default()
            })
            .style(Style {
                background: seamless.then(|| Token::from(VEIL)),
                color: Some(Token::from("tabs.inactive.fg")),
                font_weight: Some(FontWeight::Semibold),
                radius: row_radius(settings.look),
                ..Style::default()
            }),
        group,
        texts,
    )
}

/// The radius of a row's corners down a column of `look`: none in the
/// seamless look, a stadium's, of round ends, in the unified one, as its
/// pills are.
fn row_radius(look: Look) -> f32 {
    match look {
        Look::Standard => 6.0,
        Look::Unified => ROW / 2.0,
        Look::Seamless => 0.0,
    }
}

/// The style of the active tab of `look` over the others: raised of its
/// border and its shadow in the standard look, of its background alone in
/// the unified one.
fn raised_in(look: Look) -> Style {
    match look {
        Look::Unified => Style {
            border: None,
            shadow: None,
            ..raised()
        },
        _ => raised(),
    }
}

/// The style of the active tab raised over the others: its background, its
/// border and its shadow, and its text's color.
fn raised() -> Style {
    Style {
        background: Some(Token::from("tabs.active.bg")),
        border: Some(Border {
            color: Token::from("tabs.active.border"),
            width: 1.0,
        }),
        shadow: Some(Shadow {
            color: Token::from("tabs.active.shadow"),
            x: 0.0,
            y: 1.0,
            blur: 2.0,
        }),
        color: Some(Token::from("tabs.active.fg")),
        ..Style::default()
    }
}

/// `style` of a tab, of corners of `radius`: its hover, the active tab's
/// of none, and its press, faded, and the arrow over it.
fn tab_style(style: Style, radius: f32, active: bool) -> Style {
    Style {
        radius,
        pointer: Some(PointerShape::Arrow),
        hover: (!active).then(|| Hover {
            background: Some(Token::from("tabs.hover.bg")),
            ..Hover::default()
        }),
        pressed: Some(Hover {
            background: Some(Token::from("button.pressed.bg")),
            ..Hover::default()
        }),
        transition: Some(fade()),
        ..style
    }
}

/// Where a tab's program's progress shows: round the tab, as its outline,
/// which the tab's own tree adds, or among its marks, as a ring, as a
/// single tab's title, round which no outline goes, shows it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ProgressAt {
    Outline,
    Ring,
}

/// The message by which `tab`'s agent that waits asked for the user, or
/// of its error, if it told one.
fn waiting_message(tab: &TabInfo) -> Option<&str> {
    tab.agent_message
        .as_deref()
        .filter(|_| matches!(tab.agent, Some(AgentState::Waiting | AgentState::Error)))
}

/// The status that a program of `tab` tells of its session, its text and
/// its detail, as "Working — Running the tests".
fn status_text(tab: &TabInfo) -> Option<String> {
    let status = tab.status.as_ref()?;
    match (status.text.as_deref(), status.detail.as_deref()) {
        (Some(text), Some(detail)) => Some(format!("{text} — {detail}")),
        (Some(text), None) | (None, Some(text)) => Some(text.to_owned()),
        (None, None) => None,
    }
}

/// What `tab` tells beyond its mark: the message of its agent that waits,
/// or the status that its program tells of its session.
fn told_text(tab: &TabInfo) -> Option<String> {
    waiting_message(tab)
        .map(str::to_owned)
        .or_else(|| status_text(tab))
}

/// `node`, of `tab`, of what it tells beyond its mark as its tooltip, of a
/// tab that shows its whole title.
fn told(node: Node, tab: &TabInfo) -> Node {
    match told_text(tab) {
        Some(told) => node.tooltip(told),
        None => node,
    }
}

/// `node`, of `tab`, as [`told`] gives it, but of a pinned tab, whose first
/// letters cut its title, of its whole title as its tooltip, what it tells
/// after it.
fn tip(node: Node, tab: &Shown<'_>) -> Node {
    if !tab.tab.pinned {
        return told(node, tab.tab);
    }
    match told_text(tab.tab) {
        Some(told) => node.tooltip(format!("{} — {told}", tab.title)),
        None => node.tooltip(tab.title.as_str()),
    }
}

/// The marks of `tab` before its title, of `texts` to accessibility: the
/// protected input's lock, the broadcast's megaphone, its agent's state,
/// or the dot of the status
/// that its program tells of its session, its bell, and its program's
/// progress in a ring, where it shows `at` a ring; or a spinner of a
/// program that runs, prints of its own and tells no progress, but a
/// full-screen one; or a dot of the output that came while it did not
/// show; or a ring of a program that runs, which stands still.
fn marks(tab: &TabInfo, texts: &MarkTexts, at: ProgressAt) -> Vec<Node> {
    ranked_marks(tab, texts, at)
        .into_iter()
        .map(|(_, mark)| mark)
        .collect()
}

/// The marks of `tab` as [`marks`] gives them, round its outline, of a tab
/// of its whole width; of a pinned tab, too narrow for more beside its pin
/// and its letters, the most urgent alone, the first of them of the least
/// rank.
fn narrow_marks(tab: &TabInfo, texts: &MarkTexts) -> Vec<Node> {
    let ranked = ranked_marks(tab, texts, ProgressAt::Outline);
    if !tab.pinned {
        return ranked.into_iter().map(|(_, mark)| mark).collect();
    }
    let most = ranked.iter().map(|&(rank, _)| rank).min();
    ranked
        .into_iter()
        .find(|&(rank, _)| Some(rank) == most)
        .map(|(_, mark)| mark)
        .into_iter()
        .collect()
}

/// The marks of [`marks`], each of its urgency's rank, the least the most
/// urgent: an agent that waits or failed, the bell, the protected input's
/// key, the broadcast and a read-only pane's lock, another agent's state or
/// the status's dot, the progress or the spinner, the output that came, and
/// a program that runs.
fn ranked_marks(tab: &TabInfo, texts: &MarkTexts, at: ProgressAt) -> Vec<(u8, Node)> {
    let mut marks = Vec::new();
    // The protected input's key, as a password is typed; a read-only
    // pane's lock.
    if tab.secure {
        marks.push((2, Node::icon("key").label(texts.secure.as_str())));
    }
    if !tab.read_only.is_empty() {
        marks.push((2, Node::icon("lock").label(texts.read_only.as_str())));
    }
    // Its panes take the window's broadcast of the typed input, of the
    // color of their ring.
    if tab.broadcast {
        marks.push((
            2,
            Node::icon("megaphone")
                .label(texts.broadcast.as_str())
                .style(Style {
                    color: Some(Token::from("broadcast.ring")),
                    ..Style::default()
                }),
        ));
    }
    if let Some(agent) = tab.agent {
        let (icon, color, label) = match agent {
            AgentState::Working => ("sparkle", "accent", &texts.working),
            AgentState::Waiting => ("info", "progress.paused", &texts.waiting),
            AgentState::Error => ("error", "progress.error", &texts.error),
            AgentState::Done => ("check", "text.secondary", &texts.done),
        };
        let label = match waiting_message(tab) {
            Some(message) => format!("{label}: {message}"),
            None => label.clone(),
        };
        let rank = if matches!(agent, AgentState::Waiting | AgentState::Error) {
            0
        } else {
            3
        };
        marks.push((
            rank,
            Node::icon(icon).label(label).style(Style {
                color: Some(Token::from(color)),
                ..Style::default()
            }),
        ));
    } else if let Some(Color::Rgb(red, green, blue)) = tab
        .status
        .as_ref()
        .and_then(|status| status.indicator.or(status.color))
    {
        // The status that its program tells of its session, of its dot's
        // color, or of its text's of none.
        marks.push((
            3,
            Node::container(vec![])
                .label(status_text(tab).unwrap_or_else(|| texts.running.clone()))
                .style(Style {
                    background: Some(Token::from(
                        format!("#{red:02x}{green:02x}{blue:02x}").as_str(),
                    )),
                    radius: 3.5,
                    ..Style::default()
                })
                .layout(Layout {
                    width: Length::Points(7.0),
                    min_width: Length::Points(7.0),
                    height: Length::Points(7.0),
                    ..Layout::default()
                }),
        ));
    }
    if tab.bell {
        marks.push((1, Node::icon("bell").label(texts.bell.as_str())));
    }
    let circle = |style: Style, label: &str| {
        Node::container(vec![])
            .label(label)
            .style(Style {
                radius: 3.0,
                ..style
            })
            .layout(Layout {
                width: Length::Points(6.0),
                min_width: Length::Points(6.0),
                height: Length::Points(6.0),
                ..Layout::default()
            })
    };
    // A job under way, which the spinner tells over the output that comes
    // while the tab does not show, while it prints: a program that waits
    // for the user, as ssh, a REPL or an agent, keeps the ring, as a
    // full-screen program, as vim, which may stay for hours.
    if let Some(progress) = tab.progress.filter(|_| at == ProgressAt::Ring) {
        marks.push((4, ring(progress, texts.running.as_str())));
    } else if tab.running && tab.printing && !tab.alternate && tab.progress.is_none() {
        marks.push((4, spinner(texts.running.as_str())));
    } else if tab.activity {
        let style = Style {
            background: Some(Token::from("accent")),
            ..Style::default()
        };
        marks.push((5, circle(style, texts.activity.as_str())));
    } else if tab.running {
        let style = Style {
            border: Some(Border {
                color: Token::from("text.secondary"),
                width: 1.5,
            }),
            ..Style::default()
        };
        marks.push((6, circle(style, texts.running.as_str())));
    }
    marks
}

/// The spinner of a program that runs, of `label` to accessibility: dots,
/// of the secondary text's color over the disabled text's, lit in turn by
/// the window server.
fn spinner(label: &str) -> Node {
    Node::new(Kind::Progress(Progress {
        state: ProgressState::Indeterminate,
        shape: ProgressShape::Dots,
        ..Progress::default()
    }))
    .label(label)
    .style(Style {
        color: Some(Token::from("text.secondary")),
        background: Some(Token::from("text.disabled")),
        ..Style::default()
    })
    .layout(Layout {
        width: Length::Points(SPINNER),
        // Of its width beside a title too long for its room.
        min_width: Length::Points(SPINNER),
        height: Length::Points(SPINNER),
        ..Layout::default()
    })
}

/// The ring of a single tab's `progress`, as its program tells it, OSC
/// 9;4's, of `label` to accessibility: filled clockwise from its top as far
/// as its value, of its state's color, which the window server slides to a
/// new value; a failed or a paused one of no value full, an indeterminate
/// one an arc that turns round it.
fn ring(progress: TabProgress, label: &str) -> Node {
    Node::new(Kind::Progress(Progress {
        state: progress.state,
        value: filled(progress),
        shape: ProgressShape::Ring,
        thickness: RING_LINE,
        ..Progress::default()
    }))
    .label(label)
    .layout(Layout {
        width: Length::Points(SPINNER),
        // Of its width beside a title too long for its room.
        min_width: Length::Points(SPINNER),
        height: Length::Points(SPINNER),
        ..Layout::default()
    })
}

/// The outline of `tab`'s progress, as its program tells it, OSC 9;4's,
/// filled from its left as far as its value along its top and its bottom
/// at once, as the window's strip fills: a failed or a paused one of no
/// value full, an indeterminate one a segment that runs round it.
fn outline(tab: &TabInfo) -> Option<Node> {
    let progress = tab.progress?;
    Some(Node::new(Kind::Progress(Progress {
        state: progress.state,
        value: filled(progress),
        shape: ProgressShape::Outline,
        thickness: OUTLINE,
        ..Progress::default()
    })))
}

/// How far `progress` fills, from 0 to 1: its value, or, of none, all of a
/// failed or a paused one, and none of an indeterminate one, which a
/// segment that moves shows.
fn filled(progress: TabProgress) -> f32 {
    progress
        .value
        .unwrap_or(match progress.state {
            ProgressState::Indeterminate => 0.0,
            _ => 1.0,
        })
        .clamp(0.0, 1.0)
}

/// The dot of a tab's own color, as its program or the user gave it.
fn dot(color: Option<Color>) -> Option<Node> {
    let Some(Color::Rgb(red, green, blue)) = color else {
        return None;
    };
    Some(
        Node::container(vec![])
            .style(Style {
                background: Some(Token::from(
                    format!("#{red:02x}{green:02x}{blue:02x}").as_str(),
                )),
                radius: 3.0,
                ..Style::default()
            })
            .layout(Layout {
                width: Length::Points(6.0),
                // Of its width beside a title too long for its room.
                min_width: Length::Points(6.0),
                height: Length::Points(6.0),
                ..Layout::default()
            }),
    )
}

/// The keys that select a tab, of its text's color, which keep their
/// width as a long title takes the room.
fn keys(keys: &str) -> Node {
    Node::container(vec![Node::text(keys)])
}

/// A text of the secondary text's color.
fn secondary(text: &str) -> Node {
    Node::text(text).style(Style {
        color: Some(Token::from("text.secondary")),
        ..Style::default()
    })
}

/// The close button of tab `id`, shown as `when` says, of its own room.
fn close_button(id: u64, when: CloseButton, texts: &BarTexts) -> Node {
    let hidden = when == CloseButton::Hover;
    Node::icon("close")
        .key(close_key(id).as_str())
        .label(texts.close_tab.as_str())
        .layout(Layout {
            width: Length::Points(BUTTON),
            height: Length::Points(BUTTON),
            ..Layout::default()
        })
        .style(Style {
            color: Some(Token::from("text.secondary")),
            radius: 4.0,
            pointer: Some(PointerShape::PointingHand),
            opacity: hidden.then_some(0.0),
            hover: Some(Hover {
                background: Some(Token::from("button.hover.bg")),
                ..Hover::default()
            }),
            parent_hover: hidden.then(|| Hover {
                opacity: Some(1.0),
                ..Hover::default()
            }),
            pressed: Some(Hover {
                background: Some(Token::from("button.pressed.bg")),
                ..Hover::default()
            }),
            transition: Some(fade()),
            ..Style::default()
        })
}

/// The room at a pill's end of its close button at its start, which keeps
/// its title in its middle.
fn balance() -> Node {
    Node::container(Vec::new()).layout(Layout {
        width: Length::Points(BUTTON),
        ..Layout::default()
    })
}

/// The button of a new tab past the track, a circle of the track's
/// color.
fn new_circle(texts: &BarTexts) -> Node {
    let side = PILL + 2.0 * INSET;
    Node::icon_button("add")
        .key(NEW_KEY)
        .label(texts.new_tab.as_str())
        .tooltip(texts.new_tab.as_str())
        .layout(Layout {
            width: Length::Points(side),
            height: Length::Points(side),
            ..Layout::default()
        })
        .style(tab_style(
            Style {
                background: Some(Token::from("tabs.track.bg")),
                color: Some(Token::from("tabs.inactive.fg")),
                ..Style::default()
            },
            side / 2.0,
            false,
        ))
}

/// A tab's fade, of its hover and its press.
fn fade() -> Transition {
    Transition {
        duration: FADE,
        easing: Easing::EaseOut,
    }
}

#[cfg(test)]
mod tests;
