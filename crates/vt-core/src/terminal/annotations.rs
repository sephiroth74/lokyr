//! Annotations: notes of the user's on a range of the primary screen's
//! cells. An annotation holds two pins, its first cell and its last, so
//! that its note stays on its text as output scrolls it into the
//! scrollback and a resize reflows it; it goes with its text, as the
//! scrollback's limit or a clearing takes its rows, or as a program writes
//! other text over its cells while they are on the screen. The snapshot
//! carries the spans that the view shows, and an archive of the scrollback
//! keeps them, which its reading gives back.

use std::fmt::Write as _;

use super::Terminal;
use super::folds::ViewMap;
use super::marks::{ArchivedMark, percent_encoded};
use super::selection::{At, CellPin, cells_text, row_at, wraps};
use crate::page::{Content, PageList, Position, Width};

/// The most annotations that a terminal keeps.
pub const MOST_ANNOTATIONS: usize = 1024;

/// The most characters of a note, past which it is cut.
pub const MOST_NOTE: usize = 1024;

/// The most rows of an annotation's text, as each frame reads the text of
/// those whose rows are on the screen, which output may write over.
pub const MOST_ANNOTATED_ROWS: usize = 500;

/// An annotation's span, as the view shows it: the cells of a row of the
/// view from a column to another, both included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Annotated {
    /// The annotation's id.
    pub id: u64,
    /// The row of the view.
    pub row: u16,
    /// The first column.
    pub first: u16,
    /// The last column.
    pub last: u16,
}

/// An annotation that a terminal keeps: its id, its first and last cells,
/// its note, and the text of its cells, which it goes without.
#[derive(Debug)]
pub(super) struct Annotation {
    id: u64,
    start: CellPin,
    end: CellPin,
    note: Box<str>,
    text: Box<str>,
}

/// The start of an annotation that an archive's reading met, which waits
/// for its end: its number in the archive, its first cell and its note.
#[derive(Debug)]
pub(super) struct ArchivedStart {
    number: u64,
    start: CellPin,
    note: Box<str>,
}

/// `note` as an annotation keeps it: each control character a space, the
/// ends trimmed, [`MOST_NOTE`] characters at most.
fn kept_note(note: &str) -> Box<str> {
    let note: String = note
        .chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .take(MOST_NOTE)
        .collect();
    note.trim().into()
}

/// Whether the cell of `rows` at `at` shows nothing: no character, or a
/// blank one, of a row that the list holds or not.
fn blank(rows: &PageList, at: At) -> bool {
    row_at(rows, at.0).is_none_or(|row| {
        at.1 >= row.cols()
            || matches!(
                row.cell(at.1).content(),
                Content::Char('\0' | ' ') | Content::BgPalette(_) | Content::BgRgb(_)
            )
    })
}

/// The width of the cell of `rows` at `at`, narrow of a cell that the
/// list holds not.
fn width(rows: &PageList, at: At) -> Width {
    row_at(rows, at.0)
        .filter(|row| at.1 < row.cols())
        .map_or(Width::Narrow, |row| row.cell(at.1).width())
}

/// The last column of `rows`' row at `index` that an annotation across
/// it shows under: `last_column` of a row that wraps into the next, or its
/// last cell that is not blank, a wide character's second half too; none
/// of a blank row.
fn line_end(rows: &PageList, index: usize, last_column: u16) -> Option<u16> {
    if wraps(rows, index) {
        return Some(last_column);
    }
    let last = (0..=last_column)
        .rev()
        .find(|&col| !blank(rows, (index, col)))?;
    Some(
        if last < last_column && width(rows, (index, last)) == Width::Wide {
            last + 1
        } else {
            last
        },
    )
}

/// The cells from `start` to `end` of `rows` without the blank ones at
/// either end, of whole characters: a wide one's two halves at either end;
/// none of cells all blank.
fn trimmed(rows: &PageList, (start, end): (At, At)) -> Option<(At, At)> {
    let cols = rows.cols();
    let mut first = start;
    if first.1 > 0 && width(rows, first) == Width::SpacerTail {
        first.1 -= 1;
    }
    while blank(rows, first) {
        if first == end {
            return None;
        }
        first = if first.1 + 1 < cols {
            (first.0, first.1 + 1)
        } else {
            (first.0 + 1, 0)
        };
    }
    let mut last = end;
    while last != first && blank(rows, last) {
        last = if last.1 > 0 {
            (last.0, last.1 - 1)
        } else {
            (last.0 - 1, cols - 1)
        };
    }
    if last.1 + 1 < cols && width(rows, last) == Width::Wide {
        last.1 += 1;
    }
    Some((first, last))
}

impl Terminal {
    unstable! {
    /// Annotates the selection's cells with `note`, from its first to its
    /// last in reading order, a rectangle's too, the blank ones at either
    /// end left out, as [`Terminal::annotate`] does; its id, none where it
    /// does not take it.
    pub fn annotate_selection(&mut self, note: &str) -> Option<u64> {
        let (start, end) = self.settle_selection(None)?;
        self.annotate_at((start, end), note)
    }
    }

    unstable! {
    /// Whether [`Terminal::annotate_selection`] would annotate the
    /// selection.
    pub fn selection_annotatable(&mut self) -> bool {
        self.settle_selection(None)
            .and_then(|bounds| self.annotatable(bounds))
            .is_some()
    }
    }

    unstable! {
    /// Annotates the primary screen's cells from `from` to `to`, each by
    /// its column and its row's number, in reading order, with `note`, the
    /// blank ones at either end left out; its id, which the terminal
    /// numbers: none of the alternate screen, of cells out of order or all
    /// blank, of more than [`MOST_ANNOTATED_ROWS`] rows, of cells that
    /// another annotation holds one of, or of [`MOST_ANNOTATIONS`] kept.
    pub fn annotate(&mut self, from: (u16, i64), to: (u16, i64), note: &str) -> Option<u64> {
        let cols = self.screen().rows.cols();
        if from.0 >= cols || to.0 >= cols {
            return None;
        }
        let start = (self.row_index(from.1)?, from.0);
        let end = (self.row_index(to.1)?, to.0);
        self.annotate_at((start, end), note)
    }
    }

    /// Annotates the cells from `start` to `end` of the active screen's
    /// list, by their rows' indexes, as [`Terminal::annotate`] tells.
    fn annotate_at(&mut self, bounds: (At, At), note: &str) -> Option<u64> {
        let (start, end) = self.annotatable(bounds)?;
        let text: Box<str> = cells_text(&self.primary.rows, (start, end)).into();
        let start = self.pin_list_cell(start)?;
        let Some(end) = self.pin_list_cell(end) else {
            self.unpin_cell(&start);
            return None;
        };
        let id = self.next_annotation;
        self.next_annotation += 1;
        self.annotations.push(Annotation {
            id,
            start,
            end,
            note: kept_note(note),
            text,
        });
        Some(id)
    }

    /// The cells from `start` to `end` of the primary screen's list, by
    /// their rows' indexes, that an annotation of them would hold, the
    /// blank ones at either end left out: none where
    /// [`Terminal::annotate`] would make none.
    fn annotatable(&self, (start, end): (At, At)) -> Option<(At, At)> {
        if self.alternate_active || end < start || self.annotations.len() >= MOST_ANNOTATIONS {
            return None;
        }
        let (start, end) = trimmed(&self.primary.rows, (start, end))?;
        (end.0 - start.0 < MOST_ANNOTATED_ROWS && !self.annotated_between(start, end))
            .then_some((start, end))
    }

    /// A pin of the primary screen's cell at `at`, by its row's index.
    fn pin_list_cell(&mut self, at: At) -> Option<CellPin> {
        let rows = &mut self.primary.rows;
        let (page, row) = rows.row_at(at.0)?;
        let pin = rows.pin(Position {
            page,
            row,
            col: at.1,
        })?;
        Some(CellPin::primary(pin))
    }

    /// The first and last cells of `annotation`, by their rows' indexes in
    /// the primary screen's list, while both are there.
    fn annotation_bounds(&self, annotation: &Annotation) -> Option<(At, At)> {
        let rows = &self.primary.rows;
        let at = |pin: &CellPin| {
            let position = rows.pin_position(pin.primary_pin()?)?;
            Some((rows.row_index(position.page, position.row)?, position.col))
        };
        Some((at(&annotation.start)?, at(&annotation.end)?))
    }

    /// Whether a kept annotation holds a cell from `start` to `end`.
    fn annotated_between(&self, start: At, end: At) -> bool {
        self.annotations.iter().any(|annotation| {
            self.annotation_bounds(annotation)
                .is_some_and(|(first, last)| first <= end && start <= last)
        })
    }

    unstable! {
    /// The annotation that holds the primary screen's cell `at`, its column
    /// and its row's number, while that screen is the active one: its id.
    pub fn annotation_at(&self, at: (u16, i64)) -> Option<u64> {
        if self.alternate_active {
            return None;
        }
        let cell = (self.row_index(at.1)?, at.0);
        self.annotations
            .iter()
            .find(|annotation| {
                self.annotation_bounds(annotation)
                    .is_some_and(|(first, last)| first <= cell && cell <= last)
            })
            .map(|annotation| annotation.id)
    }
    }

    unstable! {
    /// The note of the annotation `id`, if the terminal keeps it.
    pub fn note(&self, id: u64) -> Option<&str> {
        self.annotations
            .iter()
            .find(|annotation| annotation.id == id)
            .map(|annotation| &*annotation.note)
    }
    }

    unstable! {
    /// The text that the annotation `id` annotates, its lines joined as a
    /// selection of its cells reads, if the terminal keeps it.
    pub fn annotated_text(&self, id: u64) -> Option<&str> {
        self.annotations
            .iter()
            .find(|annotation| annotation.id == id)
            .map(|annotation| &*annotation.text)
    }
    }

    unstable! {
    /// Gives the annotation `id` the note `note`, as [`Terminal::annotate`]
    /// keeps one; whether the terminal keeps it.
    pub fn set_note(&mut self, id: u64, note: &str) -> bool {
        let Some(annotation) = self
            .annotations
            .iter_mut()
            .find(|annotation| annotation.id == id)
        else {
            return false;
        };
        annotation.note = kept_note(note);
        true
    }
    }

    unstable! {
    /// Takes the annotation `id` away; whether the terminal kept it.
    pub fn unannotate(&mut self, id: u64) -> bool {
        let Some(at) = self
            .annotations
            .iter()
            .position(|annotation| annotation.id == id)
        else {
            return false;
        };
        let annotation = self.annotations.remove(at);
        self.unpin_cell(&annotation.start);
        self.unpin_cell(&annotation.end);
        true
    }
    }

    unstable! {
    /// The ids of the annotations that the terminal keeps, oldest first,
    /// but those whose rows left and those whose text a program wrote over.
    pub fn annotations(&self) -> Vec<u64> {
        let written = self.first_row_written();
        self.annotations
            .iter()
            .filter(|annotation| {
                self.annotation_bounds(annotation)
                    .is_some_and(|bounds| self.holds_text(annotation, bounds, written))
            })
            .map(|annotation| annotation.id)
            .collect()
    }
    }

    /// The index of the primary screen's first row whose text a program
    /// may have written over since the last look of
    /// [`Terminal::annotated_view`]: the screen's first, or that of the
    /// rows that scrolled off it since, as a burst of output writes over a
    /// row and scrolls it into the scrollback within a frame, or a pane
    /// that shows no frames, as a hidden tab's, takes output. The
    /// scrollback's rows above it keep their text.
    fn first_row_written(&self) -> usize {
        let rows = &self.primary.rows;
        let screen = rows.scrollback_rows();
        match self.annotations_looked {
            Some((epoch, scrolled)) if epoch == rows.epoch() => {
                let left = rows.scrolled().saturating_sub(scrolled);
                screen.saturating_sub(usize::try_from(left).unwrap_or(usize::MAX))
            }
            // Laid out anew since, or never looked at: every row.
            _ => 0,
        }
    }

    /// Whether `annotation`, from `start` to `end`, annotates its text
    /// still, its rows from `written` on read as a program may have
    /// written over them.
    fn holds_text(&self, annotation: &Annotation, (start, end): (At, At), written: usize) -> bool {
        end.0 < written || *cells_text(&self.primary.rows, (start, end)) == *annotation.text
    }

    /// The spans that the view `map` shows of the annotations, row by row,
    /// those of the rows that a fold takes left out, none while the
    /// alternate screen shows; those whose rows left go, and those whose
    /// cells on the screen, or on the rows that left it since the last
    /// look, read another text now, as a program wrote over them. Nothing,
    /// and no cost, without annotations.
    pub(super) fn annotated_view(&mut self, map: &ViewMap) -> Vec<Annotated> {
        if self.annotations.is_empty() || self.alternate_active {
            return Vec::new();
        }
        let written = self.first_row_written();
        let rows = &self.primary.rows;
        self.annotations_looked = Some((rows.epoch(), rows.scrolled()));
        let mut gone = Vec::new();
        let mut spans = Vec::new();
        let last_column = self.cols - 1;
        for annotation in &self.annotations {
            let Some((start, end)) = self.annotation_bounds(annotation) else {
                gone.push(annotation.id);
                continue;
            };
            // The scrollback's rows keep their text; the screen's may be
            // written over, and those that left it since the last look.
            if !self.holds_text(annotation, (start, end), written) {
                gone.push(annotation.id);
                continue;
            }
            let (first, last) = (self.row_number(start.0), self.row_number(end.0));
            for (y, row) in map.shown(first, last) {
                let from = if row == first { start.1 } else { 0 };
                // A line's row that does not wrap ends at its text's end.
                let to = if row == last {
                    end.1
                } else {
                    let index = start.0 + usize::try_from(row - first).unwrap_or_default();
                    match line_end(rows, index, last_column) {
                        Some(to) => to,
                        None => continue,
                    }
                };
                if to >= from {
                    spans.push(Annotated {
                        id: annotation.id,
                        row: y,
                        first: from,
                        last: to,
                    });
                }
            }
        }
        for id in gone {
            self.unannotate(id);
        }
        spans
    }

    /// The annotations' marks of an archive, of their notes, each two
    /// marks that the archive writes after their first and last cells,
    /// in the order of their rows and columns: an annotation of no note
    /// has none.
    pub(super) fn archived_notes(&self) -> Vec<ArchivedMark> {
        let mut marks = Vec::new();
        let written = self.first_row_written();
        for (number, annotation) in (0u64..).zip(&self.annotations) {
            if annotation.note.is_empty() {
                continue;
            }
            // Of its own text alone, as a pane that showed no frame since
            // a program wrote over it has it still.
            let Some((start, end)) = self
                .annotation_bounds(annotation)
                .filter(|&bounds| self.holds_text(annotation, bounds, written))
            else {
                continue;
            };
            let mut bytes = String::new();
            let _ = write!(
                bytes,
                "\x1b]777;lokyr-note-start;{number};{}\x1b\\",
                percent_encoded(&annotation.note, b"")
            );
            marks.push(ArchivedMark {
                index: start.0,
                col: start.1 + 1,
                order: (0, 0),
                bytes,
            });
            marks.push(ArchivedMark {
                index: end.0,
                col: end.1 + 1,
                order: (0, 1),
                bytes: format!("\x1b]777;lokyr-note-end;{number}\x1b\\"),
            });
        }
        marks.sort_by_key(|mark| (mark.index, mark.col));
        marks
    }

    /// Reads an annotation's mark of an archive, `fields` of OSC 777 past
    /// its kind, `lokyr-note-start` or `lokyr-note-end`, of the cell that
    /// was written last, while [`Terminal::set_reading_archive`] has the
    /// archive read alone: a start's number and note wait for its end's
    /// number, which annotates the cells from one to the other.
    pub(super) fn read_archived_note<'a>(
        &mut self,
        kind: &[u8],
        mut fields: impl Iterator<Item = &'a [u8]>,
    ) {
        if !self.reading_archive || self.alternate_active {
            return;
        }
        let Some(number) = fields
            .next()
            .and_then(|number| std::str::from_utf8(number).ok())
            .and_then(|number| number.parse::<u64>().ok())
        else {
            return;
        };
        let Some(cell) = self.last_written_cell() else {
            return;
        };
        match kind {
            b"lokyr-note-start" if self.archived_starts.len() < MOST_ANNOTATIONS => {
                let note = super::osc::percent_decoded(fields.next().unwrap_or_default());
                let Some(start) = self.pin_list_cell(cell) else {
                    return;
                };
                self.archived_starts.push(ArchivedStart {
                    number,
                    start,
                    note: kept_note(&String::from_utf8_lossy(&note)),
                });
            }
            b"lokyr-note-end" => {
                let Some(at) = self
                    .archived_starts
                    .iter()
                    .position(|start| start.number == number)
                else {
                    return;
                };
                let started = self.archived_starts.remove(at);
                let rows = &self.primary.rows;
                let start = started
                    .start
                    .primary_pin()
                    .and_then(|pin| rows.pin_position(pin))
                    .and_then(|position| {
                        Some((rows.row_index(position.page, position.row)?, position.col))
                    });
                self.unpin_cell(&started.start);
                if let Some(start) = start {
                    self.annotate_at((start, cell), &started.note);
                }
            }
            _ => {}
        }
    }

    /// The primary screen's cell that printing wrote last, as the cursor
    /// tells it: the one before it, or its own while it waits to wrap; of
    /// a wide character, its second half, which an annotation takes whole.
    /// By its row's index.
    fn last_written_cell(&self) -> Option<At> {
        let cursor = self.primary.cursor;
        let col = if cursor.pending_wrap {
            cursor.x
        } else {
            cursor.x.checked_sub(1)?
        };
        let index = self.primary.rows.scrollback_rows() + usize::from(cursor.y);
        Some((index, col))
    }

    /// Lets the starts of annotations go that an archive's reading left
    /// waiting for their ends, as it ends.
    pub(super) fn drop_archived_starts(&mut self) {
        for started in std::mem::take(&mut self.archived_starts) {
            self.unpin_cell(&started.start);
        }
    }
}

#[cfg(test)]
mod tests;
