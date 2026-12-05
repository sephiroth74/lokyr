//! The image of a drag, as of a tab dragged out of its bar: a window of no
//! frame and no shadow over every window, those in full screen too, which
//! the pointer goes through, of a layer that the renderer draws, clear
//! where it draws nothing. It grows from its part, as a tab's card from the
//! tab, and shrinks into it, of a mask over its layer and of the layer's
//! place, which Core Animation animates of no frame of the app's; and it
//! slides to a place as it hides, fading out.

use std::cell::Cell;
use std::ffi::c_void;
use std::ptr::NonNull;
use std::time::Duration;

use lokyr_platform_core::Easing;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSPopUpMenuWindowLevel, NSView, NSWindow,
    NSWindowAnimationBehavior, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_core_graphics::CGColor;
use objc2_foundation::{NSNumber, NSPoint, NSRect, NSSize, NSString, NSValue};
use objc2_quartz_core::{CABasicAnimation, CALayer, CAMediaTiming, CATransaction};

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

/// The room that an image's window keeps around the image, in points, for
/// the image's part to start out of the image's frame: at its left, below
/// it, at its right and above it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Room {
    left: f64,
    below: f64,
    right: f64,
    above: f64,
}

impl Room {
    /// The room for an image that starts `by` points from its place,
    /// rightwards and upwards, of whole points.
    fn of(by: (f64, f64)) -> Self {
        Self {
            left: (-by.0).max(0.0).ceil(),
            below: (-by.1).max(0.0).ceil(),
            right: by.0.max(0.0).ceil(),
            above: by.1.max(0.0).ceil(),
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
    /// `from`, its part starting there and sliding to its place, as the
    /// rest grows from it.
    pub(crate) fn new(mtm: MainThreadMarker, shown: Shown, from: Option<Motion>) -> Self {
        let from = from
            .map(|from| Motion {
                time: quick::duration(from.time),
                ..from
            })
            .filter(|from| !from.time.is_zero());
        let by = from.map_or((0.0, 0.0), |from| travel(shown.part, from.at));
        let room = Room::of(by);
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
        this.mask(from);
        if let (Some(from), Some(layer)) = (from, this.view.layer()) {
            // Its layer starts as far from its place as its part from the
            // part's, in its superview's layer.
            let frame = this.view.frame();
            let moved = NSRect::new(
                NSPoint::new(frame.origin.x + by.0, frame.origin.y + by.1),
                frame.size,
            );
            let (here, there) = (
                content.convertRectToLayer(frame),
                content.convertRectToLayer(moved),
            );
            let position = layer.position();
            let start = NSPoint::new(
                position.x + there.origin.x - here.origin.x,
                position.y + there.origin.y - here.origin.y,
            );
            animate(&layer, "position", &point_value(start), from.time);
        }
        this.window.orderFrontRegardless();
        this
    }

    /// Masks the view's layer of the image's part and of the rest, as the
    /// image first shows: the rest growing from the part and fading in
    /// over `from`'s time, of an image that shows whole.
    fn mask(&self, from: Option<Motion>) {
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
        if let Some(from) = from.filter(|_| shown.whole) {
            self.change_rest(within, 0.0, from.time);
        }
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

    /// Hides the image, at once, or, of `to`, its part sliding there as the
    /// rest shrinks into it, and fading out as it goes, at once where the
    /// system reduces motion; the window goes once it hid.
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
        let shown = self.shown.get();
        self.set_whole(false, to.time);
        // The window slides as far as its part is from where it ends, of
        // its size.
        let by = travel(shown.part, to.at);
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
    fn a_window_keeps_room_on_the_sides_that_the_image_starts_from() {
        assert_eq!(Room::of((0.0, 0.0)), Room::default());
        // From the left and above: room at the left and above, of whole
        // points.
        let room = Room::of((-30.5, 70.0));
        assert_eq!(
            room,
            Room {
                left: 31.0,
                below: 0.0,
                right: 0.0,
                above: 70.0,
            }
        );
        // From the right and below.
        let other = Room::of((12.0, -8.25));
        assert_eq!(
            other,
            Room {
                left: 0.0,
                below: 9.0,
                right: 12.0,
                above: 0.0,
            }
        );
        // The window's frame holds the image's, and the image started
        // `by` from its place.
        let frame = rect(100.0, 300.0, 368.0, 250.0);
        assert_eq!(room.around(frame), rect(69.0, 300.0, 399.0, 320.0));
        assert_eq!(other.around(frame), rect(100.0, 291.0, 380.0, 259.0));
        assert_eq!(Room::default().around(frame), frame);
    }
}
