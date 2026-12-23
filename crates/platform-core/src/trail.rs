//! The trail that the cursor leaves as it goes to a cell further than the
//! next: where its tail and its head are as the time passes, and the
//! outline between them, which a platform draws and animates by itself.

use std::time::Duration;

use crate::{Easing, Point, Size, Slide};

/// A trail of the cursor, from the cell that it left to the one where it
/// is, under the cursor's layer, which the window server draws and
/// animates without the app: the shape of the cursor drawn out from its
/// tail to its head, of no color at the tail, whose tail goes to the cursor
/// as it all fades.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trail {
    /// Where its tail starts: the top left corner of the cursor's shape
    /// there, in points from the content's.
    pub tail: Point,
    /// Where the cursor's shape was, which slides from there as `slide`
    /// says.
    pub head: Point,
    /// Where the cursor's shape is now, where the tail ends.
    pub to: Point,
    /// The size of the cursor's shape, in points.
    pub size: Size,
    /// Its color at the cursor: sRGB's encoded components, from 0 to 1, and
    /// its opacity as it starts.
    pub color: [f64; 4],
    /// How long its tail takes to reach the cursor, and the trail to fade.
    pub duration: Duration,
    /// The tail's curve.
    pub easing: Easing,
    /// How the cursor itself slides to its place; `None` where it went
    /// there at once.
    pub slide: Option<Slide>,
}

impl Trail {
    /// The top left corner of its tail, `passed` after its start.
    pub fn tail_at(&self, passed: Duration) -> Point {
        between(
            self.tail,
            self.to,
            self.easing.at(share(passed, self.duration)),
        )
    }

    /// The top left corner of its head, `passed` after its start: the
    /// cursor's, on its way while it slides.
    pub fn head_at(&self, passed: Duration) -> Point {
        self.slide.map_or(self.to, |slide| {
            let part = slide.easing.at(share(passed, slide.duration));
            between(self.head, self.to, part)
        })
    }

    /// The corners of its outline `passed` after its start, clockwise from
    /// the top's left: of what the cursor's shape covers as it goes from
    /// the tail to the head. Always eight, some of them alike or on a line,
    /// each going on from where it was a moment before, so that a platform
    /// animates the outline corner by corner.
    pub fn outline(&self, passed: Duration) -> [Point; 8] {
        let (tail, head) = (self.tail_at(passed), self.head_at(passed));
        let Size { width, height } = self.size;
        // Which of the two ends reaches furthest up, right, down and left.
        let end = |head_is: bool| if head_is { head } else { tail };
        let up = end(head.y < tail.y);
        let right = end(head.x > tail.x);
        let down = end(head.y > tail.y);
        let left = end(head.x < tail.x);
        let corner = |of: Point, x: f64, y: f64| Point {
            x: of.x + x,
            y: of.y + y,
        };
        [
            corner(up, 0.0, 0.0),
            corner(up, width, 0.0),
            corner(right, width, 0.0),
            corner(right, width, height),
            corner(down, width, height),
            corner(down, 0.0, height),
            corner(left, 0.0, height),
            corner(left, 0.0, 0.0),
        ]
    }

    /// The box that holds it, from its start to its end: its top left
    /// corner and its size.
    pub fn within(&self) -> (Point, Size) {
        let (tail, head, to) = (self.tail, self.head, self.to);
        let (left, top) = (tail.x.min(head.x).min(to.x), tail.y.min(head.y).min(to.y));
        let (right, bottom) = (
            tail.x.max(head.x).max(to.x) + self.size.width,
            tail.y.max(head.y).max(to.y) + self.size.height,
        );
        let size = Size {
            width: right - left,
            height: bottom - top,
        };
        (Point { x: left, y: top }, size)
    }
}

/// The part of `whole` that `passed` is, from 0 to 1.
fn share(passed: Duration, whole: Duration) -> f64 {
    if passed >= whole {
        return 1.0;
    }
    passed.as_secs_f64() / whole.as_secs_f64()
}

/// The point `part` of the way from `from` to `to`.
fn between(from: Point, to: Point, part: f64) -> Point {
    Point {
        x: from.x + (to.x - from.x) * part,
        y: from.y + (to.y - from.y) * part,
    }
}

impl Easing {
    /// How far a change along this curve is at `part` of its time, both
    /// from 0 to 1: the curves of the system's animations, each a cubic
    /// Bézier's from (0, 0) to (1, 1).
    pub fn at(self, part: f64) -> f64 {
        let part = part.clamp(0.0, 1.0);
        // The control points' times; their values are 0 and 1.
        let (first, second) = match self {
            Self::Linear => return part,
            Self::EaseIn => (0.42, 1.0),
            Self::EaseOut => (0.0, 0.58),
            Self::EaseInOut => (0.42, 0.58),
        };
        let bezier = |one: f64, two: f64, at: f64| {
            let left = 1.0 - at;
            3.0 * left * left * at * one + 3.0 * left * at * at * two + at * at * at
        };
        // The curve's place at that time, which grows with it, halved to.
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..40 {
            let middle = (low + high) / 2.0;
            if bezier(first, second, middle) < part {
                low = middle;
            } else {
                high = middle;
            }
        }
        bezier(0.0, 1.0, (low + high) / 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHAPE: Size = Size {
        width: 8.0,
        height: 16.0,
    };

    fn point(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    fn trail(tail: Point, to: Point) -> Trail {
        Trail {
            tail,
            head: tail,
            to,
            size: SHAPE,
            color: [1.0; 4],
            duration: Duration::from_millis(200),
            easing: Easing::EaseOut,
            slide: None,
        }
    }

    /// The area within `outline`, positive of corners that go round
    /// clockwise.
    fn area(outline: &[Point; 8]) -> f64 {
        (0..8)
            .map(|at| {
                let (one, next) = (outline[at], outline[(at + 1) % 8]);
                (one.x * next.y - next.x * one.y) / 2.0
            })
            .sum()
    }

    #[test]
    fn a_curve_goes_from_its_start_to_its_end_as_its_name_says() {
        let of = |easing: Easing| [0.0, 0.25, 0.5, 0.75, 1.0].map(|part| easing.at(part));
        assert_eq!(of(Easing::Linear), [0.0, 0.25, 0.5, 0.75, 1.0]);
        // The curves' values, of the Bezier curves of these control points.
        let near = |easing: Easing, expected: [f64; 5]| {
            for (found, expected) in of(easing).into_iter().zip(expected) {
                assert!(
                    (found - expected).abs() < 1e-3,
                    "{easing:?}: {found} {expected}"
                );
            }
        };
        near(Easing::EaseIn, [0.0, 0.0935, 0.3154, 0.6219, 1.0]);
        near(Easing::EaseOut, [0.0, 0.3781, 0.6846, 0.9065, 1.0]);
        near(Easing::EaseInOut, [0.0, 0.1292, 0.5, 0.8708, 1.0]);
        // Past its time, its end.
        assert_eq!(Easing::EaseOut.at(2.0), 1.0);
        assert_eq!(Easing::EaseIn.at(-1.0), Easing::EaseIn.at(0.0));
    }

    #[test]
    fn a_trail_s_tail_goes_to_the_cursor_which_slides_ahead_of_it() {
        let at_once = trail(point(10.0, 20.0), point(110.0, 60.0));
        let millis = Duration::from_millis;
        assert_eq!(at_once.tail_at(millis(0)), point(10.0, 20.0));
        assert_eq!(at_once.tail_at(millis(200)), point(110.0, 60.0));
        assert_eq!(at_once.tail_at(millis(900)), point(110.0, 60.0));
        // On the line between the two, past its middle at half its time.
        let half = at_once.tail_at(millis(100));
        assert!((half.x - 78.46).abs() < 0.1, "{half:?}");
        assert!((half.y - 47.38).abs() < 0.1, "{half:?}");
        // A cursor that went there at once is there from the start.
        assert_eq!(at_once.head_at(millis(0)), point(110.0, 60.0));
        // One that slides goes there from where it was, ahead of the tail.
        let sliding = Trail {
            slide: Some(Slide {
                duration: millis(80),
                easing: Easing::EaseOut,
            }),
            ..at_once
        };
        assert_eq!(sliding.head_at(millis(0)), point(10.0, 20.0));
        assert_eq!(sliding.head_at(millis(80)), point(110.0, 60.0));
        // By its own curve and time.
        let half = sliding.head_at(millis(40));
        assert!((half.x - 78.46).abs() < 0.1, "{half:?}");
        for passed in (10..200).step_by(10).map(millis) {
            assert!(sliding.head_at(passed).x > sliding.tail_at(passed).x);
        }
        // A trail of no time is at its end.
        let none = Trail {
            duration: Duration::ZERO,
            ..at_once
        };
        assert_eq!(none.tail_at(millis(0)), point(110.0, 60.0));
    }

    #[test]
    fn an_outline_covers_what_the_shape_does_from_the_tail_to_the_head_whichever_way() {
        let middle = point(500.0, 300.0);
        let ways = [
            (100.0, 0.0),
            (-100.0, 0.0),
            (0.0, 48.0),
            (0.0, -48.0),
            (100.0, 48.0),
            (-100.0, 48.0),
            (100.0, -48.0),
            (-100.0, -48.0),
            (0.0, 0.0),
        ];
        for (right, down) in ways {
            let to = point(middle.x + right, middle.y + down);
            let outline = trail(middle, to).outline(Duration::ZERO);
            // The shape's own area, and what its edges sweep.
            let swept = SHAPE.width * SHAPE.height
                + f64::abs(right) * SHAPE.height
                + f64::abs(down) * SHAPE.width;
            assert!(
                (area(&outline) - swept).abs() < 1e-9,
                "{right} {down}: {outline:?}"
            );
            // Both ends' corners but those within it: a corner of each end
            // that the way leaves outermost is one of the outline's.
            let (left, top) = (middle.x.min(to.x), middle.y.min(to.y));
            assert!(outline.iter().any(|corner| corner.x == left));
            assert!(outline.iter().any(|corner| corner.y == top));
            let (far, low) = (
                middle.x.max(to.x) + SHAPE.width,
                middle.y.max(to.y) + SHAPE.height,
            );
            assert!(outline.iter().any(|corner| corner.x == far));
            assert!(outline.iter().any(|corner| corner.y == low));
        }
        // At its end, the cursor's shape alone.
        let to = point(600.0, 348.0);
        let ended = trail(middle, to).outline(Duration::from_millis(200));
        assert!((area(&ended) - SHAPE.width * SHAPE.height).abs() < 1e-9);
        assert_eq!((ended[0], ended[3]), (to, point(608.0, 364.0)));
    }

    #[test]
    fn an_outline_s_corners_go_on_from_where_they_were_as_the_way_turns() {
        // A tail on the right of where the cursor was, which slides past it
        // to its left: the head is on the tail's right, then on its left.
        let turning = Trail {
            head: point(300.0, 100.0),
            slide: Some(Slide {
                duration: Duration::from_millis(80),
                easing: Easing::Linear,
            }),
            ..trail(point(200.0, 400.0), point(100.0, 200.0))
        };
        let way = |micros: u64| {
            let passed = Duration::from_micros(micros);
            turning.head_at(passed).x - turning.tail_at(passed).x
        };
        assert!(way(0) > 0.0 && way(80_000) < 0.0);
        let mut areas = Vec::new();
        for micros in (0..200_000).step_by(1000) {
            let passed = |micros| turning.outline(Duration::from_micros(micros));
            let (one, next) = (passed(micros), passed(micros + 1000));
            // Halfway of each corner's move, as a platform draws it, the
            // outline covers as much as it does then, but for a sliver as
            // wide as the head's move, as it passes the tail.
            let halfway = std::array::from_fn(|at| between(one[at], next[at], 0.5));
            let then = area(&passed(micros + 500));
            areas.push((area(&halfway) - then).abs() / then);
        }
        let worst = areas.into_iter().fold(0.0, f64::max);
        assert!(worst < 0.06, "{worst}");
    }

    #[test]
    fn a_trail_s_box_holds_its_outline_from_its_start_to_its_end() {
        let sliding = Trail {
            head: point(300.0, 100.0),
            slide: Some(Slide {
                duration: Duration::from_millis(80),
                easing: Easing::EaseOut,
            }),
            ..trail(point(200.0, 400.0), point(100.0, 200.0))
        };
        let (origin, size) = sliding.within();
        assert_eq!(origin, point(100.0, 100.0));
        assert_eq!((size.width, size.height), (208.0, 316.0));
        // Whichever of the three is furthest.
        let ahead = Trail {
            head: point(50.0, 400.0),
            ..sliding
        };
        let (origin_ahead, size_ahead) = ahead.within();
        assert_eq!(origin_ahead, point(50.0, 200.0));
        assert_eq!((size_ahead.width, size_ahead.height), (158.0, 216.0));
        for millis in (0..=200).step_by(10) {
            for corner in sliding.outline(Duration::from_millis(millis)) {
                assert!((origin.x..=origin.x + size.width).contains(&corner.x));
                assert!((origin.y..=origin.y + size.height).contains(&corner.y));
            }
        }
    }
}
