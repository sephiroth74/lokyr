//! A tab's panes as cards: each pane's room a box of rounded corners of its
//! background and of a hairline border, the window's background of the
//! gap's color between the cards and around them, in place of the lines
//! that divide the panes.

use lokyr_render_core::{Color, Item, Mark, Rect, Shape};

/// The radius of a card's corners, in points.
pub const RADIUS: f64 = 10.0;

/// The room between two cards, and between the cards and the edges of the
/// room that they share, in points.
pub const GAP: f64 = 6.0;

/// A card's colors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The window's background between the cards, which takes their
    /// corners' place too.
    pub gap: Color,
    /// The border round each card.
    pub border: Color,
    /// Whether the cards' boxes and their corners take the place of what
    /// is under them, rather than going over it, as a translucent window's
    /// backgrounds do, so that they show its opacity.
    pub knockout: bool,
}

/// A pane's card: its room, in pixels, and its background, of the window's
/// opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    /// Its room, the border's outer edges.
    pub room: Rect,
    /// Its background.
    pub fill: Color,
}

/// The radius of the cards' corners, in pixels, on a display of `scale`.
pub fn radius(scale: f64) -> f32 {
    (RADIUS * scale) as f32
}

/// The room between two cards, in pixels, on a display of `scale`.
pub fn gap(scale: f64) -> u32 {
    // A cast from a float saturates.
    (GAP * scale).round() as u32
}

/// The room of a card round a pane's `grid`, in pixels: its `padding` at
/// its left and right, and at its top and bottom, and `bar` pixels more at
/// its right, of its scroll bar's room.
pub fn room_of(grid: Rect, (x, y): (u32, u32), bar: u32) -> Rect {
    let inset = |pixels: u32| i32::try_from(pixels).unwrap_or(i32::MAX);
    Rect {
        x: grid.x.saturating_sub(inset(x)),
        y: grid.y.saturating_sub(inset(y)),
        width: grid.width.saturating_add(2 * x).saturating_add(bar),
        height: grid.height.saturating_add(2 * y),
    }
}

/// The boxes of `cards`, under the panes' cells, which draw nothing where
/// they show their default background: each card's room, of rounded corners
/// on a display of `scale`, filled with its background.
pub fn boxes(cards: &[Card], look: Look, scale: f64) -> Item {
    let radius = radius(scale);
    Item::Shapes(
        cards
            .iter()
            .map(|card| Shape {
                radius,
                knockout: look.knockout,
                ..Shape::filled(card.room, card.fill)
            })
            .collect(),
    )
}

/// The edges of `cards`, over what the panes drew: each card's corners, of
/// the gap's color, which cut what drew past them, then its border, a point
/// wide, on a display of `scale`.
pub fn edges(cards: &[Card], look: Look, scale: f64) -> Item {
    let radius = radius(scale);
    let width = scale.round().max(1.0) as f32;
    let corners = cards.iter().map(|card| Shape {
        radius,
        mark: Some(Mark::Corners),
        knockout: look.knockout,
        ..Shape::filled(card.room, look.gap)
    });
    let borders = cards
        .iter()
        .map(|card| border(card.room, width, look.border, scale));
    Item::Shapes(corners.chain(borders).collect())
}

/// A line of `width` pixels along the inside of a card's `room`, of its
/// rounded corners on a display of `scale`, in `color`: its border, or the
/// ring of a pane that takes its window's broadcast.
pub fn border(room: Rect, width: f32, color: Color, scale: f64) -> Shape {
    Shape {
        radius: radius(scale),
        border: width,
        border_color: color,
        ..Shape::filled(room, Color::CLEAR)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: i32, y: i32, width: u32, height: u32) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn a_card_s_room_holds_its_grid_its_padding_and_its_bar() {
        let grid = rect(20, 30, 400, 300);
        assert_eq!(room_of(grid, (8, 4), 0), rect(12, 26, 416, 308));
        assert_eq!(room_of(grid, (8, 4), 15), rect(12, 26, 431, 308));
        // At the edge, of no room past it.
        assert_eq!(room_of(rect(0, 0, 10, 10), (0, 0), 0), rect(0, 0, 10, 10));
    }

    #[test]
    fn the_boxes_go_under_and_the_corners_and_borders_over() {
        let look = Look {
            gap: Color::BLACK,
            border: Color::WHITE.with_alpha(0.08),
            knockout: true,
        };
        let cards = [
            Card {
                room: rect(12, 12, 400, 300),
                fill: Color::from_rgb8(30, 30, 32),
            },
            Card {
                room: rect(424, 12, 400, 300),
                fill: Color::from_rgb8(40, 40, 42),
            },
        ];
        let Item::Shapes(boxes) = boxes(&cards, look, 2.0) else {
            panic!("shapes");
        };
        assert_eq!(boxes.len(), 2);
        assert_eq!(boxes[1].rect, cards[1].room);
        assert_eq!(boxes[1].fill, cards[1].fill);
        assert!((boxes[0].radius - 20.0).abs() < f32::EPSILON);
        assert!(
            boxes
                .iter()
                .all(|shape| shape.knockout && shape.mark.is_none())
        );
        let Item::Shapes(edges) = edges(&cards, look, 2.0) else {
            panic!("shapes");
        };
        // The corners of each card first, of the gap's color, then the
        // borders, two pixels wide, over them.
        assert_eq!(edges.len(), 4);
        assert!(edges[..2].iter().all(|shape| {
            shape.mark == Some(Mark::Corners) && shape.fill == Color::BLACK && shape.knockout
        }));
        assert!(edges[2..].iter().all(|shape| {
            shape.mark.is_none()
                && shape.fill == Color::CLEAR
                && (shape.border - 2.0).abs() < f32::EPSILON
                && shape.border_color == look.border
        }));
        assert_eq!(edges[3].rect, cards[1].room);
    }
}
