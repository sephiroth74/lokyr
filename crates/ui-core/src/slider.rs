//! The sliders, as macOS's: a bar of round ends, of the accent's as far as
//! its knob, which the pointer drags along the range of its values. A press
//! on the knob takes it where it is, one on the bar brings it there first;
//! an arrow, Home or End moves the one that has the keyboard's focus. The
//! value is its plugin's, in its render: the slider tells the value asked,
//! and shows it while the pointer holds its knob, then until the next
//! render, which gives it.

use lokyr_plugin_sdk::view::{self, Key, Kind, UiEventKind};
use lokyr_vt_core::input::{Key as Pressed, KeyAction, KeyEvent};

use crate::layout::{Frame, Layout};
use crate::pointer::NodeEvent;
use crate::tree::{NodeId, Tree};
use crate::widget;

/// The value that a slider of a view shows apart from its plugin's render,
/// and the one whose knob the pointer holds.
#[derive(Debug, Default)]
pub struct Sliders {
    held: Option<Held>,
    asked: Option<Asked>,
}

/// The slider whose knob the primary button holds.
#[derive(Debug)]
struct Held {
    key: Key,
    /// How far right of the knob's middle it was taken, in pixels.
    grab: f32,
    /// Whether its plugin learned of a value since the button went down,
    /// so that it learns of the last as the button goes up.
    told: bool,
}

/// The value that its plugin was last told.
#[derive(Debug)]
struct Asked {
    key: Key,
    value: f64,
    /// The tree's revision as it was told: a later one is a render that
    /// gives its own.
    revision: u64,
}

impl Sliders {
    /// No slider moved nor held.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the pointer holds a slider's knob, wherever it goes.
    pub fn holds(&self) -> bool {
        self.held.is_some()
    }

    /// The slider that shows a value of its own, rather than its render's,
    /// and the value: one whose knob the pointer holds, or whose plugin
    /// has not rendered since it learned of the value.
    pub fn shown(&self, tree: &Tree) -> Option<(NodeId, f64)> {
        let asked = self.asked.as_ref()?;
        let held = self.held.as_ref().is_some_and(|held| held.key == asked.key);
        if !held && asked.revision != tree.revision() {
            return None;
        }
        let node = tree.by_key(&asked.key)?;
        let slider = slider(tree, node)?;
        // Within the range that its last render gave.
        Some((node, slider.nearest(asked.value)))
    }

    /// The value that the slider `node` of `tree` shows; `None` of another
    /// node.
    pub fn value(&self, tree: &Tree, node: NodeId) -> Option<f64> {
        let slider = slider(tree, node)?;
        Some(
            self.shown(tree)
                .filter(|(shown, _)| *shown == node)
                .map_or(slider.value, |(_, value)| value),
        )
    }

    /// The tree changed: a knob held of a slider that is gone, or that is
    /// now disabled, is let go.
    pub fn updated(&mut self, tree: &Tree) {
        let takes = |held: &Held| {
            tree.by_key(&held.key)
                .and_then(|node| slider(tree, node))
                .is_some_and(|slider| !slider.disabled)
        };
        if self.held.as_ref().is_some_and(|held| !takes(held)) {
            self.held = None;
        }
    }

    /// The primary button went down at `at`, in pixels from the tree's
    /// corner, over the slider `node`: it takes its knob, which comes under
    /// the pointer first of a press beside it; the `slide` of the value
    /// there, if another.
    pub fn press(
        &mut self,
        (tree, layout): (&Tree, &Layout),
        node: NodeId,
        at: (f32, f32),
    ) -> Option<NodeEvent> {
        let own = slider(tree, node).filter(|slider| !slider.disabled)?;
        let key = tree.key(node)?.clone();
        let frame = layout.frame(tree, node)?;
        let share = own.share(self.value(tree, node)?) as f32;
        let (_, knob) = parts(frame, own.size, layout.scale(), share);
        let over = at.0 >= knob.x && at.0 < knob.x + knob.width;
        let grab = if over {
            at.0 - (knob.x + knob.width / 2.0)
        } else {
            0.0
        };
        // A value asked before its plugin's render is that render's now:
        // held, the slider would show it again.
        self.asked
            .take_if(|asked| asked.revision != tree.revision());
        self.held = Some(Held {
            key,
            grab,
            told: false,
        });
        // The knob taken where it is, of a value that no step may be.
        if over {
            return None;
        }
        self.drag((tree, layout), at)
    }

    /// The pointer moved to `at` while it holds a knob: the `slide` of the
    /// value there, if another; none while it holds none.
    pub fn drag(&mut self, (tree, layout): (&Tree, &Layout), at: (f32, f32)) -> Option<NodeEvent> {
        let held = self.held.as_ref()?;
        let node = tree.by_key(&held.key)?;
        let own = slider(tree, node)?;
        let frame = layout.frame(tree, node)?;
        let (bar, knob) = parts(frame, own.size, layout.scale(), 0.0);
        let room = bar.width - knob.width;
        let share = if room > 0.0 {
            (at.0 - held.grab - bar.x - knob.width / 2.0) / room
        } else {
            0.0
        };
        let value = own.at(f64::from(share.clamp(0.0, 1.0)));
        if Some(value) == self.value(tree, node) {
            return None;
        }
        if let Some(held) = &mut self.held {
            held.told = true;
        }
        self.tell(tree, node, (value, false))
    }

    /// The primary button went up, or the app took the pointer back: the
    /// knob held is let go where it is, the `slide` of its value the
    /// move's last, unless it never moved.
    pub fn release(&mut self, tree: &Tree) -> Option<NodeEvent> {
        // Its value as it shows while it is held.
        let shown = self.shown(tree);
        let held = self.held.take()?;
        let (node, value) = shown.filter(|_| held.told)?;
        self.tell(tree, node, (value, true))
    }

    /// What `key` does to the slider `node` of `tree`, which has the
    /// keyboard's focus: Left and Down, pressed or repeated, move it a step
    /// down, Right and Up a step up, Home and End to its ends; `None` for
    /// another key, or another node, which the app's bindings may take. A
    /// release takes nothing.
    pub fn key(&mut self, tree: &Tree, node: NodeId, key: &KeyEvent<'_>) -> Option<Vec<NodeEvent>> {
        let own = slider(tree, node)?;
        let value = self.value(tree, node)?;
        if !widget::plain(key) {
            return None;
        }
        let to = match key.key {
            Pressed::Left | Pressed::Down => own.stepped(value, false),
            Pressed::Right | Pressed::Up => own.stepped(value, true),
            Pressed::Home => own.min,
            Pressed::End => own.max,
            _ => return None,
        };
        if key.action == KeyAction::Release {
            return Some(Vec::new());
        }
        Some(self.set(tree, node, to).into_iter().collect())
    }

    /// Moves the slider `node` of `tree` a step up, or down unless `up`, as
    /// accessibility does: its `slide`, if it moved.
    pub fn step(&mut self, tree: &Tree, node: NodeId, up: bool) -> Option<NodeEvent> {
        let to = slider(tree, node)?.stepped(self.value(tree, node)?, up);
        self.set(tree, node, to)
    }

    /// Moves the slider `node` of `tree` to the value that it takes nearest
    /// `value`, at once: its `slide`, if it moved; none of a slider that is
    /// disabled.
    pub fn set(&mut self, tree: &Tree, node: NodeId, value: f64) -> Option<NodeEvent> {
        let own = slider(tree, node).filter(|slider| !slider.disabled)?;
        let value = own.nearest(value);
        if Some(value) == self.value(tree, node) {
            return None;
        }
        self.tell(tree, node, (value, true))
    }

    /// The `slide` of the slider `node` to `value`, `ended` or not, which
    /// it shows from now until its plugin's next render.
    fn tell(
        &mut self,
        tree: &Tree,
        node: NodeId,
        (value, ended): (f64, bool),
    ) -> Option<NodeEvent> {
        let key = tree.key(node)?.clone();
        self.asked = Some(Asked {
            key: key.clone(),
            value,
            revision: tree.revision(),
        });
        Some(NodeEvent {
            node,
            key,
            kind: UiEventKind::Slide { value, ended },
        })
    }
}

/// The slider's properties of `node` of `tree`, if it is one.
fn slider(tree: &Tree, node: NodeId) -> Option<&view::Slider> {
    match tree.kind(node) {
        Some(Kind::Slider(slider)) => Some(slider),
        _ => None,
    }
}

/// The bar and the knob of a slider of `size` within its node's `frame`, in
/// pixels at `scale`, the knob as far along as `share`, from 0, at its left
/// end, to 1, at its right: each in the middle of its height, the knob's
/// edges within the bar's ends.
pub fn parts(frame: Frame, size: view::ControlSize, scale: f32, share: f32) -> (Frame, Frame) {
    let middle = frame.y + frame.height / 2.0;
    let (left, width) = (frame.x.round(), frame.width.round());
    let across = |(wide, tall): (f32, f32), x: f32| {
        let tall = (tall * scale).round().max(1.0);
        Frame {
            x,
            y: (middle - tall / 2.0).round(),
            width: wide,
            height: tall,
        }
    };
    let bar = across((width, widget::slider_bar(size)), left);
    let (wide, tall) = widget::slider_knob(size);
    let wide = (wide * scale).round().min(width);
    let knob = across((wide, tall), left + (width - wide) * share.clamp(0.0, 1.0));
    (bar, knob)
}

#[cfg(test)]
mod tests {
    use lokyr_plugin_sdk::view::{ControlSize, Length, Node, Slider};
    use lokyr_vt_core::input::Mods;

    use super::*;
    use crate::layout::Measure;

    /// A font of the tests': a character 6 points wide, a text 14 high, an
    /// icon 16.
    struct Fixed;

    impl Measure for Fixed {
        fn text(&mut self, text: &str) -> (f32, f32) {
            (6.0 * text.chars().count() as f32, 14.0)
        }

        fn icon(&mut self, _: &str) -> (f32, f32) {
            (16.0, 16.0)
        }
    }

    /// The view of a slider of `value`, from 0 to 1 of steps of 0.05, 220
    /// points wide: its knob, 20 wide, has 200 of room, 10 a step.
    fn view(value: f64) -> Node {
        Node::container(vec![
            Node::slider(value, (0.0, 1.0), 0.05)
                .key("opacity")
                .layout(view::Layout {
                    width: Length::Points(220.0),
                    ..view::Layout::default()
                }),
        ])
    }

    /// `node`'s tree and layout at `scale`, and its slider.
    fn laid(node: &Node, scale: f32) -> (Tree, Layout, NodeId) {
        let mut tree = Tree::new();
        let changes = tree.update(node).unwrap();
        let mut layout = Layout::new(scale);
        layout.update(&tree, &changes);
        layout.compute(&tree, None, None, &mut Fixed);
        let slider = tree.by_key(&"opacity".into()).unwrap();
        (tree, layout, slider)
    }

    fn told(event: Option<NodeEvent>) -> Option<(f64, bool)> {
        event.map(|event| {
            assert_eq!(event.key, "opacity".into());
            match event.kind {
                UiEventKind::Slide { value, ended } => (value, ended),
                other => panic!("{other:?}"),
            }
        })
    }

    #[test]
    fn a_knob_taken_again_after_a_render_of_another_value_is_where_it_shows() {
        let (mut tree, mut layout, node) = laid(&view(0.0), 1.0);
        let mut sliders = Sliders::new();
        let y = layout.frame(&tree, node).unwrap().y + 5.0;
        // Dragged to 0.7, 10 of the knob's half and 140 of its room, and
        // let go.
        let press = sliders.press((&tree, &layout), node, (150.0, y));
        assert_eq!(told(press), Some((0.7, false)));
        assert_eq!(told(sliders.release(&tree)), Some((0.7, true)));
        // Taken again before its plugin renders: where it shows still.
        let again = sliders.press((&tree, &layout), node, (150.0, y));
        assert!(again.is_none() && sliders.release(&tree).is_none());
        assert_eq!(sliders.value(&tree, node), Some(0.7));
        // Its plugin renders that value, then another, as a reset gives.
        for value in [0.7, 0.3] {
            let changes = tree.update(&view(value)).unwrap();
            layout.update(&tree, &changes);
            layout.compute(&tree, None, None, &mut Fixed);
            sliders.updated(&tree);
        }
        // Its knob, taken where it is, and let go there.
        assert_eq!(sliders.value(&tree, node), Some(0.3));
        assert!(sliders.press((&tree, &layout), node, (70.0, y)).is_none());
        assert_eq!(sliders.value(&tree, node), Some(0.3));
        assert!(sliders.release(&tree).is_none());
        // Taken again, and dragged to the value asked before.
        sliders.press((&tree, &layout), node, (70.0, y));
        let drag = sliders.drag((&tree, &layout), (150.0, y));
        assert_eq!(told(drag), Some((0.7, false)));
        assert_eq!(told(sliders.release(&tree)), Some((0.7, true)));
    }

    #[test]
    fn a_knob_goes_from_an_end_of_its_bar_to_the_other_within_it() {
        let frame = Frame {
            x: 10.0,
            y: 4.0,
            width: 120.0,
            height: 24.0,
        };
        for (size, (wide, tall), thick) in [
            (ControlSize::Large, (24.0, 20.0), 6.0),
            (ControlSize::Regular, (20.0, 16.0), 6.0),
            (ControlSize::Small, (18.0, 14.0), 4.0),
            (ControlSize::Mini, (16.0, 12.0), 4.0),
        ] {
            let (bar, knob) = parts(frame, size, 1.0, 0.0);
            assert_eq!((bar.x, bar.width, bar.height), (10.0, 120.0, thick));
            assert_eq!((knob.width, knob.height), (wide, tall));
            assert_eq!(knob.x, 10.0, "{size:?}");
            // Both in the middle of the height.
            assert_eq!(bar.y + thick / 2.0, 16.0);
            assert_eq!(knob.y + tall / 2.0, 16.0);
            let (_, end) = parts(frame, size, 1.0, 1.0);
            assert_eq!(end.x + end.width, 130.0);
            let (_, half) = parts(frame, size, 1.0, 0.5);
            assert_eq!(half.x + half.width / 2.0, 70.0);
        }
        // Twice as large at a scale of 2.
        let (bar, knob) = parts(frame, ControlSize::Regular, 2.0, 0.0);
        assert_eq!((bar.height, knob.width, knob.height), (12.0, 40.0, 32.0));
        // A bar narrower than its knob holds it, still.
        let narrow = Frame {
            width: 12.0,
            ..frame
        };
        let (_, knob) = parts(narrow, ControlSize::Regular, 1.0, 1.0);
        assert_eq!((knob.x, knob.width), (10.0, 12.0));
    }

    #[test]
    fn a_press_on_the_bar_brings_the_knob_there_and_a_drag_tells_each_step_once() {
        let (tree, layout, node) = laid(&view(0.3), 1.0);
        let at = |x: f32| (x, 12.0);
        let mut sliders = Sliders::new();
        assert_eq!(sliders.value(&tree, node), Some(0.3));
        // The knob's middle 10 points from the left at 0, 210 at 1.
        let pressed = sliders.press((&tree, &layout), node, at(131.0));
        assert_eq!(told(pressed), Some((0.6, false)));
        assert!(sliders.holds());
        assert_eq!(sliders.value(&tree, node), Some(0.6));
        // Within the same step, nothing; then each step, once.
        let mut drag = |x: f32| told(sliders.drag((&tree, &layout), at(x)));
        assert_eq!(drag(133.0), None);
        assert_eq!(drag(141.0), Some((0.65, false)));
        assert_eq!(drag(141.0), None);
        // Past its ends, and off its box, its ends.
        assert_eq!(drag(900.0), Some((1.0, false)));
        assert_eq!(drag(-40.0), Some((0.0, false)));
        assert_eq!(drag(82.0), Some((0.35, false)));
        // The button goes up: its value once more, as the last.
        assert_eq!(told(sliders.release(&tree)), Some((0.35, true)));
        assert!(!sliders.holds());
        assert_eq!(sliders.release(&tree), None);
        assert_eq!(sliders.drag((&tree, &layout), at(200.0)), None);
        assert_eq!(sliders.value(&tree, node), Some(0.35));
    }

    #[test]
    fn a_knob_taken_off_its_middle_moves_as_far_as_the_pointer_and_a_click_on_it_not_at_all() {
        let (tree, layout, node) = laid(&view(0.5), 1.0);
        let mut sliders = Sliders::new();
        // Its middle at 110: taken 8 right of it, it stays.
        let press =
            |sliders: &mut Sliders, x: f32| told(sliders.press((&tree, &layout), node, (x, 12.0)));
        assert_eq!(press(&mut sliders, 118.0), None);
        assert_eq!(told(sliders.release(&tree)), None);
        assert_eq!(press(&mut sliders, 118.0), None);
        let to = |sliders: &mut Sliders, x: f32| told(sliders.drag((&tree, &layout), (x, 12.0)));
        assert_eq!(to(&mut sliders, 121.0), None);
        assert_eq!(to(&mut sliders, 128.0), Some((0.55, false)));
        // Back where it was, its plugin learns that it ended there.
        assert_eq!(to(&mut sliders, 118.0), Some((0.5, false)));
        assert_eq!(told(sliders.release(&tree)), Some((0.5, true)));
        // Of a value that no step is, a click on it leaves it.
        let (off, _, _) = laid(&view(0.52), 1.0);
        let mut still = Sliders::new();
        assert_eq!(still.press((&off, &layout), node, (118.0, 12.0)), None);
        assert_eq!(still.release(&off), None);
        // Beside the knob, whose edge is at 120, it comes to the pointer.
        // A click on it tells nothing, though its plugin has yet to render
        // the last value that it learned of.
        assert_eq!(press(&mut sliders, 119.9), None);
        assert_eq!(told(sliders.release(&tree)), None);
        assert_eq!(press(&mut sliders, 126.0), Some((0.6, false)));
    }

    #[test]
    fn a_value_asked_shows_until_the_render_and_through_the_renders_of_a_drag() {
        let (mut tree, layout, node) = laid(&view(0.0), 1.0);
        let mut sliders = Sliders::new();
        let _ = sliders.press((&tree, &layout), node, (110.0, 12.0));
        assert_eq!(sliders.shown(&tree), Some((node, 0.5)));
        // A render of an earlier value, while the knob is held.
        tree.update(&view(0.2)).unwrap();
        sliders.updated(&tree);
        assert_eq!(sliders.shown(&tree), Some((node, 0.5)));
        // And of a range that the value asked is past: the range's end.
        let mut narrower = view(0.2);
        if let Kind::Slider(slider) = &mut narrower.children[0].kind {
            slider.max = 0.4;
        }
        tree.update(&narrower).unwrap();
        sliders.updated(&tree);
        assert_eq!(sliders.shown(&tree), Some((node, 0.4)));
        tree.update(&view(0.2)).unwrap();
        sliders.updated(&tree);
        assert_eq!(told(sliders.release(&tree)), Some((0.5, true)));
        assert_eq!(sliders.value(&tree, node), Some(0.5));
        // The next render's, whatever it gives.
        tree.update(&view(0.45)).unwrap();
        assert_eq!(sliders.shown(&tree), None);
        assert_eq!(sliders.value(&tree, node), Some(0.45));
        // Of a slider gone, or disabled, the knob is let go.
        let mut disabled = view(0.45);
        if let Kind::Slider(slider) = &mut disabled.children[0].kind {
            slider.disabled = true;
        }
        for render in [Node::container(vec![]), disabled] {
            let mut sliders = Sliders::new();
            let (mut tree, layout, node) = laid(&view(0.45), 1.0);
            let pressed = sliders.press((&tree, &layout), node, (10.0, 12.0));
            assert_eq!(told(pressed), Some((0.0, false)));
            tree.update(&render).unwrap();
            sliders.updated(&tree);
            assert_eq!(sliders.release(&tree), None);
        }
    }

    #[test]
    fn a_value_asked_of_a_slider_leaves_the_others_theirs() {
        let mut two = view(0.2);
        two.children
            .push(Node::slider(0.7, (0.0, 1.0), 0.05).key("length"));
        let (tree, _, node) = laid(&two, 1.0);
        let other = tree.by_key(&"length".into()).unwrap();
        let mut sliders = Sliders::new();
        assert_eq!(told(sliders.set(&tree, node, 0.4)), Some((0.4, true)));
        assert_eq!(sliders.value(&tree, node), Some(0.4));
        assert_eq!(sliders.value(&tree, other), Some(0.7));
    }

    #[test]
    fn a_disabled_slider_takes_neither_a_press_nor_a_value() {
        let mut view = view(0.5);
        if let Kind::Slider(slider) = &mut view.children[0].kind {
            slider.disabled = true;
        }
        let (tree, layout, node) = laid(&view, 1.0);
        let mut sliders = Sliders::new();
        assert_eq!(sliders.press((&tree, &layout), node, (10.0, 12.0)), None);
        assert_eq!(sliders.drag((&tree, &layout), (200.0, 12.0)), None);
        assert_eq!(sliders.set(&tree, node, 1.0), None);
        assert_eq!(sliders.step(&tree, node, true), None);
        // Another node is no slider.
        let root = tree.root().unwrap();
        assert_eq!(sliders.value(&tree, root), None);
        assert_eq!(sliders.press((&tree, &layout), root, (10.0, 12.0)), None);
    }

    #[test]
    fn the_arrows_step_it_and_home_and_end_go_to_its_ends() {
        let (tree, _, node) = laid(&view(0.3), 1.0);
        let mut sliders = Sliders::new();
        let mut press = |key: Pressed, action: KeyAction, mods: Mods| {
            sliders
                .key(
                    &tree,
                    node,
                    &KeyEvent {
                        action,
                        mods,
                        ..KeyEvent::new(key)
                    },
                )
                .map(|events| events.into_iter().map(|event| told(Some(event))).collect())
        };
        let none = Mods::default();
        let step = |value: f64| Some(vec![Some((value, true))]);
        // Each from the last, before any render.
        assert_eq!(press(Pressed::Right, KeyAction::Press, none), step(0.35));
        assert_eq!(press(Pressed::Up, KeyAction::Repeat, none), step(0.4));
        assert_eq!(press(Pressed::Up, KeyAction::Release, none), Some(vec![]));
        assert_eq!(press(Pressed::Left, KeyAction::Press, none), step(0.35));
        assert_eq!(press(Pressed::Down, KeyAction::Press, none), step(0.3));
        assert_eq!(press(Pressed::End, KeyAction::Press, none), step(1.0));
        // At its end, the key is its own, and moves nothing.
        assert_eq!(press(Pressed::Right, KeyAction::Press, none), Some(vec![]));
        assert_eq!(press(Pressed::Home, KeyAction::Press, none), step(0.0));
        // Of a modifier, or another key, a binding's.
        let command = Mods {
            super_key: true,
            ..none
        };
        assert_eq!(press(Pressed::Right, KeyAction::Press, command), None);
        assert_eq!(press(Pressed::Enter, KeyAction::Press, none), None);
        let root = tree.root().unwrap();
        assert_eq!(
            sliders.key(&tree, root, &KeyEvent::new(Pressed::Right)),
            None
        );
    }

    #[test]
    fn a_slider_of_no_step_takes_any_value_and_steps_by_a_twentieth() {
        let own = Slider {
            value: 10.0,
            min: 10.0,
            max: 30.0,
            ..Slider::default()
        };
        assert_eq!(own.at(0.123), 12.46);
        assert_eq!(own.stepped(10.0, true), 11.0);
        assert_eq!(own.stepped(10.0, false), 10.0);
    }
}
