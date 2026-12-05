//! A window's panes' animations: each pane that animates, from a transform
//! to another, of the clock that the frames read, which a test sets. The
//! frame draws such a pane's drawings as a group, of its transform then,
//! and asks for the next refresh's frame while one runs.

use std::collections::HashMap;
use std::time::Instant;

use lokyr_kernel::workspace::PaneId;
use lokyr_platform_core::{Platform, WindowId};
use lokyr_render_core::{Item, Rect};
use lokyr_ui_core::motion::{Motion, Pace, Transform};

use super::App;
use crate::drawing::Backend;

/// The clock of the panes' animations: the system's, or the time that a
/// test set.
#[derive(Debug, Default)]
pub(crate) struct Clock {
    #[cfg(test)]
    set: Option<Instant>,
}

impl Clock {
    /// The time now.
    pub(crate) fn now(&self) -> Instant {
        #[cfg(test)]
        if let Some(set) = self.set {
            return set;
        }
        Instant::now()
    }

    /// Stops the clock at `at`, until it is set again.
    #[cfg(test)]
    pub(crate) fn set(&mut self, at: Instant) {
        self.set = Some(at);
    }
}

/// The animations of a window's panes.
#[derive(Debug, Default)]
pub(crate) struct Motions {
    running: HashMap<PaneId, Motion>,
}

impl Motions {
    /// Starts `pane`'s animation to `to`, at `now`: from `from`, or, of a
    /// pane that animates already, from how it shows now.
    pub(crate) fn start(
        &mut self,
        pane: PaneId,
        (from, to): (Transform, Transform),
        pace: Pace,
        now: Instant,
    ) {
        let from = self.running.get(&pane).map_or(from, |under| under.at(now));
        self.running.insert(pane, Motion::new(from, to, pace, now));
    }

    /// Drops the animations that ended at `now`, or all of them where
    /// nothing animates, `still`: their panes show at rest.
    pub(crate) fn settle(&mut self, now: Instant, still: bool) {
        if still {
            self.running.clear();
        } else {
            self.running.retain(|_, motion| !motion.ended(now));
        }
    }

    /// How `pane` shows at `now`, while it animates.
    pub(crate) fn transform(&self, pane: PaneId, now: Instant) -> Option<Transform> {
        self.running.get(&pane).map(|motion| motion.at(now))
    }

    /// Whether `pane` animates.
    pub(crate) fn moves(&self, pane: PaneId) -> bool {
        self.running.contains_key(&pane)
    }

    /// Whether a pane animates, so that the next refresh takes a frame.
    pub(crate) fn moving(&self) -> bool {
        !self.running.is_empty()
    }

    /// Makes `items`' drawings from `at` on, those of `pane` as the frame
    /// laid them out at rest in `rest` with `margin` pixels around it, a
    /// group of the pane's transform at `now`, while it animates.
    pub(crate) fn wrap(
        &self,
        items: &mut Vec<Item>,
        at: usize,
        (pane, rest): (PaneId, Rect),
        margin: u32,
        now: Instant,
    ) {
        if at > items.len() {
            return;
        }
        let Some(group) = self
            .transform(pane, now)
            .and_then(|transform| transform.group(rest, margin))
        else {
            return;
        };
        items.insert(at, group);
        items.push(Item::PopGroup);
    }
}

impl<B: Backend> App<B> {
    /// Whether nothing animates: the config's `animations` is off, or the
    /// system reduces motion. The panes then show at rest at once, and the
    /// chrome's views in their places.
    pub(crate) fn still(&self, platform: &dyn Platform) -> bool {
        #[cfg(test)]
        if !self.animates {
            return true;
        }
        !self.config.window.animations || platform.reduce_motion()
    }

    /// Starts the animation of `pane`, of `window`, from the transform
    /// `from` to `to`, at `pace`, and asks for the frame that shows its
    /// start; a pane that animates already goes on from how it shows.
    /// Nothing where nothing animates.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the panes that come and go start it")
    )]
    pub(crate) fn animate_pane(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        pane: PaneId,
        (from, to): (Transform, Transform),
        pace: Pace,
    ) {
        if self.still(platform) {
            return;
        }
        let now = self.motion_clock.now();
        let Some(state) = self.windows.get_mut(&window) else {
            return;
        };
        state.pane_motions.start(pane, (from, to), pace, now);
        platform.request_frame(window);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use lokyr_ui_core::motion::Curve;

    use super::*;

    const ROOM: Rect = Rect {
        x: 10,
        y: 20,
        width: 100,
        height: 50,
    };

    const PACE: Pace = Pace {
        lasts: Duration::from_millis(100),
        curve: Curve::Even,
    };

    /// A pane's id, which no other of the test has.
    fn pane() -> PaneId {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        PaneId::of(NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    }

    #[test]
    fn a_new_animation_of_a_pane_that_animates_goes_on_from_how_it_shows() {
        let started = Instant::now();
        let pane = pane();
        let (away, rest) = (Transform::away(ROOM), Transform::rest(ROOM));
        let mut motions = Motions::default();
        motions.start(pane, (away, rest), PACE, started);
        assert_eq!(motions.transform(pane, started), Some(away));
        // Half-way in, it turns back: from half its opacity, not from
        // whole.
        let half = started + Duration::from_millis(50);
        let shown = motions.transform(pane, half).unwrap();
        assert_eq!(shown.opacity, 0.5);
        motions.start(pane, (rest, away), PACE, half);
        assert_eq!(motions.transform(pane, half), Some(shown));
        let later = half + Duration::from_millis(50);
        assert_eq!(motions.transform(pane, later).unwrap().opacity, 0.25);
        assert_eq!(
            motions.transform(pane, half + Duration::from_millis(100)),
            Some(away)
        );
    }

    #[test]
    fn an_animation_goes_at_its_end_and_all_of_them_where_nothing_animates() {
        let started = Instant::now();
        let (first, second) = (pane(), pane());
        let pair = (Transform::away(ROOM), Transform::rest(ROOM));
        let mut motions = Motions::default();
        assert!(!motions.moving());
        motions.start(first, pair, PACE, started);
        motions.start(second, pair, PACE, started + Duration::from_millis(50));
        assert!(motions.moving() && motions.moves(first) && motions.moves(second));
        // The first ends, the second runs on.
        motions.settle(started + Duration::from_millis(100), false);
        assert!(!motions.moves(first) && motions.moves(second));
        assert_eq!(motions.transform(first, started), None);
        // Where nothing animates, none runs on.
        motions.settle(started + Duration::from_millis(100), true);
        assert!(!motions.moving());
    }

    #[test]
    fn a_pane_s_drawings_are_a_group_of_its_transform_while_it_animates() {
        let started = Instant::now();
        let pane = pane();
        let drawn = Item::Rect {
            rect: ROOM,
            color: lokyr_render_core::Color::BLACK,
        };
        let mut motions = Motions::default();
        // At rest, as they are.
        let mut items = vec![drawn.clone(), drawn.clone()];
        motions.wrap(&mut items, 1, (pane, ROOM), 4, started);
        assert_eq!(items, [drawn.clone(), drawn.clone()]);
        // While it animates, those from its first on in its group.
        motions.start(
            pane,
            (Transform::away(ROOM), Transform::rest(ROOM)),
            PACE,
            started,
        );
        motions.wrap(&mut items, 1, (pane, ROOM), 4, started);
        assert_eq!(items.len(), 4);
        assert_eq!(
            items[1],
            Transform::away(ROOM).group(ROOM, 4).unwrap(),
            "{items:?}"
        );
        assert_eq!(items[3], Item::PopGroup);
        // At its end, at rest again.
        let mut items = vec![drawn.clone()];
        motions.wrap(
            &mut items,
            0,
            (pane, ROOM),
            4,
            started + Duration::from_millis(100),
        );
        assert_eq!(items, [drawn]);
    }
}
