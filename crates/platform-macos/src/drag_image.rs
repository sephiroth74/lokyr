//! The image of a drag, as of a tab dragged out of its bar: a window of no
//! frame and no shadow over every window, those in full screen too, which
//! the pointer goes through, of a layer that the renderer draws, clear
//! where it draws nothing. It comes from a place small and clear, as a
//! tab's card from the tab, growing to its size as a spring that bounces
//! and fading in, of its layer's transform and opacity, which Core
//! Animation animates of no frame of the app's; it slides to a place as it
//! hides, smaller and fading out; and where it is, it shrinks into its
//! part and grows from it again, of a mask over its layer.

use std::cell::Cell;
use std::ffi::c_void;
use std::ptr::NonNull;
use std::time::Duration;

use lokyr_platform_core::Easing;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AllocAnyThread, MainThreadMarker};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSPopUpMenuWindowLevel, NSView, NSWindow,
    NSWindowAnimationBehavior, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_core_graphics::CGColor;
use objc2_foundation::{NSNumber, NSPoint, NSRect, NSSize, NSString, NSValue};
use objc2_quartz_core::{
    CABasicAnimation, CALayer, CAMediaTiming, CASpringAnimation, CATransaction, CATransform3D,
    NSValueCATransform3DAdditions, kCAFillModeForwards,
};

use crate::layer::{self, LayerView};
use crate::quick;

/// An image as it shows: its frame and its part's, of AppKit's coordinates,
/// and whether it shows whole, or its part alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shown {
    pub(crate) frame: NSRect,
    pub(crate) part: NSRect,
    pub(crate) whole: bool,
}

/// How an image comes, changes or goes: the frame that its part starts
/// from or ends at, of AppKit's coordinates, and how long it takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Motion {
    pub(crate) at: NSRect,
    pub(crate) time: Duration,
}

/// The scale that an image comes from and goes to, of its size.
const SMALL: f64 = 0.6;

/// How much the spring of an image that comes bounces: 0 of one that stops
/// at its size, toward 1 of one that swings past it more, and longer.
const BOUNCE: f64 = 0.45;

/// How far past its end a spring of `bounce` goes at most, as a share of
/// its way: at its first swing, of a damping of `1 - bounce` of the one
/// that just stops it.
fn overshoot(bounce: f64) -> f64 {
    let damping = (1.0 - bounce).clamp(0.0, 1.0);
    (-std::f64::consts::PI * damping / (1.0 - damping * damping).sqrt()).exp()
}

/// How an image shows on its way: scaled about its part's middle, and
/// moved, in points, rightwards and upwards.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    scale: f64,
    by: (f64, f64),
}

impl Pose {
    /// How an image starts that comes from `by` points away: small.
    fn start(by: (f64, f64)) -> Self {
        Self { scale: SMALL, by }
    }

    /// The furthest that its spring takes an image that came from `by`
    /// points away: past its size, and past its place.
    fn farthest(by: (f64, f64)) -> Self {
        let past = overshoot(BOUNCE);
        Self {
            scale: 1.0 + (1.0 - SMALL) * past,
            by: (-by.0 * past, -by.1 * past),
        }
    }

    /// How an image ends that goes: small, where it is.
    fn end() -> Self {
        Self {
            scale: SMALL,
            by: (0.0, 0.0),
        }
    }

    /// How far the pose moves a point that is scaled with the image, the
    /// image's part's middle `anchor` points from it.
    fn shift(&self, anchor: (f64, f64)) -> (f64, f64) {
        (
            (1.0 - self.scale) * anchor.0 + self.by.0,
            (1.0 - self.scale) * anchor.1 + self.by.1,
        )
    }

    /// The box of an image of `size` at this pose, from the corner of the
    /// image at rest, its part's middle at `anchor` from that corner.
    fn box_of(&self, size: NSSize, anchor: NSPoint) -> NSRect {
        let (x, y) = self.shift((anchor.x, anchor.y));
        NSRect::new(
            NSPoint::new(x, y),
            NSSize::new(size.width * self.scale, size.height * self.scale),
        )
    }
}

/// The room that an image's window keeps around the image, in points, for
/// the image to show out of its frame on its way: at its left, below it,
/// at its right and above it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Room {
    left: f64,
    below: f64,
    right: f64,
    above: f64,
}

impl Room {
    /// The room for an image of `size` that shows at each of `poses` on
    /// its way, its part's middle at `anchor` from its corner, of whole
    /// points.
    fn of(size: NSSize, anchor: NSPoint, poses: &[Pose]) -> Self {
        let mut room = Self::default();
        for pose in poses {
            let at = pose.box_of(size, anchor);
            room.left = room.left.max(-at.origin.x);
            room.below = room.below.max(-at.origin.y);
            room.right = room.right.max(at.origin.x + at.size.width - size.width);
            room.above = room.above.max(at.origin.y + at.size.height - size.height);
        }
        Self {
            left: room.left.ceil(),
            below: room.below.ceil(),
            right: room.right.ceil(),
            above: room.above.ceil(),
        }
    }

    /// The frame of the window of an image at `frame`.
    fn around(&self, frame: NSRect) -> NSRect {
        NSRect::new(
            NSPoint::new(frame.origin.x - self.left, frame.origin.y - self.below),
            NSSize::new(
                frame.size.width + self.left + self.right,
                frame.size.height + self.below + self.above,
            ),
        )
    }
}

/// The middle of `rect`.
fn middle(rect: NSRect) -> NSPoint {
    NSPoint::new(
        rect.origin.x + rect.size.width / 2.0,
        rect.origin.y + rect.size.height / 2.0,
    )
}

/// How far `at`'s middle is from `part`'s, rightwards and upwards.
fn travel(part: NSRect, at: NSRect) -> (f64, f64) {
    let (from, to) = (middle(part), middle(at));
    (to.x - from.x, to.y - from.y)
}

/// The middle of the part of the image `shown`, from the image's corner.
fn anchor_of(shown: Shown) -> NSPoint {
    let middle = middle(shown.part);
    NSPoint::new(
        middle.x - shown.frame.origin.x,
        middle.y - shown.frame.origin.y,
    )
}

/// The image of a drag, while it shows.
pub(crate) struct DragImage {
    window: Retained<NSWindow>,
    view: Retained<LayerView>,
    /// The mask of the view's layer: its part, which shows always, and the
    /// rest, the whole image's box, which shrinks into the part and fades
    /// out as the part shows alone.
    part: Retained<CALayer>,
    rest: Retained<CALayer>,
    room: Room,
    shown: Cell<Shown>,
}

impl DragImage {
    /// The image `shown`, in front of every window: at once; or, of
    /// `from`, small and clear, its part's middle at that frame's, growing
    /// to its size as a spring and fading in as it slides to its place.
    pub(crate) fn new(mtm: MainThreadMarker, shown: Shown, from: Option<Motion>) -> Self {
        let from = from
            .map(|from| Motion {
                time: quick::duration(from.time),
                ..from
            })
            .filter(|from| !from.time.is_zero());
        let start = from.map(|from| (Pose::start(travel(shown.part, from.at)), from.time));
        let room = start.map_or_else(Room::default, |(start, _)| {
            Room::of(
                shown.frame.size,
                anchor_of(shown),
                &[start, Pose::farthest(start.by)],
            )
        });
        // SAFETY: a new window, of a valid style, which
        // `setReleasedWhenClosed` below keeps from being released twice.
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                mtm.alloc(),
                room.around(shown.frame),
                NSWindowStyleMask::Borderless,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        // SAFETY: `Retained` owns the window, which closing must then not
        // release.
        unsafe { window.setReleasedWhenClosed(false) };
        window.setOpaque(false);
        window.setBackgroundColor(Some(&NSColor::clearColor()));
        // The image draws its own shadow, of its shape.
        window.setHasShadow(false);
        window.setIgnoresMouseEvents(true);
        window.setLevel(NSPopUpMenuWindowLevel);
        window.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Transient
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
        window.setExcludedFromWindowsMenu(true);
        window.setAnimationBehavior(NSWindowAnimationBehavior::None);
        let content = NSView::initWithFrame(
            mtm.alloc(),
            NSRect::new(NSPoint::ZERO, room.around(shown.frame).size),
        );
        content.setWantsLayer(true);
        let view = LayerView::within(
            mtm,
            NSRect::new(NSPoint::new(room.left, room.below), shown.frame.size),
        );
        content.addSubview(&view);
        window.setContentView(Some(&content));
        let (part, rest) = (CALayer::new(), CALayer::new());
        let this = Self {
            window,
            view,
            part,
            rest,
            room,
            shown: Cell::new(shown),
        };
        this.mask();
        if let Some((start, time)) = start
            && let Some(layer) = this.view.layer()
            && let Some(start) = this.transform(start)
        {
            spring(&layer, start, time);
            animate(&layer, "opacity", &NSNumber::new_f32(0.0), time);
        }
        this.window.orderFrontRegardless();
        this
    }

    /// The transform of the view's layer that shows the image at `pose`,
    /// in the layer above it, the window's content's: about the layer's
    /// own point, which the part's middle is away from.
    fn transform(&self, pose: Pose) -> Option<CATransform3D> {
        let layer = self.view.layer()?;
        let above = self.window.contentView()?;
        let (frame, anchor) = (self.view.frame(), anchor_of(self.shown.get()));
        let in_layer = |x: f64, y: f64| {
            above
                .convertRectToLayer(NSRect::new(NSPoint::new(x, y), NSSize::ZERO))
                .origin
        };
        // The part's middle, and where the pose moves it, in that layer.
        let (x, y) = (frame.origin.x + anchor.x, frame.origin.y + anchor.y);
        let (middle, moved) = (in_layer(x, y), in_layer(x + pose.by.0, y + pose.by.1));
        let position = layer.position();
        let (x, y) = Pose {
            by: (moved.x - middle.x, moved.y - middle.y),
            ..pose
        }
        .shift((middle.x - position.x, middle.y - position.y));
        Some(scaled(pose.scale, x, y))
    }

    /// Masks the view's layer of the image's part and of the rest, as the
    /// image first shows.
    fn mask(&self) {
        let Some(layer) = self.view.layer() else {
            return;
        };
        let shown = self.shown.get();
        let (whole, within) = (self.whole_box(), self.part_box());
        let opaque = CGColor::new_srgb(0.0, 0.0, 0.0, 1.0);
        let mask = CALayer::new();
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        mask.setFrame(whole);
        for piece in [&self.part, &self.rest] {
            piece.setBackgroundColor(Some(&opaque));
            mask.addSublayer(piece);
        }
        self.part.setFrame(within);
        self.rest.setFrame(if shown.whole { whole } else { within });
        self.rest.setOpacity(if shown.whole { 1.0 } else { 0.0 });
        // SAFETY: a mask of no superlayer, as a layer's takes.
        unsafe { layer.setMask(Some(&mask)) };
        CATransaction::commit();
    }

    /// The image's whole box and its part's, in its layer.
    fn whole_box(&self) -> NSRect {
        self.view.convertRectToLayer(self.view.bounds())
    }

    fn part_box(&self) -> NSRect {
        let shown = self.shown.get();
        self.view.convertRectToLayer(NSRect::new(
            NSPoint::new(
                shown.part.origin.x - shown.frame.origin.x,
                shown.part.origin.y - shown.frame.origin.y,
            ),
            shown.part.size,
        ))
    }

    /// Animates the mask's rest from the box `from` and the opacity
    /// `opacity`, over `time`, to where it is.
    fn change_rest(&self, from: NSRect, opacity: f32, time: Duration) {
        let bounds = NSRect::new(NSPoint::ZERO, from.size);
        animate(&self.rest, "bounds", &rect_value(bounds), time);
        animate(&self.rest, "position", &point_value(middle(from)), time);
        animate(&self.rest, "opacity", &NSNumber::new_f32(opacity), time);
    }

    /// Shows the rest of the image, `whole`, or its part alone: over
    /// `time`, from how it shows now, in the middle of a change too, or at
    /// once of none.
    fn set_whole(&self, whole: bool, time: Duration) {
        // SAFETY: the layer's presentation, a copy as it shows now, read
        // on the main thread.
        let now = unsafe { self.rest.presentationLayer() }.unwrap_or_else(|| self.rest.clone());
        let (from, opacity) = (now.frame(), now.opacity());
        let to = if whole {
            self.whole_box()
        } else {
            self.part_box()
        };
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.rest.setFrame(to);
        self.rest.setOpacity(if whole { 1.0 } else { 0.0 });
        CATransaction::commit();
        if time.is_zero() {
            for key in ["bounds", "position", "opacity"] {
                self.rest.removeAnimationForKey(&NSString::from_str(key));
            }
        } else {
            self.change_rest(from, opacity, time);
        }
    }

    /// Moves the image to where `shown` says, of its size, and shows it
    /// whole or its part alone as it says: at once; or, of `from`, the rest
    /// growing from the part or shrinking into it over its time.
    pub(crate) fn place(&self, shown: Shown, from: Option<Motion>) {
        let before = self.shown.replace(shown);
        let frame = self.room.around(shown.frame);
        let now = self.window.frame();
        if now.size == frame.size {
            if now.origin != frame.origin {
                self.window.setFrameOrigin(frame.origin);
            }
        } else {
            self.window.setFrame_display(frame, false);
            self.view.setFrame(NSRect::new(
                NSPoint::new(self.room.left, self.room.below),
                shown.frame.size,
            ));
        }
        let time = from.map_or(Duration::ZERO, |from| quick::duration(from.time));
        let moved = |rect: NSRect, frame: NSRect| {
            NSRect::new(
                NSPoint::new(
                    rect.origin.x - frame.origin.x,
                    rect.origin.y - frame.origin.y,
                ),
                rect.size,
            )
        };
        // A part elsewhere in the image, or an image of another size: the
        // mask's pieces at their new places, at once.
        if moved(before.part, before.frame) != moved(shown.part, shown.frame)
            || before.frame.size != shown.frame.size
        {
            CATransaction::begin();
            CATransaction::setDisableActions(true);
            if let Some(mask) = self.view.layer().and_then(|layer| layer.mask()) {
                mask.setFrame(self.whole_box());
            }
            self.part.setFrame(self.part_box());
            CATransaction::commit();
            self.set_whole(shown.whole, Duration::ZERO);
        } else if before.whole != shown.whole {
            self.set_whole(shown.whole, time);
        }
    }

    /// The view of its layer, by its address, for a renderer: it lives as
    /// long as the image.
    pub(crate) fn address(&self) -> NonNull<c_void> {
        self.view.address()
    }

    /// Hides the image, at once, or, of `to`, its part's middle sliding to
    /// that frame's as it shrinks and fades out, at once where the system
    /// reduces motion; the window goes once it hid.
    pub(crate) fn hide(self, to: Option<Motion>) {
        let to = to
            .map(|to| Motion {
                time: quick::duration(to.time),
                ..to
            })
            .filter(|to| !to.time.is_zero());
        let Some(to) = to else {
            self.window.orderOut(None);
            return;
        };
        if let (Some(layer), Some(end)) = (self.view.layer(), self.transform(Pose::end())) {
            shrink(&layer, end, to.time);
        }
        // The window slides as far as its part is from where it ends, of
        // its size.
        let by = travel(self.shown.get().part, to.at);
        let frame = self.window.frame();
        let there = NSRect::new(
            NSPoint::new(frame.origin.x + by.0, frame.origin.y + by.1),
            frame.size,
        );
        let ended = self.window.clone();
        quick::slide(
            &self.window,
            to.time,
            true,
            move |animator| {
                animator.setFrame_display(there, true);
                animator.setAlphaValue(0.0);
            },
            move || ended.orderOut(None),
        );
    }
}

/// `point` and `rect` as the values that an animation of a layer's place or
/// of its bounds takes.
fn point_value(point: NSPoint) -> Retained<NSValue> {
    // SAFETY: a value of a point.
    unsafe { NSValue::valueWithPoint(point) }
}

fn rect_value(rect: NSRect) -> Retained<NSValue> {
    // SAFETY: a value of a rectangle.
    unsafe { NSValue::valueWithRect(rect) }
}

/// A transform that scales by `scale` and moves by `x` and `y`.
fn scaled(scale: f64, x: f64, y: f64) -> CATransform3D {
    CATransform3D {
        m11: scale,
        m12: 0.0,
        m13: 0.0,
        m14: 0.0,
        m21: 0.0,
        m22: scale,
        m23: 0.0,
        m24: 0.0,
        m31: 0.0,
        m32: 0.0,
        m33: 1.0,
        m34: 0.0,
        m41: x,
        m42: y,
        m43: 0.0,
        m44: 1.0,
    }
}

/// Springs `layer`'s transform from `from` to its own, which it seems to
/// reach in `time` and swings past, until it settles.
fn spring(layer: &CALayer, from: CATransform3D, time: Duration) {
    let key = NSString::from_str("transform");
    let animation = CASpringAnimation::initWithPerceptualDuration_bounce(
        CASpringAnimation::alloc(),
        time.as_secs_f64(),
        BOUNCE,
    );
    animation.setKeyPath(Some(&key));
    // SAFETY: a value of a transform, as the animation of this key takes.
    unsafe { animation.setFromValue(Some(&NSValue::valueWithCATransform3D(from))) };
    animation.setDuration(animation.settlingDuration());
    layer.addAnimation_forKey(&animation, Some(&key));
}

/// Animates `layer`'s transform from how it shows now to `to`, over
/// `time`, slow at its start, and holds it there.
fn shrink(layer: &CALayer, to: CATransform3D, time: Duration) {
    let key = NSString::from_str("transform");
    let animation = CABasicAnimation::animationWithKeyPath(Some(&key));
    // SAFETY: a value of a transform, as the animation of this key takes.
    unsafe { animation.setToValue(Some(&NSValue::valueWithCATransform3D(to))) };
    animation.setDuration(time.as_secs_f64());
    animation.setTimingFunction(Some(&layer::timing(Easing::EaseIn)));
    // SAFETY: Core Animation's constant.
    animation.setFillMode(unsafe { kCAFillModeForwards });
    animation.setRemovedOnCompletion(false);
    layer.addAnimation_forKey(&animation, Some(&key));
}

/// Animates `layer`'s `key` from `from` to where it is, over `time`, slow
/// at its end, in place of an animation of that key under way.
fn animate(layer: &CALayer, key: &str, from: &AnyObject, time: Duration) {
    let key = NSString::from_str(key);
    let animation = CABasicAnimation::animationWithKeyPath(Some(&key));
    // SAFETY: a value of the kind that the animation of this key takes.
    unsafe { animation.setFromValue(Some(from)) };
    animation.setDuration(time.as_secs_f64());
    animation.setTimingFunction(Some(&layer::timing(Easing::EaseOut)));
    layer.addAnimation_forKey(&animation, Some(&key));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f64, y: f64, width: f64, height: f64) -> NSRect {
        NSRect::new(NSPoint::new(x, y), NSSize::new(width, height))
    }

    #[test]
    fn a_part_s_travel_is_its_middle_s_to_the_other_frame_s() {
        // A part of a tab's size, and a tab's place up and to the left of
        // it, in coordinates that go upwards.
        let part = rect(130.0, 400.0, 160.0, 28.0);
        assert_eq!(travel(part, rect(100.0, 470.0, 160.0, 28.0)), (-30.0, 70.0));
        // Of another size, by their middles.
        assert_eq!(travel(part, rect(100.0, 470.0, 100.0, 20.0)), (-60.0, 66.0));
        assert_eq!(travel(part, part), (0.0, 0.0));
    }

    #[test]
    fn an_image_s_anchor_is_its_part_s_middle_from_its_corner() {
        let shown = Shown {
            frame: rect(100.0, 300.0, 400.0, 250.0),
            part: rect(130.0, 500.0, 160.0, 28.0),
            whole: true,
        };
        assert_eq!(anchor_of(shown), NSPoint::new(110.0, 214.0));
    }

    #[test]
    fn a_spring_goes_past_its_end_by_more_as_it_bounces_more() {
        assert_eq!(overshoot(0.0), 0.0);
        assert!((overshoot(0.5) - 0.163).abs() < 0.001, "{}", overshoot(0.5));
        assert_eq!(overshoot(1.0), 1.0);
        assert!(overshoot(0.3) < overshoot(0.4));
    }

    #[test]
    fn an_image_starts_small_from_where_it_comes_and_swings_past_its_size_and_place() {
        let by = (-30.0, 70.0);
        assert_eq!(Pose::start(by), Pose { scale: SMALL, by });
        let past = overshoot(BOUNCE);
        assert!(past > 0.0 && past < 0.5, "{past}");
        // Past its size by that share of what it grew, and past its place
        // by that share of its way, further along it.
        let farthest = Pose::farthest(by);
        assert_eq!(farthest.scale, 1.0 + (1.0 - SMALL) * past);
        assert_eq!(farthest.by, (30.0 * past, -70.0 * past));
        // It goes small again, where it is.
        assert_eq!(
            Pose::end(),
            Pose {
                scale: SMALL,
                by: (0.0, 0.0)
            }
        );
    }

    #[test]
    fn a_pose_scales_an_image_about_its_part_s_middle_and_moves_it() {
        let pose = Pose {
            scale: 0.25,
            by: (4.0, -6.0),
        };
        // A point 10 points left of the part's middle and 20 below it
        // comes three quarters of the way to it, then moves with the
        // image.
        assert_eq!(pose.shift((10.0, 20.0)), (11.5, 9.0));
        assert_eq!(pose.shift((0.0, 0.0)), (4.0, -6.0));
        // The image's box, from its corner at rest: a quarter of its size,
        // its part's middle moved alone.
        let size = NSSize::new(400.0, 250.0);
        let anchor = NSPoint::new(100.0, 220.0);
        assert_eq!(pose.box_of(size, anchor), rect(79.0, 159.0, 100.0, 62.5));
        let rest = Pose {
            scale: 1.0,
            by: (0.0, 0.0),
        };
        assert_eq!(rest.box_of(size, anchor), rect(0.0, 0.0, 400.0, 250.0));
    }

    #[test]
    fn a_window_keeps_room_on_the_sides_that_the_image_shows_past_on_its_way() {
        let size = NSSize::new(400.0, 250.0);
        let anchor = NSPoint::new(100.0, 220.0);
        assert_eq!(Room::of(size, anchor, &[]), Room::default());
        // Small, up and to the left: its box from (20, 180) to (220, 305).
        let small = Pose {
            scale: 0.5,
            by: (-30.0, 70.0),
        };
        assert_eq!(
            Room::of(size, anchor, &[small]),
            Room {
                left: 0.0,
                below: 0.0,
                right: 0.0,
                above: 55.0,
            }
        );
        // Larger, down and to the right: from (-21.5, -62) to (478.5,
        // 250.5), of whole points.
        let large = Pose {
            scale: 1.25,
            by: (3.5, -7.0),
        };
        assert_eq!(
            Room::of(size, anchor, &[large]),
            Room {
                left: 22.0,
                below: 62.0,
                right: 79.0,
                above: 1.0,
            }
        );
        // Of both, the most on each side.
        let room = Room::of(size, anchor, &[small, large]);
        assert_eq!(
            room,
            Room {
                left: 22.0,
                below: 62.0,
                right: 79.0,
                above: 55.0,
            }
        );
        // The window's frame holds the image's and its room.
        let frame = rect(100.0, 300.0, 400.0, 250.0);
        assert_eq!(room.around(frame), rect(78.0, 238.0, 501.0, 367.0));
        assert_eq!(Room::default().around(frame), frame);
    }
}
