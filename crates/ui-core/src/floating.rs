//! A floating pane's room over its tab's split panes, and its frame: a
//! rounded box of the terminal's background, of a border and a shadow,
//! under a thin header of the pane's title and of a button that closes the
//! pane, its grid within the box below the header; or, as the panes show as
//! cards, a card that floats, of a card's corners, rim and line round it,
//! under a header of its program's icon, its title and its folder, as a
//! card's of the splits. Its scroll bar at its grid's right, within the
//! box's insets.

use lokyr_render_core::{Color, Item, PlacedGlyph, Rect, Shadow, Shape};
use lokyr_text_core::{CellMetrics, FontBackend};
use lokyr_vt_core::page::Style;

use crate::cards;
use crate::font::Font;
use crate::pane::{AtlasGlyph, CellText};
use crate::scrollbar;
use crate::tree::Typeset;
use lokyr_plugin_sdk::view::FontWeight;

/// The radius of the box's corners, in points.
const RADIUS: f64 = 8.0;

/// A floating pane's shadow, in points: how far down it falls, and its
/// blur.
const SHADOW_DOWN: f64 = 4.0;
const SHADOW_BLUR: f64 = 16.0;

/// How far past a floating pane's box its shadow reaches at most, in
/// points: the room around the box that holds all that the pane draws.
pub const SHADOW_REACH: f64 = SHADOW_DOWN + 2.0 * SHADOW_BLUR;

/// The room between the box's edges and the grid, at its sides and its
/// bottom, in points, past its corners' curve.
const INSET: f64 = 6.0;

/// The room above and below the header's title, in points.
const HEADER_MARGIN: f64 = 3.0;

/// How a floating pane's close button shows, as the pointer has it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Close {
    /// The pointer elsewhere: its cross alone.
    #[default]
    Rest,
    /// The pointer over it: its cross lit, on its hover's background.
    Hovered,
    /// The pointer's button held on it: on its press's background.
    Pressed,
}

impl Close {
    /// The button's background and its cross's color, of the colors of
    /// its cross at rest and `lit`, and of its backgrounds `hover` and
    /// `pressed`.
    fn colors(
        self,
        rest: Color,
        lit: Color,
        (hover, pressed): (Color, Color),
    ) -> (Option<Color>, Color) {
        match self {
            Self::Rest => (None, rest),
            Self::Hovered => (Some(hover), lit),
            Self::Pressed => (Some(pressed), lit),
        }
    }
}

/// The radius of the corners of the close button's hover, in points.
const CLOSE_RADIUS: f64 = 4.0;

/// A card's header, in points: the room above its row, its row's height,
/// and the side of its close button, as a card's of the splits.
const CARD_TOP: f64 = 4.0;
const CARD_ROW: f64 = 26.0;
const CARD_BUTTON: f64 = 22.0;

/// The room between a card's header's icon, its title and its folder, in
/// points.
const CARD_GAP: f64 = 6.0;

/// The least room of a card's header's folder, in points, under which it
/// shows none.
const LEAST_FOLDER: f64 = 24.0;

/// The most characters of a card's header's title and folder that it
/// shapes, far more than a header's room shows.
const MOST_TITLE: usize = 256;

/// A floating pane's room in its window, in pixels from the content's top
/// left corner: its box, its header across the box's top, and its grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Room {
    /// Its box, the border's outer edges.
    pub outer: Rect,
    /// Its header, across the box's top.
    pub header: Rect,
    /// Its grid's room, of whole cells from its top left corner.
    pub grid: Rect,
    /// Its close button, a square at the header's right end, over the
    /// grid's right edge.
    pub close: Rect,
}

impl Room {
    /// The room between the box's edges and its grid's room, at its sides
    /// and its bottom, in pixels.
    pub fn inset(&self) -> u32 {
        u32::try_from(self.grid.x.saturating_sub(self.outer.x)).unwrap_or(0)
    }

    /// Where its cells are: its grid's room less `bar` pixels at its right,
    /// the room of its scroll bar where the bars show always, of none where
    /// they show over the panes.
    pub fn cells(&self, bar: u32) -> Rect {
        Rect {
            width: self.grid.width.saturating_sub(bar),
            ..self.grid
        }
    }

    /// Its scroll bar's area, on a display of `scale`: at its grid's room's
    /// right, of its height, within the box's insets, which its edges'
    /// resizes take; over its cells where the bars show over the panes, or
    /// in the room that they leave where the bars show always.
    pub fn bar(&self, scale: f32) -> Rect {
        scrollbar::area(self.grid, scale)
    }

    /// What the box holds below its header, from edge to edge: its grid's
    /// room and the insets round it, where all that its pane draws is.
    pub fn held(&self) -> Rect {
        Rect {
            y: self.outer.y.saturating_add_unsigned(self.header.height),
            height: self.outer.height.saturating_sub(self.header.height),
            ..self.outer
        }
    }

    /// This room as its box takes `outer`, as of a box whose edges move:
    /// its header of the same height across the box's top, its grid's room
    /// within the same insets, and its close button, of its size, at the
    /// header's right end.
    #[must_use]
    pub fn sized(&self, outer: Rect) -> Self {
        let inset = self.inset();
        let header = Rect {
            height: self.header.height.min(outer.height),
            ..outer
        };
        let grid = Rect {
            x: outer.x.saturating_add_unsigned(inset),
            y: outer.y.saturating_add_unsigned(header.height),
            width: outer.width.saturating_sub(2 * inset),
            height: outer.height.saturating_sub(header.height + inset),
        };
        let close = Rect {
            x: grid
                .x
                .saturating_add_unsigned(grid.width)
                .saturating_sub_unsigned(self.close.width)
                .max(grid.x),
            y: outer
                .y
                .saturating_add(self.close.y.saturating_sub(self.outer.y)),
            ..self.close
        };
        Self {
            outer,
            header,
            grid,
            close,
        }
    }
}

/// A floating pane's frame over its tab's room: its top left corner and its
/// size, each a share of the room, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shares {
    /// Its corner's share across.
    pub x: f64,
    /// Its corner's share down.
    pub y: f64,
    /// Its share across.
    pub width: f64,
    /// Its share down.
    pub height: f64,
}

/// The room of a floating pane of the frame `frame` over `content`, the
/// tab's room, of cells of `cell` pixels, on a display of `scale`: its box
/// at its shares of the room, of a cell at least each way past its header
/// and insets, within the room where it fits; of a card's header where it
/// shows as a card, `card`.
pub fn room(frame: Shares, content: Rect, cell: (u32, u32), scale: f64, card: bool) -> Room {
    let inset = (INSET * scale).round() as u32;
    let header_height = if card {
        ((CARD_TOP + CARD_ROW) * scale).round() as u32
    } else {
        cell.1 + 2 * (HEADER_MARGIN * scale).round() as u32
    };
    let (room_width, room_height) = (f64::from(content.width), f64::from(content.height));
    // Of a cell's room at least past its frame, within the tab's room.
    let width = ((frame.width * room_width).round() as u32)
        .max(cell.0 + 2 * inset)
        .min(content.width);
    let height = ((frame.height * room_height).round() as u32)
        .max(cell.1 + header_height + inset)
        .min(content.height);
    let place = |at: f64, room: f64, size: u32, edge: i32| {
        let most = (room - f64::from(size)).max(0.0);
        edge + (at * room).round().clamp(0.0, most) as i32
    };
    let outer = Rect {
        x: place(frame.x, room_width, width, content.x),
        y: place(frame.y, room_height, height, content.y),
        width,
        height,
    };
    let side = i32::try_from(inset).unwrap_or(0);
    let header = Rect {
        height: header_height.min(height),
        ..outer
    };
    let grid = Rect {
        x: outer.x + side,
        y: outer.y + i32::try_from(header.height).unwrap_or(0),
        width: width.saturating_sub(2 * inset),
        height: height.saturating_sub(header.height + inset),
    };
    // A cell's height each way, in the header's middle; a card's button,
    // in its row's middle.
    let (size, top) = if card {
        let size = ((CARD_BUTTON * scale).round() as u32).min(header.height);
        let row = ((CARD_ROW * scale).round() as u32).min(header.height);
        let top = header.height.saturating_sub(row) + row.saturating_sub(size) / 2;
        (size, top)
    } else {
        let size = cell.1.min(header.height);
        (size, (header.height - size) / 2)
    };
    let close = Rect {
        x: (grid.x + i32::try_from(grid.width).unwrap_or(0) - i32::try_from(size).unwrap_or(0))
            .max(grid.x),
        y: header.y + i32::try_from(top).unwrap_or(0),
        width: size,
        height: size,
    };
    Room {
        outer,
        header,
        grid,
        close,
    }
}

/// The colors of a floating pane's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The box's background, the terminal's.
    pub fill: Color,
    /// Its border.
    pub border: Color,
    /// The line under its header.
    pub separator: Color,
    /// Its shadow's, if it casts one.
    pub shadow: Option<Color>,
    /// Its title's.
    pub title: Color,
    /// Its close button's cross.
    pub close: Color,
    /// Its close button's cross under the pointer.
    pub close_lit: Color,
    /// Its close button's background under the pointer.
    pub close_hover: Color,
    /// Its close button's background while the pointer's button is held
    /// on it.
    pub close_pressed: Color,
}

/// The drawings of `room`'s frame, under its grid's cells: its box, the
/// line under its header, its `title`, of glyphs of `cell`'s size that
/// `glyph` gives, a cell a character, cut with an ellipsis where it would
/// reach the close button, and the button's cross, on its background as
/// the pointer has it, `close`, on a display of `scale`.
pub fn frame(
    room: &Room,
    title: &str,
    look: Look,
    cell: &CellMetrics,
    scale: f64,
    close: Close,
    mut glyph: impl FnMut(&CellText<'_>) -> Option<AtlasGlyph>,
) -> Vec<Item> {
    let border = scale.round().max(1.0) as f32;
    let shape = Shape {
        rect: room.outer,
        radius: (RADIUS * scale) as f32,
        fill: look.fill,
        border,
        border_color: look.border,
        shadow: look.shadow.map(|color| Shadow {
            x: 0.0,
            y: (SHADOW_DOWN * scale) as f32,
            blur: (SHADOW_BLUR * scale) as f32,
            color,
        }),
        arc: None,
        knockout: false,
        mark: None,
    };
    let line = Rect {
        x: room.outer.x + border as i32,
        y: room.header.y + i32::try_from(room.header.height).unwrap_or(0) - border as i32,
        width: room.outer.width.saturating_sub(2 * border as u32),
        height: border as u32,
    };
    // The title, from the grid's left edge, of the columns that the header
    // holds before the close button and a cell's gap.
    let left = room.grid.x;
    let columns = (room
        .grid
        .width
        .saturating_sub(room.close.width + cell.width)
        / cell.width.max(1)) as usize;
    let mut shown: Vec<char> = title.chars().collect();
    if shown.len() > columns {
        shown.truncate(columns.saturating_sub(1));
        shown.push('…');
    }
    let style = Style::default();
    let mut buffer = [0; 4];
    let margin = (room.header.height.saturating_sub(cell.height)) / 2;
    let baseline = room.header.y + i32::try_from(margin + cell.baseline).unwrap_or(0);
    let mut glyphs = Vec::new();
    let mut place = |text: &str, pen: i32, color: Color, glyphs: &mut Vec<PlacedGlyph>| {
        let text = CellText {
            text,
            style: &style,
            wide: false,
            dark: true,
        };
        if let Some(found) = glyph(&text) {
            glyphs.push(PlacedGlyph {
                region: found.region,
                x: pen + found.left,
                y: baseline - found.top,
                color,
                weight: found.smoothed,
            });
        }
    };
    for (column, character) in (0..).zip(shown) {
        if character == ' ' {
            continue;
        }
        let pen = left + i32::try_from(column * cell.width).unwrap_or(i32::MAX);
        place(
            character.encode_utf8(&mut buffer),
            pen,
            look.title,
            &mut glyphs,
        );
    }
    // The close button's cross, in its square's middle.
    let pen =
        room.close.x + i32::try_from(room.close.width.saturating_sub(cell.width) / 2).unwrap_or(0);
    let (under, cross) = close.colors(
        look.close,
        look.close_lit,
        (look.close_hover, look.close_pressed),
    );
    place("×", pen, cross, &mut glyphs);
    let mut shapes = vec![shape];
    if let Some(under) = under {
        shapes.push(Shape {
            rect: room.close,
            radius: (CLOSE_RADIUS * scale) as f32,
            fill: under,
            border: 0.0,
            border_color: Color::CLEAR,
            shadow: None,
            arc: None,
            knockout: false,
            mark: None,
        });
    }
    vec![
        Item::Shapes(shapes),
        Item::Rect {
            rect: line,
            color: look.separator,
        },
        Item::Glyphs(glyphs),
    ]
}

/// What a floating card's header shows of its pane: its program's icon,
/// one of the host's, its title, its program's own or else its program's
/// name, and its folder, shortened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header<'a> {
    /// Its program's icon.
    pub icon: &'a str,
    /// Its title, none of an empty one.
    pub title: &'a str,
    /// Its folder.
    pub folder: Option<&'a str>,
}

/// The colors of a floating card: its box's background, the cards' rims
/// and lines, its shadow, and its header's texts and button.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardLook {
    /// The box's background, the terminal's.
    pub fill: Color,
    /// The cards' rims, lines and the halo of the one that has the
    /// keyboard.
    pub cards: cards::Look,
    /// Its shadow's, as it floats.
    pub shadow: Option<Color>,
    /// Its title's, and its icon's.
    pub title: Color,
    /// Its folder's, and its close button's cross.
    pub secondary: Color,
    /// Its close button's cross under the pointer.
    pub close_lit: Color,
    /// Its close button's background under the pointer.
    pub close_hover: Color,
    /// Its close button's background while the pointer's button is held
    /// on it.
    pub close_pressed: Color,
}

/// The drawings of `room`'s frame as a card, under its grid's cells: its
/// box of a card's corners, its shadow as it floats, a card's halo where it
/// has the keyboard, `focused`, its line round it and its rim; its
/// `header`'s icon, title, bold, and folder, in the interface's face of
/// `font`, of thin strokes as the dark appearance has them where `dark`,
/// the title first cut of an ellipsis as the room ends, the folder after it
/// where room is left; and its close button's cross, on its background as
/// the pointer has it, `close`, on a display of `scale`.
pub fn card_frame<B: FontBackend>(
    room: &Room,
    header: Header<'_>,
    look: CardLook,
    font: &mut Font<B>,
    (scale, focused): (f64, bool),
    (close, dark): (Close, bool),
) -> Vec<Item> {
    let radius = cards::radius(scale);
    let mut shapes = vec![Shape {
        radius,
        shadow: look.shadow.map(|color| Shadow {
            x: 0.0,
            y: (SHADOW_DOWN * scale) as f32,
            blur: (SHADOW_BLUR * scale) as f32,
            color,
        }),
        ..Shape::filled(room.outer, look.fill)
    }];
    let card = cards::Card {
        room: room.outer,
        fill: look.fill,
        focused,
    };
    shapes.extend(cards::around(&[card], look.cards, scale));
    let (under, cross) = close.colors(
        look.secondary,
        look.close_lit,
        (look.close_hover, look.close_pressed),
    );
    if let Some(under) = under {
        shapes.push(Shape {
            radius: (CLOSE_RADIUS * scale) as f32,
            ..Shape::filled(room.close, under)
        });
    }
    let scale = scale as f32;
    let face = font.interface();
    let (line, ascent) = (face.line() * scale, face.ascent() * scale);
    // The header's row, under its room above, from the grid's left edge to
    // its close button, of a gap before it.
    let row_height = (CARD_ROW as f32 * scale).round();
    let row_top = room.outer.y as f32 + (CARD_TOP as f32 * scale).round();
    let middle = row_top + row_height / 2.0;
    let gap = CARD_GAP as f32 * scale;
    let left = room.grid.x as f32;
    let right = room.close.x as f32 - gap;
    let baseline = (middle - line / 2.0 + ascent).round();
    let mut glyphs = Vec::new();
    // The icon, a square of a line's height.
    let side = line.round();
    if side < right - left
        && let Some(glyph) = font.interface_icon(
            header.icon,
            (left, (middle - side / 2.0).round()),
            side,
            look.title,
            dark,
        )
    {
        glyphs.push(glyph);
    }
    let mut pen = left + side + gap;
    // The title, bold, cut where it would pass the room, of its first
    // characters alone, as a program's title may be of 64 KiB.
    let title: String = header.title.chars().take(MOST_TITLE).collect();
    let header = Header {
        title: &title,
        ..header
    };
    if !header.title.is_empty() && pen < right {
        font.set_typeset(Typeset {
            weight: FontWeight::Semibold,
            ..Typeset::default()
        });
        pen = text(
            font,
            header.title,
            (pen, baseline),
            right,
            (look.title, dark),
            &mut glyphs,
        );
        font.set_typeset(Typeset::default());
        pen += gap;
    }
    // The folder, after a dot where a title is before it, where room is
    // left.
    if let Some(folder) = header.folder
        && right - pen >= LEAST_FOLDER as f32 * scale
    {
        let folder: String = folder.chars().take(MOST_TITLE).collect();
        let shown = if header.title.is_empty() {
            folder
        } else {
            format!("· {folder}")
        };
        text(
            font,
            &shown,
            (pen, baseline),
            right,
            (look.secondary, dark),
            &mut glyphs,
        );
    }
    // The close button's cross, in its square's middle.
    let button = room.close;
    let corner = (
        button.x as f32 + (button.width as f32 - side) / 2.0,
        button.y as f32 + (button.height as f32 - side) / 2.0,
    );
    if let Some(glyph) = font.interface_icon(
        "close",
        (corner.0.round(), corner.1.round()),
        side,
        cross,
        dark,
    ) {
        glyphs.push(glyph);
    }
    vec![Item::Shapes(shapes), Item::Glyphs(glyphs)]
}

/// Adds the glyphs of `shown` from the pen at `x` on `baseline`, in pixels,
/// in `color`, of thin strokes where `dark`, to `glyphs`, cut of an
/// ellipsis where it would pass `right`; and gives where its ink ends.
fn text<B: FontBackend>(
    font: &mut Font<B>,
    shown: &str,
    (x, baseline): (f32, f32),
    right: f32,
    (color, dark): (Color, bool),
    glyphs: &mut Vec<PlacedGlyph>,
) -> f32 {
    let (placed, end) = font.interface_text(shown, (x, baseline), color, dark);
    if end <= right {
        glyphs.extend(placed);
        return end;
    }
    let scale = font.scale();
    let shortened = font.interface_shortened(shown, (right - x) / scale);
    let (placed, end) = font.interface_text(&shortened, (x, baseline), color, dark);
    glyphs.extend(placed);
    end
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shares(x: f64, y: f64, width: f64, height: f64) -> Shares {
        Shares {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn a_room_whose_box_takes_another_size_is_laid_out_as_one_of_that_size() {
        let content = Rect {
            x: 10,
            y: 20,
            width: 1000,
            height: 600,
        };
        for card in [false, true] {
            let small = room(shares(0.25, 0.25, 0.5, 0.5), content, (16, 32), 2.0, card);
            let large = room(shares(0.1, 0.5, 0.8, 0.4), content, (16, 32), 2.0, card);
            assert_ne!(small.outer, large.outer);
            // Its header across the box's top, its grid's room within its
            // insets and its button at the header's right end, as the room
            // of a box of that size from the start.
            assert_eq!(small.sized(large.outer), large);
            assert_eq!(large.sized(small.outer), small);
            assert_eq!(small.sized(small.outer), small);
            // What it holds: all of the box under its header.
            assert_eq!(small.inset(), 12);
            let held = small.held();
            assert_eq!((held.x, held.width), (small.outer.x, small.outer.width));
            assert_eq!(held.y, small.grid.y);
            assert_eq!(held.height, small.grid.height + small.inset());
            // A box too small for its header and insets holds nothing.
            let tiny = small.sized(Rect {
                width: 10,
                height: 10,
                ..small.outer
            });
            assert_eq!(
                (tiny.header.height, tiny.grid.width, tiny.grid.height),
                (10, 0, 0)
            );
            assert_eq!(tiny.close.x, tiny.grid.x);
            assert_eq!(tiny.held().height, 0);
        }
    }

    #[test]
    fn a_floating_pane_s_bar_is_at_its_grid_s_right_within_the_box_s_insets() {
        let content = Rect {
            x: 10,
            y: 20,
            width: 1000,
            height: 600,
        };
        let room = room(shares(0.25, 0.25, 0.5, 0.5), content, (16, 32), 2.0, false);
        // A bar of 15 points at a scale of 2, at the grid's room's right,
        // of its height: the box's inset, 12, between it and the box's
        // edge.
        let bar = room.bar(2.0);
        assert_eq!(
            bar,
            Rect {
                x: 718,
                y: 214,
                width: 30,
                height: 244
            }
        );
        let edge = room.outer.x + room.outer.width as i32;
        assert_eq!(edge - (bar.x + bar.width as i32), 12);
        // Its cells: the whole grid's room where the bar shows over them,
        // the room left of it where it shows always.
        assert_eq!(room.cells(0), room.grid);
        let cells = room.cells(bar.width);
        assert_eq!((cells.x, cells.y, cells.height), (272, 214, 244));
        assert_eq!(cells.x + cells.width as i32, bar.x);
        // A box narrower than its bar's room holds no cells.
        let tiny = room.sized(Rect {
            width: 40,
            ..room.outer
        });
        assert_eq!(tiny.cells(30).width, 0);
        assert!(tiny.bar(2.0).width <= tiny.grid.width);
    }

    #[test]
    fn a_floating_pane_s_room_takes_its_shares_of_the_tab_within_it() {
        let content = Rect {
            x: 10,
            y: 20,
            width: 1000,
            height: 600,
        };
        // Half and half, in the middle, at a scale of 2, of cells of 16 by
        // 32: an inset of 12 and a header of a cell and two margins of 6.
        let room = room(shares(0.25, 0.25, 0.5, 0.5), content, (16, 32), 2.0, false);
        assert_eq!(
            room.outer,
            Rect {
                x: 260,
                y: 170,
                width: 500,
                height: 300
            }
        );
        assert_eq!(room.header.height, 44);
        assert_eq!(
            room.grid,
            Rect {
                x: 272,
                y: 214,
                width: 476,
                height: 244
            }
        );
        // The close button, a cell's height square at the grid's right
        // edge, in the header's middle.
        assert_eq!(
            room.close,
            Rect {
                x: 716,
                y: 176,
                width: 32,
                height: 32
            }
        );
        // The least frame: a cell past its header and insets, within the
        // room.
        let least = super::room(
            shares(0.95, 0.95, 0.05, 0.05),
            content,
            (16, 32),
            2.0,
            false,
        );
        assert!(least.grid.width >= 16, "{least:?}");
        assert_eq!(least.grid.height, 32);
        assert!(least.outer.x + least.outer.width as i32 <= 1010);
        assert!(least.outer.y + least.outer.height as i32 <= 620);
    }

    #[test]
    fn a_floating_card_s_header_holds_its_row_under_its_room_and_its_close_button() {
        let content = Rect {
            x: 10,
            y: 20,
            width: 1000,
            height: 600,
        };
        // At a scale of 2: a header of 4 and 26 points, 60 pixels; the
        // close button, 22 points square, in its row's middle, at the
        // grid's right edge.
        let room = room(shares(0.25, 0.25, 0.5, 0.5), content, (16, 32), 2.0, true);
        assert_eq!(room.header.height, 60);
        assert_eq!(room.grid.y, room.outer.y + 60);
        assert_eq!(
            room.close,
            Rect {
                x: 748 - 44,
                y: 170 + 8 + 4,
                width: 44,
                height: 44
            }
        );
        assert_eq!(room.grid.height, 300 - 60 - 12);
    }
}
