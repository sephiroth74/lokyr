//! Decorations: spans of a look over a range of cells, which an embedder
//! lays over the text, as a search's matches or a link under the pointer.
//! A decoration holds two pins, its first and its last cell, so that it
//! keeps its text as output scrolls it into the scrollback and a resize
//! reflows it, and goes with it, as the scrollback's limit or a clearing
//! takes its rows. The snapshot carries the spans that the view shows.

use super::Terminal;
use super::folds::ViewMap;
use super::selection::CellPin;
use crate::page::{Rgb, Underline};

/// The most decorations that a terminal keeps, of both screens: each
/// snapshot looks at every one where they are, which costs with their
/// number.
pub const MOST_DECORATIONS: usize = 4096;

/// How a decoration looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Look {
    /// The line under its cells, if any.
    pub underline: Underline,
    /// The underline's color; the text's without one.
    pub underline_color: Option<Rgb>,
    /// The cells' background, in place of the text's, if any.
    pub background: Option<Rgb>,
    /// Whether the pointer over its cells is a pointing hand, as over a
    /// link that a click opens.
    pub pointing: bool,
    /// A label that the embedder draws over its first cells, in place of
    /// their text, as a hint's letters: its characters, of `len` used.
    pub label: Option<Label>,
}

/// A decoration's label: up to three characters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Label {
    /// Its characters, of which the first `len` are its own.
    pub chars: [char; 3],
    /// How many it has.
    pub len: u8,
}

impl Label {
    /// The label of the characters of `text`, its first three.
    pub fn new(text: &str) -> Self {
        let mut chars = [' '; 3];
        let mut len = 0;
        for (slot, character) in chars.iter_mut().zip(text.chars()) {
            *slot = character;
            len += 1;
        }
        Self { chars, len }
    }

    /// Its characters.
    pub fn chars(&self) -> &[char] {
        &self.chars[..usize::from(self.len).min(3)]
    }
}

/// A span of a decoration, as the view shows it: the cells of a row of the
/// view from a column to another, both included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decorated {
    /// The decoration's id.
    pub id: u64,
    /// The row of the view.
    pub row: u16,
    /// The first column.
    pub first: u16,
    /// The last column.
    pub last: u16,
    /// How it looks.
    pub look: Look,
}

/// A decoration that a terminal keeps.
#[derive(Debug)]
pub(super) struct Decoration {
    id: u64,
    start: CellPin,
    end: CellPin,
    look: Look,
    /// The text of its cells that it holds to, if it was given one: it
    /// goes as they read otherwise.
    text: Option<Box<str>>,
}

impl Terminal {
    unstable! {
    /// Decorates the cells from `from` to `to`, in reading order, each by
    /// its column and its row's number, the first not after the last, with
    /// `look`, as the decoration `id`, which the caller numbers, in place of
    /// one of that id. Whether it took it: the active screen holds both
    /// cells, and the terminal keeps fewer than [`MOST_DECORATIONS`].
    pub fn decorate(&mut self, id: u64, from: (u16, i64), to: (u16, i64), look: Look) -> bool {
        self.undecorate(id);
        if (to.1, to.0) < (from.1, from.0) || self.decorations.len() >= MOST_DECORATIONS {
            return false;
        }
        let Some(start) = self.pin_cell(from) else {
            return false;
        };
        let Some(end) = self.pin_cell(to) else {
            self.unpin_cell(&start);
            return false;
        };
        self.decorations.push(Decoration {
            id,
            start,
            end,
            look,
            text: None,
        });
        true
    }
    }

    unstable! {
    /// Decorates the cells from `from` to `to` as [`Terminal::decorate`]
    /// does, while they read `text`, as a match of a pattern found them:
    /// none where they read otherwise now, as the program wrote over them
    /// since; and it goes as soon as they read otherwise, as a pager's next
    /// page written over them, so that it never shows over other text.
    pub fn decorate_text(
        &mut self,
        id: u64,
        from: (u16, i64),
        to: (u16, i64),
        look: Look,
        text: &str,
    ) -> bool {
        if self.span_text(from, to).as_deref() != Some(text) || !self.decorate(id, from, to, look) {
            return false;
        }
        if let Some(decoration) = self
            .decorations
            .iter_mut()
            .find(|decoration| decoration.id == id)
        {
            decoration.text = Some(text.into());
        }
        true
    }
    }

    /// Lets the decorations of the alternate screen go, as it is erased or
    /// left: they draw over cells, not over text, and its next text is
    /// another's, as the next page of a pager or another program.
    pub(super) fn drop_alternate_decorations(&mut self) {
        let (gone, kept): (Vec<Decoration>, Vec<Decoration>) =
            std::mem::take(&mut self.decorations)
                .into_iter()
                .partition(|decoration| decoration.start.is_alternate());
        self.decorations = kept;
        for decoration in gone {
            self.unpin_cell(&decoration.start);
            self.unpin_cell(&decoration.end);
        }
    }

    unstable! {
    /// Takes the decoration `id` away, if the terminal keeps it.
    pub fn undecorate(&mut self, id: u64) {
        if let Some(at) = self
            .decorations
            .iter()
            .position(|decoration| decoration.id == id)
        {
            let decoration = self.decorations.swap_remove(at);
            self.unpin_cell(&decoration.start);
            self.unpin_cell(&decoration.end);
        }
    }
    }

    unstable! {
    /// The ids of the decorations that the terminal keeps, of both
    /// screens, but those whose text left.
    pub fn decorations(&self) -> Vec<u64> {
        self.decorations
            .iter()
            .filter(|decoration| !self.is_lost(&decoration.start) && !self.is_lost(&decoration.end))
            .map(|decoration| decoration.id)
            .collect()
    }
    }

    /// The spans that the view `map` shows of the active screen's
    /// decorations, row by row, those of the rows that a fold takes left
    /// out; the decorations whose text left go. Nothing, and no cost,
    /// without decorations.
    pub(super) fn decorated_view(&mut self, map: &ViewMap) -> Vec<Decorated> {
        if self.decorations.is_empty() {
            return Vec::new();
        }
        let gone: Vec<u64> = self
            .decorations
            .iter()
            .filter(|decoration| self.is_lost(&decoration.start) || self.is_lost(&decoration.end))
            .map(|decoration| decoration.id)
            .collect();
        for id in gone {
            self.undecorate(id);
        }
        let last_column = self.cols - 1;
        let mut spans = Vec::new();
        // The decorations of a text whose cells read otherwise now, which
        // go.
        let mut rewritten = Vec::new();
        // Each pin's row of one walk of the pages for them all.
        let indexes = self.screen().rows.row_indexes();
        let pinned = |pin: &CellPin| self.pinned_cell_by(pin, &indexes);
        for decoration in &self.decorations {
            let (Some(start), Some(end)) = (pinned(&decoration.start), pinned(&decoration.end))
            else {
                continue;
            };
            // A move of the rows between its ends, as a scroll region's, can
            // have put them out of order.
            if (end.1, end.0) < (start.1, start.0) {
                continue;
            }
            let mut shown = map.shown(start.1, end.1).peekable();
            if shown.peek().is_some()
                && let Some(text) = &decoration.text
                && self.span_text(start, end).as_deref() != Some(&**text)
            {
                rewritten.push(decoration.id);
                continue;
            }
            for (y, row) in shown {
                spans.push(Decorated {
                    id: decoration.id,
                    row: y,
                    first: if row == start.1 { start.0 } else { 0 },
                    last: if row == end.1 { end.0 } else { last_column },
                    look: decoration.look,
                });
            }
        }
        drop(indexes);
        for id in rewritten {
            self.undecorate(id);
        }
        spans
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::Scrollback;
    use crate::parser::Parser;
    use crate::terminal::{Options, Scroll, Snapshot};

    fn feed(terminal: &mut Terminal, text: &str) {
        Parser::new().advance(terminal, text.as_bytes());
    }

    /// The decorations' spans of a snapshot updated now, as `(row, first,
    /// last)`.
    fn shown(terminal: &mut Terminal) -> Vec<(u16, u16, u16)> {
        let mut snapshot = Snapshot::default();
        terminal.snapshot(&mut snapshot);
        snapshot
            .decorations()
            .iter()
            .map(|span| (span.row, span.first, span.last))
            .collect()
    }

    const UNDERLINED: Look = Look {
        underline: Underline::Single,
        underline_color: None,
        background: None,
        pointing: false,
        label: None,
    };

    #[test]
    fn a_decoration_keeps_its_text_as_output_scrolls_it_and_the_view_moves() {
        let mut terminal = Terminal::new(20, 3, Options::default());
        feed(&mut terminal, "find the match here\r\nnext");
        // `match`, on the row numbered 0.
        assert!(terminal.decorate(7, (9, 0), (13, 0), UNDERLINED));
        assert_eq!(shown(&mut terminal), [(0, 9, 13)]);
        // Two rows of output: the view shows it no more, and keeps it.
        feed(&mut terminal, "\r\na\r\nb\r\nc");
        assert_eq!(terminal.origin().top, 2);
        assert_eq!(shown(&mut terminal), []);
        assert_eq!(terminal.decorations(), [7]);
        // The view up shows it at its row.
        terminal.scroll_viewport(Scroll::Up(2));
        assert_eq!(shown(&mut terminal), [(0, 9, 13)]);
        terminal.scroll_viewport(Scroll::Bottom);
        // Undecorated, its pins go.
        let pins = terminal.screen_rows().pins();
        terminal.undecorate(7);
        assert_eq!(terminal.screen_rows().pins(), pins - 2);
        assert!(terminal.decorations().is_empty());
    }

    #[test]
    fn a_decoration_across_rows_shows_a_span_on_each_and_follows_a_reflow() {
        let mut terminal = Terminal::new(10, 4, Options::default());
        // `abcdefghij` and `klmn`, one line wrapped.
        feed(&mut terminal, "abcdefghijklmn");
        assert!(terminal.decorate(1, (8, 0), (1, 1), UNDERLINED));
        assert_eq!(shown(&mut terminal), [(0, 8, 9), (1, 0, 1)]);
        // Wider, the line is one row, and so is the decoration.
        terminal.resize(20, 4);
        assert_eq!(shown(&mut terminal), [(0, 8, 11)]);
    }

    #[test]
    fn a_decoration_goes_with_its_text_and_stays_with_its_screen() {
        let options = Options {
            scrollback: Scrollback {
                limit: 0,
                ..Scrollback::default()
            },
            ..Options::default()
        };
        let mut terminal = Terminal::new(10, 3, options);
        feed(&mut terminal, "x");
        assert!(terminal.decorate(1, (0, 0), (0, 0), UNDERLINED));
        // The other screen does not show it; its own does again.
        feed(&mut terminal, "\x1b[?1049h");
        assert_eq!(shown(&mut terminal), []);
        feed(&mut terminal, "\x1b[?1049l");
        assert_eq!(shown(&mut terminal), [(0, 0, 0)]);
        // The scrollback's limit takes its row, and it goes.
        let mut lines = 0;
        while !terminal.decorations().is_empty() {
            feed(&mut terminal, "\r\nmore");
            lines += 1;
            assert!(lines < 100_000, "the scrollback keeps every row");
        }
        assert_eq!(shown(&mut terminal), []);
    }

    #[test]
    fn the_alternate_screen_s_decorations_go_as_it_is_erased_or_left() {
        let mut terminal = Terminal::new(10, 3, Options::default());
        feed(&mut terminal, "main");
        assert!(terminal.decorate(1, (0, 0), (3, 0), UNDERLINED));
        // A pager's page, decorated; its next page erases the screen: the
        // decoration goes with it, the primary screen's stays.
        feed(&mut terminal, "\x1b[?1049hpage one");
        assert!(terminal.decorate(2, (0, 0), (3, 0), UNDERLINED));
        assert_eq!(shown(&mut terminal), [(0, 0, 3)]);
        let pins = terminal.screen_rows().pins();
        feed(&mut terminal, "\x1b[2J\x1b[Hpage two");
        assert_eq!(terminal.decorations(), [1]);
        assert_eq!(terminal.screen_rows().pins(), pins - 2);
        assert_eq!(shown(&mut terminal), []);
        // Decorated again, then left: it goes too, the primary's showing.
        assert!(terminal.decorate(3, (0, 0), (3, 0), UNDERLINED));
        feed(&mut terminal, "\x1b[?1049l");
        assert_eq!(terminal.decorations(), [1]);
        assert_eq!(shown(&mut terminal), [(0, 0, 3)]);
    }

    #[test]
    fn a_decoration_of_a_text_holds_to_it_and_goes_as_it_is_written_over() {
        let mut terminal = Terminal::new(20, 3, Options::default());
        feed(&mut terminal, "an error here\r\nnext");
        // Of another text: none.
        assert!(!terminal.decorate_text(1, (3, 0), (7, 0), UNDERLINED, "fault"));
        assert!(terminal.decorations().is_empty());
        // Of its own: it shows, as output scrolls it too.
        assert!(terminal.decorate_text(2, (3, 0), (7, 0), UNDERLINED, "error"));
        assert_eq!(shown(&mut terminal), [(0, 3, 7)]);
        // Written over in place, as a pager's page that repaints its rows:
        // it goes.
        feed(&mut terminal, "\x1b[1;1Ha different line");
        assert_eq!(shown(&mut terminal), []);
        assert!(terminal.decorations().is_empty());
        // Across a wrapped line's rows, of a wide character too.
        let mut terminal = Terminal::new(10, 3, Options::default());
        feed(&mut terminal, "abcdefgh漢ij");
        assert!(terminal.decorate_text(3, (6, 0), (1, 1), UNDERLINED, "gh漢ij"));
        assert_eq!(shown(&mut terminal), [(0, 6, 9), (1, 0, 1)]);
    }

    #[test]
    fn a_decoration_needs_its_cells_in_order_and_a_room_among_the_most() {
        let mut terminal = Terminal::new(10, 3, Options::default());
        feed(&mut terminal, "abc");
        assert!(!terminal.decorate(1, (2, 0), (1, 0), UNDERLINED));
        assert!(!terminal.decorate(1, (0, 0), (0, 9), UNDERLINED));
        assert!(!terminal.decorate(1, (0, -1), (0, 0), UNDERLINED));
        // One of an id takes the place of the one before.
        assert!(terminal.decorate(1, (0, 0), (0, 0), UNDERLINED));
        assert!(terminal.decorate(1, (1, 0), (2, 0), UNDERLINED));
        assert_eq!(shown(&mut terminal), [(0, 1, 2)]);
        for id in 2..=u64::try_from(MOST_DECORATIONS).unwrap() {
            assert!(terminal.decorate(id, (0, 0), (0, 0), UNDERLINED));
        }
        assert!(!terminal.decorate(0, (0, 0), (0, 0), UNDERLINED));
    }
}
