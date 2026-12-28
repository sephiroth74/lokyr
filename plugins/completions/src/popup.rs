//! The popup: its items, which of them is selected, its place and its view.

use lokyr_plugin_sdk::host::{Completion, CompletionKind, LineCompletion, PaneId, PastCommand};
use lokyr_plugin_sdk::ui::Anchor;
use lokyr_plugin_sdk::view::{
    Align, Border, Direction, Edges, FontFamily, Layout, Length, ListItem, Node, Shadow, Style,
    TextSize, Token,
};

use crate::{Names, Word};

/// The key of the popup's list.
pub(crate) const LIST: &str = "list";

/// The size of the terminal's text that the widths below are of, in points:
/// those of a larger one grow with it.
pub(crate) const SIZE: f32 = 13.0;

/// The points of a row's height: a line of the terminal's text, of so many
/// times its size, and the room above and below it; and its least, which
/// holds the interface's text of a small one.
const LINE: f32 = 1.4;
const ROOM: f32 = 8.0;
const LEAST_ROW: f32 = 26.0;

/// How many rows show at once; the list scrolls to the others.
const MOST_ROWS: usize = 8;

/// The popup's least width and its most, in points: a longer text is cut.
const WIDTHS: (f32, f32) = (220.0, 480.0);

/// Its most where descriptions come after the names, and the most of the
/// names' column then.
const MOST_DESCRIBED: f32 = 640.0;
const MOST_NAMES: f32 = 280.0;

/// The points of a character of an item's text, about, and those of a row
/// besides its text: its icon, its gap and its room at both sides.
const CHARACTER: f32 = 8.0;

/// The points of a character of a description, about, and those between it
/// and the names.
const DESCRIBING: f32 = 7.0;
const GAP: f32 = 16.0;
const AROUND: f32 = 56.0;

/// What an item is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum What {
    /// The title of the items after it.
    Heading,
    /// A name that completes the word.
    Name(CompletionKind),
    /// A command run before.
    Past,
}

/// An item of the popup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Item {
    pub(crate) what: What,
    /// Its text, as it shows.
    pub(crate) text: String,
    /// How many of the line's characters it erases, as a [`Completion`].
    pub(crate) erase: usize,
    /// What it types.
    pub(crate) insert: String,
    /// Whether its word goes on after it, as a [`Completion`].
    pub(crate) goes_on: bool,
    /// What the shell tells of it.
    pub(crate) description: Option<String>,
}

impl Item {
    /// The item of `completion`, a folder's name of a `/`.
    fn of(completion: &Completion) -> Self {
        let slash = match completion.kind {
            CompletionKind::Folder => "/",
            _ => "",
        };
        Self {
            what: What::Name(completion.kind),
            text: format!("{}{slash}", completion.name),
            erase: completion.erase,
            insert: completion.insert.clone(),
            goes_on: completion.goes_on,
            description: completion.description.clone(),
        }
    }

    /// The icon that tells what it is.
    fn icon(&self) -> &'static str {
        match self.what {
            What::Name(CompletionKind::Command) => "terminal",
            What::Name(CompletionKind::Folder) => "folder",
            What::Name(CompletionKind::File) => "file",
            What::Name(CompletionKind::Option) => "settings",
            What::Name(CompletionKind::Argument) => "symbol-constant",
            What::Past => "history",
            What::Heading => "",
        }
    }
}

/// The items of the popup: what `names` found, then the commands of `past`
/// that go on from the same line, under the heading `history` where names
/// come before them.
pub(crate) fn items(names: &Names, past: &[PastCommand], history: &str) -> Vec<Item> {
    let mut items: Vec<Item> = names.completions.iter().map(Item::of).collect();
    let past: Vec<Item> = past
        .iter()
        .filter_map(|command| {
            let insert = command.line.strip_prefix(names.line.as_str())?;
            let line = LineCompletion {
                line: &names.line,
                erase: 0,
                insert,
            };
            (!insert.is_empty() && line.check().is_ok()).then(|| Item {
                what: What::Past,
                text: command.line.clone(),
                erase: 0,
                insert: insert.to_owned(),
                goes_on: false,
                description: None,
            })
        })
        .collect();
    if !items.is_empty() && !past.is_empty() {
        items.push(Item {
            what: What::Heading,
            text: history.to_owned(),
            erase: 0,
            insert: String::new(),
            goes_on: false,
            description: None,
        });
    }
    items.extend(past);
    items
}

/// The popup that shows.
#[derive(Debug)]
pub(crate) struct Popup {
    /// The pane of its prompt.
    pub(crate) pane: PaneId,
    /// Whether the user's key opened it: its first item is selected then,
    /// so that Return inserts it, where Return runs the line under one that
    /// opened as they typed.
    pub(crate) by_key: bool,
    /// The line's text before the cursor that its items go on from.
    pub(crate) line: String,
    /// How many of the line's characters come before its word.
    pub(crate) start: usize,
    /// Its items.
    pub(crate) items: Vec<Item>,
    /// The selected one, by its place.
    pub(crate) selected: Option<usize>,
    /// Whether the user selected it.
    pub(crate) moved: bool,
    /// The cell that it shows under, and the row of the line's cursor then.
    pub(crate) cell: (u16, i64),
    pub(crate) cursor: Option<i64>,
    /// Whether the pane's shell was asked for its names too.
    pub(crate) shell: bool,
    /// Whether the shell has still to tell its own, in their place.
    pub(crate) pending: bool,
    /// Its width, in points, and that of its names' column, of one that has
    /// descriptions after it.
    width: f32,
    names: Option<f32>,
    /// The height of its rows, in points.
    row: f32,
}

impl Popup {
    /// The popup of `items`, of what was `found` and the history, at `pane`'s
    /// prompt, opened by the user's key or not, of the terminal's text of
    /// `size` points, whose cell is still to tell.
    pub(crate) fn new(
        pane: PaneId,
        by_key: bool,
        found: &Names,
        items: Vec<Item>,
        size: f32,
    ) -> Self {
        let scale = (size / SIZE).max(1.0);
        let character = CHARACTER * scale;
        let longest = |text: fn(&Item) -> &str| {
            let columns = items.iter().map(|item| columns(text(item))).max();
            columns.unwrap_or_default() as f32
        };
        let texts = longest(|item| &item.text) * character;
        let descriptions = longest(|item| item.description.as_deref().unwrap_or_default());
        let (width, names) = if descriptions > 0.0 {
            // As wide as the names, the headings and the commands run before
            // going over both columns.
            let of_names = |item: &&Item| matches!(item.what, What::Name(_));
            let longest = items
                .iter()
                .filter(of_names)
                .map(|item| columns(&item.text));
            let names = longest.max().unwrap_or_default() as f32 * character;
            let names = names.min(MOST_NAMES * scale);
            let described = names + GAP + descriptions * DESCRIBING;
            let width = described.max(texts) + AROUND;
            let most = MOST_DESCRIBED * scale;
            (width.clamp(WIDTHS.0, most), Some(names))
        } else {
            let most = WIDTHS.1 * scale;
            ((texts + AROUND).clamp(WIDTHS.0, most), None)
        };
        let mut popup = Self {
            pane,
            by_key,
            line: found.line.clone(),
            start: found.start,
            items,
            selected: None,
            moved: false,
            cell: (0, 0),
            cursor: None,
            shell: false,
            pending: false,
            width,
            names,
            row: (size * LINE + ROOM).round().max(LEAST_ROW),
        };
        popup.selected = popup.first().filter(|_| by_key);
        popup
    }

    /// Goes on from `shown`, whose place it takes: no narrower, and of the
    /// item that the user selected there, if it has it still.
    pub(crate) fn goes_on_from(&mut self, shown: &Self) {
        self.width = self.width.max(shown.width);
        let chosen = shown
            .selected
            .filter(|_| shown.moved)
            .and_then(|item| shown.items.get(item));
        if let Some(chosen) = chosen
            && let Some(at) = self
                .items
                .iter()
                .position(|item| item.what == chosen.what && item.text == chosen.text)
        {
            self.selected = Some(at);
            self.moved = true;
        }
    }

    /// The word that it completes.
    pub(crate) fn word(&self) -> Word {
        Word {
            pane: self.pane,
            before: self.line.chars().take(self.start).collect(),
        }
    }

    /// Whether it has names, not commands run before alone.
    pub(crate) fn names(&self) -> bool {
        self.items
            .iter()
            .any(|item| matches!(item.what, What::Name(_)))
    }

    /// The place of its first item.
    pub(crate) fn first(&self) -> Option<usize> {
        self.next(None, 1)
    }

    /// The item after `from`, or before it of a `by` below zero, round the
    /// ends, the headings passed by; the first or the last of none.
    fn next(&self, from: Option<usize>, by: i64) -> Option<usize> {
        let count = self.items.len();
        let mut at = from.unwrap_or(if by < 0 { 0 } else { count.checked_sub(1)? });
        for _ in 0..count {
            at = if by < 0 {
                at.checked_sub(1).unwrap_or(count - 1)
            } else {
                (at + 1) % count
            };
            if self.items[at].what != What::Heading {
                return Some(at);
            }
        }
        None
    }

    /// Moves the selection by `delta` items.
    pub(crate) fn step(&mut self, delta: i64) {
        // No more than once round.
        for _ in 0..delta.unsigned_abs().min(self.items.len() as u64) {
            self.selected = self.next(self.selected, delta);
            self.moved = true;
        }
    }

    /// Where it shows.
    pub(crate) fn anchor(&self) -> Anchor {
        let (column, row) = self.cell;
        Anchor::Cell {
            pane: self.pane,
            column,
            row,
        }
    }

    /// Its view: a menu's list, each item of an icon of what it is and its
    /// text, in the terminal's font, then, where the shell tells what its
    /// names do, that, in a column of its own.
    pub(crate) fn view(&self, texts: &Texts) -> Node {
        let secondary = Style {
            color: Some(Token::from("text.secondary")),
            ..Style::default()
        };
        let mut parts = vec![
            Node::icon("").style(secondary.clone()),
            Node::text("").style(Style {
                font_family: Some(FontFamily::Terminal),
                ..Style::default()
            }),
        ];
        if let Some(names) = self.names {
            // A command run before, of no description, goes on past it.
            parts[1].layout.min_width = Length::Points(names);
            let mut description = Node::text("").style(secondary);
            description.layout.padding.left = GAP - 8.0;
            parts.push(description);
        }
        let row = Node::container(parts).layout(Layout {
            gap: 8.0,
            align: Align::Center,
            padding: Edges {
                top: 2.0,
                right: 14.0,
                bottom: 2.0,
                left: 14.0,
            },
            ..Layout::default()
        });
        let items = self
            .items
            .iter()
            .map(|item| {
                let heading = item.what == What::Heading;
                let mut texts = vec![item.text.clone()];
                if !heading {
                    texts.insert(0, item.icon().to_owned());
                    if self.names.is_some() {
                        texts.push(item.description.clone().unwrap_or_default());
                    }
                }
                ListItem {
                    texts,
                    heading,
                    ..ListItem::default()
                }
            })
            .collect();
        let shown = self.items.len().min(MOST_ROWS);
        let mut list = Node::list(row, self.items.len(), (0, items))
            .key(LIST)
            .label(texts.list.as_str())
            .layout(Layout {
                width: Length::Fraction(1.0),
                height: Length::Points(shown as f32 * self.row),
                ..Layout::default()
            });
        if let lokyr_plugin_sdk::view::Kind::List(list) = &mut list.kind {
            list.row_height = Some(self.row);
            list.menu = true;
            list.unselected = self.selected.is_none();
        }
        Node::container(vec![list])
            .layout(Layout {
                direction: Direction::Column,
                width: Length::Points(self.width),
                padding: Edges {
                    top: 5.0,
                    right: 0.0,
                    bottom: 5.0,
                    left: 0.0,
                },
                ..Layout::default()
            })
            .style(card(8.0))
    }
}

/// The popup's texts, in the language shown.
#[derive(Clone, Debug)]
pub(crate) struct Texts {
    /// What an accessibility client calls its list.
    pub(crate) list: String,
}

/// The view that tells that nothing completes the word, as `text` says.
pub(crate) fn nothing(text: &str) -> Node {
    Node::container(vec![Node::text(text).style(Style {
        color: Some(Token::from("text.secondary")),
        text_size: Some(TextSize::Small),
        ..Style::default()
    })])
    .layout(Layout {
        padding: Edges {
            top: 5.0,
            right: 10.0,
            bottom: 5.0,
            left: 10.0,
        },
        ..Layout::default()
    })
    .style(card(6.0))
}

/// The look of a card over the panes, as the palette's, of corners of
/// `radius`.
fn card(radius: f32) -> Style {
    Style {
        background: Some(Token::from("panel.bg")),
        border: Some(Border {
            color: Token::from("panel.border"),
            width: 1.0,
        }),
        radius,
        shadow: Some(Shadow::default()),
        clip: true,
        ..Style::default()
    }
}

/// The columns of `text`, about: two of a character as wide as Chinese's.
fn columns(text: &str) -> usize {
    text.chars()
        .map(|c| if c < '\u{1100}' { 1 } else { 2 })
        .sum()
}
