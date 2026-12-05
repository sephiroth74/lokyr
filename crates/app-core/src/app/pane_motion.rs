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
//! A pane that leaves the splits for a box comes from its room there, of
//! that room's size, and one that the splits take goes to its room there,
//! empty until then, where its picture then blends into the pane.
//! Nothing comes nor goes across a change of the tab, in a window's first
//! frame, nor where the surface kept no frame, as of a window that was
//! hidden.

use std::collections::HashMap;
use std::ops::Range;
use std::time::Instant;

use lokyr_kernel::workspace::{PaneId, TabId};
use lokyr_platform_core::Platform;
use lokyr_render_core::{Item, PictureId, Rect};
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
    /// Its box, as the list draws it at rest.
    pub(crate) room: Rect,
    /// Its drawings in the list, but its group's marks.
    pub(crate) items: Range<usize>,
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
    /// Its box, as its picture shows it at rest.
    room: Rect,
    /// The pixels around its box that its picture holds.
    margin: u32,
    /// The picture of its last drawings: its box and the margin around it.
    picture: PictureId,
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
    /// that left the splits from its room there, of that room's size, and
    /// those that show no more go out of theirs, one that the splits took
    /// to its room there: each as the picture that `keep` makes of its
    /// last drawings, of its box with the margin around it, the picture's
    /// corner that rectangle's, and at once of none. Nothing comes nor
    /// goes across a change of the tab,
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
                // where the splits moved it, and goes from how it shows
                // where they hold its pane no more.
                for index in 0..self.gone.len() {
                    let Gone {
                        pane,
                        lands: Some(to),
                        ..
                    } = self.gone[index]
                    else {
                        continue;
                    };
                    let room = shown.rooms.iter().find(|&&(of, _)| of == pane);
                    let Some(shows) = self.transform(pane, now) else {
                        continue;
                    };
                    match room {
                        Some(&(_, room)) if room == to => {}
                        Some(&(_, room)) => {
                            self.gone[index].lands = Some(room);
                            let to = Transform::filling(room);
                            self.start(pane, (shows, to), motion::COMES, now);
                        }
                        None => {
                            self.gone[index].lands = None;
                            let to = Transform {
                                opacity: 0.0,
                                scale: motion::SMALL,
                                ..shows
                            };
                            self.start(pane, (shows, to), motion::GOES, now);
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
                    // room there.
                    let lands = shown.rooms.iter().find(|&&(of, _)| of == pane);
                    let kept = runs.iter().find(|run| run.pane == pane).and_then(|run| {
                        let drawn = items.get(run.items.clone())?;
                        let picture = keep(drawn, around(run.room, shown.margin))?;
                        Some((run.room, picture))
                    });
                    match kept {
                        Some((room, picture)) => {
                            // Into the splits, it arrives as a pane comes;
                            // closed or hidden, it goes.
                            let (to, pace) = match lands {
                                Some(&(_, split)) => (Transform::filling(split), motion::COMES),
                                None => (Transform::away(room), motion::GOES),
                            };
                            self.start(pane, (Transform::rest(room), to), pace, now);
                            self.gone.insert(
                                at,
                                Gone {
                                    pane,
                                    room,
                                    margin: shown.margin,
                                    picture,
                                    over: under,
                                    lands: lands.map(|&(_, split)| split),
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
    /// picture, in a group of its transform at `now`.
    pub(crate) fn leave(&self, over: Option<PaneId>, items: &mut Vec<Item>, now: Instant) {
        for gone in self.gone.iter().filter(|gone| gone.over == over) {
            let Some(transform) = self.transform(gone.pane, now) else {
                continue;
            };
            let picture = Item::Picture {
                rect: around(gone.room, gone.margin),
                picture: gone.picture,
            };
            match transform.group(gone.room, gone.margin) {
                Some(group) => items.extend([group, picture, Item::PopGroup]),
                None => items.push(picture),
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

    /// A display list of the floating panes `panes`, each a drawing of its
    /// mark, after a drawing of the splits.
    fn list(panes: &[(PaneId, u32)]) -> (Vec<Item>, Vec<Run>) {
        let mut items = vec![drawing(0)];
        let mut runs = Vec::new();
        for &(pane, mark) in panes {
            runs.push(Run {
                pane,
                room: room(mark),
                items: items.len()..items.len() + 1,
            });
            items.push(drawing(mark));
        }
        (items, runs)
    }

    /// The pixels around a pane's box that the tests' pictures hold.
    const MARGIN: u32 = 4;

    /// The picture of a pane's drawings, of its mark's number, which holds
    /// its box and the margin around it.
    fn picture(drawn: &[Item], of: Rect) -> Option<PictureId> {
        let [Item::Rect { rect, .. }] = drawn else {
            panic!("{drawn:?}");
        };
        assert_eq!(of, around(room(rect.width), MARGIN));
        Some(PictureId(rect.width.into()))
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

    /// The marks of the panes whose pictures `motions` adds over `over` at
    /// `now`, each over its box and the margin around it.
    fn left(motions: &Motions, over: Option<PaneId>, now: Instant) -> Vec<u64> {
        let mut items = Vec::new();
        motions.leave(over, &mut items, now);
        items
            .iter()
            .filter_map(|item| match item {
                Item::Picture { rect, picture } => {
                    let mark = u32::try_from(picture.0).unwrap();
                    assert_eq!(*rect, around(room(mark), MARGIN));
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
        let mut items = Vec::new();
        motions.leave(Some(first), &mut items, rested);
        assert_eq!(items, std::slice::from_ref(&kept));
        let half = rested + motion::GOES.lasts / 2;
        let group = motions.transform(second, half).unwrap();
        let group = group.group(room(2), MARGIN).unwrap();
        assert!(
            matches!(group, Item::PushGroup { from, .. } if from == around(room(2), MARGIN)),
            "{group:?}"
        );
        items.clear();
        motions.leave(Some(first), &mut items, half);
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

    #[test]
    fn a_pane_into_the_splits_goes_to_its_room_there_where_its_picture_blends_into_it() {
        let started = Instant::now();
        let pane = pane();
        let floated = list(&[(pane, 2)]);
        let mut motions = Motions::default();
        moved(&mut motions, (pane, true, None), &list(&[]), started);
        let rested = started + motion::COMES.lasts;
        moved(&mut motions, (pane, true, None), &floated, rested);
        assert!(!motions.moving());
        // Into the splits: its picture goes from its box to its room
        // there, which waits for it, as a pane comes.
        moved(&mut motions, (pane, false, Some(SPLIT)), &floated, rested);
        assert_eq!(
            motions.transform(pane, rested),
            Some(Transform::rest(room(2)))
        );
        assert_eq!(left(&motions, None, rested), [2]);
        assert_eq!(landing(&motions), [(pane, SPLIT)]);
        let half = rested + motion::COMES.lasts / 2;
        let between = Transform::rest(room(2)).toward(Transform::filling(SPLIT), 0.875);
        assert!(between.fills && between.opacity == 1.0 && between.scale == 1.0);
        assert_eq!(motions.transform(pane, half), Some(between));
        moved(&mut motions, (pane, false, Some(SPLIT)), &list(&[]), half);
        assert_eq!(motions.transform(pane, half), Some(between));
        assert_eq!(landing(&motions), [(pane, SPLIT)]);
        // There, its room waits no more: the picture, which fills it,
        // blends into the pane under it.
        let there = rested + motion::COMES.lasts;
        moved(&mut motions, (pane, false, Some(SPLIT)), &list(&[]), there);
        assert_eq!(
            motions.transform(pane, there),
            Some(Transform::filling(SPLIT))
        );
        assert!(landing(&motions).is_empty());
        assert_eq!(left(&motions, None, there), [2]);
        let blending = there + motion::BLENDS.lasts / 2;
        moved(
            &mut motions,
            (pane, false, Some(SPLIT)),
            &list(&[]),
            blending,
        );
        let faded = Transform {
            opacity: 0.5,
            ..Transform::filling(SPLIT)
        };
        assert_eq!(motions.transform(pane, blending), Some(faded));
        assert_eq!(left(&motions, None, blending), [2]);
        assert!(let_go(&mut motions).is_empty());
        // Until the pane shows alone, and its picture goes.
        let alone = there + motion::BLENDS.lasts;
        moved(&mut motions, (pane, false, Some(SPLIT)), &list(&[]), alone);
        assert!(!motions.moving() && motions.gone.is_empty());
        assert_eq!(let_go(&mut motions), [2]);
    }

    #[test]
    fn a_pane_on_its_way_into_the_splits_follows_its_room_and_goes_where_its_pane_closes() {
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
        let shows = motions.transform(pane, later).unwrap();
        assert_eq!(shows, on);
        moved(&mut motions, (pane, false, Some(other)), &list(&[]), later);
        assert_eq!(
            motions.transform(pane, half + motion::COMES.lasts),
            Some(Transform::filling(other))
        );
        // Its pane closed: no room waits for it, and it goes from how it
        // shows, where it is.
        moved(&mut motions, (pane, false, None), &list(&[]), later);
        assert!(landing(&motions).is_empty());
        assert_eq!(motions.transform(pane, later), Some(shows));
        assert_eq!(left(&motions, None, later), [2]);
        let gone = later + motion::GOES.lasts;
        let away = Transform {
            opacity: 0.0,
            scale: motion::SMALL,
            ..shows
        };
        assert_eq!(motions.transform(pane, gone), Some(away));
        assert!(let_go(&mut motions).is_empty());
        moved(&mut motions, (pane, false, None), &list(&[]), gone);
        assert!(!motions.moving() && motions.gone.is_empty());
        assert_eq!(let_go(&mut motions), [2]);
    }

    #[test]
    fn a_pane_moved_again_on_its_way_goes_on_from_how_it_shows() {
        let started = Instant::now();
        let pane = pane();
        let floated = list(&[(pane, 2)]);
        let mut motions = Motions::default();
        moved(&mut motions, (pane, true, None), &floated, started);
        moved(&mut motions, (pane, false, Some(SPLIT)), &floated, started);
        // Out of the splits again on its way to them: its picture goes,
        // and it comes back to its box from how the picture showed.
        let half = started + motion::COMES.lasts / 2;
        let shows = motions.transform(pane, half).unwrap();
        assert!(shows.fills && shows.room != SPLIT && shows.room != room(2));
        moved(&mut motions, (pane, true, None), &list(&[]), half);
        assert_eq!(let_go(&mut motions), [2]);
        assert!(landing(&motions).is_empty() && left(&motions, None, half).is_empty());
        assert_eq!(motions.transform(pane, half), Some(shows));
        let back = half + motion::COMES.lasts;
        assert_eq!(
            motions.transform(pane, back),
            Some(Transform::rest(room(2)))
        );
        // Into them again on its way to its box: a new picture, from how
        // the pane showed to its room there.
        let later = half + motion::COMES.lasts / 2;
        let shows = motions.transform(pane, later).unwrap();
        moved(&mut motions, (pane, false, Some(SPLIT)), &floated, later);
        assert_eq!(landing(&motions), [(pane, SPLIT)]);
        assert_eq!(left(&motions, None, later), [2]);
        assert_eq!(motions.transform(pane, later), Some(shows));
        assert_eq!(
            motions.transform(pane, later + motion::COMES.lasts),
            Some(Transform::filling(SPLIT))
        );
        // Where nothing animates, it is in its room at once.
        motions.settle(later, true);
        assert!(!motions.moving() && landing(&motions).is_empty());
        assert_eq!(let_go(&mut motions), [2]);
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
