//! A pane's badge over its grid's top right corner: a small square of
//! rounded corners, of a panel's background and border, of an icon in its
//! middle, as the lock of a pane that takes no input.

use lokyr_render_core::{Color, Item, Rect, Shape};
use lokyr_text_core::FontBackend;

use crate::font::Font;

/// The badge's side, in points.
const SIDE: f64 = 18.0;

/// Its gap from the grid's top edge and right edge, in points.
const INSET: f64 = 4.0;

/// The radius of its corners, in points.
const RADIUS: f64 = 5.0;

/// Its icon's side, in points.
const ICON: f64 = 12.0;

/// The colors of a badge: its background, its border and its icon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// Its background.
    pub fill: Color,
    /// Its border.
    pub border: Color,
    /// Its icon.
    pub icon: Color,
}

/// The room of a badge over the top right corner of `grid`, in pixels at
/// `scale`, within the grid; none of a grid too small to hold it with its
/// gaps.
#[must_use]
pub fn room(grid: Rect, scale: f64) -> Option<Rect> {
    // Casts from floats saturate.
    let side = (SIDE * scale).round().max(1.0) as u32;
    let inset = (INSET * scale).round().max(0.0) as u32;
    let needs = side.checked_add(inset.checked_mul(2)?)?;
    if grid.width < needs || grid.height < needs {
        return None;
    }
    let right = i64::from(grid.x) + i64::from(grid.width) - i64::from(inset) - i64::from(side);
    Some(Rect {
        x: i32::try_from(right).ok()?,
        y: grid.y.checked_add(i32::try_from(inset).ok()?)?,
        width: side,
        height: side,
    })
}

/// The width at the right of `grid` that its badge keeps, in pixels at
/// `scale`: the badge and its gap on either side, which what lies across
/// the grid's top, as a header's pill at its right, ends before; none of a
/// grid too small to hold a badge.
#[must_use]
pub fn kept_width(grid: Rect, scale: f64) -> u32 {
    let Some(rect) = room(grid, scale) else {
        return 0;
    };
    let inset = (INSET * scale).round().max(0.0) as i64;
    let right = i64::from(grid.x) + i64::from(grid.width);
    u32::try_from(right - i64::from(rect.x) + inset).unwrap_or(0)
}

/// The badge of the interface's icon `icon` over the top right corner of
/// `grid`, in pixels at `scale`, its icon of thin strokes where `dark`:
/// nothing of a grid too small to hold it.
pub fn badge<B: FontBackend>(
    grid: Rect,
    icon: &str,
    look: Look,
    font: &mut Font<B>,
    (scale, dark): (f64, bool),
) -> Vec<Item> {
    let Some(rect) = room(grid, scale) else {
        return Vec::new();
    };
    let shape = Shape {
        radius: (RADIUS * scale) as f32,
        border: scale.round().max(1.0) as f32,
        border_color: look.border,
        ..Shape::filled(rect, look.fill)
    };
    let mut items = vec![Item::Shapes(vec![shape])];
    // The icon in the square's middle, on whole pixels.
    let side = (ICON * scale).round() as f32;
    let corner = (
        (rect.x as f32 + (rect.width as f32 - side) / 2.0).round(),
        (rect.y as f32 + (rect.height as f32 - side) / 2.0).round(),
    );
    if let Some(glyph) = font.interface_icon(icon, corner, side, look.icon, dark) {
        items.push(Item::Glyphs(vec![glyph]));
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(width: u32, height: u32) -> Rect {
        Rect {
            x: 100,
            y: 50,
            width,
            height,
        }
    }

    #[test]
    fn a_badge_sits_at_its_grid_s_top_right_corner_within_its_gaps() {
        for scale in [1.0, 2.0, 1.5] {
            let room = room(grid(800, 600), scale).unwrap();
            let side = (SIDE * scale).round() as u32;
            let inset = (INSET * scale).round() as i32;
            assert_eq!((room.width, room.height), (side, side), "{scale}");
            assert_eq!(room.y, 50 + inset, "{scale}");
            assert_eq!(
                room.x + i32::try_from(side).unwrap() + inset,
                100 + 800,
                "{scale}"
            );
        }
    }

    #[test]
    fn a_badge_keeps_its_side_and_a_gap_either_side_of_it() {
        // At a scale of 2: a side of 36 pixels and gaps of 8.
        assert_eq!(kept_width(grid(800, 600), 2.0), 36 + 2 * 8);
        assert_eq!(kept_width(grid(800, 600), 1.0), 18 + 2 * 4);
        // What ends at its left edge leaves a gap before the badge.
        let room = room(grid(800, 600), 2.0).unwrap();
        assert_eq!(
            100 + 800 - kept_width(grid(800, 600), 2.0) as i32,
            room.x - 8
        );
        // None of a grid too small for a badge.
        assert_eq!(kept_width(grid(51, 600), 2.0), 0);
    }

    #[test]
    fn a_grid_too_small_for_a_badge_and_its_gaps_holds_none() {
        // At a scale of 2: a side of 36 pixels and gaps of 8.
        assert!(room(grid(52, 600), 2.0).is_some());
        assert!(room(grid(51, 600), 2.0).is_none());
        assert!(room(grid(600, 51), 2.0).is_none());
        assert!(room(grid(0, 0), 1.0).is_none());
    }

    #[test]
    fn a_grid_at_the_far_edge_of_the_coordinates_holds_no_badge_that_overflows() {
        let far = Rect {
            x: i32::MAX - 10,
            y: i32::MAX - 10,
            width: 200,
            height: 200,
        };
        // Its room's top would pass the coordinates: none, of no panic.
        assert!(room(far, 1.0).is_none());
    }
}
