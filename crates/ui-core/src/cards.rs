//! A tab's panes as cards: each pane's room a box of rounded corners of its
//! background, of a light rim along its edges inside and a dark line
//! outside, the window's background of the gap's color between the cards
//! and around them, in place of the lines that divide the panes; the card
//! that has the keyboard raised over the others by a shadow round it.

use lokyr_render_core::{Color, Item, Mark, Rect, Shape};

/// The radius of a card's corners, in points.
pub const RADIUS: f64 = 10.0;

/// The room between two cards, and between the cards and the edges of the
/// room that they share, in points.
pub const GAP: f64 = 6.0;

/// How far the glow of a card's rim reaches inward from its top and bottom
/// edges, in points.
const GLOW: f64 = 5.0;

/// The glow's share of the rim's color.
const GLOW_SHARE: f32 = 0.3;

/// The share of a rim's color along a card's sides in the dark appearance,
/// as light runs along a glass's top and bottom edges.
pub const SIDES: f32 = 0.4;

/// The blur of the shadow round the card that has the keyboard, in points.
const HALO: f64 = 8.0;

/// A card's colors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The window's background between the cards, which takes their
    /// corners' place too.
    pub gap: Color,
    /// The rim along each card's edges.
    pub border: Color,
    /// The rim of the card that has the keyboard.
    pub focused_border: Color,
    /// The line round each card, outside it.
    pub outline: Color,
    /// The shadow round the card that has the keyboard.
    pub shadow: Color,
    /// The rim's share of its color along a card's sides, from 0 to 1: the
    /// light of a glass's edges where it is below 1.
    pub sides: f32,
    /// Whether the cards' boxes and their corners take the place of what
    /// is under them, rather than going over it, as a translucent window's
    /// backgrounds do, so that they show its opacity.
    pub knockout: bool,
}

/// A pane's card: its room, in pixels, its background, of the window's
/// opacity, and whether its pane has the keyboard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    /// Its room, the rim's outer edges.
    pub room: Rect,
    /// Its background.
    pub fill: Color,
    /// Whether its pane has the keyboard.
    pub focused: bool,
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

/// `cards`, the one that has the keyboard last, so that what it draws goes
/// over the others'.
fn in_order(cards: &[Card]) -> impl Iterator<Item = &Card> {
    let others = cards.iter().filter(|card| !card.focused);
    others.chain(cards.iter().filter(|card| card.focused))
}

/// The boxes of `cards`, under the panes' cells, which draw nothing where
/// they show their default background: each card's room, of rounded corners
/// on a display of `scale`, filled with its background.
pub fn boxes(cards: &[Card], look: Look, scale: f64) -> Item {
    let radius = radius(scale);
    Item::Shapes(
        in_order(cards)
            .map(|card| Shape {
                radius,
                knockout: look.knockout,
                ..Shape::filled(card.room, card.fill)
            })
            .collect(),
    )
}

/// The edges of `cards`, over what the panes drew, on a display of `scale`:
/// each card's corners, of the gap's color, which cut what drew past them;
/// the shadow round the card that has the keyboard, outside it; each card's
/// line round it, a pixel wide; and its rim inside its edges, a point wide,
/// and its glow, the brighter rim the keyboard's card's.
pub fn edges(cards: &[Card], look: Look, scale: f64) -> Item {
    let radius = radius(scale);
    let corners = cards.iter().map(|card| Shape {
        radius,
        mark: Some(Mark::Corners),
        knockout: look.knockout,
        ..Shape::filled(card.room, look.gap)
    });
    Item::Shapes(corners.chain(around(cards, look, scale)).collect())
}

/// The lines round `cards` and along their edges, on a display of `scale`,
/// as [`edges`] draws them past their corners: the shadow round the card
/// that has the keyboard, each card's line round it, and its rim and glow;
/// a floating pane's, whose corners show what is under them.
pub fn around(cards: &[Card], look: Look, scale: f64) -> Vec<Shape> {
    let radius = radius(scale);
    let halo = cards.iter().filter(|card| card.focused).map(|card| Shape {
        radius,
        mark: Some(Mark::Halo((HALO * scale) as f32)),
        ..Shape::filled(card.room, look.shadow)
    });
    let outlines = cards.iter().map(|card| {
        let room = Rect {
            x: card.room.x - 1,
            y: card.room.y - 1,
            width: card.room.width + 2,
            height: card.room.height + 2,
        };
        Shape {
            radius: radius + 1.0,
            ..border(room, 1.0, look.outline, scale)
        }
    });
    let width = scale.round().max(1.0) as f32;
    let reach = (GLOW * scale) as f32;
    let rims = in_order(cards).map(|card| {
        let color = if card.focused {
            look.focused_border
        } else {
            look.border
        };
        Shape {
            radius,
            border_color: color,
            mark: Some(Mark::Rim {
                width,
                sides: look.sides,
                reach,
            }),
            ..Shape::filled(card.room, color.with_alpha(color.alpha * GLOW_SHARE))
        }
    });
    halo.chain(outlines).chain(rims).collect()
}

/// A line of `width` pixels along the inside of a card's `room`, of its
/// rounded corners on a display of `scale`, in `color`: the ring of a pane
/// that takes its window's broadcast.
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
    fn the_boxes_go_under_and_the_corners_shadow_lines_and_rims_over() {
        let look = Look {
            gap: Color::BLACK,
            border: Color::WHITE.with_alpha(0.16),
            focused_border: Color::WHITE.with_alpha(0.32),
            outline: Color::BLACK.with_alpha(0.5),
            shadow: Color::BLACK.with_alpha(0.4),
            sides: 0.4,
            knockout: true,
        };
        let cards = [
            Card {
                room: rect(12, 12, 400, 300),
                fill: Color::from_rgb8(30, 30, 32),
                focused: true,
            },
            Card {
                room: rect(424, 12, 400, 300),
                fill: Color::from_rgb8(24, 24, 26),
                focused: false,
            },
        ];
        let Item::Shapes(boxes) = boxes(&cards, look, 2.0) else {
            panic!("shapes");
        };
        // The keyboard's card last.
        assert_eq!(boxes.len(), 2);
        assert_eq!(boxes[0].rect, cards[1].room);
        assert_eq!(boxes[1].fill, cards[0].fill);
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
        // keyboard's card's shadow, the lines round each, a pixel past it,
        // and the rims, the keyboard's card's last and brighter.
        assert_eq!(edges.len(), 7);
        assert!(edges[..2].iter().all(|shape| {
            shape.mark == Some(Mark::Corners) && shape.fill == Color::BLACK && shape.knockout
        }));
        assert_eq!(edges[2].mark, Some(Mark::Halo(16.0)));
        assert_eq!(edges[2].rect, cards[0].room);
        assert_eq!(edges[2].fill, look.shadow);
        assert!(edges[3..5].iter().all(|shape| {
            (shape.border - 1.0).abs() < f32::EPSILON && shape.border_color == look.outline
        }));
        assert_eq!(edges[4].rect, rect(423, 11, 402, 302));
        let rim = Mark::Rim {
            width: 2.0,
            sides: 0.4,
            reach: 10.0,
        };
        assert!(edges[5..].iter().all(|shape| shape.mark == Some(rim)));
        assert_eq!(edges[5].border_color, look.border);
        assert_eq!(edges[6].rect, cards[0].room);
        assert_eq!(edges[6].border_color, look.focused_border);
    }
}
