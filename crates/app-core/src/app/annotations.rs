//! Annotations: Edit › Annotate…, and the context menu's, asks for a note
//! of the selection's text, which the pane's terminal keeps on its cells,
//! a dotted line under them of the theme's `annotation`; the note shows in
//! a tooltip as the pointer rests over the text, and the context menu over
//! it edits the note or takes the annotation away. The scrollback that a
//! pane keeps at the quit keeps them.

use std::time::Instant;

use lokyr_kernel::commands::{Args, Code, Error, Value};
use lokyr_kernel::l10n::Arg;
use lokyr_kernel::workspace::PaneId;
use lokyr_platform_core::{Alert, AlertId, AlertStyle, Platform, Point, WindowId};

use super::App;
use super::menus::shortened;
use crate::drawing::Backend;

/// The most characters of the annotated text that the question names.
const QUESTION_TEXT: usize = 40;

/// The note of the annotation that the pointer rests over, which shows in
/// a tooltip once it rested [`lokyr_ui_core::tooltip::DELAY`]: its pane,
/// its id, its note, where the pointer is, or was as it showed, in the
/// window's pixels, since when it rests there, and whether it shows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NoteTip {
    pub(crate) pane: PaneId,
    pub(crate) id: u64,
    pub(crate) note: String,
    pub(crate) at: (f32, f32),
    pub(crate) since: Instant,
    pub(crate) shown: bool,
}

impl NoteTip {
    /// When it shows, while it waits.
    pub(crate) fn deadline(&self) -> Option<Instant> {
        (!self.shown).then(|| self.since + lokyr_ui_core::tooltip::DELAY)
    }
}

/// A question of a note that shows: the window that it shows on, the pane,
/// the annotation, and whether the question made it, which its cancel
/// takes away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct NoteAsk {
    pub(super) window: WindowId,
    pane: PaneId,
    id: u64,
    new: bool,
}

/// The cell of `args`, its `column` and its `row`'s number.
fn cell_of(args: &Args) -> Result<(u16, i64), Error> {
    match (args.get("column"), args.get("row")) {
        (Some(&Value::Integer(column)), Some(&Value::Integer(row))) => {
            let column = u16::try_from(column)
                .map_err(|_| Error::new(Code::WrongKind, format!("no column {column}")))?;
            Ok((column, row))
        }
        _ => Err(Error::new(Code::MissingArgument, "a cell's column and row")),
    }
}

impl<B: Backend> App<B> {
    /// The window that acts, or has the focus, and its pane with the
    /// keyboard.
    fn annotating(&self, platform: &dyn Platform) -> Result<(WindowId, PaneId), Error> {
        let window = self
            .acting
            .or_else(|| platform.focused_window())
            .filter(|window| self.windows.contains_key(window))
            .ok_or_else(|| Error::new(Code::Failed, "no window has the focus"))?;
        let pane = self
            .focused(window)
            .ok_or_else(|| Error::new(Code::Failed, "the window has no pane"))?;
        Ok((window, pane))
    }

    /// Annotates the selection's text of the pane with the keyboard, and
    /// asks for its note, the dotted line under it as the question shows.
    pub(super) fn annotate(&mut self, platform: &mut dyn Platform) -> Result<(), Error> {
        let (window, pane) = self.annotating(platform)?;
        if self.note_asks.values().any(|ask| ask.window == window) {
            return Ok(());
        }
        let shown = self
            .workspace
            .pane(pane)
            .ok_or_else(|| Error::new(Code::Failed, "the pane closed"))?;
        // A selection that takes none rings the pane's bell, as Edit ›
        // Annotate… stays enabled of any selection.
        let Some(id) = shown.annotate_selection("") else {
            self.ring(platform, pane);
            return Err(Error::new(
                Code::Failed,
                "the selection takes no annotation: of the alternate screen, all blank, \
                 too long, or over another one",
            ));
        };
        let text = shown.annotated_text(id).unwrap_or_default();
        platform.request_frame(window);
        self.ask_note(platform, (window, pane, id), &text, "", true);
        Ok(())
    }

    /// Asks for a new note of the annotation at the cell of `args`, in the
    /// pane with the keyboard, which holds its note now.
    pub(super) fn edit_note(
        &mut self,
        platform: &mut dyn Platform,
        args: &Args,
    ) -> Result<(), Error> {
        let (window, pane) = self.annotating(platform)?;
        let cell = cell_of(args)?;
        if self.note_asks.values().any(|ask| ask.window == window) {
            return Ok(());
        }
        let (id, note, text) = self
            .workspace
            .pane(pane)
            .and_then(|shown| shown.annotation_at(cell))
            .ok_or_else(|| Error::new(Code::Failed, "no annotation holds the cell"))?;
        self.ask_note(platform, (window, pane, id), &text, &note, false);
        Ok(())
    }

    /// Takes the annotation at the cell of `args` away, of the pane with
    /// the keyboard.
    pub(super) fn remove_note(
        &mut self,
        platform: &mut dyn Platform,
        args: &Args,
    ) -> Result<(), Error> {
        let (window, pane) = self.annotating(platform)?;
        let cell = cell_of(args)?;
        let shown = self
            .workspace
            .pane(pane)
            .ok_or_else(|| Error::new(Code::Failed, "the pane closed"))?;
        let (id, ..) = shown
            .annotation_at(cell)
            .ok_or_else(|| Error::new(Code::Failed, "no annotation holds the cell"))?;
        shown.unannotate(id);
        self.forget_note_tip(id);
        platform.request_frame(window);
        Ok(())
    }

    /// Asks for the note of the annotation `id` of `pane`, on `window`, of
    /// `text`, in a field that holds `note`.
    fn ask_note(
        &mut self,
        platform: &mut dyn Platform,
        (window, pane, id): (WindowId, PaneId, u64),
        text: &str,
        note: &str,
        new: bool,
    ) {
        let text = shortened(text.lines().next().unwrap_or_default(), QUESTION_TEXT);
        let alert = Alert {
            style: AlertStyle::Informational,
            message: self
                .texts
                .text_with("annotate-message", &[("text", Arg::Text(&text))]),
            detail: self.texts.text("annotate-detail"),
            buttons: vec![
                self.texts
                    .text(if new { "annotate-add" } else { "annotate-save" }),
                self.texts.text("annotate-cancel"),
            ],
            suppression: None,
            input: Some(note.to_owned()),
        };
        let asked = platform.show_alert(Some(window), &alert);
        self.note_asks.insert(
            asked,
            NoteAsk {
                window,
                pane,
                id,
                new,
            },
        );
    }

    /// The answer to a note's question `alert`, if it is one: its first
    /// button gives the annotation the note `text`, or takes it away of an
    /// empty one; the other takes away the annotation that the question
    /// made.
    pub(super) fn note_answered(
        &mut self,
        platform: &mut dyn Platform,
        alert: AlertId,
        button: usize,
        text: Option<&str>,
    ) {
        let Some(ask) = self.note_asks.remove(&alert) else {
            return;
        };
        let Some(pane) = self.workspace.pane(ask.pane) else {
            return;
        };
        let note = text.map_or_default(str::trim);
        if button == 0 && !note.is_empty() {
            pane.set_note(ask.id, note);
        } else if button == 0 || ask.new {
            pane.unannotate(ask.id);
        }
        self.forget_note_tip(ask.id);
        platform.request_frame(ask.window);
    }

    /// The pointer is at `position` over `window`, or left its panes: the
    /// note of the annotation that it is over waits to show, at once if
    /// it is the one that shows, and the one that showed hides.
    pub(super) fn note_hovered(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        position: Option<Point>,
    ) {
        let over = position.and_then(|position| self.note_under(platform, window, position));
        let Some(scale) = platform.window_size(window).map(|size| size.scale) else {
            return;
        };
        let Some(state) = self.windows.get_mut(&window) else {
            return;
        };
        let was_shown = state.note_tip.as_ref().is_some_and(|tip| tip.shown);
        match (&mut state.note_tip, over) {
            (Some(tip), Some((pane, id, _))) if tip.pane == pane && tip.id == id => {
                // A tooltip that shows stays where it showed.
                if !tip.shown
                    && let Some(position) = position
                {
                    tip.at = ((position.x * scale) as f32, (position.y * scale) as f32);
                }
            }
            (tip, over) => {
                *tip = over
                    .zip(position)
                    .map(|((pane, id, note), position)| NoteTip {
                        pane,
                        id,
                        note,
                        at: ((position.x * scale) as f32, (position.y * scale) as f32),
                        since: Instant::now(),
                        shown: false,
                    });
                if was_shown {
                    platform.request_frame(window);
                }
            }
        }
        self.wake_for_tooltips(platform);
    }

    /// The annotation of a pane of `window` under `position`, as its last
    /// frame showed it: its pane, its id and its note.
    fn note_under(
        &self,
        platform: &dyn Platform,
        window: WindowId,
        position: Point,
    ) -> Option<(PaneId, u64, String)> {
        let id = self.pane_at(platform, window, position)?;
        let pane = self.workspace.pane(id)?;
        let spans = pane.snapshot().annotations();
        if spans.is_empty() {
            return None;
        }
        let pointer = self.pointer_in(platform, window, id, position)?;
        let span = spans.iter().find(|span| {
            span.row == pointer.row && (span.first..=span.last).contains(&pointer.col)
        })?;
        let note = pane.note(span.id).filter(|note| !note.is_empty())?;
        Some((id, span.id, note))
    }

    /// Hides the note's tooltip of `window`, as a press, a key or a scroll
    /// does, until the pointer comes over an annotation again.
    pub(super) fn dismiss_note_tip(&mut self, platform: &mut dyn Platform, window: WindowId) {
        if let Some(state) = self.windows.get_mut(&window)
            && let Some(tip) = state.note_tip.take()
            && tip.shown
        {
            platform.request_frame(window);
        }
    }

    /// Forgets the tooltips of the annotation `id`, whose note changed or
    /// which went.
    fn forget_note_tip(&mut self, id: u64) {
        for state in self.windows.values_mut() {
            if state.note_tip.as_ref().is_some_and(|tip| tip.id == id) {
                state.note_tip = None;
            }
        }
    }
}
