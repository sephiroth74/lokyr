//! The mouse over a pane: where the pointer is in its cells, the buttons
//! that the program learned were held, the wheel's scroll, which adds up to
//! whole steps or glides the view by pixels, a trackpad's, which eases the
//! view by pixels, and the cells that a drag selects.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use lokyr_kernel::workspace::{Grid, PaneId};
use lokyr_platform_core::{MouseButton as Button, Point, ScrollDelta, ScrollPhase};
use lokyr_vt_core::input::MouseButton;
use lokyr_vt_core::terminal::Origin;

/// How long a wheel's step glides the view over its rows, scrolling by
/// pixels.
pub(crate) const GLIDE: Duration = Duration::from_millis(150);

/// How much quicker than the display's refresh a trackpad's ease paces its
/// frames, so that every refresh has one, as their times wander a little:
/// two of them then fall within a refresh about once a second, the later
/// shown.
const QUICKER: Duration = Duration::from_micros(250);

/// How long before its frame is due a frame of a trackpad's ease is still
/// that one, rather than another, as output's, between two.
const EARLY: Duration = Duration::from_millis(1);

/// Where the pointer is in a grid: its cell, and its pixel from the cells'
/// top left corner, of the rows as they are drawn, a share of a row up
/// while the view is scrolled by one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Pointer {
    pub(crate) col: u16,
    /// The view's row under the pointer: the row past the view's last, at
    /// the grid's bottom, while the view is scrolled a share of a row.
    pub(crate) row: u16,
    pub(crate) x: u32,
    pub(crate) y: u32,
    /// The row of the grid's band under the pointer, from the band's top,
    /// where what stays as the rows move a share of a row shows, as the
    /// prompt rows pinned at the view's top: `row`, at no share.
    pub(crate) band_row: u16,
}

/// The pointer at `position`, in points from the content's top left corner,
/// over `grid`, in a window of `scale`, whose cells start `padding` pixels
/// from its left and top edges, its rows drawn `up` pixels up, as a share
/// of a row of the view has them: a pointer over the padding, or past the
/// cells, takes the nearest cell's edge, of the rows that the grid's band
/// shows.
pub(crate) fn pointer(
    position: Point,
    scale: f64,
    padding: (u32, u32),
    grid: Grid,
    up: u32,
) -> Pointer {
    let within = |points: f64, padding: u32, cell: u16, cells: u16| {
        let cell = u32::from(cell.max(1));
        let last = (cell * u32::from(cells.max(1))).saturating_sub(1);
        // A cast from a float saturates, and takes NaN to 0.
        let pixel =
            ((points * scale).floor() as i64 - i64::from(padding)).clamp(0, i64::from(last));
        // Within the grid's pixels, which a `u32` holds.
        let pixel = pixel as u32;
        // Within the grid's cells, which a `u16` holds.
        (pixel, (pixel / cell) as u16)
    };
    let (x, col) = within(position.x, padding.0, grid.cell_width, grid.columns);
    let (band, band_row) = within(position.y, padding.1, grid.cell_height, grid.rows);
    // Up by a row at most, as a share rounds to its pixels: the row past
    // the view's last at most.
    let y = band + up.min(u32::from(grid.cell_height));
    // Within the grid's rows and the one below, which a `u16` holds.
    let row = (y / u32::from(grid.cell_height.max(1))) as u16;
    Pointer {
        col,
        row,
        x,
        y,
        band_row,
    }
}

/// `pointer`, over a view `offset` rows above the screen's top, of cells
/// `cell_height` pixels high, at its place on the screen, whose rows the
/// program counts: `None` above the screen, over the scrollback.
pub(crate) fn on_screen(pointer: Pointer, offset: usize, cell_height: u16) -> Option<Pointer> {
    let row = usize::from(pointer.row).checked_sub(offset)?;
    let above = u32::try_from(offset)
        .ok()?
        .checked_mul(u32::from(cell_height))?;
    Some(Pointer {
        // Below the pointer's row, which a `u16` holds.
        row: row as u16,
        y: pointer.y.checked_sub(above)?,
        ..pointer
    })
}

/// `pointer` moved to the row `row`, of cells `cell_height` pixels high, its
/// column and its place in its cell kept: `None` above the first row.
pub(crate) fn onto_row(pointer: Pointer, row: u16, cell_height: u16) -> Option<Pointer> {
    let rows = i64::from(row) - i64::from(pointer.row);
    let y = i64::from(pointer.y) + rows * i64::from(cell_height);
    Some(Pointer {
        row,
        y: u32::try_from(y).ok()?,
        ..pointer
    })
}

/// `pointer` at the screen's top row, where an event that must reach the
/// program goes from above the screen.
pub(crate) fn at_top(pointer: Pointer) -> Pointer {
    Pointer {
        row: 0,
        y: 0,
        ..pointer
    }
}

/// Where a selection by the mouse starts, or where the pointer is as it
/// drags: its row's number, which output and the view's scrolling leave
/// it; the cell under the pointer; and the boundary between cells nearest
/// to it, from 0, before the row's first cell, to the grid's columns, after
/// its last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Spot {
    pub(crate) row: i64,
    pub(crate) col: u16,
    pub(crate) boundary: u16,
}

/// The spot of `pointer`, over the row numbered `row`, in cells
/// `cell_width` pixels wide, of a grid of `columns`.
pub(crate) fn spot(pointer: Pointer, row: i64, cell_width: u16, columns: u16) -> Spot {
    let width = u32::from(cell_width.max(1));
    // Within the grid's columns, which a `u16` holds.
    let boundary = ((pointer.x + width / 2) / width).min(u32::from(columns)) as u16;
    Spot {
        row,
        col: pointer.col,
        boundary,
    }
}

/// The cells, by column and row's number, that a drag from
/// `anchor` to `to` selects, the first and the last in reading order: those
/// between the two spots' boundaries, as text's selection takes them; `None`
/// when no cell is between them, as after a click.
pub(crate) fn dragged_cells(
    anchor: Spot,
    to: Spot,
    columns: u16,
) -> Option<((u16, i64), (u16, i64))> {
    let (first, last) = if (anchor.row, anchor.boundary) <= (to.row, to.boundary) {
        (anchor, to)
    } else {
        (to, anchor)
    };
    // A boundary after a row's last cell starts at the next row's first;
    // one before a row's first ends at the row before's last.
    let from = if first.boundary >= columns {
        (0, first.row + 1)
    } else {
        (first.boundary, first.row)
    };
    let to = if last.boundary == 0 {
        (columns.saturating_sub(1), last.row - 1)
    } else {
        (last.boundary - 1, last.row)
    };
    ((from.1, from.0) <= (to.1, to.0)).then_some((from, to))
}

/// The corners, top left and bottom right, of the rectangle that a drag from
/// `anchor` to `to` selects: the columns between the two spots' boundaries,
/// on the rows from one's to the other's; `None` when no column is between
/// them.
pub(crate) fn rectangle_cells(anchor: Spot, to: Spot) -> Option<((u16, i64), (u16, i64))> {
    let (left, right) = (
        anchor.boundary.min(to.boundary),
        anchor.boundary.max(to.boundary),
    );
    let (top, bottom) = (anchor.row.min(to.row), anchor.row.max(to.row));
    (left < right).then_some(((left, top), (right - 1, bottom)))
}

/// How many rows past the grid's top, negative, or its bottom, positive,
/// the pointer at `y` points is, in a window of `scale`, whose cells start
/// `padding` pixels from its top edge, of `grid`: 0 within the grid, and a
/// row as soon as it leaves it.
pub(crate) fn beyond(y: f64, scale: f64, padding: u32, grid: Grid) -> i64 {
    let height = f64::from(grid.cell_height.max(1));
    let pixel = y * scale - f64::from(padding);
    let bottom = height * f64::from(grid.rows);
    // A cast from a float saturates, and takes NaN to 0.
    if pixel < 0.0 {
        -((-pixel / height).floor() as i64) - 1
    } else if pixel >= bottom {
        ((pixel - bottom) / height).floor() as i64 + 1
    } else {
        0
    }
}

/// The terminal's button for the platform's `button`, numbered as X11
/// numbers them; `None` for a button past the eleventh.
pub(crate) fn button(button: Button) -> Option<MouseButton> {
    Some(match button {
        Button::Left => MouseButton::Left,
        Button::Middle => MouseButton::Middle,
        Button::Right => MouseButton::Right,
        Button::Back => MouseButton::Back,
        Button::Forward => MouseButton::Forward,
        // The platform's numbers from 0, the first five being named.
        Button::Other(5) => MouseButton::Button10,
        Button::Other(6) => MouseButton::Button11,
        Button::Other(_) => return None,
    })
}

/// X11's number of `button`.
fn number(button: MouseButton) -> u8 {
    match button {
        MouseButton::Left => 1,
        MouseButton::Middle => 2,
        MouseButton::Right => 3,
        MouseButton::Back => 8,
        MouseButton::Forward => 9,
        MouseButton::Button10 => 10,
        MouseButton::Button11 => 11,
    }
}

/// Where a view is while it is above the screen, as only a scroll moves it
/// there: its rows' origin and its share of a row; none at the screen,
/// where output moves it.
pub(crate) type Place = Option<(Origin, f32)>;

/// A wheel's steps gliding a pane's view over their rows, by pixels: from
/// the time of its last step, it eases out over [`GLIDE`], the view moving
/// fast at first and slower as it comes to its rows. It puts the view at
/// each step's place from where it started, by the rows' numbers, so that
/// no step's rounding adds up, and its last puts it where it goes.
///
/// The screen's rows move as output comes, while those above it keep their
/// numbers: a glide that starts at the screen starts again from its top as
/// output moves it, and one down that reaches it ends there, the view then
/// following the output.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Glide {
    /// The pane whose view glides.
    pub(crate) pane: PaneId,
    /// When its last step came.
    start: Instant,
    /// The view's place then: its first row's number and the share of a
    /// row past it.
    from: f64,
    /// The rows that it moves the view from `from`, up where positive.
    rows: f64,
    /// Those of them that it moved.
    moved: f64,
    /// Where it left the view, which a move of the view of another kind,
    /// as a key's, changes, and which then ends it.
    pub(crate) left: Place,
    /// The number of the screen's first row as the glide last saw it.
    screen: f64,
    /// Whether it goes down to the screen, its end the screen's top however
    /// far output moves it.
    to_screen: bool,
}

impl Glide {
    /// A glide of `pane`'s view by `rows`, up where positive, of a step at
    /// `now`, the view at `place`, from its place `from`, of its first
    /// row's number and the share past it, the screen's first row being
    /// `screen`.
    pub(crate) fn new(
        pane: PaneId,
        rows: f64,
        now: Instant,
        (place, from): (Place, f64),
        screen: f64,
    ) -> Glide {
        Glide {
            pane,
            start: now,
            from,
            rows,
            moved: 0.0,
            left: place,
            screen,
            to_screen: rows < 0.0 && from - rows >= screen,
        }
    }

    /// Adds `rows`, of another step at `now`, the view at `place` and its
    /// place `from`, the screen's first row being `screen`: the glide eases
    /// out again from where it is, over the rows that it has left and
    /// these, or from `from` over these alone where the view moved another
    /// way since its last step. At the screen, where it is is the screen's
    /// top, as output moves it.
    pub(crate) fn add(
        &mut self,
        rows: f64,
        now: Instant,
        (place, from): (Place, f64),
        screen: f64,
    ) {
        *self = if place == self.left {
            let there = if place.is_none() {
                from
            } else {
                self.from - self.moved
            };
            Glide::new(self.pane, self.left() + rows, now, (place, there), screen)
        } else {
            Glide::new(self.pane, rows, now, (place, from), screen)
        };
    }

    /// Whether it moves the view down.
    pub(crate) fn down(&self) -> bool {
        self.rows < 0.0
    }

    /// Follows the screen's first row to `screen`, as output moved it: a
    /// glide that left the view at the screen starts from its new top, and
    /// one that goes down to the screen ends at it.
    pub(crate) fn follow(&mut self, screen: f64) {
        if self.left.is_none() {
            self.from += screen - self.screen;
        }
        self.screen = screen;
        if self.to_screen && self.end() < screen {
            self.rows = self.from - screen;
        }
    }

    /// The rows that it has yet to move the view.
    pub(crate) fn left(&self) -> f64 {
        self.rows - self.moved
    }

    /// The place where it takes the view, its first row's number and the
    /// share of a row past it.
    pub(crate) fn end(&self) -> f64 {
        self.from - self.rows
    }

    /// The view's place at `now`, of its first row's number and the share
    /// past it, and whether the glide goes on after: the last step's is
    /// where it goes.
    pub(crate) fn step(&mut self, now: Instant) -> (f64, bool) {
        let elapsed = now.saturating_duration_since(self.start);
        let time = (elapsed.as_secs_f64() / GLIDE.as_secs_f64()).min(1.0);
        // An ease-out of the cube: fast at first, still at its end.
        self.moved = if time >= 1.0 {
            self.rows
        } else {
            self.rows * (1.0 - (1.0 - time).powi(3))
        };
        (self.from - self.moved, time < 1.0)
    }
}

/// A trackpad's scroll easing a pane's view toward where its events take
/// it, by pixels: each event adds its rows to those left, and each frame
/// moves the view a share of them, half of them in a refresh of the
/// display, of the time since its last move, the rest at once once it is
/// less than half a pixel. The view so moves at every refresh while rows
/// are left, however the events fall between the refreshes, which macOS
/// sends about once a refresh but some 11 to 25 ms apart, with steps that
/// change little from one frame to the next, and stops where the events
/// took it, never past. It paces its frames itself, a little quicker than
/// the refreshes, as the display link follows the input while it comes,
/// its ticks uneven. Each step puts the view at a place, of where the
/// events take it less the rows left, rather than moving it by the step:
/// a view that a step leaves within a float's rounding of a whole row
/// takes that row, which steps that move it would add up.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ease {
    /// The pane whose view eases.
    pub(crate) pane: PaneId,
    /// The rows that the events gave and the view has yet to move, up
    /// where positive.
    left: f64,
    /// When the view last moved toward them.
    at: Instant,
    /// When its frame is due.
    due: Instant,
    /// Where the events take the view, its first row's number and the share
    /// past it, of where the view was at the first step; none before it.
    to: Option<f64>,
    /// Where the view was left by the last step, which another scroll, a
    /// key's or output's back to the screen, moves it from.
    pub(crate) last: Place,
}

impl Ease {
    /// An ease of `pane`'s view by `rows`, up where positive, of an event at
    /// `now`, on a display of `refresh`: its first frame moves the view as
    /// a refresh after a move would, half of the rows, rather than waiting
    /// for the next.
    pub(crate) fn new(pane: PaneId, rows: f64, now: Instant, refresh: Duration) -> Ease {
        Ease {
            pane,
            left: rows,
            at: now.checked_sub(refresh).unwrap_or(now),
            due: now,
            to: None,
            last: None,
        }
    }

    /// Adds `rows`, of another event, to those left, and moves where the
    /// events take the view by them.
    pub(crate) fn add(&mut self, rows: f64) {
        self.left += rows;
        if let Some(to) = &mut self.to {
            *to -= rows;
        }
    }

    /// Where the events take the view, once its first step read where it
    /// was: none before.
    pub(crate) fn to(&self) -> Option<f64> {
        self.to
    }

    /// Whether the view moved another way since the last step, from
    /// `place`, where it is now: never before the first step.
    pub(crate) fn moved_away(&self, place: Place) -> bool {
        self.to.is_some() && place != self.last
    }

    /// The place where the view goes at a step from `from`, where the view
    /// is, the rows left moved by the step before: where the events take
    /// it less the rows still left, of `from` at the first step.
    pub(crate) fn place(&mut self, from: f64, moved: f64) -> f64 {
        let to = *self.to.get_or_insert(from - (self.left + moved));
        to + self.left
    }

    /// The rows that the view has yet to move.
    pub(crate) fn left(&self) -> f64 {
        self.left
    }

    /// When the frame after one at `now` is due, on a display of `refresh`:
    /// a refresh, less [`QUICKER`], past the one due before, of a steady
    /// pace, or that from `now` where it is past; a frame of another's, as
    /// output's, before the one due leaves it as it is.
    pub(crate) fn next(&mut self, now: Instant, refresh: Duration) -> Instant {
        if now + EARLY < self.due {
            return self.due;
        }
        let period = refresh.saturating_sub(QUICKER);
        let next = self.due + period;
        self.due = if next <= now { now + period } else { next };
        self.due
    }

    /// The rows that the view moves at `now`, on a display of `refresh`: a
    /// share of those left, half of them a refresh since its last move, or
    /// all of them where fewer than `least` would be left.
    pub(crate) fn step(&mut self, now: Instant, refresh: Duration, least: f64) -> f64 {
        let elapsed = now.saturating_duration_since(self.at).as_secs_f64();
        self.at = now;
        let half = refresh.as_secs_f64();
        let kept = if half > 0.0 {
            0.5_f64.powf(elapsed / half)
        } else {
            0.0
        };
        let rows = if (self.left * kept).abs() < least {
            self.left
        } else {
            self.left * (1.0 - kept)
        };
        self.left -= rows;
        rows
    }
}

/// The points that a trackpad's gesture moves along one axis, added up,
/// that tell its axis: a third of a row of the usual font, past the point
/// or two of any way of a gesture's first moves.
const AXIS_TOLD_POINTS: f64 = 6.0;

/// [`AXIS_TOLD_POINTS`] of a gesture that tells its moves in lines.
const AXIS_TOLD_LINES: f64 = 0.5;

/// The axis of a trackpad's gesture, which its scrolls keep to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    /// Left and right.
    Across,
    /// Up and down.
    Up,
}

/// What a trackpad's gesture scrolls, which its first scroll found under
/// the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scrolled {
    /// A slot's view, of its id.
    View(u32),
    /// A pane.
    Pane(PaneId),
}

/// A window's mouse: the buttons pressed that a pane's program learned of,
/// and that pane, which takes the moves and the releases until the last
/// goes up; where each pane's program last learned the pointer was; the
/// axis of the trackpad's gesture and what it scrolls; the scroll that
/// adds up to the wheel's next steps; and the wheel's glide and the
/// trackpad's ease of a view, scrolling by pixels.
#[derive(Debug, Default)]
pub(crate) struct Mouse {
    held: Vec<MouseButton>,
    holder: Option<PaneId>,
    last: BTreeMap<PaneId, Pointer>,
    /// The axis of the trackpad's gesture under way, and of its momentum,
    /// once its moves tell it.
    axis: Option<Axis>,
    /// The moves of the gesture under way, across and up, added up while
    /// they tell no axis yet.
    told: (f64, f64),
    /// Whether the last gesture's fingers lifted, of no momentum's start
    /// after them yet, which goes on along its axis.
    lifted: bool,
    /// What the trackpad's gesture under way scrolls, and its momentum,
    /// once its first scroll went somewhere.
    scrolled: Option<Scrolled>,
    /// The scroll that makes no whole step yet, across and up, in rows.
    rest: (f64, f64),
    /// The wheel's glide of a pane's view under way.
    pub(crate) glide: Option<Glide>,
    /// The trackpad's ease of a pane's view under way.
    pub(crate) ease: Option<Ease>,
}

impl Mouse {
    /// Notes that `button` went down, which `pane`'s program learned of:
    /// the pane of the first button holds the others.
    pub(crate) fn press(&mut self, pane: PaneId, button: MouseButton) {
        if self.held.is_empty() {
            self.holder = Some(pane);
        }
        if !self.held.contains(&button) {
            self.held.push(button);
        }
    }

    /// Notes that `button` went up, and returns whether it was down: a
    /// release whose press the program did not learn of goes nowhere.
    pub(crate) fn release(&mut self, button: MouseButton) -> bool {
        let held = self.held.contains(&button);
        self.held.retain(|&other| other != button);
        if self.held.is_empty() {
            self.holder = None;
        }
        held
    }

    /// Lets go the buttons held, whose releases the window will hear no
    /// more, as it loses the focus mid-press: the pane that held them, the
    /// buttons, and where its program last learned the pointer was, if it
    /// did; none while no button is held.
    pub(crate) fn let_go(&mut self) -> Option<(PaneId, Vec<MouseButton>, Option<Pointer>)> {
        let pane = self.holder.take()?;
        let buttons = std::mem::take(&mut self.held);
        Some((pane, buttons, self.last.get(&pane).copied()))
    }

    /// The pane whose program learned of the buttons held, while one is.
    pub(crate) fn holder(&self) -> Option<PaneId> {
        self.holder
    }

    /// Forgets `pane`, which closed, and its buttons, which no program
    /// holds any more.
    pub(crate) fn forget(&mut self, pane: PaneId) {
        self.last.remove(&pane);
        if self.glide.is_some_and(|glide| glide.pane == pane) {
            self.glide = None;
        }
        if self.ease.is_some_and(|ease| ease.pane == pane) {
            self.ease = None;
        }
        if self.scrolled == Some(Scrolled::Pane(pane)) {
            self.scrolled = None;
        }
        if self.holder == Some(pane) {
            self.holder = None;
            self.held.clear();
        }
    }

    /// The lowest-numbered of the buttons down, which a motion reports.
    pub(crate) fn held(&self) -> Option<MouseButton> {
        self.held
            .iter()
            .copied()
            .min_by_key(|&button| number(button))
    }

    /// Notes that `pane`'s program learns the pointer is at `pointer`, and
    /// returns whether that is news to it: another cell than the one that
    /// it learned last, or with `pixels`, as reports in pixels have it,
    /// another pixel.
    pub(crate) fn moved(&mut self, pane: PaneId, pointer: Pointer, pixels: bool) -> bool {
        match self.last.insert(pane, pointer) {
            Some(last) if pixels => last != pointer,
            Some(last) => (last.col, last.row) != (pointer.col, pointer.row),
            None => true,
        }
    }

    /// `delta`, a scroll in `phase`, along its gesture's axis alone: the
    /// axis that a trackpad's gesture moves along the most once its moves
    /// add up to [`AXIS_TOLD_POINTS`] along one, up and down where both
    /// are alike, the moves before it as they come, as a gesture's first
    /// moves are a point or two of any way. The momentum that the gesture
    /// lifts into keeps its axis, so that fingers that drift scroll no
    /// program's view the other way; a momentum that starts of no gesture
    /// lifted before it, as a device of momentum alone sends, tells its
    /// own. A wheel's step, of no phase, scrolls as it comes. A gesture
    /// that starts forgets what the last scrolled.
    pub(crate) fn along_axis(
        &mut self,
        delta: ScrollDelta,
        phase: Option<ScrollPhase>,
        momentum: bool,
    ) -> ScrollDelta {
        let Some(phase) = phase else {
            return delta;
        };
        // The fingers touch down: a new gesture, whose moves tell its axis.
        // The momentum's start goes on along the gesture that lifted.
        let starts = if momentum {
            phase == ScrollPhase::Started && !std::mem::take(&mut self.lifted)
        } else {
            self.lifted = phase == ScrollPhase::Ended;
            phase == ScrollPhase::Started
        };
        if starts {
            self.axis = None;
            self.told = (0.0, 0.0);
            self.scrolled = None;
        }
        let (told, x, y) = match delta {
            ScrollDelta::Lines { x, y } => (AXIS_TOLD_LINES, x, y),
            ScrollDelta::Points { x, y } => (AXIS_TOLD_POINTS, x, y),
        };
        if self.axis.is_none() {
            self.told.0 += x;
            self.told.1 += y;
            let (across, up) = (self.told.0.abs(), self.told.1.abs());
            if across.max(up) >= told {
                self.axis = Some(if across > up { Axis::Across } else { Axis::Up });
            }
        }
        let (x, y) = match self.axis {
            Some(Axis::Across) => (x, 0.0),
            Some(Axis::Up) => (0.0, y),
            None => (x, y),
        };
        match delta {
            ScrollDelta::Lines { .. } => ScrollDelta::Lines { x, y },
            ScrollDelta::Points { .. } => ScrollDelta::Points { x, y },
        }
    }

    /// What the scroll of `phase`, past [`Mouse::along_axis`], goes to:
    /// what the trackpad's gesture under way scrolled first, which its
    /// later scrolls and its momentum keep to wherever the pointer goes, as
    /// macOS keeps a gesture to the view where it began; none of a wheel's
    /// step or a gesture's first scroll, which go to what is under the
    /// pointer.
    pub(crate) fn scrolling(&self, phase: Option<ScrollPhase>) -> Option<Scrolled> {
        phase.and(self.scrolled)
    }

    /// Notes that the scroll of `phase`, of the momentum or not, went to
    /// `to`, which the gesture's later scrolls go to, until its momentum
    /// ends; a wheel's step changes nothing.
    pub(crate) fn scrolled_to(
        &mut self,
        phase: Option<ScrollPhase>,
        momentum: bool,
        to: Option<Scrolled>,
    ) {
        let Some(phase) = phase else {
            return;
        };
        self.scrolled = if momentum && phase == ScrollPhase::Ended {
            None
        } else {
            to
        };
    }

    /// The whole steps, across and up, that `delta` makes with the scroll
    /// that made none yet, in rows of `row_points` points, as [`rows`]
    /// finds them. A gesture that starts, and a scroll the other way, start
    /// the sum again. A step across goes toward the content's left edge,
    /// and a step up toward its top, when positive.
    pub(crate) fn scroll(
        &mut self,
        delta: ScrollDelta,
        phase: Option<ScrollPhase>,
        row_points: f64,
        sideways: bool,
    ) -> (i32, i32) {
        let (across, up) = rows(delta, row_points, sideways);
        if phase == Some(ScrollPhase::Started) {
            self.rest = (0.0, 0.0);
        }
        let step = |rest: &mut f64, amount: f64| {
            // A scroll the other way drops what the last one left.
            *rest = if *rest * amount < 0.0 {
                amount
            } else {
                *rest + amount
            };
            let steps = rest.trunc();
            *rest -= steps;
            // Far fewer steps than an `i32` holds, from one event.
            steps as i32
        };
        let across = step(&mut self.rest.0, across);
        let up = step(&mut self.rest.1, up);
        (across, up)
    }

    /// Lets the scroll up and down that made no whole step yet go, as the
    /// view takes it by pixels.
    pub(crate) fn settle_up(&mut self) {
        self.rest.1 = 0.0;
    }
}

/// The rows, across and up, that `delta` scrolls, of rows of `row_points`
/// points: a wheel's lines, or a trackpad's points. With `sideways`, a
/// scroll across alone, as Shift makes a mouse's wheel, goes up and down.
/// Across goes toward the content's left edge, and up toward its top, when
/// positive.
pub(crate) fn rows(delta: ScrollDelta, row_points: f64, sideways: bool) -> (f64, f64) {
    let (across, up) = match delta {
        ScrollDelta::Lines { x, y } => (x, y),
        ScrollDelta::Points { x, y } => (x / row_points, y / row_points),
    };
    if sideways && up == 0.0 {
        (0.0, across)
    } else {
        (across, up)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Grid {
        Grid {
            columns: 80,
            rows: 24,
            cell_width: 16,
            cell_height: 32,
        }
    }

    #[test]
    fn the_pointer_takes_its_cell_and_pixel_within_the_grid() {
        let at = |x, y| pointer(Point { x, y }, 2.0, (8, 8), grid(), 0);
        // 8 pixels of padding, at a scale of 2: the first cell from 4 points.
        assert_eq!(
            at(4.0, 4.0),
            Pointer {
                col: 0,
                row: 0,
                x: 0,
                y: 0,
                band_row: 0,
            }
        );
        assert_eq!(
            at(12.5, 21.0),
            Pointer {
                col: 1,
                row: 1,
                x: 17,
                y: 34,
                band_row: 1,
            }
        );
        // Over the padding, and past the last cell.
        assert_eq!(
            at(0.0, 0.0),
            Pointer {
                col: 0,
                row: 0,
                x: 0,
                y: 0,
                band_row: 0,
            }
        );
        let far = at(5000.0, 5000.0);
        assert_eq!(
            (far.col, far.row, far.x, far.y),
            (79, 23, 80 * 16 - 1, 24 * 32 - 1)
        );
    }

    #[test]
    fn over_rows_a_share_up_the_pointer_takes_the_drawn_row() {
        // Rows of 32 pixels drawn 12 up, as a view scrolled a share of a
        // row has them; 8 pixels of padding, at a scale of 2.
        let at = |y| pointer(Point { x: 4.0, y }, 2.0, (8, 8), grid(), 12);
        // The band's top shows the first row's lower part.
        let top = at(4.0);
        assert_eq!((top.row, top.y, top.band_row), (0, 12, 0));
        // 20 pixels down the band, the second row, the band's first still,
        // where what stays shows.
        let second = at(14.0);
        assert_eq!((second.row, second.y, second.band_row), (1, 32, 0));
        // At the band's bottom, the row past the view's last, and past it
        // or over the padding, the nearest of the drawn rows.
        let bottom = (8.0 + 24.0 * 32.0 - 1.0) / 2.0;
        let below = at(bottom);
        assert_eq!((below.row, below.y, below.band_row), (24, 24 * 32 + 11, 23));
        assert_eq!(at(5000.0), below);
        assert_eq!(at(0.0), top);
        // Up a whole row, as a share near a row rounds, the row below at
        // most.
        let whole = pointer(Point { x: 4.0, y: 5000.0 }, 2.0, (8, 8), grid(), 99);
        assert_eq!((whole.row, whole.y), (24, 25 * 32 - 1));
    }

    fn at(row: i64, col: u16, boundary: u16) -> Spot {
        Spot { row, col, boundary }
    }

    #[test]
    fn a_spot_takes_the_nearest_boundary_and_its_row_s_number() {
        let pointer = |col: u16, x: u32, row: u16| Pointer {
            col,
            row,
            x,
            y: 0,
            band_row: row,
        };
        // Cells of 16 pixels: the boundary after the first cell from 8.
        assert_eq!(spot(pointer(0, 7, 3), 3, 16, 80), at(3, 0, 0));
        assert_eq!(spot(pointer(0, 8, 3), 3, 16, 80), at(3, 0, 1));
        assert_eq!(spot(pointer(79, 80 * 16 - 1, 0), 0, 16, 80), at(0, 79, 80));
        // The row's number that it is given, whatever the view's row.
        assert_eq!(spot(pointer(5, 80, 1), 41, 16, 80).row, 41);
    }

    #[test]
    fn a_drag_selects_the_cells_between_its_boundaries() {
        // Within a row, either way; nothing between the same boundaries.
        assert_eq!(
            dragged_cells(at(0, 2, 2), at(0, 5, 5), 10),
            Some(((2, 0), (4, 0)))
        );
        assert_eq!(
            dragged_cells(at(0, 5, 5), at(0, 2, 2), 10),
            Some(((2, 0), (4, 0)))
        );
        assert_eq!(dragged_cells(at(0, 3, 3), at(0, 3, 3), 10), None);
        // Across rows, in reading order.
        assert_eq!(
            dragged_cells(at(2, 7, 7), at(0, 3, 3), 10),
            Some(((3, 0), (6, 2)))
        );
        // From after a row's last cell, and to before a row's first.
        assert_eq!(
            dragged_cells(at(0, 9, 10), at(2, 0, 0), 10),
            Some(((0, 1), (9, 1)))
        );
        assert_eq!(dragged_cells(at(0, 9, 10), at(1, 0, 0), 10), None);
        // From the scrollback, above the screen.
        assert_eq!(
            dragged_cells(at(-3, 0, 0), at(1, 4, 4), 10),
            Some(((0, -3), (3, 1)))
        );
    }

    #[test]
    fn a_rectangle_takes_the_columns_between_its_boundaries() {
        assert_eq!(
            rectangle_cells(at(4, 6, 6), at(1, 2, 2)),
            Some(((2, 1), (5, 4)))
        );
        assert_eq!(rectangle_cells(at(1, 2, 2), at(4, 2, 2)), None);
    }

    #[test]
    fn beyond_the_grid_the_pointer_counts_rows() {
        let grid = grid();
        // 8 pixels of padding at a scale of 2, rows of 32 pixels, 24 rows.
        assert_eq!(beyond(4.0, 2.0, 8, grid), 0);
        assert_eq!(beyond(3.9, 2.0, 8, grid), -1);
        assert_eq!(beyond(-30.0, 2.0, 8, grid), -3);
        let bottom = (8.0 + 24.0 * 32.0) / 2.0;
        assert_eq!(beyond(bottom - 0.1, 2.0, 8, grid), 0);
        assert_eq!(beyond(bottom, 2.0, 8, grid), 1);
        assert_eq!(beyond(bottom + 40.0, 2.0, 8, grid), 3);
    }

    #[test]
    fn a_pointer_in_a_scrolled_view_takes_the_screen_s_row() {
        let at = |row, y| Pointer {
            col: 3,
            row,
            x: 50,
            y,
            band_row: 0,
        };
        // Two rows of 32 pixels above the screen: the view's fifth row is
        // the screen's third.
        assert_eq!(on_screen(at(4, 4 * 32 + 5), 2, 32), Some(at(2, 2 * 32 + 5)));
        assert_eq!(on_screen(at(2, 2 * 32), 2, 32), Some(at(0, 0)));
        // Above the screen, nowhere, but at its top for what must reach it.
        assert_eq!(on_screen(at(1, 32 + 31), 2, 32), None);
        assert_eq!(at_top(at(1, 63)), at(0, 0));
        // A view on the screen leaves it as it is.
        assert_eq!(on_screen(at(1, 40), 0, 32), Some(at(1, 40)));
        assert_eq!(on_screen(at(1, 40), usize::MAX, 32), None);
        // Moved to another row, as a view of folds shows the screen's rows.
        assert_eq!(onto_row(at(2, 2 * 32 + 5), 6, 32), Some(at(6, 6 * 32 + 5)));
        assert_eq!(onto_row(at(6, 6 * 32 + 5), 2, 32), Some(at(2, 2 * 32 + 5)));
    }

    #[test]
    fn buttons_take_x11_s_numbers_and_the_lowest_held_reports() {
        assert_eq!(button(Button::Other(5)), Some(MouseButton::Button10));
        assert_eq!(button(Button::Other(7)), None);
        let mut mouse = Mouse::default();
        let (first, second) = (PaneId::of(1), PaneId::of(2));
        assert!(!mouse.release(MouseButton::Left), "never pressed");
        mouse.press(first, MouseButton::Right);
        mouse.press(second, MouseButton::Left);
        assert_eq!(mouse.held(), Some(MouseButton::Left));
        // The pane of the first press holds them all, until the last goes
        // up.
        assert_eq!(mouse.holder(), Some(first));
        assert!(mouse.release(MouseButton::Left));
        assert_eq!(mouse.held(), Some(MouseButton::Right));
        assert_eq!(mouse.holder(), Some(first));
        assert!(mouse.release(MouseButton::Right));
        assert_eq!(mouse.holder(), None);
        // A pane that closes takes its buttons with it.
        mouse.press(second, MouseButton::Left);
        mouse.forget(second);
        assert_eq!((mouse.holder(), mouse.held()), (None, None));
        // Let go of all of a sudden, as the window loses the focus: the
        // holder, its buttons, and where its program last learned the
        // pointer was; then nothing more to let go, nor to release.
        assert_eq!(mouse.let_go(), None);
        mouse.press(first, MouseButton::Right);
        mouse.press(second, MouseButton::Left);
        assert_eq!(
            mouse.let_go(),
            Some((first, vec![MouseButton::Right, MouseButton::Left], None))
        );
        assert_eq!(
            (mouse.holder(), mouse.held(), mouse.let_go()),
            (None, None, None)
        );
        assert!(!mouse.release(MouseButton::Left));
    }

    #[test]
    fn a_move_is_news_in_another_cell_or_pixel() {
        let mut mouse = Mouse::default();
        let at = |col, x| Pointer {
            col,
            row: 0,
            x,
            y: 0,
            band_row: 0,
        };
        let (first, second) = (PaneId::of(1), PaneId::of(2));
        assert!(mouse.moved(first, at(0, 1), false));
        assert!(!mouse.moved(first, at(0, 5), false), "the same cell");
        assert!(mouse.moved(first, at(0, 6), true), "another pixel");
        assert!(mouse.moved(first, at(1, 17), false));
        // Each pane's program learns of its own cell.
        assert!(mouse.moved(second, at(1, 17), false), "news to the second");
        assert!(!mouse.moved(first, at(1, 18), false), "the first's cell");
    }

    #[test]
    fn a_scroll_adds_up_to_whole_steps() {
        let mut mouse = Mouse::default();
        let points = |y| ScrollDelta::Points { x: 0.0, y };
        // Rows of 16 points: 40 points make two steps, and 8 more a third.
        assert_eq!(
            mouse.scroll(points(40.0), Some(ScrollPhase::Started), 16.0, false),
            (0, 2)
        );
        assert_eq!(
            mouse.scroll(points(8.0), Some(ScrollPhase::Moved), 16.0, false),
            (0, 1)
        );
        // The other way drops the rest.
        assert_eq!(mouse.scroll(points(-8.0), None, 16.0, false), (0, 0));
        assert_eq!(mouse.scroll(points(-8.0), None, 16.0, false), (0, -1));
        // A new gesture starts from nothing.
        mouse.scroll(points(10.0), None, 16.0, false);
        assert_eq!(
            mouse.scroll(points(10.0), Some(ScrollPhase::Started), 16.0, false),
            (0, 0)
        );
        // A wheel's lines, and Shift's sideways wheel.
        let lines = ScrollDelta::Lines { x: 0.0, y: -3.0 };
        assert_eq!(mouse.scroll(lines, None, 16.0, false), (0, -3));
        let sideways = ScrollDelta::Lines { x: 2.0, y: 0.0 };
        assert_eq!(mouse.scroll(sideways, None, 16.0, true), (0, 2));
        assert_eq!(mouse.scroll(sideways, None, 16.0, false), (2, 0));
        // The rows of a scroll, which the view takes by pixels.
        assert_eq!(rows(points(-24.0), 16.0, false), (0.0, -1.5));
        assert_eq!(rows(sideways, 16.0, true), (0.0, 2.0));
        mouse.scroll(points(8.0), None, 16.0, false);
        mouse.settle_up();
        assert_eq!(mouse.scroll(points(8.0), None, 16.0, false), (0, 0));
    }

    #[test]
    fn a_trackpad_s_gesture_keeps_to_the_axis_of_its_first_move() {
        use ScrollPhase::{Ended, Moved, Started};
        let mut mouse = Mouse::default();
        let points = |x, y| ScrollDelta::Points { x, y };
        let mut along = |x, y, phase, momentum| mouse.along_axis(points(x, y), phase, momentum);
        // The fingers touch down of no move yet, then move up the most: the
        // drift across goes.
        assert_eq!(along(0.0, 0.0, Some(Started), false), points(0.0, 0.0));
        assert_eq!(along(3.0, 12.0, Some(Moved), false), points(0.0, 12.0));
        assert_eq!(along(9.0, 4.0, Some(Moved), false), points(0.0, 4.0));
        assert_eq!(along(2.0, 0.0, Some(Ended), false), points(0.0, 0.0));
        // The momentum goes on along the gesture's axis.
        assert_eq!(along(6.0, 8.0, Some(Started), true), points(0.0, 8.0));
        assert_eq!(along(6.0, 2.0, Some(Moved), true), points(0.0, 2.0));
        // A new gesture, across the most, then drifting up.
        assert_eq!(along(-12.0, 3.0, Some(Started), false), points(-12.0, 0.0));
        assert_eq!(along(-4.0, 9.0, Some(Moved), false), points(-4.0, 0.0));
        assert_eq!(along(-4.0, 9.0, Some(Moved), true), points(-4.0, 0.0));
        // As much across as up: up and down, as a terminal scrolls most.
        assert_eq!(along(8.0, -8.0, Some(Started), false), points(0.0, -8.0));
        // A wheel's step, of no phase, as it comes, keeping the gesture's.
        let lines = ScrollDelta::Lines { x: 1.0, y: 2.0 };
        assert_eq!(mouse.along_axis(lines, None, false), lines);
        assert_eq!(
            mouse.along_axis(points(7.0, 1.0), Some(Moved), false),
            points(0.0, 1.0)
        );
    }

    #[test]
    fn a_gesture_s_first_moves_of_any_way_tell_no_axis_yet() {
        use ScrollPhase::{Ended, Moved, Started};
        let mut mouse = Mouse::default();
        let points = |x, y| ScrollDelta::Points { x, y };
        let mut along = |x, y, phase, momentum| mouse.along_axis(points(x, y), phase, momentum);
        // A swipe up whose first move is a point across: it scrolls up.
        assert_eq!(along(1.0, 0.0, Some(Started), false), points(1.0, 0.0));
        assert_eq!(along(0.0, -12.0, Some(Moved), false), points(0.0, -12.0));
        assert_eq!(along(1.0, -30.0, Some(Moved), false), points(0.0, -30.0));
        assert_eq!(along(0.0, 0.0, Some(Ended), false), points(0.0, 0.0));
        // A diagonal start, across the most once its moves add up.
        assert_eq!(along(2.0, 1.0, Some(Started), false), points(2.0, 1.0));
        assert_eq!(along(3.0, 2.0, Some(Moved), false), points(3.0, 2.0));
        assert_eq!(along(4.0, 1.0, Some(Moved), false), points(4.0, 0.0));
        assert_eq!(along(1.0, 5.0, Some(Moved), false), points(1.0, 0.0));
        // Its momentum goes on across, as the fingers lifted before it.
        assert_eq!(along(0.0, 0.0, Some(Ended), false), points(0.0, 0.0));
        assert_eq!(along(9.0, 3.0, Some(Started), true), points(9.0, 0.0));
        assert_eq!(along(4.0, 4.0, Some(Ended), true), points(4.0, 0.0));
        // A device of momentum alone: each start of its own, up now.
        assert_eq!(along(0.0, -10.0, Some(Started), true), points(0.0, -10.0));
        assert_eq!(along(2.0, -4.0, Some(Moved), true), points(0.0, -4.0));
        assert_eq!(along(-12.0, 1.0, Some(Started), true), points(-12.0, 0.0));
    }

    #[test]
    fn a_gesture_s_later_scrolls_and_its_momentum_go_where_its_first_went() {
        use ScrollPhase::{Ended, Moved, Started};
        let mut mouse = Mouse::default();
        let (a, b) = (PaneId::of(1), PaneId::of(2));
        let none = ScrollDelta::Points { x: 0.0, y: 0.0 };
        // Each scroll as the app takes it: its axis, then where it goes,
        // the gesture's or the pane under the pointer's, `under`.
        let mut scroll = |phase: Option<ScrollPhase>, momentum, under: Scrolled| {
            mouse.along_axis(none, phase, momentum);
            let to = mouse.scrolling(phase).unwrap_or(under);
            mouse.scrolled_to(phase, momentum, Some(to));
            to
        };
        let (on_a, on_b) = (Scrolled::Pane(a), Scrolled::Pane(b));
        // A swipe over the first pane, its fingers and its momentum over
        // the second: the first's all.
        assert_eq!(scroll(Some(Started), false, on_a), on_a);
        assert_eq!(scroll(Some(Moved), false, on_b), on_a);
        assert_eq!(scroll(Some(Ended), false, on_b), on_a);
        // A wheel's step goes where it is, and leaves the swipe as it is.
        assert_eq!(scroll(None, false, on_b), on_b);
        assert_eq!(scroll(Some(Started), true, on_b), on_a);
        assert_eq!(scroll(Some(Moved), true, on_b), on_a);
        assert_eq!(scroll(Some(Ended), true, on_b), on_a);
        // The momentum ended: a device of momentum alone starts its own.
        assert_eq!(scroll(Some(Started), true, on_b), on_b);
        assert_eq!(scroll(Some(Moved), true, on_a), on_b);
        // The fingers touch down again, over the first.
        assert_eq!(scroll(Some(Started), false, on_a), on_a);
        // A slot's view keeps it as a pane does.
        let view = Scrolled::View(7);
        assert_eq!(scroll(Some(Started), false, view), view);
        assert_eq!(scroll(Some(Moved), false, on_a), view);
        // A pane that closes is forgotten.
        assert_eq!(scroll(Some(Started), false, on_b), on_b);
        mouse.forget(b);
        assert_eq!(mouse.scrolling(Some(Moved)), None);
    }

    #[test]
    fn a_wheel_s_glide_eases_out_to_its_rows() {
        let pane = PaneId::of(1);
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        // Three rows up from the row numbered 40, the screen's top.
        let mut glide = Glide::new(pane, 3.0, start, (None, 40.0), 40.0);
        assert_eq!(glide.end(), 37.0);
        // Fast at first: past half its rows in a quarter of its time.
        let (first, on) = glide.step(at(37));
        assert!(on);
        assert!(first < 38.5 && first > 37.0, "{first}");
        let (second, on) = glide.step(at(75));
        assert!(on);
        assert!(second < first && first - second < 40.0 - first, "{second}");
        // At its end, its rows whole, and no further.
        assert_eq!(glide.step(at(150)), (37.0, false));
        assert_eq!(glide.left(), 0.0);
        assert_eq!(glide.step(at(300)), (37.0, false));
        // A step during a glide adds to where it goes, from where it is.
        let scrolled = |top, share| Some((Origin { epoch: 0, top }, share));
        let mut glide = Glide::new(pane, 3.0, start, (scrolled(40, 0.0), 40.0), 100.0);
        let (there, _) = glide.step(at(50));
        glide.left = scrolled(38, 0.25);
        glide.add(-1.0, at(50), (glide.left, 0.0), 100.0);
        assert_eq!(glide.end(), 38.0);
        assert!((glide.left() - (there - 38.0)).abs() < 1e-9);
        assert_eq!(glide.step(at(200)), (38.0, false));
        // A view moved another way since starts it anew, from where the
        // view is, of the step's rows alone.
        let mut glide = Glide::new(pane, 3.0, start, (scrolled(10, 0.5), 10.5), 60.0);
        glide.add(1.0, at(10), (None, 60.0), 60.0);
        assert_eq!((glide.left(), glide.end()), (1.0, 59.0));
        // A clock that goes back moves nothing.
        let mut glide = Glide::new(pane, 3.0, at(10), (None, 40.0), 40.0);
        assert_eq!(glide.step(start), (40.0, true));
    }

    #[test]
    fn a_glide_follows_the_screen_as_output_moves_it() {
        let pane = PaneId::of(1);
        let start = Instant::now();
        let scrolled = |top| Some((Origin { epoch: 0, top }, 0.0));
        // Up from the screen, which output moved five rows: from its top.
        let mut glide = Glide::new(pane, 3.0, start, (None, 40.0), 40.0);
        glide.follow(45.0);
        assert_eq!(glide.end(), 42.0);
        // Once the view left the screen, its rows keep their numbers.
        glide.left = scrolled(44);
        glide.follow(50.0);
        assert_eq!(glide.end(), 42.0);
        // Down as far as the screen: to its top, however far it moves.
        let mut glide = Glide::new(pane, -10.0, start, (scrolled(30), 30.0), 40.0);
        assert!(glide.down());
        glide.follow(45.0);
        assert_eq!(glide.end(), 45.0);
        // Down short of it: where it goes.
        let mut glide = Glide::new(pane, -5.0, start, (scrolled(30), 30.0), 40.0);
        glide.follow(45.0);
        assert_eq!(glide.end(), 35.0);
    }

    #[test]
    fn a_trackpad_s_ease_moves_half_its_rows_a_refresh_and_stops_where_they_go() {
        let pane = PaneId::of(1);
        let refresh = Duration::from_millis(16);
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
        let least = 0.01;
        // Its first frame, at the event, moves half, as a refresh after a
        // move would.
        let mut ease = Ease::new(pane, 8.0, start, refresh);
        assert_eq!(ease.step(start, refresh, least), 4.0);
        assert_eq!(ease.left(), 4.0);
        // Half of the rest a refresh later, a quarter of it half a refresh
        // later: of the time since its last move, whatever the display.
        assert_eq!(ease.step(at(16), refresh, least), 2.0);
        let rows = ease.step(at(24), refresh, least);
        assert!(close(rows, 2.0 * (1.0 - 0.5_f64.sqrt())), "{rows}");
        let mut moved = 6.0 + rows;
        // An event adds its rows to those left, of either way: three down.
        ease.add(-3.0);
        assert!(close(ease.left(), 2.0 * 0.5_f64.sqrt() - 3.0));
        // The rest at once where less than `least` would be left: the view
        // where the events took it, five rows up, never past, within a few
        // refreshes.
        let mut time = 24;
        while ease.left() != 0.0 {
            time += 16;
            moved += ease.step(at(time), refresh, least);
        }
        assert!(close(moved, 5.0), "{moved}");
        assert!(time <= 24 + 16 * 8, "{time}");
        // A late frame moves the more; one of no time, nothing.
        let mut ease = Ease::new(pane, 8.0, start, refresh);
        // Of the view's place at the first step, 100: each step's place
        // where the events take it less the rows left, whatever the view
        // took of a step before, as a whole row of a float's rounding.
        let moved = ease.step(start, refresh, least);
        assert_eq!(ease.place(100.0, moved), 96.0);
        assert!(!ease.moved_away(None));
        ease.last = Some((Origin { epoch: 0, top: 96 }, 0.0));
        ease.add(2.0);
        assert_eq!(ease.place(95.9996, 0.0), 96.0);
        assert!(ease.moved_away(None));
        let mut ease = Ease::new(pane, 8.0, start, refresh);
        ease.step(start, refresh, least);
        assert_eq!(ease.step(start, refresh, least), 0.0);
        assert_eq!(ease.step(at(160), refresh, least), 4.0);
    }

    #[test]
    fn a_trackpad_s_ease_paces_its_frames_a_little_quicker_than_the_refreshes() {
        let refresh = Duration::from_millis(16);
        let start = Instant::now();
        let at = |us: u64| start + Duration::from_micros(us);
        let period = 16_000 - 250;
        let mut ease = Ease::new(PaneId::of(1), 8.0, start, refresh);
        // Its first frame, at the event, asks for the next a period later; a
        // frame a little late keeps the pace.
        assert_eq!(ease.next(start, refresh), at(period));
        assert_eq!(ease.next(at(period + 300), refresh), at(2 * period));
        // A frame of another's, before the one due, leaves it.
        assert_eq!(ease.next(at(2 * period - 5_000), refresh), at(2 * period));
        // One late past a period starts the pace again from it.
        assert_eq!(ease.next(at(5 * period), refresh), at(6 * period));
    }
}
