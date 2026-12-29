//! What a pane's program drags out of its terminal, onto any application:
//! it learns that the user drags from it, as the left button goes down
//! over it and the pointer moves, then asks for its drag to start, which
//! the system carries until the user lets go. A program starts none of its
//! own, and Shift keeps the press for the terminal, as it does the mouse.

use std::sync::Arc;

use lokyr_kernel::plugins::ImageSpec;
use lokyr_kernel::plugins::image::{CellRow, ImageBackground};
use lokyr_kernel::workspace::drags::{DragAsk, DragOut as Offered};
use lokyr_kernel::workspace::{Pane, PaneId};
use lokyr_platform_core::{Appearance, DragOut, DragOutEnd, Pixels, Platform, Point, WindowId};
use lokyr_ui_core::pointer::DRAG_THRESHOLD;
use lokyr_vt_core::terminal::{DragPicture, DropAction};

use super::input::on_screen;
use super::{App, images};
use crate::drawing::Backend;
use crate::mouse::Pointer;

/// The most characters that show of a picture's text.
const MOST_SHOWN: usize = 64;

/// The least and the most that a picture's text is sized, of the
/// terminal's text.
const SIZES: (f32, f32) = (0.5, 4.0);

/// A drag that a pane's program may start, or started: one at a time, as
/// the pointer is one.
#[derive(Debug)]
pub(crate) struct Pull {
    window: WindowId,
    pane: PaneId,
    stage: Stage,
}

/// How far a drag is.
#[derive(Debug)]
enum Stage {
    /// The left button went down, at the point, over the program's screen,
    /// at the pointer's cell.
    Pressed(Point, Pointer),
    /// The program learned that the user drags.
    Pulled,
    /// The system drags what the program gave, of these pictures.
    Going(Vec<DragPicture>),
}

impl<B: Backend> App<B> {
    /// The left button went down at `position` over `window`: the program
    /// of the pane there may start a drag once the pointer moves, if it has
    /// something to drag by then.
    pub(super) fn arm_drag_out(
        &mut self,
        platform: &dyn Platform,
        window: WindowId,
        position: Point,
    ) {
        self.drag_out = None;
        // Another button that a program holds keeps the mouse as it is.
        let holds = self
            .windows
            .get(&window)
            .is_none_or(|state| state.mouse.holder().is_some());
        if holds {
            return;
        }
        let Some(pane) = self.pane_at(platform, window, position) else {
            return;
        };
        let pointer = self.workspace.pane(pane).and_then(|shown| {
            // The scrollback's cells are not the program's.
            let pointer = self.pointer_in(platform, window, pane, position)?;
            on_screen(shown, pointer)
        });
        self.drag_out = pointer.map(|pointer| Pull {
            window,
            pane,
            stage: Stage::Pressed(position, pointer),
        });
    }

    /// The pointer moved to `position` over `window`: the program under the
    /// button's press learns that the user drags from there, past a click's
    /// tremor.
    pub(super) fn pull_drag_out(&mut self, window: WindowId, position: Point) {
        let Some(pull) = self.drag_out.as_mut().filter(|pull| pull.window == window) else {
            return;
        };
        let Stage::Pressed(from, pointer) = pull.stage else {
            return;
        };
        let moved = (position.x - from.x).hypot(position.y - from.y);
        if moved < f64::from(DRAG_THRESHOLD) {
            return;
        }
        let (cell, pixel) = ((pointer.col, pointer.row), (pointer.x, pointer.y));
        let pulled = self
            .workspace
            .pane(pull.pane)
            .is_some_and(|pane| pane.pull_drag(cell, pixel));
        if pulled {
            pull.stage = Stage::Pulled;
        } else {
            self.drag_out = None;
        }
    }

    /// The left button went up over `window`, or its release goes
    /// elsewhere: a drag that did not start yet does not.
    pub(super) fn let_drag_out_go(&mut self, window: WindowId) {
        let waits =
            |pull: &mut Pull| pull.window == window && !matches!(pull.stage, Stage::Going(_));
        if let Some(pull) = self.drag_out.take_if(waits)
            && matches!(pull.stage, Stage::Pulled)
            && let Some(pane) = self.workspace.pane(pull.pane)
        {
            pane.let_drag_go();
        }
    }

    /// Whether the system drags something out of `window`.
    pub(super) fn drags_out(&self, window: WindowId) -> bool {
        self.dragged_out()
            .is_some_and(|(dragged, _)| dragged == window)
    }

    /// Whether the system drags something out of `pane`, on which nothing
    /// of it drops.
    pub(super) fn drags_out_of(&self, pane: PaneId) -> bool {
        self.dragged_out().is_some_and(|(_, from)| from == pane)
    }

    /// The window and the pane that the system drags something out of, if
    /// it does.
    fn dragged_out(&self) -> Option<(WindowId, PaneId)> {
        self.drag_out
            .as_ref()
            .filter(|pull| matches!(pull.stage, Stage::Going(_)))
            .map(|pull| (pull.window, pull.pane))
    }

    /// The program of the pane `id` asked something of its drag.
    pub(super) fn drag_out_asked(&mut self, platform: &mut dyn Platform, id: PaneId) {
        let asks = self.workspace.pane(id).map_or_default(Pane::take_drag_asks);
        for ask in asks {
            match ask {
                DragAsk::Start(offered) => self.start_drag_out(platform, id, *offered),
                DragAsk::Show(place) => {
                    let Some(Pull {
                        window,
                        pane,
                        stage: Stage::Going(pictures),
                    }) = &self.drag_out
                    else {
                        continue;
                    };
                    if *pane != id {
                        continue;
                    }
                    let (window, picture) = (*window, pictures.get(place).cloned());
                    let picture =
                        picture.and_then(|picture| self.drag_picture(platform, window, &picture));
                    platform.show_drag_out(window, picture);
                }
                DragAsk::Cancel => {
                    if let Some((window, pane)) = self.dragged_out()
                        && pane == id
                    {
                        platform.cancel_drag_out(window);
                    }
                }
            }
        }
    }

    /// Starts the drag of what the program of the pane `id` `offered`,
    /// while the user holds the button down that they drag from it with:
    /// nothing else that the press began goes on, as a selection.
    fn start_drag_out(&mut self, platform: &mut dyn Platform, id: PaneId, offered: Offered) {
        let pulled = self
            .drag_out
            .as_ref()
            .filter(|pull| pull.pane == id && matches!(pull.stage, Stage::Pulled))
            .map(|pull| pull.window);
        let Some(window) = pulled else {
            if let Some(pane) = self.workspace.pane(id) {
                pane.refuse_drag("EPERM", "the user drags nothing from the terminal");
            }
            return;
        };
        let picture = offered
            .pictures
            .get(offered.shown)
            .and_then(|picture| self.drag_picture(platform, window, picture));
        let Some(pane) = self.workspace.pane(id) else {
            return;
        };
        // One that the program gave up meanwhile does not start.
        if !pane.start_drag() {
            return;
        }
        let data = offered.data.into_iter().map(|(kind, data)| {
            let read: lokyr_platform_core::DragOutData = Arc::new(move || data.read());
            (kind, read)
        });
        let drag = DragOut {
            copies: offered.copies,
            moves: offered.moves,
            file_may_wait: offered
                .files
                .first()
                .is_some_and(|file| lokyr_pty::may_wait(file)),
            files: offered.files,
            links: offered.links,
            data: data.collect(),
            picture,
        };
        if !platform.start_drag_out(window, drag) {
            pane.refuse_drag("EPERM", "the button went up already");
            return;
        }
        if let Some(state) = self.windows.get_mut(&window)
            && state
                .selecting
                .take_if(|selecting| selecting.held)
                .is_some()
        {
            pane.clear_selection();
            platform.request_frame(window);
        }
        self.drag_out = Some(Pull {
            window,
            pane: id,
            stage: Stage::Going(offered.pictures),
        });
    }

    /// What was dragged out of `window` was let go: its program learns what
    /// became of it, then of the button's release, which the window did not
    /// hear of.
    pub(super) fn drag_out_ended(&mut self, window: WindowId, end: DragOutEnd) {
        let going =
            |pull: &mut Pull| pull.window == window && matches!(pull.stage, Stage::Going(_));
        if let Some(pull) = self.drag_out.take_if(going)
            && let Some(pane) = self.workspace.pane(pull.pane)
        {
            let action = match end {
                DragOutEnd::Copied => Some(DropAction::Copy),
                DragOutEnd::Moved => Some(DropAction::Move),
                DragOutEnd::Nothing | DragOutEnd::Taken => None,
            };
            pane.end_drag(end != DragOutEnd::Nothing, action);
        }
        self.let_buttons_go(window);
    }

    /// `window` closes: what its program drags out of it, if something,
    /// ends for the program, and is given up, so that nothing takes it once
    /// the program is gone.
    pub(super) fn leave_drag_out(&mut self, platform: &mut dyn Platform, window: WindowId) {
        self.let_drag_out_go(window);
        if self.drags_out(window) {
            platform.cancel_drag_out(window);
            self.drag_out_ended(window, DragOutEnd::Nothing);
        }
    }

    /// Gives up what the system drags out of a pane that closed, as its
    /// program goes.
    pub(super) fn give_up_gone_drag_out(&mut self, platform: &mut dyn Platform) {
        if let Some(pull) = self
            .drag_out
            .take_if(|pull| self.workspace.pane(pull.pane).is_none())
            && matches!(pull.stage, Stage::Going(_))
        {
            platform.cancel_drag_out(pull.window);
        }
    }

    /// The pixels of `picture`, as it shows at the pointer over `window`:
    /// a text, as an icon's character, drawn in the terminal's font in the
    /// middle of a card of its colors; none of one that does not read, or
    /// where the app draws nothing.
    fn drag_picture(
        &mut self,
        platform: &dyn Platform,
        window: WindowId,
        picture: &DragPicture,
    ) -> Option<Pixels> {
        match picture {
            DragPicture::Pixels {
                width,
                height,
                rgba,
            } => Some(Pixels {
                width: *width,
                height: *height,
                rgba: premultiplied(rgba),
            }),
            DragPicture::Png(bytes) => platform.decode_image(bytes),
            DragPicture::Text { text, size } => {
                if text.is_empty() {
                    return None;
                }
                let dark = platform.appearance() == Appearance::Dark;
                let scale = platform.window_scale(window)? as f32 * text_size(*size);
                let card = ImageSpec {
                    rows: vec![CellRow {
                        text: shortened(text),
                        runs: Vec::new(),
                    }],
                    rounded: true,
                    background: ImageBackground::Clear,
                    ..ImageSpec::default()
                };
                let mut painter = images::ImagePainter::new(
                    self.drawing.as_mut(),
                    (&mut self.pictures, &mut self.last_image),
                    &self.theme.variant(dark).colors,
                    &self.config,
                    scale,
                );
                let drawn = painter.draw_centered(&card);
                drawn.ok().map(|drawn| drawn.pixels)
            }
        }
    }
}

/// `rgba`, whose opacity is not multiplied into its colors, with it
/// multiplied into them.
fn premultiplied(rgba: &[u8]) -> Vec<u8> {
    let mut pixels = rgba.to_vec();
    for [red, green, blue, alpha] in pixels.as_chunks_mut::<4>().0 {
        for color in [red, green, blue] {
            let of = u32::from(*color) * u32::from(*alpha);
            // Within 255, as a share of it.
            *color = ((of + 127) / 255) as u8;
        }
    }
    pixels
}

/// How much larger than the terminal's text a picture's is, of `size`, the
/// first over the second.
fn text_size((over, under): (u32, u32)) -> f32 {
    (over as f32 / under.max(1) as f32).clamp(SIZES.0, SIZES.1)
}

/// `text`, cut of an ellipsis past the most that shows.
fn shortened(text: &str) -> String {
    match text.char_indices().nth(MOST_SHOWN) {
        Some((cut, _)) => format!("{}…", text[..cut].trim_end()),
        None => text.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_s_opacity_is_multiplied_into_its_colors() {
        let straight = [
            255, 100, 0, 255, 255, 100, 0, 128, 255, 100, 1, 0, 9, 9, 9, 255,
        ];
        assert_eq!(
            premultiplied(&straight),
            [255, 100, 0, 255, 128, 50, 0, 128, 0, 0, 0, 0, 9, 9, 9, 255]
        );
        assert!(premultiplied(&[]).is_empty());
    }

    #[test]
    fn a_picture_s_text_is_sized_and_cut_within_its_bounds() {
        for (size, expected) in [
            ((1, 1), 1.0),
            ((6, 4), 1.5),
            ((3, 0), 3.0),
            ((1, 100), 0.5),
            ((6, 1), 4.0),
            ((u32::MAX, 1), 4.0),
        ] {
            assert_eq!(text_size(size), expected, "{size:?}");
        }
        assert_eq!(shortened("a file.txt"), "a file.txt");
        let most = "è".repeat(MOST_SHOWN);
        assert_eq!(shortened(&most), most);
        assert_eq!(shortened(&format!("{most}x")), format!("{most}…"));
        let spaced = format!("{} b", "a".repeat(MOST_SHOWN - 1));
        assert_eq!(
            shortened(&spaced),
            format!("{}…", "a".repeat(MOST_SHOWN - 1))
        );
    }
}
