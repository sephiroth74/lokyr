//! The windows' frames: the grid that fits each window, its padding and
//! its origin under the titlebar; the display list of its pane, its
//! cursor and its overlays, the notice's bar and the size's label among
//! them, drawn into its surface; the layers of the cursor's cells and of
//! the text that blinks, which the window server blinks; and the timers
//! of their blinking and of the labels.

use std::collections::BTreeMap;
use std::sync::{Arc, PoisonError};
use std::time::Instant;

use lokyr_kernel::plugins;
use lokyr_kernel::plugins::host::{BarPlace, HeaderWhileRunning};
use lokyr_kernel::workspace::{self, Direction, Grid, Layout, Pane, PaneId};
use lokyr_platform_core::{
    Appearance, Backdrop, Blink as PlatformBlink, ContentRect, Easing, Layer, LayerPlace, Platform,
    Point, PointerArea, PointerShape, Size, Slide, Titlebar, WindowId, WindowSize,
};
use lokyr_render_core::{
    CellBatch, Color, CursorShape, DisplayList, Item, PictureId, Rect, Renderer, Shape,
    Surface as _,
};
use lokyr_text_core::{CellMetrics, FontBackend};
use lokyr_ui_core::focus::Target;
use lokyr_ui_core::font::Font;
use lokyr_ui_core::motion::Transform;
use lokyr_ui_core::pane::{CursorLook, TextLook};
use lokyr_ui_core::theme::Variant;
use lokyr_ui_core::theme::{MatchColors, SelectionColors};
use lokyr_ui_core::{cursor, pane as cells};
use lokyr_vt_core::terminal::{MouseTracking, StickyWhileRunning};

use super::access;
use super::chrome;
use super::input::REFRESH;
use super::menus::menu_context;
use super::pane_motion;
use super::suggestions;
use super::surfaces;
use super::trail;
use super::{App, FLASH_OPACITY, GLYPHS_BUDGET, PointerTold, UNDRAWN_CELL};
use crate::drawing::{Backend, Drawing};
use crate::output_bench::Phases;
use crate::window::{PaneView, Shown, WindowLayer};
use crate::{performance, size_label};

/// The room between the two parts of a split, in points, which their
/// divider takes.
const DIVIDER: f64 = 1.0;

/// The least room at the left of a pane's cells that its gutter takes, in
/// points: its mark, and a point on either side.
const GUTTER_ROOM: f64 = 4.0;

/// The tokens of the chrome's backgrounds, which take the window's
/// background's opacity: the tab bar's, of a pane's header too, the active
/// tab's and the status bar's. Over a translucent window, they take the
/// place of what is under them, the window's background that the frame
/// draws, so that they show the window's opacity rather than theirs over
/// it.
const TRANSLUCENT: [&str; 3] = ["tabs.bar.bg", "tabs.active.bg", "status-bar.bg"];

/// The most characters of a floating pane's header's title and folder, of
/// what its program told.
const HEADER_TEXT: usize = 256;

impl<B: Backend> App<B> {
    /// Asks every window for a frame.
    pub(super) fn request_frames(&self, platform: &mut dyn Platform) {
        for &window in self.windows.keys() {
            platform.request_frame(window);
        }
    }

    /// The theme's colors in `appearance`.
    pub(super) fn colors(&self, appearance: Appearance) -> lokyr_vt_core::terminal::Colors {
        self.theme
            .variant(appearance == Appearance::Dark)
            .colors
            .clone()
    }

    /// The variant of the theme that `window` takes: a man page's, or the
    /// app's appearance's.
    pub(super) fn variant(&self, platform: &dyn Platform, window: WindowId) -> &Variant {
        if self
            .windows
            .get(&window)
            .is_some_and(|state| state.page.is_some())
        {
            return &self.theme.man_page;
        }
        self.theme
            .variant(platform.appearance() == Appearance::Dark)
    }

    /// The backdrop of `window`, as the config's opacity and blur make it:
    /// clear, of the blur of what is behind it, as the frame draws the
    /// window's background of its opacity, under the chrome that takes its
    /// place; `None` for an opaque one, as the settings' window always is,
    /// which is no terminal's, and one that shows opaque.
    fn backdrop(&self, window: WindowId) -> Option<Backdrop> {
        let shown_opaque = self.windows.get(&window).is_some_and(|state| state.opaque);
        (self.translucent_by_config(window) && !shown_opaque).then(|| Backdrop {
            color: [0.0; 4],
            blur: f64::from(self.config.window.background_blur.points()),
        })
    }

    /// The grid that fits a window of `size`, less its padding and the
    /// room of its pane's scroll bar where the bars show always, as
    /// `platform` says, in the cells of the font at its display's scale.
    pub(super) fn grid(&mut self, platform: &dyn Platform, size: WindowSize) -> Grid {
        let (x, y) = self.padding(size.scale);
        let bar = self.bar_room(platform, size.scale);
        let (width, height) = self.cell_pixels(size.scale);
        let fit = |pixels: u32, padding: u32, cell: u32| {
            (pixels.saturating_sub(2 * padding) / cell.max(1)).clamp(1, u32::from(u16::MAX)) as u16
        };
        let pixels = |cell: u32| u16::try_from(cell).unwrap_or(u16::MAX);
        // The titlebar is over the content's top.
        let below = size.pixels.height.saturating_sub(size.bar_pixels());
        Grid {
            columns: fit(size.pixels.width.saturating_sub(bar), x, width),
            rows: fit(below, y, height),
            cell_width: pixels(width),
            cell_height: pixels(height),
        }
    }

    /// The size of a cell, in pixels, of the font at a display's `scale`.
    pub(super) fn cell_pixels(&mut self, scale: f64) -> (u32, u32) {
        match &mut self.drawing {
            Some(drawing) => {
                drawing.font.set_scale(scale as f32);
                let cell = drawing.font.cell();
                (cell.width, cell.height)
            }
            None => UNDRAWN_CELL,
        }
    }

    /// The size, in points, of a window's content of `cells`, its columns
    /// and its rows, with its padding and the room of its pane's scroll bar
    /// where the bars show always, as `platform` says, at the scale of the
    /// screen that a new window opens on.
    pub(super) fn size_of(&mut self, platform: &dyn Platform, (columns, rows): (u32, u32)) -> Size {
        let scale = platform.screen_scale();
        let (x, y) = self.padding(scale);
        let bar = self.bar_room(platform, scale);
        let (width, height) = self.cell_pixels(scale);
        Size {
            width: f64::from(columns * width + 2 * x + bar) / scale,
            height: f64::from(rows * height + 2 * y) / scale,
        }
    }

    /// Where a window of `size` has its grid's first cell, in pixels from
    /// its content's top left corner: past the padding, and below the
    /// titlebar.
    pub(super) fn origin(&self, size: WindowSize) -> (u32, u32) {
        let (x, y) = self.padding(size.scale);
        (x, y + size.bar_pixels())
    }

    /// The room of a window of `size` that its panes share, in pixels from
    /// its content's top left corner: past the padding, and below the
    /// titlebar, less `bar` pixels at the right, of the scroll bar's room.
    fn content(&self, size: WindowSize, bar: u32) -> Rect {
        let (x, y) = self.padding(size.scale);
        let below = size.pixels.height.saturating_sub(size.bar_pixels());
        Rect {
            x: i32::try_from(x).unwrap_or(i32::MAX),
            y: i32::try_from(y + size.bar_pixels()).unwrap_or(i32::MAX),
            width: size.pixels.width.saturating_sub(2 * x).saturating_sub(bar),
            height: below.saturating_sub(2 * y),
        }
    }

    /// Lays out the panes of `window`'s active tab in its content, of
    /// `size`: each its room and its grid, which the window keeps for its
    /// frame, its hits and its input method, and the room of its scroll bar
    /// at its right where the bars show always, as `platform` says; the
    /// zoomed pane alone while one is.
    pub(super) fn lay_out_panes(
        &mut self,
        platform: &dyn Platform,
        window: WindowId,
        size: WindowSize,
    ) -> Vec<PaneView> {
        // The slots' views take their regions, and the panes the rest.
        self.take_trees(window, size.scale as f32);
        // Their text measured anew of a new font, the terminal's or the
        // interface's, as their boxes take its new size.
        if let (Some(drawing), Some(state)) = (&self.drawing, self.windows.get_mut(&window)) {
            for view in &mut state.chrome {
                if view.faces != drawing.faces {
                    view.surface.layout.measure_again();
                    view.faces = drawing.faces;
                }
            }
        }
        // A tab of cards: their gap between them, of the dividers', and
        // round them, past which their padding goes.
        let cards = self.shows_cards(window);
        let gap = self.gap(platform, size.scale, cards);
        let margin = if cards {
            lokyr_ui_core::cards::gap(size.scale)
        } else {
            0
        };
        let content = match self.lay_out_chrome(window, size) {
            Some(regions) => {
                let panes = chrome::rect_of(regions.panes);
                if let Some(state) = self.windows.get_mut(&window) {
                    state.panes_top = u32::try_from(panes.y).unwrap_or(0);
                }
                self.padded(panes, size.scale, gap.bar)
            }
            None => self.content(size, gap.bar),
        };
        let content = inset(content, margin);
        let (width, height) = self.cell_pixels(size.scale);
        let cell = (width, height);
        // A tab of a window of tmux's: its panes of tmux's sizes, below
        // their headers.
        let tmux = self
            .windows
            .get(&window)
            .and_then(|state| self.workspace.window(state.window))
            .and_then(|shown| self.workspace.tmux_tab(shown.active_tab()));
        let fixed = tmux.as_ref().map(|tmux| {
            let widths = tmux
                .sizes
                .iter()
                .map(|(&pane, &(columns, _))| (pane, u32::from(columns).saturating_mul(width)))
                .collect();
            Fixed {
                sizes: tmux.sizes.clone(),
                headers: self.header_heights(window, &widths),
            }
        });
        let Some(state) = self.windows.get_mut(&window) else {
            return Vec::new();
        };
        state.panes_room = Some(content);
        let tab = self
            .workspace
            .window(state.window)
            .and_then(|shown| self.workspace.tab(shown.active_tab()));
        // Where tmux lays out every pane of the splits, they lie at its
        // sizes, within the room that they take, the rest of the content
        // the window's background; and the content's room, in cells, is
        // tmux's to know.
        let placed = fixed.as_ref().zip(tab).filter(|(fixed, tab)| {
            tab.layout()
                .panes()
                .iter()
                .all(|pane| fixed.sizes.contains_key(pane))
        });
        // A window that holds tmux's, while it keeps the size that it had
        // as it held it, grows or shrinks to its panes' room past its
        // chrome, which its frame asks of the platform, rather than tell
        // tmux a room of its own; one resized otherwise tells its room.
        if state
            .tmux_fit
            .is_some_and(|fit| !same_size(fit, size.points, size.scale))
        {
            state.tmux_fit = None;
        }
        state.tmux_grow = state
            .tmux_fit
            .and(placed)
            .and_then(|(fixed, tab)| fixed.shown_need(tab.layout(), tab.zoomed(), cell, gap))
            .map(|(across, down)| {
                (
                    i64::from(across) - i64::from(content.width),
                    i64::from(down) - i64::from(content.height),
                )
            })
            .filter(|&grow| grow != (0, 0));
        state.tmux_room =
            tmux.zip(placed)
                .filter(|_| state.tmux_grow.is_none())
                .map(|(tmux, (fixed, tab))| {
                    let cells = fixed.cells_of(tab.layout(), tab.zoomed(), content, cell, gap);
                    (tmux, cells)
                });
        state.tmux_sizes = fixed.as_ref().map_or_default(|fixed| fixed.sizes.clone());
        let (rooms, lines) = match tab {
            Some(tab) => {
                let fixed = placed.map(|(fixed, _)| fixed);
                let area = fixed
                    .and_then(|fixed| fixed.shown_need(tab.layout(), tab.zoomed(), cell, gap))
                    .map_or(content, |(across, down)| Rect {
                        width: content.width.min(across),
                        height: content.height.min(down),
                        ..content
                    });
                (
                    pane_rects(tab.layout(), tab.zoomed(), area, (cell, gap), fixed),
                    dividers(tab.layout(), tab.zoomed(), area, (cell, gap), fixed),
                )
            }
            None => (Vec::new(), Vec::new()),
        };
        // The tab's floating panes over its layout that show, from the back
        // to the front, each in its frame of shares of the room, of a
        // card's header where the panes show as cards.
        let floating_cards =
            self.plugins.pane_look() == lokyr_kernel::plugins::host::PaneLook::Cards;
        let floating: Vec<(PaneId, lokyr_ui_core::floating::Room)> = match tab {
            Some(tab) => tab
                .shown_floating()
                .map(|floating| {
                    let frame = floating.frame;
                    let shares = lokyr_ui_core::floating::Shares {
                        x: frame.x(),
                        y: frame.y(),
                        width: frame.width(),
                        height: frame.height(),
                    };
                    let room = lokyr_ui_core::floating::room(
                        shares,
                        content,
                        (width, height),
                        size.scale,
                        floating_cards,
                    );
                    (floating.pane, room)
                })
                .collect(),
            None => Vec::new(),
        };
        state.dividers = lines;
        state.split_rooms = rooms;
        state.floating_rooms = floating;
        let now = self.motion_clock.now();
        self.place_panes(platform, window, size, now)
    }

    /// Places the panes of `window`'s active tab, of `size`, in the rooms
    /// that its layout gave them, as its frame at `now` shows them: each
    /// pane of the splits in its room, or in the one that it takes on its
    /// way to it while it slides, its card round it where the tab shows
    /// them, its header across it and its grid below, of the cells that
    /// its own room holds, which its program is told once; the floating
    /// panes after them; and the panels over them all, at their anchors.
    fn place_panes(
        &mut self,
        platform: &dyn Platform,
        window: WindowId,
        size: WindowSize,
        now: Instant,
    ) -> Vec<PaneView> {
        let cards = self.shows_cards(window);
        let gap = self.gap(platform, size.scale, cards);
        let (width, height) = self.cell_pixels(size.scale);
        let Some(state) = self.windows.get_mut(&window) else {
            return Vec::new();
        };
        // A tab that showed its panes as cards shows them so while they
        // slide, as one whose panes are one again.
        let cards = cards || state.pane_motions.carded();
        // Each pane's room, and the one that it shows in: within its
        // card's, or its room's with its padding and its scroll bar's
        // room, as it slides.
        let mut rooms = state.split_rooms.clone();
        let mut shown = rooms.clone();
        state.tiles.clear();
        for (pane, room) in &mut shown {
            let mut tile = lokyr_ui_core::cards::room_of(*room, gap.padding, gap.bar);
            if let Some(slid) = state.pane_motions.slid(*pane, now) {
                tile = slid.room;
                *room = Rect {
                    x: tile.x.saturating_add_unsigned(gap.padding.0),
                    y: tile.y.saturating_add_unsigned(gap.padding.1),
                    width: tile
                        .width
                        .saturating_sub(2 * gap.padding.0)
                        .saturating_sub(gap.bar),
                    height: tile.height.saturating_sub(2 * gap.padding.1),
                };
            }
            state.tiles.push((*pane, tile));
        }
        state.cards = if cards {
            state.tiles.clone()
        } else {
            Vec::new()
        };
        // Each pane's header at its room's top, and its grid below it.
        self.lay_out_headers(window, &mut rooms, &mut shown);
        let pixels = |cell: u32| u16::try_from(cell).unwrap_or(u16::MAX);
        // A pane of tmux's of the size that tmux gives it, as its terminal
        // is, whatever its room.
        let sizes = self
            .windows
            .get(&window)
            .map_or_default(|state| state.tmux_sizes.clone());
        let grid = |pane: PaneId, room: Rect| {
            let (columns, rows) = sizes
                .get(&pane)
                .copied()
                .unwrap_or_else(|| (fit(room.width, width), fit(room.height, height)));
            Grid {
                columns,
                rows,
                cell_width: pixels(width),
                cell_height: pixels(height),
            }
        };
        let splits = rooms
            .iter()
            .zip(&shown)
            .map(|(&(pane, room), &(_, rect))| PaneView {
                pane,
                rect,
                grid: grid(pane, room),
            });
        // The floating panes' grids after the layout's, as they draw over
        // them, each less its scroll bar's room where the bars show always.
        let floating = self
            .windows
            .get(&window)
            .map_or_default(|state| state.floating_rooms.clone());
        let floating = floating.into_iter().map(|(pane, room)| {
            let cells = room.cells(gap.bar);
            PaneView {
                pane,
                rect: cells,
                grid: grid(pane, cells),
            }
        });
        let views: Vec<PaneView> = splits.chain(floating).collect();
        if let Some(state) = self.windows.get_mut(&window) {
            state.views.clone_from(&views);
        }
        // The panels over them all, at their anchors.
        self.lay_out_panels(window, size);
        self.settle_views(window);
        views
    }

    /// Where `pane` of `window` has its grid's first cell, in pixels from
    /// the content's top left corner, as the last frame laid it out; the
    /// window's own grid's, of `size`, before it did.
    pub(super) fn pane_origin(
        &self,
        window: WindowId,
        pane: PaneId,
        size: WindowSize,
    ) -> (u32, u32) {
        self.drawn_origin(window, pane)
            .unwrap_or_else(|| self.origin(size))
    }

    /// Where `pane` of `window` has its grid's first cell, in pixels from
    /// the content's top left corner, as the last frame laid it out; none
    /// before a frame drew it.
    pub(super) fn drawn_origin(&self, window: WindowId, pane: PaneId) -> Option<(u32, u32)> {
        let view = self
            .windows
            .get(&window)?
            .views
            .iter()
            .find(|view| view.pane == pane)?;
        let at = |pixels: i32| u32::try_from(pixels).unwrap_or(0);
        Some((at(view.rect.x), at(view.rect.y)))
    }

    /// `room`, in pixels, within the padding between the grid and the
    /// window's edges, on a display of `scale`, less `bar` pixels at the
    /// right, of the scroll bar's room.
    fn padded(&self, room: Rect, scale: f64, bar: u32) -> Rect {
        let (x, y) = self.padding(scale);
        let inset = |pixels: u32| i32::try_from(pixels).unwrap_or(i32::MAX);
        Rect {
            x: room.x.saturating_add(inset(x)),
            y: room.y.saturating_add(inset(y)),
            width: room.width.saturating_sub(2 * x).saturating_sub(bar),
            height: room.height.saturating_sub(2 * y),
        }
    }

    /// The room between the grid and the window's edges, in pixels on a
    /// display of `scale`: at the left and the right, and at the top and
    /// the bottom.
    /// The gutter at the cells' left takes the padding, which widens, at
    /// the right too, as far as the gutter needs.
    pub(super) fn padding(&self, scale: f64) -> (u32, u32) {
        let window = &self.config.window;
        let x = window.padding_x.pixels(scale);
        let x = if window.gutter {
            // A cast from a float saturates.
            x.max((GUTTER_ROOM * scale).round() as u32)
        } else {
            x
        };
        (x, window.padding_y.pixels(scale))
    }

    /// Whether `window`'s active tab shows its panes as cards: of more than
    /// one pane, none of them zoomed, unless a plugin asks that the panes
    /// show plain.
    pub(super) fn shows_cards(&self, window: WindowId) -> bool {
        self.plugins.pane_look() == lokyr_kernel::plugins::host::PaneLook::Cards
            && self
                .windows
                .get(&window)
                .and_then(|state| self.workspace.window(state.window))
                .and_then(|shown| self.workspace.tab(shown.active_tab()))
                .is_some_and(|tab| {
                    let layout = tab.layout();
                    matches!(layout, Layout::Split { .. })
                        && tab.zoomed().is_none_or(|pane| !layout.contains(pane))
                })
    }

    /// The room between the two parts of a split, in pixels on a display of
    /// `scale`: the divider's line, or the gap between two cards of a tab
    /// that shows them, `cards`, the panes' padding on either side of it,
    /// and the first part's scroll bar's room where the bars show always,
    /// as `platform` says.
    fn gap(&self, platform: &dyn Platform, scale: f64, cards: bool) -> Gap {
        Gap {
            line: if cards {
                lokyr_ui_core::cards::gap(scale)
            } else {
                // A cast from a float saturates.
                (DIVIDER * scale).round() as u32
            },
            padding: self.padding(scale),
            bar: self.bar_room(platform, scale),
        }
    }

    /// The surface of `window`, if the app draws and the platform has a
    /// layer for it.
    pub(super) fn surface(&self, platform: &dyn Platform, window: WindowId) -> Option<B::Surface> {
        let drawing = self.drawing.as_ref()?;
        let handle = platform.window_handle(window)?;
        drawing
            .backend
            .surface(handle)
            .inspect_err(|error| eprintln!("lokyr: {error}"))
            .ok()
    }

    /// The surface of `layer` of `window`, if the app draws and the
    /// platform has the layer.
    pub(super) fn layer_surface(
        &self,
        platform: &dyn Platform,
        window: WindowId,
        layer: Layer,
    ) -> Option<B::Surface> {
        let drawing = self.drawing.as_ref()?;
        let handle = platform.layer_handle(window, layer)?;
        drawing
            .backend
            .surface(handle)
            .inspect_err(|error| eprintln!("lokyr: {error}"))
            .ok()
    }

    /// The shape that the cursor of `window` takes at `now`, and how its
    /// layer blinks, which the window server runs; or, for a window without
    /// that layer, `None` while its blinking hides it. A cursor that blinks
    /// keeps the timer of its next change running: of the blinking's end
    /// alone, on a layer.
    pub(super) fn cursor(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        now: Instant,
    ) -> Option<(CursorShape, Option<PlatformBlink>)> {
        let state = self.windows.get_mut(&window)?;
        let program = self.workspace.focused(state.window)?.snapshot().cursor();
        let config = self.config.cursor;
        // The cursor of a pane whose window has the keyboard, but on a node
        // of a slot's view, shows as unfocused.
        let focused = state.focused && state.pane_has_focus();
        let shape = cursor::shape(&program, &config, focused);
        let blinking =
            cursor::blinks(&program, &config, focused) && state.blink.blinks(now, &config);
        // A cursor that stopped blinking stays on, and takes no timer.
        state.blinking = blinking;
        if !blinking {
            return Some((shape, None));
        }
        if state.cursor_layer.surface.is_some() || self.layers {
            let (since, stops) = (state.blink.since(), state.blink.stops(&config));
            if let Some(stops) = stops {
                self.blink_at(platform, stops);
            }
            return Some((shape, Some(blink_of(config.pattern(), since))));
        }
        let (on, next) = state.blink.at(now, &config);
        if let Some(next) = next {
            self.blink_at(platform, next);
        }
        on.then_some((shape, None))
    }

    /// Whether the text that blinks in `window` shows in its grid at `now`,
    /// and how its layer blinks, which the window server runs. It blinks in
    /// the window that has the focus, on the cursor's clock, switched at the
    /// cursor's interval until its timeout, and stops shown; on a layer, the
    /// grid hides it, and the layer blinks it, with the timer of the
    /// blinking's end alone; without, the frames show and hide it, each with
    /// the timer of the next change.
    pub(super) fn text_blink(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        now: Instant,
    ) -> (bool, Option<PlatformBlink>) {
        let (text, config) = (self.config.text, self.config.cursor);
        let Some(state) = self.windows.get_mut(&window) else {
            return (true, None);
        };
        // A pane that animates shows its text still, in its grid, as the
        // layer would show it whole, in its place at rest.
        let blinking = text.blink
            && state.focused
            && self.workspace.focused(state.window).is_some_and(|pane| {
                cells::has_blinking_text(pane.snapshot()) && !state.pane_motions.moves(pane.id())
            });
        if !blinking {
            return (true, None);
        }
        if state.text_layer.surface.is_some() || self.layers {
            if !state.blink.blinks(now, &config) {
                return (true, None);
            }
            let switched = cursor::CursorConfig {
                smooth_blink: cursor::SmoothBlink::Off,
                ..config
            };
            let blink = blink_of(switched.pattern(), state.blink.since());
            if let Some(stops) = state.blink.stops(&config) {
                state.blinking = true;
                self.blink_at(platform, stops);
            }
            return (false, Some(blink));
        }
        let (shown, next) = state.blink.at(now, &config);
        if let Some(next) = next {
            state.blinking = true;
            self.blink_at(platform, next);
        }
        (shown, None)
    }

    /// Keeps the timer of the blinking cursors and text at `at`, unless
    /// one is due sooner.
    fn blink_at(&mut self, platform: &mut dyn Platform, at: Instant) {
        if self
            .blink_timer
            .is_some_and(|(_, current)| current <= at && Instant::now() < current)
        {
            return;
        }
        if let Some((timer, _)) = self.blink_timer.take() {
            platform.cancel_timer(timer);
        }
        self.blink_timer = Some((platform.start_timer(at), at));
    }

    /// Keeps the timer of the labels of the grids' sizes at `at`, unless one
    /// is due sooner.
    pub(super) fn label_at(&mut self, platform: &mut dyn Platform, at: Instant) {
        if self.label_timer.is_some_and(|(_, current)| current <= at) {
            return;
        }
        if let Some((timer, _)) = self.label_timer.take() {
            platform.cancel_timer(timer);
        }
        self.label_timer = Some((platform.start_timer(at), at));
    }

    /// Draws the panes of `tab`, of `window`, a hidden tab's too, as the
    /// window would show them now, steady and of no focus, into a picture
    /// that the renderer holds, of the room that the window's panes share,
    /// its corner the picture's: the picture, its size in pixels and the
    /// background of the tab's pane with the keyboard; `None` where the app
    /// draws nothing, or before the window laid its panes out.
    pub(super) fn tab_picture(
        &mut self,
        platform: &dyn Platform,
        window: WindowId,
        tab: workspace::TabId,
    ) -> Option<(PictureId, (u32, u32), Color)> {
        let size = platform.window_size(window)?;
        let room = self.windows.get(&window)?.panes_room?;
        let (width, height) = self.cell_pixels(size.scale);
        let pixels = (size.pixels.width, size.pixels.height);
        let wallpaper = self.wallpaper_of(platform, window, pixels, size.scale);
        // The picture of the panes alone, of no cards.
        let gap = self.gap(platform, size.scale, false);
        let variant = self.variant(platform, window);
        let colors = (variant.selection, variant.match_colors());
        let text = self.config.text;
        let minimum_contrast = self.config.theme.minimum_contrast.value();
        let thickness = self.config.cursor;
        let shown = self.workspace.tab(tab)?;
        let rooms = pane_rects(
            shown.layout(),
            shown.zoomed(),
            room,
            ((width, height), gap),
            None,
        );
        let background = cells::background(self.workspace.pane(shown.active_pane())?.snapshot());
        // The background's image, its part behind the room.
        let room_shown = Rect {
            x: 0,
            y: 0,
            width: room.width,
            height: room.height,
        };
        let image =
            wallpaper.and_then(|image| image.from_corner((room.x, room.y)).over(room_shown));
        let drawing = self.drawing.as_mut()?;
        let oldest = drawing.renderer.drawing_from();
        drawing.font.set_drawing(oldest);
        drawing.font.begin_frame();
        drawing.font.set_text(text);
        let cell = *drawing.font.cell();
        let hollow = CursorLook {
            shape: CursorShape::Hollow,
            thickness: thickness.thickness(&cell, size.scale as f32),
            length: thickness.length.value(),
        };
        // Each pane at its room's corner, of the picture's.
        let panes: Vec<(&Pane, (i32, i32))> = rooms
            .iter()
            .filter_map(|(pane, rect)| {
                let corner = (rect.x.saturating_sub(room.x), rect.y.saturating_sub(room.y));
                Some((self.workspace.pane(*pane)?, corner))
            })
            .collect();
        let font = &mut drawing.font;
        font.collect_missing(GLYPHS_BUDGET.0, GLYPHS_BUDGET.1);
        let look = TextLook {
            config: text,
            minimum_contrast,
            ..TextLook::default()
        };
        let mut batches = other_cells(&panes, &cell, colors, hollow, look, 0.0, font);
        if font.draw_pending() {
            batches = other_cells(&panes, &cell, colors, hollow, look, 0.0, font);
        }
        let list = DisplayList {
            background,
            items: image
                .into_iter()
                .chain(batches.into_iter().map(Item::Cells))
                .collect(),
            frame: drawing.font.atlas_frame(),
        };
        let updates = drawing.font.texture_updates();
        let made = drawing.renderer.update_textures(&updates).and_then(|()| {
            drawing
                .renderer
                .make_picture(&list, room.width, room.height)
        });
        match made {
            Ok(picture) => picture.map(|picture| (picture, (room.width, room.height), background)),
            Err(error) => {
                eprintln!("lokyr: {error}");
                None
            }
        }
    }

    /// Draws `window`, of `size`, as [`App::draw_frame`] does; the plugins
    /// learn of the pointer again where the frame changed the text under
    /// it, still.
    pub(super) fn draw(&mut self, platform: &mut dyn Platform, window: WindowId, size: WindowSize) {
        self.draw_frame(platform, window, size);
        let shifted = std::mem::take(&mut self.pointer_shifted);
        if std::mem::take(&mut self.pointer_text_changed) {
            self.tell_pointer_over_changed_text(platform, window);
        } else if shifted {
            let position = platform.pointer_position(window);
            self.tell_pointer(platform, window, position, self.pointer_mods);
        }
    }

    /// Settles `window`'s titlebar: a tab bar's while one shows in it, the
    /// system's of no title while a bar's view shows the title in its
    /// place, the system's otherwise, of a bar below it, at the bottom or
    /// down a column; a quick window keeps its own. The platform keeps the
    /// room of the small buttons that show beside the window's, which the
    /// system's title leaves.
    fn settle_titlebar(&mut self, platform: &mut dyn Platform, window: WindowId) {
        let Some(state) = self.windows.get_mut(&window) else {
            return;
        };
        let titlebar = match chrome::tab_bar_place(&state.chrome, &self.plugins) {
            _ if !chrome::has_tab_bar(&state.chrome) => Titlebar::Titled,
            BarPlace::Titlebar | BarPlace::Sidebar { .. } => Titlebar::Tabs,
            BarPlace::Title => Titlebar::Untitled,
            _ => Titlebar::Titled,
        };
        if titlebar != state.titlebar && !self.quick.contains_key(&window) {
            platform.set_titlebar(window, titlebar);
            state.titlebar = titlebar;
        }
        let room = chrome::title_buttons_shown(&state.chrome).len() as f64
            * f64::from(chrome::TITLE_BUTTON_ROOM);
        if state.title_buttons_room != Some(room) && !self.quick.contains_key(&window) {
            platform.set_title_buttons_room(window, room);
            state.title_buttons_room = Some(room);
        }
    }

    /// Grows or shrinks `window`, which holds a window of tmux's, by what
    /// its last layout found it short of that window's room or beyond it,
    /// and asks for a frame: whether it did; a window that keeps its size,
    /// as in full screen, holds tmux's no more, and tells tmux its room.
    fn fit_tmux_window(&mut self, platform: &mut dyn Platform, window: WindowId) -> bool {
        let Some(state) = self.windows.get_mut(&window) else {
            return false;
        };
        let Some((across, down)) = state.tmux_grow.take() else {
            return false;
        };
        let Some(before) = platform.window_size(window) else {
            return false;
        };
        let points = |pixels: i64| i32::try_from(pixels).map_or(0.0, f64::from) / before.scale;
        platform.resize_window_by(window, points(across), points(down));
        let after = platform
            .window_size(window)
            .filter(|after| !same_size(after.points, before.points, before.scale));
        state.tmux_fit = after.map(|after| after.points);
        platform.request_frame(window);
        after.is_some()
    }

    /// Draws `window`, of `size`: its program's screen, brought up to date,
    /// in the grid that fits its content within the padding, with the
    /// cursor.
    fn draw_frame(&mut self, platform: &mut dyn Platform, window: WindowId, size: WindowSize) {
        // The frame's time, which the performance's panel tells, the wait
        // for the display's drawable apart from the CPU's.
        let started =
            (self.performance.is_some() || self.output_bench.is_some()).then(Instant::now);
        let now = Instant::now();
        // Whether nothing animates, as the config's key says or as the
        // system reduces motion, and the time of the panes' animations.
        let reduced = self.still(platform);
        let motion_now = self.motion_clock.now();
        // A wheel's glide and a trackpad's ease move their views first, so
        // that the frame shows them.
        self.glide_view(platform, window, now);
        self.ease_view(platform, window, now);
        // The slots that show a view first ask their plugins for it, whose
        // calls' requests the turn's end takes.
        self.rendered_slots |= self.render_slots(platform, window);
        // Each pane of the active tab in its room, around the slots' views,
        // under the panels; a menu's panel of menu items alone, the
        // platform's own.
        // The notice's card, opened or closed as a notice shows or not.
        self.settle_notice(platform, window);
        // The settings tab's view, as the window shows the tab or not.
        self.settle_settings(platform, window);
        let views = self.lay_out_panes(platform, window, size);
        // A window that holds tmux's, short of its room or beyond it, draws
        // as the platform tells its new size.
        if self.fit_tmux_window(platform, window) {
            return;
        }
        // The theme that a view's part newly names: its files watched with
        // those of the themes in force.
        if self.theme_parts_new {
            self.load_themes(platform);
        }
        self.keys_from_hidden(platform, window);
        self.show_native(platform, window, size);
        // The titlebar first, whose kind the window's keys follow.
        self.settle_titlebar(platform, window);
        self.show_window_keys(platform, window);
        // The pointer's moves while Command is held, for the plugins that
        // follow it, as `links` does.
        let pointer_moves = self.command_held && self.plugins.subscribes(plugins::POINTER);
        // The panes' views that changed, for the plugins that follow them.
        let tells_viewports = self.plugins.subscribes(plugins::VIEWPORT_CHANGED);
        let mut viewports = Vec::new();
        // The lines typed at their prompts that changed, likewise.
        let tells_lines =
            self.plugins.subscribes(plugins::LINE_CHANGED) || self.keymap.mentions(super::PROMPT);
        let mut lines = Vec::new();
        // The half of a pane that a tab's drag lights up.
        let lit = self.lit_half(window);
        // A window of no pane, as of the settings tab, draws its chrome and
        // its views alone.
        if views.is_empty() {
            self.draw_without_panes(platform, window, size, now);
            return;
        }
        // Each pane of the splits in its room: its card, or its grid's room
        // with its header's, its padding around them and its scroll bar's
        // room at its right; and the pane that shows zoomed.
        let padding = self.padding(size.scale);
        let bar = self.bar_room(platform, size.scale);
        // Whether the panes of the splits show as cards in their rooms.
        let cards = self.shows_cards(window);
        let Some(state) = self.windows.get_mut(&window) else {
            return;
        };
        let split_rooms: Vec<(PaneId, Rect)> = state
            .split_rooms
            .iter()
            .map(|&(pane, room)| (pane, lokyr_ui_core::cards::room_of(room, padding, bar)))
            .collect();
        let zoomed = self
            .workspace
            .window(state.window)
            .and_then(|shown| self.workspace.tab(shown.active_tab()))
            .and_then(|tab| tab.zoomed().filter(|&pane| tab.layout().contains(pane)));
        // The panes' animations that ended show their panes at rest, and
        // all of them where nothing animates.
        state.pane_motions.settle(motion_now, reduced);
        // The room that a floating pane's shadow takes around its box, in
        // its group while it animates.
        let shadow = (lokyr_ui_core::floating::SHADOW_REACH * size.scale).ceil() as u32;
        // Whether the panes show as cards.
        let as_cards = self.plugins.pane_look() == lokyr_kernel::plugins::host::PaneLook::Cards;
        // The floating panes that the frame shows come, and those that it
        // shows no more go, of what the surface shows of them: nothing
        // where it shows a frame of another size or of other fonts, whose
        // drawings are of other places and glyphs, or none, as of a window
        // that was hidden.
        {
            let boxes: Vec<(PaneId, Rect)> = state
                .floating_rooms
                .iter()
                .map(|&(pane, room)| (pane, room.outer))
                .collect();
            let fonts = self.drawing.as_ref().map(|drawing| drawing.fonts);
            let last = state.shown.as_ref().filter(|shown| {
                shown.pixels == (size.pixels.width, size.pixels.height)
                    && shown.scale == size.scale
                    && Some(shown.fonts) == fonts
            });
            let shown = pane_motion::Panes {
                tab: self
                    .workspace
                    .window(state.window)
                    .map(lokyr_kernel::workspace::Window::active_tab),
                floating: &boxes,
                rooms: &split_rooms,
                zoomed,
                cards,
                last: last.map(|shown| pane_motion::Last {
                    items: &shown.items,
                    floating: &shown.floating,
                    splits: shown.splits,
                    views: shown.views.clone(),
                }),
                margin: shadow,
                gap: if as_cards {
                    lokyr_ui_core::cards::gap(size.scale)
                } else {
                    0
                },
            };
            // A pane that goes, as a picture of its last drawings, made
            // before this frame's glyphs and images take the place of
            // those that they name: what they draw of the rectangle, at
            // the picture's corner, of the atlas's frame that they were
            // drawn of, whose glyphs the atlas keeps until the GPU has
            // drawn the picture.
            let frame = last.map(|shown| shown.frame);
            let drawing = &mut self.drawing;
            let keep = |drawn: &[&[Item]], of: Rect| {
                let drawing = drawing.as_mut()?;
                let mut items = Vec::new();
                items.push(Item::PushGroup {
                    from: of,
                    to: Rect { x: 0, y: 0, ..of },
                    opacity: 1.0,
                });
                for part in drawn {
                    items.extend_from_slice(part);
                }
                items.push(Item::PopGroup);
                let list = DisplayList {
                    background: Color::CLEAR,
                    items,
                    frame: frame?,
                };
                drawing
                    .renderer
                    .make_picture(&list, of.width, of.height)
                    .unwrap_or_else(|error| {
                        eprintln!("lokyr: {error}");
                        None
                    })
            };
            state.pane_motions.begin(&shown, motion_now, reduced, keep);
            // The pictures of those that went go.
            if let Some(drawing) = &mut self.drawing {
                for picture in state.pane_motions.let_go() {
                    drawing.renderer.drop_picture(picture);
                }
            }
        }
        // The panes of the splits that slide since, or no more, show in
        // the rooms that they take now.
        let placed = state.cards.is_empty() != (cards || state.pane_motions.carded())
            && state
                .tiles
                .iter()
                .zip(&split_rooms)
                .all(|(&(pane, tile), &(_, room))| {
                    let slid = state.pane_motions.slid(pane, motion_now);
                    tile == slid.map_or(room, |slid| slid.room)
                });
        let views = if placed {
            views
        } else {
            self.place_panes(platform, window, size, motion_now)
        };
        // The room of the splits' panes, all of them.
        let splits_room = pane_motion::bounds(&split_rooms);
        // The rooms of the panes' cards, of a tab that shows them.
        let card_rooms = self
            .windows
            .get(&window)
            .map_or_default(|state| state.cards.clone());
        // The rooms of the panes whose agents wait, in a tab of several.
        let waiting: Vec<(PaneId, Rect)> = if views.len() > 1 {
            views
                .iter()
                .filter(|view| {
                    self.workspace
                        .pane(view.pane)
                        .and_then(Pane::agent)
                        .and_then(workspace::Agent::state)
                        == Some(lokyr_kernel::plugins::host::AgentState::Waiting)
                })
                .map(|view| (view.pane, view.rect))
                .collect()
        } else {
            Vec::new()
        };
        // The rooms of the panes that take the window's broadcast of the
        // typed input, but those left out and those whose programs ended.
        let broadcasting: Vec<(PaneId, Rect)> = views
            .iter()
            .filter(|view| self.takes_broadcast(view.pane))
            .map(|view| (view.pane, view.rect))
            .collect();
        let Some(state) = self.windows.get_mut(&window) else {
            return;
        };
        // The pane with the keyboard, or the one zoomed over it.
        let focused = self.workspace.active_pane(state.window);
        // The split pane under a floating one with the keyboard, whose
        // output the window's title looks at.
        let split = self
            .workspace
            .split_pane(state.window)
            .map(Pane::id)
            .filter(|&split| Some(split) != focused);
        let Some(&PaneView {
            pane: active,
            rect,
            grid,
        }) = views
            .iter()
            .find(|view| Some(view.pane) == focused)
            .or_else(|| views.first())
        else {
            return;
        };
        let at = |pixels: i32| u32::try_from(pixels).unwrap_or(0);
        let (left, top) = (at(rect.x), at(rect.y));
        // Each pane's terminal takes its grid with its program's signal, at
        // the resizes' pace, and the others' output shows in this frame too;
        // tmux learns the room of its window that the active tab shows.
        let mut due = state
            .tmux_room
            .take()
            .and_then(|(tab, cells)| self.workspace.tell_tmux_size(&tab, cells, now));
        // When the first of the animated images that the panes show has
        // another frame.
        let mut images_due: Option<Instant> = None;
        let mut others = false;
        let mut split_output = false;
        // The panes other than the split pane and the one with the keyboard
        // whose output this frame shows, of a program found in their
        // foreground, looked at after it.
        let mut programs_output = Vec::new();
        // Where the panes' cursors show, for the tree of a client that
        // asked for one.
        let asked = platform.accessibility_asked(window);
        let mut cursors = Vec::new();
        // The block's prompt rows pinned at each view's top, as a plugin
        // asks, and a blank row before the prompts of every pane, those
        // that no window shows too, so that their commands' blocks have it
        // as they show.
        let looks = self.plugins.block_looks();
        let sticky = looks.prompt_rows;
        let while_running = match looks.header_while_running {
            HeaderWhileRunning::Auto => StickyWhileRunning::Auto,
            HeaderWhileRunning::Always => StickyWhileRunning::Always,
            HeaderWhileRunning::Never => StickyWhileRunning::Never,
        };
        for pane in self.workspace.panes_mut() {
            pane.set_block_spacing(looks.spacing);
        }
        for view in &views {
            let Some(pane) = self.workspace.pane_mut(view.pane) else {
                continue;
            };
            let told = pane.resize(view.grid, now);
            // A frame shows its screen as the wait for its program's drawing
            // at a new size ends.
            let told = match (told, pane.answer_due()) {
                (Some(told), Some(answer)) => Some(told.min(answer)),
                (told, answer) => told.or(answer),
            };
            due = match (due, told) {
                (Some(due), Some(told)) => Some(std::cmp::min(due, told)),
                (due, told) => due.or(told),
            };
            if view.pane != active {
                pane.set_sticky_prompts(sticky);
                pane.set_sticky_while_running(while_running);
                pane.set_tells_line(tells_lines);
                let share = pane.snapshot().fraction();
                let updated = pane.update();
                images_due = sooner(images_due, pane.images_due());
                viewports.extend(pane.viewport_changed().map(|now| (view.pane, now)));
                lines.extend(pane.line_changed().map(|line| (view.pane, line)));
                others |= updated;
                split_output |= updated && Some(view.pane) == split;
                if updated && Some(view.pane) != split && pane.runs_program() {
                    programs_output.push(view.pane);
                }
                self.pointer_text_changed |=
                    updated && text_changed_under(self.pointer_told, view.pane, pane);
                self.pointer_shifted |= shifted_under(self.pointer_told, view.pane, pane, share);
                if asked {
                    cursors.push(access::tree_cursor(pane));
                }
            }
        }
        let Some(pane) = self.workspace.pane_mut(active) else {
            return;
        };
        // A resize that changes the grid of the pane with the keyboard shows
        // its size, a moment; the keyboard moved to a pane of another size
        // shows none.
        let drawn = (active, (grid.columns, grid.rows));
        let resized = state
            .grid_drawn
            .is_some_and(|(pane, size)| pane == active && size != drawn.1);
        state.grid_drawn = Some(drawn);
        if resized {
            state.size_label = Some(now + size_label::HOLD);
        }
        // Output starts the cursor blinking again, on, as a key does.
        pane.set_sticky_prompts(sticky);
        pane.set_sticky_while_running(while_running);
        pane.set_tells_line(tells_lines);
        let share = pane.snapshot().fraction();
        let output = pane.update();
        images_due = sooner(images_due, pane.images_due());
        self.pointer_shifted |= shifted_under(self.pointer_told, active, pane, share);
        viewports.extend(pane.viewport_changed().map(|now| (active, now)));
        lines.extend(pane.line_changed().map(|line| (active, line)));
        if tells_viewports {
            for (pane, viewport) in viewports {
                self.plugins.post(plugins::Event::ViewportChanged {
                    pane: plugins::host::PaneId(pane.get()),
                    viewport,
                });
            }
        }
        for (pane, line) in lines {
            self.plugins.post(plugins::Event::LineChanged {
                pane: plugins::host::PaneId(pane.get()),
                line,
            });
        }
        self.pointer_text_changed |= output && text_changed_under(self.pointer_told, active, pane);
        if output {
            suggestions::settle_typed(state, pane);
            suggestions::settle_hidden(state, pane);
        }
        let copied = started.map(|_| Instant::now());
        if output {
            state.blink.restart(now);
        }
        // The panes' screens or cursors, or the keyboard's pane, changed:
        // the window's accessibility tree goes within its rate, once a
        // client asked.
        if asked {
            cursors.push(access::tree_cursor(pane));
            cursors.sort_unstable();
        }
        if asked
            && (output
                || others
                || state.access_focus != focused
                || cursors != state.access_cursors
                || state.views_changed)
        {
            state.access_changed = true;
            if self.access_timer.is_none() {
                self.access_timer = Some(platform.start_timer(now + access::RATE));
            }
        }
        // The press that this frame shows, which the latency's bench
        // measures as the frame shows.
        let shown_key = match &mut self.latency_bench {
            Some(bench) if output && bench.window == Some(window) => {
                bench.typed_at = None;
                let handled = bench.handled.take();
                bench.pending.take().map(|time| {
                    (
                        (time, handled.unwrap_or(time)),
                        (Arc::clone(&bench.samples), Arc::clone(&bench.phases)),
                    )
                })
            }
            _ => None,
        };
        // The pointer's moves without a button wake the app only for a
        // program that asked for them all.
        let moves = pointer_moves
            || pane
                .shown_modes()
                .is_some_and(|modes| modes.mouse_tracking == MouseTracking::AnyEvent);
        if moves != state.mouse_moves {
            platform.track_mouse_moves(window, moves);
            state.mouse_moves = moves;
        }
        // The pointer is the text's I-beam, as the text selects; the arrow
        // over a program that takes the mouse's clicks.
        let takes_clicks = !pane.is_kept()
            && pane
                .shown_modes()
                .is_some_and(|modes| modes.mouse_tracking != MouseTracking::None);
        let pointer = if takes_clicks {
            PointerShape::Arrow
        } else {
            PointerShape::Text
        };
        if pointer != state.pointer {
            platform.set_pointer_shape(window, pointer);
            state.pointer = pointer;
        }
        // A render took a field's composition away, or set its text: the
        // input method forgets it.
        if std::mem::take(&mut state.composition_dropped) {
            platform.end_composition(window);
        }
        // The input method's candidates go at the cursor's cell, or at the
        // composition's start, which can be left of it, near the right edge;
        // at the field with the keyboard's focus, if a slot's view has it.
        let snapshot = pane.snapshot();
        let field_area = match state.focus.target() {
            Target::Node { panel, node } => state
                .chrome
                .iter()
                .find(|view| view.id == panel)
                .and_then(|view| {
                    let frame = view.frame?;
                    let area = view
                        .surface
                        .text_area(node, &mut self.drawing.as_mut()?.font)?;
                    Some((area.x + frame.x, area.y + frame.y, area.width, area.height))
                }),
            Target::Pane => None,
        };
        let at = snapshot.cursor().position;
        let (column, row) = state
            .preedit
            .as_ref()
            .and_then(|preedit| cells::composition_start(snapshot, preedit, snapshot.cols()))
            .map_or((at.x, at.y), |(row, column)| (column, row));
        let (width, height) = (f64::from(grid.cell_width), f64::from(grid.cell_height));
        // The rows a share of a row up, as the view is scrolled by points.
        let up = f64::from(cells::rows_up(snapshot, u32::from(grid.cell_height)));
        let (x, y, width, height) = field_area.map_or(
            (
                f64::from(left) + f64::from(column) * width,
                f64::from(top) + f64::from(row) * height - up,
                width,
                height,
            ),
            |(x, y, width, height)| {
                (
                    f64::from(x),
                    f64::from(y),
                    f64::from(width),
                    f64::from(height),
                )
            },
        );
        platform.set_text_area(
            window,
            Point {
                x: x / size.scale,
                y: y / size.scale,
            },
            Size {
                width: width / size.scale,
                height: height / size.scale,
            },
        );
        // A translucent window's background is the terminal's default
        // background, under the whole window, the titlebar too, which the
        // frame draws, and follows it, as the theme, the program or reverse
        // video change it; the platform's backdrop, clear, blurs what is
        // behind.
        let background = cells::background(pane.snapshot());
        let foreground = cells::foreground(pane.snapshot());
        let sent = state.backdrop;
        let backdrop = self.backdrop(window);
        if backdrop != sent {
            platform.set_translucent(window, backdrop);
            if let Some(state) = self.windows.get_mut(&window) {
                state.backdrop = backdrop;
            }
        }
        // The image over that background, once its file is read.
        let pixels = (size.pixels.width, size.pixels.height);
        let wallpaper = self.wallpaper_of(&*platform, window, pixels, size.scale);
        // The title reads over the background, as the window takes the
        // appearance of its background where it is not the app's.
        let own = appearance_over(background, platform.appearance());
        if let Some(state) = self.windows.get_mut(&window)
            && state.own_appearance != Some(own)
        {
            platform.set_window_appearance(window, own);
            state.own_appearance = Some(own);
        }
        self.refresh_title(platform, window, output || split_output);
        // What a pane's program wrote as it left, or its shell after it,
        // may have come after the look at its output and before this
        // frame's copy of its screen, which lets its session wake the main
        // thread again: of no wake of its own, nothing else looks at a pane
        // that is not the split pane until its next output. Some
        // microseconds a pane, while a program runs there.
        for pane in programs_output {
            self.look_at_tab_place(pane);
            self.workspace.look_at_headers(&[pane]);
        }
        if resized {
            self.label_at(platform, now + size_label::HOLD);
        }
        if output && self.windows.get(&window).is_some_and(|state| state.focused) {
            self.settle_secure_input_as_looked(platform);
        }
        if let Some(due) = due {
            self.pace_at(platform, due);
        }
        // The menus' items as the focused pane's frame has it, or of no
        // pane, as of a window that shows the settings tab.
        let focused = self.windows.get(&window).filter(|state| state.focused);
        let context = focused.and_then(|state| match self.workspace.focused(state.window) {
            Some(_) => self.workspace.pane(active).map(|pane| {
                let mut context = menu_context(pane.snapshot(), pane.read_only());
                super::input::hold_selected_blocks(&self.plugins, pane, &mut context);
                super::hold_prompt(pane, &mut context);
                if state.suggestion.is_some() {
                    context.hold(suggestions::CONTEXT);
                }
                context
            }),
            None => Some(lokyr_kernel::keymap::Context::new(Vec::<&str>::new())),
        });
        let read_only = focused
            .and_then(|state| self.workspace.focused(state.window))
            .is_some_and(Pane::read_only);
        if let Some(context) = context {
            self.settle_menu(platform, &context, Some(active));
            self.settle_host_item(platform);
            self.settle_tmux_items(platform);
            self.settle_read_only(platform, read_only);
        }
        let shown_cursor = self.cursor(platform, window, Instant::now());
        let (blink_shown, text_blink) = self.text_blink(platform, window, Instant::now());
        let text = self.config.text;
        let look = TextLook {
            config: text,
            blink_shown,
            minimum_contrast: self.config.theme.minimum_contrast.value(),
            cursor_guide: None,
            annotation: self.variant(platform, window).tokens.get("annotation"),
        };
        // The cursor guide, of the pane that has the keyboard alone.
        let guided = TextLook {
            cursor_guide: self
                .cursor_guide
                .then(|| self.variant(platform, window).tokens.get("cursor.guide"))
                .flatten(),
            ..look
        };
        let config = self.config.cursor;
        let movement = config.movement;
        let selection_colors = self.variant(platform, window).selection;
        let match_colors = self.variant(platform, window).match_colors();
        let label_colors = self.variant(platform, window).label_colors();
        // The theme's own background, which the cards of the panes that
        // have not the keyboard take toward the gap.
        let theme_background = {
            let of = self.variant(platform, window).colors.background;
            Color::from_rgb8(of.r, of.g, of.b)
        };
        let colors = (selection_colors, match_colors);
        let dark = platform.appearance() == Appearance::Dark;
        // The chrome of the window's own appearance, as its title is, and
        // the terminal's colors of the pane's own, which a program, reverse
        // video or a man page's window change.
        let chrome_dark = own.map_or(dark, |own| own == Appearance::Dark);
        // The window's opacity, of 1 while it shows opaque.
        let opacity = if backdrop.is_some() {
            self.config.window.background_opacity.value()
        } else {
            1.0
        };
        let chrome_look = (chrome_dark, background, foreground, opacity);
        // The views' scroll indicators show always where the system shows
        // its scroll bars so, else while their views scroll.
        let always_indicators = !platform.scrollers().overlay;
        let headroom = platform.screen_headroom(window);
        // The padding at the cells' left that the gutter takes, if it shows.
        let gutter = self
            .config
            .window
            .gutter
            .then(|| self.padding(size.scale).0);
        // The panes' scroll bars, as the config and the system show them,
        // over the padding at each pane's right too, or past it, in their
        // own room, where they show always.
        let bar_mode = self.bar_mode(platform);
        let (padding_x, bar_room) = (
            self.padding(size.scale).0,
            self.bar_room(platform, size.scale),
        );
        let bar_padding = padding_x + bar_room;
        let (Some(drawing), Some(state)) = (self.drawing.as_mut(), self.windows.get_mut(&window))
        else {
            return;
        };
        let Some(pane) = self.workspace.pane(active) else {
            return;
        };
        if state.surface.is_none() || state.occluded {
            return;
        }
        // The glyphs of the frames that the GPU still draws, of any window,
        // stay in the atlas.
        let oldest = drawing.renderer.drawing_from();
        drawing.font.set_drawing(oldest);
        drawing.font.begin_frame();
        drawing.font.set_text(self.config.text);
        let cell = *drawing.font.cell();
        let cursor = shown_cursor.map(|(shape, _)| CursorLook {
            shape,
            thickness: config.thickness(&cell, size.scale as f32),
            length: config.length.value(),
        });
        // A cursor of a layer of its own, which blinks apart from the grid.
        let apart = state.cursor_layer.surface.is_some();
        let snapshot = pane.snapshot();
        let font = &mut drawing.font;
        let (x, y) = (
            i32::try_from(left).unwrap_or(i32::MAX),
            i32::try_from(top).unwrap_or(i32::MAX),
        );
        // The cursor of a pane of the layout under a floating pane's box
        // shows not, as the box hides its cell.
        let floating_ids: Vec<PaneId> =
            state.floating_rooms.iter().map(|&(pane, _)| pane).collect();
        // The panes of the splits that slide, each in the room that it
        // takes now, and those whose rooms are empty until they are there:
        // they draw apart, over the others, the one that a zoom shows
        // alone, or showed, over them all.
        let tiles = state.tiles.clone();
        let sliding = {
            let last = state.pane_motions.over();
            let mut sliding: Vec<Sliding> = tiles
                .iter()
                .filter_map(|&(pane, tile)| {
                    let slid = state.pane_motions.slid(pane, motion_now);
                    let empty = state.pane_motions.lands(pane);
                    (slid.is_some() || empty).then(|| Sliding {
                        pane,
                        tile,
                        shows: slid.unwrap_or(Transform::filling(tile)),
                        empty,
                    })
                })
                .collect();
            sliding.sort_by_key(|slide| Some(slide.pane) == last);
            sliding
        };
        let slides = |pane: PaneId| sliding.iter().any(|slide| slide.pane == pane);
        let layered = |pane: PaneId| floating_ids.contains(&pane) || slides(pane);
        // Each floating pane's box within its border, a point wide, which
        // what spans the pane's room keeps inside.
        let border = size.scale.round().max(1.0) as u32;
        let floating_boxes: Vec<(PaneId, Rect)> = state
            .floating_rooms
            .iter()
            .map(|&(pane, room)| {
                let outer = room.outer;
                (
                    pane,
                    Rect {
                        x: outer.x + i32::try_from(border).unwrap_or(0),
                        width: outer.width.saturating_sub(2 * border),
                        ..outer
                    },
                )
            })
            .collect();
        // Nor the cursor under a panel, as the palette, a find bar, a menu
        // or a card, which the frame draws under the cursor's layer.
        let cursor = cursor.filter(|_| {
            let at = snapshot.cursor().position;
            let cell_x = x + i32::from(at.x) * cell.width as i32;
            let cell_y = y + i32::from(at.y) * cell.height as i32;
            let shown = Rect {
                x: cell_x,
                y: cell_y,
                width: cell.width,
                height: cell.height,
            };
            if state.panels.covers(shown, None) {
                return false;
            }
            // Nor a pane's that animates, whose layer would show it whole,
            // in its place at rest.
            if state.pane_motions.moves(active) {
                return false;
            }
            // A floating pane's under the boxes in front of it alone, as a
            // popup that waits for the keyboard comes in front of the one
            // that keeps it; a split pane's under any. Those that go count
            // until they are gone, each over the pane that it showed right
            // over, or over the splits alone.
            let in_front = state
                .floating_rooms
                .iter()
                .position(|&(pane, _)| pane == active)
                .map_or(0, |at| at + 1);
            let front = &state.floating_rooms[in_front..];
            let covers = |outer: Rect| {
                cell_x + cell.width as i32 > outer.x
                    && cell_x < outer.x + outer.width as i32
                    && cell_y + cell.height as i32 > outer.y
                    && cell_y < outer.y + outer.height as i32
            };
            let over_it = |over: Option<PaneId>| match over {
                None => in_front == 0,
                Some(under) => under == active || front.iter().any(|&(pane, _)| pane == under),
            };
            !front.iter().any(|(_, room)| covers(room.outer))
                && !state
                    .pane_motions
                    .going()
                    .any(|(outer, over)| over_it(over) && covers(outer))
        });
        let selected = snapshot.selection();
        let contains =
            |column: u16, row: u16| selected.is_some_and(|shown| shown.contains(column, row));
        let selection = selected.map(|_| cells::Selection {
            colors: selection_colors,
            contains: &contains,
        });
        // The layout finds the glyphs that the atlas lacks, which the font
        // draws together, on its threads, for a part of the frame's time at
        // most, and is done again with them; the cells of those left show
        // empty until the frames after draw them.
        let grid_cursor = cursor.filter(|_| !apart);
        // Each pane's grid's corner, for the pointer's areas over it.
        let pointed: Vec<(PaneId, (i32, i32))> = views
            .iter()
            .map(|view| {
                let corner = if view.pane == active {
                    (x, y)
                } else {
                    (view.rect.x, view.rect.y)
                };
                (view.pane, corner)
            })
            .collect();
        // The other panes, each at its room's corner.
        let others: Vec<(&Pane, (i32, i32))> = views
            .iter()
            .filter(|view| view.pane != active)
            .filter_map(|view| Some((self.workspace.pane(view.pane)?, (view.rect.x, view.rect.y))))
            .collect();
        let hollow = CursorLook {
            shape: CursorShape::Hollow,
            thickness: config.thickness(&cell, size.scale as f32),
            length: config.length.value(),
        };
        // Each pane's rows, a share of a row up while its view is scrolled
        // by points, within the band of its grid's rows across its room,
        // its paddings too, and the room of its scroll bar at its right
        // where the bars show always; a floating pane's across its box,
        // within its border, whatever the padding.
        let pad = i32::try_from(padding_x).unwrap_or(0);
        let across_of = |pane: PaneId, x: i32, width: u32| {
            if let Some(&(_, inner)) = floating_boxes.iter().find(|(of, _)| *of == pane) {
                return (inner.x, inner.width);
            }
            (x - pad, width + 2 * padding_x + bar_room)
        };
        let width = |pane: PaneId| {
            views
                .iter()
                .find(|view| view.pane == pane)
                .map_or(0, |view| view.rect.width)
        };
        let room = |pane: PaneId| {
            views
                .iter()
                .find(|view| view.pane == pane)
                .map(|view| view.rect)
        };
        let rows_of = |snapshot: &lokyr_vt_core::terminal::Snapshot, at: (i32, i32), pane| {
            let rows = cells::rows_at(snapshot, &cell, at, across_of(pane, at.0, width(pane)));
            // A pane whose cells reach past its room, as one of tmux's of
            // a window larger than the room, keeps within it.
            match room(pane) {
                Some(room)
                    if u32::from(snapshot.cols()) * cell.width > room.width
                        || u32::from(snapshot.rows()) * cell.height > room.height =>
                {
                    let band = rows.clip.unwrap_or(room);
                    cells::Rows {
                        clip: Some(meet(band, room).unwrap_or(Rect {
                            width: 0,
                            height: 0,
                            ..room
                        })),
                        ..rows
                    }
                }
                _ => rows,
            }
        };
        let rows = rows_of(snapshot, (x, y), active);
        let others_drawn: Vec<(&Pane, (i32, i32))> = others
            .iter()
            .map(|&(pane, at)| (pane, rows_of(pane.snapshot(), at, pane.id()).corner(at)))
            .collect();
        // How much the panes that have not the keyboard fade, as the plugins
        // ask.
        let dim = self.plugins.inactive_dim();
        font.collect_missing(GLYPHS_BUDGET.0, GLYPHS_BUDGET.1);
        let mut batch = cells::cells_with(
            snapshot,
            &cell,
            rows.corner((x, y)),
            selection.as_ref(),
            grid_cursor,
            guided,
            font,
        );
        let mut other_batches = other_cells(&others_drawn, &cell, colors, hollow, look, dim, font);
        if font.draw_pending() {
            batch = cells::cells_with(
                snapshot,
                &cell,
                rows.corner((x, y)),
                selection.as_ref(),
                grid_cursor,
                guided,
                font,
            );
            other_batches = other_cells(&others_drawn, &cell, colors, hollow, look, dim, font);
        }
        // The theme's tokens of the window's look, which its chrome takes.
        if state
            .chrome_tokens
            .as_ref()
            .is_none_or(|(kept, _)| *kept != chrome_look)
        {
            state.chrome_tokens = Some((chrome_look, chrome_tokens(&self.theme, chrome_look)));
        }
        // A search's matches over the cells, and the plugins' decorations
        // over the text and their labels, under the composition.
        cells::highlight(&mut batch, snapshot, match_colors);
        cells::decorate(&mut batch, snapshot, &cell);
        cells::annotate(&mut batch, snapshot, &cell, look.annotation);
        cells::labels(&mut batch, snapshot, &cell, label_colors, font);
        // The line suggested for the one typed at the prompt, after the
        // cursor, and the key that takes it.
        let (suggested, key_caps) = self
            .plugins
            .subscribes(plugins::LINE_CHANGED)
            .then(|| suggestions::shown(&self.plugins, state, pane))
            .flatten()
            .and_then(|shown| {
                let writer = platform.shortcut_writer();
                let keys = shown
                    .key_cap
                    .then(|| suggestions::keys(&self.keymap, super::TAKE_SUGGESTION, writer))
                    .flatten();
                let (_, tokens) = state.chrome_tokens.as_ref()?;
                suggestions::draw(
                    (&mut batch, snapshot),
                    (active, &shown, keys.as_deref()),
                    rows.corner((x, y)),
                    text.faint_opacity.value(),
                    (tokens, size.scale as f32, chrome_dark),
                    font,
                )
            })
            .unzip();
        let key_caps = key_caps.unwrap_or_default();
        // A client of accessibility reads the line as it comes and goes.
        let line = |shown: &Option<suggestions::Shown>| {
            shown.as_ref().map(|shown| (shown.pane, shown.line.clone()))
        };
        if asked && line(&suggested) != line(&state.suggestion) {
            state.access_changed = true;
            if self.access_timer.is_none() {
                self.access_timer = Some(platform.start_timer(now + access::RATE));
            }
        }
        state.suggestion = suggested;
        if let Some(preedit) = &state.preedit {
            cells::preedit(&mut batch, snapshot, &cell, preedit, font);
        }
        // While the pane with the keyboard hides what is typed, as at a
        // password's prompt, its cursor shows a lock in place of its shape,
        // as its window has the focus, unless a plugin holds the cursor, as
        // the copy mode does.
        let locked = state.focused
            && !self
                .plugins
                .holds_cursor(lokyr_kernel::plugins::host::PaneId(active.get()))
            && pane.hides_input();
        state.cursor_locked = locked;
        if locked {
            cells::lock_cursor(&mut batch, &cell, font);
        }
        let cursor_cells = cursor.filter(|_| apart).and_then(|look| {
            let mut apart =
                cells::cursor_cells(&batch, snapshot, look, &cell, state.preedit.as_ref())?;
            if locked {
                cells::lock_cursor(&mut apart.2, &cell, font);
            }
            Some(apart)
        });
        // The text that blinks, which its layer shows, as the grid hides it.
        let preedit = state.preedit.as_ref();
        let text_cells = text_blink
            .filter(|_| state.text_layer.surface.is_some())
            .and_then(|_| {
                cells::blinking_cells(snapshot, &cell, selection.as_ref(), look, preedit, font)
            });
        // A translucent window's background, of its opacity, which the cells
        // leave showing, and the titlebar too, unless the config keeps it
        // opaque: past a sidebar, which runs through it, its view's own.
        let laid_out = started.map(|_| Instant::now());
        let opacity = chrome_look.3;
        let sidebar = chrome::has_tab_bar(&state.chrome)
            && matches!(
                chrome::tab_bar_place(&state.chrome, &self.plugins),
                BarPlace::Sidebar { .. }
            );
        let past = chrome::column_edge(&state.chrome, &self.plugins, size.scale)
            .filter(|_| sidebar)
            .map_or(0, |(_, _, zone)| {
                (zone.x + zone.width / 2.0).max(0.0) as u32
            });
        let opaque_bar = backdrop.is_some() && self.config.window.opaque_titlebar;
        let mut items: Vec<Item> = opaque_bar
            .then(|| bar_item(size, background, past))
            .flatten()
            .into_iter()
            .collect();
        // The panes' cells and their inline images: those under the cells'
        // backgrounds, the backgrounds, those under the text, the text, and
        // those over it after every pane's, each within its pane, and
        // within its rows' band while they draw a share of a row up.
        let mut over_text = Vec::new();
        let mut floating_drawn: Vec<(PaneId, Vec<Item>, Vec<Item>)> = Vec::new();
        {
            let renderer = &mut drawing.renderer;
            let has_images = !snapshot.images().is_empty()
                || others
                    .iter()
                    .any(|(pane, _)| !pane.snapshot().images().is_empty());
            if has_images || !self.inline_images.is_empty() {
                self.inline_images.show_in(showing(&self.workspace));
            }
            let cell_size = (cell.width, cell.height);
            let shown = std::iter::once((snapshot, (x, y), (grid.columns, grid.rows), rows)).chain(
                others.iter().map(|(pane, corner)| {
                    let size = pane.grid();
                    let snapshot = pane.snapshot();
                    let rows = rows_of(snapshot, *corner, pane.id());
                    (snapshot, *corner, (size.columns, size.rows), rows)
                }),
            );
            let mut key_caps = Some(key_caps);
            let batches = std::iter::once(batch).chain(other_batches);
            let ids = std::iter::once(active).chain(others.iter().map(|(pane, _)| pane.id()));
            for (((snapshot, corner, size, rows), batch), id) in shown.zip(batches).zip(ids) {
                let layers = self.inline_images.items(
                    renderer,
                    &*platform,
                    snapshot.images(),
                    super::inline_images::Grid {
                        pane: id.get(),
                        corner,
                        up: rows.up,
                        cell: cell_size,
                        size,
                    },
                    now,
                );
                let mut drawn = layers.below;
                if layers.under.is_empty() {
                    drawn.push(Item::Cells(batch));
                } else {
                    let (backgrounds, text) = backgrounds_apart(batch);
                    drawn.push(Item::Cells(backgrounds));
                    drawn.extend(layers.under);
                    drawn.push(Item::Cells(text));
                }
                // The first pane is the one with the keyboard.
                drawn.extend(key_caps.take().unwrap_or_default());
                // A floating pane's, over the layout's, in its own layer,
                // and one's that slides.
                if layered(id) {
                    floating_drawn.push((id, rows.clipped(drawn), rows.clipped(layers.over)));
                    continue;
                }
                items.extend(rows.clipped(drawn));
                over_text.extend(rows.clipped(layers.over));
            }
            self.inline_images.let_go(renderer, now);
        }
        items.extend(over_text);
        let bars = super::scrollbars::settle(
            &self.workspace,
            state,
            bar_mode,
            (size.scale, bar_padding),
            (now, reduced),
        );
        // The slots' views over the panes.
        let Some((_, tokens)) = state.chrome_tokens.as_ref() else {
            return;
        };
        // The panes' cards: their boxes under all that the panes draw, the
        // card of the pane with the keyboard of its own background, the
        // others' toward the gap where they show the theme's, and the gap's
        // color round them, which takes their corners' place over it; their
        // rims brighter along their top and bottom edges in the dark.
        let card_look = lokyr_ui_core::cards::Look {
            gap: tokens
                .get("pane.gap")
                .map_or(background.with_alpha(opacity), |gap| {
                    gap.with_alpha(gap.alpha * opacity)
                }),
            border: tokens.get("pane.card.border").unwrap_or(Color::CLEAR),
            focused_border: tokens.get("pane.card.focus").unwrap_or(Color::CLEAR),
            outline: tokens.get("pane.card.outline").unwrap_or(Color::CLEAR),
            shadow: tokens.get("shadow").unwrap_or(Color::CLEAR),
            sides: if chrome_dark {
                lokyr_ui_core::cards::SIDES
            } else {
                1.0
            },
            knockout: opacity < 1.0,
        };
        let inactive = tokens.get("pane.card.bg.inactive");
        let carded: Vec<(PaneId, lokyr_ui_core::cards::Card)> = card_rooms
            .iter()
            .filter_map(|&(pane, room)| {
                let focused = pane == active;
                let own = if focused {
                    background
                } else {
                    cells::background(self.workspace.pane(pane)?.snapshot())
                };
                let fill = match inactive {
                    Some(inactive) if !focused && own == theme_background => inactive,
                    _ => own,
                };
                let card = lokyr_ui_core::cards::Card {
                    room,
                    fill: fill.with_alpha(fill.alpha * opacity),
                    focused,
                };
                Some((pane, card))
            })
            .collect();
        let cards: Vec<lokyr_ui_core::cards::Card> = carded.iter().map(|&(_, card)| card).collect();
        // Those of the panes at rest, as one that slides draws its own.
        let resting: Vec<lokyr_ui_core::cards::Card> = carded
            .iter()
            .filter(|(pane, _)| !slides(*pane))
            .map(|&(_, card)| card)
            .collect();
        // The background's image over the window's background, or over each
        // card's, under all that the panes draw and under an opaque
        // titlebar.
        let mut beneath: Vec<Item> = Vec::new();
        if !resting.is_empty() {
            beneath.push(lokyr_ui_core::cards::boxes(&resting, card_look, size.scale));
        }
        if let Some(image) = &wallpaper {
            if cards.is_empty() {
                beneath.extend(image.over(Rect {
                    x: 0,
                    y: 0,
                    width: size.pixels.width,
                    height: size.pixels.height,
                }));
            } else {
                beneath.extend(resting.iter().filter_map(|card| image.over(card.room)));
            }
        }
        items.splice(0..0, beneath);
        // The commands' blocks as the plugins ask: a failed one's tint and
        // their dividers across each pane, its paddings too, then the marks
        // of the panes' gutters, in their paddings at the cells' left, along
        // the blocks where asked; each faded as its pane's cells are.
        let looks = self.plugins.block_looks();
        let faded = |dim: f32| {
            move |mut shape: Shape| {
                shape.fill = shape.fill.with_alpha(shape.fill.alpha * (1.0 - dim));
                shape
            }
        };
        let shown = || {
            std::iter::once((active, snapshot, (x, y), width(active), 0.0)).chain(
                others.iter().map(move |(pane, at)| {
                    (pane.id(), pane.snapshot(), *at, width(pane.id()), dim)
                }),
            )
        };
        // A floating pane's go over its box, drawn with its cells.
        let mut floating_extras: std::collections::BTreeMap<PaneId, Vec<Item>> =
            std::collections::BTreeMap::new();
        for (pane, snapshot, at, width, dim) in shown() {
            let selected = self
                .plugins
                .selected_block(lokyr_kernel::plugins::host::PaneId(pane.get()));
            if !(looks.dividers || looks.failed_tint || selected.is_some()) {
                continue;
            }
            let items = if layered(pane) {
                floating_extras.entry(pane).or_default()
            } else {
                &mut items
            };
            // Within the pane and its paddings, as a selected block's
            // outline goes past the edges of the view that cut it, and of
            // its rows, a share of a row up as they draw.
            let across = across_of(pane, at.0, width);
            let blocks: Vec<Shape> = cells::block_shapes(
                snapshot,
                rows_of(snapshot, at, pane).corner(at).1,
                cell.height,
                across,
                size.scale,
                tokens,
                (looks, selected),
            )
            .into_iter()
            .map(faded(dim))
            .collect();
            if !blocks.is_empty() {
                items.push(Item::PushClip(Rect {
                    x: across.0,
                    y: at.1,
                    width: across.1,
                    height: u32::from(snapshot.rows()) * cell.height,
                }));
                items.push(Item::Shapes(blocks));
                items.push(Item::PopClip);
            }
        }
        // The marks of the rows drawn a share of a row up, within their
        // band, each pane's apart.
        let mut shapes: Vec<Shape> = Vec::new();
        if let Some(padding) = gutter {
            for (pane, snapshot, at, _, dim) in shown() {
                let rows = rows_of(snapshot, at, pane);
                let marks = cells::gutter_marks(
                    snapshot,
                    rows.corner(at),
                    (padding, cell.height),
                    size.scale,
                    tokens,
                    looks.bars,
                )
                .map(faded(dim));
                if layered(pane) {
                    let marks: Vec<Shape> = marks.collect();
                    if !marks.is_empty() {
                        floating_extras
                            .entry(pane)
                            .or_default()
                            .extend(rows.clipped(vec![Item::Shapes(marks)]));
                    }
                } else if rows.clip.is_none() {
                    shapes.extend(marks);
                } else {
                    let marks: Vec<Shape> = marks.collect();
                    if !marks.is_empty() {
                        items.extend(rows.clipped(vec![Item::Shapes(marks)]));
                    }
                }
            }
        }
        if !shapes.is_empty() {
            items.push(Item::Shapes(shapes));
        }
        // The prompt rows of the block at each view's top, pinned over its
        // first rows, their tints and their bars: a background that takes
        // the window's place under them, of its opacity, their cells, their
        // block's tint, selected or failed, the gutter's marks of their rows
        // and their block's bar, as the rows under them showed, and a line
        // under them.
        for (pane, snapshot, at, width, dim) in shown() {
            let Some(sticky) = snapshot.sticky() else {
                continue;
            };
            // Pushed up by their block's end, they move up with the rows by
            // the view's share of a row, within the rows' band; otherwise
            // they stay at the view's top.
            let rows = rows_of(snapshot, at, pane);
            let rows = if snapshot.sticky_pushed() {
                rows
            } else {
                cells::Rows::default()
            };
            let at = rows.corner(at);
            let mut pinned = Vec::new();
            let across = across_of(pane, at.0, width);
            let height = u32::from(sticky.rows()) * cell.height;
            let band = |y: i32, height: u32, fill: Color, knockout: bool| Shape {
                rect: Rect {
                    x: across.0,
                    y,
                    width: across.1,
                    height,
                },
                radius: 0.0,
                fill,
                border: 0.0,
                border_color: Color::CLEAR,
                shadow: None,
                arc: None,
                knockout,
                mark: None,
            };
            // Of its card's background, where it has one.
            let background = cells::background(snapshot);
            let under = card_rooms
                .iter()
                .find(|&&(of, _)| of == pane)
                .and_then(|&(_, room)| cards.iter().find(|card| card.room == room))
                .map_or(background.with_alpha(opacity), |card| card.fill);
            let under = band(at.1, height, under, true);
            // Of the background's image as the rows show it, which a
            // floating pane has none of.
            let image = wallpaper.as_ref().filter(|_| !floating_ids.contains(&pane));
            let image = image.and_then(|image| image.over(under.rect));
            pinned.push(Item::Shapes(vec![under]));
            pinned.extend(image);
            let mut batch = cells::cells_with(sticky, &cell, at, None, None, look, font);
            cells::fade(&mut batch, background, dim);
            pinned.push(Item::Cells(batch));
            let selected = self
                .plugins
                .selected_block(lokyr_kernel::plugins::host::PaneId(pane.get()));
            let tints = lokyr_kernel::plugins::host::BlockLooks {
                dividers: false,
                ..looks
            };
            let mut over: Vec<Shape> = cells::block_shapes(
                sticky,
                at.1,
                cell.height,
                across,
                size.scale,
                tokens,
                (tints, selected),
            )
            .into_iter()
            .map(faded(dim))
            .collect();
            if let Some(padding) = gutter {
                over.extend(
                    cells::gutter_marks(
                        sticky,
                        at,
                        (padding, cell.height),
                        size.scale,
                        tokens,
                        looks.bars,
                    )
                    .map(faded(dim)),
                );
            }
            if let Some(line) = tokens.get("blocks.divider") {
                // Casts from floats saturate.
                let thickness = (size.scale.round() as u32).clamp(1, cell.height);
                let below = at.1 + i32::try_from(height).unwrap_or(i32::MAX);
                over.push(faded(dim)(band(below, thickness, line, false)));
            }
            pinned.push(Item::Shapes(over));
            if layered(pane) {
                floating_extras
                    .entry(pane)
                    .or_default()
                    .extend(rows.clipped(pinned));
            } else {
                items.extend(rows.clipped(pinned));
            }
        }
        // A lock over the top right corner of each read-only pane's grid,
        // over its rows and under the slots' views.
        let badge_look = lokyr_ui_core::badge::Look {
            fill: tokens.get("panel.bg").unwrap_or(Color::CLEAR),
            border: tokens.get("panel.border").unwrap_or(Color::CLEAR),
            icon: tokens.get("text.secondary").unwrap_or(Color::CLEAR),
        };
        for view in &views {
            if !self.workspace.pane(view.pane).is_some_and(Pane::read_only) {
                continue;
            }
            let badge = lokyr_ui_core::badge::badge(
                view.rect,
                "lock",
                badge_look,
                font,
                (size.scale, chrome_dark),
            );
            if layered(view.pane) {
                floating_extras.entry(view.pane).or_default().extend(badge);
            } else {
                items.extend(badge);
            }
        }
        // A band across each gateway to tmux, of its session and its keys,
        // over its rows and under the slots' views.
        let band_look = lokyr_ui_core::gateway::Look {
            fill: tokens.get("panel.bg").unwrap_or(Color::CLEAR),
            border: tokens.get("panel.border").unwrap_or(Color::CLEAR),
            title: tokens.get("text").unwrap_or(Color::CLEAR),
            action: tokens.get("text.secondary").unwrap_or(Color::CLEAR),
            cap_fill: tokens.get("keycap.bg").unwrap_or(Color::CLEAR),
            cap_text: tokens.get("keycap.fg").unwrap_or(Color::CLEAR),
        };
        let (detach, end) = (self.texts.text("tmux-detach"), self.texts.text("tmux-end"));
        for view in &views {
            let Some(gateway) = self.workspace.pane(view.pane).and_then(Pane::gateway) else {
                continue;
            };
            let title = super::gateway::gateway_title(&self.texts, gateway);
            let keys = [("esc", detach.as_str()), ("X", end.as_str())];
            let band = lokyr_ui_core::gateway::band(
                view.rect,
                &lokyr_ui_core::gateway::Band {
                    title: &title,
                    keys: &keys,
                },
                band_look,
                font,
                (size.scale, chrome_dark),
            );
            if layered(view.pane) {
                floating_extras.entry(view.pane).or_default().extend(band);
            } else {
                items.extend(band);
            }
        }
        // The dividers between the panes, under the slots' views, of a tab
        // that shows no cards.
        // While panes slide, the lines along the rooms of those at rest,
        // as each that slides takes its own with it.
        let divider = tokens.get("pane.divider").filter(|_| cards.is_empty());
        let thickness = (DIVIDER * size.scale).round() as u32;
        if let Some(line) = divider {
            if sliding.is_empty() {
                items.extend(state.dividers.iter().map(|divider| Item::Rect {
                    rect: divider.line,
                    color: line,
                }));
            } else {
                let rest = tiles.iter().filter(|(pane, _)| !slides(*pane));
                items.extend(
                    rest.flat_map(|&(_, tile)| lines_along(tile, splits_room, thickness))
                        .map(|rect| Item::Rect { rect, color: line }),
                );
            }
        }
        // The panes' scroll bars, over their cells and under the slots'
        // views, a pane's that slides with it, a floating pane's over its
        // box, with its cells.
        let mut bar_shapes: Vec<Shape> = Vec::new();
        for bar in state.bars.iter().filter(|bar| !slides(bar.pane)) {
            let shapes = super::scrollbars::shapes(std::slice::from_ref(bar), tokens, size.scale);
            if shapes.is_empty() {
                continue;
            }
            if !floating_ids.contains(&bar.pane) {
                bar_shapes.extend(shapes);
            } else if let Some((.., over)) = floating_drawn
                .iter_mut()
                .find(|(pane, ..)| *pane == bar.pane)
            {
                over.push(Item::Shapes(shapes));
            }
        }
        if !bar_shapes.is_empty() {
            items.push(Item::Shapes(bar_shapes));
        }
        let width = (RING * size.scale).round().max(1.0) as u32;
        let rings = |rooms: &[(PaneId, Rect)], floating: bool, color: Option<Color>| -> Vec<Item> {
            let Some(color) = color else {
                return Vec::new();
            };
            rooms
                .iter()
                .filter(|(pane, _)| floating_ids.contains(pane) == floating && !slides(*pane))
                .flat_map(|&(_, room)| ring(room, width))
                .map(|rect| Item::Rect { rect, color })
                .collect()
        };
        // A ring round each pane of the layout that takes the window's
        // broadcast, and round each whose agent waits, over it: of a card,
        // along its edges, over its corners and its border, and over the
        // views of the panes too.
        let mut card_edges = Vec::new();
        if cards.is_empty() {
            items.extend(rings(&broadcasting, false, tokens.get("broadcast.ring")));
            items.extend(rings(&waiting, false, tokens.get("progress.paused")));
        } else {
            // The half of a card that a tab dragged over it lights up,
            // within its corners.
            if let (Some(half), Some(color)) = (lit, tokens.get("pane.drop")) {
                card_edges.push(Item::Rect { rect: half, color });
            }
            if !resting.is_empty() {
                card_edges.push(lokyr_ui_core::cards::edges(&resting, card_look, size.scale));
            }
            let along = |rooms: &[(PaneId, Rect)], color: Option<Color>| {
                let color = color?;
                let shapes: Vec<Shape> = card_rooms
                    .iter()
                    .filter(|(pane, _)| !slides(*pane))
                    .filter(|(pane, _)| rooms.iter().any(|(of, _)| of == pane))
                    .map(|&(_, room)| {
                        lokyr_ui_core::cards::border(room, width as f32, color, size.scale)
                    })
                    .collect();
                (!shapes.is_empty()).then_some(Item::Shapes(shapes))
            };
            card_edges.extend(along(&broadcasting, tokens.get("broadcast.ring")));
            card_edges.extend(along(&waiting, tokens.get("progress.paused")));
        }
        // The floating panes over the layout's, from the back to the front:
        // each its frame, of its header and title, its cells, the images
        // over its text, and its rings.
        // Where the floating panes start, under which the views of the
        // panes of the splits go.
        let floating_at = items.len();
        // The floating panes show as cards, of the plugins' own icons of
        // programs over the built-in ones.
        let floating_as_cards =
            self.plugins.pane_look() == lokyr_kernel::plugins::host::PaneLook::Cards;
        // Where each floating pane's drawings are, which the surface keeps
        // for the pane's going.
        let mut floating_runs: Vec<pane_motion::Run> = Vec::new();
        // The panes that go show still, each as its picture: those under
        // every pane that shows first, the others after the pane that each
        // showed over.
        // A floating pane's frame of `room`, a card's or not, its close
        // button as the pointer has it: under what the pane draws. Nothing
        // of a pane that is no more.
        let mut floating_frame = |items: &mut Vec<Item>,
                                  floating: PaneId,
                                  room: &lokyr_ui_core::floating::Room,
                                  (card, close): (bool, lokyr_ui_core::floating::Close)|
         -> bool {
            let Some(shown) = self.workspace.pane(floating) else {
                return false;
            };
            let fill = shown.snapshot().colors().background;
            if card {
                // A card that floats, of a card's header of its program's
                // icon, its title and its folder, of the label that the
                // workspace kept, of no look at the processes a frame.
                let label = shown.kept_label();
                let icon = self.plugins.program_icon(
                    label.program.as_deref(),
                    shown.agent().map(lokyr_kernel::workspace::Agent::name),
                );
                // Of what the program told, of no character that hides or
                // moves the text around it.
                let cleaned =
                    |text: &str| lokyr_kernel::plugins::text::cleaned(text, HEADER_TEXT, false);
                let title = label
                    .title
                    .as_deref()
                    .filter(|title| !title.trim().is_empty())
                    .or(label.program.as_deref())
                    .map_or_default(cleaned);
                let title = opened_by(shown, title);
                let folder = card_folder(label);
                let header = lokyr_ui_core::floating::Header {
                    icon: &icon,
                    title: &title,
                    folder: folder.as_deref(),
                };
                let secondary = tokens.get("text.secondary").unwrap_or(Color::CLEAR);
                let look = lokyr_ui_core::floating::CardLook {
                    fill: Color::from_rgb8(fill.r, fill.g, fill.b),
                    cards: card_look,
                    shadow: tokens.get("shadow"),
                    title: if floating == active {
                        tokens.get("text").unwrap_or(Color::CLEAR)
                    } else {
                        secondary
                    },
                    secondary,
                    close_lit: tokens.get("text").unwrap_or(Color::CLEAR),
                    close_hover: tokens.get("button.hover.bg").unwrap_or(Color::CLEAR),
                    close_pressed: tokens.get("button.pressed.bg").unwrap_or(Color::CLEAR),
                };
                items.extend(lokyr_ui_core::floating::card_frame(
                    room,
                    header,
                    look,
                    font,
                    (size.scale, floating == active),
                    (close, chrome_dark),
                ));
                return true;
            }
            let look = lokyr_ui_core::floating::Look {
                fill: Color::from_rgb8(fill.r, fill.g, fill.b),
                border: tokens.get("panel.border").unwrap_or(Color::CLEAR),
                separator: tokens.get("separator").unwrap_or(Color::CLEAR),
                shadow: tokens.get("shadow"),
                title: tokens
                    .get(if floating == active {
                        "text"
                    } else {
                        "text.secondary"
                    })
                    .unwrap_or(Color::CLEAR),
                close: tokens.get("text.secondary").unwrap_or(Color::CLEAR),
                close_lit: tokens.get("text").unwrap_or(Color::CLEAR),
                close_hover: tokens.get("button.hover.bg").unwrap_or(Color::CLEAR),
                close_pressed: tokens.get("button.pressed.bg").unwrap_or(Color::CLEAR),
            };
            let title = plain_header_title(shown);
            let glyph = |text: &cells::CellText<'_>| weighed(font, text);
            items.extend(lokyr_ui_core::floating::frame(
                room, &title, look, &cell, size.scale, close, glyph,
            ));
            true
        };
        // The frame of a pane that goes to its room in the splits, which
        // the pointer has not.
        let at_rest = lokyr_ui_core::floating::Close::Rest;
        state
            .pane_motions
            .leave(None, &mut items, motion_now, |items, pane, room, card| {
                floating_frame(items, pane, room, (card, at_rest))
            });
        for &(floating, room) in &state.floating_rooms {
            'drawn: {
                let Some(at) = floating_drawn
                    .iter()
                    .position(|(pane, ..)| *pane == floating)
                else {
                    break 'drawn;
                };
                let (_, drawn, over) = floating_drawn.swap_remove(at);
                let extras = floating_extras.remove(&floating).unwrap_or_default();
                // Its close button as the pointer has it: pressed while its
                // button is held over it, as it was pressed there.
                let pointed = state.floating_close_hover == Some(floating);
                let close = match state.floating_close_press {
                    Some(held) if held == floating && pointed => {
                        lokyr_ui_core::floating::Close::Pressed
                    }
                    None if pointed => lokyr_ui_core::floating::Close::Hovered,
                    _ => lokyr_ui_core::floating::Close::Rest,
                };
                // A pane whose box takes another room on its way shows its
                // frame of that room, and what it holds of its own size.
                let fills = state
                    .pane_motions
                    .transform(floating, motion_now)
                    .filter(|shows| shows.fills);
                let framed = fills.map_or(room, |shows| room.sized(shows.room));
                // Where its drawings start, a group of its transform while it
                // animates.
                let group_at = items.len();
                if !floating_frame(&mut items, floating, &framed, (floating_as_cards, close)) {
                    break 'drawn;
                }
                if let Some(shows) = fills {
                    // Its frame as drawn, or faded and small; then what it
                    // holds, from the box's corner, cut where the box ends.
                    // Its drawings are not as at rest: the surface keeps
                    // none of them for its going, and its rings show once
                    // it is in its place.
                    if let Some(group) = shows.frame(shadow) {
                        items.insert(group_at, group);
                        items.push(Item::PopGroup);
                    }
                    if let Some(group) = shows.held(room.held(), room.outer, room.inset()) {
                        items.push(group);
                        items.extend(drawn);
                        items.extend(extras);
                        items.extend(over);
                        items.push(Item::PopGroup);
                    }
                    break 'drawn;
                }
                let held_at = items.len();
                items.extend(drawn);
                items.extend(extras);
                items.extend(over);
                if floating_as_cards {
                    // Its rings along its rounded edges, as a card's.
                    for (rooms, token) in [
                        (&broadcasting, "broadcast.ring"),
                        (&waiting, "progress.paused"),
                    ] {
                        if let Some(color) = tokens.get(token)
                            && rooms.iter().any(|&(pane, _)| pane == floating)
                        {
                            items.push(Item::Shapes(vec![lokyr_ui_core::cards::border(
                                room.outer,
                                width as f32,
                                color,
                                size.scale,
                            )]));
                        }
                    }
                } else {
                    let own = [(floating, room.grid)];
                    if broadcasting.iter().any(|&(pane, _)| pane == floating) {
                        items.extend(rings(&own, true, tokens.get("broadcast.ring")));
                    }
                    if waiting.iter().any(|&(pane, _)| pane == floating) {
                        items.extend(rings(&own, true, tokens.get("progress.paused")));
                    }
                }
                let run = state.pane_motions.wrap(
                    &mut items,
                    group_at,
                    (floating, room.outer),
                    shadow,
                    motion_now,
                );
                floating_runs.push(pane_motion::Run {
                    pane: floating,
                    room,
                    card: floating_as_cards,
                    held: held_at + (run.start - group_at),
                    items: run,
                });
            }
            state.pane_motions.leave(
                Some(floating),
                &mut items,
                motion_now,
                |items, pane, room, card| floating_frame(items, pane, room, (card, at_rest)),
            );
        }
        // The half of a pane that a tab dragged over it lights up, of a tab
        // of no cards.
        if let (Some(half), Some(color)) =
            (lit.filter(|_| cards.is_empty()), tokens.get("pane.drop"))
        {
            items.push(Item::Rect { rect: half, color });
        }
        // The progresses' fills, which the window server draws where it
        // can, so that a value's change slides with no frame of the app's.
        let fills_apart = platform.draws_fills();
        let room = (size.pixels.width as f32, size.pixels.height as f32);
        // The progresses that something drawn over them covers, a node
        // dragged among its siblings, a panel or a tooltip, whose fills and
        // moving parts the frame draws under it, as the window server's
        // would show over it.
        let tooltips: Vec<Rect> = state
            .chrome
            .iter()
            .filter_map(|view| {
                let frame = view.frame?;
                view.surface.tooltip_rect(font, ((frame.x, frame.y), room))
            })
            .collect();
        for view in &mut state.chrome {
            view.surface.animations.always_indicators = always_indicators;
            view.surface.animate(now, reduced);
            view.surface.fills_apart = fills_apart;
            view.surface.covered = if fills_apart {
                chrome::covered(
                    view,
                    &state.panels,
                    &tooltips,
                    (tokens, &self.previews),
                    now,
                )
            } else {
                std::collections::BTreeSet::new()
            };
        }
        let focused_node = match state.focus.target() {
            Target::Node { panel, node } => Some((panel, node)),
            Target::Pane => None,
        };
        // The views of the panes of the splits, as a header's pill or a
        // find bar, under the floating panes where the tab shows some; the
        // others over them. One of a pane that slides draws with it.
        let floating = &state.floating_rooms;
        let of_splits = |pane: Option<PaneId>| {
            pane.is_some_and(|pane| floating.iter().all(|&(of, _)| of != pane))
        };
        let mut under = chrome::paint(
            &state.chrome,
            font,
            tokens,
            room,
            (chrome_dark, focused_node, now),
            (&self.pictures, &self.previews),
            |view| of_splits(view.pane()) && !view.pane().is_some_and(slides),
        );
        let mut painted = chrome::paint(
            &state.chrome,
            font,
            tokens,
            room,
            (chrome_dark, focused_node, now),
            (&self.pictures, &self.previews),
            // A floating pane that animates shows without its views, as a
            // find bar, until it is in its place, as they draw over it
            // whole.
            |view| {
                !of_splits(view.pane())
                    && !view
                        .pane()
                        .is_some_and(|pane| state.pane_motions.moves(pane))
            },
        );
        // Under an opaque titlebar, the chrome in its band goes over it, of
        // its colors' own opacity, rather than knocking it out to the
        // window's.
        let opaque_band = match bar_item(size, background, past) {
            Some(Item::Rect { rect: band, .. }) if opaque_bar => Some(band),
            _ => None,
        };
        if let Some(band) = opaque_band {
            over_opaque(&mut under, band, opacity);
            over_opaque(&mut painted, band, opacity);
        }
        // The panes of the splits that go, each as its picture, under
        // those that slide: each of these its box, of its room as it is
        // now, a card's or of its background, which takes the place of
        // what is under it; what it holds, of its own size, cut where its
        // room ends, its scroll bar, its rings and its views; its card's
        // edges; all of it faded and small as it comes; then the dividers'
        // lines along its room. One whose room is empty until it is
        // there, its box alone.
        let mut strata: Vec<Item> = Vec::new();
        state.pane_motions.closed(&mut strata, motion_now);
        for slide in &sliding {
            let at = strata.len();
            let card = carded.iter().find(|(pane, _)| *pane == slide.pane);
            let card = card.map(|&(_, card)| card);
            match card {
                Some(card) => {
                    strata.push(lokyr_ui_core::cards::boxes(&[card], card_look, size.scale));
                }
                None => {
                    let Some(shown) = self.workspace.pane(slide.pane) else {
                        continue;
                    };
                    let fill = cells::background(shown.snapshot());
                    strata.push(Item::Shapes(vec![Shape {
                        knockout: opacity < 1.0,
                        ..Shape::filled(slide.tile, fill.with_alpha(fill.alpha * opacity))
                    }]));
                }
            }
            strata.extend(wallpaper.as_ref().and_then(|image| image.over(slide.tile)));
            let rings = [
                (&broadcasting, "broadcast.ring"),
                (&waiting, "progress.paused"),
            ];
            let ringed = rings.into_iter().filter_map(|(rooms, token)| {
                let found = rooms.iter().find(|&&(pane, _)| pane == slide.pane);
                Some((found?.1, tokens.get(token)?))
            });
            if !slide.empty {
                strata.push(Item::PushClip(slide.tile));
                if let Some(at) = floating_drawn
                    .iter()
                    .position(|(pane, ..)| *pane == slide.pane)
                {
                    let (_, drawn, over) = floating_drawn.swap_remove(at);
                    strata.extend(drawn);
                    strata.extend(floating_extras.remove(&slide.pane).unwrap_or_default());
                    strata.extend(over);
                }
                let bar: Vec<Shape> = state
                    .bars
                    .iter()
                    .filter(|bar| bar.pane == slide.pane)
                    .flat_map(|bar| {
                        super::scrollbars::shapes(std::slice::from_ref(bar), tokens, size.scale)
                    })
                    .collect();
                if !bar.is_empty() {
                    strata.push(Item::Shapes(bar));
                }
                if card.is_none() {
                    strata.extend(ringed.clone().flat_map(|(grid, color)| {
                        ring(grid, width)
                            .into_iter()
                            .map(move |rect| Item::Rect { rect, color })
                    }));
                }
                let mut views = chrome::paint(
                    &state.chrome,
                    font,
                    tokens,
                    room,
                    (chrome_dark, focused_node, now),
                    (&self.pictures, &self.previews),
                    |view| view.pane() == Some(slide.pane),
                );
                if let Some(band) = opaque_band {
                    over_opaque(&mut views, band, opacity);
                }
                strata.extend(views);
                strata.push(Item::PopClip);
            }
            if let Some(card) = card {
                strata.push(lokyr_ui_core::cards::edges(&[card], card_look, size.scale));
                if !slide.empty {
                    let along: Vec<Shape> = ringed
                        .map(|(_, color)| {
                            lokyr_ui_core::cards::border(
                                slide.tile,
                                width as f32,
                                color,
                                size.scale,
                            )
                        })
                        .collect();
                    if !along.is_empty() {
                        strata.push(Item::Shapes(along));
                    }
                }
            }
            if let Some(group) = slide.shows.frame(shadow) {
                strata.insert(at, group);
                strata.push(Item::PopGroup);
            }
            if let Some(line) = divider {
                strata.extend(
                    lines_along(slide.tile, splits_room, thickness)
                        .map(|rect| Item::Rect { rect, color: line }),
                );
            }
        }
        // The views of the splits' panes at rest under the floating panes,
        // those that go among them until they are gone, with their cards'
        // edges; of a tab of none, after the splits' other drawings, where
        // the surface keeps them for a pane's going.
        let over_splits = if floating.is_empty() && state.pane_motions.going().next().is_none() {
            std::mem::take(&mut under)
        } else {
            Vec::new()
        };
        let before = items.len();
        items.splice(
            floating_at..floating_at,
            under.into_iter().chain(card_edges).chain(strata),
        );
        let moved = items.len() - before;
        // Where the splits' drawings end.
        let splits = floating_at + moved;
        for run in &mut floating_runs {
            run.items = run.items.start + moved..run.items.end + moved;
            run.held += moved;
        }
        // The status bar's band across the window, under its plugins' views,
        // while one fills it.
        if let (Some(band), Some(fill)) = (state.status_bar, tokens.get("status-bar.bg")) {
            items.push(Item::Shapes(vec![Shape {
                knockout: tokens.knocks_out("status-bar.bg"),
                ..Shape::filled(chrome::rect_of(band), fill)
            }]));
        }
        let split_views = items.len()..items.len() + over_splits.len();
        items.extend(over_splits);
        items.extend(painted);
        // The hand over its close, the arrow over the rest of the bar,
        // which the platform shows without the app.
        let points = |rect: &Rect, shape| PointerArea {
            origin: Point {
                x: f64::from(rect.x) / size.scale,
                y: f64::from(rect.y) / size.scale,
            },
            size: Size {
                width: f64::from(rect.width) / size.scale,
                height: f64::from(rect.height) / size.scale,
            },
            shape,
        };
        let mut areas: Vec<PointerArea> = Vec::new();
        // A column's edge, which its drag resizes, then the slots' views,
        // under the notice and over the panes, the topmost first.
        if let Some((_, _, zone)) = chrome::column_edge(&state.chrome, &self.plugins, size.scale) {
            areas.push(points(&chrome::rect_of(zone), PointerShape::ResizeColumn));
        }
        areas.extend(surfaces::pointer_areas(&state.chrome, size.scale, |view| {
            !view.under_floating(&state.floating_rooms)
        }));
        // The floating panes' edges, headers, scroll bars that show and
        // boxes, the one in front first, over the panes, their views and the
        // dividers under them: inside, the arrow over a program that takes
        // the clicks, the I-beam otherwise.
        let workspace = &self.workspace;
        let laid_bars = &state.bars;
        areas.extend(super::floating::pointer_areas(
            &state.floating_rooms,
            size.scale,
            |pane| {
                laid_bars
                    .iter()
                    .find(|bar| bar.pane == pane && bar.look.opacity > 0.0)
                    .map(|bar| bar.area)
            },
            |pane| {
                let clicks = workspace.pane(pane).is_some_and(|pane| {
                    !pane.is_kept()
                        && pane
                            .shown_modes()
                            .is_some_and(|modes| modes.mouse_tracking != MouseTracking::None)
                });
                if clicks {
                    PointerShape::Arrow
                } else {
                    PointerShape::Text
                }
            },
        ));
        // The views of the panes of the splits, under the floating panes.
        areas.extend(surfaces::pointer_areas(&state.chrome, size.scale, |view| {
            view.under_floating(&state.floating_rooms)
        }));
        // The dividers' grab areas, under the slots' views.
        areas.extend(
            state
                .dividers
                .iter()
                .map(|divider| super::dividers::grab_area(divider, size.scale)),
        );
        // The arrow over the scroll bars that show, under the slots' views,
        // the floating panes' over their boxes.
        areas.extend(
            state
                .bars
                .iter()
                .filter(|bar| bar.look.opacity > 0.0 && !floating_ids.contains(&bar.pane))
                .map(|bar| points(&bar.area, PointerShape::Arrow)),
        );
        // The arrow over a suggestion's key, whose click opens its menu.
        if let Some(caps) = state.suggestion.as_ref().and_then(|shown| shown.caps) {
            areas.push(points(&caps, PointerShape::Arrow));
        }
        // The hand over the decorations that ask for it, as a link's that
        // Command underlines, of every pane, under the bar.
        for &(pane, corner) in &pointed {
            let Some(pane) = self.workspace.pane(pane) else {
                continue;
            };
            let snapshot = pane.snapshot();
            // Of the rows a share of a row up, within their band.
            let rows = rows_of(snapshot, corner, pane.id());
            let (left, top) = rows.corner(corner);
            let (width, height) = (cell.width, cell.height);
            for span in snapshot
                .decorations()
                .iter()
                .filter(|span| span.look.pointing)
            {
                let rect = Rect {
                    x: left + i32::try_from(u32::from(span.first) * width).unwrap_or(i32::MAX),
                    y: top + i32::try_from(u32::from(span.row) * height).unwrap_or(i32::MAX),
                    width: u32::from(span.last - span.first + 1) * width,
                    height,
                };
                let Some(rect) = rows.clip.map_or(Some(rect), |band| within(rect, band)) else {
                    continue;
                };
                areas.push(points(&rect, PointerShape::PointingHand));
            }
        }
        if areas != state.pointer_areas {
            platform.set_pointer_areas(window, &areas);
            state.pointer_areas = areas;
        }
        // The pointer's moves over the slots' views come to the app, for
        // their hover and their tooltips, and wake it over them alone; the
        // parts of a titlebar of tabs that are the bar's own take its
        // presses, and the panels drawn over a titlebar of either kind.
        let mut moving = surfaces::move_areas(&state.chrome, size.scale);
        // The moves over the scroll bars, shown or not, which the pointer
        // shows as it comes over them.
        moving.extend(state.bars.iter().map(|bar| ContentRect {
            origin: Point {
                x: f64::from(bar.area.x) / size.scale,
                y: f64::from(bar.area.y) / size.scale,
            },
            size: Size {
                width: f64::from(bar.area.width) / size.scale,
                height: f64::from(bar.area.height) / size.scale,
            },
        }));
        // The moves over the floating panes' close buttons, which show
        // their hover.
        moving.extend(state.floating_rooms.iter().map(|(_, room)| ContentRect {
            origin: Point {
                x: f64::from(room.close.x) / size.scale,
                y: f64::from(room.close.y) / size.scale,
            },
            size: Size {
                width: f64::from(room.close.width) / size.scale,
                height: f64::from(room.close.height) / size.scale,
            },
        }));
        // The moves over the annotations' text, whose notes show as the
        // pointer rests there: none of a pane of no annotation.
        for &(pane, corner) in &pointed {
            let Some(pane) = self.workspace.pane(pane) else {
                continue;
            };
            let snapshot = pane.snapshot();
            if snapshot.annotations().is_empty() {
                continue;
            }
            let rows = rows_of(snapshot, corner, pane.id());
            let (left, top) = rows.corner(corner);
            let (width, height) = (cell.width, cell.height);
            for span in snapshot.annotations() {
                let rect = Rect {
                    x: left + i32::try_from(u32::from(span.first) * width).unwrap_or(i32::MAX),
                    y: top + i32::try_from(u32::from(span.row) * height).unwrap_or(i32::MAX),
                    width: u32::from(span.last.saturating_sub(span.first) + 1) * width,
                    height,
                };
                let Some(rect) = rows.clip.map_or(Some(rect), |band| within(rect, band)) else {
                    continue;
                };
                moving.push(ContentRect {
                    origin: Point {
                        x: f64::from(rect.x) / size.scale,
                        y: f64::from(rect.y) / size.scale,
                    },
                    size: Size {
                        width: f64::from(rect.width) / size.scale,
                        height: f64::from(rect.height) / size.scale,
                    },
                });
            }
        }
        // While the keyboard follows the pointer, the moves over the panes
        // that have it not, which the first of gives it them; none wakes
        // the app over the pane that has it.
        if self.plugins.focus_follows_mouse() && state.views.len() > 1 {
            let active = self.workspace.active_pane(state.window);
            let points = |pixels: i32| f64::from(pixels) / size.scale;
            moving.extend(
                state
                    .views
                    .iter()
                    .filter(|view| Some(view.pane) != active)
                    .map(|view| ContentRect {
                        origin: Point {
                            x: points(view.rect.x),
                            y: points(view.rect.y),
                        },
                        size: Size {
                            width: f64::from(view.rect.width) / size.scale,
                            height: f64::from(view.rect.height) / size.scale,
                        },
                    }),
            );
        }
        if moving != state.move_areas {
            platform.set_move_areas(window, &moving);
            state.move_areas = moving;
        }
        let mut own =
            surfaces::titlebar_areas(&state.chrome, size.scale, state.titlebar == Titlebar::Tabs);
        let band = (size.pixels.width as f32, size.bar_pixels() as f32);
        own.extend(surfaces::panel_titlebar_areas(state, band, size.scale));
        if own != state.titlebar_areas {
            platform.set_titlebar_areas(window, &own);
            state.titlebar_areas = own;
        }
        // The slots' indeterminate progresses, which the window server moves.
        let sweeps = chrome::sweeps(
            &state.chrome,
            (tokens, &self.previews),
            (now, state.sweeps.1),
            size.scale,
        );
        if sweeps != state.sweeps.0 {
            platform.set_sweeps(window, &sweeps);
            state.sweeps.0 = sweeps;
        }
        if fills_apart {
            let fills = chrome::fills(&state.chrome, (tokens, &self.previews), now, size.scale);
            if fills != state.fills {
                platform.set_fills(window, &fills);
                state.fills = fills;
            }
        }
        // A frame at each refresh while a slot's transition runs, a scroll
        // bar fades or a pane animates.
        if chrome::animating(&state.chrome, now) || bars.fading || state.pane_motions.moving() {
            platform.request_frame(window);
        }
        // The next frame of the animated images at its own time, of no frame
        // between, nor faster than the display shows them.
        if let Some(due) = images_due {
            let refresh = platform.refresh_interval(window).unwrap_or(REFRESH);
            platform.request_frame_at(window, due.max(now + refresh));
        }
        // The grid's size, at the content's centre, while the window
        // resizes.
        let labelled = state
            .size_label
            .is_some_and(|until| state.live_resize || Instant::now() < until);
        if labelled {
            let text = size_label::text(grid.columns, grid.rows);
            let area = (size.pixels.width, size.pixels.height, size.bar_pixels());
            let glyph = |shown: &cells::CellText<'_>| weighed(font, shown);
            items.extend(size_label::label(&text, &cell, area, glyph));
        }
        // The note of the annotation that the pointer rests over, over all
        // but the bell's flash.
        if let Some(tip) = state.note_tip.as_ref().filter(|tip| tip.shown) {
            let room = (size.pixels.width as f32, size.pixels.height as f32);
            let note = note_shown(&tip.note, room.0, size.scale as f32);
            items.extend(lokyr_ui_core::paint::tooltip(
                font,
                tokens,
                &note,
                (tip.at, room),
                (size.scale as f32, chrome_dark),
            ));
        }
        // A flash of the bell, the default text's color over the window.
        if state
            .flash_until
            .is_some_and(|until| Instant::now() < until)
        {
            let text = snapshot.colors().foreground;
            items.push(Item::Rect {
                rect: Rect {
                    x: 0,
                    y: 0,
                    width: size.pixels.width,
                    height: size.pixels.height,
                },
                color: Color::from_rgb8(text.r, text.g, text.b).with_alpha(FLASH_OPACITY),
            });
        }
        // The performance's panel, over everything.
        if let Some(shown) = &self.performance {
            let measuring;
            let lines = match shown.lines(window) {
                Some(lines) => lines,
                None => {
                    measuring = [self.texts.text("performance-measuring")];
                    &measuring[..]
                }
            };
            let area = (size.pixels.width, size.pixels.height, size.bar_pixels());
            let corner = self.config.debug.performance_corner;
            let glyph = |shown: &cells::CellText<'_>| weighed(font, shown);
            items.extend(performance::panel(lines, &cell, area, corner, glyph));
        }
        // The window's background of the gap's color round the cards.
        let list = DisplayList {
            background: if cards.is_empty() {
                background.with_alpha(opacity)
            } else {
                card_look.gap
            },
            items,
            frame: drawing.font.atlas_frame(),
        };
        let listed = started.map(|_| Instant::now());
        let updates = drawing.font.texture_updates();
        let Some(surface) = &state.surface else {
            return;
        };
        surface.resize(size.pixels.width, size.pixels.height, size.scale);
        // A frame that would show what the surface shows already presents
        // nothing, and keeps it.
        let pixels = (size.pixels.width, size.pixels.height);
        let same = state.shown.as_ref().is_some_and(|shown| {
            shown.pixels == pixels
                && shown.scale == size.scale
                && shown.fonts == drawing.fonts
                && shown.background == list.background
                && shown.items == list.items
        });
        if !same && let Some(((pressed, handled), (samples, phases))) = shown_key {
            let framed = Instant::now();
            drawing.renderer.on_next_presented(move |ago| {
                if let Some(shown) = ago.and_then(|ago| Instant::now().checked_sub(ago)) {
                    samples
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(shown.saturating_duration_since(pressed));
                    phases.lock().unwrap_or_else(PoisonError::into_inner).push([
                        handled.saturating_duration_since(pressed),
                        framed.saturating_duration_since(handled),
                        shown.saturating_duration_since(framed),
                    ]);
                }
            });
        }
        // The startup's measure asks the first frame to tell as it shows.
        if !same
            && let Some(bench) = &self.startup_bench
            && !std::mem::replace(
                &mut bench.lock().unwrap_or_else(PoisonError::into_inner).asked,
                true,
            )
        {
            let (bench, waker) = (Arc::clone(bench), platform.waker());
            drawing.renderer.on_next_presented(move |ago| {
                let mut bench = bench.lock().unwrap_or_else(PoisonError::into_inner);
                match ago {
                    Some(ago) => bench.shown = std::time::SystemTime::now().checked_sub(ago),
                    // A frame that the display skipped: the next tells.
                    None => bench.asked = false,
                }
                waker.wake();
            });
        }
        let drawn = drawing.renderer.update_textures(&updates).and_then(|()| {
            if same {
                Ok(false)
            } else {
                drawing.renderer.draw(surface, &list)
            }
        });
        let presented = match drawn {
            Ok(true) => {
                state.drawn_at = Some(Instant::now());
                state.shown = Some(Shown {
                    pixels,
                    scale: size.scale,
                    fonts: drawing.fonts,
                    background: list.background,
                    items: list.items,
                    frame: list.frame,
                    floating: floating_runs,
                    splits,
                    views: split_views,
                });
                Some(drawing.renderer.drawable_wait())
            }
            Ok(false) => None,
            Err(error) => {
                eprintln!("lokyr: {error}");
                None
            }
        };
        // A frame that drew nothing leaves its benches' call to no other
        // surface's drawable, and the startup's asks the next frame.
        if presented.is_none() && !same {
            drawing.renderer.forget_next_presented();
            if let Some(bench) = &self.startup_bench {
                bench.lock().unwrap_or_else(PoisonError::into_inner).asked = false;
            }
        }
        // The frame's time ends here: the layers draw seldom, apart.
        let spent = started.map(|started| started.elapsed());
        // The output's bench: the CPU's time, but the wait for a drawable.
        if let (
            Some(bench),
            Some(started),
            Some(copied),
            Some(laid_out),
            Some(listed),
            Some(wait),
        ) = (
            &mut self.output_bench,
            started,
            copied,
            laid_out,
            listed,
            presented,
        ) {
            let ended = Instant::now();
            bench.frames.push(Phases {
                snapshot: copied.duration_since(started),
                layout: laid_out.duration_since(copied),
                list: listed.duration_since(laid_out),
                encode: ended.duration_since(listed).saturating_sub(wait),
                total: ended.duration_since(started).saturating_sub(wait),
            });
        }
        // The cursor's cells, into their layer, which the platform places
        // over the grid's cell, and blinks.
        let (left, top) = (f64::from(x), f64::from(y));
        let (width, height) = (f64::from(cell.width), f64::from(cell.height));
        // An HDR cursor, past white, where the window's screen has the
        // headroom: its layer of extended range, its color brighter.
        let hdr = (config.hdr && headroom > 1.0).then(|| config.hdr_brightness.encoded());
        state.cursor_layer.extend(hdr.is_some());
        // Its shape, which a jump's trail takes, of white at most.
        let cursor_shape = cursor_cells
            .as_ref()
            .and_then(|(_, _, cells)| cells.cursor)
            .filter(|_| config.trail);
        let cursor_cells = cursor_cells.map(|(column, row, mut cells)| {
            if let (Some(factor), Some(cursor)) = (hdr, cells.cursor.as_mut()) {
                cursor.color = brighter(cursor.color, factor);
            }
            // A lock in its place, the layer's one glyph, alike.
            if let Some(factor) = hdr.filter(|_| locked) {
                for glyph in &mut cells.glyphs {
                    glyph.color = brighter(glyph.color, factor);
                }
            }
            (column, row, cells)
        });
        // Its rows a share of a row up, as the view is scrolled by points.
        let top = top - f64::from(rows.up);
        let cursor_shown = cursor_cells.map(|(column, row, cells)| {
            let at = (
                left + f64::from(column) * width,
                top + f64::from(row) * height,
            );
            (cells, at)
        });
        // A move of the cursor's own, in the pane that showed it, of the
        // same view, cells and place, of rows that did not scroll, slides,
        // as the config says, but where the system reduces motion.
        let steady = (
            active,
            rows.corner((x, y)),
            (cell.width, cell.height),
            snapshot.offset(),
        );
        let moved_alone =
            state.cursor_steady.replace(steady) == Some(steady) && snapshot.scrolled() == 0;
        let slide = movement
            .slide()
            .filter(|_| moved_alone && !platform.reduce_motion())
            .map(|(duration, curve)| Slide {
                duration,
                easing: easing_of(curve),
            });
        let was = state.cursor_layer.place;
        show_layer(
            platform,
            drawing,
            (window, Layer::Cursor, !state.occluded),
            &mut state.cursor_layer,
            (cursor_shown, rows),
            size.scale,
            (shown_cursor.and_then(|(_, blink)| blink), slide),
        );
        // A jump of the cursor's own, as the user's keys have it go, leaves
        // a trail, as the config says, but where nothing animates; what
        // moves under a trail that shows takes it away.
        let drawn_at = Instant::now();
        let answers = pane.answers(drawn_at)
            || self
                .plugins
                .holds_cursor(lokyr_kernel::plugins::host::PaneId(active.get()));
        #[cfg(test)]
        let answers = self.cursor_answers.unwrap_or(answers);
        if !moved_alone {
            trail::end(platform, window, &mut state.trail, drawn_at);
        } else if let Some(shape) = &cursor_shape
            && answers
            && !reduced
        {
            let moved = trail::Move {
                was,
                is: state.cursor_layer.place,
                shape,
                cell: (cell.width, cell.height),
                scale: size.scale,
                slide,
            };
            trail::follow(platform, window, &mut state.trail, &moved, drawn_at);
        }
        // The text that blinks, into its layer, over its rows, with a cell's
        // margin on each side, which glyphs that go past their cells take.
        let text_shown = text_cells.map(|(row, mut cells)| {
            cells.x = i32::try_from(cell.width).unwrap_or(i32::MAX);
            cells.y = i32::try_from(cell.height).unwrap_or(i32::MAX);
            let at = (left - width, top + (f64::from(row) - 1.0) * height);
            (cells, at)
        });
        let was_shown = state.text_layer.place.is_some();
        show_layer(
            platform,
            drawing,
            (window, Layer::BlinkingText, !state.occluded),
            &mut state.text_layer,
            (text_shown, rows),
            size.scale,
            (text_blink, None),
        );
        // Hidden, it lets its drawables go, as blinking text seldom shows.
        if was_shown && state.text_layer.place.is_none() {
            state.text_layer.release();
        }
        if let (Some(wait), Some(spent), Some(shown)) = (presented, spent, &mut self.performance) {
            shown.frame(window, spent.saturating_sub(wait), wait);
        }
        // The glyphs that the frame had no time for, in the next.
        if drawing.font.has_deferred() {
            platform.request_frame(window);
        }
        // Once the first frame is drawn, a thread readies the system's
        // fallback of fonts, whose first looks would hold up the first
        // frame of Chinese, Japanese, Korean or emoji by 10 to 20 ms.
        if !std::mem::replace(&mut drawing.warmed_up, true) {
            let family = drawing.font.family().to_owned();
            let _ = std::thread::Builder::new()
                .name("font-warm-up".into())
                .spawn(move || B::warm_up(&family));
        }
        // The scroll bar that shows a while fades at its time.
        self.bar_timer_at(platform, bars.due);
    }
}

/// The cells of `panes`, the panes of a window but the one with the
/// keyboard, each at its origin, of `cell`: its selection and its search's
/// matches in `colors`, its cursor `cursor`, as an unfocused window's, and
/// its text as `text` has it look, steady, as the text that blinks blinks
/// in the pane with the keyboard alone.
fn other_cells(
    panes: &[(&Pane, (i32, i32))],
    cell: &CellMetrics,
    (colors, matches): (SelectionColors, MatchColors),
    cursor: CursorLook,
    text: TextLook,
    dim: f32,
    font: &mut dyn cells::Glyphs,
) -> Vec<CellBatch> {
    let look = TextLook {
        blink_shown: true,
        ..text
    };
    panes
        .iter()
        .map(|(pane, origin)| {
            let snapshot = pane.snapshot();
            let selected = snapshot.selection();
            let contains =
                |column: u16, row: u16| selected.is_some_and(|shown| shown.contains(column, row));
            let selection = selected.map(|_| cells::Selection {
                colors,
                contains: &contains,
            });
            let mut batch = cells::cells_with(
                snapshot,
                cell,
                *origin,
                selection.as_ref(),
                Some(cursor),
                look,
                font,
            );
            cells::highlight(&mut batch, snapshot, matches);
            cells::decorate(&mut batch, snapshot, cell);
            cells::annotate(&mut batch, snapshot, cell, look.annotation);
            // Faded toward its background, as the plugins ask of a pane
            // that has not the keyboard.
            cells::fade(&mut batch, cells::background(snapshot), dim);
            batch
        })
        .collect()
}

/// `note` as its tooltip shows it, of one line within a window `width`
/// pixels wide at `scale`, cut by an ellipsis where it is longer: a
/// character takes some 7 points at most of the interface's text.
fn note_shown(note: &str, width: f32, scale: f32) -> String {
    let most = (width / scale / 7.0).max(8.0) as usize;
    if note.chars().count() <= most {
        return note.to_owned();
    }
    let mut shown: String = note.chars().take(most.saturating_sub(1)).collect();
    shown.truncate(shown.trim_end().len());
    shown.push('…');
    shown
}

/// The sooner of two times that a frame is due at, of which either may be
/// none.
fn sooner(due: Option<Instant>, other: Option<Instant>) -> Option<Instant> {
    due.into_iter().chain(other).min()
}

/// The glyph of `shown`, of the terminal's font, for a text of the app's
/// own drawn in it, as the notice's: of the system's weight where its
/// coverage was smoothed and the terminal's text takes the weight.
fn weighed<B: FontBackend>(
    font: &mut Font<B>,
    shown: &cells::CellText<'_>,
) -> Option<cells::AtlasGlyph> {
    let system_weight = cells::Glyphs::system_weight(&*font);
    font.glyph(shown).map(|glyph| cells::AtlasGlyph {
        smoothed: glyph.smoothed && system_weight,
        ..glyph
    })
}

/// The cells of `cell` pixels that `pixels` hold, one at least.
fn fit(pixels: u32, cell: u32) -> u16 {
    (pixels / cell.max(1)).clamp(1, u32::from(u16::MAX)) as u16
}

/// The room between the two parts of a split, in pixels: the divider's
/// line, and each pane's padding on either side of it, across and down, as
/// every pane keeps its padding; and the room of the scroll bar of the part
/// at the left of a split across, past its padding, before the line, as
/// every pane keeps its bar's room at its right where the bars show always.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Gap {
    /// The divider's line's thickness.
    pub(crate) line: u32,
    /// The panes' padding at their left and right, and at their top and
    /// bottom.
    pub(crate) padding: (u32, u32),
    /// The room of a pane's scroll bar at its right, past its padding;
    /// none where the bars show over the panes.
    pub(crate) bar: u32,
}

impl Gap {
    /// A gap of the line alone, of no padding nor bar.
    #[cfg(test)]
    pub(crate) const fn line(line: u32) -> Self {
        Self {
            line,
            padding: (0, 0),
            bar: 0,
        }
    }

    /// The room between a split's parts along `direction`, the split's:
    /// the line, the padding on either side, and the bar's room of a split
    /// across.
    fn between(self, direction: Direction) -> u32 {
        let (along, _) = self.paddings(direction);
        let bar = match direction {
            Direction::Horizontal => self.bar,
            Direction::Vertical => 0,
        };
        self.line
            .saturating_add(along.saturating_mul(2))
            .saturating_add(bar)
    }

    /// The padding along `direction`, a split's, and across it.
    fn paddings(self, direction: Direction) -> (u32, u32) {
        match direction {
            Direction::Horizontal => self.padding,
            Direction::Vertical => (self.padding.1, self.padding.0),
        }
    }
}

/// A pane of the splits that draws apart from the others, over them, as
/// it slides.
struct Sliding {
    pane: PaneId,
    /// Its room as it is now, with its padding and its scroll bar's room.
    tile: Rect,
    /// How it shows.
    shows: Transform,
    /// Whether its room is empty until the pane is there, as of one on
    /// its way from its box.
    empty: bool,
}

/// The dividers' lines along `tile`, a pane's room with its padding and
/// its scroll bar's room, while the panes of the splits slide: `line`
/// pixels wide, past its right edge and past its bottom one, where it
/// ends short of `within`, the room of them all, and as far past its
/// corners as wide, where the lines of the rooms beside it meet them.
pub(super) fn lines_along(
    tile: Rect,
    within: Option<Rect>,
    line: u32,
) -> impl Iterator<Item = Rect> {
    let right = |room: Rect| i64::from(room.x) + i64::from(room.width);
    let bottom = |room: Rect| i64::from(room.y) + i64::from(room.height);
    let wide = i64::from(line);
    // A line from a corner to another, within the room of them all.
    let cut = move |(left, top): (i64, i64), (far, low): (i64, i64)| {
        let within = within?;
        let (left, top) = (left.max(within.x.into()), top.max(within.y.into()));
        let (far, low) = (far.min(right(within)), low.min(bottom(within)));
        Some(Rect {
            x: i32::try_from(left).ok()?,
            y: i32::try_from(top).ok()?,
            width: u32::try_from(far - left).ok().filter(|&width| width > 0)?,
            height: u32::try_from(low - top).ok().filter(|&height| height > 0)?,
        })
    };
    let (x, y) = (i64::from(tile.x), i64::from(tile.y));
    // None past an edge at which the room of them all ends, which cuts it
    // to nothing.
    let across = cut(
        (right(tile), y - wide),
        (right(tile) + wide, bottom(tile) + wide),
    );
    let down = cut(
        (x - wide, bottom(tile)),
        (right(tile) + wide, bottom(tile) + wide),
    );
    across.into_iter().chain(down)
}

/// The panes that show, by their numbers: those of the active tab of each
/// window that is neither hidden nor of a hidden session.
fn showing(workspace: &workspace::Workspace) -> Vec<u64> {
    workspace
        .windows()
        .filter(|window| !window.hidden() && workspace.in_active_session(window.id()))
        .filter_map(|window| workspace.tab(window.active_tab()))
        .flat_map(workspace::Tab::shown_panes)
        .map(PaneId::get)
        .collect()
}

/// Whether two sizes of a window, in points, of a display of `scale`, are
/// the same within half a pixel each way.
pub(super) fn same_size(one: Size, other: Size, scale: f64) -> bool {
    let near = |one: f64, other: f64| ((one - other) * scale).abs() < 0.5;
    near(one.width, other.width) && near(one.height, other.height)
}

/// `room` less `by` pixels on each side.
fn inset(room: Rect, by: u32) -> Rect {
    let side = i32::try_from(by).unwrap_or(i32::MAX);
    Rect {
        x: room.x.saturating_add(side),
        y: room.y.saturating_add(side),
        width: room.width.saturating_sub(2 * by),
        height: room.height.saturating_sub(2 * by),
    }
}

/// The width, in points, of the ring round a pane whose agent waits, and
/// round one that takes its window's broadcast.
const RING: f64 = 2.0;

/// The four sides of a ring of `width` pixels inside `room`.
pub(super) fn ring(room: Rect, width: u32) -> [Rect; 4] {
    let width = width.min(room.width / 2).min(room.height / 2);
    let side = i32::try_from(width).unwrap_or(0);
    let middle = room.height.saturating_sub(2 * width);
    [
        Rect {
            height: width,
            ..room
        },
        Rect {
            y: room.y + i32::try_from(room.height).unwrap_or(i32::MAX) - side,
            height: width,
            ..room
        },
        Rect {
            y: room.y + side,
            width,
            height: middle,
            ..room
        },
        Rect {
            x: room.x + i32::try_from(room.width).unwrap_or(i32::MAX) - side,
            y: room.y + side,
            width,
            height: middle,
        },
    ]
}

/// `batch` as two: its cells' backgrounds alone, and the rest of no
/// background, so that what draws between them, as an image under the
/// text, lies over the backgrounds and under the text and the cursor.
fn backgrounds_apart(mut batch: CellBatch) -> (CellBatch, CellBatch) {
    let backgrounds = CellBatch {
        backgrounds: std::mem::take(&mut batch.backgrounds),
        glyphs: Vec::new(),
        lines: Vec::new(),
        cursor: None,
        ..batch
    };
    (backgrounds, batch)
}
/// The sizes that tmux gives the panes of a tab that shows one of its
/// windows, each its columns and rows, and the height of each one's header,
/// in pixels, which place them as tmux's cells, rather than by their
/// splits' shares.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Fixed {
    pub(super) sizes: BTreeMap<PaneId, (u16, u16)>,
    pub(super) headers: BTreeMap<PaneId, u32>,
}

impl Fixed {
    /// The room, in pixels, across and down, that `layout`'s panes take at
    /// their sizes, of `cell` and with `gap` between them: none if one of
    /// them has no size.
    pub(super) fn need(&self, layout: &Layout, cell: (u32, u32), gap: Gap) -> Option<(u32, u32)> {
        match layout {
            Layout::Leaf(pane) => {
                let &(columns, rows) = self.sizes.get(pane)?;
                let header = self.headers.get(pane).copied().unwrap_or(0);
                Some((
                    u32::from(columns).saturating_mul(cell.0),
                    u32::from(rows)
                        .saturating_mul(cell.1)
                        .saturating_add(header),
                ))
            }
            Layout::Split {
                direction,
                first,
                second,
                ..
            } => {
                let first = self.need(first, cell, gap)?;
                let second = self.need(second, cell, gap)?;
                let between = gap.between(*direction);
                Some(match direction {
                    Direction::Horizontal => (
                        first.0.saturating_add(between).saturating_add(second.0),
                        first.1.max(second.1),
                    ),
                    Direction::Vertical => (
                        first.0.max(second.0),
                        first.1.saturating_add(between).saturating_add(second.1),
                    ),
                })
            }
        }
    }

    /// The room, in pixels, across and down, that `layout`'s panes take
    /// at their sizes, as [`Fixed::need`] tells, `zoomed`'s alone while one
    /// is.
    pub(super) fn shown_need(
        &self,
        layout: &Layout,
        zoomed: Option<PaneId>,
        cell: (u32, u32),
        gap: Gap,
    ) -> Option<(u32, u32)> {
        match zoomed.filter(|&pane| layout.contains(pane)) {
            Some(pane) => self.need(&Layout::Leaf(pane), cell, gap),
            None => self.need(layout, cell, gap),
        }
    }

    /// The cells, its columns and its rows, of a window of tmux's whose
    /// panes, laid out as `layout`, `zoomed` alone while one is, of `cell`
    /// and with `gap` between them, fill `room` at most: its headers and
    /// its gaps taken off the room, less the divider's cell of tmux's that
    /// each gap stands for, one at least each way.
    pub(super) fn cells_of(
        &self,
        layout: &Layout,
        zoomed: Option<PaneId>,
        room: Rect,
        cell: (u32, u32),
        gap: Gap,
    ) -> (u16, u16) {
        let leaf;
        let layout = match zoomed.filter(|&pane| layout.contains(pane)) {
            Some(pane) => {
                leaf = Layout::Leaf(pane);
                &leaf
            }
            None => layout,
        };
        let (across, down) = self.beyond(layout, cell, gap);
        let fit = |room: u32, beyond: i64, step: u32| {
            let cells = (i64::from(room) - beyond) / i64::from(step.max(1));
            u16::try_from(cells.max(1)).unwrap_or(u16::MAX)
        };
        (
            fit(room.width, across, cell.0),
            fit(room.height, down, cell.1),
        )
    }

    /// The pixels, across and down, that `layout` takes beyond the cells of
    /// tmux's window that holds it: its panes' headers, and the gaps
    /// between them, each less the divider's cell of tmux's in its place.
    fn beyond(&self, layout: &Layout, cell: (u32, u32), gap: Gap) -> (i64, i64) {
        match layout {
            Layout::Leaf(pane) => (0, i64::from(self.headers.get(pane).copied().unwrap_or(0))),
            Layout::Split {
                direction,
                first,
                second,
                ..
            } => {
                let first = self.beyond(first, cell, gap);
                let second = self.beyond(second, cell, gap);
                let between = i64::from(gap.between(*direction));
                match direction {
                    Direction::Horizontal => (
                        first.0 + second.0 + between - i64::from(cell.0),
                        first.1.max(second.1),
                    ),
                    Direction::Vertical => (
                        first.0.max(second.0),
                        first.1 + second.1 + between - i64::from(cell.1),
                    ),
                }
            }
        }
    }
}

/// The rooms of the grids of the panes of `layout` in `area`, in pixels: a
/// split's first part takes its share of the area less `gap`, the divider's
/// line and the panes' padding on either side of it, cut at a whole cell of
/// `cell`, its width or its height, so that its grid fills it, and the
/// second the rest, past the gap; `zoomed`, while one is, takes the whole
/// area. In the layout's order. Of `fixed` sizes, the first part takes the
/// room that its panes need, as [`Fixed::need`] tells.
pub(super) fn pane_rects(
    layout: &Layout,
    zoomed: Option<PaneId>,
    area: Rect,
    (cell, gap): ((u32, u32), Gap),
    fixed: Option<&Fixed>,
) -> Vec<(PaneId, Rect)> {
    if let Some(zoomed) = zoomed.filter(|&pane| layout.contains(pane)) {
        return vec![(zoomed, area)];
    }
    let mut rooms = Vec::new();
    split_rooms(layout, area, (cell, gap), fixed, &mut rooms);
    rooms
}

fn split_rooms(
    layout: &Layout,
    area: Rect,
    (cell, gap): ((u32, u32), Gap),
    fixed: Option<&Fixed>,
    rooms: &mut Vec<(PaneId, Rect)>,
) {
    let Layout::Split {
        direction,
        first,
        second,
        ..
    } = layout
    else {
        if let Layout::Leaf(pane) = layout {
            rooms.push((*pane, area));
        }
        return;
    };
    let (first_area, _, second_area, _) = cut(layout, *direction, area, (cell, gap), fixed);
    split_rooms(first, first_area, (cell, gap), fixed, rooms);
    split_rooms(second, second_area, (cell, gap), fixed, rooms);
}

/// The parts of `area`, in pixels, that `layout`, a split of `direction`,
/// gives its first part, its divider and its second part: the first its
/// share of the area less `gap`, cut at a whole cell of `cell`, so that its
/// grid fills it, of one cell at least, and of as many as leave the second
/// one, if the room has two; the divider's line in the gap's middle, past
/// the first part's padding and, across, its scroll bar's room, and as long
/// as the area and the padding across at either end, so that the lines meet
/// and reach the panes' room's edges; the second the rest, past the gap.
/// And the room that the parts share, the area less the gap. Of `fixed`
/// sizes, the first part takes the room that its panes need, within the
/// room.
fn cut(
    layout: &Layout,
    direction: Direction,
    area: Rect,
    (cell, gap): ((u32, u32), Gap),
    fixed: Option<&Fixed>,
) -> (Rect, Rect, Rect, u32) {
    let share = layout.share().unwrap_or(0.5);
    let (length, step) = match direction {
        Direction::Horizontal => (area.width, cell.0.max(1)),
        Direction::Vertical => (area.height, cell.1.max(1)),
    };
    let (along, across) = gap.paddings(direction);
    // The first part's scroll bar, at its right, of a split across alone.
    let bar = match direction {
        Direction::Horizontal => gap.bar,
        Direction::Vertical => 0,
    };
    let between = gap
        .line
        .saturating_add(along.saturating_mul(2))
        .saturating_add(bar);
    let room = length.saturating_sub(between);
    let needed = match (fixed, layout) {
        (Some(fixed), Layout::Split { first, .. }) => fixed.need(first, cell, gap),
        _ => None,
    };
    let first_length = match needed {
        Some((across, down)) => match direction {
            Direction::Horizontal => across,
            Direction::Vertical => down,
        }
        .min(room),
        None => {
            let cells = (f64::from(room) * share / f64::from(step)).round() as u32;
            let most = (room / step).saturating_sub(1).max(1);
            (cells.clamp(1, most) * step).min(room)
        }
    };
    let second_length = room - first_length;
    let at = |length: u32| i32::try_from(length).unwrap_or(i32::MAX);
    let parts = match direction {
        Direction::Horizontal => (
            Rect {
                width: first_length,
                ..area
            },
            Rect {
                x: area.x.saturating_add(at(first_length + along + bar)),
                y: area.y.saturating_sub(at(across)),
                width: gap.line.min(length),
                height: area.height.saturating_add(across.saturating_mul(2)),
            },
            Rect {
                x: area.x.saturating_add(at(first_length + between)),
                width: second_length,
                ..area
            },
        ),
        Direction::Vertical => (
            Rect {
                height: first_length,
                ..area
            },
            Rect {
                x: area.x.saturating_sub(at(across)),
                y: area.y.saturating_add(at(first_length + along)),
                // Through the room of the parts' scroll bars at their
                // right, as far as the line of a split across beside it.
                width: area
                    .width
                    .saturating_add(across.saturating_mul(2))
                    .saturating_add(gap.bar),
                height: gap.line.min(length),
            },
            Rect {
                y: area.y.saturating_add(at(first_length + between)),
                height: second_length,
                ..area
            },
        ),
    };
    (parts.0, parts.1, parts.2, room)
}

/// A divider of a tab's layout: the split's path from the layout's top,
/// its direction, its line between its parts, and the split's whole area,
/// in pixels.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Divider {
    pub(crate) path: Vec<lokyr_kernel::workspace::Side>,
    pub(crate) direction: Direction,
    pub(crate) line: Rect,
    pub(crate) area: Rect,
    /// The room that the split's parts share, along its direction: its
    /// area less the gap between them.
    pub(crate) room: u32,
}

/// The dividers of `layout` in `area`, as [`pane_rects`] lays its panes
/// out: none while a pane is zoomed. In the layout's order, a split before
/// its parts'.
pub(super) fn dividers(
    layout: &Layout,
    zoomed: Option<PaneId>,
    area: Rect,
    (cell, gap): ((u32, u32), Gap),
    fixed: Option<&Fixed>,
) -> Vec<Divider> {
    let mut found = Vec::new();
    if zoomed.is_none_or(|pane| !layout.contains(pane)) {
        divider_rooms(layout, (area, Vec::new()), (cell, gap), fixed, &mut found);
    }
    found
}

fn divider_rooms(
    layout: &Layout,
    (area, path): (Rect, Vec<lokyr_kernel::workspace::Side>),
    (cell, gap): ((u32, u32), Gap),
    fixed: Option<&Fixed>,
    found: &mut Vec<Divider>,
) {
    use lokyr_kernel::workspace::Side;

    let Layout::Split {
        direction,
        first,
        second,
        ..
    } = layout
    else {
        return;
    };
    let (first_area, line, second_area, room) = cut(layout, *direction, area, (cell, gap), fixed);
    found.push(Divider {
        path: path.clone(),
        direction: *direction,
        line,
        area,
        room,
    });
    let deeper = |side| {
        let mut path = path.clone();
        path.push(side);
        path
    };
    divider_rooms(
        first,
        (first_area, deeper(Side::First)),
        (cell, gap),
        fixed,
        found,
    );
    divider_rooms(
        second,
        (second_area, deeper(Side::Second)),
        (cell, gap),
        fixed,
        found,
    );
}

/// The titlebar of a window of `size`, over its content's top, opaque in
/// `background`'s color, from `left` pixels across, as a sidebar leaves
/// it; `None` without one.
pub(super) fn bar_item(size: WindowSize, background: Color, left: u32) -> Option<Item> {
    let height = size.bar_pixels();
    let left = left.min(size.pixels.width);
    (height > 0 && left < size.pixels.width).then_some(Item::Rect {
        rect: Rect {
            x: i32::try_from(left).unwrap_or(i32::MAX),
            y: 0,
            width: size.pixels.width - left,
            height,
        },
        color: background.with_alpha(1.0),
    })
}

/// `items`' shapes that knock out what is under them and meet `band`, an
/// opaque titlebar's, of a window of `opacity`, made to go over it, of
/// their colors' own opacity, which the window's took a share of.
pub(super) fn over_opaque(items: &mut [Item], band: Rect, opacity: f32) {
    let meets = |rect: &Rect| {
        let right = i64::from(rect.x) + i64::from(rect.width);
        let bottom = i64::from(rect.y) + i64::from(rect.height);
        i64::from(rect.x) < i64::from(band.x) + i64::from(band.width)
            && right > i64::from(band.x)
            && i64::from(rect.y) < i64::from(band.y) + i64::from(band.height)
            && bottom > i64::from(band.y)
    };
    for item in items {
        let Item::Shapes(shapes) = item else {
            continue;
        };
        for shape in shapes
            .iter_mut()
            .filter(|shape| shape.knockout && meets(&shape.rect))
        {
            shape.knockout = false;
            if opacity > 0.0 {
                shape.fill.alpha = (shape.fill.alpha / opacity).min(1.0);
            }
        }
    }
}

/// The appearance that a window whose default background is `background`
/// takes, in the app's `appearance`, for its title to read: its
/// background's, light or dark, when it is not the app's; `None` for the
/// app's. A background is light past WCAG's luminance where black and
/// white text contrast alike with it.
pub(super) fn appearance_over(background: Color, appearance: Appearance) -> Option<Appearance> {
    let linear = |channel: f32| {
        let channel = f64::from(channel);
        if channel <= 0.040_45 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = 0.2126 * linear(background.red)
        + 0.7152 * linear(background.green)
        + 0.0722 * linear(background.blue);
    let own = if luminance > 0.179 {
        Appearance::Light
    } else {
        Appearance::Dark
    };
    (own != appearance).then_some(own)
}

/// Lokyr's own themes, Lokyr Light and Lokyr Dark, which the settings
/// window draws of.
static BUILT_IN: std::sync::LazyLock<lokyr_ui_core::theme::Theme> =
    std::sync::LazyLock::new(lokyr_ui_core::theme::Theme::builtin);

/// The chrome's tokens of `theme` in the window's look `look`: its
/// appearance, the terminal's background and foreground, and the window's
/// opacity, of which the chrome's backgrounds are as translucent, knocked
/// out to the window's where it is translucent.
fn chrome_tokens(
    theme: &lokyr_ui_core::theme::Theme,
    (dark, background, foreground, opacity): (bool, Color, Color, f32),
) -> lokyr_ui_core::theme::Tokens {
    let mut tokens = theme.variant(dark).tokens.clone();
    tokens.set("terminal.bg", background.with_alpha(opacity));
    tokens.set("terminal.fg", foreground.with_alpha(1.0));
    // The chrome's backgrounds, as the window's own is, as translucent as
    // the config makes the window, the active tab's too.
    for name in TRANSLUCENT {
        if let Some(color) = tokens.get(name) {
            tokens.set(name, color.with_alpha(color.alpha * opacity));
        }
    }
    if opacity < 1.0 {
        for name in TRANSLUCENT.into_iter().chain(["terminal.bg"]) {
            tokens.knock_out(name);
        }
    }
    tokens
}

impl<B: Backend> App<B> {
    /// Draws `window` of `size` that shows no pane, as of the settings tab:
    /// the window's background of the theme's terminal's colors, its
    /// slots' views and its panels, of their pointer's, moves' and
    /// titlebar's areas; no cursor nor blinking text; the menus of no
    /// pane's context.
    fn draw_without_panes(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        size: WindowSize,
        now: Instant,
    ) {
        // The settings window of Lokyr's own theme of the appearance,
        // whatever the theme in force.
        let own_theme = self.shows_settings(window);
        let colors = if own_theme {
            BUILT_IN
                .variant(platform.appearance() == Appearance::Dark)
                .colors
                .clone()
        } else {
            self.colors(platform.appearance())
        };
        let (bg, fg) = (colors.background, colors.foreground);
        let background = Color::from_rgb8(bg.r, bg.g, bg.b);
        let foreground = Color::from_rgb8(fg.r, fg.g, fg.b);
        let backdrop = self.backdrop(window);
        let Some(state) = self.windows.get_mut(&window) else {
            return;
        };
        if backdrop != state.backdrop {
            platform.set_translucent(window, backdrop);
            state.backdrop = backdrop;
        }
        let own = appearance_over(background, platform.appearance());
        if state.own_appearance != Some(own) {
            platform.set_window_appearance(window, own);
            state.own_appearance = Some(own);
        }
        let focused = state.focused;
        self.refresh_title(platform, window, false);
        if focused {
            self.settle_menu(
                platform,
                &lokyr_kernel::keymap::Context::new(Vec::<&str>::new()),
                None,
            );
        }
        let dark = platform.appearance() == Appearance::Dark;
        let chrome_dark = own.map_or(dark, |own| own == Appearance::Dark);
        let opacity = if backdrop.is_some() {
            self.config.window.background_opacity.value()
        } else {
            1.0
        };
        let chrome_look = (chrome_dark, background, foreground, opacity);
        let reduced = self.still(platform);
        // The views' scroll indicators show always where the system shows
        // its scroll bars so, else while their views scroll.
        let always_indicators = !platform.scrollers().overlay;
        // The theme in force's specimen, which a view's terminal specimen
        // draws, as the panes would: a window of no panes, as the settings
        // window, alone takes it.
        self.previews.specimen = Some(self.specimen(self.theme.variant(dark)));
        let (Some(drawing), Some(state)) = (self.drawing.as_mut(), self.windows.get_mut(&window))
        else {
            return;
        };
        if state.surface.is_none() || state.occluded {
            return;
        }
        if state
            .chrome_tokens
            .as_ref()
            .is_none_or(|(kept, _)| *kept != chrome_look)
        {
            let theme = if own_theme { &*BUILT_IN } else { &self.theme };
            state.chrome_tokens = Some((chrome_look, chrome_tokens(theme, chrome_look)));
        }
        // The window's accessibility tree goes within its rate as its views
        // or its focus change, once a client asked.
        if platform.accessibility_asked(window)
            && (state.views_changed || state.access_focus.is_some())
        {
            state.access_changed = true;
            if self.access_timer.is_none() {
                self.access_timer = Some(platform.start_timer(now + access::RATE));
            }
        }
        let Some((_, tokens)) = state.chrome_tokens.as_ref() else {
            return;
        };
        let font = &mut drawing.font;
        let fills_apart = platform.draws_fills();
        let room = (size.pixels.width as f32, size.pixels.height as f32);
        let tooltips: Vec<Rect> = state
            .chrome
            .iter()
            .filter_map(|view| {
                let frame = view.frame?;
                view.surface.tooltip_rect(font, ((frame.x, frame.y), room))
            })
            .collect();
        for view in &mut state.chrome {
            view.surface.animations.always_indicators = always_indicators;
            view.surface.animate(now, reduced);
            view.surface.fills_apart = fills_apart;
            view.surface.covered = if fills_apart {
                chrome::covered(
                    view,
                    &state.panels,
                    &tooltips,
                    (tokens, &self.previews),
                    now,
                )
            } else {
                std::collections::BTreeSet::new()
            };
        }
        let focused_node = match state.focus.target() {
            Target::Node { panel, node } => Some((panel, node)),
            Target::Pane => None,
        };
        // A render took a field's composition away, or set its text: the
        // input method forgets it. Its candidates go at the field with the
        // keyboard's focus.
        if std::mem::take(&mut state.composition_dropped) {
            platform.end_composition(window);
        }
        let field_area = focused_node.and_then(|(panel, node)| {
            let view = state.chrome.iter().find(|view| view.id == panel)?;
            let frame = view.frame?;
            let area = view.surface.text_area(node, font)?;
            Some((area.x + frame.x, area.y + frame.y, area.width, area.height))
        });
        if let Some((x, y, width, height)) = field_area {
            platform.set_text_area(
                window,
                Point {
                    x: f64::from(x) / size.scale,
                    y: f64::from(y) / size.scale,
                },
                Size {
                    width: f64::from(width) / size.scale,
                    height: f64::from(height) / size.scale,
                },
            );
        }
        let items = chrome::paint(
            &state.chrome,
            font,
            tokens,
            room,
            (chrome_dark, focused_node, now),
            (&self.pictures, &self.previews),
            |_| true,
        );
        // The slots' views' pointers, moves and titlebar's parts, as the
        // panes' frame gives them.
        let mut areas: Vec<PointerArea> = Vec::new();
        if let Some((_, _, zone)) = chrome::column_edge(&state.chrome, &self.plugins, size.scale) {
            let rect = chrome::rect_of(zone);
            areas.push(PointerArea {
                origin: Point {
                    x: f64::from(rect.x) / size.scale,
                    y: f64::from(rect.y) / size.scale,
                },
                size: Size {
                    width: f64::from(rect.width) / size.scale,
                    height: f64::from(rect.height) / size.scale,
                },
                shape: PointerShape::ResizeColumn,
            });
        }
        areas.extend(surfaces::pointer_areas(&state.chrome, size.scale, |_| true));
        if areas != state.pointer_areas {
            platform.set_pointer_areas(window, &areas);
            state.pointer_areas = areas;
        }
        let moving = surfaces::move_areas(&state.chrome, size.scale);
        if moving != state.move_areas {
            platform.set_move_areas(window, &moving);
            state.move_areas = moving;
        }
        let mut own =
            surfaces::titlebar_areas(&state.chrome, size.scale, state.titlebar == Titlebar::Tabs);
        let band = (size.pixels.width as f32, size.bar_pixels() as f32);
        own.extend(surfaces::panel_titlebar_areas(state, band, size.scale));
        if own != state.titlebar_areas {
            platform.set_titlebar_areas(window, &own);
            state.titlebar_areas = own;
        }
        let sweeps = chrome::sweeps(
            &state.chrome,
            (tokens, &self.previews),
            (now, state.sweeps.1),
            size.scale,
        );
        if sweeps != state.sweeps.0 {
            platform.set_sweeps(window, &sweeps);
            state.sweeps.0 = sweeps;
        }
        if fills_apart {
            let fills = chrome::fills(&state.chrome, (tokens, &self.previews), now, size.scale);
            if fills != state.fills {
                platform.set_fills(window, &fills);
                state.fills = fills;
            }
        }
        if chrome::animating(&state.chrome, now) {
            platform.request_frame(window);
        }
        let list = DisplayList {
            background: background.with_alpha(opacity),
            items,
            frame: drawing.font.atlas_frame(),
        };
        let updates = drawing.font.texture_updates();
        let Some(surface) = &state.surface else {
            return;
        };
        surface.resize(size.pixels.width, size.pixels.height, size.scale);
        let pixels = (size.pixels.width, size.pixels.height);
        let same = state.shown.as_ref().is_some_and(|shown| {
            shown.pixels == pixels
                && shown.scale == size.scale
                && shown.fonts == drawing.fonts
                && shown.background == list.background
                && shown.items == list.items
        });
        let drawn = drawing.renderer.update_textures(&updates).and_then(|()| {
            if same {
                Ok(false)
            } else {
                drawing.renderer.draw(surface, &list)
            }
        });
        match drawn {
            Ok(true) => {
                state.drawn_at = Some(Instant::now());
                state.shown = Some(Shown {
                    pixels,
                    scale: size.scale,
                    fonts: drawing.fonts,
                    background: list.background,
                    items: list.items,
                    frame: list.frame,
                    floating: Vec::new(),
                    splits: 0,
                    views: 0..0,
                });
            }
            Ok(false) => {}
            Err(error) => eprintln!("lokyr: {error}"),
        }
        // No cursor nor blinking text of a pane.
        show_layer(
            platform,
            drawing,
            (window, Layer::Cursor, false),
            &mut state.cursor_layer,
            (None, cells::Rows::default()),
            size.scale,
            (None, None),
        );
        let was_shown = state.text_layer.place.is_some();
        show_layer(
            platform,
            drawing,
            (window, Layer::BlinkingText, false),
            &mut state.text_layer,
            (None, cells::Rows::default()),
            size.scale,
            (None, None),
        );
        if was_shown && state.text_layer.place.is_none() {
            state.text_layer.release();
        }
        if drawing.font.has_deferred() {
            platform.request_frame(window);
        }
    }
}

/// A layer's cells, and where their top left corner goes, in the window's
/// pixels.
type LayerCells = (CellBatch, (f64, f64));

/// Shows `shown` in `layer` of `window`, which `state` keeps: cells, which
/// `drawing` draws into the layer's surface as they change, as large as
/// they are and as their margin on each side, their batch's corner, at a
/// corner in pixels of the content, of `scale`, blinking as `blink` says,
/// and sliding there as `slide` says, from where it showed, of its size;
/// over `rows` drawn a share of a row up, the part of it within their band
/// alone, and none past it. `None` hides the layer.
fn show_layer<B: Backend>(
    platform: &mut dyn Platform,
    drawing: &mut Drawing<B>,
    (window, layer, visible): (WindowId, Layer, bool),
    state: &mut WindowLayer<B>,
    (shown, rows): (Option<LayerCells>, cells::Rows),
    scale: f64,
    (blink, slide): (Option<PlatformBlink>, Option<Slide>),
) {
    let mut undrawn = false;
    let place = shown.and_then(|(cells, (x, y))| {
        let surface = state.surface.as_ref()?;
        let margin = |pixels: i32| u32::try_from(pixels).unwrap_or(0) * 2;
        let width = u32::from(cells.columns) * cells.cell_width + margin(cells.x);
        let height = u32::from(cells.rows) * cells.cell_height + margin(cells.y);
        // Over rows drawn a share of a row up, the part of it within their
        // band alone, as the window server cuts no layer: none past it.
        let part = match rows.layer((x, y), (width, height)) {
            cells::Shows::All => None,
            cells::Shows::Part(part) => Some(part),
            cells::Shows::Nothing => return None,
        };
        let drawn = (cells, part, scale, drawing.fonts);
        if state.drawn.as_ref() != Some(&drawn) {
            let cells = Item::Cells(drawn.0.clone());
            let items = match part {
                Some(part) => vec![Item::PushClip(part), cells, Item::PopClip],
                None => vec![cells],
            };
            let list = DisplayList {
                background: Color::default().with_alpha(0.0),
                items,
                frame: drawing.font.atlas_frame(),
            };
            surface.resize(width, height, scale);
            match drawing.renderer.draw_untimed(surface, &list) {
                Ok(true) => state.drawn = Some(drawn),
                Ok(false) => undrawn = true,
                Err(error) => {
                    eprintln!("lokyr: {error}");
                    undrawn = true;
                }
            }
        }
        let points = |pixels: f64| pixels / scale;
        Some(LayerPlace {
            origin: Point {
                x: points(x),
                y: points(y),
            },
            size: Size {
                width: points(f64::from(width)),
                height: points(f64::from(height)),
            },
            blink,
            slide: None,
        })
    });
    // Cells that did not draw, as no drawable came, leave the layer where
    // its last cells show, of no other place, which would show them over
    // other cells; the next frame draws them again, while the window shows.
    if undrawn {
        if visible {
            platform.request_frame(window);
        }
        return;
    }
    if state.place != place {
        let sent = match (&state.place, place) {
            (Some(before), Some(after))
                if before.size == after.size && before.origin != after.origin =>
            {
                Some(LayerPlace { slide, ..after })
            }
            _ => place,
        };
        platform.place_layer(window, layer, sent.as_ref());
        state.place = place;
    }
}

/// Where `one` and `other` meet; none where they do not.
fn meet(one: Rect, other: Rect) -> Option<Rect> {
    let end = |rect: Rect| {
        (
            i64::from(rect.x) + i64::from(rect.width),
            i64::from(rect.y) + i64::from(rect.height),
        )
    };
    let (x, y) = (one.x.max(other.x), one.y.max(other.y));
    let (right, bottom) = (end(one).0.min(end(other).0), end(one).1.min(end(other).1));
    let width = u32::try_from(right - i64::from(x)).ok()?;
    let height = u32::try_from(bottom - i64::from(y)).ok()?;
    (width > 0 && height > 0).then_some(Rect {
        x,
        y,
        width,
        height,
    })
}

/// The part of `rect` within `band`, from its top to its bottom; `None`
/// past it.
fn within(rect: Rect, band: Rect) -> Option<Rect> {
    let top = rect.y.max(band.y);
    let bottom = (i64::from(rect.y) + i64::from(rect.height))
        .min(i64::from(band.y) + i64::from(band.height));
    let height = u32::try_from(bottom - i64::from(top)).ok()?;
    (height > 0).then_some(Rect {
        y: top,
        height,
        ..rect
    })
}

/// `color` of its components, encoded as sRGB's are, times `factor`, past
/// white beyond 1, as a surface of extended range shows them; its opacity
/// as it is.
fn brighter(color: Color, factor: f32) -> Color {
    Color {
        red: color.red * factor,
        green: color.green * factor,
        blue: color.blue * factor,
        alpha: color.alpha,
    }
}

/// The platform's curve of `curve`.
pub(super) fn easing_of(curve: cursor::Curve) -> Easing {
    match curve {
        cursor::Curve::Linear => Easing::Linear,
        cursor::Curve::EaseIn => Easing::EaseIn,
        cursor::Curve::EaseOut => Easing::EaseOut,
        cursor::Curve::EaseInOut => Easing::EaseInOut,
    }
}

/// The platform's blink of `pattern`, from `start`.
fn blink_of(pattern: cursor::Pattern, start: Instant) -> PlatformBlink {
    let easing = easing_of;
    PlatformBlink {
        start,
        visible: pattern.visible,
        fade_out: pattern.fade_out,
        fade_out_curve: easing(pattern.fade_out_curve),
        hidden: pattern.hidden,
        fade_in: pattern.fade_in,
        fade_in_curve: easing(pattern.fade_in_curve),
    }
}

/// Whether `pane`, `id`, which the plugins were told the pointer is over,
/// shows its rows at another share of a row than `share`, its last frame's,
/// as they scroll by pixels.
fn shifted_under(told: Option<PointerTold>, id: PaneId, pane: &Pane, share: f32) -> bool {
    told.is_some_and(|(over, _, _)| over == id) && pane.snapshot().fraction() != share
}

/// Whether the last update of `pane`, of the id `id`, changed the text
/// under the pointer that the plugins were told of, `told`: its row, or
/// the rows that scrolled under it.
fn text_changed_under(told: Option<PointerTold>, id: PaneId, pane: &Pane) -> bool {
    let Some((over, Some((_, row)), _)) = told else {
        return false;
    };
    let snapshot = pane.snapshot();
    if over != id {
        return false;
    }
    if snapshot.scrolled() != 0 {
        return true;
    }
    snapshot.view_y(row).is_some_and(|y| snapshot.changed(y))
}

/// The title of a floating pane's plain header: its header's title as the
/// workspace kept it, of no look at the processes a frame, of no character
/// that hides or moves the text around it and of [`HEADER_TEXT`] at most,
/// as a card's, of the plugin that opened it first.
pub(super) fn plain_header_title(shown: &Pane) -> String {
    let title = shown
        .kept_header()
        .map_or_default(|title| lokyr_kernel::plugins::text::cleaned(title, HEADER_TEXT, false));
    opened_by(shown, title)
}

/// The folder of a floating card's header, of its pane's label: as the
/// label shows it, after the name of the other machine that it is on, of no
/// character that hides or moves the text around it and of
/// [`HEADER_TEXT`] at most; none of no folder.
pub(super) fn card_folder(label: &lokyr_kernel::plugins::host::PaneLabel) -> Option<String> {
    label
        .shown_folder()
        .map(|folder| lokyr_kernel::plugins::text::cleaned(&folder, HEADER_TEXT, false))
}

/// `title`, of a floating pane's header, of the plugin that opened it, a
/// popup, first, so that no title of its program passes for Lokyr's own.
pub(super) fn opened_by(pane: &Pane, title: String) -> String {
    match pane.opener() {
        Some(plugin) if title.is_empty() => plugin.to_owned(),
        Some(plugin) => format!("{plugin} · {title}"),
        None => title,
    }
}
