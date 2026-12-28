//! The panes' scroll bars, which the frames draw over each pane's right
//! edge, as macOS shows its own: as the view moves through the scrollback,
//! a thin knob that fades a while after; as the pointer comes over it, a
//! wider knob over a track, which a drag moves the view by, and a click on
//! the track pages or jumps, as the system's settings say, by pixels with
//! `smooth-scroll`, the knob's place of the view's share of a row too, its
//! drag by pixels and a click on the track gliding there; always, as they
//! say so or the config does. The marks of a search's matches show along it
//! while the search shows them, which keeps it shown. Shown over the
//! panes, it takes no column of the grid, and a view that shows every row,
//! or the alternate screen, has none; shown always, each pane keeps a room
//! for it at its right, past its padding, as the system's own bars take
//! theirs, where a view that shows every row, or the alternate screen,
//! shows its track alone. A floating pane's bar is within its box, at its
//! grid's right, which takes its presses before the box's pane and hides
//! the bars under the box.

use std::time::{Duration, Instant};

use lokyr_kernel::config::Scrollbar as Shows;
use lokyr_kernel::workspace::{PaneId, Workspace};
use lokyr_platform_core::{Modifiers, MouseButton, Platform, Point, PointerShape, WindowId};
use lokyr_render_core::{Rect, Shape};
use lokyr_ui_core::floating::Room;
use lokyr_ui_core::scrollbar::{self, Look, Mark, Rows};
use lokyr_ui_core::theme::Tokens;
use lokyr_vt_core::terminal::Scroll;

use super::App;
use crate::drawing::Backend;
use crate::window::Window;

/// How long a bar shows after the view last moved, or the pointer left it.
pub(crate) const SHOW: Duration = Duration::from_millis(1000);

/// How long its fade then takes.
pub(crate) const FADE: Duration = Duration::from_millis(300);

/// How long a press held over a bar's track waits before it pages again,
/// as the system's scroll bars do.
pub(crate) const PAGE_DELAY: Duration = Duration::from_millis(250);

/// How often it pages then, until the knob reaches the pointer.
pub(crate) const PAGE_EVERY: Duration = Duration::from_millis(50);

/// When the bars show: never, as the view moves and the pointer comes over
/// them, or always.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Never,
    Overlay,
    Always,
}

/// A pane's bar, as a window's frame laid it out: its pane, its area in
/// pixels, the rows that it moves through, the number of the oldest, how it
/// looks, and its marks.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Bar {
    pub(crate) pane: PaneId,
    pub(crate) area: Rect,
    pub(crate) rows: Rows,
    pub(crate) oldest: i64,
    pub(crate) look: Look,
    pub(crate) marks: Vec<Mark>,
}

/// What a window keeps of a pane's bar between its frames: where the view
/// was, its rows' epoch, its first row's number, how many rows it was
/// above the screen and its share of a row past its first; and when the
/// view last moved, or the pointer left the bar, from when it shows a
/// while.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Kept {
    view: Option<(u64, i64, i64, f32)>,
    moved: Option<Instant>,
}

/// A knob's drag: its pane, and how far below the knob's top the pointer
/// took it, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BarDrag {
    pane: PaneId,
    grab: f32,
}

/// A press held over a bar's track, which pages toward the pointer until
/// the knob reaches it: its pane, whether it pages up, and where the
/// pointer is, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BarPaging {
    pane: PaneId,
    up: bool,
    at: Point,
}

/// What a frame's bars ask of the app: when the next one's fade starts, if
/// one waits, and whether one fades now, which takes the next frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Settled {
    pub(super) due: Option<Instant>,
    pub(super) fading: bool,
}

/// Lays out `state`'s panes' bars for a frame at `now`, of `workspace`'s
/// panes, as `mode` shows them, on a display of `scale`, each pane's room
/// of the splits widened at the right by `padding` pixels, its padding and
/// its bar's room where the bars show always, a floating pane's bar within
/// its box, at its grid's right, its fade ending at once where the system
/// reduces motion: a view that moved since the last frame, both through its
/// rows and from the screen, shows its bar again; shown always, a bar of no
/// rows to move through, as of the alternate screen, shows its track.
pub(super) fn settle<B: Backend>(
    workspace: &Workspace,
    state: &mut Window<B>,
    mode: Mode,
    (scale, padding): (f64, u32),
    (now, reduced): (Instant, bool),
) -> Settled {
    let Window {
        views,
        floating_rooms,
        bars,
        bars_kept,
        bar_hover,
        bar_drag,
        bar_due,
        ..
    } = state;
    let mut settled = Settled::default();
    let mut laid = Vec::new();
    let scale = scale as f32;
    for view in views.iter() {
        let Some(viewport) = workspace
            .pane(view.pane)
            .and_then(lokyr_kernel::workspace::Pane::viewport)
        else {
            continue;
        };
        let kept = bars_kept.entry(view.pane).or_default();
        let share = workspace
            .pane(view.pane)
            .map_or(0.0, |pane| pane.snapshot().fraction());
        let place = (
            viewport.epoch,
            viewport.top,
            viewport.screen - viewport.top,
            share,
        );
        if let Some((epoch, top, above, was)) = kept.view
            && epoch == place.0
            && ((top != place.1 && above != place.2) || was != share)
        {
            kept.moved = Some(now);
        }
        kept.view = Some(place);
        if mode == Mode::Never || (viewport.alternate && mode == Mode::Overlay) {
            continue;
        }
        // The view's rows, each fold's placeholder one; the alternate
        // screen's, of no scrollback, its own alone.
        let (folded, above) = workspace
            .pane(view.pane)
            .map_or((0, 0), |pane| pane.snapshot().folded());
        let rows = if viewport.alternate {
            Rows {
                total: u64::from(viewport.rows),
                top: 0,
                share: 0.0,
                shown: u64::from(viewport.rows),
            }
        } else {
            view_rows(
                (viewport.oldest, viewport.top, viewport.screen),
                (viewport.rows, share),
                (folded, above),
            )
        };
        if !rows.scrolls() && mode == Mode::Overlay {
            continue;
        }
        let area = match floating_rooms.iter().find(|&&(of, _)| of == view.pane) {
            Some((_, room)) => room.bar(scale),
            None => scrollbar::area(
                Rect {
                    width: view.rect.width + padding,
                    ..view.rect
                },
                scale,
            ),
        };
        let slots = scrollbar::mark_slots(area, scale);
        // The terminal's lock, of a search that shows its matches alone,
        // over rows to move through.
        let marks: Vec<Mark> = workspace
            .pane(view.pane)
            .filter(|pane| rows.scrolls() && pane.snapshot().matches_shown())
            .map_or_default(|pane| pane.match_marks(slots))
            .into_iter()
            .map(|(at, current)| Mark {
                at: (at as f32 + 0.5) / slots as f32,
                current,
            })
            .collect();
        let dragged = bar_drag.is_some_and(|drag| drag.pane == view.pane);
        let hovered = *bar_hover == Some(view.pane);
        let opacity = if mode == Mode::Always || dragged || hovered || !marks.is_empty() {
            1.0
        } else {
            match kept.moved {
                Some(moved) if now < moved + SHOW => {
                    let shown = moved + SHOW;
                    settled.due = Some(settled.due.map_or(shown, |due| due.min(shown)));
                    1.0
                }
                Some(moved) if !reduced && now < moved + SHOW + FADE => {
                    settled.fading = true;
                    let since = (now - moved - SHOW).as_secs_f32();
                    1.0 - since / FADE.as_secs_f32()
                }
                _ => 0.0,
            }
        };
        laid.push(Bar {
            pane: view.pane,
            area,
            rows,
            oldest: viewport.oldest,
            look: Look {
                opacity,
                wide: mode == Mode::Always || dragged || hovered,
                pressed: dragged,
            },
            marks,
        });
    }
    bars_kept.retain(|pane, _| views.iter().any(|view| view.pane == *pane));
    if bar_hover.is_some_and(|hovered| !laid.iter().any(|bar| bar.pane == hovered)) {
        *bar_hover = None;
    }
    *bars = laid;
    *bar_due = settled.due;
    settled
}

/// The rows that a bar moves through, of a view of `shown` rows from the
/// row numbered `top`, scrolled `share` of a row past it, between the
/// oldest row's number and the screen's first's, of the folds that it
/// shows, how many rows they hold and how many of those lie above the
/// view, each fold's placeholder one.
fn view_rows(
    (oldest, top, screen): (i64, i64, i64),
    (shown, share): (u16, f32),
    (folded, above): (usize, usize),
) -> Rows {
    let count = |rows: i64| u64::try_from(rows).unwrap_or(0);
    Rows {
        total: (count(screen - oldest) + u64::from(shown)).saturating_sub(folded as u64),
        top: count(top - oldest).saturating_sub(above as u64),
        share,
        shown: u64::from(shown),
    }
}

/// The shapes of `bars`, in `tokens`' colors, on a display of `scale`.
pub(super) fn shapes(bars: &[Bar], tokens: &Tokens, scale: f64) -> Vec<Shape> {
    bars.iter()
        .flat_map(|bar| {
            scrollbar::shapes(
                bar.area,
                bar.rows,
                bar.look,
                &bar.marks,
                tokens,
                scale as f32,
            )
        })
        .collect()
}

/// Whether `position`, in points, is in `area`, in pixels, on a display of
/// `scale`.
pub(super) fn holds(area: Rect, position: Point, scale: f64) -> bool {
    let (x, y) = (position.x * scale, position.y * scale);
    let (left, top) = (f64::from(area.x), f64::from(area.y));
    (left..left + f64::from(area.width)).contains(&x)
        && (top..top + f64::from(area.height)).contains(&y)
}

/// The bar of `bars` under `position`, in points, on a display of `scale`,
/// of a window whose floating panes are `rooms`: the box in front there
/// hides the bars under it, its own but.
fn bar_at<'a>(
    bars: &'a [Bar],
    rooms: &[(PaneId, Room)],
    position: Point,
    scale: f64,
) -> Option<&'a Bar> {
    let front = super::floating::front_at(rooms, position, scale).map(|(pane, _)| pane);
    bars.iter()
        .find(|bar| front.is_none_or(|front| bar.pane == front) && holds(bar.area, position, scale))
}

/// The scroll that puts the view's first row at `top`, from the oldest, of
/// `bar`'s rows, each fold's placeholder one: to the screen, which the view
/// then follows, at the last.
fn scroll_to(bar: &Bar, top: u64) -> Scroll {
    if top >= bar.rows.total.saturating_sub(bar.rows.shown) {
        Scroll::Bottom
    } else {
        Scroll::Shown(usize::try_from(top).unwrap_or(usize::MAX))
    }
}

impl<B: Backend> App<B> {
    /// When the bars show, as the config says, and the system's settings
    /// where it leaves it to them.
    pub(super) fn bar_mode(&self, platform: &dyn Platform) -> Mode {
        match self.config.window.scrollbar {
            Shows::Never => Mode::Never,
            Shows::Always => Mode::Always,
            Shows::System if platform.scrollers().overlay => Mode::Overlay,
            Shows::System => Mode::Always,
        }
    }

    /// The room, in pixels on a display of `scale`, that each pane keeps at
    /// its right, past its padding, for its scroll bar, where the bars show
    /// always, as the system's own take their room; none where they show
    /// over the panes, or never.
    pub(super) fn bar_room(&self, platform: &dyn Platform, scale: f64) -> u32 {
        match self.bar_mode(platform) {
            Mode::Always => scrollbar::width(scale as f32),
            Mode::Overlay | Mode::Never => 0,
        }
    }

    /// Whether the bar of `pane` moves its view by pixels: with
    /// `smooth-scroll`, of a view of no folds, which scrolls by whole rows.
    fn bar_by_pixels(&self, pane: PaneId) -> bool {
        self.config.window.smooth_scroll
            && self
                .workspace
                .pane(pane)
                .is_some_and(|pane| pane.snapshot().folded() == (0, 0))
    }

    /// The pointer pressed or released `button` over `window` at
    /// `position`, with `mods`: a release ends a knob's drag under way; the
    /// left button's press over a bar that shows drags its knob, or, over
    /// its track, pages toward the press, or jumps there, the knob's middle
    /// at the press, which the drag then holds, as the system's settings
    /// say, Option the other way; by pixels, the view glides a page, or
    /// there; a page held pages again after a while, until the knob
    /// reaches the pointer; a bar of no rows to move through takes it, of
    /// nothing. Whether a bar took it.
    pub(super) fn bar_button(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        (button, pressed): (MouseButton, bool),
        (position, mods): (Point, Modifiers),
    ) -> bool {
        let Some(scale) = platform.window_scale(window) else {
            return false;
        };
        let jump = platform.scrollers().jump_to_spot != (mods.left_alt || mods.right_alt);
        let Some(state) = self.windows.get_mut(&window) else {
            return false;
        };
        if !pressed {
            let held = match (state.bar_drag.take(), state.bar_paging.take()) {
                (Some(drag), _) => drag.pane,
                (None, Some(paging)) => paging.pane,
                (None, None) => return false,
            };
            state.bars_kept.entry(held).or_default().moved = Some(Instant::now());
            state.pointer_held = None;
            platform.hold_pointer(window, None);
            if let Some((timer, _)) = self.page_timer.take() {
                platform.cancel_timer(timer);
            }
            platform.request_frame(window);
            return true;
        }
        if button != MouseButton::Left {
            return false;
        }
        // A floating pane's box takes the press before what lies under it,
        // its own bar but.
        let Some(bar) = bar_at(&state.bars, &state.floating_rooms, position, scale)
            .filter(|bar| bar.look.opacity > 0.0)
            .cloned()
        else {
            return false;
        };
        // A bar of no rows to move through, in its own room, takes the press,
        // which no cell lies under, and moves nothing.
        if !bar.rows.scrolls() {
            return true;
        }
        let scale = scale as f32;
        let y = position.y as f32 * scale;
        let knob = scrollbar::knob(bar.area, bar.rows, true, scale);
        let on_knob = (knob.y as f32..knob.y as f32 + knob.height as f32).contains(&y);
        let by_pixels = self.bar_by_pixels(bar.pane);
        // The view's place now, from the oldest row, as the bar shows it.
        // Far fewer rows than an `f64` holds exactly.
        let place = bar.rows.top as f64 + f64::from(bar.rows.share);
        let grab = if on_knob {
            y - knob.y as f32
        } else if jump {
            let top = scrollbar::centered_at(bar.area, bar.rows, scale, y);
            if by_pixels {
                let there = scrollbar::place_at(bar.area, bar.rows, scale, top);
                self.glide(platform, window, bar.pane, place - there);
            } else if let Some(pane) = self.workspace.pane(bar.pane) {
                pane.scroll(scroll_to(
                    &bar,
                    scrollbar::top_at(bar.area, bar.rows, scale, top),
                ));
            }
            y - top
        } else {
            // A page toward the press, and, while it is held, more after a
            // while, until the knob reaches it.
            let up = y < knob.y as f32;
            self.bar_page(platform, window, bar.pane, up);
            if let Some(state) = self.windows.get_mut(&window) {
                state.bar_paging = Some(BarPaging {
                    pane: bar.pane,
                    up,
                    at: position,
                });
                state.pointer_held = Some(PointerShape::Arrow);
            }
            platform.hold_pointer(window, Some(PointerShape::Arrow));
            self.page_again_at(platform, window, Instant::now() + PAGE_DELAY);
            platform.request_frame(window);
            return true;
        };
        if let Some(state) = self.windows.get_mut(&window) {
            state.bar_drag = Some(BarDrag {
                pane: bar.pane,
                grab,
            });
            state.pointer_held = Some(PointerShape::Arrow);
        }
        platform.hold_pointer(window, Some(PointerShape::Arrow));
        platform.request_frame(window);
        true
    }

    /// The pointer moved to `position` over `window` in a knob's drag: the
    /// view goes to the row that the knob's place gives, or, by pixels, to
    /// its place, of a share of a row too; at the track's last, to the
    /// screen; a held page follows it. Whether a drag or a page was under
    /// way.
    pub(super) fn bar_dragged(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        position: Point,
    ) -> bool {
        let Some(scale) = platform.window_scale(window).map(|scale| scale as f32) else {
            return false;
        };
        // A held page follows the pointer along the track, and pages again
        // toward it, if it had stopped.
        if let Some(state) = self.windows.get_mut(&window)
            && let Some(paging) = &mut state.bar_paging
        {
            paging.at = position;
            if self.page_timer.is_none() && self.pages_again(platform, window) {
                self.page_again_at(platform, window, Instant::now() + PAGE_EVERY);
            }
            return true;
        }
        let Some(state) = self.windows.get(&window) else {
            return false;
        };
        let Some(drag) = state.bar_drag else {
            return false;
        };
        let Some(bar) = state.bars.iter().find(|bar| bar.pane == drag.pane) else {
            return true;
        };
        let top = position.y as f32 * scale - drag.grab;
        let by_pixels = self.bar_by_pixels(drag.pane);
        if let Some(pane) = self.workspace.pane(drag.pane) {
            if by_pixels {
                // Far fewer rows than an `f64` holds exactly.
                let place = scrollbar::place_at(bar.area, bar.rows, scale, top);
                // At the track's last, the screen, however many rows came
                // since the bar's frame, which the view then follows.
                if place >= bar.rows.last_top() as f64 {
                    pane.scroll(Scroll::Bottom);
                } else {
                    pane.scroll_to(bar.oldest as f64 + place);
                }
            } else {
                pane.scroll(scroll_to(
                    bar,
                    scrollbar::top_at(bar.area, bar.rows, scale, top),
                ));
            }
        }
        platform.request_frame(window);
        true
    }

    /// Moves the view of `pane`, of `window`, a page up or down: by pixels,
    /// a glide.
    fn bar_page(&mut self, platform: &mut dyn Platform, window: WindowId, pane: PaneId, up: bool) {
        if self.bar_by_pixels(pane) {
            let Some(rows) = self
                .workspace
                .pane(pane)
                .and_then(lokyr_kernel::workspace::Pane::viewport)
                .map(|viewport| f64::from(viewport.rows))
            else {
                return;
            };
            self.glide(platform, window, pane, if up { rows } else { -rows });
        } else if let Some(shown) = self.workspace.pane(pane) {
            shown.scroll(if up { Scroll::PageUp } else { Scroll::PageDown });
        }
    }

    /// Starts the timer of the next page of the press held over a bar's
    /// track in `window`, at `at`.
    fn page_again_at(&mut self, platform: &mut dyn Platform, window: WindowId, at: Instant) {
        if let Some((timer, _)) = self.page_timer.take() {
            platform.cancel_timer(timer);
        }
        self.page_timer = Some((platform.start_timer(at), window));
    }

    /// Whether the press held over a bar's track in `window` pages again:
    /// while the pointer is over the bar, past the knob toward the page, of
    /// the view's place now, or where its glide takes it, and the view not
    /// at its end that way.
    fn pages_again(&self, platform: &dyn Platform, window: WindowId) -> bool {
        let Some(scale) = platform.window_scale(window) else {
            return false;
        };
        let Some(state) = self.windows.get(&window) else {
            return false;
        };
        let Some(paging) = state.bar_paging else {
            return false;
        };
        let (Some(bar), Some(pane)) = (
            state.bars.iter().find(|bar| bar.pane == paging.pane),
            self.workspace.pane(paging.pane),
        ) else {
            return false;
        };
        let (Some(viewport), Some((oldest, screen))) = (pane.viewport(), pane.row_ends()) else {
            return false;
        };
        let over = bar_at(&state.bars, &state.floating_rooms, paging.at, scale)
            .is_some_and(|under| under.pane == bar.pane);
        if viewport.alternate || !over {
            return false;
        }
        // The view's place as the terminal has it now, which the pages
        // before moved, whether a frame drew them yet or not.
        let (top, share) = pane
            .scrolled_place()
            .map_or((screen, 0.0), |(origin, share)| (origin.top, share));
        let mut rows = view_rows(
            (oldest, top, screen),
            (viewport.rows, share),
            pane.snapshot().folded(),
        );
        // Where a glide of the view takes it.
        if let Some(glide) = state
            .mouse
            .glide
            .as_ref()
            .filter(|glide| glide.pane == paging.pane)
        {
            // Far fewer rows than an `f64` holds exactly.
            let place = (glide.end() - oldest as f64).clamp(0.0, rows.last_top() as f64);
            rows.top = place.floor() as u64;
            rows.share = (place - place.floor()) as f32;
        }
        if !rows.scrolls() {
            return false;
        }
        let at_end = if paging.up {
            rows.top == 0 && rows.share == 0.0
        } else {
            rows.top >= rows.last_top()
        };
        let scale = scale as f32;
        let knob = scrollbar::knob(bar.area, rows, true, scale);
        let y = paging.at.y as f32 * scale;
        let beyond = if paging.up {
            y < knob.y as f32
        } else {
            y >= (knob.y + knob.height as i32) as f32
        };
        beyond && !at_end
    }

    /// The timer of the next page of a press held over a bar's track fired:
    /// a page toward the pointer, and the next one's timer, until the knob
    /// reaches it.
    pub(super) fn page_timer_fired(&mut self, platform: &mut dyn Platform) {
        let Some((_, window)) = self.page_timer.take() else {
            return;
        };
        if !self.pages_again(platform, window) {
            return;
        }
        let Some(paging) = self.windows.get(&window).and_then(|state| state.bar_paging) else {
            return;
        };
        self.bar_page(platform, window, paging.pane, paging.up);
        self.page_again_at(platform, window, Instant::now() + PAGE_EVERY);
        platform.request_frame(window);
    }

    /// The pointer moved to `position` over `window`, or left its areas of
    /// moves, of `None`: the bar under it shows, its knob wide over its
    /// track; the one that it left shows a while, then fades.
    pub(super) fn bar_hovered(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        position: Option<Point>,
    ) {
        let Some(scale) = platform.window_scale(window) else {
            return;
        };
        let Some(state) = self.windows.get_mut(&window) else {
            return;
        };
        // A floating pane's box hides the bars under it from the pointer,
        // its own but.
        let under = position.and_then(|position| {
            bar_at(&state.bars, &state.floating_rooms, position, scale).map(|bar| bar.pane)
        });
        if under == state.bar_hover {
            return;
        }
        if let Some(left) = state.bar_hover {
            state.bars_kept.entry(left).or_default().moved = Some(Instant::now());
        }
        state.bar_hover = under;
        platform.request_frame(window);
    }

    /// The pane whose bar lies under `position`, in points, over `window`,
    /// as its last frame laid the bars out, and no floating pane's box
    /// hides it.
    pub(super) fn bar_pane_at(
        &self,
        platform: &dyn Platform,
        window: WindowId,
        position: Point,
    ) -> Option<PaneId> {
        let scale = platform.window_scale(window)?;
        let state = self.windows.get(&window)?;
        bar_at(&state.bars, &state.floating_rooms, position, scale).map(|bar| bar.pane)
    }

    /// Starts the timer of the bars' fades of `due`, if it comes before the
    /// one that runs.
    pub(super) fn bar_timer_at(&mut self, platform: &mut dyn Platform, due: Option<Instant>) {
        let Some(due) = due else {
            return;
        };
        if self.bar_timer.is_some_and(|(_, at)| at <= due) {
            return;
        }
        self.bar_timer = Some((platform.start_timer(due), due));
    }

    /// The timer of the bars' fades fired: the windows whose bars fade now
    /// draw them.
    pub(super) fn bar_timer_fired(&mut self, platform: &mut dyn Platform) {
        self.bar_timer = None;
        let now = Instant::now();
        let due: Vec<WindowId> = self
            .windows
            .iter()
            .filter(|(_, state)| state.bar_due.is_some_and(|due| due <= now))
            .map(|(&window, _)| window)
            .collect();
        for window in due {
            platform.request_frame(window);
        }
        // A later one, of another window, takes a timer of its own.
        let next = self
            .windows
            .values()
            .filter_map(|state| state.bar_due)
            .filter(|&due| due > now)
            .min();
        self.bar_timer_at(platform, next);
    }
}
