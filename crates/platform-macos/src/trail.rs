//! The trail that a window's cursor leaves as it jumps, on a layer of a
//! view under the cursor's: a gradient of its color, of none at the tail,
//! cut to the outline between the tail and the cursor, which the window
//! server draws in, and fades, with no frame of the app's. Nothing shows at
//! its end, and nothing runs.

use std::time::Duration;

use lokyr_platform_core::{Easing, Point, Trail};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAutoresizingMaskOptions, NSResponder, NSView, NSWindowOrderingMode};
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGColor, CGMutablePath};
use objc2_foundation::{NSArray, NSNumber, NSObject, NSPoint, NSString, NSValue};
use objc2_quartz_core::{
    CABasicAnimation, CAGradientLayer, CAKeyframeAnimation, CAMediaTiming, CAShapeLayer,
    CATransaction,
};

use crate::layer::timing;
use crate::sweep::up;

/// The key of the trail's animations on their layers.
const TRAIL: &str = "trail";

/// The key of the animation of the gradient's start, which follows the
/// tail.
const FOLLOWS: &str = "follows";

/// How many parts of the trail's time its outline goes through, each at a
/// constant rate: about 10 ms each, less than a refresh of the display.
const PARTS: u32 = 24;

define_class!(
    // SAFETY: `NSView` has no requirement of its subclasses that this one
    // breaks, and the view does not implement `Drop`.
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    pub(crate) struct TrailView;

    impl TrailView {
        // SAFETY: AppKit's signature: clicks go through, to the content's
        // view.
        #[unsafe(method_id(hitTest:))]
        fn hit_test(&self, _point: NSPoint) -> Option<Retained<NSView>> {
            None
        }
    }
);

impl TrailView {
    /// A view of no trail over the content view `over`, as large, right
    /// under its view `cursor`.
    pub(crate) fn new(mtm: MainThreadMarker, over: &NSView, cursor: &NSView) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        // SAFETY: `NSView`'s `initWithFrame:` has this signature.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: over.bounds()] };
        view.setWantsLayer(true);
        view.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        over.addSubview_positioned_relativeTo(&view, NSWindowOrderingMode::Below, Some(cursor));
        view
    }

    /// Shows `trail` from its start, in place of the one that it showed;
    /// `None` shows none.
    pub(crate) fn show(&self, trail: Option<&Trail>) {
        let Some(layer) = self.layer() else {
            return;
        };
        let scale = self
            .window()
            .map_or(1.0, |window| window.backingScaleFactor());
        // No implicit animation of the layers that come and go.
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        // SAFETY: no sublayers, which the view's layer takes.
        unsafe { layer.setSublayers(None) };
        if let Some(trail) = trail {
            layer.addSublayer(&trail_layer(trail, self.bounds().size.height, scale));
        }
        CATransaction::commit();
    }
}

/// The layer of `trail`, in a view `height` points high, on a display of
/// `scale` pixels a point: its gradient, whose mask, its outline, draws in
/// to the cursor as the layer fades. Its own opacity is none, which it
/// shows once its animations end, and go.
fn trail_layer(trail: &Trail, height: f64, scale: f64) -> Retained<CAGradientLayer> {
    let (origin, size) = trail.within();
    let layer = CAGradientLayer::new();
    layer.setFrame(up(origin, size, (0.0, height)));
    let [red, green, blue, alpha] = trail.color;
    let colors = [0.0, alpha].map(|alpha| CGColor::new_srgb(red, green, blue, alpha));
    let colors: [&AnyObject; 2] = [colors[0].as_ref(), colors[1].as_ref()];
    // SAFETY: colors, as a gradient takes.
    unsafe { layer.setColors(Some(&NSArray::from_slice(&colors))) };
    // From the shape's middle at the tail to its middle at the cursor, as
    // shares of the layer, whose y goes up.
    let middle = |of: Point| {
        CGPoint::new(
            (of.x + trail.size.width / 2.0 - origin.x) / size.width.max(f64::MIN_POSITIVE),
            1.0 - (of.y + trail.size.height / 2.0 - origin.y) / size.height.max(f64::MIN_POSITIVE),
        )
    };
    layer.setStartPoint(middle(trail.tail));
    layer.setEndPoint(middle(trail.to));
    layer.setOpacity(0.0);
    let at = |part: u32| trail.duration * part / PARTS;
    // The gradient goes with the tail, which stays clear, up to a part
    // before the end: a gradient of no length would show whole.
    let starts: Vec<Retained<NSValue>> = (0..=PARTS)
        .map(|part| middle(trail.tail_at(at(part.min(PARTS - 1)))))
        // SAFETY: a point, which the value copies.
        .map(|start| unsafe { NSValue::valueWithPoint(start) })
        .collect();
    let follows =
        CAKeyframeAnimation::animationWithKeyPath(Some(&NSString::from_str("startPoint")));
    let values: Vec<&AnyObject> = starts.iter().map(|start| (**start).as_ref()).collect();
    // SAFETY: values of points, as an animation of the start takes.
    unsafe { follows.setValues(Some(&NSArray::from_slice(&values))) };
    follows.setDuration(trail.duration.as_secs_f64());
    layer.addAnimation_forKey(&follows, Some(&NSString::from_str(FOLLOWS)));
    let mask = CAShapeLayer::new();
    mask.setFrame(CGRect::new(
        CGPoint::ZERO,
        CGSize::new(size.width, size.height),
    ));
    mask.setContentsScale(scale);
    let outlines: Vec<CFRetained<CGMutablePath>> =
        (0..=PARTS).map(|part| outline(trail, at(part))).collect();
    mask.setPath(outlines.last().map(|path| &***path));
    let draws_in = CAKeyframeAnimation::animationWithKeyPath(Some(&NSString::from_str("path")));
    let values: Vec<&AnyObject> = outlines.iter().map(|path| (***path).as_ref()).collect();
    // SAFETY: paths, as an animation of a shape's path takes, each of the
    // same elements, whose points go from one's to the next's.
    unsafe { draws_in.setValues(Some(&NSArray::from_slice(&values))) };
    draws_in.setDuration(trail.duration.as_secs_f64());
    mask.addAnimation_forKey(&draws_in, Some(&NSString::from_str(TRAIL)));
    // SAFETY: a layer of no superlayer, which is the mask of this one alone.
    unsafe { layer.setMask(Some(&mask)) };
    let fades = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("opacity")));
    // SAFETY: numbers, as an animation of the opacity takes.
    unsafe {
        fades.setFromValue(Some(&NSNumber::new_f64(1.0)));
        fades.setToValue(Some(&NSNumber::new_f64(0.0)));
    }
    fades.setDuration(trail.duration.as_secs_f64());
    fades.setTimingFunction(Some(&timing(Easing::EaseIn)));
    layer.addAnimation_forKey(&fades, Some(&NSString::from_str(TRAIL)));
    layer
}

/// The outline of `trail`, `passed` after its start, in its layer, whose
/// origin is its bottom left corner.
fn outline(trail: &Trail, passed: Duration) -> CFRetained<CGMutablePath> {
    let (origin, size) = trail.within();
    let path = CGMutablePath::new();
    for (at, corner) in trail.outline(passed).into_iter().enumerate() {
        let (x, y) = (corner.x - origin.x, size.height - (corner.y - origin.y));
        // SAFETY: a path of the call's own, and no transform.
        unsafe {
            if at == 0 {
                CGMutablePath::move_to_point(Some(&path), std::ptr::null(), x, y);
            } else {
                CGMutablePath::add_line_to_point(Some(&path), std::ptr::null(), x, y);
            }
        }
    }
    CGMutablePath::close_subpath(Some(&path));
    path
}

#[cfg(test)]
mod tests {
    use lokyr_platform_core::{Size, Slide};
    use objc2_core_graphics::CGPath;

    use super::*;

    /// A trail down to the right, from (100, 50) to (180, 110), of a shape
    /// of 10 by 20 points.
    fn trail() -> Trail {
        Trail {
            tail: Point { x: 100.0, y: 50.0 },
            head: Point { x: 100.0, y: 50.0 },
            to: Point { x: 180.0, y: 110.0 },
            size: Size {
                width: 10.0,
                height: 20.0,
            },
            color: [1.0, 0.5, 0.0, 0.6],
            duration: Duration::from_millis(240),
            easing: Easing::EaseOut,
            slide: None,
        }
    }

    fn mask(layer: &CAGradientLayer) -> Retained<CAShapeLayer> {
        let mask = layer.mask().expect("the outline's mask");
        mask.downcast::<CAShapeLayer>().expect("a shape")
    }

    /// The boxes of the outlines that the mask goes through: their left,
    /// their top as the layer's y goes up, and their size.
    fn of_boxes(mask: &CAShapeLayer) -> Vec<(f64, f64, f64, f64)> {
        // SAFETY: the key that the layer's animation has.
        let found = unsafe { mask.animationForKey(&NSString::from_str(TRAIL)) };
        let frames = found
            .expect("the outline's animation")
            .downcast::<CAKeyframeAnimation>()
            .expect("keyframes");
        assert_eq!(frames.duration(), 0.24);
        let values = frames.values().expect("the outlines");
        (0..values.count())
            .map(|at| {
                let path = values.objectAtIndex(at);
                // SAFETY: a path, as the layer's animation has them, which
                // `values` keeps meanwhile.
                let path = unsafe { &*Retained::as_ptr(&path).cast::<CGPath>() };
                let of = CGPath::path_bounding_box(Some(path));
                (
                    of.origin.x,
                    of.origin.y + of.size.height,
                    of.size.width,
                    of.size.height,
                )
            })
            .collect()
    }

    // One test of both, as Core Animation takes the animations of a layer
    // in no window away once another thread that made layers ends.
    #[test]
    fn a_trail_s_layer_draws_in_to_the_cursor_and_shows_nothing_at_its_end() {
        let layer = trail_layer(&trail(), 400.0, 2.0);
        // From the tail's corner to the cursor's far one, from the bottom.
        let frame = layer.frame();
        assert_eq!((frame.origin.x, frame.origin.y), (100.0, 270.0));
        assert_eq!((frame.size.width, frame.size.height), (90.0, 80.0));
        // From the shape's middle at the tail to its middle at the cursor.
        let (start, end) = (layer.startPoint(), layer.endPoint());
        assert_eq!((start.x, start.y), (5.0 / 90.0, 1.0 - 10.0 / 80.0));
        assert_eq!((end.x, end.y), (85.0 / 90.0, 1.0 - 70.0 / 80.0));
        // Of none at the tail, and of its opacity at the cursor.
        let colors = layer.colors().expect("the gradient's colors");
        let alphas: Vec<f64> = (0..colors.count())
            .map(|at| {
                let color = colors.objectAtIndex(at);
                // SAFETY: a color, as the gradient has them, which `colors`
                // keeps meanwhile.
                CGColor::alpha(Some(unsafe {
                    &*Retained::as_ptr(&color).cast::<CGColor>()
                }))
            })
            .collect();
        assert_eq!(alphas, [0.0, 0.6]);
        // The gradient's start goes with the tail, short of the cursor.
        // SAFETY: the key that the layer's animation has.
        let follows = unsafe { layer.animationForKey(&NSString::from_str(FOLLOWS)) }
            .expect("the gradient's animation")
            .downcast::<CAKeyframeAnimation>()
            .expect("keyframes");
        assert_eq!(follows.duration(), 0.24);
        let starts = follows.values().expect("the starts");
        let at = |at: usize| {
            let start = starts.objectAtIndex(at).downcast::<NSValue>();
            // SAFETY: a value of a point, as the animation has them.
            let start = unsafe { start.expect("a point").pointValue() };
            (start.x, start.y)
        };
        assert_eq!(starts.count(), 25);
        assert_eq!(at(0), (start.x, start.y));
        for next in 1..24 {
            let (before, now) = (at(next - 1), at(next));
            assert!(now.0 > before.0 && now.0 < end.x, "{before:?} {now:?}");
            assert!(now.1 < before.1 && now.1 > end.y, "{before:?} {now:?}");
        }
        assert_eq!(at(24), at(23));
        // Faded for its time, and none once it ends.
        assert_eq!(layer.opacity(), 0.0);
        // SAFETY: the key that the layer's animation has.
        let fades = unsafe { layer.animationForKey(&NSString::from_str(TRAIL)) }
            .expect("the fade")
            .downcast::<CABasicAnimation>()
            .expect("an animation from a value to another");
        assert_eq!(fades.duration(), 0.24);
        let of = |value: Option<Retained<AnyObject>>| {
            let value = value.expect("a value").downcast::<NSNumber>();
            value.expect("a number").as_f64()
        };
        assert_eq!((of(fades.fromValue()), of(fades.toValue())), (1.0, 0.0));
        let mask = mask(&layer);
        assert_eq!(mask.contentsScale(), 2.0);
        let boxes = of_boxes(&mask);
        assert_eq!(boxes.len(), 25);
        // The whole way at first, the cursor's shape alone at last, the far
        // corner there throughout.
        assert_eq!(boxes[0], (0.0, 80.0, 90.0, 80.0));
        assert_eq!(boxes[24], (80.0, 20.0, 10.0, 20.0));
        let last = CGPath::path_bounding_box(mask.path().as_deref());
        assert_eq!((last.origin.x, last.size.width), (80.0, 10.0));
        for pair in boxes.windows(2) {
            let ((left, top, width, _), (next_left, next_top, next_width, _)) = (pair[0], pair[1]);
            assert!(next_left > left && next_top < top, "{pair:?}");
            assert!((left + width - 90.0).abs() < 1e-9);
            assert!((next_left + next_width - 90.0).abs() < 1e-9);
        }
        // A trail of a cursor that slides starts as long as the way it went.
        let sliding = Trail {
            slide: Some(Slide {
                duration: Duration::from_millis(80),
                easing: Easing::EaseOut,
            }),
            ..trail()
        };
        let sliding = trail_layer(&sliding, 400.0, 1.0);
        let mask = sliding.mask().expect("the outline's mask");
        let boxes = of_boxes(&mask.downcast::<CAShapeLayer>().expect("a shape"));
        // The cursor's shape where it was, then its way, then where it is.
        assert_eq!(boxes[0], (0.0, 80.0, 10.0, 20.0));
        assert_eq!(boxes[24], (80.0, 20.0, 10.0, 20.0));
        let widest = boxes.iter().map(|of| of.2).fold(0.0, f64::max);
        assert!(widest > 30.0 && widest < 90.0, "{widest}");
    }
}
