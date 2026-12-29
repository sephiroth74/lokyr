//! The line that is suggested for the one typed at a shell's prompt, as a
//! frame draws it after the cursor, over the grid's blank cells: what the
//! typed text lacks, faint, on as many rows as it takes, and the key that
//! takes it, as key caps at its end.

use std::ops::Range;

use lokyr_plugin_sdk::view::TextSize;
use lokyr_render_core::{CellBatch, Color, Item, Rect, Shape};
use lokyr_text_core::{CellMetrics, FontBackend};
use lokyr_vt_core::page::{Content, Style, StyleId};
use lokyr_vt_core::terminal::{Line, Snapshot};

use super::{Glyphs, RunBuilder, composed_clusters, defaults, faint, luma, settle_cursor};
use crate::font::Font;
use crate::layout::Measure;
use crate::theme::Tokens;
use crate::tree::Typeset;
use crate::widget;

/// What shows the end of a suggestion that has no room for the rest.
const CUT: &str = "…";

/// The cells that a cut suggestion keeps for its text at least, before it
/// gives any to its key's.
const LEAST_TEXT: u16 = 8;

/// Where a suggestion drew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Suggested {
    /// The column and the row after its last cell.
    pub end: (u16, u16),
    /// Whether some of it had no room.
    pub cut: bool,
    /// The column and the row of its key's first cell, where they have
    /// room, a cell after its end.
    pub key: Option<(u16, u16)>,
}

/// Draws `rest`, what the text typed at the prompt of `snapshot` lacks of a
/// suggested line, over `batch`, its grid as [`cells_with`] laid it out,
/// from the cursor's cell on: faint, of `opacity` as faint text is, on the
/// rows that it wraps onto, over blank cells alone, never over a right
/// prompt nor past the view's last row, where an ellipsis ends it; with
/// `key` cells left for its key after it, of zero for none. Where it drew;
/// `None` where it has no room, or of nothing that shows.
///
/// [`cells_with`]: super::cells_with
pub fn suggest(
    batch: &mut CellBatch,
    snapshot: &Snapshot,
    cell: &CellMetrics,
    rest: &str,
    (opacity, key): (f32, u16),
    glyphs: &mut dyn Glyphs,
) -> Option<Suggested> {
    if rest.trim().is_empty() {
        return None;
    }
    let mut room = room(snapshot, batch);
    let cells: usize = room.iter().map(|(_, columns)| columns.len()).sum();
    // No more of it than the room could show, of a few characters a cell.
    let most = rest
        .char_indices()
        .nth(cells.saturating_mul(4))
        .map_or(rest.len(), |(at, _)| at);
    let shown = &rest[..most];
    let clusters = composed_clusters(shown, snapshot.widths());
    let whole = laid_out(&clusters, &room).filter(|_| most == rest.len());
    let (placed, cut) = match whole {
        Some(placed) => (placed, false),
        None => {
            // The ellipsis's cell, and the key's with the blank before them
            // where the last row has room for some text too.
            let (_, last) = room.last_mut()?;
            let columns = last.end.checked_sub(last.start)?;
            let kept = match key {
                0 => 1,
                key if columns > key + 2 + LEAST_TEXT => key + 2,
                _ => 1,
            };
            last.end -= kept.min(columns);
            (as_many(&clusters, &room), true)
        }
    };
    let end = placed.last().map_or_else(
        || room.first().map(|(row, columns)| (columns.start, *row)),
        |&(row, column, at)| Some((column + clusters[at].1, row)),
    )?;
    let (foreground, background) = defaults(snapshot);
    let color = faint(foreground, background, opacity);
    let dark = luma(background) < luma(foreground);
    let mut run = RunBuilder::default();
    let mut drawn = None;
    for (row, column, at) in placed {
        if drawn.is_some_and(|drawn| drawn != row) {
            run.flush(batch, drawn.unwrap_or(row), cell, glyphs);
        }
        drawn = Some(row);
        let (text, width) = (&shown[clusters[at].0.clone()], clusters[at].1);
        // A space ends a run, as in the grid's own text.
        if text.trim().is_empty() {
            run.flush(batch, row, cell, glyphs);
            continue;
        }
        run.push(
            column,
            text.chars(),
            width == 2,
            &Style::DEFAULT,
            dark,
            color,
        );
    }
    if let Some(row) = drawn {
        run.flush(batch, row, cell, glyphs);
    }
    let mut end = end;
    if cut {
        // After the last cell drawn, or at the start of the last row where
        // the text ends with the row before.
        if end.0 >= batch.columns {
            let (row, columns) = room.last()?;
            end = (columns.start, *row);
        }
        run.push(end.0, CUT.chars(), false, &Style::DEFAULT, dark, color);
        run.flush(batch, end.1, cell, glyphs);
        end.0 += 1;
    }
    settle_cursor(batch, snapshot);
    let limit = limit(snapshot, batch, end);
    let key = (key > 0 && end.0 + 1 + key <= limit).then_some((end.0 + 1, end.1));
    Some(Suggested { end, cut, key })
}

/// The blank cells after the cursor of `snapshot` that a suggestion draws
/// over, in reading order: those of its row, up to the one before a right
/// prompt, which nothing goes past, and those of the rows after it that
/// show nothing, while a row's reach the right edge.
fn room(snapshot: &Snapshot, batch: &CellBatch) -> Vec<(u16, Range<u16>)> {
    let position = snapshot.cursor().position;
    let (columns, rows) = (batch.columns, batch.rows.min(snapshot.rows()));
    let mut room = Vec::new();
    let mut start = position.x;
    for row in position.y..rows {
        if start >= columns {
            break;
        }
        let free = free(snapshot.line(row), start, columns);
        if row > position.y && free < columns {
            break;
        }
        // A blank stays before what shows there.
        let end = if free < columns {
            free.saturating_sub(1)
        } else {
            free
        };
        if end <= start {
            break;
        }
        room.push((row, start..end));
        if free < columns {
            break;
        }
        start = 0;
    }
    room
}

/// The column of the first cell of `line` from `start` on that shows
/// something, or `columns` of none.
fn free(line: &Line, start: u16, columns: u16) -> u16 {
    line.cells()
        .iter()
        .take(usize::from(columns))
        .skip(usize::from(start))
        .position(|cell| {
            cell.style() != StyleId::DEFAULT || !matches!(cell.content(), Content::Char('\0' | ' '))
        })
        .and_then(|at| u16::try_from(at).ok())
        .map_or(columns, |at| start + at)
}

/// The column that a suggestion's key goes before in the row of `end`, its
/// place after its last cell.
fn limit(snapshot: &Snapshot, batch: &CellBatch, end: (u16, u16)) -> u16 {
    if end.0 >= batch.columns || end.1 >= snapshot.rows() {
        return end.0;
    }
    match free(snapshot.line(end.1), end.0, batch.columns) {
        free if free < batch.columns => free.saturating_sub(1),
        free => free,
    }
}

/// The places of `clusters` in `room`, each its row, its column and the
/// cluster's number, where all of them have one.
fn laid_out(
    clusters: &[(Range<usize>, u16)],
    room: &[(u16, Range<u16>)],
) -> Option<Vec<(u16, u16, usize)>> {
    let placed = as_many(clusters, room);
    let last = clusters.iter().rposition(|(_, width)| *width > 0);
    (placed.last().map(|&(_, _, at)| at) == last).then_some(placed)
}

/// The places in `room` of as many of `clusters` as it holds, from the
/// first, a wide one that a row has no room for going to the next.
fn as_many(clusters: &[(Range<usize>, u16)], room: &[(u16, Range<u16>)]) -> Vec<(u16, u16, usize)> {
    let mut placed = Vec::new();
    let mut rows = room.iter();
    let Some(mut row) = rows.next() else {
        return placed;
    };
    let mut column = row.1.start;
    for (at, &(_, width)) in clusters.iter().enumerate() {
        if width == 0 {
            continue;
        }
        while column + width > row.1.end {
            let Some(next) = rows.next() else {
                return placed;
            };
            row = next;
            column = row.1.start;
        }
        placed.push((row.0, column, at));
        column += width;
    }
    placed
}

/// The width of the key caps of `keys`, as the platform writes a shortcut,
/// of the interface's small text at `scale`, in pixels.
pub fn key_width<B: FontBackend>(font: &mut Font<B>, keys: &str, scale: f32) -> f32 {
    font.set_text_size(TextSize::Small);
    let caps = widget::keycaps(keys);
    let gaps = caps.len().saturating_sub(1) as f32 * widget::KEYCAP_GAP;
    let width: f32 = caps
        .iter()
        .map(|cap| widget::keycap_size(Measure::text(&mut *font, cap)).0)
        .sum();
    font.set_typeset(Typeset::default());
    ((width + gaps) * scale).ceil()
}

/// The key caps of `keys` from the left edge `x`, in pixels, in the middle
/// of a row of cells from `top` of `height`, each a rounded fill of
/// `tokens`' `keycap.bg` and its symbol in `keycap.fg`, of thin strokes
/// where `dark`, of the interface's small text at `scale`; and the
/// rectangle that they take.
pub fn key_caps<B: FontBackend>(
    font: &mut Font<B>,
    tokens: &Tokens,
    keys: &str,
    (x, top, height): (i32, i32, u32),
    (scale, dark): (f32, bool),
) -> (Vec<Item>, Rect) {
    let fill = tokens.get("keycap.bg").unwrap_or(Color::CLEAR);
    let color = tokens.get("keycap.fg").unwrap_or(Color::CLEAR);
    font.set_text_size(TextSize::Small);
    let ascent = font.interface().ascent();
    let (mut shapes, mut glyphs) = (Vec::new(), Vec::new());
    let mut pen = x as f32;
    let mut whole = Rect {
        x,
        y: top,
        width: 0,
        height,
    };
    for cap in widget::keycaps(keys) {
        let text = Measure::text(&mut *font, &cap);
        let (wide, tall) = widget::keycap_size(text);
        // No taller than the row, whose neighbors it leaves alone.
        let tall = (tall * scale).round().min(height as f32);
        let rect = Rect {
            x: pen.round() as i32,
            y: (top as f32 + (height as f32 - tall) / 2.0).round() as i32,
            width: (wide * scale).round() as u32,
            height: tall as u32,
        };
        shapes.push(Shape {
            radius: widget::KEYCAP_RADIUS * scale,
            ..Shape::filled(rect, fill)
        });
        let across = (rect.x as f32 + (rect.width as f32 - text.0 * scale) / 2.0).round();
        let line = rect.y as f32 + (tall - text.1 * scale) / 2.0;
        let baseline = (line + ascent * scale).round();
        glyphs.extend(font.interface_text(&cap, (across, baseline), color, dark).0);
        whole.width = (rect.x - x) as u32 + rect.width;
        pen += (wide + widget::KEYCAP_GAP) * scale;
    }
    font.set_typeset(Typeset::default());
    (vec![Item::Shapes(shapes), Item::Glyphs(glyphs)], whole)
}

#[cfg(test)]
mod tests;
