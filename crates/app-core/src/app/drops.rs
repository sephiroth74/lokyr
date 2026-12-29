//! What is dragged over the windows from other applications, and dropped
//! on them: the program of the pane under the pointer takes it where it
//! asked for it, as it would the mouse; else files paste their paths there,
//! or offer to go to a tailnet host, and text pastes as a paste does. The
//! pane that it is dragged out of takes none of it.

use lokyr_kernel::workspace::drops::{Drag, Dropped as Given, FILES};
use lokyr_kernel::workspace::{Pane, PaneId};
use lokyr_platform_core::{DragAnswer, Dragged, Dropped, Platform, Point, WindowId};
use lokyr_vt_core::terminal::DropAction;

use super::App;
use super::input::on_screen;
use crate::drawing::Backend;
use crate::mouse;

/// The most bytes of the data that a drop gives a program beside its files,
/// of all its types.
const MOST_DATA: usize = if cfg!(test) { 64 } else { 64 << 20 };

/// What is dragged over a window.
#[derive(Clone, Debug)]
pub(crate) struct Dragging {
    /// The pane whose program is told of it.
    pane: Option<PaneId>,
    /// The pane that a drop goes to otherwise: none where it takes none.
    onto: Option<PaneId>,
    dragged: Dragged,
}

impl<B: Backend> App<B> {
    /// `dragged` is over `window`: the program of the pane under it learns
    /// of it, if it asked, and the one that it left does too; what a drop
    /// there would do is answered.
    pub(super) fn dragged_over(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        dragged: Dragged,
    ) {
        let onto = self
            .drop_place(platform, window, dragged.position)
            .filter(|&pane| !self.drags_out_of(pane));
        let pastes = onto.is_some() && dragged.pastes();
        let pane = self.program_under(platform, window, &dragged);
        let Some(state) = self.windows.get_mut(&window) else {
            return;
        };
        let before = state.dragged.replace(Dragging {
            pane,
            onto,
            dragged,
        });
        if let Some(left) = before.and_then(|before| before.pane)
            && Some(left) != pane
            && let Some(left) = self.workspace.pane(left)
        {
            left.drag_left();
        }
        let action = self.with_drag(platform, window, Pane::drag).flatten();
        let answer = match action {
            Some(DropAction::Refuse) => DragAnswer::Refuse,
            Some(DropAction::Move) => DragAnswer::Move,
            Some(DropAction::Copy) => DragAnswer::Copy,
            None if pastes => DragAnswer::Copy,
            None => DragAnswer::Refuse,
        };
        platform.answer_drag(window, answer);
    }

    /// What was dragged over `window` left it.
    pub(super) fn drag_left(&mut self, window: WindowId) {
        let dragging = self
            .windows
            .get_mut(&window)
            .and_then(|state| state.dragged.take());
        if let Some(pane) = dragging
            .and_then(|dragging| dragging.pane)
            .and_then(|pane| self.workspace.pane(pane))
        {
            pane.drag_left();
        }
    }

    /// A drop on `window`: the program under it that asked for it takes it;
    /// else files paste their paths, as a shell's arguments, or, on a pane
    /// whose shell runs on a tailnet host, offer to go there with Taildrop;
    /// text pastes as a paste does: into the pane under it, which takes the
    /// keyboard, as a click there would give it.
    pub(super) fn dropped(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        dropped: Dropped,
    ) {
        // One that comes of no drag goes to the pane with the keyboard.
        let onto = match self
            .windows
            .get(&window)
            .and_then(|state| state.dragged.as_ref())
        {
            Some(dragging) => dragging.onto,
            None => self.focused(window),
        };
        if self.dropped_on_program(platform, window, &dropped) {
            return;
        }
        let Some(onto) = onto else {
            return;
        };
        if self.focused(window) != Some(onto) {
            self.focus_pane(platform, window, onto);
        }
        match dropped {
            Dropped::Files(files) => {
                if !self.offer_taildrop(platform, window, &files) {
                    self.paste_dropped(platform, window, &files);
                }
            }
            Dropped::Text(text) => self.paste_into(platform, window, text),
            Dropped::Other => {}
        }
    }

    /// Gives `dropped` on `window` to the program that its drag was told
    /// to, if one was; whether it is the program's, though it refused it.
    fn dropped_on_program(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        dropped: &Dropped,
    ) -> bool {
        let taken = self.with_drag(platform, window, |pane, drag| {
            let Some(types) = pane.drop_types() else {
                let refused = pane.takes_drops();
                pane.drag_left();
                return Ok(refused);
            };
            let files = match dropped {
                Dropped::Files(files) => files.clone(),
                Dropped::Text(_) | Dropped::Other => Vec::new(),
            };
            let mut room = MOST_DATA;
            let mut data = Vec::new();
            for kind in types {
                // The files go by their paths, which need no data.
                if kind == FILES && !files.is_empty() {
                    continue;
                }
                if let Some(bytes) = platform.dragged_data(window, &kind, room) {
                    room -= bytes.len();
                    data.push((kind, bytes));
                }
            }
            pane.drop_on(drag, Given { files, data })
        });
        if let Some(state) = self.windows.get_mut(&window) {
            state.dragged = None;
        }
        match taken {
            Some(Ok(taken)) => taken,
            Some(Err(error)) => {
                eprintln!("lokyr: the drop did not reach its program: {error}");
                true
            }
            None => false,
        }
    }

    /// The pane that a drop at `position` over `window` goes to: the one
    /// there, by its text, its scroll bar or its padding, or the one with
    /// the keyboard, over none or over a view of the window's own, as a
    /// panel's.
    fn drop_place(
        &self,
        platform: &dyn Platform,
        window: WindowId,
        position: Point,
    ) -> Option<PaneId> {
        if self.over_view(platform, window, position) {
            return self.focused(window);
        }
        self.pane_under(platform, window, position)
    }

    /// The pane under `dragged`, over `window`, whose program asked for
    /// what is dragged there: none while Shift is down, which keeps the
    /// mouse from the programs too, nor under a view of the window's own,
    /// as a panel's, nor of what the program drags out of it itself.
    fn program_under(
        &self,
        platform: &dyn Platform,
        window: WindowId,
        dragged: &Dragged,
    ) -> Option<PaneId> {
        let position = dragged.position;
        if dragged.mods.shift || self.over_view(platform, window, position) {
            return None;
        }
        self.pane_at(platform, window, position)
            .or_else(|| self.bar_pane_at(platform, window, position))
            .or_else(|| self.card_at(platform, window, position))
            .filter(|&pane| !self.drags_out_of(pane))
            .filter(|&pane| self.workspace.pane(pane).is_some_and(Pane::takes_drops))
    }

    /// Runs `act` with the pane whose program is told of what is dragged
    /// over `window`, and with what is dragged as its program is told of
    /// it; none where no program is.
    fn with_drag<T>(
        &self,
        platform: &dyn Platform,
        window: WindowId,
        act: impl FnOnce(&Pane, &Drag<'_>) -> T,
    ) -> Option<T> {
        let Dragging { pane, dragged, .. } = self.windows.get(&window)?.dragged.as_ref()?;
        let id = (*pane)?;
        let pointer = self.pointer_in(platform, window, id, dragged.position)?;
        let pane = self.workspace.pane(id)?;
        // Over the scrollback, at the screen's top row.
        let pointer = on_screen(pane, pointer).unwrap_or(mouse::at_top(pointer));
        let mut types = dragged.types.clone();
        if dragged.files {
            types.insert(0, FILES.to_owned());
        }
        let drag = Drag {
            cell: (pointer.col, pointer.row),
            pixel: (pointer.x, pointer.y),
            copies: dragged.copies,
            moves: dragged.moves,
            types: &types,
            files: dragged.files,
        };
        Some(act(pane, &drag))
    }
}
