//! A window's panes' animations: each pane that animates, from a transform
//! to another, of the clock that the frames read, which a test sets. The
//! frame draws such a pane's drawings as a group, of its transform then,
//! and asks for the next refresh's frame while one runs.
//!
//! The floating panes come and go of what the frames show: each frame
//! tells the tab's floating panes that it shows, and those new since the
//! frame before come into their boxes, as those that it shows no more go
//! out of theirs, each as a picture of its last drawings, which the
//! window's surface still shows, made once as it starts to go: the glyphs
//! and the images that those drawings name may go before the pane has.
//! A pane that leaves the splits for a box comes from its room there, its
//! box of that room's size, and one that the splits take goes to its room
//! there, empty until then, where it then blends into the pane: the box's
//! frame is drawn of each size on the way, and what the box holds keeps
//! its own, cut where the box ends.
//! Nothing comes nor goes across a change of the tab, in a window's first
//! frame, nor where the surface kept no frame, as of a window that was
//! hidden.

use std::collections::HashMap;
use std::ops::Range;
use std::time::Instant;

use lokyr_kernel::workspace::{PaneId, TabId};
use lokyr_platform_core::Platform;
use lokyr_render_core::{Item, PictureId, Rect};
use lokyr_ui_core::floating::Room;
use lokyr_ui_core::motion::{self, Motion, Pace, Transform};

use super::App;
use crate::drawing::Backend;

/// The variable of the environment that slows the panes' animations down,
/// of how many times, such as `10`, for a look at them.
const SLOW: &str = "LOKYR_SLOW_ANIMATIONS";

/// The clock of the panes' animations: the system's, one that runs slower,
/// or the time that a test set.
#[derive(Debug, Default)]
pub(crate) struct Clock {
    /// When it started, and how many times slower than the system's it
    /// runs since.
    slowed: Option<(Instant, f64)>,
    #[cfg(test)]
    set: Option<Instant>,
}

impl Clock {
    /// The system's clock, or one as many times slower as the environment's
    /// `LOKYR_SLOW_ANIMATIONS` says, from now on.
    pub(crate) fn new() -> Self {
        let times = std::env::var(SLOW).ok();
        Self::slowed(times.as_deref(), Instant::now())
    }

    /// A clock that runs `times` slower than the system's from `since` on:
    /// the system's of no number, or of one that is not above 1.
    fn slowed(times: Option<&str>, since: Instant) -> Self {
        let times = times
            .and_then(|times| times.trim().parse::<f64>().ok())
            .filter(|times| times.is_finite() && *times > 1.0);
        Self {
            slowed: times.map(|times| (since, times.min(1000.0))),
            #[cfg(test)]
            set: None,
        }
    }

    /// The time now.
    pub(crate) fn now(&self) -> Instant {
        #[cfg(test)]
        if let Some(set) = self.set {
            return set;
        }
        self.at(Instant::now())
    }

    /// The clock's time at the system's `now`.
    fn at(&self, now: Instant) -> Instant {
        match self.slowed {
            Some((since, times)) => since + now.saturating_duration_since(since).div_f64(times),
            None => now,
        }
    }

    /// Stops the clock at `at`, until it is set again.
    #[cfg(test)]
    pub(crate) fn set(&mut self, at: Instant) {
        self.set = Some(at);
    }
}

/// Where a floating pane's drawings are in the display list that its
/// window's surface shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Run {
    pub(crate) pane: PaneId,
    /// Its room, as the list draws it at rest: its box and its parts.
    pub(crate) room: Room,
    /// Whether its frame is a card's.
    pub(crate) card: bool,
    /// Its drawings in the list, but its group's marks: its frame, then
    /// what it holds.
    pub(crate) items: Range<usize>,
    /// Where what it holds starts in the list, after its frame.
    pub(crate) held: usize,
}

/// What a frame shows of its window's panes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Panes<'a> {
    /// The window's tab.
    pub(crate) tab: Option<TabId>,
    /// The tab's floating panes that show, from the back to the front,
    /// each its box.
    pub(crate) floating: &'a [(PaneId, Rect)],
    /// The tab's panes that show, each its room: one of the splits in its
    /// card, or in its grid's room.
    pub(crate) rooms: &'a [(PaneId, Rect)],
    /// The display list that the window's surface shows, with its floating
    /// panes' drawings, where it is of this frame's size, scale and fonts.
    pub(crate) last: Option<(&'a [Item], &'a [Run])>,
    /// The pixels around a floating pane's box that its drawings reach, as
    /// its shadow does.
    pub(crate) margin: u32,
}

/// A floating pane that goes: it shows no more, but as a picture of its
/// last drawings until its animation ends.
#[derive(Debug)]
struct Gone {
    pane: PaneId,
    /// Its room, as the surface showed it at rest.
    room: Room,
    /// The pixels around its box that its drawings reach.
    margin: u32,
    /// The picture of its last drawings: its box and the margin around
    /// it, or what its box held alone, of one that the splits took.
    picture: PictureId,
    /// Whether its frame was a card's, of one that the splits took: its
    /// frame is drawn anew of the room that it takes on its way, and its
    /// picture holds what its box held. `None` of one that goes whole.
    card: Option<bool>,
    /// The floating pane that shows right under it, which it draws after;
    /// `None` under them all.
    over: Option<PaneId>,
    /// Its room in the splits, while it goes to it: empty until the pane
    /// is there, where it then blends into how the pane shows.
    lands: Option<Rect>,
}

/// The animations of a window's panes.
#[derive(Debug, Default)]
pub(crate) struct Motions {
    running: HashMap<PaneId, Motion>,
    /// The tab that the last frame showed.
    tab: Option<TabId>,
    /// The floating panes that the last frame showed, from the back to the
    /// front.
    floating: Vec<PaneId>,
    /// The panes that the last frame showed, each its room.
    rooms: Vec<(PaneId, Rect)>,
    /// The floating panes that go, from the back to the front.
    gone: Vec<Gone>,
    /// The pictures of the panes that went, which the renderer holds
    /// until [`Motions::let_go`] tells them.
    went: Vec<PictureId>,
}

/// `room` with `margin` pixels around it.
fn around(room: Rect, margin: u32) -> Rect {
    let reach = i32::try_from(margin).unwrap_or(0);
    Rect {
        x: room.x.saturating_sub(reach),
        y: room.y.saturating_sub(reach),
        width: room.width.saturating_add(2 * margin),
        height: room.height.saturating_add(2 * margin),
    }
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
    /// nothing animates, `still`: their panes show at rest, and those that
    /// went show no more.
    pub(crate) fn settle(&mut self, now: Instant, still: bool) {
        if still {
            self.running.clear();
        } else {
            // One that reached its room in the splits blends into its
            // pane, which shows there under it.
            for gone in &mut self.gone {
                let ended = |motion: &Motion| motion.ended(now);
                if let Some(room) = gone.lands
                    && self.running.get(&gone.pane).is_some_and(ended)
                {
                    gone.lands = None;
                    let there = Transform::filling(room);
                    let clear = Transform {
                        opacity: 0.0,
                        ..there
                    };
                    let blend = Motion::new(there, clear, motion::BLENDS, now);
                    self.running.insert(gone.pane, blend);
                }
            }
            self.running.retain(|_, motion| !motion.ended(now));
        }
        let (running, went) = (&self.running, &mut self.went);
        self.gone.retain(|gone| {
            let goes = running.contains_key(&gone.pane);
            if !goes {
                went.push(gone.picture);
            }
            goes
        });
    }

    /// Ends every animation at once: the panes show at rest, and those
    /// that went show no more, as of a window that closes.
    pub(crate) fn clear(&mut self) {
        self.running.clear();
        self.went
            .extend(self.gone.drain(..).map(|gone| gone.picture));
    }

    /// The pictures of the panes that went, for the renderer to let go,
    /// each told once.
    pub(crate) fn let_go(&mut self) -> std::vec::Drain<'_, PictureId> {
        self.went.drain(..)
    }

    /// Takes what the frame at `now` shows of the window's panes: the
    /// floating panes new since the frame before come into their boxes, one
    /// that left the splits from its room there, its box of that room's
    /// size, and those that show no more go out of theirs, each as the
    /// picture that `keep` makes of its last drawings, of its box with the
    /// margin around it, the picture's corner that rectangle's; one that
    /// the splits took goes to its room there, its picture of what its box
    /// held; and at once of no picture. Nothing comes nor goes across a
    /// change of the tab,
    /// where the surface kept no frame, nor where nothing animates,
    /// `still`.
    pub(crate) fn begin(
        &mut self,
        shown: Panes<'_>,
        now: Instant,
        still: bool,
        mut keep: impl FnMut(&[Item], Rect) -> Option<PictureId>,
    ) {
        let floats = |pane: PaneId| shown.floating.iter().any(|&(of, _)| of == pane);
        let seen = std::mem::take(&mut self.floating);
        match shown.last.filter(|_| !still && shown.tab == self.tab) {
            None => self.clear(),
            Some((items, runs)) => {
                // One on its way to a room in the splits follows its room
                // where the splits moved it, and shows no more where its
                // pane is no more, of no frame to draw.
                for index in (0..self.gone.len()).rev() {
                    let Gone {
                        pane,
                        lands: Some(to),
                        ..
                    } = self.gone[index]
                    else {
                        continue;
                    };
                    match shown.rooms.iter().find(|&&(of, _)| of == pane) {
                        Some(&(_, room)) if room == to => {}
                        Some(&(_, room)) => {
                            self.gone[index].lands = Some(room);
                            let to = Transform::filling(room);
                            self.start(pane, (to, to), motion::COMES, now);
                        }
                        // One that floats again comes back from how it
                        // shows, below.
                        None if floats(pane) => {}
                        None => {
                            let gone = self.gone.remove(index);
                            self.running.remove(&pane);
                            self.went.push(gone.picture);
                        }
                    }
                }
                for (index, &pane) in seen.iter().enumerate() {
                    if floats(pane) {
                        continue;
                    }
                    // Those that went over it go over the pane under it.
                    let under = seen[..index].iter().rev().copied().find(|&of| floats(of));
                    let at = self
                        .gone
                        .iter()
                        .position(|gone| gone.over == Some(pane))
                        .unwrap_or(self.gone.len());
                    for gone in &mut self.gone {
                        if gone.over == Some(pane) {
                            gone.over = under;
                        }
                    }
                    // One that shows still is of the splits now, in its
                    // room there: a picture of what its box held alone, as
                    // its frame is drawn anew on its way; one that shows
                    // no more, of all of it.
                    let splits = shown.rooms.iter().find(|&&(of, _)| of == pane);
                    let lands = splits.map(|&(_, split)| split);
                    let kept = runs.iter().find(|run| run.pane == pane).and_then(|run| {
                        let (drawn, of) = match lands {
                            Some(_) => (run.held..run.items.end, run.room.held()),
                            None => (run.items.clone(), around(run.room.outer, shown.margin)),
                        };
                        let picture = keep(items.get(drawn)?, of)?;
                        Some((run.room, run.card, picture))
                    });
                    match kept {
                        Some((room, card, picture)) => {
                            // Into the splits, its box takes its room
                            // there as a pane comes; closed or hidden, it
                            // goes.
                            let (ways, pace) = match lands {
                                Some(split) => (
                                    (Transform::filling(room.outer), Transform::filling(split)),
                                    motion::COMES,
                                ),
                                None => (
                                    (Transform::rest(room.outer), Transform::away(room.outer)),
                                    motion::GOES,
                                ),
                            };
                            self.start(pane, ways, pace, now);
                            self.gone.insert(
                                at,
                                Gone {
                                    pane,
                                    room,
                                    margin: shown.margin,
                                    picture,
                                    card: lands.map(|_| card),
                                    over: under,
                                    lands,
                                },
                            );
                        }
                        // Of no picture, it shows no more, or in the
                        // splits, at once.
                        None => {
                            self.running.remove(&pane);
                        }
                    }
                }
                for &(pane, room) in shown.floating {
                    if seen.contains(&pane) {
                        continue;
                    }
                    // One that went still comes back from how it shows,
                    // under those that went over it.
                    if let Some(at) = self.gone.iter().position(|gone| gone.pane == pane) {
                        let was = self.gone.remove(at);
                        self.went.push(was.picture);
                        for gone in &mut self.gone[at..] {
                            if gone.over == was.over {
                                gone.over = Some(pane);
                            }
                        }
                    }
                    // One that the last frame showed was of the splits:
                    // from its room there, of that room's size.
                    let from = self
                        .rooms
                        .iter()
                        .find(|&&(of, _)| of == pane)
                        .map_or(Transform::away(room), |&(_, left)| Transform::filling(left));
                    self.start(pane, (from, Transform::rest(room)), motion::COMES, now);
                }
            }
        }
        self.tab = shown.tab;
        let mut seen = seen;
        seen.clear();
        seen.extend(shown.floating.iter().map(|&(pane, _)| pane));
        self.floating = seen;
        self.rooms.clear();
        self.rooms.extend_from_slice(shown.rooms);
    }

    /// How `pane` shows at `now`, while it animates.
    pub(crate) fn transform(&self, pane: PaneId, now: Instant) -> Option<Transform> {
        self.running.get(&pane).map(|motion| motion.at(now))
    }

    /// Whether `pane` animates.
    pub(crate) fn moves(&self, pane: PaneId) -> bool {
        self.running.contains_key(&pane)
    }

    /// The panes on their way to their rooms in the splits, each with its
    /// room there, which is empty until the pane is in it.
    pub(crate) fn landing(&self) -> impl Iterator<Item = (PaneId, Rect)> + '_ {
        self.gone
            .iter()
            .filter_map(|gone| Some((gone.pane, gone.lands?)))
    }

    /// Whether a pane animates, so that the next refresh takes a frame.
    pub(crate) fn moving(&self) -> bool {
        !self.running.is_empty()
    }

    /// Makes `items`' drawings from `at` on, those of `pane` as the frame
    /// laid them out at rest in `rest` with `margin` pixels around it, a
    /// group of the pane's transform at `now`, while it animates. It tells
    /// where the pane's drawings are in `items` then, but its group's
    /// marks.
    pub(crate) fn wrap(
        &self,
        items: &mut Vec<Item>,
        at: usize,
        (pane, rest): (PaneId, Rect),
        margin: u32,
        now: Instant,
    ) -> Range<usize> {
        if at > items.len() {
            return items.len()..items.len();
        }
        let Some(group) = self
            .transform(pane, now)
            .and_then(|transform| transform.group(rest, margin))
        else {
            return at..items.len();
        };
        items.insert(at, group);
        items.push(Item::PopGroup);
        at + 1..items.len() - 1
    }

    /// Adds to `items` the floating panes that go over the pane `over`, or
    /// under them all of `None`, from the back to the front: each its
    /// picture, in a group of its transform at `now`; one that the splits
    /// took, its frame as `frame` draws it of the room that its box takes
    /// then, a card's or not, and the picture of what it held, of its own
    /// size, cut where the box ends. One whose frame `frame` draws not, as
    /// of a pane that is no more, shows nothing.
    pub(crate) fn leave(
        &self,
        over: Option<PaneId>,
        items: &mut Vec<Item>,
        now: Instant,
        mut frame: impl FnMut(&mut Vec<Item>, PaneId, &Room, bool) -> bool,
    ) {
        for gone in self.gone.iter().filter(|gone| gone.over == over) {
            let Some(transform) = self.transform(gone.pane, now) else {
                continue;
            };
            let Some(card) = gone.card else {
                let picture = Item::Picture {
                    rect: around(gone.room.outer, gone.margin),
                    picture: gone.picture,
                };
                match transform.group(gone.room.outer, gone.margin) {
                    Some(group) => items.extend([group, picture, Item::PopGroup]),
                    None => items.push(picture),
                }
                continue;
            };
            let at = items.len();
            if !frame(items, gone.pane, &gone.room.sized(transform.room), card) {
                items.truncate(at);
                continue;
            }
            if let Some(group) = transform.frame(gone.margin) {
                items.insert(at, group);
                items.push(Item::PopGroup);
            }
            let held = gone.room.held();
            if let Some(group) = transform.held(held, gone.room.outer, gone.room.inset()) {
                let picture = Item::Picture {
                    rect: held,
                    picture: gone.picture,
                };
                items.extend([group, picture, Item::PopGroup]);
            }
        }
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
    #[cfg(test)]
    pub(crate) fn animate_pane(
        &mut self,
        platform: &mut dyn Platform,
        window: lokyr_platform_core::WindowId,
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
    fn a_slowed_clock_runs_as_many_times_slower_from_its_start() {
        let since = Instant::now();
        let later = since + Duration::from_secs(10);
        // The system's, of no number or of one that slows nothing.
        for times in [
            None,
            Some(""),
            Some("fast"),
            Some("1"),
            Some("0.5"),
            Some("-3"),
            Some("nan"),
        ] {
            assert_eq!(Clock::slowed(times, since).at(later), later, "{times:?}");
        }
        // Ten times slower: a second of its own in ten.
        let slow = Clock::slowed(Some(" 10 "), since);
        assert_eq!(slow.at(since), since);
        assert_eq!(slow.at(later), since + Duration::from_secs(1));
        // A thousand times at most.
        let slowest = Clock::slowed(Some("1e9"), since);
        assert_eq!(slowest.at(later), since + Duration::from_millis(10));
        // A test's time, whatever the clock.
        let mut set = Clock::slowed(Some("10"), since);
        set.set(later);
        assert_eq!(set.now(), later);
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

    /// A drawing that tells its pane, of `mark`.
    fn drawing(mark: u32) -> Item {
        Item::Rect {
            rect: Rect {
                width: mark,
                ..ROOM
            },
            color: lokyr_render_core::Color::BLACK,
        }
    }

    /// The box of the pane of `mark`.
    fn room(mark: u32) -> Rect {
        Rect {
            x: i32::try_from(mark).unwrap(),
            ..ROOM
        }
    }

    /// The room of the pane of `mark`: its box, a header of 10 pixels
    /// across its top, and its grid's room within insets of 2.
    fn parts(mark: u32) -> Room {
        let outer = room(mark);
        Room {
            outer,
            header: Rect {
                height: 10,
                ..outer
            },
            grid: Rect {
                x: outer.x + 2,
                y: outer.y + 10,
                width: outer.width - 4,
                height: outer.height - 12,
            },
            close: Rect {
                x: outer.x + 92,
                y: outer.y + 2,
                width: 6,
                height: 6,
            },
        }
    }

    /// What tells the drawing of what a pane's box holds from its frame's.
    const HELD: u32 = 1000;

    /// A display list of the floating panes `panes`, each a drawing of its
    /// frame, of its mark, and one of what it holds, after a drawing of
    /// the splits; the pane of the mark 2 a card.
    fn list(panes: &[(PaneId, u32)]) -> (Vec<Item>, Vec<Run>) {
        let mut items = vec![drawing(0)];
        let mut runs = Vec::new();
        for &(pane, mark) in panes {
            runs.push(Run {
                pane,
                room: parts(mark),
                card: mark == 2,
                items: items.len()..items.len() + 2,
                held: items.len() + 1,
            });
            items.extend([drawing(mark), drawing(mark + HELD)]);
        }
        (items, runs)
    }

    /// The pixels around a pane's box that the tests' pictures hold.
    const MARGIN: u32 = 4;

    /// The picture of a pane's drawings, of its mark's number, which holds
    /// its box and the margin around it; or of what its box holds alone,
    /// of that drawing's number, which holds the box under its header.
    fn picture(drawn: &[Item], of: Rect) -> Option<PictureId> {
        match drawn {
            [Item::Rect { rect, .. }, Item::Rect { rect: held, .. }] => {
                assert_eq!(held.width, rect.width + HELD);
                assert_eq!(of, around(room(rect.width), MARGIN));
                Some(PictureId(rect.width.into()))
            }
            [Item::Rect { rect, .. }] => {
                assert_eq!(of, parts(rect.width - HELD).held());
                Some(PictureId(rect.width.into()))
            }
            _ => panic!("{drawn:?}"),
        }
    }

    /// The tests' frame of a pane whose box takes `room`: a drawing of the
    /// box, white of a card.
    fn framed(items: &mut Vec<Item>, _: PaneId, room: &Room, card: bool) -> bool {
        let color = if card {
            lokyr_render_core::Color::WHITE
        } else {
            lokyr_render_core::Color::BLACK
        };
        items.push(Item::Rect {
            rect: room.outer,
            color,
        });
        true
    }

    /// Tells `motions` a frame at `now` of the floating panes `panes`, of
    /// their marks, in the tab of the id `tab`, after a frame that showed
    /// `last`.
    fn frame(
        motions: &mut Motions,
        (tab, panes): (u64, &[(PaneId, u32)]),
        last: Option<&(Vec<Item>, Vec<Run>)>,
        now: Instant,
    ) {
        let floating: Vec<(PaneId, Rect)> = panes
            .iter()
            .map(|&(pane, mark)| (pane, room(mark)))
            .collect();
        let shown = Panes {
            tab: Some(TabId::of(tab)),
            floating: &floating,
            rooms: &[],
            last: last.map(|(items, runs)| (&items[..], &runs[..])),
            margin: MARGIN,
        };
        motions.settle(now, false);
        motions.begin(shown, now, false, picture);
    }

    /// What `motions` adds over `over` at `now`.
    fn added(motions: &Motions, over: Option<PaneId>, now: Instant) -> Vec<Item> {
        let mut items = Vec::new();
        motions.leave(over, &mut items, now, framed);
        items
    }

    /// The numbers of the pictures that `motions` adds over `over` at
    /// `now`, each over its box and the margin around it, or over what its
    /// box held.
    fn left(motions: &Motions, over: Option<PaneId>, now: Instant) -> Vec<u64> {
        added(motions, over, now)
            .iter()
            .filter_map(|item| match item {
                Item::Picture { rect, picture } => {
                    let mark = u32::try_from(picture.0).unwrap();
                    let over = if mark < HELD {
                        around(room(mark), MARGIN)
                    } else {
                        parts(mark - HELD).held()
                    };
                    assert_eq!(*rect, over);
                    Some(picture.0)
                }
                _ => None,
            })
            .collect()
    }

    /// The pictures that `motions` lets go, each once.
    fn let_go(motions: &mut Motions) -> Vec<u64> {
        motions.let_go().map(|picture| picture.0).collect()
    }

    #[test]
    fn a_floating_pane_new_since_the_last_frame_comes_and_one_gone_goes_as_its_picture() {
        let started = Instant::now();
        let (first, second) = (pane(), pane());
        let mut motions = Motions::default();
        // A window's first frame: its panes at rest.
        frame(&mut motions, (1, &[(first, 1)]), None, started);
        assert!(!motions.moving());
        // A new one comes, from clear and small.
        let one = list(&[(first, 1)]);
        frame(
            &mut motions,
            (1, &[(first, 1), (second, 2)]),
            Some(&one),
            started,
        );
        assert!(!motions.moves(first));
        assert_eq!(
            motions.transform(second, started),
            Some(Transform::away(room(2)))
        );
        let rested = started + motion::COMES.lasts;
        assert_eq!(
            motions.transform(second, rested),
            Some(Transform::rest(room(2)))
        );
        // Gone, it goes as a picture of its last drawings, over the pane
        // under it: the picture as it is at first, then in a group of the
        // pane's transform, which shows the whole of it.
        let both = list(&[(first, 1), (second, 2)]);
        frame(&mut motions, (1, &[(first, 1)]), Some(&both), rested);
        assert_eq!(
            motions.transform(second, rested),
            Some(Transform::rest(room(2)))
        );
        assert_eq!(left(&motions, Some(first), rested), [2]);
        assert!(left(&motions, None, rested).is_empty());
        let kept = Item::Picture {
            rect: around(room(2), MARGIN),
            picture: PictureId(2),
        };
        let items = added(&motions, Some(first), rested);
        assert_eq!(items, std::slice::from_ref(&kept));
        let half = rested + motion::GOES.lasts / 2;
        let group = motions.transform(second, half).unwrap();
        let group = group.group(room(2), MARGIN).unwrap();
        assert!(
            matches!(group, Item::PushGroup { from, .. } if from == around(room(2), MARGIN)),
            "{group:?}"
        );
        let items = added(&motions, Some(first), half);
        assert_eq!(items, [group, kept, Item::PopGroup]);
        // Until its end, when nothing of it is left, and its picture goes,
        // told once.
        assert!(let_go(&mut motions).is_empty());
        let gone = rested + motion::GOES.lasts;
        assert_eq!(
            motions.transform(second, gone),
            Some(Transform::away(room(2)))
        );
        frame(&mut motions, (1, &[(first, 1)]), Some(&one), gone);
        assert!(left(&motions, Some(first), gone).is_empty());
        assert!(!motions.moving() && motions.gone.is_empty());
        assert_eq!(let_go(&mut motions), [2]);
        assert!(let_go(&mut motions).is_empty());
    }

    #[test]
    fn a_pane_of_no_picture_shows_no_more_at_once() {
        let started = Instant::now();
        let (first, second) = (pane(), pane());
        let mut motions = Motions::default();
        frame(&mut motions, (1, &[(first, 1), (second, 2)]), None, started);
        let both = list(&[(first, 1), (second, 2)]);
        let shown = Panes {
            tab: Some(TabId::of(1)),
            floating: &[(first, room(1))],
            rooms: &[],
            last: Some((&both.0[..], &both.1[..])),
            margin: MARGIN,
        };
        // A renderer that keeps no picture: nothing of the pane goes, and
        // it leaves no animation running.
        motions.start(
            second,
            (Transform::away(room(2)), Transform::rest(room(2))),
            PACE,
            started,
        );
        motions.begin(shown, started, false, |_, _| None);
        assert!(!motions.moving() && motions.gone.is_empty());
        assert!(left(&motions, Some(first), started).is_empty());
        assert!(let_go(&mut motions).is_empty());
    }

    #[test]
    fn the_panes_that_go_keep_their_order_as_those_under_them_go_too() {
        let started = Instant::now();
        let (a, b, c) = (pane(), pane(), pane());
        let all = [(a, 1), (b, 2), (c, 3)];
        // The one in front goes: over the one right under it.
        let mut motions = Motions::default();
        frame(&mut motions, (1, &all), None, started);
        frame(
            &mut motions,
            (1, &[(a, 1), (b, 2)]),
            Some(&list(&all)),
            started,
        );
        assert_eq!(left(&motions, Some(b), started), [3]);
        assert!(left(&motions, Some(a), started).is_empty());
        let mut motions = Motions::default();
        frame(&mut motions, (1, &all), None, started);
        // The middle one goes: over the first.
        let shown = list(&all);
        frame(&mut motions, (1, &[(a, 1), (c, 3)]), Some(&shown), started);
        assert_eq!(left(&motions, Some(a), started), [2]);
        // The first too: both under the last, in their order.
        let shown = list(&[(a, 1), (c, 3)]);
        frame(&mut motions, (1, &[(c, 3)]), Some(&shown), started);
        assert_eq!(left(&motions, None, started), [1, 2]);
        assert!(left(&motions, Some(c), started).is_empty());
        // The last one: over them both.
        let shown = list(&[(c, 3)]);
        frame(&mut motions, (1, &[]), Some(&shown), started);
        assert_eq!(left(&motions, None, started), [1, 2, 3]);
        // One that shows again comes back from how it shows, live.
        let half = started + motion::GOES.lasts / 2;
        let shows = motions.transform(b, half).unwrap();
        frame(&mut motions, (1, &[(b, 2)]), Some(&list(&[])), half);
        assert_eq!(left(&motions, None, half), [1]);
        assert_eq!(left(&motions, Some(b), half), [3]);
        assert_eq!(motions.transform(b, half), Some(shows));
        // Its picture goes, as it shows of its own drawings again.
        assert_eq!(let_go(&mut motions), [2]);
        assert_eq!(
            motions.transform(b, half + motion::COMES.lasts),
            Some(Transform::rest(room(2)))
        );
    }

    #[test]
    fn nothing_comes_nor_goes_across_tabs_of_no_kept_frame_or_where_nothing_animates() {
        let started = Instant::now();
        let (first, second) = (pane(), pane());
        let one = list(&[(first, 1)]);
        let both = [(first, 1), (second, 2)];
        // Another tab's panes.
        let mut motions = Motions::default();
        frame(&mut motions, (1, &[(first, 1)]), None, started);
        frame(&mut motions, (2, &both), Some(&one), started);
        assert!(!motions.moving());
        // And back: the first tab's, of which nothing goes.
        frame(
            &mut motions,
            (1, &[(first, 1)]),
            Some(&list(&both)),
            started,
        );
        assert!(!motions.moving());
        assert!(left(&motions, Some(first), started).is_empty());
        // A surface that kept no frame, as of a window that was hidden.
        frame(&mut motions, (1, &both), None, started);
        assert!(!motions.moving());
        frame(&mut motions, (1, &[(first, 1)]), None, started);
        assert!(!motions.moving());
        // And one that lost its frame while a pane comes and another goes:
        // both at once, as the next frame shows them.
        frame(&mut motions, (1, &both), Some(&one), started);
        frame(
            &mut motions,
            (1, &[(second, 2)]),
            Some(&list(&both)),
            started,
        );
        assert!(motions.moves(first) && motions.moves(second));
        assert_eq!(left(&motions, None, started), [1]);
        assert!(let_go(&mut motions).is_empty());
        frame(&mut motions, (1, &[(second, 2)]), None, started);
        assert!(!motions.moving());
        assert!(left(&motions, None, started).is_empty() && motions.gone.is_empty());
        assert_eq!(let_go(&mut motions), [1]);
        // A frame that drew nothing of the pane that goes.
        frame(&mut motions, (1, &both), None, started);
        frame(&mut motions, (1, &[(first, 1)]), Some(&one), started);
        assert!(!motions.moving());
        // Where nothing animates.
        let floating = [(first, room(1)), (second, room(2))];
        let shown = Panes {
            tab: Some(TabId::of(1)),
            floating: &floating,
            rooms: &[],
            last: Some((&one.0[..], &one.1[..])),
            margin: MARGIN,
        };
        motions.begin(shown, started, true, picture);
        assert!(!motions.moving());
        // And where it animates again, of the same frames, it does.
        frame(&mut motions, (1, &[(first, 1)]), Some(&one), started);
        motions.begin(shown, started, false, picture);
        assert!(motions.moves(second));
    }

    /// A room in the splits, which is no pane's box.
    const SPLIT: Rect = Rect {
        x: 300,
        y: 40,
        width: 80,
        height: 60,
    };

    /// Tells `motions` a frame at `now` of the pane `pane`, of the mark 2:
    /// in its box where it floats, `floats`, and in the splits in the room
    /// `split`, where it has one, after a frame that showed `last`.
    fn moved(
        motions: &mut Motions,
        (pane, floats, split): (PaneId, bool, Option<Rect>),
        last: &(Vec<Item>, Vec<Run>),
        now: Instant,
    ) {
        let floating: &[(PaneId, Rect)] = if floats { &[(pane, room(2))] } else { &[] };
        let rooms: Vec<(PaneId, Rect)> = split.map(|room| (pane, room)).into_iter().collect();
        let shown = Panes {
            tab: Some(TabId::of(1)),
            floating,
            rooms: &rooms,
            last: Some((&last.0[..], &last.1[..])),
            margin: MARGIN,
        };
        motions.settle(now, false);
        motions.begin(shown, now, false, picture);
    }

    /// The panes on their way to their rooms in the splits.
    fn landing(motions: &Motions) -> Vec<(PaneId, Rect)> {
        motions.landing().collect()
    }

    #[test]
    fn a_pane_out_of_the_splits_comes_from_its_room_there_of_that_room_s_size() {
        let started = Instant::now();
        let pane = pane();
        let mut motions = Motions::default();
        moved(
            &mut motions,
            (pane, false, Some(SPLIT)),
            &list(&[]),
            started,
        );
        assert!(!motions.moving());
        // Out of the splits: from its room there, which its drawings fill.
        moved(&mut motions, (pane, true, None), &list(&[]), started);
        assert_eq!(
            motions.transform(pane, started),
            Some(Transform::filling(SPLIT))
        );
        let half = started + motion::COMES.lasts / 2;
        let between = Transform::filling(SPLIT).toward(Transform::rest(room(2)), 0.875);
        assert!(between.fills && between.opacity == 1.0 && between.scale == 1.0);
        assert_eq!(motions.transform(pane, half), Some(between));
        assert_eq!(
            motions.transform(pane, started + motion::COMES.lasts),
            Some(Transform::rest(room(2)))
        );
        // Of no picture, as it shows of its own drawings, and of no room
        // that waits for it.
        assert!(left(&motions, None, half).is_empty());
        assert!(landing(&motions).is_empty());
        assert!(let_go(&mut motions).is_empty());
    }

    /// What `motions` adds at `now` of a pane that the splits took, of
    /// the mark 2, whose box shows of `shows`: its frame of the room that
    /// its box takes, a card's, in a group where it shows faded or small,
    /// then the picture of what it held, at its own size, cut where the
    /// box ends.
    fn landed(shows: Transform) -> Vec<Item> {
        let frame = Item::Rect {
            rect: shows.room,
            color: lokyr_render_core::Color::WHITE,
        };
        let mut items = match shows.frame(MARGIN) {
            Some(group) => vec![group, frame, Item::PopGroup],
            None => vec![frame],
        };
        let held = parts(2).held();
        if let Some(group) = shows.held(held, room(2), 2) {
            let picture = Item::Picture {
                rect: held,
                picture: PictureId(u64::from(2 + HELD)),
            };
            items.extend([group, picture, Item::PopGroup]);
        }
        items
    }

    #[test]
    fn a_pane_into_the_splits_goes_to_its_room_there_its_frame_drawn_of_each_size() {
        let started = Instant::now();
        let pane = pane();
        let floated = list(&[(pane, 2)]);
        let kept = u64::from(2 + HELD);
        let mut motions = Motions::default();
        moved(&mut motions, (pane, true, None), &list(&[]), started);
        let rested = started + motion::COMES.lasts;
        moved(&mut motions, (pane, true, None), &floated, rested);
        assert!(!motions.moving());
        // Into the splits: its box goes from its place to its room there,
        // which waits for it, as a pane comes; its picture of what it
        // held alone, as its frame is drawn anew.
        moved(&mut motions, (pane, false, Some(SPLIT)), &floated, rested);
        let from = Transform::filling(room(2));
        assert_eq!(motions.transform(pane, rested), Some(from));
        assert_eq!(left(&motions, None, rested), [kept]);
        assert_eq!(landing(&motions), [(pane, SPLIT)]);
        // Its frame of its own box at first, as drawn, and what it held
        // within its insets.
        let first = added(&motions, None, rested);
        assert_eq!(first, landed(from));
        assert_eq!(first.len(), 4);
        assert!(added(&motions, Some(pane), rested).is_empty());
        let half = rested + motion::COMES.lasts / 2;
        let between = from.toward(Transform::filling(SPLIT), 0.875);
        assert!(between.fills && between.opacity == 1.0 && between.scale == 1.0);
        assert_eq!(motions.transform(pane, half), Some(between));
        moved(&mut motions, (pane, false, Some(SPLIT)), &list(&[]), half);
        assert_eq!(motions.transform(pane, half), Some(between));
        assert_eq!(landing(&motions), [(pane, SPLIT)]);
        // On its way: its frame of the room between, what it held cut
        // where that room ends, at its own size.
        let on = added(&motions, None, half);
        assert_eq!(on, landed(between));
        let Item::PushGroup { from: cut, to, .. } = on[1] else {
            panic!("{on:?}");
        };
        assert_eq!((cut.width, cut.height), (to.width, to.height));
        assert!(cut.width < room(2).width, "{cut:?}");
        // A frame that is not drawn, as of a pane that is no more, shows
        // nothing of it.
        let mut none = vec![drawing(7)];
        motions.leave(None, &mut none, half, |items, _, _, _| {
            items.push(drawing(8));
            false
        });
        assert_eq!(none, [drawing(7)]);
        // There, its room waits no more: its frame and what it held blend
        // into the pane under them.
        let there = rested + motion::COMES.lasts;
        moved(&mut motions, (pane, false, Some(SPLIT)), &list(&[]), there);
        let arrived = Transform::filling(SPLIT);
        assert_eq!(motions.transform(pane, there), Some(arrived));
        assert!(landing(&motions).is_empty());
        assert_eq!(added(&motions, None, there), landed(arrived));
        let blending = there + motion::BLENDS.lasts / 2;
        moved(
            &mut motions,
            (pane, false, Some(SPLIT)),
            &list(&[]),
            blending,
        );
        let faded = Transform {
            opacity: 0.5,
            ..arrived
        };
        assert_eq!(motions.transform(pane, blending), Some(faded));
        let blended = added(&motions, None, blending);
        assert_eq!(blended, landed(faded));
        assert_eq!(blended.len(), 6);
        assert!(let_go(&mut motions).is_empty());
        // Until the pane shows alone, and its picture goes.
        let alone = there + motion::BLENDS.lasts;
        moved(&mut motions, (pane, false, Some(SPLIT)), &list(&[]), alone);
        assert!(!motions.moving() && motions.gone.is_empty());
        assert_eq!(let_go(&mut motions), [kept]);
    }

    #[test]
    fn a_pane_on_its_way_into_the_splits_follows_its_room_and_shows_no_more_as_its_pane_closes() {
        let started = Instant::now();
        let pane = pane();
        let floated = list(&[(pane, 2)]);
        let other = Rect { x: 500, ..SPLIT };
        let mut motions = Motions::default();
        moved(&mut motions, (pane, true, None), &floated, started);
        moved(&mut motions, (pane, false, Some(SPLIT)), &floated, started);
        // Its room moved: from how it shows to where its room is now.
        let half = started + motion::COMES.lasts / 2;
        let shows = motions.transform(pane, half).unwrap();
        moved(&mut motions, (pane, false, Some(other)), &list(&[]), half);
        assert_eq!(landing(&motions), [(pane, other)]);
        assert_eq!(motions.transform(pane, half), Some(shows));
        assert_eq!(
            motions.transform(pane, half + motion::COMES.lasts),
            Some(Transform::filling(other))
        );
        // The same room again starts nothing anew.
        let later = half + motion::COMES.lasts / 2;
        let on = shows.toward(Transform::filling(other), 0.875);
        assert_eq!(motions.transform(pane, later), Some(on));
        moved(&mut motions, (pane, false, Some(other)), &list(&[]), later);
        assert_eq!(
            motions.transform(pane, half + motion::COMES.lasts),
            Some(Transform::filling(other))
        );
        assert_eq!(left(&motions, None, later), [u64::from(2 + HELD)]);
        // Its pane closed: of no frame to draw, it shows no more at once,
        // no room waits for it, and its picture goes.
        moved(&mut motions, (pane, false, None), &list(&[]), later);
        assert!(landing(&motions).is_empty());
        assert!(!motions.moving() && motions.gone.is_empty());
        assert!(added(&motions, None, later).is_empty());
        assert_eq!(let_go(&mut motions), [u64::from(2 + HELD)]);
    }

    #[test]
    fn a_pane_moved_again_on_its_way_goes_on_from_how_it_shows() {
        let started = Instant::now();
        let pane = pane();
        let floated = list(&[(pane, 2)]);
        let kept = u64::from(2 + HELD);
        let mut motions = Motions::default();
        moved(&mut motions, (pane, true, None), &floated, started);
        moved(&mut motions, (pane, false, Some(SPLIT)), &floated, started);
        // Out of the splits again on its way to them: its picture goes,
        // and its box comes back to its place from the room that it had
        // taken.
        let half = started + motion::COMES.lasts / 2;
        let shows = motions.transform(pane, half).unwrap();
        assert!(shows.fills && shows.room != SPLIT && shows.room != room(2));
        moved(&mut motions, (pane, true, None), &list(&[]), half);
        assert_eq!(let_go(&mut motions), [kept]);
        assert!(landing(&motions).is_empty() && added(&motions, None, half).is_empty());
        assert_eq!(motions.transform(pane, half), Some(shows));
        let back = half + motion::COMES.lasts;
        assert_eq!(
            motions.transform(pane, back),
            Some(Transform::rest(room(2)))
        );
        // Into them again on its way to its box, where the surface kept
        // none of its drawings as at rest: in its room there at once.
        let later = half + motion::COMES.lasts / 2;
        moved(&mut motions, (pane, false, Some(SPLIT)), &list(&[]), later);
        assert!(!motions.moving() && motions.gone.is_empty());
        assert!(landing(&motions).is_empty() && added(&motions, None, later).is_empty());
        assert!(let_go(&mut motions).is_empty());
    }

    #[test]
    fn a_pane_that_the_splits_take_as_it_comes_goes_on_from_how_it_shows() {
        let started = Instant::now();
        let pane = pane();
        let floated = list(&[(pane, 2)]);
        let mut motions = Motions::default();
        moved(&mut motions, (pane, false, None), &list(&[]), started);
        // New, it comes, faded and small, its drawings as at rest.
        moved(&mut motions, (pane, true, None), &list(&[]), started);
        let half = started + motion::COMES.lasts / 2;
        let shows = motions.transform(pane, half).unwrap();
        assert!(!shows.fills && shows.opacity < 1.0 && shows.scale < 1.0);
        // The splits take it: its box, as faded and small, to its room
        // there, whole once in it.
        moved(&mut motions, (pane, false, Some(SPLIT)), &floated, half);
        assert_eq!(landing(&motions), [(pane, SPLIT)]);
        assert_eq!(motions.transform(pane, half), Some(shows));
        assert_eq!(added(&motions, None, half), landed(shows));
        assert_eq!(added(&motions, None, half).len(), 6);
        assert_eq!(
            motions.transform(pane, half + motion::COMES.lasts),
            Some(Transform::filling(SPLIT))
        );
        // Where nothing animates, it is in its room at once.
        motions.settle(half, true);
        assert!(!motions.moving() && landing(&motions).is_empty());
        assert_eq!(let_go(&mut motions), [u64::from(2 + HELD)]);
    }

    #[test]
    fn a_window_that_closes_lets_the_pictures_of_its_panes_that_go_go() {
        let started = Instant::now();
        let (first, second) = (pane(), pane());
        let both = [(first, 1), (second, 2)];
        let mut motions = Motions::default();
        frame(&mut motions, (1, &both), None, started);
        frame(&mut motions, (1, &[]), Some(&list(&both)), started);
        assert_eq!(left(&motions, None, started), [1, 2]);
        motions.clear();
        assert!(!motions.moving() && left(&motions, None, started).is_empty());
        assert_eq!(let_go(&mut motions), [1, 2]);
    }

    #[test]
    fn a_wrapped_pane_s_drawings_are_told_within_its_group_s_marks() {
        let started = Instant::now();
        let pane = pane();
        let mut motions = Motions::default();
        let mut items = vec![drawing(0), drawing(1), drawing(2)];
        assert_eq!(motions.wrap(&mut items, 1, (pane, ROOM), 4, started), 1..3);
        motions.start(
            pane,
            (Transform::away(ROOM), Transform::rest(ROOM)),
            PACE,
            started,
        );
        let range = motions.wrap(&mut items, 1, (pane, ROOM), 4, started);
        assert_eq!(range, 2..4);
        assert_eq!(items[range], [drawing(1), drawing(2)]);
        // A start past the list's end holds nothing.
        let mut items = vec![drawing(0)];
        assert_eq!(motions.wrap(&mut items, 9, (pane, ROOM), 4, started), 1..1);
    }
}
