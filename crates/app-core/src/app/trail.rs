//! The trail that the cursor leaves as it jumps, which the platform draws
//! and animates by itself: which jumps leave one, from where, and of what
//! shape and color. A step to a cell beside leaves none, nor does a scroll,
//! nor what a program prints of its own.

use std::time::Instant;

use lokyr_platform_core::{LayerPlace, Platform, Point, Size, Slide, Trail, WindowId};
use lokyr_render_core::CellCursor;
use lokyr_ui_core::cursor;

use super::frame::easing_of;

/// A window's trail that shows, and when it started.
pub(crate) type Shown = Option<(Trail, Instant)>;

/// A move of the cursor's layer: where it showed, and where it shows; the
/// shape that it shows, in its own cells; those cells' width and height, in
/// pixels, and the pixels of a point; and how it slides there, if it does.
pub(super) struct Move<'a> {
    pub(super) was: Option<LayerPlace>,
    pub(super) is: Option<LayerPlace>,
    pub(super) shape: &'a CellCursor,
    pub(super) cell: (u32, u32),
    pub(super) scale: f64,
    pub(super) slide: Option<Slide>,
}

/// Shows in `window` the trail of `moved`, at `now`, if it leaves one, in
/// place of `shown`'s, from whose tail it goes on where it shows still.
pub(super) fn follow(
    platform: &mut dyn Platform,
    window: WindowId,
    shown: &mut Shown,
    moved: &Move<'_>,
    now: Instant,
) {
    if let Some(trail) = trail_of(moved, shown.as_ref(), now) {
        platform.show_trail(window, Some(&trail));
        *shown = Some((trail, now));
    }
}

/// Takes `window`'s trail away, if one shows at `now`, as what it goes over
/// moved, or went.
pub(super) fn end(platform: &mut dyn Platform, window: WindowId, shown: &mut Shown, now: Instant) {
    if shown
        .take()
        .is_some_and(|(trail, start)| now < start + trail.duration)
    {
        platform.show_trail(window, None);
    }
}

/// The trail of `moved`, at `now`, whose tail starts where that of `last`
/// is, while it shows; `None` of a step, and of a cursor that did not show.
fn trail_of(moved: &Move<'_>, last: Option<&(Trail, Instant)>, now: Instant) -> Option<Trail> {
    let (was, is) = (moved.was?, moved.is?);
    let points = |pixels: f64| pixels / moved.scale;
    let (width, height) = moved.cell;
    let columns = (is.origin.x - was.origin.x) / points(f64::from(width));
    let rows = (is.origin.y - was.origin.y) / points(f64::from(height));
    if !cursor::leaves_trail(columns, rows) {
        return None;
    }
    // The box of the cursor's shape in its cells, as a bar's or an
    // underline's is a part of them.
    let parts = moved.shape.rects(0, 0, width, height);
    let left = parts.iter().map(|part| part.x).min()?;
    let top = parts.iter().map(|part| part.y).min()?;
    let right = parts
        .iter()
        .map(|part| i64::from(part.x) + i64::from(part.width))
        .max()?;
    let bottom = parts
        .iter()
        .map(|part| i64::from(part.y) + i64::from(part.height))
        .max()?;
    let corner = |of: Point| Point {
        x: of.x + points(f64::from(left)),
        y: of.y + points(f64::from(top)),
    };
    let head = corner(was.origin);
    let tail = last
        .filter(|(trail, start)| now < *start + trail.duration)
        .map_or(head, |(trail, start)| {
            trail.tail_at(now.saturating_duration_since(*start))
        });
    let color = moved.shape.color;
    Some(Trail {
        tail,
        head,
        to: corner(is.origin),
        size: Size {
            // A shape's box is within its cells, whose pixels an `f64`
            // holds.
            width: points((right - i64::from(left)) as f64),
            height: points((bottom - i64::from(top)) as f64),
        },
        color: [
            f64::from(color.red),
            f64::from(color.green),
            f64::from(color.blue),
            f64::from(color.alpha * cursor::TRAIL_OPACITY),
        ],
        duration: cursor::TRAIL,
        easing: easing_of(cursor::TRAIL_CURVE),
        // A layer of another size, as over a wide character, goes at once.
        slide: moved.slide.filter(|_| was.size == is.size),
    })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use lokyr_platform_core::Easing;
    use lokyr_render_core::{Color, CursorShape};

    use super::*;

    /// A cursor of `shape`, of two pixels, of the color of sRGB's half red.
    fn cursor(shape: CursorShape) -> CellCursor {
        CellCursor {
            column: 0,
            row: 0,
            columns: 1,
            shape,
            thickness: 2,
            length: 1.0,
            color: Color {
                red: 0.5,
                green: 0.0,
                blue: 0.25,
                alpha: 1.0,
            },
        }
    }

    /// The cursor's layer at a cell of 8 by 20 points.
    fn at(column: f64, row: f64) -> Option<LayerPlace> {
        Some(LayerPlace {
            origin: Point {
                x: 5.0 + column * 8.0,
                y: 30.0 + row * 20.0,
            },
            size: Size {
                width: 8.0,
                height: 20.0,
            },
            blink: None,
            slide: None,
        })
    }

    fn moved(shape: &CellCursor, was: Option<LayerPlace>, is: Option<LayerPlace>) -> Move<'_> {
        Move {
            was,
            is,
            shape,
            cell: (16, 40),
            scale: 2.0,
            slide: None,
        }
    }

    #[test]
    fn a_jump_leaves_a_trail_and_a_step_none() {
        let block = cursor(CursorShape::Block);
        let now = Instant::now();
        let of = |to: Option<LayerPlace>| trail_of(&moved(&block, at(10.0, 5.0), to), None, now);
        // A cell or two along, or a row up or down, whichever way.
        for (column, row) in [
            (10.0, 5.0),
            (11.0, 5.0),
            (8.0, 5.0),
            (12.0, 5.0),
            (10.0, 6.0),
            (12.0, 4.0),
        ] {
            assert_eq!(of(at(column, row)), None, "{column} {row}");
        }
        for (column, row) in [
            (13.0, 5.0),
            (7.0, 5.0),
            (10.0, 7.0),
            (10.0, 3.0),
            (0.0, 6.0),
        ] {
            assert!(of(at(column, row)).is_some(), "{column} {row}");
        }
        // Nor of a step whose place in points is not a whole cell's.
        assert_eq!(of(at(12.001, 5.0)), None);
        assert_eq!(of(at(10.0, 6.001)), None);
        // Of a cursor that did not show, or shows no more, none.
        assert_eq!(of(None), None);
        assert_eq!(
            trail_of(&moved(&block, None, at(30.0, 5.0)), None, now),
            None
        );
    }

    #[test]
    fn a_trail_goes_from_the_cell_left_to_the_cursor_s_of_its_shape_and_color() {
        let now = Instant::now();
        let trail = |shape| {
            let shape = cursor(shape);
            trail_of(&moved(&shape, at(10.0, 5.0), at(30.0, 7.0)), None, now).unwrap()
        };
        let block = trail(CursorShape::Block);
        let point = |x, y| Point { x, y };
        assert_eq!(block.tail, point(85.0, 130.0));
        assert_eq!(block.head, block.tail);
        assert_eq!(block.to, point(245.0, 170.0));
        assert_eq!((block.size.width, block.size.height), (8.0, 20.0));
        assert_eq!(block.color[..3], [0.5, 0.0, 0.25]);
        assert!((block.color[3] - 0.6).abs() < 1e-6);
        assert_eq!(
            (block.duration, block.easing, block.slide),
            (Duration::from_millis(250), Easing::EaseOut, None)
        );
        // A hollow block's, of its edges' box; a bar's and an underline's of
        // theirs, two pixels, a point.
        assert_eq!(trail(CursorShape::Hollow), block);
        let bar = trail(CursorShape::Bar);
        assert_eq!((bar.tail, bar.to), (block.tail, block.to));
        assert_eq!((bar.size.width, bar.size.height), (1.0, 20.0));
        let underline = trail(CursorShape::Underline);
        assert_eq!(underline.tail, point(85.0, 149.0));
        assert_eq!(underline.to, point(245.0, 189.0));
        assert_eq!((underline.size.width, underline.size.height), (8.0, 1.0));
        // Half as wide, in the middle of the cell.
        let half = CellCursor {
            length: 0.5,
            ..cursor(CursorShape::Underline)
        };
        let half = trail_of(&moved(&half, at(10.0, 5.0), at(30.0, 7.0)), None, now).unwrap();
        assert_eq!(
            (half.tail, half.to),
            (point(87.0, 149.0), point(247.0, 189.0))
        );
        assert_eq!((half.size.width, half.size.height), (4.0, 1.0));
    }

    #[test]
    fn a_trail_goes_on_from_where_the_tail_of_the_one_before_is_while_it_shows() {
        let block = cursor(CursorShape::Block);
        let start = Instant::now();
        let first = trail_of(&moved(&block, at(10.0, 5.0), at(30.0, 5.0)), None, start).unwrap();
        let shown = (first, start);
        let next = |millis| {
            let now = start + Duration::from_millis(millis);
            let moved = moved(&block, at(30.0, 5.0), at(30.0, 9.0));
            trail_of(&moved, Some(&shown), now).unwrap()
        };
        let on = next(100);
        assert_eq!(on.tail, first.tail_at(Duration::from_millis(100)));
        assert!(on.tail.x > first.tail.x && on.tail.x < first.to.x);
        assert_eq!((on.head, on.to.y), (first.to, 210.0));
        // At its end and after it, from where the cursor was.
        assert_eq!(next(250).tail, first.to);
        assert_eq!(next(400).tail, first.to);
    }

    #[test]
    fn a_trail_s_head_slides_as_the_cursor_s_layer_does() {
        let block = cursor(CursorShape::Block);
        let slide = Some(Slide {
            duration: Duration::from_millis(80),
            easing: Easing::EaseOut,
        });
        let of = |is: Option<LayerPlace>| {
            let moved = Move {
                slide,
                ..moved(&block, at(10.0, 5.0), is)
            };
            trail_of(&moved, None, Instant::now()).unwrap().slide
        };
        assert_eq!(of(at(30.0, 5.0)), slide);
        // Onto a wide character, a layer of another size, which goes there
        // at once.
        let wide = at(30.0, 5.0).map(|mut place| {
            place.size.width = 16.0;
            place
        });
        assert_eq!(of(wide), None);
    }
}
