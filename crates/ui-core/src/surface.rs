//! A view tree as a host shows it, a window's content or a panel's: its
//! tree and its layout, and what the pointer, the keyboard and the input
//! method do to it, its fields', lists', widgets' and scroll areas' state,
//! and its tooltip. The host keeps the keyboard's focus, which goes across
//! the surfaces of a window, the clipboard and the platform's composition,
//! which the surface tells it to end; the events go to the view's plugin.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use lokyr_plugin_sdk::host::TabId;
use lokyr_plugin_sdk::view::{Key, Kind, Node, UiEventKind};
use lokyr_render_core::{Item, Rect};
use lokyr_text_core::FontBackend;
use lokyr_vt_core::input::KeyEvent;

use crate::animation::Animations;
use crate::field::{Carets, Clipboard, Fields};
use crate::font::Font;
use crate::layout::{Frame, Layout, Measure, Room};
use crate::list::{self, Lists};
use crate::paint::{self, Shown};
use crate::pointer::{self, Button, NodeEvent, Pointer};
use crate::progress::{self, FillArea, SweepArea};
use crate::slider::Sliders;
use crate::theme::Tokens;
use crate::tooltip::Tooltip;
use crate::tree::{Invalid, NodeId, Tree};
use crate::{tabs, widget};

/// A view tree as a host shows it, and its state.
pub struct Surface {
    /// Its tree.
    pub tree: Tree,
    /// Its layout.
    pub layout: Layout,
    /// The pointer over it.
    pub pointer: Pointer,
    /// Its fields.
    pub fields: Fields,
    /// Its lists.
    pub lists: Lists,
    /// Its sliders.
    pub sliders: Sliders,
    /// Its tooltip.
    pub tooltip: Tooltip,
    /// Its nodes' transitions.
    pub animations: Animations,
    /// Whether the platform's window server draws the fills of its
    /// progresses that are not indeterminate, which its paint then leaves
    /// out, as [`Surface::fills`] gives them, so that a change of their
    /// value slides with no frame of the host's.
    pub fills_apart: bool,
    /// The progresses whose fills and moving parts its paint draws while
    /// the window server draws the others, as something drawn over them
    /// covers them, which the host finds.
    pub covered: BTreeSet<NodeId>,
    /// Whether the pointer changed what shows without an event, as the row
    /// of a menu's list that it hovers, which a frame shows.
    repaint: bool,
    /// Whether each text of lines was cut at the last layout, by its node,
    /// as its plugin was told.
    cuts: BTreeMap<NodeId, bool>,
    /// The pop-up button whose menu a press, a key or accessibility asked
    /// for, which the host has not opened yet.
    pop_up_asked: Option<NodeId>,
    /// The pop-up button whose menu the host shows, which shows pressed.
    pop_up_open: Option<NodeId>,
    /// The list or the scroll area that the last scroll scrolled, or the
    /// node of a key that learned of it, which the later scrolls of a
    /// trackpad's gesture and of its momentum keep to.
    gesture: Option<NodeId>,
}

/// What a press of the pointer did to a surface.
#[derive(Debug, Default)]
pub struct Pressed {
    /// The events of its nodes.
    pub events: Vec<NodeEvent>,
    /// The nodes under the pointer, from the root, of which the host gives
    /// the keyboard's focus to the innermost that takes it.
    pub path: Vec<NodeId>,
    /// Whether it kept a field's composition as it stood, which the host
    /// tells the platform's input method to forget.
    pub composition_kept: bool,
}

impl Surface {
    /// An empty surface, at `scale` pixels a point.
    pub fn new(scale: f32) -> Self {
        Self {
            tree: Tree::new(),
            layout: Layout::new(scale),
            pointer: Pointer::new(),
            fields: Fields::new(),
            lists: Lists::new(),
            sliders: Sliders::new(),
            tooltip: Tooltip::new(),
            animations: Animations::new(),
            fills_apart: false,
            covered: BTreeSet::new(),
            repaint: false,
            cuts: BTreeMap::new(),
            pop_up_asked: None,
            pop_up_open: None,
            gesture: None,
        }
    }

    /// Asks for the menu of the pop-up button `node`, which the host opens
    /// once the call in progress has returned.
    pub(crate) fn pop_up(&mut self, node: NodeId) {
        self.pop_up_asked = Some(node);
    }

    /// The pop-up button whose menu a press, a key or accessibility asked
    /// for since the last time, which the host opens over it: it shows
    /// pressed until [`Surface::pop_up_closed`].
    pub fn take_pop_up(&mut self) -> Option<NodeId> {
        let node = self.pop_up_asked.take()?;
        self.pop_up_open = Some(node);
        Some(node)
    }

    /// The menu of the pop-up button that the host showed closed: the
    /// button shows as it rests. Whether one showed.
    pub fn pop_up_closed(&mut self) -> bool {
        self.pop_up_open.take().is_some()
    }

    /// Whether the pointer changed what shows without an event since the
    /// last time, as the row of a menu's list that it hovers, which a
    /// frame shows.
    pub fn take_repaint(&mut self) -> bool {
        std::mem::take(&mut self.repaint)
    }

    /// Takes `root`, its plugin's new render, diffed against the last; the
    /// last stays if the host refuses it.
    pub fn update(&mut self, root: &Node) -> Result<(), Invalid> {
        let changes = self.tree.update(root)?;
        self.layout.update(&self.tree, &changes);
        self.fields.updated(&self.tree);
        self.lists.updated(&self.tree);
        self.sliders.updated(&self.tree);
        Ok(())
    }

    /// Gives its lengths of the titlebar and of the window's buttons
    /// `room`, the window's, for its next layout.
    pub fn set_room(&mut self, room: Room) {
        self.layout.set_room(&self.tree, room);
    }

    /// Lays the tree out in `width` and `height` pixels, either as its
    /// content's where it is `None`, its texts measured by `measure`, and
    /// its lists' rows that show: the `list-range` events of the items that
    /// they ask its plugin for, and the `cut` events of its texts of lines
    /// of a key that the layout cut, or no longer cuts, as it first cuts
    /// one and each time that changes.
    pub fn lay_out(
        &mut self,
        (width, height): (Option<f32>, Option<f32>),
        measure: &mut impl Measure,
    ) -> Vec<NodeEvent> {
        self.layout.compute(&self.tree, width, height, measure);
        let mut events = self.lists.lay_out(&self.tree, &self.layout, measure);
        let cuts: BTreeMap<NodeId, bool> = self.layout.cuts(measure).into_iter().collect();
        for (&node, &cut) in &cuts {
            let told = self.cuts.get(&node).copied().unwrap_or(false);
            if let (true, Some(key)) = (told != cut, self.tree.key(node)) {
                events.push(NodeEvent {
                    node,
                    key: key.clone(),
                    kind: UiEventKind::Cut { cut },
                });
            }
        }
        self.cuts = cuts;
        events
    }

    /// Its size laid out in `width` and `height` pixels, either as its
    /// content's where it is `None`, its texts measured by `measure`, as a
    /// host measures a view before it gives it its frame: of no event, its
    /// lists' rows and its texts' cuts left as its last
    /// [`lay_out`](Surface::lay_out) left them, which its frame's layout
    /// tells.
    pub fn measure(
        &mut self,
        (width, height): (Option<f32>, Option<f32>),
        measure: &mut impl Measure,
    ) -> Option<(f32, f32)> {
        self.layout.compute(&self.tree, width, height, measure);
        self.size()
    }

    /// Its last layout, at `now`: its nodes of transitions that it moved
    /// slide, those whose opacity changed fade, and those whose hover or
    /// press changed, unless the system reduces motion, `reduced`.
    pub fn animate(&mut self, now: Instant, reduced: bool) {
        self.animations
            .reorder
            .scroll(&self.tree, &mut self.layout, now);
        self.animations
            .laid_out(&self.tree, &self.layout, now, reduced);
        self.show_pointer(now);
    }

    /// Whether a transition runs at `now`, for which the host draws a frame
    /// at each refresh of the display.
    pub fn animating(&self, now: Instant) -> bool {
        self.animations.running(now)
    }

    /// Scrolls its fields to their carets, the focused one's, and the
    /// others to their start.
    pub fn follow(&mut self, focused: Option<NodeId>, carets: &mut dyn Carets) {
        self.fields
            .follow(&self.tree, &self.layout, focused, carets);
    }

    /// The tree or its layout changed under the pointer: the hover's events.
    pub fn laid_out(&mut self) -> Vec<NodeEvent> {
        self.pointer.laid_out(&self.tree, &self.layout)
    }

    /// The pointer moved to `at`, in pixels from the tree's corner, at
    /// `now`: a field's selection that a drag makes, the hover's and the
    /// drag's events, the values that a slider's knob goes through, and
    /// when its tooltip waits for, if one does.
    pub fn moved(
        &mut self,
        at: (f32, f32),
        carets: &mut dyn Carets,
        now: Instant,
    ) -> (Vec<NodeEvent>, Option<Instant>) {
        // A field's selection that a drag changes, which a frame shows.
        if self.fields.selecting() {
            self.repaint |= self.fields.drag((&self.tree, &self.layout), at, carets);
        }
        let mut events = self.pointer.moved(&self.tree, &self.layout, at);
        events.extend(self.sliders.drag((&self.tree, &self.layout), at));
        // The row of a menu's list under the pointer, hovered.
        let list = self
            .pointer
            .hovered()
            .rfind(|&node| matches!(self.tree.kind(node), Some(Kind::List(_))));
        self.repaint |= self
            .lists
            .hover((&self.tree, &self.layout), list.map(|node| (node, at)));
        for event in &events {
            match event.kind {
                UiEventKind::DragStart => {
                    self.animations
                        .reorder
                        .lift(&self.tree, &self.layout, event.node, now);
                }
                UiEventKind::DragMove { x, y } => {
                    self.animations.reorder.drag(&self.layout, (x, y), now);
                }
                _ => {}
            }
        }
        self.show_pointer(now);
        let deadline = self
            .tooltip
            .hover(&self.tree, self.pointer.hovered(), at, now);
        (events, deadline)
    }

    /// The hovers and the press that show, at `now`: the pointer's; or,
    /// as a node is dragged among its siblings, that node's alone, which
    /// the pointer shows over wherever the layout put the others, hovered
    /// and pressed as its press left it until the button goes up, then
    /// hovered until its plugin's render puts it at its place.
    fn show_pointer(&mut self, now: Instant) {
        let reorder = &self.animations.reorder;
        if let Some(key) = reorder.lifted().cloned() {
            let pressed = reorder.dragging();
            let path: Vec<Key> =
                std::iter::successors(self.tree.by_key(&key), |&node| self.tree.parent(node))
                    .filter_map(|node| self.tree.key(node).cloned())
                    .collect();
            self.animations.hovered(path.iter().rev(), now);
            self.animations.pressed(pressed.then_some(&key), now);
            return;
        }
        self.animations.hovered(self.pointer.hovered_keys(), now);
        self.animations.pressed(self.pointer.pressing_key(), now);
    }

    /// The key of the node dragged among its siblings, while the drag is
    /// under way.
    fn lifted(&self) -> Option<Key> {
        let reorder = &self.animations.reorder;
        reorder
            .dragging()
            .then(|| reorder.raised().cloned())
            .flatten()
    }

    /// The node dragged among its siblings, drawn over them, while the drag
    /// is under way.
    pub fn lifted_node(&self) -> Option<NodeId> {
        self.tree.by_key(&self.lifted()?)
    }

    /// The box of its tooltip, while it shows, in the window's pixels, of
    /// the surface at `origin` in a window of `room`, as its paint draws
    /// it.
    pub fn tooltip_rect<B: FontBackend>(
        &self,
        font: &mut Font<B>,
        (origin, room): ((f32, f32), (f32, f32)),
    ) -> Option<Rect> {
        let (text, at) = self.tooltip.shown(&self.tree)?;
        let at = (at.0 + origin.0, at.1 + origin.1);
        Some(paint::tooltip_rect(
            font,
            text,
            (at, room),
            self.layout.scale(),
        ))
    }

    /// The node dragged that carries a tab, its key and the tab, while its
    /// drag is under way.
    pub fn carried(&self) -> Option<(Key, TabId)> {
        let key = self.lifted()?;
        let tab = self.tree.carries(self.tree.by_key(&key)?)?;
        Some((key, tab))
    }

    /// The node dragged that carries a tab left its parent's room, `out`,
    /// or came back into it, at `now`, as the host finds the pointer out of
    /// its bar or back: out, it shows nowhere, its siblings closing its
    /// room; whether it changed.
    pub fn carry_out(&mut self, out: bool, now: Instant) -> bool {
        if self.carried().is_none() {
            return false;
        }
        let changed = self.animations.reorder.carry_out(out, &self.layout, now);
        self.show_pointer(now);
        changed
    }

    /// Whether the node dragged left its parent's room, its drag under way
    /// or dropped.
    pub fn carried_out(&self) -> bool {
        self.animations.reorder.out()
    }

    /// The nodes that carry tabs open a room under the pointer, at `at`, in
    /// pixels from the tree's corner, for a tab dragged in from another
    /// surface, at `now`: its index among them, or `None` without them.
    pub fn open_room(&mut self, at: (f32, f32), now: Instant) -> Option<usize> {
        self.animations
            .reorder
            .open_room(&self.tree, &self.layout, at, now)
    }

    /// The index of the room that its nodes opened for a tab dragged in,
    /// while it is open.
    pub fn room(&self) -> Option<usize> {
        self.animations.reorder.room()
    }

    /// The room for a tab dragged in closes, at `now`, its nodes sliding
    /// back; whether one was open.
    pub fn close_room(&mut self, now: Instant) -> bool {
        self.animations.reorder.close_room(now)
    }

    /// The tab dragged in dropped in its room, at `now`, which stays until
    /// its plugin's render of the tab there: its index among the others.
    pub fn drop_room(&mut self, now: Instant) -> Option<usize> {
        self.animations.reorder.drop_room(self.tree.revision(), now)
    }

    /// The pointer left the surface, at `now`, over another or out of the
    /// window: the leaves of the nodes that it was over.
    pub fn left(&mut self, now: Instant) -> Vec<NodeEvent> {
        self.tooltip.left(now);
        self.repaint |= self.lists.hover((&self.tree, &self.layout), None);
        let events = self.pointer.left(&self.tree);
        self.show_pointer(now);
        events
    }

    /// `button` went down at `at`, in pixels from the tree's corner, of
    /// `clicks` in a row, Shift held or not: a field's composition kept as
    /// it stands; a field's caret placed, a search field emptied by its
    /// clear button, a list's row selected, a slider's knob taken, or a
    /// pop-up button's menu asked for, as macOS's opens at the press, under
    /// the primary button; the pointer's events; the tooltip hidden.
    pub fn pressed(
        &mut self,
        at: (f32, f32),
        (button, clicks, shift): (Button, u32, bool),
        carets: &mut dyn Carets,
    ) -> Pressed {
        let mut pressed = Pressed::default();
        if let Some(node) = self.fields.composing(&self.tree) {
            pressed.events = self
                .fields
                .keep_composition(&self.tree, node)
                .unwrap_or_default();
            pressed.composition_kept = true;
        }
        pressed.path = pointer::hit(&self.tree, &self.layout, at);
        if button == Button::Primary
            && let Some(&node) = pressed.path.last()
        {
            match self.tree.kind(node) {
                // A search field's clear button empties it, of no caret
                // placed.
                Some(Kind::Field(field))
                    if !field.disabled
                        && self.fields.clears_at((&self.tree, &self.layout), node, at) =>
                {
                    pressed
                        .events
                        .extend(self.fields.clear(&self.tree, node).unwrap_or_default());
                }
                Some(Kind::Field(field)) if !field.disabled => self.fields.press(
                    (&self.tree, &self.layout),
                    node,
                    (at, clicks, shift),
                    carets,
                ),
                Some(Kind::List(_)) => pressed.events.extend(self.lists.press(
                    (&self.tree, &self.layout),
                    node,
                    (at, clicks),
                )),
                Some(Kind::Slider(_)) => {
                    pressed
                        .events
                        .extend(self.sliders.press((&self.tree, &self.layout), node, at));
                }
                Some(Kind::PopUp(pop_up)) if !pop_up.disabled => self.pop_up_asked = Some(node),
                _ => {}
            }
        }
        pressed
            .events
            .extend(self.pointer.pressed(&self.tree, &self.layout, at, button));
        self.tooltip.dismiss();
        pressed
    }

    /// The app took the pointer back, at `now`, as the window lost the
    /// keyboard's focus or a key moved the focus: a drag under way is
    /// cancelled, a node dragged among its siblings sliding back, and a
    /// field's selection that a drag makes ends, as no button that is down
    /// clicks as it goes up; a slider's knob stays where the drag took it.
    pub fn cancel(&mut self, now: Instant) -> Vec<NodeEvent> {
        self.fields.release();
        self.animations.reorder.cancel(now);
        let mut events = self.pointer.cancel(&self.tree);
        events.extend(self.sliders.release(&self.tree));
        self.show_pointer(now);
        events
    }

    /// Escape in the field `node`, which has the keyboard's focus: a search
    /// field that holds text empties, its events; `None` of one that holds
    /// none, which Escape then leaves, or of another node.
    pub fn escape_search(&mut self, node: NodeId) -> Option<Vec<NodeEvent>> {
        self.fields.clear(&self.tree, node)
    }

    /// Escape, at `now`: the drag of a node among its siblings under way
    /// ends, the node sliding back to its place, which takes the key, the
    /// drag's cancel its event; `None` without one.
    pub fn escape(&mut self, now: Instant) -> Option<Vec<NodeEvent>> {
        self.lifted()?;
        Some(self.cancel(now))
    }

    /// `button` went up at `at`, of `clicks` in a row, at `now`: a field's
    /// selection ends; the pointer's events, a click's or a drag's end,
    /// which a reorder of the node dragged among its siblings comes before,
    /// if it dropped at another place; the last value of a slider's knob
    /// let go.
    pub fn released(
        &mut self,
        at: (f32, f32),
        (button, clicks): (Button, u32),
        now: Instant,
    ) -> Vec<NodeEvent> {
        if button == Button::Primary {
            self.fields.release();
        }
        let dropped = match button {
            Button::Primary if self.lifted().is_some() => {
                self.animations.reorder.drop(self.tree.revision(), now)
            }
            _ => None,
        };
        let mut events = self
            .pointer
            .released(&self.tree, &self.layout, at, button, clicks);
        if let Some(index) = dropped
            && let Some(end) = events
                .iter()
                .position(|event| matches!(event.kind, UiEventKind::DragEnd { .. }))
        {
            let reorder = NodeEvent {
                kind: UiEventKind::Reorder { index },
                ..events[end].clone()
            };
            events.insert(end, reorder);
        }
        if button == Button::Primary {
            events.extend(self.sliders.release(&self.tree));
        }
        self.show_pointer(now);
        events
    }

    /// Whether a list or a scroll area under `at` would scroll, of the
    /// innermost under the pointer.
    pub fn scrolls_at(&self, at: (f32, f32)) -> bool {
        let path = pointer::hit(&self.tree, &self.layout, at);
        list::scrollable(&self.tree, &path).is_some()
    }

    /// A wheel or a trackpad scrolled at `at`, `delta` points across and
    /// towards the content above, at `now`: the innermost list or scroll
    /// area under the pointer scrolls, its indicator showing, and the hover
    /// follows; another node learns of the scroll. The tooltip hides. What
    /// it scrolled is the gesture's, which [`Surface::scrolled_on`] keeps
    /// to.
    pub fn scrolled(&mut self, at: (f32, f32), delta: (f32, f32), now: Instant) -> Vec<NodeEvent> {
        self.tooltip.dismiss();
        let path = pointer::hit(&self.tree, &self.layout, at);
        match list::scrollable(&self.tree, &path) {
            Some(node) => {
                self.gesture = Some(node);
                self.scroll_list(node, delta, now)
            }
            None => {
                let events = self
                    .pointer
                    .scrolled(&self.tree, &self.layout, at, delta, None);
                self.gesture = scrolled_node(&events);
                events
            }
        }
    }

    /// A later scroll of a trackpad's gesture, or of its momentum, at `at`,
    /// as [`Surface::scrolled`] has it: the list or the scroll area that
    /// the gesture's first scroll scrolled goes on, or the node that
    /// learned of it, wherever the pointer is now, as a scroll area that
    /// comes under it as the content moves takes none of it; what is under
    /// the pointer, where the tree no longer has it.
    pub fn scrolled_on(
        &mut self,
        at: (f32, f32),
        delta: (f32, f32),
        now: Instant,
    ) -> Vec<NodeEvent> {
        let Some((node, scrolls)) = self.gesture.and_then(|node| {
            let kind = self.tree.kind(node)?;
            Some((node, matches!(kind, Kind::List(_) | Kind::Scroll)))
        }) else {
            return self.scrolled(at, delta, now);
        };
        self.tooltip.dismiss();
        if scrolls {
            self.scroll_list(node, delta, now)
        } else {
            self.pointer
                .scrolled(&self.tree, &self.layout, at, delta, Some(node))
        }
    }

    /// Scrolls the list or the scroll area `node` by `delta`, at `now`, its
    /// indicator showing: the hover's events, of the rows that move under
    /// the pointer.
    fn scroll_list(&mut self, node: NodeId, delta: (f32, f32), now: Instant) -> Vec<NodeEvent> {
        list::scroll((&self.tree, &mut self.layout, &mut self.lists), node, delta);
        if let Some(key) = self.tree.key(node) {
            self.animations.scrolled(key, now);
        }
        self.pointer.laid_out(&self.tree, &self.layout)
    }

    /// What `key` does to `node`, which has the keyboard's focus: a
    /// field's edit, the view's default button's press of Return, a
    /// pop-up button's menu asked for, a button's press or a toggle's
    /// switch, a view of tabs' choice, a slider's step, a list's selection;
    /// `None` for a key that none takes, which the app's bindings may take.
    pub fn key(
        &mut self,
        node: NodeId,
        key: &KeyEvent<'_>,
        clipboard: &mut dyn Clipboard,
    ) -> Option<Vec<NodeEvent>> {
        if let Some(events) = self
            .fields
            .key(&self.tree, node, key, clipboard)
            .or_else(|| widget::default_key(&self.tree, node, key))
        {
            return Some(events);
        }
        if let Some(opens) = widget::pops_up(&self.tree, node, key) {
            if opens {
                self.pop_up_asked = Some(node);
            }
            return Some(Vec::new());
        }
        widget::key(&self.tree, node, key)
            .or_else(|| tabs::key(&self.tree, node, key))
            .or_else(|| crate::radios::key(&self.tree, node, key))
            .or_else(|| self.sliders.key(&self.tree, node, key))
            .or_else(|| self.lists.key(&self.tree, node, key))
    }

    /// The input method composes `text` in the field `node`, of which it
    /// selects `selected`, in bytes; an empty `text` ends the composition:
    /// its events, `None` of a node that is no field.
    pub fn compose(
        &mut self,
        node: NodeId,
        text: &str,
        selected: std::ops::Range<usize>,
    ) -> Option<Vec<NodeEvent>> {
        self.fields.compose(&self.tree, node, text, selected)
    }

    /// The input method commits `text` into the field `node`: its events,
    /// `None` of a node that is no field.
    pub fn commit(&mut self, node: NodeId, text: &str) -> Option<Vec<NodeEvent>> {
        self.fields.commit(&self.tree, node, text)
    }

    /// The input method's rectangle in the field `node`, in pixels from the
    /// tree's corner: the composition's, or the caret's.
    pub fn text_area(&self, node: NodeId, carets: &mut dyn Carets) -> Option<Frame> {
        self.fields
            .text_area(&self.tree, &self.layout, node, carets)
    }

    /// The display list of the surface, from `origin` in the window's
    /// pixels, of `tokens`' colors, of the dark appearance or the light
    /// one, of the focus's ring around `focused`, of its transitions at
    /// `now`, of its plugin's `pictures` and of the themes' colors that its
    /// previews draw, `previews`: its nodes, then its tooltip, within the
    /// window's `room`.
    pub fn paint<B: FontBackend>(
        &self,
        font: &mut Font<B>,
        tokens: &Tokens,
        (origin, room): ((f32, f32), (f32, f32)),
        (dark, focused, now): (bool, Option<NodeId>, Instant),
        (pictures, previews): (&paint::Pictures, &paint::Previews),
    ) -> Vec<Item> {
        let mut items = paint::paint(
            &self.tree,
            &self.layout,
            font,
            tokens,
            origin,
            Shown {
                dark,
                focused,
                fields: &self.fields,
                // A drag among the siblings hovers and presses none of
                // them, wherever the layout put them under the pointer.
                hovered: self
                    .pointer
                    .hovered()
                    .next_back()
                    .filter(|_| self.lifted().is_none()),
                pressed: self
                    .pointer
                    .pressing()
                    .filter(|_| self.lifted().is_none())
                    .or(self.pop_up_open),
                slid: self.sliders.shown(&self.tree),
                lists: &self.lists,
                motion: Some((&self.animations, now)),
                fills: if self.fills_apart {
                    paint::Fills::Covered(&self.covered)
                } else {
                    paint::Fills::All
                },
                pictures,
                previews,
            },
        );
        if let Some((text, at)) = self.tooltip.shown(&self.tree) {
            let at = (at.0 + origin.0, at.1 + origin.1);
            let scale = self.layout.scale();
            items.extend(paint::tooltip(
                font,
                tokens,
                text,
                (at, room),
                (scale, dark),
            ));
        }
        items
    }

    /// The sweeps of its indeterminate progresses, in pixels from the
    /// tree's corner, of their nodes' transitions at `now`.
    pub fn sweeps(
        &self,
        (tokens, previews): (&Tokens, &paint::Previews),
        now: Instant,
    ) -> Vec<SweepArea> {
        progress::sweeps(
            &self.tree,
            &self.layout,
            (tokens, previews),
            Some((&self.animations, now)),
        )
    }

    /// The fills of its progresses that are not indeterminate, of
    /// `tokens`' colors, as its nodes' transitions show them at `now`,
    /// which the platform's window server draws where `fills_apart` says
    /// so.
    pub fn fills(
        &self,
        (tokens, previews): (&Tokens, &paint::Previews),
        now: Instant,
    ) -> Vec<FillArea> {
        progress::fills(
            &self.tree,
            &self.layout,
            (tokens, previews),
            Some((&self.animations, now)),
        )
    }

    /// The size of the tree's root, in pixels, of the last layout.
    pub fn size(&self) -> Option<(f32, f32)> {
        let root = self.tree.root()?;
        let frame = self.layout.frame(&self.tree, root)?;
        Some((frame.width, frame.height))
    }
}

/// The node that learned of a scroll among `events`, if one did.
fn scrolled_node(events: &[NodeEvent]) -> Option<NodeId> {
    events
        .iter()
        .rfind(|event| matches!(event.kind, UiEventKind::Scroll { .. }))
        .map(|event| event.node)
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use lokyr_plugin_sdk::view::{self, Direction, Length, ListItem, UiEventKind};
    use lokyr_vt_core::input::{Key, KeyAction, Mods};

    use super::*;

    /// A font of the tests': a character 10 points wide, a text 14 high,
    /// an icon 16.
    struct Fixed;

    impl Measure for Fixed {
        fn text(&mut self, text: &str) -> (f32, f32) {
            (10.0 * text.chars().count() as f32, 14.0)
        }

        fn icon(&mut self, _: &str) -> (f32, f32) {
            (16.0, 16.0)
        }
    }

    impl Carets for Fixed {
        fn carets(&mut self, text: &str) -> Rc<[(usize, f32)]> {
            let mut carets: Vec<(usize, f32)> = text
                .char_indices()
                .enumerate()
                .map(|(index, (at, _))| (at, index as f32 * 10.0))
                .collect();
            carets.push((text.len(), text.chars().count() as f32 * 10.0));
            carets.into()
        }
    }

    struct Board;

    impl Clipboard for Board {
        fn read(&mut self) -> Option<String> {
            None
        }

        fn write(&mut self, _: &str) {}
    }

    /// A column of a field, a button, a list of 100 rows, and a scroll area
    /// of 10 boxes of 20 points in 40.
    fn view() -> Node {
        let mut list = Node::list(
            Node::text(""),
            100,
            (
                0,
                (0..100)
                    .map(|index| ListItem {
                        texts: vec![format!("{index}")],
                        ..ListItem::default()
                    })
                    .collect(),
            ),
        )
        .key("rows")
        .layout(view::Layout {
            height: Length::Points(40.0),
            ..view::Layout::default()
        });
        if let Kind::List(list) = &mut list.kind {
            list.row_height = Some(20.0);
        }
        let boxes = (0..10)
            .map(|index| {
                Node::container(vec![])
                    .key(format!("box-{index}").as_str())
                    .layout(view::Layout {
                        height: Length::Points(20.0),
                        ..view::Layout::default()
                    })
            })
            .collect();
        Node::container(vec![
            Node::field("Find").key("find"),
            Node::button("Go").key("go").tooltip("Go there"),
            list,
            Node::scroll(boxes).key("area").layout(view::Layout {
                direction: Direction::Column,
                height: Length::Points(40.0),
                ..view::Layout::default()
            }),
        ])
        .layout(view::Layout {
            direction: Direction::Column,
            ..view::Layout::default()
        })
    }

    fn surface() -> Surface {
        let mut surface = Surface::new(1.0);
        surface.update(&view()).unwrap();
        surface.lay_out((Some(200.0), None), &mut Fixed);
        surface
    }

    fn middle(surface: &Surface, key: &str) -> (f32, f32) {
        let node = surface.tree.by_key(&key.into()).unwrap();
        let frame = surface.layout.frame(&surface.tree, node).unwrap();
        (frame.x + frame.width / 2.0, frame.y + frame.height / 2.0)
    }

    fn kinds(events: &[NodeEvent]) -> Vec<(String, UiEventKind)> {
        events
            .iter()
            .filter(|event| {
                !matches!(
                    event.kind,
                    UiEventKind::HoverEnter | UiEventKind::HoverLeave
                )
            })
            .map(|event| (event.key.0.clone(), event.kind.clone()))
            .collect()
    }

    #[test]
    fn a_text_of_lines_tells_its_cut_as_its_layout_first_cuts_it_and_as_that_changes() {
        let tip = |text: &str, lines: u16| {
            Node::container(vec![Node::text(text).key("tip").layout(view::Layout {
                lines: Some(lines),
                ..view::Layout::default()
            })])
            .layout(view::Layout {
                direction: Direction::Column,
                ..view::Layout::default()
            })
        };
        let long = "aaa bbb ccc ddd eee";
        let mut surface = Surface::new(1.0);
        surface.update(&tip(long, 2)).unwrap();
        // 80 points, of 8 characters a line: cut of three lines in two.
        let cut = |surface: &mut Surface| kinds(&surface.lay_out((Some(80.0), None), &mut Fixed));
        assert_eq!(
            cut(&mut surface),
            [("tip".to_owned(), UiEventKind::Cut { cut: true })]
        );
        // Told once.
        assert_eq!(cut(&mut surface), []);
        // A measure of its content's width tells nothing, nor changes what
        // the next layout tells.
        assert_eq!(
            surface
                .measure((None, None), &mut Fixed)
                .map(|size| size.0 > 80.0),
            Some(true)
        );
        assert_eq!(cut(&mut surface), []);
        // Whole of as many lines as it needs.
        surface.update(&tip(long, 0)).unwrap();
        assert_eq!(
            cut(&mut surface),
            [("tip".to_owned(), UiEventKind::Cut { cut: false })]
        );
        // A text that fits is not told as it first lays out.
        let mut short = Surface::new(1.0);
        short.update(&tip("aaa", 2)).unwrap();
        assert_eq!(cut(&mut short), []);
        // Its text longer.
        short.update(&tip(long, 2)).unwrap();
        assert_eq!(
            cut(&mut short),
            [("tip".to_owned(), UiEventKind::Cut { cut: true })]
        );
    }

    /// A surface of a slider of `value` from 0 to 1 by 0.1, 120 points wide,
    /// and of a button after it.
    fn sliding(value: f64) -> Node {
        Node::container(vec![
            Node::slider(value, (0.0, 1.0), 0.1).key("opacity"),
            Node::button("Reset").key("reset"),
        ])
    }

    #[test]
    fn a_slider_s_knob_follows_the_pointer_of_the_primary_button_until_it_goes_up() {
        let mut surface = Surface::new(1.0);
        surface.update(&sliding(0.0)).unwrap();
        surface.lay_out((Some(400.0), None), &mut Fixed);
        let node = surface.tree.by_key(&"opacity".into()).unwrap();
        let frame = surface.layout.frame(&surface.tree, node).unwrap();
        // As wide as macOS's, of a regular control's height.
        assert_eq!((frame.width, frame.height), (120.0, 24.0));
        let slide =
            |value: f64, ended: bool| ("opacity".to_owned(), UiEventKind::Slide { value, ended });
        // Its knob, 20 wide, has 100 of room: 10 a step.
        let at = |x: f32| (frame.x + x, frame.y + 12.0);
        let _ = surface.moved(at(60.0), &mut Fixed, Instant::now());
        // Another button moves nothing.
        let other = surface.pressed(at(60.0), (Button::Secondary, 1, false), &mut Fixed);
        assert_eq!(
            kinds(&other.events),
            [("opacity".to_owned(), UiEventKind::ContextMenu)]
        );
        let _ = surface.released(at(60.0), (Button::Secondary, 1), Instant::now());
        let pressed = surface.pressed(at(60.0), (Button::Primary, 1, false), &mut Fixed);
        assert_eq!(kinds(&pressed.events), [slide(0.5, false)]);
        // Out of its box too, over the button after it, which hears none
        // of a drag nor of a click.
        let far = surface.moved(
            (frame.x + 300.0, frame.y + 80.0),
            &mut Fixed,
            Instant::now(),
        );
        assert_eq!(kinds(&far.0), [slide(1.0, false)]);
        let back = surface.moved(at(40.0), &mut Fixed, Instant::now());
        assert_eq!(kinds(&back.0), [slide(0.3, false)]);
        // Another button's press and release meanwhile leave it held.
        let _ = surface.pressed(at(40.0), (Button::Middle, 1, false), &mut Fixed);
        let other = surface.released(at(40.0), (Button::Middle, 1), Instant::now());
        assert!(!kinds(&other).contains(&slide(0.3, true)));
        let on = surface.moved(at(50.0), &mut Fixed, Instant::now());
        assert_eq!(kinds(&on.0), [slide(0.4, false)]);
        let _ = surface.moved(at(40.0), &mut Fixed, Instant::now());
        let up = surface.released(at(40.0), (Button::Primary, 1), Instant::now());
        assert_eq!(kinds(&up), [slide(0.3, true)]);
        let after = surface.moved(at(90.0), &mut Fixed, Instant::now());
        assert!(kinds(&after.0).is_empty());
        // Taken back by the app: it ends where it is.
        let pressed = surface.pressed(at(80.0), (Button::Primary, 1, false), &mut Fixed);
        assert_eq!(kinds(&pressed.events), [slide(0.7, false)]);
        assert_eq!(kinds(&surface.cancel(Instant::now())), [slide(0.7, true)]);
        assert!(kinds(&surface.moved(at(20.0), &mut Fixed, Instant::now()).0).is_empty());
        // Of its keys while it has the focus, each a step.
        let key = |key| KeyEvent::new(key);
        let up = surface.key(node, &key(Key::Up), &mut Board).unwrap();
        assert_eq!(kinds(&up), [slide(0.8, true)]);
        assert_eq!(surface.key(node, &key(Key::Enter), &mut Board), None);
    }

    #[test]
    fn a_slider_gone_as_it_is_dragged_lets_the_pointer_go() {
        let mut surface = Surface::new(1.0);
        surface.update(&sliding(0.0)).unwrap();
        surface.lay_out((Some(400.0), None), &mut Fixed);
        let at = middle(&surface, "opacity");
        let pressed = surface.pressed(at, (Button::Primary, 1, false), &mut Fixed);
        assert_eq!(kinds(&pressed.events).len(), 1);
        surface
            .update(&Node::container(vec![Node::button("Reset").key("reset")]))
            .unwrap();
        surface.lay_out((Some(400.0), None), &mut Fixed);
        // Back, of the value that its render gives.
        surface.update(&sliding(0.2)).unwrap();
        surface.lay_out((Some(400.0), None), &mut Fixed);
        assert!(kinds(&surface.moved((900.0, 12.0), &mut Fixed, Instant::now()).0).is_empty());
        let node = surface.tree.by_key(&"opacity".into()).unwrap();
        assert_eq!(surface.sliders.value(&surface.tree, node), Some(0.2));
    }

    #[test]
    fn a_pop_up_button_asks_for_its_menu_at_a_press_or_a_key_and_shows_pressed_while_it_is_open() {
        let fonts = vec!["SF Mono".to_owned(), "Menlo".to_owned()];
        let mut surface = Surface::new(1.0);
        surface
            .update(&Node::container(vec![
                Node::pop_up(fonts.clone(), Some(1)).key("family"),
                Node::new(Kind::PopUp(view::PopUp {
                    choices: fonts.clone(),
                    disabled: true,
                    ..view::PopUp::default()
                }))
                .key("style"),
            ]))
            .unwrap();
        surface.lay_out((Some(400.0), None), &mut Fixed);
        let family = surface.tree.by_key(&"family".into()).unwrap();
        // Of its widest item, "SF Mono": 12, 70, 8 and 24.
        let frame = surface.layout.frame(&surface.tree, family).unwrap();
        assert_eq!((frame.width, frame.height), (114.0, 24.0));
        // A press asks for its menu, which the host takes once; its
        // release clicks nothing.
        let at = middle(&surface, "family");
        let pressed = surface.pressed(at, (Button::Primary, 1, false), &mut Fixed);
        assert!(kinds(&pressed.events).is_empty());
        assert_eq!(surface.take_pop_up(), Some(family));
        assert_eq!(surface.take_pop_up(), None);
        assert!(kinds(&surface.released(at, (Button::Primary, 1), Instant::now())).is_empty());
        assert!(surface.pop_up_closed());
        assert!(!surface.pop_up_closed());
        // A disabled one asks for nothing.
        surface.pressed(
            middle(&surface, "style"),
            (Button::Primary, 1, false),
            &mut Fixed,
        );
        assert_eq!(surface.take_pop_up(), None);
        // Space or an arrow, while it has the focus, asks for it too, a
        // release taking nothing.
        let key = |key, action| KeyEvent {
            key,
            action,
            mods: Mods::NONE,
            text: "",
            unmodified: "",
            base_layout: None,
        };
        assert_eq!(
            surface.key(family, &key(Key::Down, KeyAction::Press), &mut Board),
            Some(Vec::new())
        );
        assert_eq!(surface.take_pop_up(), Some(family));
        assert_eq!(
            surface.key(family, &key(Key::Char(' '), KeyAction::Release), &mut Board),
            Some(Vec::new())
        );
        assert_eq!(surface.take_pop_up(), None);
        // A choice past its items is refused.
        let past = Node::container(vec![Node::pop_up(fonts, Some(2)).key("family")]);
        assert!(surface.update(&past).is_err());
    }

    #[test]
    fn a_drag_over_a_field_s_text_asks_for_a_frame_of_its_selection() {
        let mut surface = Surface::new(1.0);
        surface
            .update(&Node::container(vec![Node::field("Name").key("name")]))
            .unwrap();
        surface.lay_out((Some(300.0), None), &mut Fixed);
        surface.fields.set_text(&"name".into(), "one two three");
        let (x, y) = middle(&surface, "name");
        let frame = surface
            .layout
            .frame(&surface.tree, surface.tree.by_key(&"name".into()).unwrap())
            .unwrap();
        let start = (frame.x + 2.0, y);
        surface.pressed(start, (Button::Primary, 1, false), &mut Fixed);
        let _ = surface.take_repaint();
        // A move that selects more of the text asks for a frame; one that
        // selects the same asks for none.
        let (_, _) = surface.moved((x, y), &mut Fixed, Instant::now());
        assert!(surface.take_repaint());
        assert!(
            !surface
                .fields
                .state(&"name".into())
                .unwrap()
                .selection()
                .is_empty()
        );
        let (_, _) = surface.moved((x, y), &mut Fixed, Instant::now());
        assert!(!surface.take_repaint());
        surface.released((x, y), (Button::Primary, 1), Instant::now());
    }

    #[test]
    fn a_disabled_field_takes_neither_a_press_nor_the_focus() {
        let field = |disabled: bool| {
            let mut node = Node::field("Name").key("name");
            if let Kind::Field(field) = &mut node.kind {
                field.disabled = disabled;
            }
            node
        };
        let mut surface = Surface::new(1.0);
        surface.update(&Node::container(vec![field(true)])).unwrap();
        surface.lay_out((Some(300.0), None), &mut Fixed);
        let name = surface.tree.by_key(&"name".into()).unwrap();
        assert!(surface.tree.kind(name).is_some_and(Kind::disabled));
        assert!(!surface.tree.focusable(name));
        // A press places no caret.
        let at = middle(&surface, "name");
        surface.pressed(at, (Button::Primary, 1, false), &mut Fixed);
        assert!(!surface.fields.selecting());
        surface.released(at, (Button::Primary, 1), Instant::now());
        // Enabled, it takes both.
        surface
            .update(&Node::container(vec![field(false)]))
            .unwrap();
        surface.lay_out((Some(300.0), None), &mut Fixed);
        let name = surface.tree.by_key(&"name".into()).unwrap();
        assert!(surface.tree.focusable(name));
        surface.pressed(at, (Button::Primary, 1, false), &mut Fixed);
        assert!(surface.fields.selecting());
    }

    #[test]
    fn a_search_field_s_clear_button_empties_it_as_escape_does_and_takes_the_arrow() {
        let mut surface = Surface::new(1.0);
        surface
            .update(&Node::container(vec![
                Node::field("Search").key("search").search(),
            ]))
            .unwrap();
        surface.lay_out((Some(300.0), None), &mut Fixed);
        let search = surface.tree.by_key(&"search".into()).unwrap();
        let (glass, clear) =
            crate::field::search_parts(&surface.tree, &surface.layout, search).unwrap();
        let middle =
            |part: crate::layout::Frame| (part.x + part.width / 2.0, part.y + part.height / 2.0);
        // The arrow over its glyphs, the I-beam over its text, the arrow
        // around it.
        let shapes: Vec<_> = pointer::areas(&surface.tree, &surface.layout)
            .into_iter()
            .map(|area| area.shape)
            .collect();
        use lokyr_plugin_sdk::view::PointerShape::{Arrow, Text};
        assert_eq!(shapes, [Arrow, Arrow, Text, Arrow]);
        // Empty, its clear button's room takes a press as the field's.
        assert!(
            kinds(
                &surface
                    .pressed(middle(clear), (Button::Primary, 1, false), &mut Fixed)
                    .events
            )
            .is_empty()
        );
        surface.released(middle(clear), (Button::Primary, 1), Instant::now());
        // Holding text: a press on it empties it, of no caret placed.
        surface.fields.set_text(&"search".into(), "abc");
        let pressed = surface.pressed(middle(clear), (Button::Primary, 1, false), &mut Fixed);
        assert_eq!(
            kinds(&pressed.events),
            [(
                "search".to_owned(),
                UiEventKind::InputChanged {
                    text: String::new(),
                    revision: 1
                }
            )]
        );
        assert!(!surface.fields.selecting());
        surface.released(middle(clear), (Button::Primary, 1), Instant::now());
        // Escape empties it while it holds text, and takes nothing of none.
        surface.fields.set_text(&"search".into(), "abc");
        assert_eq!(
            surface
                .escape_search(search)
                .map(|events| kinds(&events).len()),
            Some(1)
        );
        assert_eq!(surface.escape_search(search), None);
        // A press on its glass places its caret.
        surface.fields.set_text(&"search".into(), "abc");
        surface.pressed(middle(glass), (Button::Primary, 1, false), &mut Fixed);
        assert!(surface.fields.selecting());
    }

    #[test]
    fn a_press_keeps_a_composition_selects_a_row_and_hides_the_tooltip() {
        let mut surface = surface();
        let now = Instant::now();
        // The pointer resting over the button: its tooltip shows.
        let (_, deadline) = surface.moved(middle(&surface, "go"), &mut Fixed, now);
        surface.tooltip.tick(deadline.unwrap());
        assert!(surface.tooltip.shown(&surface.tree).is_some());
        // A composition in the field, kept by a press on the list's second
        // row, which it selects; the tooltip hides.
        let find = surface.tree.by_key(&"find".into()).unwrap();
        surface.compose(find, "にほ", 6..6);
        let (x, y) = middle(&surface, "rows");
        let pressed = surface.pressed((x, y), (Button::Primary, 1, false), &mut Fixed);
        assert!(pressed.composition_kept);
        assert_eq!(
            kinds(&pressed.events),
            [
                (
                    "find".to_owned(),
                    UiEventKind::InputChanged {
                        text: "にほ".to_owned(),
                        revision: 1
                    }
                ),
                ("rows".to_owned(), UiEventKind::Select { item: 1 })
            ]
        );
        assert_eq!(
            surface.tree.key(*pressed.path.last().unwrap()).unwrap().0,
            "rows"
        );
        assert!(surface.tooltip.shown(&surface.tree).is_none());
        // A drag in the field selects until the button goes up.
        let find = surface.tree.by_key(&"find".into()).unwrap();
        let frame = surface.layout.frame(&surface.tree, find).unwrap();
        let start = (frame.x + 8.0, frame.y + 5.0);
        surface.pressed(start, (Button::Primary, 1, false), &mut Fixed);
        assert!(surface.fields.selecting());
        surface.released(start, (Button::Primary, 1), Instant::now());
        assert!(!surface.fields.selecting());
        // And until the app takes the pointer back, as Tab moves the focus.
        surface.pressed(start, (Button::Primary, 1, false), &mut Fixed);
        surface.cancel(Instant::now());
        assert!(!surface.fields.selecting());
        // Nothing to keep the next time; a click of the button.
        let at = middle(&surface, "go");
        let pressed = surface.pressed(at, (Button::Primary, 1, false), &mut Fixed);
        assert!(!pressed.composition_kept);
        assert_eq!(
            kinds(&surface.released(at, (Button::Primary, 1), Instant::now())),
            [("go".to_owned(), UiEventKind::Click)]
        );
    }

    #[test]
    fn a_gesture_s_later_scrolls_keep_to_what_its_first_scrolled() {
        // A page of 60 points that scrolls, of a box, a list of rows and a
        // box, a button under it.
        let page = |inner: bool| {
            let tall = |key: &str| {
                Node::container(vec![]).key(key).layout(view::Layout {
                    height: Length::Points(60.0),
                    ..view::Layout::default()
                })
            };
            let mut rows = Node::list(
                Node::text(""),
                100,
                (
                    0,
                    (0..100)
                        .map(|index| ListItem {
                            texts: vec![format!("{index}")],
                            ..ListItem::default()
                        })
                        .collect(),
                ),
            )
            .key("inner")
            .layout(view::Layout {
                height: Length::Points(40.0),
                ..view::Layout::default()
            });
            if let Kind::List(list) = &mut rows.kind {
                list.row_height = Some(20.0);
            }
            let mut children = vec![tall("top")];
            if inner {
                children.push(rows);
            }
            children.push(tall("bottom"));
            let column = view::Layout {
                direction: Direction::Column,
                ..view::Layout::default()
            };
            Node::container(vec![
                Node::scroll(children).key("page").layout(view::Layout {
                    height: Length::Points(60.0),
                    ..column
                }),
                Node::button("Go").key("go"),
                Node::field("Find").key("find"),
            ])
            .layout(column)
        };
        let mut surface = Surface::new(1.0);
        surface.update(&page(true)).unwrap();
        surface.lay_out((Some(200.0), None), &mut Fixed);
        let node = |surface: &Surface, key: &str| surface.tree.by_key(&key.into()).unwrap();
        let scrolled = |surface: &Surface| surface.layout.scrolled(node(surface, "page"));
        let inner = |surface: &Surface| {
            surface
                .lists
                .state(&"inner".into())
                .map(list::ListState::anchor)
        };
        // The gesture starts over the page's first box, 30 points down,
        // and scrolls it 40 points: the list of rows comes under the
        // pointer, which the gesture's later scrolls leave.
        let at = (100.0, 30.0);
        surface.scrolled(at, (0.0, -40.0), Instant::now());
        assert_eq!(scrolled(&surface), 40.0);
        assert_eq!(
            surface
                .layout
                .frame(&surface.tree, node(&surface, "inner"))
                .map(|frame| frame.y),
            Some(20.0)
        );
        surface.scrolled_on(at, (0.0, -10.0), Instant::now());
        assert_eq!(scrolled(&surface), 50.0);
        assert_eq!(inner(&surface).unwrap_or_default(), (0, 0.0));
        // Wherever the pointer goes, as over the button.
        surface.scrolled_on(middle(&surface, "go"), (0.0, 20.0), Instant::now());
        assert_eq!(scrolled(&surface), 30.0);
        // A new gesture, or a wheel's step, scrolls what is under it.
        surface.scrolled(at, (0.0, -30.0), Instant::now());
        assert_eq!(scrolled(&surface), 30.0);
        assert_eq!(inner(&surface), Some((1, 10.0)));
        // A gesture's first scroll that a node of a key learns of: the
        // later ones go to it too, over the field.
        let events = surface.scrolled(middle(&surface, "go"), (0.0, -5.0), Instant::now());
        assert_eq!(
            kinds(&events),
            [("go".to_owned(), UiEventKind::Scroll { x: 0.0, y: -5.0 })]
        );
        let events = surface.scrolled_on(middle(&surface, "find"), (0.0, -5.0), Instant::now());
        assert_eq!(
            kinds(&events),
            [("go".to_owned(), UiEventKind::Scroll { x: 0.0, y: -5.0 })]
        );
        // A list that the tree no longer has: what is under the pointer.
        surface.scrolled(at, (0.0, -10.0), Instant::now());
        assert_eq!(inner(&surface), Some((2, 0.0)));
        surface.update(&page(false)).unwrap();
        surface.lay_out((Some(200.0), None), &mut Fixed);
        let before = scrolled(&surface);
        surface.scrolled_on(at, (0.0, -10.0), Instant::now());
        assert_eq!(scrolled(&surface), before + 10.0);
    }

    #[test]
    fn a_scroll_scrolls_the_list_or_the_area_under_it_and_a_key_goes_where_it_is_taken() {
        let mut surface = surface();
        // Over the list: its rows, not an event.
        let events = surface.scrolled(middle(&surface, "rows"), (0.0, -30.0), Instant::now());
        assert!(kinds(&events).is_empty());
        let rows = surface.lists.state(&"rows".into()).unwrap();
        assert_eq!(rows.anchor(), (1, 10.0));
        // Over the area: its boxes.
        let area = surface.tree.by_key(&"area".into()).unwrap();
        surface.scrolled(middle(&surface, "area"), (0.0, -30.0), Instant::now());
        assert_eq!(surface.layout.scrolled(area), 30.0);
        // Over the button: its scroll's event.
        let events = surface.scrolled(middle(&surface, "go"), (0.0, -5.0), Instant::now());
        assert_eq!(
            kinds(&events),
            [("go".to_owned(), UiEventKind::Scroll { x: 0.0, y: -5.0 })]
        );
        // The keys: the field's typing, the button's Space, the list's
        // arrow, and none of another key.
        let press = |key, text| KeyEvent {
            key,
            action: KeyAction::Press,
            mods: Mods::NONE,
            text,
            unmodified: text,
            base_layout: None,
        };
        let node = |key: &str| surface.tree.by_key(&key.into()).unwrap();
        let (find, go, rows) = (node("find"), node("go"), node("rows"));
        let typed = surface
            .key(find, &press(Key::Char('a'), "a"), &mut Board)
            .unwrap();
        assert_eq!(
            kinds(&typed),
            [(
                "find".to_owned(),
                UiEventKind::InputChanged {
                    text: "a".to_owned(),
                    revision: 1
                }
            )]
        );
        let space = surface
            .key(go, &press(Key::Char(' '), " "), &mut Board)
            .unwrap();
        assert_eq!(kinds(&space), [("go".to_owned(), UiEventKind::Click)]);
        let down = surface
            .key(rows, &press(Key::Down, ""), &mut Board)
            .unwrap();
        assert_eq!(
            kinds(&down),
            [("rows".to_owned(), UiEventKind::Select { item: 0 })]
        );
        assert!(
            surface
                .key(go, &press(Key::Char('x'), "x"), &mut Board)
                .is_none()
        );
        // The input method's commit and its rectangle.
        let committed = surface.commit(find, "日").unwrap();
        assert_eq!(committed.len(), 1);
        assert!(surface.text_area(find, &mut Fixed).is_some());
        assert!(surface.text_area(go, &mut Fixed).is_none());
        assert_eq!(surface.size().map(|(width, _)| width), Some(200.0));
    }

    #[test]
    fn a_press_shows_while_the_button_is_down_and_the_pointer_over_its_node() {
        use std::time::Duration;

        use lokyr_plugin_sdk::view::{Hover, Style};

        let pressable = Node::container(vec![
            Node::container(vec![Node::text("tab")])
                .key("tab")
                .style(Style {
                    pressed: Some(Hover {
                        background: Some(view::Token::from("button.pressed.bg")),
                        ..Hover::default()
                    }),
                    ..Style::default()
                })
                .layout(view::Layout {
                    width: Length::Points(100.0),
                    ..view::Layout::default()
                }),
        ]);
        let mut surface = Surface::new(1.0);
        surface.update(&pressable).unwrap();
        surface.lay_out((Some(200.0), None), &mut Fixed);
        let start = Instant::now();
        surface.animate(start, false);
        let tab: view::Key = "tab".into();
        let press = |surface: &Surface| {
            surface
                .animations
                .press(&tab, start + Duration::from_secs(1))
        };
        let over = middle(&surface, "tab");
        surface.moved(over, &mut Fixed, start);
        surface.pressed(over, (Button::Primary, 1, false), &mut Fixed);
        surface.animate(start, false);
        assert_eq!(press(&surface), 1.0);
        // The pointer off its node, the button down: no press; back, again.
        surface.moved((150.0, over.1), &mut Fixed, start);
        assert_eq!(press(&surface), 0.0);
        surface.moved(over, &mut Fixed, start);
        assert_eq!(press(&surface), 1.0);
        // Up, none.
        surface.released(over, (Button::Primary, 1), start);
        surface.animate(start, false);
        assert_eq!(press(&surface), 0.0);
        // Nor of another button.
        surface.pressed(over, (Button::Secondary, 1, false), &mut Fixed);
        surface.animate(start, false);
        assert_eq!(press(&surface), 0.0);
    }

    #[test]
    fn a_sweep_fades_in_as_its_node_does() {
        use std::time::Duration;

        use lokyr_plugin_sdk::view::{Easing, Progress, ProgressState, Style, Transition};

        use crate::theme::Theme;

        let spinning = |opacity: f32| {
            Node::container(vec![
                Node::new(Kind::Progress(Progress {
                    state: ProgressState::Indeterminate,
                    ..Progress::default()
                }))
                .layout(view::Layout {
                    height: Length::Points(10.0),
                    ..view::Layout::default()
                }),
            ])
            .key("box")
            .style(Style {
                opacity: Some(opacity),
                transition: Some(Transition {
                    duration: 0.2,
                    easing: Easing::Linear,
                }),
                ..Style::default()
            })
        };
        let mut surface = Surface::new(1.0);
        let start = Instant::now();
        for opacity in [0.0, 1.0] {
            surface.update(&spinning(opacity)).unwrap();
            surface.lay_out((Some(200.0), None), &mut Fixed);
            surface.animate(start, false);
        }
        let tokens = &Theme::builtin().dark.tokens;
        let normal = tokens.get("progress.normal").unwrap();
        let half = surface.sweeps(
            (tokens, &paint::NO_PREVIEWS),
            start + Duration::from_millis(100),
        );
        assert_eq!(half.len(), 1);
        assert!(
            (half[0].color.alpha - normal.alpha * 0.5).abs() < 1e-3,
            "{half:?}"
        );
    }
}
