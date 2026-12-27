//! Windows, their content view, and the delegate that tells what happens
//! to them.

use std::cell::{Cell, OnceCell, RefCell};
use std::ffi::c_void;
use std::ptr::NonNull;
use std::rc::{Rc, Weak};

use lokyr_platform_core::{
    Backdrop, ContentRect, DragAnswer, DragOut, Dragged, Dropped, Fill, Ime, Layer, LayerPlace,
    MouseButton, PixelSize, Pixels, Point, PointerArea, PointerShape, QuickPlace, ScreenPoint,
    ScreenRect, ScrollDelta, ScrollPhase, Size, Sweep, Titlebar, Trail, WindowAttributes,
    WindowEvent, WindowId, WindowSize,
};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, ProtocolObject, Sel};
use objc2::{
    AnyThread, ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
};
use objc2_app_kit::{
    NSApplicationPresentationOptions, NSBackingStoreType, NSColor, NSCursor, NSDragOperation,
    NSDraggingContext, NSDraggingDestination, NSDraggingInfo, NSDraggingItem,
    NSDraggingItemEnumerationOptions, NSDraggingSession, NSDraggingSource, NSEvent, NSEventPhase,
    NSEventType, NSFloatingWindowLevel, NSNormalWindowLevel, NSPasteboard, NSPasteboardItem,
    NSResponder, NSScreen, NSTextInputClient, NSTitlebarSeparatorStyle, NSToolbar, NSTrackingArea,
    NSTrackingAreaOptions, NSView, NSViewLayerContentsPlacement, NSWindow, NSWindowButton,
    NSWindowDelegate, NSWindowOcclusionState, NSWindowStyleMask, NSWindowTabbingMode,
    NSWindowTitleVisibility, NSWindowToolbarStyle,
};
use objc2_foundation::{
    NSArray, NSAttributedString, NSAttributedStringKey, NSDictionary, NSInteger, NSNotFound,
    NSNotification, NSObject, NSObjectProtocol, NSPoint, NSRange, NSRangePointer, NSRect, NSSize,
    NSString, NSUInteger, NSUserDefaults,
};

use objc2_quartz_core::{CALayer, CAMetalLayer};

use crate::access::Access;
use crate::accessory::{TitleAccessory, TitleRoom};
use crate::drag_out;
use crate::drops;
use crate::fill::FillsView;
use crate::frame::Pacer;
use crate::keys;
use crate::layer::LayerView;
use crate::quick::{self, Quick};
use crate::quick_look::Preview;
use crate::screens;
use crate::shared::{Pending, Shared};
use crate::sweep::SweepsView;
use crate::text_input::{self, Handled, Step, TextInput};
use crate::trail::TrailView;

/// A window that the app opened.
pub(crate) struct Window {
    ns_window: Retained<NSWindow>,
    view: Retained<ContentView>,
    /// The view of the indeterminate progresses' sweeps, over the
    /// content's; of the text that blinks, over it; and of the cursor's
    /// cells, over everything.
    sweeps: Retained<SweepsView>,
    /// The view of the progresses' fills, under the sweeps'.
    fills: Retained<FillsView>,
    blinking_text: Retained<LayerView>,
    cursor: Retained<LayerView>,
    /// The view of the cursor's trail, right under the cursor's, once the
    /// cursor left one.
    trail: OnceCell<Retained<TrailView>>,
    pacer: Pacer,
    /// Whether the window is hidden or covered, as its delegate tells, and
    /// whether it asked for a frame meanwhile.
    occluded: Rc<Cell<bool>>,
    frame_held: Cell<bool>,
    /// Whether it opened at the frame that a window kept.
    restored: bool,
    // The window holds its delegate weakly.
    delegate: Retained<WindowDelegate>,
    /// What a quick window keeps of its showing; `None` for another.
    quick: Option<Rc<Quick>>,
    /// What its events go to, and its number.
    shared: Weak<Shared>,
    id: WindowId,
    /// The text at its titlebar's right, while it shows one.
    accessory: RefCell<Option<TitleAccessory>>,
    /// The room at its titlebar's left for the content's small buttons,
    /// while its titlebar is the system's of its title, and the room's
    /// width that the app gave, in points.
    title_room: RefCell<Option<TitleRoom>>,
    title_buttons: Cell<f64>,
}

impl Window {
    /// A window of the content size and the title of `attributes`, centred,
    /// and not yet shown.
    pub(crate) fn new(
        mtm: MainThreadMarker,
        shared: Weak<Shared>,
        id: WindowId,
        attributes: &WindowAttributes,
        keyboard: Rc<crate::text_input::Keyboard>,
    ) -> Self {
        let below = NSRect::new(
            NSPoint::ZERO,
            NSSize::new(attributes.size.width, attributes.size.height),
        );
        // The content runs under the titlebar, so that the terminal's
        // background is the bar's too: it is the bar's height taller, for
        // the size asked to be the one below the bar.
        let content = NSRect::new(NSPoint::ZERO, under_bar(below.size, mtm));
        let style = TITLED | NSWindowStyleMask::FullSizeContentView;
        // SAFETY: a new window, of a valid style, which `setReleasedWhenClosed`
        // below keeps from being released twice.
        let ns_window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                content,
                style,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        // SAFETY: `Retained` owns the window, which closing must then not
        // release.
        unsafe { ns_window.setReleasedWhenClosed(false) };
        // The bar shows what the view draws under it, without the system's
        // material nor its line; the system's tabs are not the app's.
        ns_window.setTitlebarAppearsTransparent(true);
        ns_window.setTitlebarSeparatorStyle(NSTitlebarSeparatorStyle::None);
        let mut window = Self::with(
            ns_window,
            content,
            (shared, id, &attributes.title),
            keyboard,
            None,
        );
        // The frame asked for, or that a window kept, on a screen that is
        // still there, rather than the size asked for.
        if let Some(frame) = attributes.frame {
            window.open_at(frame);
            window.restored = true;
        } else {
            window.restored = attributes.restore && restore_frame(&window.ns_window);
            if !window.restored && attributes.restore_size {
                restore_size(&window.ns_window);
            }
        }
        window
    }

    /// A quick window of `title`, hidden.
    pub(crate) fn new_quick(
        mtm: MainThreadMarker,
        shared: Weak<Shared>,
        id: WindowId,
        title: &str,
        keyboard: Rc<crate::text_input::Keyboard>,
    ) -> Self {
        let (panel, content) = quick::panel(mtm);
        let window = Self::with(
            panel,
            content,
            (shared, id, title),
            keyboard,
            Some(Rc::default()),
        );
        // It shows nothing until it slides in.
        window.occluded.set(true);
        window
    }

    /// The window of `ns_window`, of the content `content`, as the app's
    /// window `id`, of `title`: its view, its layers, its pacer and its
    /// delegate.
    fn with(
        ns_window: Retained<NSWindow>,
        content: NSRect,
        (shared, id, title): (Weak<Shared>, WindowId, &str),
        keyboard: Rc<crate::text_input::Keyboard>,
        quick: Option<Rc<Quick>>,
    ) -> Self {
        let mtm = ns_window.mtm();
        ns_window.setTitle(&NSString::from_str(title));
        ns_window.setTabbingMode(NSWindowTabbingMode::Disallowed);
        let view = ContentView::new(mtm, content, shared.clone(), id, keyboard);
        ns_window.setContentView(Some(&view));
        let fills = FillsView::new(mtm, &view);
        let sweeps = SweepsView::new(mtm, &view);
        let blinking_text = LayerView::new(mtm, &view);
        let cursor = LayerView::new(mtm, &view);
        // The keys go to the view.
        ns_window.makeFirstResponder(Some(&view));
        let pacer = Pacer::new(mtm, &view, shared.clone(), id);
        let occluded = Rc::new(Cell::new(false));
        let delegate = WindowDelegate::new(
            mtm,
            shared.clone(),
            id,
            (ns_window.backingScaleFactor(), Rc::clone(&occluded)),
        );
        ns_window.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        let window = Self {
            ns_window,
            view,
            sweeps,
            fills,
            blinking_text,
            cursor,
            trail: OnceCell::new(),
            pacer,
            occluded,
            frame_held: Cell::new(false),
            restored: false,
            delegate,
            quick,
            shared,
            id,
            accessory: RefCell::new(None),
            title_room: RefCell::new(None),
            title_buttons: Cell::new(0.0),
        };
        // The system's title, centred from the start.
        window.settle_title_room();
        window
    }

    /// The window's content view, by its address, for a renderer: it lives
    /// as long as the window.
    pub(crate) fn view_address(&self) -> NonNull<c_void> {
        NonNull::from(&*self.view).cast()
    }

    /// The view of `layer`.
    fn layer(&self, layer: Layer) -> &LayerView {
        match layer {
            Layer::BlinkingText => &self.blinking_text,
            Layer::Cursor => &self.cursor,
        }
    }

    /// The view of `layer`, by its address, for a renderer: it lives as long
    /// as the window.
    pub(crate) fn layer_address(&self, layer: Layer) -> NonNull<c_void> {
        self.layer(layer).address()
    }

    /// Places the view of `layer`, blinking as `place` says, or hides it.
    pub(crate) fn place_layer(&self, layer: Layer, place: Option<&LayerPlace>) {
        self.layer(layer)
            .place(place, self.view.bounds().size.height);
    }

    /// Shows `trail`, under the cursor's layer, in place of the one that it
    /// showed; `None` takes that away. The first makes the view that shows
    /// it: a window whose cursor leaves none has none.
    pub(crate) fn show_trail(&self, trail: Option<&Trail>) {
        if trail.is_some() || self.trail.get().is_some() {
            self.trail
                .get_or_init(|| TrailView::new(self.ns_window.mtm(), &self.view, &self.cursor))
                .show(trail);
        }
    }

    /// Shows `sweeps`, in place of those that it showed.
    pub(crate) fn set_sweeps(&self, sweeps: &[Sweep]) {
        self.sweeps.set(sweeps);
    }

    /// Shows `fills`, in place of those that it showed, a value that
    /// changed sliding.
    pub(crate) fn set_fills(&self, fills: &[Fill]) {
        self.fills.set(fills);
    }

    /// The shortest time between two refreshes of the display that the
    /// window is on, or of the main one: its highest rate's.
    pub(crate) fn refresh_interval(&self) -> std::time::Duration {
        let rate = self
            .ns_window
            .screen()
            .or_else(|| NSScreen::mainScreen(self.ns_window.mtm()))
            .map_or(60, |screen| screen.maximumFramesPerSecond());
        std::time::Duration::from_secs(1) / u32::try_from(rate.max(1)).unwrap_or(60)
    }

    /// How far past white its screen can show colors, at its most: the
    /// screen's potential headroom of extended dynamic range, 1 of none.
    pub(crate) fn screen_headroom(&self) -> f32 {
        self.ns_window
            .screen()
            .or_else(|| NSScreen::mainScreen(self.ns_window.mtm()))
            .map_or(1.0, |screen| {
                screen.maximumPotentialExtendedDynamicRangeColorComponentValue() as f32
            })
    }

    /// Places the window down and to the right of a window of the frame
    /// `after`, as the system cascades windows, within the screen; or in the
    /// screen's centre.
    pub(crate) fn place(&self, after: Option<NSRect>) {
        match after {
            Some(frame) => {
                let top_left = NSPoint::new(frame.origin.x, frame.origin.y + frame.size.height);
                // The first call puts the window at the point, and gives the
                // next one's.
                let next = self.ns_window.cascadeTopLeftFromPoint(top_left);
                self.ns_window.cascadeTopLeftFromPoint(next);
            }
            None => self.ns_window.center(),
        }
    }

    /// Whether the window keeps its frame as the user moves or resizes it
    /// from now: the backend turns it on once it placed the window, so
    /// that its own placing keeps nothing.
    pub(crate) fn set_remember(&self, remember: bool) {
        // A quick window's frame is its place's, not a window's to restore.
        self.delegate
            .ivars()
            .remember
            .set(remember && self.quick.is_none());
    }

    /// The window's content view.
    /// Where the pointer is now, from the top left corner of the content,
    /// in points, over it or out of it.
    pub(crate) fn pointer(&self) -> Point {
        let at = self.ns_window.mouseLocationOutsideOfEventStream();
        let local = self.view.convertPoint_fromView(at, None);
        Point {
            x: local.x,
            // The view's own coordinates go up from its bottom edge.
            y: self.view.bounds().size.height - local.y,
        }
    }

    /// The frame of the content, under the titlebar too, in AppKit's
    /// coordinates of the screens.
    pub(crate) fn content_on_screen(&self) -> NSRect {
        let content = self.view.convertRect_toView(self.view.bounds(), None);
        self.ns_window.convertRectToScreen(content)
    }

    /// Keeps the window above the other applications' windows, or puts it
    /// back among them; in full screen, from when it leaves it.
    /// Keeps its content at least `size`, in points below its titlebar, as
    /// the user resizes it.
    pub(crate) fn set_min_size(&self, size: Size) {
        let below = NSSize::new(size.width, size.height);
        self.ns_window
            .setContentMinSize(under_bar(below, self.ns_window.mtm()));
    }

    pub(crate) fn set_floating(&self, floating: bool) {
        self.delegate.ivars().floating.set(floating);
        let full_screen = self
            .ns_window
            .styleMask()
            .contains(NSWindowStyleMask::FullScreen);
        if !full_screen {
            self.ns_window.setLevel(if floating {
                NSFloatingWindowLevel
            } else {
                NSNormalWindowLevel
            });
        }
    }

    /// The frame of the content as [`Window::content_on_screen`] gives it,
    /// but, in full screen, the one that it had before.
    pub(crate) fn windowed_frame(&self) -> NSRect {
        let full_screen = self
            .ns_window
            .styleMask()
            .contains(NSWindowStyleMask::FullScreen);
        match self.delegate.ivars().windowed.get() {
            Some(windowed) if full_screen => windowed,
            _ => self.content_on_screen(),
        }
    }

    /// Gives the window the frame whose content is `frame` on the screens,
    /// moved onto the nearest screen, within its area for windows, if it
    /// lies on none.
    fn open_at(&self, frame: ScreenRect) {
        let mtm = self.ns_window.mtm();
        let top = screens::top(mtm);
        let all = NSScreen::screens(mtm);
        let areas: Vec<ScreenRect> = (0..all.count())
            .map(|index| screens::on_screens(all.objectAtIndex(index).visibleFrame(), top))
            .collect();
        let content = screens::in_appkit(frame.onto(&areas), top);
        // The frame around the content, as far from it as the window's is
        // from its content now.
        let now = self.ns_window.frame();
        let shown = self.content_on_screen();
        let frame = NSRect::new(
            NSPoint::new(
                content.origin.x - (shown.origin.x - now.origin.x),
                content.origin.y - (shown.origin.y - now.origin.y),
            ),
            NSSize::new(
                content.size.width + (now.size.width - shown.size.width),
                content.size.height + (now.size.height - shown.size.height),
            ),
        );
        self.ns_window.setFrame_display(frame, false);
    }

    /// Moves the window so that its content's top left corner is at
    /// `origin` on the screens, its titlebar kept on the screen of the
    /// pointer, as AppKit keeps it on one; a window in full screen stays.
    pub(crate) fn set_content_origin(&self, origin: ScreenPoint) {
        if self
            .ns_window
            .styleMask()
            .contains(NSWindowStyleMask::FullScreen)
        {
            return;
        }
        let mtm = self.ns_window.mtm();
        let frame = self.ns_window.frame();
        let content = self.content_on_screen();
        // How far the content's top left corner is from the frame's.
        let left = content.origin.x - frame.origin.x;
        let below = frame.origin.y + frame.size.height - content.origin.y - content.size.height;
        let top_left = screens::point_in_appkit(origin, screens::top(mtm));
        let moved = NSRect::new(
            NSPoint::new(top_left.x - left, top_left.y + below - frame.size.height),
            frame.size,
        );
        let pointer = NSEvent::mouseLocation();
        let screens = NSScreen::screens(mtm);
        let screen = (0..screens.count())
            .map(|index| screens.objectAtIndex(index))
            .find(|screen| {
                let area = screen.frame();
                pointer.x >= area.origin.x
                    && pointer.x < area.origin.x + area.size.width
                    && pointer.y >= area.origin.y
                    && pointer.y < area.origin.y + area.size.height
            })
            .or_else(|| self.ns_window.screen());
        let moved = self
            .ns_window
            .constrainFrameRect_toScreen(moved, screen.as_deref());
        self.ns_window.setFrame_display(moved, true);
    }

    /// Makes the window `width` points wider and `height` points taller,
    /// or narrower and shorter of negative ones, its top left corner
    /// staying, within the visible part of its screen, moved up or left as
    /// far as that takes; a window in full screen stays.
    pub(crate) fn resize_by(&self, width: f64, height: f64) {
        if self
            .ns_window
            .styleMask()
            .contains(NSWindowStyleMask::FullScreen)
        {
            return;
        }
        let frame = self.ns_window.frame();
        let mut size = NSSize::new(
            (frame.size.width + width).max(1.0),
            (frame.size.height + height).max(1.0),
        );
        // AppKit's frames go up from the screen's bottom: the top stays.
        let top = frame.origin.y + frame.size.height;
        let mut origin = NSPoint::new(frame.origin.x, top - size.height);
        if let Some(screen) = self
            .ns_window
            .screen()
            .or_else(|| NSScreen::mainScreen(self.ns_window.mtm()))
        {
            let visible = screen.visibleFrame();
            size.width = size.width.min(visible.size.width);
            size.height = size.height.min(visible.size.height);
            origin.y = top - size.height;
            let right = visible.origin.x + visible.size.width;
            origin.x = origin.x.min(right - size.width).max(visible.origin.x);
            origin.y = origin.y.max(visible.origin.y);
        }
        self.ns_window
            .setFrame_display(NSRect::new(origin, size), true);
    }

    pub(crate) fn view(&self) -> Retained<NSView> {
        Retained::into_super(self.view.clone())
    }

    pub(crate) fn ns_window(&self) -> &NSWindow {
        &self.ns_window
    }

    /// Brings the window in front of the others, with the focus; one that
    /// [`Window::set_hidden`] hid shows again, in the Window menu too.
    pub(crate) fn show(&self) {
        self.ns_window.setExcludedFromWindowsMenu(false);
        self.ns_window.makeKeyAndOrderFront(None);
    }

    /// Hides the window, off the screen, the Window menu and the windows'
    /// cycle, as the windows of a session that is not active hide, or shows
    /// it again where it was, in front of the app's others, without the
    /// keyboard. Hidden, it draws nothing from then, before the system tells
    /// that it does not show; shown, it draws at once. Whether it leaves
    /// full screen first, which it hides once it has left, as
    /// [`Pending::LeftFullScreen`] tells.
    pub(crate) fn set_hidden(&self, hidden: bool) -> bool {
        self.ns_window.setExcludedFromWindowsMenu(hidden);
        let ivars = self.delegate.ivars();
        // In full screen it leaves it first, and hides once it has, as the
        // system shows another window of the app in full screen too while
        // the one with the keyboard is; it goes back into it as it shows.
        let full_screen = self
            .ns_window
            .styleMask()
            .contains(NSWindowStyleMask::FullScreen);
        if hidden && full_screen {
            if !ivars.hides_out_of_full_screen.replace(true) {
                ivars.back_into_full_screen.set(true);
                self.ns_window.toggleFullScreen(None);
            }
            return true;
        }
        if hidden {
            self.ns_window.orderOut(None);
        } else {
            self.ns_window.orderFront(None);
            if ivars.back_into_full_screen.replace(false) {
                self.ns_window.toggleFullScreen(None);
            }
        }
        if self.occluded.replace(hidden) != hidden
            && let Some(shared) = self.shared.upgrade()
        {
            shared.enqueue(Pending::Window(self.id, WindowEvent::Occluded(hidden)));
        }
        false
    }

    /// Hides it at once, of no exit from full screen that never ended: out
    /// of the screen, drawing nothing; out of full screen as it shows
    /// again, rather than back into it, which it may never have left.
    pub(crate) fn force_hidden(&self) {
        let ivars = self.delegate.ivars();
        ivars.hides_out_of_full_screen.set(false);
        ivars.back_into_full_screen.set(false);
        self.ns_window.orderOut(None);
        if !self.occluded.replace(true)
            && let Some(shared) = self.shared.upgrade()
        {
            shared.enqueue(Pending::Window(self.id, WindowEvent::Occluded(true)));
        }
    }

    /// Asks for a frame. Returns whether it is due at once, rather than at
    /// the display's next refresh.
    pub(crate) fn request_frame(&self) -> bool {
        // A window that does not show gets its frame as it shows again.
        if self.occluded.get() {
            self.frame_held.set(true);
            return false;
        }
        self.pacer.request()
    }

    /// Asks for a frame at `at`, of a pace of the app's own. Returns whether
    /// it is due at once, as [`Window::request_frame`] tells.
    pub(crate) fn request_frame_at(&self, at: std::time::Instant) -> bool {
        // A window that does not show gets its frame as it shows again.
        if self.occluded.get() {
            self.frame_held.set(true);
            return false;
        }
        self.pacer.request_at(at)
    }

    /// The window shows again: the frame that it asked for meanwhile, if
    /// one; whether it comes at once, as [`Window::request_frame`] tells.
    pub(crate) fn request_held_frame(&self) -> bool {
        self.frame_held.replace(false) && self.request_frame()
    }

    /// Whether it opened at the frame that a window kept, rather than
    /// where the backend places it.
    pub(crate) fn is_restored(&self) -> bool {
        self.restored
    }

    /// Tells the pacer that the frame came.
    pub(crate) fn frame_delivered(&self) {
        self.pacer.delivered();
    }

    /// Whether it is a quick window.
    pub(crate) fn is_quick(&self) -> bool {
        self.quick.is_some()
    }

    /// Whether it is a quick window that does not show.
    pub(crate) fn is_hidden_quick(&self) -> bool {
        self.quick.as_ref().is_some_and(|quick| !quick.shows())
    }

    /// Slides a quick window in, as `place` says, with the focus, or out;
    /// another window takes nothing.
    pub(crate) fn show_quick(&self, place: Option<&QuickPlace>) {
        let Some(quick) = &self.quick else {
            return;
        };
        match place {
            Some(place) => {
                // Shown, it draws at once, before the system tells that it
                // is no longer hidden.
                if quick.show(&self.ns_window, place)
                    && self.occluded.replace(false)
                    && let Some(shared) = self.shared.upgrade()
                {
                    shared.enqueue(Pending::Window(self.id, WindowEvent::Occluded(false)));
                }
            }
            None => {
                quick.hide(&self.ns_window);
            }
        }
    }

    pub(crate) fn close(&self) {
        if let Some(quick) = &self.quick {
            quick.give_focus_back(&self.ns_window);
        }
        self.pacer.stop();
        // What the window does as it closes, such as losing the focus, has
        // no window left to tell it to.
        self.ns_window.setDelegate(None);
        if let Some(sheet) = self.ns_window.attachedSheet() {
            self.ns_window.endSheet(&sheet);
        }
        self.ns_window.close();
    }

    pub(crate) fn set_title(&self, title: &str) {
        self.ns_window.setTitle(&NSString::from_str(title));
    }

    pub(crate) fn size(&self) -> WindowSize {
        size_of(&self.ns_window)
    }

    /// The scale of the window's backing store, as its size has it, of
    /// none of the layout's rectangles nor the buttons' frames that its
    /// size reads.
    pub(crate) fn scale(&self) -> f64 {
        self.ns_window.backingScaleFactor()
    }

    pub(crate) fn is_focused(&self) -> bool {
        self.ns_window.isKeyWindow()
    }

    /// Where the typed text goes, for the input method's candidates.
    pub(crate) fn set_text_area(&self, origin: Point, size: Size) {
        let area = (origin, size);
        let before = std::mem::replace(&mut self.view.ivars().input.borrow_mut().area, area);
        // The input method asks again where its candidates go.
        if before != area {
            self.view.invalidate_text_area();
        }
    }

    /// Ends the input method's composition, whose text the app keeps:
    /// the view forgets it, and the text typed before it, as the caret
    /// moved, before the input method is told to discard it, so that what
    /// the input method calls back as it does finds nothing to type.
    pub(crate) fn end_composition(&self) {
        let composed = {
            let mut input = self.view.ivars().input.borrow_mut();
            input.typed.clear();
            input.marked.take().is_some()
        };
        if composed && let Some(context) = self.view.inputContext() {
            context.discardMarkedText();
        }
    }

    /// Whether the pointer's moves without a button come to the view.
    pub(crate) fn track_mouse_moves(&self, track: bool) {
        self.ns_window.setAcceptsMouseMovedEvents(track);
    }

    /// What the app answers of what is dragged over the content.
    pub(crate) fn answer_drag(&self, answer: DragAnswer) {
        if let Some(drag) = self.view.ivars().drag.borrow_mut().as_mut() {
            drag.answer = Some(answer);
        }
    }

    /// The data of the MIME type `kind` of what was dragged over the
    /// content, of `most` bytes at most.
    pub(crate) fn dragged_data(&self, kind: &str, most: usize) -> Option<Vec<u8>> {
        // Let go before the read, which asks the drag's source for it.
        let drag = self.view.ivars().drag.borrow();
        let pasteboard = drag.as_ref()?.pasteboard.clone();
        drop(drag);
        drops::data(&pasteboard, kind, most)
    }

    /// Starts to drag `drag` out of the content, whether it does.
    pub(crate) fn start_drag_out(&self, drag: &DragOut) -> bool {
        self.view.start_drag_out(drag)
    }

    /// Shows `picture` of what is dragged out of the content, or nothing.
    pub(crate) fn show_drag_out(&self, picture: Option<&Pixels>) {
        self.view.show_drag_out(picture);
    }

    /// Gives up what is dragged out of the content.
    pub(crate) fn cancel_drag_out(&self) {
        self.view.cancel_drag_out();
    }

    /// Gives the pointer over the content `shape`, through the view's
    /// cursor rectangle, which AppKit asks for again.
    pub(crate) fn set_pointer_shape(&self, shape: PointerShape) {
        if self.view.ivars().pointer.replace(shape) != shape {
            self.ns_window.invalidateCursorRectsForView(&self.view);
        }
    }

    /// Gives the window the titlebar `titlebar`: of the window's title, of
    /// none, which the content draws, or an empty compact toolbar's, of no
    /// title, on which the window's buttons stand centred; the content's
    /// size comes anew, of the titlebar's height and of the buttons' room,
    /// as the toolbar comes or goes. A quick window has no titlebar.
    pub(crate) fn set_titlebar(&self, titlebar: Titlebar) {
        if self.quick.is_some() {
            return;
        }
        let before = self.view.ivars().titlebar.replace(titlebar);
        if before == titlebar {
            return;
        }
        match titlebar {
            Titlebar::Tabs => {
                let toolbar = NSToolbar::initWithIdentifier(
                    NSToolbar::alloc(self.ns_window.mtm()),
                    &NSString::from_str("titlebar"),
                );
                self.ns_window.setToolbar(Some(&toolbar));
                self.ns_window
                    .setToolbarStyle(NSWindowToolbarStyle::UnifiedCompact);
                self.ns_window
                    .setTitleVisibility(NSWindowTitleVisibility::Hidden);
            }
            Titlebar::Titled | Titlebar::Untitled => {
                self.ns_window.setToolbar(None);
                self.ns_window
                    .setToolbarStyle(NSWindowToolbarStyle::Automatic);
                self.ns_window
                    .setTitleVisibility(if titlebar == Titlebar::Titled {
                        NSWindowTitleVisibility::Visible
                    } else {
                        NSWindowTitleVisibility::Hidden
                    });
            }
        }
        self.settle_title_room();
        self.ns_window.invalidateCursorRectsForView(&self.view);
        // The system's titlebar of its title and of none are alike, of no
        // new size.
        if (before == Titlebar::Tabs) != (titlebar == Titlebar::Tabs) {
            self.view
                .post(WindowEvent::Resized(size_of(&self.ns_window)));
        }
    }

    /// Keeps `width` points of the titlebar right after the window's
    /// buttons for the content's small buttons, which the system's title
    /// leaves.
    pub(crate) fn set_title_buttons_room(&self, width: f64) {
        let width = if width.is_finite() {
            width.max(0.0)
        } else {
            0.0
        };
        if self.title_buttons.replace(width) != width {
            self.settle_title_room();
        }
    }

    /// The room at the titlebar's left, of the system's titlebar of its
    /// title alone: as wide as the content's small buttons and the margin
    /// after the window's buttons, which the buttons start after, or of no
    /// width without them, the title centred either way; none of the other
    /// titlebars, nor of a quick window's, which has none.
    fn settle_title_room(&self) {
        let titled = self.quick.is_none() && self.view.ivars().titlebar.get() == Titlebar::Titled;
        let mut room = self.title_room.borrow_mut();
        if !titled {
            if let Some(shown) = room.take() {
                shown.remove();
            }
            return;
        }
        let buttons = self.title_buttons.get();
        let width = if buttons > 0.0 {
            buttons + buttons_margin(&self.ns_window)
        } else {
            0.0
        };
        match room.as_ref() {
            Some(shown) => shown.set_width(width),
            None => *room = Some(TitleRoom::add(&self.ns_window, width, self.ns_window.mtm())),
        }
    }

    /// Shows `text` at the titlebar's right, or nothing with `None`; a
    /// quick window has no titlebar.
    pub(crate) fn set_title_accessory(&self, text: Option<&str>) {
        if self.quick.is_some() {
            return;
        }
        let mut accessory = self.accessory.borrow_mut();
        match (text, accessory.as_ref()) {
            (Some(text), Some(shown)) => shown.set_text(text),
            (Some(text), None) => {
                *accessory = Some(TitleAccessory::add(
                    &self.ns_window,
                    text,
                    self.ns_window.mtm(),
                ));
            }
            (None, Some(shown)) => {
                shown.remove();
                *accessory = None;
            }
            (None, None) => {}
        }
    }

    /// Gives the parts of the content where the pointer's moves come, and
    /// its leaving them.
    pub(crate) fn set_move_areas(&self, areas: &[ContentRect]) {
        if self.view.ivars().move_areas.borrow().0 == areas {
            return;
        }
        self.view.ivars().move_areas.borrow_mut().0 = areas.to_vec();
        self.view.track_moves();
    }

    /// The parts of the titlebar that are the content's, in place of those
    /// before, whose pointer is the content's areas' too.
    pub(crate) fn set_titlebar_areas(&self, areas: &[ContentRect]) {
        if *self.view.ivars().titlebar_areas.borrow() != areas {
            *self.view.ivars().titlebar_areas.borrow_mut() = areas.to_vec();
            self.ns_window.invalidateCursorRectsForView(&self.view);
        }
    }

    /// Whether an accessibility client asked for the window's tree.
    pub(crate) fn accessibility_asked(&self) -> bool {
        self.view.access(Access::asked).unwrap_or(false)
    }

    /// Gives the window's accessibility tree `update`, once a client asked.
    pub(crate) fn update_accessibility(&self, update: accesskit::TreeUpdate) {
        self.view.access(|access| access.update(update));
    }

    /// Holds the pointer over the view at `shape`, at once, whatever its
    /// areas; `None` gives them the pointer back.
    pub(crate) fn hold_pointer(&self, shape: Option<PointerShape>) {
        if self.view.ivars().held.replace(shape) == shape {
            return;
        }
        // Held, its shape at once; let go, the shape of what lies under the
        // pointer at once, or the arrow out of the view, rather than the
        // held one until the pointer next moves, as AppKit sets a cursor
        // as the pointer enters its rectangle alone.
        ns_cursor(shape.unwrap_or_else(|| self.view.shape_at_pointer())).set();
        self.ns_window.invalidateCursorRectsForView(&self.view);
    }

    /// Gives the areas of `areas` their own pointers, over the rest's.
    pub(crate) fn set_pointer_areas(&self, areas: &[PointerArea]) {
        if *self.view.ivars().areas.borrow() != areas {
            *self.view.ivars().areas.borrow_mut() = areas.to_vec();
            self.ns_window.invalidateCursorRectsForView(&self.view);
        }
    }

    /// Makes the window translucent over `backdrop`, its background, which
    /// fills its whole shape, the titlebar and the rounded corners too,
    /// under the content that the renderer draws clear, of an opacity of
    /// [`LEAST_OPACITY`] at least; or, with `None`,
    /// keeps it opaque. The window, its view and the view's layer turn
    /// non-opaque together, as the window server composes the window with
    /// what is behind it only then.
    pub(crate) fn set_translucent(&self, backdrop: Option<Backdrop>) {
        let opaque = backdrop.is_none();
        self.view.ivars().opaque.set(opaque);
        if let Some(layer) = self.view.layer() {
            layer.setOpaque(opaque);
        }
        self.ns_window.setOpaque(opaque);
        let background = match backdrop {
            Some(Backdrop {
                color: [red, green, blue, alpha],
                ..
            }) => NSColor::colorWithSRGBRed_green_blue_alpha(
                red,
                green,
                blue,
                alpha.max(LEAST_OPACITY),
            ),
            None => NSColor::windowBackgroundColor(),
        };
        self.ns_window.setBackgroundColor(Some(&background));
        let radius = backdrop.map_or(0, |backdrop| backdrop.blur.round() as isize);
        // SAFETY: the window server's calls take its connection, a window's
        // number and a radius; a window of the process, open, is its own.
        // Each argument goes as a word, which the call reads whole or in its
        // lower half, whichever its width.
        unsafe {
            CGSSetWindowBackgroundBlurRadius(
                CGSMainConnectionID() as isize,
                self.ns_window.windowNumber(),
                radius,
            );
        }
        // The shadow follows the window's new outline.
        self.ns_window.invalidateShadow();
    }
}

/// The least opacity of a translucent window's background, which shows
/// nothing: a clear one, which macOS takes apart, leaves the blur behind
/// the window its own shape at the corners, of a smaller radius than the
/// window's, so that what is behind shows bare between the two.
const LEAST_OPACITY: f64 = 0.001;

// The window server's calls of the blur behind a window, private ones of
// Core Graphics, which the terminals of macOS that blur make too: there is
// no public one.
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    /// The process's connection to the window server.
    fn CGSMainConnectionID() -> i32;
    /// Blurs what is behind the non-opaque parts of `window`, by a radius
    /// of `radius` points; 0 for none.
    fn CGSSetWindowBackgroundBlurRadius(connection: isize, window: isize, radius: isize) -> i32;
}

/// Where a trackpad's gesture, or its momentum, is in `phase`; `None` for
/// a wheel's step, which has no phase.
fn scroll_phase(phase: NSEventPhase) -> Option<ScrollPhase> {
    let has = |flag: NSEventPhase| phase.0 & flag.0 != 0;
    if has(NSEventPhase::Began) || has(NSEventPhase::MayBegin) {
        Some(ScrollPhase::Started)
    } else if has(NSEventPhase::Changed) || has(NSEventPhase::Stationary) {
        Some(ScrollPhase::Moved)
    } else if has(NSEventPhase::Ended) || has(NSEventPhase::Cancelled) {
        Some(ScrollPhase::Ended)
    } else {
        None
    }
}

/// The style of a window's frame: a titlebar and its buttons, and edges
/// that resize it.
const TITLED: NSWindowStyleMask = NSWindowStyleMask::Titled
    .union(NSWindowStyleMask::Closable)
    .union(NSWindowStyleMask::Miniaturizable)
    .union(NSWindowStyleMask::Resizable);

/// The size of a window's content that runs under its titlebar, of the
/// size `below` it: the bar's height taller.
pub(crate) fn under_bar(below: NSSize, mtm: MainThreadMarker) -> NSSize {
    let rect = NSRect::new(NSPoint::ZERO, below);
    let bar = NSWindow::frameRectForContentRect_styleMask(rect, TITLED, mtm)
        .size
        .height
        - below.height;
    NSSize::new(below.width, below.height + bar.max(0.0))
}

/// The size of a window's content, in points and in the pixels of its
/// backing store.
fn size_of(window: &NSWindow) -> WindowSize {
    let scale = window.backingScaleFactor();
    let Some(view) = window.contentView() else {
        let frame = window.contentRectForFrameRect(window.frame());
        return WindowSize::new(points(frame.size), scale);
    };
    let bounds = view.bounds();
    let backing = view.convertRectToBacking(bounds);
    // The content runs under the titlebar, over the layout's rectangle.
    let bar = (bounds.size.height - window.contentLayoutRect().size.height).max(0.0);
    WindowSize {
        points: points(bounds.size),
        pixels: PixelSize {
            // A cast from a float saturates, and takes NaN to 0.
            width: backing.size.width.round() as u32,
            height: backing.size.height.round() as u32,
        },
        scale,
        bar,
        buttons: buttons_of(window, &view),
    }
}

/// The margin before `window`'s buttons, in points, which the room that
/// they take leaves after them too.
fn buttons_margin(window: &NSWindow) -> f64 {
    window
        .standardWindowButton(NSWindowButton::CloseButton)
        .map_or(0.0, |close| close.frame().origin.x.max(0.0))
}

/// The room at the titlebar's left that `window`'s buttons take in its
/// `view`, with a margin after them as wide as the one before them: none in
/// full screen, whose titlebar slides over the content, nor without them.
fn buttons_of(window: &NSWindow, view: &NSView) -> f64 {
    if window.styleMask().contains(NSWindowStyleMask::FullScreen) {
        return 0.0;
    }
    let (Some(close), Some(zoom)) = (
        window.standardWindowButton(NSWindowButton::CloseButton),
        window.standardWindowButton(NSWindowButton::ZoomButton),
    ) else {
        return 0.0;
    };
    let close = close.convertRect_toView(close.bounds(), Some(view));
    let zoom = zoom.convertRect_toView(zoom.bounds(), Some(view));
    (zoom.origin.x + zoom.size.width + close.origin.x).max(0.0)
}

fn points(size: NSSize) -> Size {
    Size {
        width: size.width,
        height: size.height,
    }
}

pub(crate) struct ContentViewIvars {
    shared: Weak<Shared>,
    id: WindowId,
    /// The view's side of the input method.
    input: RefCell<TextInput>,
    /// What the app said of the keyboard for every window.
    keyboard: Rc<crate::text_input::Keyboard>,
    /// Whether the view is opaque, as the window is unless the app made it
    /// translucent.
    opaque: Cell<bool>,
    /// How the pointer looks over the view, and over the areas that have
    /// their own.
    pointer: Cell<PointerShape>,
    areas: RefCell<Vec<PointerArea>>,
    /// The shape that the app holds the pointer at over the whole view, as
    /// a drag under way, while it holds it.
    held: Cell<Option<PointerShape>>,
    /// Whether the buttons held went down over the titlebar, whose drags
    /// and releases are the window's, not the content's.
    over_bar: Cell<bool>,
    /// What the titlebar holds, and the parts of it that are the
    /// content's, in points from the view's top left corner.
    titlebar: Cell<Titlebar>,
    titlebar_areas: RefCell<Vec<ContentRect>>,
    /// The parts of the content where the pointer's moves come, in points
    /// from the view's top left corner, and their tracking areas, made
    /// anew as the view's size changes, as its own coordinates go up from
    /// its bottom edge.
    move_areas: RefCell<(Vec<ContentRect>, Vec<Retained<NSTrackingArea>>)>,
    /// The view's accessibility, of the window's tree, once the view is.
    access: RefCell<Option<Access>>,
    /// What was dragged over the view last.
    drag: RefCell<Option<Drag>>,
    /// The last event of the left button's press, or of its drag, over the
    /// content, while it is down: what a drag out of the view starts from.
    held_down: RefCell<Option<Retained<NSEvent>>>,
    /// What is dragged out of the view, until it ends.
    out: RefCell<Option<Out>>,
    /// Where the left button went down over the content, which a force
    /// click stays at, and whether that press was told as one already.
    pressed_at: Cell<Point>,
    forced: Cell<bool>,
}

/// What is dragged out of a view.
struct Out {
    /// Its session, once it started.
    session: Option<Retained<NSDraggingSession>>,
    /// What the source lets what it is dropped on do; none once the app
    /// gave it up.
    operations: NSDragOperation,
    /// What provides its data.
    _provider: Option<Retained<drag_out::Provider>>,
}

/// What is dragged over a view, or was, as its drop's data is read after.
struct Drag {
    pasteboard: Retained<NSPasteboard>,
    /// Whether it holds files, and the MIME types of what else it holds.
    files: bool,
    types: Vec<String>,
    /// Whether it is over the view still.
    over: bool,
    /// What the app answered of it last.
    answer: Option<DragAnswer>,
}

define_class!(
    // SAFETY: `NSView` has no requirement of its subclasses that this one
    // breaks, and the view does not implement `Drop`.
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = ContentViewIvars]
    pub(crate) struct ContentView;

    impl ContentView {
        // SAFETY: AppKit's signature.
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            true
        }

        // SAFETY: AppKit's signature. AppKit shows the cursor of the
        // rectangle that the pointer is in, in the key window.
        #[unsafe(method(resetCursorRects))]
        fn reset_cursor_rects(&self) {
            // A shape that the app holds, over the whole view.
            if let Some(held) = self.ivars().held.get() {
                self.addCursorRect_cursor(self.bounds(), &ns_cursor(held));
                return;
            }
            for (rect, shape) in self.cursor_rects() {
                self.addCursorRect_cursor(rect, &ns_cursor(shape));
            }
        }

        // SAFETY: AppKit's signature. The keys that the menus' shortcuts
        // take never come here; recorded, the key goes as it is, never
        // through the input method.
        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            if self.records_keys() {
                self.post_key(event);
                return;
            }
            self.key_down_through_input_method(event);
        }

        // SAFETY: AppKit's signature. A key equivalent comes to the views
        // before the menus: while the keys are recorded, the view takes it
        // as a key, so that no menu item runs; else the menus do.
        #[unsafe(method(performKeyEquivalent:))]
        fn perform_key_equivalent(&self, event: &NSEvent) -> Bool {
            let key_down = event.r#type() == NSEventType::KeyDown;
            let key_window = self.window().is_some_and(|window| window.isKeyWindow());
            if key_down && key_window && self.records_keys() {
                self.post_key(event);
                return Bool::YES;
            }
            // A field that edits text takes its keys of the arrows, Home,
            // End and the deletes before the menus, as Command-↑ moves its
            // caret to its start rather than run the prompts' jump.
            if key_down && key_window && self.edits_text() && edits_text_key(event) {
                self.post_key(event);
                return Bool::YES;
            }
            // SAFETY: the superclass's `performKeyEquivalent:`, of the same
            // event.
            unsafe { msg_send![super(self), performKeyEquivalent: event] }
        }

        // SAFETY: AppKit's signature.
        #[unsafe(method(keyUp:))]
        fn key_up(&self, event: &NSEvent) {
            self.post_key(event);
        }

        // SAFETY: AppKit's signature.
        #[unsafe(method(flagsChanged:))]
        fn flags_changed(&self, event: &NSEvent) {
            // An input method that switches its mode on a tap of Shift, as
            // Pinyin's English, sees the modifiers too.
            if let Some(context) = self.inputContext() {
                context.handleEvent(event);
            }
            self.post_key(event);
        }

        // SAFETY: AppKit's signature. The first click on a part of the
        // titlebar that is the content's, as a tab's, acts in a window that
        // was not key too, as the system's toolbars do; elsewhere it makes
        // the window key alone.
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, event: Option<&NSEvent>) -> bool {
            event.is_some_and(|event| self.is_over_bar(event) && self.is_over_titlebar_area(event))
        }

        // SAFETY: AppKit's signatures, of `NSAccessibility`: the view's
        // children, its element of the keyboard's focus and its element at
        // a point, which AccessKit's adapter gives of the window's tree,
        // autoreleased; none while the adapter answers another call.
        #[unsafe(method(accessibilityChildren))]
        fn accessibility_children(&self) -> *mut AnyObject {
            self.with_access(Access::children)
        }

        #[unsafe(method(accessibilityFocusedUIElement))]
        fn accessibility_focused_ui_element(&self) -> *mut AnyObject {
            self.with_access(Access::focus)
        }

        #[unsafe(method(accessibilityHitTest:))]
        fn accessibility_hit_test(&self, point: NSPoint) -> *mut AnyObject {
            self.with_access(|access| access.hit_test((point.x, point.y)))
        }

        // SAFETY: AppKit's signature, for each of the mouse's buttons. A
        // press over the titlebar is the window's, which it drags, or which
        // a double click zooms: the content learns of nothing, until every
        // button is up.
        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            self.press(event);
        }

        // SAFETY: AppKit's signature.
        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, event: &NSEvent) {
            self.release(event);
        }

        // SAFETY: AppKit's signature. The view takes the right button,
        // which would otherwise open its contextual menu.
        #[unsafe(method(rightMouseDown:))]
        fn right_mouse_down(&self, event: &NSEvent) {
            self.press(event);
        }

        // SAFETY: AppKit's signature.
        #[unsafe(method(rightMouseUp:))]
        fn right_mouse_up(&self, event: &NSEvent) {
            self.release(event);
        }

        // SAFETY: AppKit's signature.
        #[unsafe(method(otherMouseDown:))]
        fn other_mouse_down(&self, event: &NSEvent) {
            self.press(event);
        }

        // SAFETY: AppKit's signature.
        #[unsafe(method(otherMouseUp:))]
        fn other_mouse_up(&self, event: &NSEvent) {
            self.release(event);
        }

        // SAFETY: AppKit's signature, for a move with no button held, which
        // comes while the window accepts them; one over the titlebar is
        // the window's, but over a titlebar of the content's tabs.
        #[unsafe(method(mouseMoved:))]
        fn mouse_moved(&self, event: &NSEvent) {
            if !self.is_over_bar(event) || self.ivars().titlebar.get() == Titlebar::Tabs {
                self.post_moved(event);
            }
        }

        // SAFETY: AppKit's signature, of the pointer that goes into one of
        // the areas where its moves come: a move there.
        #[unsafe(method(mouseEntered:))]
        fn mouse_entered(&self, event: &NSEvent) {
            self.post_moved(event);
        }

        // SAFETY: AppKit's signature, of the pointer that leaves one of the
        // areas where its moves come.
        #[unsafe(method(mouseExited:))]
        fn mouse_exited(&self, _event: &NSEvent) {
            self.post(WindowEvent::MouseExited);
        }

        // SAFETY: AppKit's signature, as the view's geometry changes: the
        // areas where the pointer's moves come, made anew of their places
        // from the view's top.
        #[unsafe(method(updateTrackingAreas))]
        fn update_tracking_areas(&self) {
            self.track_moves();
            // SAFETY: `NSView`'s method, of this signature.
            let _: () = unsafe { msg_send![super(self), updateTrackingAreas] };
        }

        // SAFETY: AppKit's signature, for each button held.
        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, event: &NSEvent) {
            self.drag(event);
        }

        // SAFETY: AppKit's signature.
        #[unsafe(method(rightMouseDragged:))]
        fn right_mouse_dragged(&self, event: &NSEvent) {
            self.drag(event);
        }

        // SAFETY: AppKit's signature.
        #[unsafe(method(otherMouseDragged:))]
        fn other_mouse_dragged(&self, event: &NSEvent) {
            self.drag(event);
        }

        // SAFETY: AppKit's signature, for each change of the force on a
        // trackpad that feels it.
        #[unsafe(method(pressureChangeWithEvent:))]
        fn pressure_changed(&self, event: &NSEvent) {
            self.press_harder(event);
        }

        // SAFETY: AppKit's signature, for a tap of three fingers where the
        // user's settings look things up with it.
        #[unsafe(method(quickLookWithEvent:))]
        fn quick_look(&self, event: &NSEvent) {
            self.look_up(event);
        }

        // SAFETY: the signatures of `NSObject (QLPreviewPanelController)`,
        // of Quick Look's panel, which asks the views from the first
        // responder of the window with the keyboard who gives it its items.
        #[unsafe(method(acceptsPreviewPanelControl:))]
        fn accepts_preview(&self, _panel: Option<&AnyObject>) -> bool {
            let shared = self.ivars().shared.upgrade();
            shared.is_some_and(|shared| shared.preview().is_some_and(Preview::has_item))
        }

        #[unsafe(method(beginPreviewPanelControl:))]
        fn begin_preview(&self, panel: Option<&AnyObject>) {
            if let (Some(shared), Some(panel)) = (self.ivars().shared.upgrade(), panel)
                && let Some(preview) = shared.preview()
            {
                preview.begin(panel);
            }
        }

        #[unsafe(method(endPreviewPanelControl:))]
        fn end_preview(&self, panel: Option<&AnyObject>) {
            if let (Some(shared), Some(panel)) = (self.ivars().shared.upgrade(), panel)
                && let Some(preview) = shared.preview()
            {
                preview.end(panel);
            }
        }

        // SAFETY: AppKit's signature.
        #[unsafe(method(scrollWheel:))]
        fn scroll_wheel(&self, event: &NSEvent) {
            self.post_scroll(event);
        }

        // SAFETY: AppKit's signature: the layer that backs the view.
        #[unsafe(method_id(makeBackingLayer))]
        fn make_backing_layer(&self) -> Retained<CALayer> {
            let layer = CAMetalLayer::new();
            layer.setOpaque(true);
            Retained::into_super(layer)
        }

        // SAFETY: AppKit's signature.
        #[unsafe(method(wantsUpdateLayer))]
        fn wants_update_layer(&self) -> bool {
            // The renderer draws the layer; AppKit draws nothing into it.
            true
        }

        // SAFETY: AppKit's signature.
        #[unsafe(method(viewDidChangeBackingProperties))]
        fn view_did_change_backing_properties(&self) {
            // SAFETY: `NSView`'s method, of this signature.
            let () = unsafe { msg_send![super(self), viewDidChangeBackingProperties] };
            // AppKit leaves the scale of the layer that the view made to the
            // view: it takes the window's, as the view joins a window and as
            // the window's display changes.
            if let (Some(window), Some(layer)) = (self.window(), self.layer()) {
                layer.setContentsScale(window.backingScaleFactor());
            }
        }

        // SAFETY: AppKit's signature.
        #[unsafe(method(isOpaque))]
        fn is_opaque(&self) -> bool {
            self.ivars().opaque.get()
        }

        // SAFETY: AppKit's signature. AppKit would drag the window from
        // anywhere over the titlebar where a view that is not opaque lies,
        // as a translucent window's, a tab's drag too: the view drags it
        // itself, from the titlebar's parts that are not the content's, as
        // an opaque one's does.
        #[unsafe(method(mouseDownCanMoveWindow))]
        fn mouse_down_can_move_window(&self) -> bool {
            false
        }
    }

    unsafe impl NSObjectProtocol for ContentView {}

    // SAFETY: `NSDraggingDestination` has no requirement; each method has
    // AppKit's signature.
    unsafe impl NSDraggingDestination for ContentView {
        #[unsafe(method(draggingEntered:))]
        fn dragging_entered(&self, sender: &ProtocolObject<dyn NSDraggingInfo>) -> NSDragOperation {
            let pasteboard = sender.draggingPasteboard();
            let (files, types) = drops::held(&pasteboard);
            self.ivars().drag.replace(Some(Drag {
                pasteboard,
                files,
                types,
                over: true,
                answer: None,
            }));
            self.drag_over(sender)
        }

        #[unsafe(method(draggingUpdated:))]
        fn dragging_updated(&self, sender: &ProtocolObject<dyn NSDraggingInfo>) -> NSDragOperation {
            self.drag_over(sender)
        }

        #[unsafe(method(draggingExited:))]
        fn dragging_exited(&self, _sender: Option<&ProtocolObject<dyn NSDraggingInfo>>) {
            self.drag_left();
        }

        // Of a drag cancelled or let go where it was not taken, whether the
        // system told that it left or not.
        #[unsafe(method(draggingEnded:))]
        fn dragging_ended(&self, _sender: &ProtocolObject<dyn NSDraggingInfo>) {
            self.drag_left();
        }

        #[unsafe(method(performDragOperation:))]
        fn perform_drag_operation(&self, sender: &ProtocolObject<dyn NSDraggingInfo>) -> Bool {
            let mut taken = self.drag_over(sender) != NSDragOperation::None;
            let pasteboard = sender.draggingPasteboard();
            if let Some(drag) = self.ivars().drag.borrow_mut().as_mut() {
                taken &= drag.over;
                drag.over = false;
            }
            if taken {
                let dropped = drops::dropped(&pasteboard).unwrap_or(Dropped::Other);
                self.post(WindowEvent::Dropped(dropped));
            } else {
                self.post(WindowEvent::DragLeft);
            }
            Bool::new(taken)
        }
    }

    // SAFETY: `NSDraggingSource` has no requirement; each method has
    // AppKit's signature.
    unsafe impl NSDraggingSource for ContentView {
        #[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]
        fn operations_out(
            &self,
            _session: &NSDraggingSession,
            _context: NSDraggingContext,
        ) -> NSDragOperation {
            let out = self.ivars().out.borrow();
            out.as_ref()
                .map_or(NSDragOperation::None, |out| out.operations)
        }

        #[unsafe(method(draggingSession:endedAtPoint:operation:))]
        fn drag_out_ended(
            &self,
            _session: &NSDraggingSession,
            _at: NSPoint,
            operation: NSDragOperation,
        ) {
            // Let go before the app learns of it, which may drag again.
            let out = self.ivars().out.take();
            if out.is_some() {
                self.post(WindowEvent::DragOutEnded(drag_out::ended(operation)));
            }
        }
    }

    // SAFETY: `NSTextInputClient` has no requirement; each method has
    // AppKit's signature, and those that take a pointer check it.
    unsafe impl NSTextInputClient for ContentView {
        #[unsafe(method(insertText:replacementRange:))]
        fn insert_text(&self, string: &AnyObject, replacement: NSRange) {
            let text = text_input::text_of(string);
            let mut input = self.ivars().input.borrow_mut();
            let deleted = input.insert(&text, replacement);
            self.handle(input, Step::Inserted { text, deleted });
        }

        #[unsafe(method(doCommandBySelector:))]
        fn do_command_by_selector(&self, _selector: Sel) {
            // The key does not type text: the view sends it as a key once
            // the input method has returned. AppKit's own handling of the
            // selector would beep.
            let mut input = self.ivars().input.borrow_mut();
            let composing = input.marked.is_some();
            if let Some(handled) = &mut input.handling {
                handled.steps.push(Step::Command { composing });
            }
        }

        #[unsafe(method(setMarkedText:selectedRange:replacementRange:))]
        fn set_marked_text(&self, string: &AnyObject, selected: NSRange, _replacement: NSRange) {
            let text = text_input::text_of(string);
            let selection = text_input::bytes(&text, selected);
            let mut input = self.ivars().input.borrow_mut();
            input.marked = (!text.is_empty()).then(|| (text.clone(), selected));
            self.handle(input, Step::Marked { text, selection });
        }

        #[unsafe(method(unmarkText))]
        fn unmark_text(&self) {
            // The text composed so far is typed, as AppKit asks.
            let mut input = self.ivars().input.borrow_mut();
            if let Some((text, _)) = input.marked.clone() {
                input.insert(&text, text_input::not_found());
                self.handle(input, Step::Inserted { text, deleted: 0 });
            }
        }

        #[unsafe(method(selectedRange))]
        fn selected_range(&self) -> NSRange {
            let input = self.ivars().input.borrow();
            let typed = text_input::utf16_len(&input.typed);
            match &input.marked {
                Some((_, selected)) => NSRange::new(typed + selected.location, selected.length),
                None => NSRange::new(typed, 0),
            }
        }

        #[unsafe(method(markedRange))]
        fn marked_range(&self) -> NSRange {
            let input = self.ivars().input.borrow();
            match &input.marked {
                Some((text, _)) => NSRange::new(
                    text_input::utf16_len(&input.typed),
                    text_input::utf16_len(text),
                ),
                None => text_input::not_found(),
            }
        }

        #[unsafe(method(hasMarkedText))]
        fn has_marked_text(&self) -> bool {
            self.ivars().input.borrow().marked.is_some()
        }

        #[unsafe(method_id(attributedSubstringForProposedRange:actualRange:))]
        fn attributed_substring(
            &self,
            range: NSRange,
            actual: NSRangePointer,
        ) -> Option<Retained<NSAttributedString>> {
            self.substring(range, actual)
        }

        #[unsafe(method_id(validAttributesForMarkedText))]
        fn valid_attributes_for_marked_text(&self) -> Retained<NSArray<NSAttributedStringKey>> {
            NSArray::new()
        }

        #[unsafe(method(firstRectForCharacterRange:actualRange:))]
        fn first_rect_for_character_range(&self, range: NSRange, actual: NSRangePointer) -> NSRect {
            if !actual.is_null() {
                // SAFETY: AppKit's pointer, which it checked, to a range.
                unsafe { *actual = range };
            }
            self.text_rect_on_screen()
        }

        #[unsafe(method(characterIndexForPoint:))]
        fn character_index_for_point(&self, _point: NSPoint) -> NSUInteger {
            NSNotFound as NSUInteger
        }
    }
);

impl ContentView {
    /// Tells the view's input method, while it composes, that the text's
    /// place on the screen changed, so that its candidates follow it. Only
    /// then: the input context, which AppKit makes as it is first asked
    /// for, takes a window of its own.
    fn invalidate_text_area(&self) {
        if self.ivars().input.borrow().marked.is_none() {
            return;
        }
        if let Some(context) = self.inputContext() {
            context.invalidateCharacterCoordinates();
        }
    }

    /// A view of the size of `frame`, backed by a `CAMetalLayer`, which
    /// tells `shared` the keys of the window `id`.
    fn new(
        mtm: MainThreadMarker,
        frame: NSRect,
        shared: Weak<Shared>,
        id: WindowId,
        keyboard: Rc<crate::text_input::Keyboard>,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(ContentViewIvars {
            shared,
            id,
            input: RefCell::new(TextInput::default()),
            keyboard,
            opaque: Cell::new(true),
            pointer: Cell::new(PointerShape::Arrow),
            held: Cell::new(None),
            areas: RefCell::new(Vec::new()),
            over_bar: Cell::new(false),
            titlebar: Cell::new(Titlebar::Titled),
            titlebar_areas: RefCell::new(Vec::new()),
            move_areas: RefCell::new((Vec::new(), Vec::new())),
            access: RefCell::new(None),
            drag: RefCell::new(None),
            held_down: RefCell::new(None),
            out: RefCell::new(None),
            pressed_at: Cell::new(Point { x: 0.0, y: 0.0 }),
            forced: Cell::new(false),
        });
        // SAFETY: `NSView`'s `initWithFrame:` has this signature.
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setWantsLayer(true);
        // A frame of another size than the view's, as a step of a live
        // resize's until the frame of its size comes, stays at the top left
        // corner, as the grid's cells are, rather than stretched to the
        // view's edges.
        view.setLayerContentsPlacement(NSViewLayerContentsPlacement::TopLeft);
        // SAFETY: the view, alive for the call, of which the adapter keeps a
        // weak reference.
        let access = unsafe {
            Access::new(
                Retained::as_ptr(&view).cast_mut().cast(),
                view.ivars().shared.clone(),
                id,
            )
        };
        *view.ivars().access.borrow_mut() = Some(access);
        view.registerForDraggedTypes(&drops::taken());
        view
    }

    fn post(&self, event: WindowEvent) {
        let ivars = self.ivars();
        if let Some(shared) = ivars.shared.upgrade() {
            shared.post(Pending::Window(ivars.id, event));
        }
    }

    /// The answer of `ask` of the view's accessibility, a raw pointer of the
    /// adapter's, or none.
    fn with_access(&self, ask: impl FnOnce(&Access) -> Option<*mut c_void>) -> *mut AnyObject {
        self.ivars()
            .access
            .borrow()
            .as_ref()
            .and_then(ask)
            .map_or(std::ptr::null_mut(), <*mut c_void>::cast)
    }

    /// Runs `with` of the view's accessibility, once the view has one.
    pub(crate) fn access<T>(&self, with: impl FnOnce(&Access) -> T) -> Option<T> {
        self.ivars().access.borrow().as_ref().map(with)
    }

    /// Whether a field that edits text has the keyboard.
    fn edits_text(&self) -> bool {
        self.ivars()
            .shared
            .upgrade()
            .is_some_and(|shared| shared.editing_text())
    }

    /// Whether the keys are recorded, as a field that records a shortcut
    /// has the keyboard.
    fn records_keys(&self) -> bool {
        self.ivars()
            .shared
            .upgrade()
            .is_some_and(|shared| shared.recording_keys())
    }

    fn post_key(&self, event: &NSEvent) {
        if let Some(key) = keys::key_event(event) {
            self.post(WindowEvent::Key(key));
        }
    }

    /// Tells the app that `sender` is over the view, and gives what a drop
    /// there does, as it answers.
    fn drag_over(&self, sender: &ProtocolObject<dyn NSDraggingInfo>) -> NSDragOperation {
        let mask = sender.draggingSourceOperationMask();
        let (copies, moves) = drops::lets(mask);
        let Some(dragged) = self.ivars().drag.borrow().as_ref().map(|drag| Dragged {
            position: self.place(sender.draggingLocation()),
            mods: keys::modifiers(NSEvent::modifierFlags_class()),
            files: drag.files,
            types: drag.types.clone(),
            copies,
            moves,
        }) else {
            return NSDragOperation::None;
        };
        // Files and text copy, as the paste of their text, where the app
        // says nothing.
        let unanswered = if dragged.pastes() {
            DragAnswer::Copy
        } else {
            DragAnswer::Refuse
        };
        self.post(WindowEvent::DragOver(dragged));
        let drag = self.ivars().drag.borrow();
        let answer = drag.as_ref().and_then(|drag| drag.answer);
        drops::operation(answer.unwrap_or(unanswered), mask)
    }

    /// Keeps `event`, of the left button over the content, for a drag that
    /// starts from it.
    fn hold_down(&self, event: &NSEvent) {
        let left = [NSEventType::LeftMouseDown, NSEventType::LeftMouseDragged];
        if left.contains(&event.r#type()) {
            self.ivars()
                .held_down
                .replace(Some(objc2::Message::retain(event)));
        }
    }

    /// Starts to drag `drag` out of the view, from where the pointer is, as
    /// the left button is held: whether it does.
    fn start_drag_out(&self, drag: &DragOut) -> bool {
        let ivars = self.ivars();
        let Some(event) = ivars.held_down.borrow().clone() else {
            return false;
        };
        if ivars.out.borrow().is_some() || NSEvent::pressedMouseButtons() & 1 == 0 {
            return false;
        }
        let (items, provider) = drag_out::items(drag);
        if items.is_empty() {
            return false;
        }
        let at = self.convertPoint_fromView(event.locationInWindow(), None);
        let picture = drag
            .picture
            .as_ref()
            .and_then(|picture| drag_out::image(picture, self.scale()))
            .unwrap_or_else(|| drag_out::icon(drag));
        let items: Vec<Retained<NSDraggingItem>> = items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let item = NSDraggingItem::initWithPasteboardWriter(
                    NSDraggingItem::alloc(),
                    ProtocolObject::from_ref(&**item),
                );
                // One picture stands for all of them.
                if index == 0 {
                    let frame = drag_out::beside(at, picture.size());
                    // SAFETY: an image is of the contents that an item takes.
                    unsafe { item.setDraggingFrame_contents(frame, Some(&picture)) };
                } else {
                    let frame = NSRect::new(at, NSSize::new(1.0, 1.0));
                    // SAFETY: an item takes no contents, and shows none.
                    unsafe { item.setDraggingFrame_contents(frame, None) };
                }
                item
            })
            .collect();
        // AppKit asks what it lets do as it starts.
        ivars.out.replace(Some(Out {
            session: None,
            operations: drag_out::operations(drag.copies, drag.moves),
            _provider: provider,
        }));
        let session = self.beginDraggingSessionWithItems_event_source(
            &NSArray::from_retained_slice(&items),
            &event,
            ProtocolObject::from_ref(self),
        );
        // The system has the button from now on.
        ivars.held_down.replace(None);
        if let Some(out) = ivars.out.borrow_mut().as_mut() {
            out.session = Some(session);
        }
        true
    }

    /// Shows `picture` of what is dragged out of the view, or nothing, where
    /// the one before it was.
    fn show_drag_out(&self, picture: Option<&Pixels>) {
        let out = self.ivars().out.borrow();
        let Some(session) = out.as_ref().and_then(|out| out.session.clone()) else {
            return;
        };
        drop(out);
        let image = picture.and_then(|picture| drag_out::image(picture, self.scale()));
        let show = block2::RcBlock::new(
            move |item: NonNull<NSDraggingItem>, index: NSInteger, stop: NonNull<Bool>| {
                // SAFETY: AppKit gives an item, alive for the call.
                let item = unsafe { item.as_ref() };
                if index == 0 {
                    let frame = item.draggingFrame();
                    let frame = image
                        .as_ref()
                        .map_or(frame, |image| drag_out::beside_as(frame, image.size()));
                    let image = image.as_ref().map(|image| &***image as &AnyObject);
                    // SAFETY: an image is of the contents that an item takes.
                    unsafe { item.setDraggingFrame_contents(frame, image) };
                }
                // SAFETY: AppKit gives where to say that it may stop.
                unsafe { stop.write(Bool::YES) };
            },
        );
        // SAFETY: the class is of objects that read from a pasteboard, and
        // no option is given.
        unsafe {
            session.enumerateDraggingItemsWithOptions_forView_classes_searchOptions_usingBlock(
                NSDraggingItemEnumerationOptions(0),
                Some(self),
                &NSArray::from_slice(&[NSPasteboardItem::class()]),
                &NSDictionary::new(),
                &show,
            );
        }
    }

    /// Gives up what is dragged out of the view, which AppKit ends as the
    /// user lets go alone: nothing is left of it to drop, nor lets a drop.
    fn cancel_drag_out(&self) {
        let session = self.ivars().out.borrow_mut().as_mut().and_then(|out| {
            out.operations = NSDragOperation::None;
            out.session.clone()
        });
        if let Some(session) = session {
            session.draggingPasteboard().clearContents();
        }
    }

    /// The scale of the display that the view's window is on.
    fn scale(&self) -> f64 {
        self.window()
            .map_or(1.0, |window| window.backingScaleFactor())
    }

    /// Tells the app that what was dragged over the view left it, if it was
    /// over it still.
    fn drag_left(&self) {
        let left = self
            .ivars()
            .drag
            .borrow_mut()
            .as_mut()
            .is_some_and(|drag| std::mem::take(&mut drag.over));
        if left {
            self.post(WindowEvent::DragLeft);
        }
    }

    /// Where `event` happened, from the top left corner of the view, in
    /// points.
    fn position(&self, event: &NSEvent) -> Point {
        self.place(event.locationInWindow())
    }

    /// Where `in_window`, a point of the window's base coordinates, is from
    /// the top left corner of the view, in points.
    fn place(&self, in_window: NSPoint) -> Point {
        let local = self.convertPoint_fromView(in_window, None);
        Point {
            x: local.x,
            // The view's own coordinates go up from its bottom edge.
            y: self.bounds().size.height - local.y,
        }
    }

    fn post_button(&self, event: &NSEvent, pressed: bool) {
        // The left and the right buttons by the event's type, the others by
        // their numbers, as the event's type names them all alike.
        let button = match event.r#type() {
            NSEventType::LeftMouseDown | NSEventType::LeftMouseUp => MouseButton::Left,
            NSEventType::RightMouseDown | NSEventType::RightMouseUp => MouseButton::Right,
            _ => match event.buttonNumber() {
                2 => MouseButton::Middle,
                3 => MouseButton::Back,
                4 => MouseButton::Forward,
                other => MouseButton::Other(u16::try_from(other).unwrap_or(u16::MAX)),
            },
        };
        self.post(WindowEvent::MouseButton {
            button,
            pressed,
            position: self.position(event),
            mods: keys::modifiers(event.modifierFlags()),
            clicks: u32::try_from(event.clickCount()).unwrap_or(0),
        });
    }

    /// The view's cursor rectangles, of the areas that the app gives them:
    /// below the titlebar, and over its parts that are the content's, whose
    /// pointer is the arrow but over the content's areas.
    fn cursor_rects(&self) -> Vec<(NSRect, PointerShape)> {
        cursor_rects(
            (self.below_bar(), &self.ivars().titlebar_areas.borrow()),
            self.bounds().size.height,
            &self.ivars().areas.borrow(),
            self.ivars().pointer.get(),
        )
    }

    /// The pointer's shape where the pointer is now: of the cursor
    /// rectangle that it is in, or the arrow out of the view.
    fn shape_at_pointer(&self) -> PointerShape {
        let Some(window) = self.window() else {
            return PointerShape::Arrow;
        };
        let at = self.convertPoint_fromView(window.mouseLocationOutsideOfEventStream(), None);
        shape_at(&self.cursor_rects(), at)
    }

    /// The view's part below the titlebar, which the content runs under.
    fn below_bar(&self) -> NSRect {
        let bounds = self.bounds();
        let Some(window) = self.window() else {
            return bounds;
        };
        let layout = self.convertRect_fromView(window.contentLayoutRect(), None);
        NSRect::new(
            bounds.origin,
            NSSize::new(
                bounds.size.width,
                (layout.origin.y + layout.size.height - bounds.origin.y)
                    .clamp(0.0, bounds.size.height),
            ),
        )
    }

    /// Whether `event` is over the titlebar: above the part below it, in
    /// the view, whose origin is its bottom left corner.
    fn is_over_bar(&self, event: &NSEvent) -> bool {
        let local = self.convertPoint_fromView(event.locationInWindow(), None);
        let below = self.below_bar();
        local.y >= below.origin.y + below.size.height
    }

    /// Whether `event` is over a part of the titlebar that is the
    /// content's.
    fn is_over_titlebar_area(&self, event: &NSEvent) -> bool {
        let at = self.position(event);
        self.ivars()
            .titlebar_areas
            .borrow()
            .iter()
            .any(|area| area.contains(at))
    }

    /// A button went down: over the titlebar, but over its parts that are
    /// the content's, the window's, which the content learns nothing of,
    /// with the drags and the releases that follow; otherwise the content's.
    /// As the titlebar's drag can keep its release, each press tells anew.
    fn press(&self, event: &NSEvent) {
        let over = self.is_over_bar(event) && !self.is_over_titlebar_area(event);
        self.ivars().over_bar.set(over);
        if event.r#type() == NSEventType::LeftMouseDown {
            self.ivars().pressed_at.set(self.position(event));
            self.ivars().forced.set(false);
        }
        if !over {
            self.hold_down(event);
            self.post_button(event, true);
            return;
        }
        // The window's frame does neither for the content that runs under
        // its bar: the left button drags the window, as the system does,
        // and a double click does what the system's settings say.
        if event.r#type() == NSEventType::LeftMouseDown
            && let Some(window) = self.window()
        {
            if event.clickCount() == 2 {
                match bar_double_click() {
                    BarDoubleClick::Zoom => window.performZoom(None),
                    BarDoubleClick::Minimize => window.performMiniaturize(None),
                    BarDoubleClick::Nothing => {}
                }
            } else {
                window.performWindowDragWithEvent(event);
            }
        }
    }

    /// The force of the left button's press changed: a force click, once it
    /// is in the second stage, once a press, over the content, unless the
    /// pointer moved, as a selection dragged with a heavy hand.
    fn press_harder(&self, event: &NSEvent) {
        let ivars = self.ivars();
        if event.stage() < 2 || ivars.over_bar.get() || ivars.forced.replace(true) {
            return;
        }
        let (from, at) = (ivars.pressed_at.get(), self.position(event));
        let still = (at.x - from.x).hypot(at.y - from.y) <= FORCE_CLICK_STAYS;
        if still && takes_force_clicks() {
            self.post_force_click(event);
        }
    }

    /// Three fingers tapped the trackpad: a force click where the pointer
    /// is, over the content, unless one of the press under way was told.
    fn look_up(&self, event: &NSEvent) {
        let over = self.is_over_bar(event) && !self.is_over_titlebar_area(event);
        let pressed = NSEvent::pressedMouseButtons() & 1 != 0;
        if !over && !(pressed && self.ivars().forced.replace(true)) {
            self.post_force_click(event);
        }
    }

    fn post_force_click(&self, event: &NSEvent) {
        self.post(WindowEvent::ForceClick {
            position: self.position(event),
            mods: keys::modifiers(event.modifierFlags()),
        });
    }

    /// A button went up: the content's, unless the buttons went down over
    /// the titlebar, which they no longer are once every one is up.
    fn release(&self, event: &NSEvent) {
        let ivars = self.ivars();
        if event.r#type() == NSEventType::LeftMouseUp {
            ivars.held_down.replace(None);
        }
        if ivars.over_bar.get() {
            if NSEvent::pressedMouseButtons() == 0 {
                ivars.over_bar.set(false);
            }
            return;
        }
        self.post_button(event, false);
    }

    /// The pointer moved with buttons held: the content's, unless they went
    /// down over the titlebar.
    fn drag(&self, event: &NSEvent) {
        if !self.ivars().over_bar.get() {
            self.hold_down(event);
            self.post_moved(event);
        }
    }

    /// Makes the view's tracking areas anew, one of each part of the
    /// content where the pointer's moves come, at its place from the view's
    /// bottom edge as its height now puts it, while the app is active.
    fn track_moves(&self) {
        let mut areas = self.ivars().move_areas.borrow_mut();
        for area in areas.1.drain(..) {
            self.removeTrackingArea(&area);
        }
        let height = self.bounds().size.height;
        let options = NSTrackingAreaOptions::MouseMoved
            | NSTrackingAreaOptions::MouseEnteredAndExited
            | NSTrackingAreaOptions::ActiveInActiveApp;
        let made: Vec<Retained<NSTrackingArea>> = areas
            .0
            .iter()
            .map(|rect| {
                let frame = NSRect::new(
                    NSPoint::new(rect.origin.x, height - rect.origin.y - rect.size.height),
                    NSSize::new(rect.size.width, rect.size.height),
                );
                // SAFETY: `NSTrackingArea`'s initializer, of a rectangle in
                // the view's coordinates and the view as its owner, which it
                // keeps no strong reference to; the view removes it before it
                // goes.
                unsafe {
                    NSTrackingArea::initWithRect_options_owner_userInfo(
                        self.mtm().alloc::<NSTrackingArea>(),
                        frame,
                        options,
                        Some(self),
                        None,
                    )
                }
            })
            .collect();
        for area in &made {
            self.addTrackingArea(area);
        }
        areas.1 = made;
    }

    fn post_moved(&self, event: &NSEvent) {
        self.post(WindowEvent::MouseMoved {
            position: self.position(event),
            mods: keys::modifiers(event.modifierFlags()),
        });
    }

    fn post_scroll(&self, event: &NSEvent) {
        // AppKit's deltas go toward the content's top and left edge when
        // positive, natural scrolling applied.
        let (x, y) = (event.scrollingDeltaX(), event.scrollingDeltaY());
        let delta = if event.hasPreciseScrollingDeltas() {
            ScrollDelta::Points { x, y }
        } else {
            ScrollDelta::Lines { x, y }
        };
        let momentum = event.momentumPhase();
        let moving = momentum.0 != NSEventPhase::None.0;
        let phase = scroll_phase(if moving { momentum } else { event.phase() });
        self.post(WindowEvent::Scroll {
            delta,
            phase,
            momentum: moving,
            position: self.position(event),
            mods: keys::modifiers(event.modifierFlags()),
        });
    }

    /// The part `range` of the document that the input method reads, which
    /// it also writes into `actual`: the text typed last, which press and
    /// hold reads; the screen's is the program's, which the input method
    /// does not read.
    fn substring(
        &self,
        range: NSRange,
        actual: NSRangePointer,
    ) -> Option<Retained<NSAttributedString>> {
        let document = self.ivars().input.borrow().document();
        let bytes = text_input::bytes(&document, range);
        if bytes.is_empty() {
            return None;
        }
        let text = &document[bytes.clone()];
        if !actual.is_null() {
            let location = text_input::utf16_len(&document[..bytes.start]);
            // SAFETY: AppKit's pointer, which it checked, to a range.
            unsafe { *actual = NSRange::new(location, text_input::utf16_len(text)) };
        }
        Some(NSAttributedString::from_nsstring(&NSString::from_str(text)))
    }

    /// Keeps `step` for the key that the view handles, or, when the input
    /// method acts on its own, as a click in its candidates does, sends it
    /// at once. `input` is the view's, borrowed.
    fn handle(&self, mut input: std::cell::RefMut<'_, TextInput>, step: Step) {
        if let Some(handled) = &mut input.handling {
            handled.steps.push(step);
            return;
        }
        drop(input);
        match step {
            Step::Inserted { text, deleted } => {
                for _ in 0..deleted {
                    self.post(WindowEvent::Key(text_input::backspace()));
                }
                self.post(WindowEvent::Ime(Ime::Commit(text)));
            }
            Step::Marked { text, selection } => {
                self.post(WindowEvent::Ime(Ime::Preedit { text, selection }));
            }
            Step::Command { .. } => {}
        }
    }

    /// Hands a key down to the input method, which composes or types with
    /// it, and sends it as a key when the input method typed what the key
    /// types, as plain typing does, or nothing, as for the keys that do not
    /// type, so that the encoder sees every key that a program may report.
    /// A key with Command, or with an Option that acts as Meta, goes as it
    /// is, unless the input method composes; so do the repeats of a held
    /// key that it typed as the key types it, where press and hold is off.
    fn key_down_through_input_method(&self, event: &NSEvent) {
        let Some(key) = keys::key_event(event) else {
            return;
        };
        let ivars = self.ivars();
        let composing = ivars.input.borrow().marked.is_some();
        let (left, right) = ivars.keyboard.option_as_meta.get();
        let meta = (key.mods.left_alt && left) || (key.mods.right_alt && right);
        if !composing && (key.mods.super_key || meta) {
            ivars.input.borrow_mut().plain = None;
            self.post(WindowEvent::Key(key));
            return;
        }
        let press_and_hold = ivars.keyboard.press_and_hold.get();
        let plain = ivars.input.borrow().plain;
        if text_input::repeats_alone(&key, composing, plain, press_and_hold) {
            // The input method would have typed it at the end of the text.
            ivars
                .input
                .borrow_mut()
                .insert(&key.text, text_input::not_found());
            self.post(WindowEvent::Key(key));
            return;
        }
        ivars.input.borrow_mut().handling = Some(Handled::default());
        self.interpretKeyEvents(&NSArray::from_slice(&[event]));
        let handled = ivars.input.borrow_mut().handling.take().unwrap_or_default();
        let still = ivars.input.borrow().marked.is_some();
        ivars.input.borrow_mut().plain =
            (text_input::typed_as_the_key(&key, composing, &handled.steps) && !still)
                .then_some(key.code);
        // A key that types nothing starts the text typed anew.
        let typed_nothing = handled.steps.is_empty()
            || handled
                .steps
                .iter()
                .any(|step| matches!(step, Step::Command { composing: false }));
        if typed_nothing && !composing && !still {
            ivars.input.borrow_mut().typed.clear();
        }
        for event in text_input::events(key, composing, handled.steps, still) {
            self.post(event);
        }
    }

    /// Where the typed text goes, on the screen, as AppKit's coordinates
    /// have it: from the bottom left corner of the main display, upwards.
    fn text_rect_on_screen(&self) -> NSRect {
        let (origin, size) = self.ivars().input.borrow().area;
        let height = self.bounds().size.height;
        // The view's own coordinates go up from its bottom edge.
        let in_view = NSRect::new(
            NSPoint::new(origin.x, height - origin.y - size.height),
            NSSize::new(size.width, size.height),
        );
        let in_window = self.convertRect_toView(in_view, None);
        match self.window() {
            Some(window) => window.convertRectToScreen(in_window),
            None => in_window,
        }
    }
}

pub(crate) struct WindowDelegateIvars {
    shared: Weak<Shared>,
    id: WindowId,
    /// The window's scale, which a change of its backing's other
    /// properties, as its color space, leaves.
    scale: Cell<f64>,
    /// Whether the window keeps its frame as it moves and resizes, which
    /// the backend turns on once it placed the window.
    remember: Cell<bool>,
    /// Whether the window is hidden or covered, which the backend reads.
    occluded: Rc<Cell<bool>>,
    /// The frame of the window's content before it went into full screen,
    /// in AppKit's coordinates, while it is there.
    windowed: Cell<Option<NSRect>>,
    /// Whether the window floats above the other applications' windows,
    /// out of full screen.
    floating: Cell<bool>,
    /// Whether the window leaves full screen to hide, as its session hides,
    /// once it has left it.
    hides_out_of_full_screen: Cell<bool>,
    /// Whether the window goes back into full screen as it shows again,
    /// having left it to hide.
    back_into_full_screen: Cell<bool>,
}

/// The name under which the windows keep their frame, in the app's
/// preferences.
const FRAME_NAME: &str = "Lokyr Window";

define_class!(
    // SAFETY: `NSObject` has no requirement of its subclasses, and the
    // delegate does not implement `Drop`.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = WindowDelegateIvars]
    pub(crate) struct WindowDelegate;

    // SAFETY: `NSObjectProtocol` has no requirement.
    unsafe impl NSObjectProtocol for WindowDelegate {}

    // SAFETY: `NSWindowDelegate` has no requirement; each method has
    // AppKit's signature.
    unsafe impl NSWindowDelegate for WindowDelegate {
        #[unsafe(method(windowShouldClose:))]
        fn window_should_close(&self, _sender: &NSWindow) -> bool {
            // The window stays open until the app closes it.
            self.post(WindowEvent::CloseRequested);
            false
        }

        #[unsafe(method(windowDidResize:))]
        fn window_did_resize(&self, notification: &NSNotification) {
            if let Some(window) = window_of(notification) {
                self.keep_frame(&window);
                self.post(WindowEvent::Resized(size_of(&window)));
                invalidate_text_area_of(&window);
                // AppKit asks for the tracking areas again in its own time,
                // which a resize of no move of the pointer can leave for
                // long.
                track_moves_of(&window);
            }
        }

        // In full screen, an empty toolbar hides with the menu bar, and
        // slides down over the content with it, as the titlebar does.
        #[unsafe(method(window:willUseFullScreenPresentationOptions:))]
        fn window_will_use_full_screen_presentation_options(
            &self,
            _window: &NSWindow,
            proposed: NSApplicationPresentationOptions,
        ) -> NSApplicationPresentationOptions {
            proposed | NSApplicationPresentationOptions::AutoHideToolbar
        }

        #[unsafe(method(windowWillEnterFullScreen:))]
        fn window_will_enter_full_screen(&self, notification: &NSNotification) {
            if let Some(window) = window_of(notification) {
                let content = window.contentView().map_or_else(
                    || window.frame(),
                    |view| window.convertRectToScreen(view.convertRect_toView(view.bounds(), None)),
                );
                self.ivars().windowed.set(Some(content));
                // Full screen is a space of its own, of no level.
                window.setLevel(NSNormalWindowLevel);
            }
        }

        #[unsafe(method(windowDidExitFullScreen:))]
        fn window_did_exit_full_screen(&self, notification: &NSNotification) {
            self.ivars().windowed.set(None);
            if let Some(window) = window_of(notification)
                && self.ivars().floating.get()
            {
                window.setLevel(NSFloatingWindowLevel);
            }
            self.hide_out_of_full_screen(notification);
        }

        // A window that could not leave full screen hides all the same, as
        // its session does, in full screen still, which it does not go back
        // into as it shows.
        #[unsafe(method(windowDidFailToExitFullScreen:))]
        fn window_did_fail_to_exit_full_screen(&self, window: &NSWindow) {
            if self.ivars().hides_out_of_full_screen.replace(false) {
                self.ivars().back_into_full_screen.set(false);
                self.hide(window);
            }
        }

        // A window asked to leave full screen as it entered it, which AppKit
        // ignores during the transition, leaves it now.
        #[unsafe(method(windowDidEnterFullScreen:))]
        fn window_did_enter_full_screen(&self, notification: &NSNotification) {
            if self.ivars().hides_out_of_full_screen.get()
                && let Some(window) = window_of(notification)
            {
                window.toggleFullScreen(None);
            }
        }

        #[unsafe(method(windowWillStartLiveResize:))]
        fn window_will_start_live_resize(&self, _notification: &NSNotification) {
            self.post(WindowEvent::LiveResize(true));
        }

        #[unsafe(method(windowDidEndLiveResize:))]
        fn window_did_end_live_resize(&self, _notification: &NSNotification) {
            self.post(WindowEvent::LiveResize(false));
        }

        #[unsafe(method(windowDidMove:))]
        fn window_did_move(&self, notification: &NSNotification) {
            if let Some(window) = window_of(notification) {
                self.keep_frame(&window);
                // The candidates of a composition move with the window.
                invalidate_text_area_of(&window);
            }
        }

        // A change of the scale, and not of the backing's other properties,
        // as its color space, which the same notification tells.
        #[unsafe(method(windowDidChangeBackingProperties:))]
        fn window_did_change_backing_properties(&self, notification: &NSNotification) {
            if let Some(window) = window_of(notification) {
                let scale = window.backingScaleFactor();
                if self.ivars().scale.replace(scale) != scale {
                    self.post(WindowEvent::ScaleChanged(size_of(&window)));
                }
            }
        }

        #[unsafe(method(windowDidBecomeKey:))]
        fn window_did_become_key(&self, notification: &NSNotification) {
            if let Some(window) = window_of(notification) {
                access_focused_of(&window, true);
            }
            self.post(WindowEvent::Focused(true));
        }

        #[unsafe(method(windowDidResignKey:))]
        fn window_did_resign_key(&self, notification: &NSNotification) {
            if let Some(window) = window_of(notification) {
                access_focused_of(&window, false);
            }
            self.post(WindowEvent::Focused(false));
            let ivars = self.ivars();
            if let Some(shared) = ivars.shared.upgrade()
                && let Some(preview) = shared.preview()
            {
                preview.lost_by(ivars.id);
            }
        }

        #[unsafe(method(windowDidChangeOcclusionState:))]
        fn window_did_change_occlusion_state(&self, notification: &NSNotification) {
            if let Some(window) = window_of(notification) {
                let visible = window
                    .occlusionState()
                    .contains(NSWindowOcclusionState::Visible);
                self.ivars().occluded.set(!visible);
                self.post(WindowEvent::Occluded(!visible));
            }
        }
    }
);

impl WindowDelegate {
    fn new(
        mtm: MainThreadMarker,
        shared: Weak<Shared>,
        id: WindowId,
        (scale, occluded): (f64, Rc<Cell<bool>>),
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(WindowDelegateIvars {
            shared,
            id,
            scale: Cell::new(scale),
            remember: Cell::new(false),
            occluded,
            windowed: Cell::new(None),
            floating: Cell::new(false),
            hides_out_of_full_screen: Cell::new(false),
            back_into_full_screen: Cell::new(false),
        });
        // SAFETY: `NSObject`'s `init` has this signature.
        unsafe { msg_send![super(this), init] }
    }

    /// Keeps `window`'s frame in the app's preferences, for the window that
    /// restores it, if the window keeps it, but in full screen, whose frame
    /// is the screen's.
    fn keep_frame(&self, window: &NSWindow) {
        if self.ivars().remember.get()
            && !window.styleMask().contains(NSWindowStyleMask::FullScreen)
        {
            window.saveFrameUsingName(&NSString::from_str(FRAME_NAME));
        }
    }

    fn post(&self, event: WindowEvent) {
        let ivars = self.ivars();
        if let Some(shared) = ivars.shared.upgrade() {
            shared.post(Pending::Window(ivars.id, event));
        }
    }

    /// Hides the window of `notification`, which left full screen to hide,
    /// if it did.
    fn hide_out_of_full_screen(&self, notification: &NSNotification) {
        if self.ivars().hides_out_of_full_screen.replace(false)
            && let Some(window) = window_of(notification)
        {
            self.hide(&window);
        }
    }

    /// Orders `window`, out of full screen, out, drawing nothing from then,
    /// and tells the backend, which shows the other windows that wait for
    /// it.
    fn hide(&self, window: &NSWindow) {
        window.orderOut(None);
        let ivars = self.ivars();
        if !ivars.occluded.replace(true) {
            self.post(WindowEvent::Occluded(true));
        }
        if let Some(shared) = ivars.shared.upgrade() {
            shared.post(Pending::LeftFullScreen(ivars.id));
        }
    }
}

/// Gives `window` the frame that a window kept last, if one did and it is on
/// a screen that is still there: whether it did.
fn restore_frame(window: &NSWindow) -> bool {
    let before = window.frame();
    if !window.setFrameUsingName(&NSString::from_str(FRAME_NAME)) {
        return false;
    }
    let frame = window.frame();
    let mtm = window.mtm();
    let screens = NSScreen::screens(mtm);
    let shown = (0..screens.count()).any(|index| {
        let visible = screens.objectAtIndex(index).visibleFrame();
        frame.origin.x < visible.origin.x + visible.size.width
            && visible.origin.x < frame.origin.x + frame.size.width
            && frame.origin.y < visible.origin.y + visible.size.height
            && visible.origin.y < frame.origin.y + frame.size.height
    });
    if !shown {
        window.setFrame_display(before, false);
    }
    shown
}

/// Gives `window` the size of the frame that a window kept last, if one
/// did, within the visible part of its screen, at its own place, which
/// its placing changes.
fn restore_size(window: &NSWindow) {
    let before = window.frame();
    if !window.setFrameUsingName(&NSString::from_str(FRAME_NAME)) {
        return;
    }
    let mut size = window.frame().size;
    if let Some(screen) = window
        .screen()
        .or_else(|| NSScreen::mainScreen(window.mtm()))
    {
        let visible = screen.visibleFrame().size;
        size.width = size.width.min(visible.width);
        size.height = size.height.min(visible.height);
    }
    window.setFrame_display(NSRect::new(before.origin, size), false);
}

/// The cursor's rectangles of a view of `height` points, of its content
/// `below`, the titlebar's bottom, and of the titlebar's parts that are the
/// content's, `titlebar`, in points from the view's top left corner: each
/// of `areas` of its own pointer, within them, but where an area before it
/// lies, and the rest of the content of `pointer`, and of the titlebar's
/// parts of the arrow, the titlebar's. None overlap, as AppKit leaves the
/// cursor of rectangles that overlap undefined.
fn cursor_rects(
    (below, titlebar): (NSRect, &[ContentRect]),
    height: f64,
    areas: &[PointerArea],
    pointer: PointerShape,
) -> Vec<(NSRect, PointerShape)> {
    // The view's origin is its bottom left corner.
    let flipped = |x: f64, y: f64, width: f64, tall: f64| {
        NSRect::new(NSPoint::new(x, height - y - tall), NSSize::new(width, tall))
    };
    let bar = NSRect::new(
        NSPoint::new(below.origin.x, below.origin.y + below.size.height),
        NSSize::new(
            below.size.width,
            (height - below.origin.y - below.size.height).max(0.0),
        ),
    );
    let mut rooms = vec![(below, pointer)];
    let mut held = vec![below];
    for part in titlebar {
        let rect = flipped(
            part.origin.x,
            part.origin.y,
            part.size.width,
            part.size.height,
        );
        let Some(rect) = intersection(rect, bar) else {
            continue;
        };
        for piece in without(rect, &held) {
            rooms.push((piece, PointerShape::Arrow));
            held.push(piece);
        }
    }
    let mut rects = Vec::new();
    let mut taken: Vec<NSRect> = Vec::new();
    for area in areas {
        let rect = flipped(
            area.origin.x,
            area.origin.y,
            area.size.width,
            area.size.height,
        );
        for &(room, _) in &rooms {
            let Some(rect) = intersection(rect, room) else {
                continue;
            };
            rects.extend(
                without(rect, &taken)
                    .into_iter()
                    .map(|piece| (piece, area.shape)),
            );
            taken.push(rect);
        }
    }
    for (room, shape) in rooms {
        rects.extend(
            without(room, &taken)
                .into_iter()
                .map(|piece| (piece, shape)),
        );
    }
    rects
}

/// The shape of the rectangle of `rects` that holds `at`, of the view's
/// coordinates, or the arrow of none: out of the view, the pointer over the
/// desktop or another window.
fn shape_at(rects: &[(NSRect, PointerShape)], at: NSPoint) -> PointerShape {
    rects
        .iter()
        .find(|(rect, _)| {
            (rect.origin.x..rect.origin.x + rect.size.width).contains(&at.x)
                && (rect.origin.y..rect.origin.y + rect.size.height).contains(&at.y)
        })
        .map_or(PointerShape::Arrow, |&(_, shape)| shape)
}

/// Where `a` and `b` overlap, if they do.
fn intersection(a: NSRect, b: NSRect) -> Option<NSRect> {
    let left = a.origin.x.max(b.origin.x);
    let bottom = a.origin.y.max(b.origin.y);
    let right = (a.origin.x + a.size.width).min(b.origin.x + b.size.width);
    let top = (a.origin.y + a.size.height).min(b.origin.y + b.size.height);
    (left < right && bottom < top).then(|| {
        NSRect::new(
            NSPoint::new(left, bottom),
            NSSize::new(right - left, top - bottom),
        )
    })
}

/// The parts of `rect` outside each of `holes`: rectangles that do not
/// overlap.
fn without(rect: NSRect, holes: &[NSRect]) -> Vec<NSRect> {
    let mut pieces = vec![rect];
    for &hole in holes {
        pieces = pieces
            .into_iter()
            .flat_map(|piece| {
                let Some(cut) = intersection(piece, hole) else {
                    return vec![piece];
                };
                let (left, bottom) = (piece.origin.x, piece.origin.y);
                let (right, top) = (left + piece.size.width, bottom + piece.size.height);
                let (cut_right, cut_top) = (
                    cut.origin.x + cut.size.width,
                    cut.origin.y + cut.size.height,
                );
                let band = |x0: f64, x1: f64| {
                    NSRect::new(
                        NSPoint::new(x0, cut.origin.y),
                        NSSize::new(x1 - x0, cut.size.height),
                    )
                };
                // Below the cut and above it, the piece's width; at its
                // sides, the cut's height.
                [
                    NSRect::new(
                        NSPoint::new(left, bottom),
                        NSSize::new(piece.size.width, cut.origin.y - bottom),
                    ),
                    NSRect::new(
                        NSPoint::new(left, cut_top),
                        NSSize::new(piece.size.width, top - cut_top),
                    ),
                    band(left, cut.origin.x),
                    band(cut_right, right),
                ]
                .into_iter()
                .filter(|part| part.size.width > 0.0 && part.size.height > 0.0)
                .collect()
            })
            .collect();
    }
    pieces
}

/// Tells the accessibility of `window`'s content view that the window took
/// the keyboard's focus, or lost it.
fn access_focused_of(window: &NSWindow, focused: bool) {
    if let Some(view) = window
        .contentView()
        .and_then(|view| view.downcast::<ContentView>().ok())
    {
        view.access(|access| access.focused(focused));
    }
}

/// Makes the tracking areas of `window`'s content view anew, at their places
/// from its top as its height now puts them.
fn track_moves_of(window: &NSWindow) {
    if let Some(view) = window
        .contentView()
        .and_then(|view| view.downcast::<ContentView>().ok())
    {
        view.track_moves();
    }
}

/// Tells the input method of `window`'s content view that the text's place
/// on the screen changed, as [`ContentView::invalidate_text_area`] does.
fn invalidate_text_area_of(window: &NSWindow) {
    if let Some(view) = window
        .contentView()
        .and_then(|view| view.downcast::<ContentView>().ok())
    {
        view.invalidate_text_area();
    }
}

/// How far from its press the pointer can be for a force click, in points:
/// what a finger that pushes harder moves it by.
const FORCE_CLICK_STAYS: f64 = 4.0;

/// Whether a harder press is a force click, as the system's settings say,
/// in Trackpad: it is unless they turn it off.
fn takes_force_clicks() -> bool {
    let defaults = NSUserDefaults::standardUserDefaults();
    let key = NSString::from_str("com.apple.trackpad.forceClick");
    defaults.objectForKey(&key).is_none() || defaults.boolForKey(&key)
}

/// What a double click on a window's titlebar does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BarDoubleClick {
    Zoom,
    Minimize,
    Nothing,
}

/// What a double click on a window's titlebar does, as the system's
/// settings say, in Desktop & Dock: zoom by default, and for Fill, which
/// tiles a window where the public calls only zoom it; minimize; or
/// nothing.
fn bar_double_click() -> BarDoubleClick {
    let defaults = NSUserDefaults::standardUserDefaults();
    let action = defaults
        .stringForKey(&NSString::from_str("AppleActionOnDoubleClick"))
        .map(|action| action.to_string());
    let minimize = defaults.boolForKey(&NSString::from_str("AppleMiniaturizeOnDoubleClick"));
    double_click_of(action.as_deref(), minimize)
}

/// The double click of the settings' `action`, or, without one, of the
/// older setting of minimizing.
fn double_click_of(action: Option<&str>, minimize: bool) -> BarDoubleClick {
    match action {
        Some("Minimize") => BarDoubleClick::Minimize,
        Some("None") => BarDoubleClick::Nothing,
        Some(_) => BarDoubleClick::Zoom,
        None if minimize => BarDoubleClick::Minimize,
        None => BarDoubleClick::Zoom,
    }
}

/// The window that a window's notification is about.
fn window_of(notification: &NSNotification) -> Option<Retained<NSWindow>> {
    notification.object()?.downcast::<NSWindow>().ok()
}

/// AppKit's cursor of `shape`.
fn ns_cursor(shape: PointerShape) -> Retained<NSCursor> {
    match shape {
        PointerShape::Arrow => NSCursor::arrowCursor(),
        PointerShape::Text => NSCursor::IBeamCursor(),
        PointerShape::PointingHand => NSCursor::pointingHandCursor(),
        PointerShape::ResizeColumn => NSCursor::columnResizeCursor(),
        PointerShape::ResizeRow => NSCursor::rowResizeCursor(),
        PointerShape::ResizeFrame(edge) => {
            use lokyr_platform_core::FrameEdge;
            use objc2_app_kit::{NSCursorFrameResizeDirections, NSCursorFrameResizePosition};
            let position = match edge {
                FrameEdge::Top => NSCursorFrameResizePosition::Top,
                FrameEdge::Left => NSCursorFrameResizePosition::Left,
                FrameEdge::Bottom => NSCursorFrameResizePosition::Bottom,
                FrameEdge::Right => NSCursorFrameResizePosition::Right,
                FrameEdge::TopLeft => NSCursorFrameResizePosition::TopLeft,
                FrameEdge::TopRight => NSCursorFrameResizePosition::TopRight,
                FrameEdge::BottomLeft => NSCursorFrameResizePosition::BottomLeft,
                FrameEdge::BottomRight => NSCursorFrameResizePosition::BottomRight,
            };
            NSCursor::frameResizeCursorFromPosition_inDirections(
                position,
                NSCursorFrameResizeDirections::All,
            )
        }
    }
}

/// Whether `event` is a key that a text field edits with, which a menu's key
/// equivalent may name: an arrow, Home, End, Delete or Forward Delete, by
/// their virtual key codes, whatever its modifiers.
fn edits_text_key(event: &NSEvent) -> bool {
    // ← → ↓ ↑, Home, End, Delete and Forward Delete.
    matches!(event.keyCode(), 123..=126 | 115 | 119 | 51 | 117)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cursor_s_rects_of_areas_overlap_none() {
        let rect = |x, y, w, h| NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
        let area = |x, y, w, h, shape| PointerArea {
            origin: Point { x, y },
            size: Size {
                width: w,
                height: h,
            },
            shape,
        };
        // A view of 100 by 50 points, its content below a bar of 10; a
        // notice's bar across its top, of the arrow, and its close at the
        // right, of the hand, over it.
        let below = rect(0.0, 0.0, 100.0, 40.0);
        let areas = [
            area(90.0, 10.0, 10.0, 8.0, PointerShape::PointingHand),
            area(0.0, 10.0, 100.0, 8.0, PointerShape::Arrow),
        ];
        let rects = cursor_rects((below, &[]), 50.0, &areas, PointerShape::Text);
        assert_eq!(
            rects,
            [
                (rect(90.0, 32.0, 10.0, 8.0), PointerShape::PointingHand),
                (rect(0.0, 32.0, 90.0, 8.0), PointerShape::Arrow),
                (rect(0.0, 0.0, 100.0, 32.0), PointerShape::Text),
            ]
        );
        // The shape where a held pointer is let go: of the rectangle that
        // holds it, at once, or the arrow out of the view.
        let point = |x, y| NSPoint::new(x, y);
        assert_eq!(
            shape_at(&rects, point(95.0, 35.0)),
            PointerShape::PointingHand
        );
        assert_eq!(shape_at(&rects, point(10.0, 35.0)), PointerShape::Arrow);
        assert_eq!(shape_at(&rects, point(10.0, 10.0)), PointerShape::Text);
        for out in [point(150.0, 10.0), point(10.0, -5.0), point(10.0, 45.0)] {
            assert_eq!(shape_at(&rects, out), PointerShape::Arrow, "{out:?}");
        }
        // Without areas, the content alone; an area outside it, nothing.
        let outside = [area(0.0, 0.0, 100.0, 5.0, PointerShape::Arrow)];
        assert_eq!(
            cursor_rects((below, &[]), 50.0, &outside, PointerShape::Arrow),
            [(below, PointerShape::Arrow)]
        );
        // A part of the titlebar that is the content's, of the arrow but
        // under an area of the content's, as the panes' beside a sidebar,
        // and within the titlebar alone.
        let part = ContentRect {
            origin: Point { x: 20.0, y: 0.0 },
            size: Size {
                width: 80.0,
                height: 20.0,
            },
        };
        let beside = [area(50.0, 0.0, 50.0, 10.0, PointerShape::Text)];
        assert_eq!(
            cursor_rects((below, &[part]), 50.0, &beside, PointerShape::Text),
            [
                (rect(50.0, 40.0, 50.0, 10.0), PointerShape::Text),
                (below, PointerShape::Text),
                (rect(20.0, 40.0, 30.0, 10.0), PointerShape::Arrow),
            ]
        );
        // A hole in the middle leaves four parts.
        assert_eq!(
            without(rect(0.0, 0.0, 10.0, 10.0), &[rect(4.0, 4.0, 2.0, 2.0)]).len(),
            4
        );
    }

    #[test]
    fn a_double_click_on_the_bar_does_as_the_settings_say() {
        for (action, minimize, wanted) in [
            (None, false, BarDoubleClick::Zoom),
            (Some("Maximize"), false, BarDoubleClick::Zoom),
            (Some("Fill"), false, BarDoubleClick::Zoom),
            (Some("Minimize"), false, BarDoubleClick::Minimize),
            (Some("None"), true, BarDoubleClick::Nothing),
            // The older setting, without the newer one.
            (None, true, BarDoubleClick::Minimize),
        ] {
            assert_eq!(double_click_of(action, minimize), wanted, "{action:?}");
        }
    }

    #[test]
    fn a_gesture_s_phases_become_the_scroll_s() {
        let phase = |flags: usize| scroll_phase(NSEventPhase(flags));
        assert_eq!(phase(NSEventPhase::MayBegin.0), Some(ScrollPhase::Started));
        assert_eq!(phase(NSEventPhase::Began.0), Some(ScrollPhase::Started));
        assert_eq!(phase(NSEventPhase::Changed.0), Some(ScrollPhase::Moved));
        assert_eq!(phase(NSEventPhase::Stationary.0), Some(ScrollPhase::Moved));
        assert_eq!(phase(NSEventPhase::Ended.0), Some(ScrollPhase::Ended));
        assert_eq!(phase(NSEventPhase::Cancelled.0), Some(ScrollPhase::Ended));
        // A wheel's step has none.
        assert_eq!(phase(NSEventPhase::None.0), None);
    }
}
