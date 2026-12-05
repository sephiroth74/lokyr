//! The panes' animations: a pane shows of a transform, its room's edges,
//! which cut its drawings or which its box takes, an opacity and a scale
//! about its room's centre, and an animation takes
//! it from one transform to another over a time and along a curve. The
//! host draws a pane that animates as a group of the frame, of its
//! transform at the frame's time: a frame at each refresh of the display
//! while one runs, and none once they all end. The look alone moves: the
//! pane's grid, its program and the keyboard are its own at once.
//!
//! How long the panes take, how small they come and go, and along which
//! curves, are named here, for every pane's animation.

use std::time::{Duration, Instant};

use lokyr_render_core::{Item, Rect};

/// How a pane comes into its place: in a fifth of a second, slowing as it
/// arrives.
pub const COMES: Pace = Pace {
    lasts: Duration::from_millis(200),
    curve: Curve::Slowing,
};

/// How a pane goes out of its place: in a fifth of a second, slow at first.
pub const GOES: Pace = Pace {
    lasts: Duration::from_millis(200),
    curve: Curve::Speeding,
};

/// How a pane that took another room's size and place blends into how it
/// shows there: in a tenth of a second, at a constant rate.
pub const BLENDS: Pace = Pace {
    lasts: Duration::from_millis(100),
    curve: Curve::Even,
};

/// The share of its size that a pane comes from, and goes to, about its
/// centre.
pub const SMALL: f32 = 0.92;

/// How an animation's time passes along its way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curve {
    /// At a constant rate.
    Even,
    /// Fast at its start, slower and slower to its end.
    Slowing,
    /// Slow at its start, faster and faster to its end.
    Speeding,
}

impl Curve {
    /// How far along its way an animation is at the share `part` of its
    /// time, both from 0 to 1.
    pub fn at(self, part: f32) -> f32 {
        let part = part.clamp(0.0, 1.0);
        match self {
            Self::Even => part,
            Self::Slowing => 1.0 - (1.0 - part).powi(3),
            Self::Speeding => part.powi(3),
        }
    }
}

/// How long an animation takes, and along which curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
    /// Its time.
    pub lasts: Duration,
    /// Its curve.
    pub curve: Curve,
}

/// How a pane shows: where its room's edges are, how opaque it is and how
/// large, about its room's centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    /// Its room, in pixels: its drawings go with the room's top left
    /// corner, and the room's right and bottom edges cut them, or its box
    /// takes it, as `fills` says.
    pub room: Rect,
    /// Whether its box takes its room, as a pane that takes another
    /// room's size and place: its frame is drawn of the room, and what it
    /// holds keeps its own size, from the room's corner, cut where the
    /// room ends. Otherwise its drawings, its frame with them, keep their
    /// size, and the room's edges cut them.
    pub fills: bool,
    /// How much of it shows, from 0, none, to 1.
    pub opacity: f32,
    /// Its size, as a share of its own: 1 is its own.
    pub scale: f32,
}

impl Transform {
    /// A pane at rest in `room`: whole, at its own size.
    pub const fn rest(room: Rect) -> Self {
        Self {
            room,
            fills: false,
            opacity: 1.0,
            scale: 1.0,
        }
    }

    /// Where a pane of `room` comes from, and where it goes: clear, and
    /// [`SMALL`].
    pub const fn away(room: Rect) -> Self {
        Self {
            room,
            fills: false,
            opacity: 0.0,
            scale: SMALL,
        }
    }

    /// A pane whose box takes `room`, whole: where a pane comes from, or
    /// goes to, as it takes another room's size and place.
    pub const fn filling(room: Rect) -> Self {
        Self {
            room,
            fills: true,
            opacity: 1.0,
            scale: 1.0,
        }
    }

    /// The transform the share `part` of the way from this one to `to`,
    /// from 0 to 1: each edge, the opacity and the scale between theirs,
    /// its box taking its room on the way where it does at either end.
    pub fn toward(self, to: Self, part: f32) -> Self {
        if part <= 0.0 {
            return self;
        }
        if part >= 1.0 {
            return to;
        }
        let between = |from: f64, to: f64| from + (to - from) * f64::from(part);
        let edge = |from: i64, to: i64| between(from as f64, to as f64).round() as i64;
        let (left, top) = (
            edge(self.room.x.into(), to.room.x.into()),
            edge(self.room.y.into(), to.room.y.into()),
        );
        let (right, bottom) = (
            edge(right(self.room), right(to.room)),
            edge(bottom(self.room), bottom(to.room)),
        );
        Self {
            room: Rect {
                x: i32::try_from(left).unwrap_or(to.room.x),
                y: i32::try_from(top).unwrap_or(to.room.y),
                width: u32::try_from(right - left).unwrap_or(0),
                height: u32::try_from(bottom - top).unwrap_or(0),
            },
            fills: self.fills || to.fills,
            opacity: between(self.opacity.into(), to.opacity.into()) as f32,
            scale: between(self.scale.into(), to.scale.into()) as f32,
        }
    }

    /// The start of the group that shows a pane's drawings of this
    /// transform, its frame with them, as the frame laid them out at rest
    /// in `rest` with `margin` pixels around it for what they draw past
    /// it, as a shadow: the part that the room leaves showing, moved with
    /// the room's corner, then scaled about the room's centre. `None` of a
    /// pane at rest there, which the frame draws as it is.
    pub fn group(self, rest: Rect, margin: u32) -> Option<Item> {
        if self.room == rest && self.opacity == 1.0 && self.scale == 1.0 {
            return None;
        }
        let around = i32::try_from(margin).unwrap_or(0);
        // What the room leaves of the drawings, from their corner.
        let from = Rect {
            x: rest.x.saturating_sub(around),
            y: rest.y.saturating_sub(around),
            width: rest.width.min(self.room.width).saturating_add(2 * margin),
            height: rest.height.min(self.room.height).saturating_add(2 * margin),
        };
        // Its place with the room's corner, then about the room's centre.
        let corner = (
            f64::from(self.room.x) - f64::from(margin),
            f64::from(self.room.y) - f64::from(margin),
        );
        Some(Item::PushGroup {
            from,
            to: self.placed(corner, (from.width, from.height)),
            opacity: self.opacity.clamp(0.0, 1.0),
        })
    }

    /// The start of the group that shows the frame of a pane whose box
    /// takes this transform's room, as the host drew it of the room, with
    /// `margin` pixels around it: scaled about the room's centre. `None`
    /// of one that shows whole at its own size, which the host draws as
    /// it is.
    pub fn frame(self, margin: u32) -> Option<Item> {
        Self {
            fills: false,
            ..self
        }
        .group(self.room, margin)
    }

    /// The start of the group that shows what a pane whose box takes this
    /// transform's room holds, `held`, as the frame laid it out in the box
    /// at rest, `rest`: at its own size, moved with the room's corner, cut
    /// `inset` pixels short of the room's right and bottom edges, then
    /// scaled about the room's centre. `None` where the room leaves none
    /// of it.
    pub fn held(self, held: Rect, rest: Rect, inset: u32) -> Option<Item> {
        // How much of it shows from its start, to the room's edge less the
        // inset, as far from the box's corner as from the room's.
        let left = |start: i32, own: u32, corner: i32, room: u32| {
            let end = i64::from(corner) + i64::from(room.saturating_sub(inset));
            let shows = (end - i64::from(start)).clamp(0, i64::from(own));
            u32::try_from(shows).unwrap_or(0)
        };
        let from = Rect {
            width: left(held.x, held.width, rest.x, self.room.width),
            height: left(held.y, held.height, rest.y, self.room.height),
            ..held
        };
        if from.width == 0 || from.height == 0 {
            return None;
        }
        let corner = (
            f64::from(self.room.x) + f64::from(held.x) - f64::from(rest.x),
            f64::from(self.room.y) + f64::from(held.y) - f64::from(rest.y),
        );
        Some(Item::PushGroup {
            from,
            to: self.placed(corner, (from.width, from.height)),
            opacity: self.opacity.clamp(0.0, 1.0),
        })
    }

    /// Where a part of `size` pixels whose corner is at `corner` shows,
    /// scaled about the room's centre.
    fn placed(self, corner: (f64, f64), size: (u32, u32)) -> Rect {
        let scale = f64::from(self.scale.max(0.0));
        let centre = (
            f64::from(self.room.x) + f64::from(self.room.width) / 2.0,
            f64::from(self.room.y) + f64::from(self.room.height) / 2.0,
        );
        Rect {
            x: (centre.0 + (corner.0 - centre.0) * scale).round() as i32,
            y: (centre.1 + (corner.1 - centre.1) * scale).round() as i32,
            width: (f64::from(size.0) * scale).round().max(1.0) as u32,
            height: (f64::from(size.1) * scale).round().max(1.0) as u32,
        }
    }
}

/// A rectangle's right edge.
fn right(rect: Rect) -> i64 {
    i64::from(rect.x) + i64::from(rect.width)
}

/// A rectangle's bottom edge.
fn bottom(rect: Rect) -> i64 {
    i64::from(rect.y) + i64::from(rect.height)
}

/// A pane's animation under way: from a transform to another, from when,
/// and at which pace.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    from: Transform,
    to: Transform,
    started: Instant,
    pace: Pace,
}

impl Motion {
    /// An animation from `from` to `to`, which starts at `now`.
    pub const fn new(from: Transform, to: Transform, pace: Pace, now: Instant) -> Self {
        Self {
            from,
            to,
            started: now,
            pace,
        }
    }

    /// How the pane shows at `now`: where it started before its time, and
    /// where it ends after.
    pub fn at(&self, now: Instant) -> Transform {
        let total = self.pace.lasts.as_secs_f32();
        if total <= 0.0 || self.ended(now) {
            return self.to;
        }
        let part = now.saturating_duration_since(self.started).as_secs_f32() / total;
        self.from.toward(self.to, self.pace.curve.at(part))
    }

    /// Whether it ended at `now`.
    pub fn ended(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.started) >= self.pace.lasts
    }

    /// Where it ends.
    pub const fn to(&self) -> Transform {
        self.to
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: Rect = Rect {
        x: 100,
        y: 100,
        width: 200,
        height: 100,
    };

    fn group(transform: Transform, rest: Rect, margin: u32) -> (Rect, Rect, f32) {
        match transform.group(rest, margin) {
            Some(Item::PushGroup { from, to, opacity }) => (from, to, opacity),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_curves_go_from_the_start_to_the_end_each_its_way() {
        for curve in [Curve::Even, Curve::Slowing, Curve::Speeding] {
            assert_eq!(curve.at(0.0), 0.0);
            assert_eq!(curve.at(1.0), 1.0);
            // Past either end, the end.
            assert_eq!(curve.at(-1.0), 0.0);
            assert_eq!(curve.at(2.0), 1.0);
        }
        assert_eq!(Curve::Even.at(0.5), 0.5);
        assert_eq!(Curve::Slowing.at(0.5), 0.875);
        assert_eq!(Curve::Speeding.at(0.5), 0.125);
    }

    #[test]
    fn a_transform_between_two_has_each_edge_its_opacity_and_its_scale_between_theirs() {
        let from = Transform::away(ROOM);
        let to = Transform::rest(Rect {
            x: 200,
            y: 100,
            width: 300,
            height: 50,
        });
        assert_eq!(from.toward(to, 0.0), from);
        assert_eq!(from.toward(to, 1.0), to);
        let half = from.toward(to, 0.5);
        // The left edge from 100 to 200, the right from 300 to 500, the
        // bottom from 200 to 150.
        assert_eq!(
            half.room,
            Rect {
                x: 150,
                y: 100,
                width: 250,
                height: 75
            }
        );
        assert_eq!(half.opacity, 0.5);
        assert!((half.scale - 0.96).abs() < 1e-6, "{}", half.scale);
        // Past either end, the end.
        assert_eq!(from.toward(to, 3.0), to);
        assert_eq!(from.toward(to, -3.0), from);
    }

    #[test]
    fn a_pane_at_rest_in_its_room_is_no_group() {
        assert_eq!(Transform::rest(ROOM).group(ROOM, 36), None);
        // A clear one, a small one and one elsewhere are.
        for transform in [
            Transform {
                opacity: 0.5,
                ..Transform::rest(ROOM)
            },
            Transform {
                scale: 0.5,
                ..Transform::rest(ROOM)
            },
            Transform::rest(Rect { x: 101, ..ROOM }),
        ] {
            assert!(transform.group(ROOM, 36).is_some(), "{transform:?}");
        }
    }

    #[test]
    fn a_small_pane_s_group_shrinks_about_its_room_s_centre_with_its_margin() {
        let transform = Transform {
            opacity: 0.25,
            scale: 0.5,
            ..Transform::rest(ROOM)
        };
        let (from, to, opacity) = group(transform, ROOM, 36);
        // The room and 36 pixels around it.
        assert_eq!(
            from,
            Rect {
                x: 64,
                y: 64,
                width: 272,
                height: 172
            }
        );
        // Half of it, about the room's centre, (200, 150).
        assert_eq!(
            to,
            Rect {
                x: 132,
                y: 107,
                width: 136,
                height: 86
            }
        );
        assert_eq!(opacity, 0.25);
    }

    #[test]
    fn a_room_s_edges_move_the_drawings_with_its_corner_and_cut_them() {
        // The room narrower by its right edge, and lower by 10 pixels.
        let room = Rect {
            x: 100,
            y: 110,
            width: 120,
            height: 100,
        };
        let (from, to, opacity) = group(Transform::rest(room), ROOM, 0);
        // The drawings' left 120 pixels, from their corner.
        assert_eq!(
            from,
            Rect {
                x: 100,
                y: 100,
                width: 120,
                height: 100
            }
        );
        // At the room's corner, of their own size.
        assert_eq!(to, room);
        assert_eq!(opacity, 1.0);
        // A room larger than the drawings shows them whole, at its corner.
        let room = Rect {
            x: 50,
            y: 100,
            width: 400,
            height: 100,
        };
        let (from, to, _) = group(Transform::rest(room), ROOM, 0);
        assert_eq!(from, ROOM);
        assert_eq!(to, Rect { x: 50, ..ROOM });
    }

    #[test]
    fn a_pane_whose_box_takes_a_room_shows_its_frame_of_the_room_and_what_it_holds_as_it_is() {
        // What the box holds at rest: all of it under a header of 20
        // pixels, within insets of 6.
        let held = Rect {
            x: 100,
            y: 120,
            width: 200,
            height: 80,
        };
        let part = |transform: Transform| match transform.held(held, ROOM, 6) {
            Some(Item::PushGroup { from, to, opacity }) => (from, to, opacity),
            other => panic!("{other:?}"),
        };
        let rect = |x, y, width, height| Rect {
            x,
            y,
            width,
            height,
        };
        // A larger room elsewhere: its frame as the host draws it there,
        // of no group, and what it holds whole, at its own size, under
        // the header from the room's corner.
        let large = Transform::filling(rect(400, 300, 300, 200));
        assert_eq!(large.frame(10), None);
        assert_eq!(part(large), (held, rect(400, 320, 200, 80), 1.0));
        // A smaller one: what it holds cut 6 pixels short of the room's
        // right and bottom edges, not shrunk.
        let small = Transform::filling(rect(400, 300, 100, 60));
        assert_eq!(small.frame(10), None);
        assert_eq!(
            part(small),
            (rect(100, 120, 94, 34), rect(400, 320, 94, 34), 1.0)
        );
        // Its own room: within the insets, in its place.
        let own = Transform::filling(ROOM);
        assert_eq!(own.frame(10), None);
        assert_eq!(
            part(own),
            (rect(100, 120, 194, 74), rect(100, 120, 194, 74), 1.0)
        );
        // A room of no more than its header and inset, or than its inset
        // across, leaves none of it.
        for none in [rect(400, 300, 100, 26), rect(400, 300, 6, 60)] {
            assert_eq!(Transform::filling(none).held(held, ROOM, 6), None);
        }
        // Faded and small: its frame, with the margin around it, and what
        // it holds, each about the room's centre, (550, 400).
        let faded = Transform {
            opacity: 0.5,
            scale: 0.5,
            ..large
        };
        assert_eq!(
            faded.frame(10),
            Some(Item::PushGroup {
                from: rect(390, 290, 320, 220),
                to: rect(470, 345, 160, 110),
                opacity: 0.5,
            })
        );
        assert_eq!(part(faded), (held, rect(475, 360, 100, 40), 0.5));
        // On its way to its own room, its box takes the room between the
        // two, and at its end it is at rest there.
        let (from, to) = (small, Transform::rest(ROOM));
        let half = from.toward(to, 0.5);
        assert!(half.fills);
        assert_eq!(half.room, rect(250, 200, 150, 80));
        assert_eq!(from.toward(to, 0.0), from);
        assert_eq!(from.toward(to, 1.0), to);
        assert_eq!(to.toward(from, 1.0), from);
        assert_eq!(to.toward(from, 0.5), half);
        assert_eq!(to.group(ROOM, 10), None);
    }

    #[test]
    fn an_animation_goes_from_its_start_to_its_end_along_its_curve() {
        let started = Instant::now();
        let pace = Pace {
            lasts: Duration::from_millis(100),
            curve: Curve::Slowing,
        };
        let (from, to) = (Transform::away(ROOM), Transform::rest(ROOM));
        let motion = Motion::new(from, to, pace, started);
        assert_eq!(motion.at(started), from);
        assert!(!motion.ended(started));
        // Half its time is seven eighths of its way, as it slows.
        let half = motion.at(started + Duration::from_millis(50));
        assert_eq!(half.opacity, 0.875);
        assert!((half.scale - 0.99).abs() < 1e-6, "{}", half.scale);
        assert!(!motion.ended(started + Duration::from_millis(99)));
        let end = started + Duration::from_millis(100);
        assert!(motion.ended(end));
        assert_eq!(motion.at(end), to);
        assert_eq!(motion.at(end + Duration::from_secs(1)), to);
        assert_eq!(motion.to(), to);
        // An animation of no time is at its end at once.
        let none = Pace {
            lasts: Duration::ZERO,
            ..pace
        };
        let motion = Motion::new(from, to, none, started);
        assert!(motion.ended(started));
        assert_eq!(motion.at(started), to);
    }

    #[test]
    fn the_panes_come_and_go_in_a_fifth_of_a_second_from_and_to_a_little_smaller() {
        assert_eq!(COMES.lasts, Duration::from_millis(200));
        assert_eq!(GOES.lasts, Duration::from_millis(200));
        assert_eq!((COMES.curve, GOES.curve), (Curve::Slowing, Curve::Speeding));
        assert_eq!(Transform::away(ROOM).scale, 0.92);
        assert_eq!(Transform::away(ROOM).opacity, 0.0);
    }
}
