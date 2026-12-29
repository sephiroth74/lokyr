//! The [`Platform`] that the app's handler talks to.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant, SystemTime};

use lokyr_platform_core::{
    AboutPanel, Alert, AlertId, AppEvent, Appearance, Awake, Backdrop, ContentRect, ContextMenu,
    DoubleTaps, DragAnswer, DragImage, DragMotion, DragOut, Error, Fill, GlobalKey, Layer,
    LayerPlace, MainMenu, MenuItem, MenuRole, Modifier, Pixels, Platform, Point, PointerArea,
    PointerShape, PopUpButton, PreviewFile, QuickPlace, SavePanelId, ScreenPoint, ScreenRect,
    Scrollers, Shortcut, Size, Sweep, Target, TimerId, Titlebar, Trail, Usage, Waker,
    WindowAttributes, WindowEvent, WindowHandle, WindowId, WindowSize,
};
use objc2::rc::Retained;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{
    NSAlert, NSAppearanceCustomization, NSApplication, NSBeep, NSEvent, NSEventModifierFlags,
    NSEventType, NSImage, NSMenu, NSPasteboard, NSPasteboardTypePNG, NSPasteboardTypeString,
    NSPopUpButtonCell, NSRequestUserAttentionType, NSSavePanel, NSScreen, NSView, NSWindow,
};
use objc2_foundation::{NSData, NSLocale, NSPoint, NSRect, NSSize, NSString, NSTimer};
use raw_window_handle::{AppKitWindowHandle, RawWindowHandle};

use crate::awake::KeptAwake;
use crate::drag_image;
use crate::full_screen::{Deferral, Waiting};
use crate::global_keys::GlobalKeys;
use crate::menu::MenuTarget;
use crate::notify::Notifier;
use crate::save;
use crate::secure::SecureInput;
use crate::shared::{Pending, Shared};
use crate::updates::Updates;
use crate::window::Window;
use crate::{alert, appearance, definition, menu, open, screens, timer};

/// An alert that is open.
struct OpenAlert {
    alert: Retained<NSAlert>,
    window: Option<WindowId>,
    buttons: usize,
}

/// A context menu that waits for its turn to open, or is open.
struct OpenMenu {
    window: WindowId,
    position: Point,
    menu: Retained<NSMenu>,
    /// The target of its items, which they do not retain.
    _target: Retained<MenuTarget>,
    /// Whether it is open, rather than waiting.
    open: bool,
    /// The pop-up button that it opens from, if it does, and the index of
    /// its item chosen, if one is.
    pop_up: Option<(PopUpButton, Option<isize>)>,
}

/// Where a context menu opens over its window's view.
pub(crate) enum MenuPlace {
    /// At the point, its top left corner there.
    At(NSPoint),
    /// Over the pop-up button of the rectangle, as its cell opens it.
    PopUp(Retained<NSPopUpButtonCell>, NSRect),
}

/// The platform of a running application.
pub(crate) struct Backend {
    mtm: MainThreadMarker,
    shared: Weak<Shared>,
    waker: Waker,
    windows: BTreeMap<WindowId, Window>,
    alerts: HashMap<AlertId, OpenAlert>,
    /// The save panels that are open, and the open panels of a folder,
    /// each of its window: none of a window not there, whose end is queued
    /// already.
    save_panels: HashMap<SavePanelId, Option<(Retained<NSSavePanel>, WindowId)>>,
    /// The timers that have not fired, or whose firing waits its turn.
    timers: HashMap<TimerId, Retained<NSTimer>>,
    /// What the app said of the keyboard, which every window's view reads.
    keyboard: Rc<crate::text_input::Keyboard>,
    /// The target of the main menu's items, which the menu does not retain.
    menu_target: Option<Retained<MenuTarget>>,
    /// The commands whose menu items are dimmed, and those whose items are
    /// ticked, which each menu's target reads.
    disabled: menu::Commands,
    checked: menu::Commands,
    /// The last context menu that the app asked for, until it closes.
    context_menu: Option<OpenMenu>,
    last_id: u64,
    /// Whether the system started the app of its own, as the launch told.
    default_launch: bool,
    quit: bool,
    stopped: bool,
    /// The notifications, once the app shows one: `None` before, and
    /// outside a bundle.
    notifier: Option<Option<Notifier>>,
    /// Whether the app asked for the permission of the Dock's badges, as
    /// it does before its first badge.
    badges_asked: bool,
    /// The secure entry of the keyboard, which turns off as the backend
    /// goes.
    secure: SecureInput,
    /// The power assertion that keeps the Mac awake, as the app asks.
    kept_awake: KeptAwake,
    /// The keys that the app takes from every app, which the system gets
    /// back as the backend goes.
    global_keys: GlobalKeys,
    /// The app's updates, where its bundle has the updater.
    updates: Updates,
    /// The drag's image, while it shows.
    drag_image: Option<drag_image::DragImage>,
    /// The target of the color panel's choices, once it shows.
    color_target: Option<Retained<crate::color_panel::ColorTarget>>,
    /// The windows that leave full screen to hide, as their session hides,
    /// and what waits for them: the windows to show, to bring forward and
    /// to open, of the session that shows, which the system would show in
    /// full screen too while one of the app's is; and the watchdog of the
    /// exits that never end.
    full_screen: Deferral,
    full_screen_watchdog: Option<Retained<NSTimer>>,
    /// The automation's requests that wait for the app's answers, by their
    /// ids: what gives each answer back to its script or shortcut.
    automation_replies: HashMap<u64, AutomationReply>,
}

/// What gives an automation's answer back to the script or the shortcut
/// that asked, once.
pub(crate) type AutomationReply = Box<dyn FnOnce(lokyr_platform_core::automation::Answer)>;

impl Backend {
    /// Closes the system's preview if `window`, which goes or hides, asked
    /// for what it shows.
    fn close_preview_of(&self, window: WindowId) {
        if let Some(shared) = self.shared.upgrade()
            && let Some(preview) = shared.preview()
        {
            preview.close_of(window);
        }
    }

    /// The application ends: its preview closes, and what it showed of its
    /// own goes, as nothing is dropped where the system ends the process.
    fn end(&mut self) {
        self.quit = true;
        if let Some(shared) = self.shared.upgrade()
            && let Some(preview) = shared.preview()
        {
            preview.leave();
        }
    }

    pub(crate) fn new(mtm: MainThreadMarker, shared: Weak<Shared>, waker: Waker) -> Self {
        Self {
            mtm,
            shared: shared.clone(),
            waker,
            windows: BTreeMap::new(),
            alerts: HashMap::new(),
            save_panels: HashMap::new(),
            timers: HashMap::new(),
            keyboard: Rc::default(),
            menu_target: None,
            disabled: Rc::default(),
            checked: Rc::default(),
            context_menu: None,
            last_id: 0,
            default_launch: true,
            quit: false,
            stopped: false,
            notifier: None,
            badges_asked: false,
            secure: SecureInput::default(),
            kept_awake: KeptAwake::default(),
            global_keys: GlobalKeys::new(shared),
            updates: Updates::default(),
            drag_image: None,
            color_target: None,
            full_screen: Deferral::default(),
            full_screen_watchdog: None,
            automation_replies: HashMap::new(),
        }
    }

    /// `window`, which left full screen to hide, hid: once none is left,
    /// what waited for them runs, in its order.
    /// Posts the launch's end to the application on the run loop's next
    /// turn, once this one has committed the first windows to the window
    /// server, so that what no first window needs comes after they show.
    pub(crate) fn post_launched(&self) {
        let _ = timer::start_posting(self.shared.clone(), std::time::Instant::now(), || {
            Pending::Launched
        });
    }

    pub(crate) fn left_full_screen(&mut self, window: WindowId) {
        let waiting = self.full_screen.left(window);
        self.run_after_full_screen(waiting);
    }

    /// Hides the windows whose exits from full screen never ended, as
    /// AppKit ignores a toggle during a transition, of their own, and runs
    /// what waited for them.
    pub(crate) fn full_screen_overdue(&mut self) {
        self.full_screen_watchdog = None;
        for window in self.full_screen.overdue(Instant::now()) {
            if let Some(open) = self.windows.get(&window) {
                open.force_hidden();
            }
            let waiting = self.full_screen.left(window);
            self.run_after_full_screen(waiting);
        }
        self.watch_full_screen();
    }

    /// Runs `waiting`, what waited for the windows that left full screen.
    fn run_after_full_screen(&mut self, waiting: Vec<(WindowId, Waiting)>) {
        for (window, what) in waiting {
            match what {
                Waiting::Show => self.set_window_hidden(window, false),
                Waiting::Focus => self.focus_window(window),
            }
        }
        self.watch_full_screen();
    }

    /// Starts the watchdog of the first exit to be overdue, or stops it of
    /// none left.
    fn watch_full_screen(&mut self) {
        if let Some(watchdog) = self.full_screen_watchdog.take() {
            watchdog.invalidate();
        }
        if let Some(due) = self.full_screen.next_due() {
            self.full_screen_watchdog =
                Some(timer::start_posting(self.shared.clone(), due, || {
                    Pending::FullScreenOverdue
                }));
        }
    }

    pub(crate) fn has_window(&self, window: WindowId) -> bool {
        self.windows.contains_key(&window)
    }

    /// The alert `alert`, if it is open.
    pub(crate) fn alert(&self, alert: AlertId) -> Option<Retained<NSAlert>> {
        self.alerts.get(&alert).map(|open| open.alert.clone())
    }

    /// Forgets the alert `alert`, which closed, and returns how many
    /// buttons it had, whether its checkbox was ticked, and its field's
    /// text; `None` if it was not open.
    pub(crate) fn take_alert(&mut self, alert: AlertId) -> Option<(usize, bool, Option<String>)> {
        self.alerts.remove(&alert).map(|open| {
            (
                open.buttons,
                alert::suppressed(&open.alert),
                alert::text(&open.alert),
            )
        })
    }

    /// Forgets the save panel `panel`, which closed, and returns whether it
    /// was open: one that the app withdrew is not.
    pub(crate) fn take_save_panel(&mut self, panel: SavePanelId) -> bool {
        self.save_panels.remove(&panel).is_some()
    }

    /// Forgets the timer `timer`, which fired, and returns whether it was
    /// running: one that the app cancelled is not.
    pub(crate) fn take_timer(&mut self, timer: TimerId) -> bool {
        self.timers.remove(&timer).is_some()
    }

    /// Ends the application now, without waiting for the app: its handler
    /// panicked.
    pub(crate) fn quit_now(&mut self) {
        self.end();
    }

    /// Notes whether the system started the app of its own.
    pub(crate) fn set_default_launch(&mut self, default: bool) {
        self.default_launch = default;
    }

    /// Asks whether the app is the default terminal, out of the start's
    /// way, which an event tells once the system answered.
    pub(crate) fn look_at_default_terminal(&self) {
        crate::default_terminal::look(self.waker.clone());
    }

    /// Whether the app has quit.
    pub(crate) fn has_quit(&self) -> bool {
        self.quit
    }

    /// `window` shows again: the frame that it asked for while it did not,
    /// if one.
    pub(crate) fn request_held_frame(&self, window: WindowId) {
        if let Some(open) = self.windows.get(&window)
            && open.request_held_frame()
            && let Some(shared) = self.shared.upgrade()
        {
            shared.enqueue(Pending::Window(window, WindowEvent::Frame));
        }
    }

    /// Tells the window's pacer that its frame came.
    pub(crate) fn frame_delivered(&self, window: WindowId) {
        if let Some(window) = self.windows.get(&window) {
            window.frame_delivered();
        }
    }

    /// Ends the loop of the alert without a window that runs.
    pub(crate) fn abort_modal(&self) {
        NSApplication::sharedApplication(self.mtm).abortModal();
    }

    pub(crate) fn is_stopped(&self) -> bool {
        self.stopped
    }

    /// Answers the system's request to quit, which AppKit waits for: with
    /// `quit`, AppKit ends the process.
    pub(crate) fn answer_termination(&self, quit: bool) {
        NSApplication::sharedApplication(self.mtm).replyToApplicationShouldTerminate(quit);
    }

    /// The context menu that waits for its turn, now open, with the view
    /// that it opens over and where in the view: `None` when none waits, or
    /// when its window closed meanwhile.
    pub(crate) fn open_context_menu(
        &mut self,
    ) -> Option<(Retained<NSMenu>, Retained<NSView>, MenuPlace, WindowId)> {
        let waiting = self.context_menu.as_mut().filter(|waiting| !waiting.open)?;
        let Some(window) = self.windows.get(&waiting.window) else {
            self.context_menu = None;
            return None;
        };
        waiting.open = true;
        let view = window.view();
        // The view's origin is its bottom left corner.
        let height = view.bounds().size.height;
        let place = match &waiting.pop_up {
            None => MenuPlace::At(NSPoint::new(
                waiting.position.x,
                height - waiting.position.y,
            )),
            Some((button, chosen)) => MenuPlace::PopUp(
                menu::pop_up_cell(self.mtm, &waiting.menu, (button, *chosen)),
                NSRect::new(
                    NSPoint::new(
                        waiting.position.x,
                        height - waiting.position.y - button.height,
                    ),
                    NSSize::new(button.width, button.height),
                ),
            ),
        };
        Some((waiting.menu.clone(), view, place, waiting.window))
    }

    /// Forgets the context menu that was open, which closed; one that the
    /// app asked for meanwhile waits for its turn.
    pub(crate) fn context_menu_closed(&mut self) {
        if self.context_menu.as_ref().is_some_and(|menu| menu.open) {
            self.context_menu = None;
        }
    }

    /// Closes the context menu that is open, if one is, and forgets it.
    fn cancel_context_menu(&mut self) {
        if let Some(menu) = self.context_menu.take().filter(|menu| menu.open) {
            menu.menu.cancelTrackingWithoutAnimation();
        }
    }

    /// Forgets the context menu that waits to open, if one does, whose
    /// closing its window then hears, as it never opened; one that is
    /// open stays, whose loop tells its own closing.
    fn drop_waiting_context_menu(&mut self) {
        if let Some(waiting) = self.context_menu.take_if(|menu| !menu.open)
            && let Some(shared) = self.shared.upgrade()
        {
            shared.enqueue(Pending::Window(
                waiting.window,
                WindowEvent::ContextMenuClosed,
            ));
        }
    }

    /// Stops the application's loop, which makes `run` return.
    pub(crate) fn stop(&mut self) {
        self.stopped = true;
        // The loop goes on once the menu's own loop has returned.
        self.cancel_context_menu();
        let app = NSApplication::sharedApplication(self.mtm);
        app.stop(None);
        // The loop stops once it has handled an event: this one.
        let event = NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
            NSEventType::ApplicationDefined,
            NSPoint::ZERO,
            NSEventModifierFlags::empty(),
            0.0,
            0,
            None,
            0,
            0,
            0,
        );
        if let Some(event) = event {
            app.postEvent_atStart(&event, true);
        }
    }

    /// Takes every window and alert, once the application has ended, for
    /// the caller to close the windows, and stops the timers.
    pub(crate) fn take_windows(&mut self) -> Vec<Window> {
        self.alerts.clear();
        for (_, timer) in self.timers.drain() {
            timer.invalidate();
        }
        std::mem::take(&mut self.windows).into_values().collect()
    }

    /// Keeps `reply` of an automation's request until the app answers it:
    /// the request's id.
    pub(crate) fn wait_automation(&mut self, reply: AutomationReply) -> u64 {
        let id = self.next_id();
        self.automation_replies.insert(id, reply);
        id
    }

    fn next_id(&mut self) -> u64 {
        self.last_id += 1;
        self.last_id
    }

    /// Opens the open panel of a folder on `window`, or of a file of the
    /// extensions `files` where given, which shows `start` first, of
    /// `message` over it.
    fn show_open_panel(
        &mut self,
        window: WindowId,
        (files, start, message): (Option<&[String]>, Option<&std::path::Path>, &str),
    ) -> SavePanelId {
        let id = SavePanelId::new(self.next_id());
        match self.windows.get(&window) {
            Some(shown) => {
                let panel = crate::open_panel::begin_one(
                    self.mtm,
                    shown.ns_window(),
                    (files, start, message),
                    self.shared.clone(),
                    id,
                );
                self.save_panels.insert(id, Some((panel, window)));
            }
            // Of a window not there, a panel that the user never saw.
            None => {
                self.save_panels.insert(id, None);
                if let Some(shared) = self.shared.upgrade() {
                    shared.enqueue(Pending::App(AppEvent::SavePanelClosed {
                        panel: id,
                        path: None,
                    }));
                }
            }
        }
        id
    }
}

impl Platform for Backend {
    fn waker(&self) -> Waker {
        self.waker.clone()
    }

    fn quit(&mut self) {
        self.end();
    }

    fn refuse_quit(&mut self) {
        if self
            .shared
            .upgrade()
            .is_some_and(|shared| shared.end_terminating())
        {
            self.answer_termination(false);
        }
    }

    fn appearance(&self) -> Appearance {
        appearance::current(self.mtm)
    }

    fn reduce_motion(&self) -> bool {
        objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
    }

    fn scrollers(&self) -> Scrollers {
        // AppKit reads the preferences at each call, cheaply.
        let defaults = objc2_foundation::NSUserDefaults::standardUserDefaults();
        Scrollers {
            overlay: objc2_app_kit::NSScroller::preferredScrollerStyle(self.mtm)
                == objc2_app_kit::NSScrollerStyle::Overlay,
            jump_to_spot: defaults.boolForKey(&objc2_foundation::NSString::from_str(
                "AppleScrollerPagingBehavior",
            )),
        }
    }

    fn default_launch(&self) -> bool {
        self.default_launch
    }

    fn downloaded(&self, path: &Path) -> bool {
        downloaded(path)
    }

    fn quarantine(&self) -> lokyr_platform_core::Quarantine {
        quarantine
    }

    fn is_default_terminal(&self) -> bool {
        crate::default_terminal::known()
    }

    fn make_default_terminal(&mut self) -> bool {
        crate::default_terminal::make_default(self.waker.clone())
    }

    fn link_tools(&mut self, links: Vec<lokyr_platform_core::ToolLink>, reason: &str) {
        crate::tools::link(links, reason.to_owned(), self.waker.clone());
    }

    fn is_temporary_place(&self, path: &std::path::Path) -> bool {
        crate::tools::is_temporary(path)
    }

    fn keeps_windows(&self) -> bool {
        // "Close windows when quitting an application" off, in the global
        // domain, which the standard defaults search; read at each call.
        objc2_foundation::NSUserDefaults::standardUserDefaults().boolForKey(
            &objc2_foundation::NSString::from_str("NSQuitAlwaysKeepsWindows"),
        )
    }

    fn keyboard_navigation(&self) -> bool {
        // AppKit reads the preference at each call, cheaply, and tells no
        // change of it.
        NSApplication::sharedApplication(self.mtm).isFullKeyboardAccessEnabled()
    }

    fn set_appearance(&mut self, appearance: Option<Appearance>) {
        appearance::set(self.mtm, appearance);
    }

    fn screen_scale(&self) -> f64 {
        NSScreen::mainScreen(self.mtm).map_or(1.0, |screen| screen.backingScaleFactor())
    }

    fn screen_room(&self) -> Option<Size> {
        let visible = NSScreen::mainScreen(self.mtm)?.visibleFrame().size;
        let bar = crate::window::under_bar(NSSize::new(0.0, 0.0), self.mtm).height;
        Some(Size {
            width: visible.width,
            height: (visible.height - bar).max(0.0),
        })
    }

    fn usage(&self) -> Option<Usage> {
        let pid = libc::pid_t::try_from(std::process::id()).ok()?;
        // SAFETY: the struct is plain data, which zeros make valid.
        let mut info: libc::rusage_info_v4 = unsafe { std::mem::zeroed() };
        // SAFETY: `proc_pid_rusage` fills in the struct of the flavor that
        // it is asked for, `rusage_info_v4`, which `info` is.
        let status =
            unsafe { libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V4, (&raw mut info).cast()) };
        (status == 0).then_some(Usage {
            idle_wakeups: info.ri_pkg_idle_wkups,
            interrupt_wakeups: info.ri_interrupt_wkups,
            footprint: info.ri_phys_footprint,
        })
    }

    fn process_started(&self) -> Option<SystemTime> {
        let pid = libc::pid_t::try_from(std::process::id()).ok()?;
        // SAFETY: the struct is plain data, which zeros make valid.
        let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
        let size = i32::try_from(size_of::<libc::proc_bsdinfo>()).ok()?;
        // SAFETY: `proc_pidinfo` fills in at most `size` bytes of the
        // flavor's struct, `proc_bsdinfo`, which `info` is.
        let written = unsafe {
            libc::proc_pidinfo(pid, libc::PROC_PIDTBSDINFO, 0, (&raw mut info).cast(), size)
        };
        (written == size).then(|| {
            SystemTime::UNIX_EPOCH
                + Duration::from_secs(info.pbi_start_tvsec)
                + Duration::from_micros(info.pbi_start_tvusec)
        })
    }

    fn post_key(&mut self, window: WindowId, code: lokyr_platform_core::KeyCode, text: &str) {
        let Some(window) = self.windows.get(&window) else {
            return;
        };
        let Some(code) = crate::keys::virtual_code(code) else {
            return;
        };
        let app = NSApplication::sharedApplication(self.mtm);
        let number = window.ns_window().windowNumber();
        let characters = NSString::from_str(text);
        for kind in [NSEventType::KeyDown, NSEventType::KeyUp] {
            let event = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
                kind,
                NSPoint::ZERO,
                NSEventModifierFlags::empty(),
                objc2_quartz_core::CACurrentMediaTime(),
                number,
                None,
                &characters,
                &characters,
                false,
                code,
            );
            if let Some(event) = event {
                app.postEvent_atStart(&event, false);
            }
        }
        // The main run loop takes the keys at once, as a key of the
        // keyboard's wakes it, where a posted event waits for its next wake.
        if let Some(main) = objc2_core_foundation::CFRunLoop::main() {
            main.wake_up();
        }
    }

    fn locales(&self) -> Vec<String> {
        let current = NSLocale::currentLocale();
        // A language without a region takes the system's.
        let region = current.regionCode();
        let named = |locale: &NSLocale| {
            let region = locale.regionCode().or_else(|| region.clone())?;
            Some(format!("{}_{region}", locale.languageCode()))
        };
        let preferred = NSLocale::preferredLanguages();
        let others = (0..preferred.count())
            .map(|at| NSLocale::localeWithLocaleIdentifier(&preferred.objectAtIndex(at)));
        let mut locales: Vec<String> = Vec::new();
        for locale in std::iter::once(current.clone()).chain(others) {
            if let Some(name) = named(&locale)
                && !locales.contains(&name)
            {
                locales.push(name);
            }
        }
        locales
    }

    fn create_window(&mut self, attributes: &WindowAttributes) -> Result<WindowId, Error> {
        let id = WindowId::new(self.next_id());
        let window = Window::new(
            self.mtm,
            self.shared.clone(),
            id,
            attributes,
            Rc::clone(&self.keyboard),
        );
        // Down and to the right of the window with the focus, else of the
        // front one, as that of a sheet, which has the focus, or any while
        // the app is not active, as the system cascades windows; centred
        // without one.
        // A quick window is none of them.
        let ordered = NSApplication::sharedApplication(self.mtm).orderedWindows();
        let front = (0..ordered.count()).find_map(|index| {
            let ns_window = ordered.objectAtIndex(index);
            self.windows
                .values()
                .find(|window| !window.is_quick() && std::ptr::eq(window.ns_window(), &*ns_window))
        });
        let after = self
            .windows
            .values()
            .find(|window| !window.is_quick() && window.is_focused())
            .or(front)
            .map(|window| window.ns_window().frame());
        if !window.is_restored() {
            window.place(after);
        }
        // Once placed, so that its own placing keeps nothing.
        window.set_remember(attributes.remember);
        // The window is in the map before it takes the focus, whose event
        // follows this call; after the windows that leave full screen to
        // hide, as the system would open it in full screen too.
        self.windows.insert(id, window);
        if self.full_screen.holds() {
            self.full_screen.wait(id, Waiting::Focus);
        } else {
            self.windows[&id].show();
        }
        Ok(id)
    }

    fn create_quick_window(&mut self, title: &str) -> Result<WindowId, Error> {
        let id = WindowId::new(self.next_id());
        let window = Window::new_quick(
            self.mtm,
            self.shared.clone(),
            id,
            title,
            Rc::clone(&self.keyboard),
        );
        self.windows.insert(id, window);
        Ok(id)
    }

    fn show_quick_window(&mut self, window: WindowId, place: Option<&QuickPlace>) {
        // The preview gives the keyboard back before the window hides, which
        // gives it back to the app that had it.
        if place.is_none() {
            self.close_preview_of(window);
        }
        if let Some(window) = self.windows.get(&window) {
            window.show_quick(place);
        }
    }

    fn set_global_keys(&mut self, keys: &[GlobalKey]) -> Vec<usize> {
        self.global_keys.set(keys)
    }

    fn watch_double_taps(&mut self, modifiers: &[Modifier]) -> DoubleTaps {
        crate::double_taps::set(modifiers, self.waker.clone())
    }

    fn close_window(&mut self, window: WindowId) {
        let Some(closing) = self.windows.remove(&window) else {
            return;
        };
        self.close_preview_of(window);
        // One that left full screen to hide waits for nothing more, nor
        // does anything wait for it.
        let waiting = self.full_screen.closed(window);
        self.run_after_full_screen(waiting);
        // An alert on the window closes with it, unanswered, and so does
        // its context menu.
        self.alerts.retain(|_, open| open.window != Some(window));
        if self
            .context_menu
            .as_ref()
            .is_some_and(|menu| menu.window == window)
        {
            self.cancel_context_menu();
        }
        closing.close();
    }

    fn set_title(&mut self, window: WindowId, title: &str) {
        if let Some(window) = self.windows.get(&window) {
            window.set_title(title);
        }
    }

    fn set_window_remember(&mut self, window: WindowId, remember: bool) {
        if let Some(window) = self.windows.get(&window) {
            window.set_remember(remember);
        }
    }

    fn window_size(&self, window: WindowId) -> Option<WindowSize> {
        self.windows.get(&window).map(Window::size)
    }

    fn window_scale(&self, window: WindowId) -> Option<f64> {
        self.windows.get(&window).map(Window::scale)
    }

    fn refresh_interval(&self, window: WindowId) -> Option<Duration> {
        self.windows.get(&window).map(Window::refresh_interval)
    }

    fn screen_headroom(&self, window: WindowId) -> f32 {
        self.windows
            .get(&window)
            .map_or(1.0, Window::screen_headroom)
    }

    fn window_handle(&self, window: WindowId) -> Option<WindowHandle<'_>> {
        let view = self.windows.get(&window)?.view_address();
        let raw = RawWindowHandle::AppKit(AppKitWindowHandle::new(view));
        // SAFETY: the view is the window's content view, which lives as long
        // as the window, and no window closes while the backend is borrowed.
        Some(unsafe { WindowHandle::borrow_raw(raw) })
    }

    fn layer_handle(&self, window: WindowId, layer: Layer) -> Option<WindowHandle<'_>> {
        let view = self.windows.get(&window)?.layer_address(layer);
        let raw = RawWindowHandle::AppKit(AppKitWindowHandle::new(view));
        // SAFETY: the view is the window's layer's, which lives as long as
        // the window, and no window closes while the backend is borrowed.
        Some(unsafe { WindowHandle::borrow_raw(raw) })
    }

    fn place_layer(&mut self, window: WindowId, layer: Layer, place: Option<&LayerPlace>) {
        if let Some(window) = self.windows.get(&window) {
            window.place_layer(layer, place);
        }
    }

    fn show_trail(&mut self, window: WindowId, trail: Option<&Trail>) {
        if let Some(window) = self.windows.get(&window) {
            window.show_trail(trail);
        }
    }

    fn request_frame(&mut self, window: WindowId) {
        let Some(open) = self.windows.get(&window) else {
            return;
        };
        if open.request_frame()
            && let Some(shared) = self.shared.upgrade()
        {
            shared.enqueue(Pending::Window(window, WindowEvent::Frame));
        }
    }

    fn request_frame_at(&mut self, window: WindowId, at: Instant) {
        let Some(open) = self.windows.get(&window) else {
            return;
        };
        if open.request_frame_at(at)
            && let Some(shared) = self.shared.upgrade()
        {
            shared.enqueue(Pending::Window(window, WindowEvent::Frame));
        }
    }

    fn focus_window(&mut self, window: WindowId) {
        // It waits for the windows that leave full screen to hide.
        if self.full_screen.holds() {
            self.full_screen.wait(window, Waiting::Focus);
            return;
        }
        // A hidden quick window would take the keys off the screen.
        if let Some(window) = self.windows.get(&window)
            && !window.is_hidden_quick()
        {
            NSApplication::sharedApplication(self.mtm).activate();
            window.show();
        }
    }

    fn pointer_position(&self, window: WindowId) -> Option<Point> {
        self.windows.get(&window).map(Window::pointer)
    }

    fn window_frame(&self, window: WindowId) -> Option<ScreenRect> {
        let open = self.windows.get(&window)?;
        Some(screens::on_screens(
            open.content_on_screen(),
            screens::top(self.mtm),
        ))
    }

    fn windowed_frame(&self, window: WindowId) -> Option<ScreenRect> {
        let open = self.windows.get(&window)?;
        Some(screens::on_screens(
            open.windowed_frame(),
            screens::top(self.mtm),
        ))
    }

    fn set_window_hidden(&mut self, window: WindowId, hidden: bool) {
        // Shown, it waits for the windows that leave full screen to hide;
        // hidden, nothing waits for it any more, its latest wish.
        if hidden {
            self.close_preview_of(window);
            self.full_screen.hidden(window);
        } else if self.full_screen.holds() {
            self.full_screen.wait(window, Waiting::Show);
            return;
        }
        // A quick window hides of its own place.
        if let Some(open) = self.windows.get(&window).filter(|open| !open.is_quick())
            && open.set_hidden(hidden)
            && self.full_screen.starts_leaving(window, Instant::now())
        {
            self.watch_full_screen();
        }
    }

    fn set_window_floating(&mut self, window: WindowId, floating: bool) {
        // A quick window floats of its own place.
        if let Some(open) = self.windows.get(&window).filter(|open| !open.is_quick()) {
            open.set_floating(floating);
        }
    }

    fn set_window_min_size(&mut self, window: WindowId, size: Size) {
        if let Some(open) = self.windows.get(&window) {
            open.set_min_size(size);
        }
    }

    fn set_window_origin(&mut self, window: WindowId, origin: ScreenPoint) {
        if let Some(open) = self.windows.get(&window) {
            open.set_content_origin(origin);
        }
    }

    fn resize_window_by(&mut self, window: WindowId, width: f64, height: f64) {
        if let Some(open) = self.windows.get(&window) {
            open.resize_by(width, height);
        }
    }

    fn window_at(&self, at: ScreenPoint) -> Option<WindowId> {
        let point = screens::point_in_appkit(at, screens::top(self.mtm));
        // The front window that a press there would reach, of any app's:
        // the drag's image, which the pointer goes through, is none.
        let number = NSWindow::windowNumberAtPoint_belowWindowWithWindowNumber(point, 0, self.mtm);
        self.windows
            .iter()
            .find(|(_, open)| {
                let ns_window = open.ns_window();
                ns_window.windowNumber() == number && ns_window.isVisible()
            })
            .map(|(&id, _)| id)
    }

    fn show_drag_image(&mut self, image: DragImage, from: Option<DragMotion>) {
        let top = screens::top(self.mtm);
        let shown = drag_image::Shown {
            frame: screens::in_appkit(image.frame, top),
            part: screens::in_appkit(image.part, top),
            whole: image.whole,
        };
        let from = from.map(|from| drag_motion(from, top));
        match &self.drag_image {
            Some(image) => image.place(shown, from),
            None => self.drag_image = Some(drag_image::DragImage::new(self.mtm, shown, from)),
        }
    }

    fn drag_image_handle(&self) -> Option<WindowHandle<'_>> {
        let view = self.drag_image.as_ref()?.address();
        let raw = RawWindowHandle::AppKit(AppKitWindowHandle::new(view));
        // SAFETY: the view is the image's, which lives as long as the image,
        // and no image hides while the backend is borrowed.
        Some(unsafe { WindowHandle::borrow_raw(raw) })
    }

    fn hide_drag_image(&mut self, to: Option<DragMotion>) {
        if let Some(image) = self.drag_image.take() {
            image.hide(to.map(|to| drag_motion(to, screens::top(self.mtm))));
        }
    }

    fn focused_window(&self) -> Option<WindowId> {
        self.windows
            .iter()
            .find(|(_, window)| window.is_focused())
            .map(|(&id, _)| id)
    }

    fn set_main_menu(&mut self, menu: &MainMenu) {
        let built = menu::build(
            self.mtm,
            self.shared.clone(),
            menu,
            (self.disabled.clone(), self.checked.clone()),
        );
        let app = NSApplication::sharedApplication(self.mtm);
        app.setMainMenu(Some(&built.bar));
        for (role, menu) in built.roles {
            match role {
                MenuRole::Window => app.setWindowsMenu(Some(&menu)),
                MenuRole::Help => app.setHelpMenu(Some(&menu)),
            }
        }
        self.menu_target = Some(built.target);
    }

    fn set_command_enabled(&mut self, command: &str, enabled: bool) {
        let mut disabled = self.disabled.borrow_mut();
        if enabled {
            disabled.remove(command);
        } else {
            disabled.insert(command.to_owned());
        }
    }

    fn set_command_checked(&mut self, command: &str, checked: bool) {
        let mut ticked = self.checked.borrow_mut();
        if checked {
            ticked.insert(command.to_owned());
        } else {
            ticked.remove(command);
        }
    }

    fn show_definition(
        &mut self,
        window: WindowId,
        text: &str,
        baseline: Point,
        font: Option<(&str, f64)>,
    ) {
        if let Some(window) = self.windows.get(&window) {
            definition::show(self.mtm, &window.view(), text, baseline, font);
        }
    }

    fn show_context_menu(&mut self, window: WindowId, position: Point, menu: &ContextMenu) {
        if !self.windows.contains_key(&window) {
            return;
        }
        self.drop_waiting_context_menu();
        self.cancel_context_menu();
        // A pop-up button's item chosen, by its index among the menu's.
        let pop_up = menu.pop_up.clone().map(|button| {
            let chosen = button.chosen.as_ref().and_then(|chosen| {
                menu.items.iter().position(
                    |item| matches!(item, MenuItem::Command { command, .. } if command == chosen),
                )
            });
            (button, chosen.and_then(|at| isize::try_from(at).ok()))
        });
        let (menu, target) = menu::context(self.mtm, self.shared.clone(), window, menu);
        self.context_menu = Some(OpenMenu {
            window,
            position,
            menu,
            _target: target,
            open: false,
            pop_up,
        });
        // The menu runs its own loop, once the call in progress has
        // returned.
        if let Some(shared) = self.shared.upgrade() {
            shared.enqueue(Pending::ContextMenu);
        }
    }

    fn close_context_menu(&mut self, window: WindowId) {
        if self
            .context_menu
            .as_ref()
            .is_some_and(|menu| menu.window == window)
        {
            self.drop_waiting_context_menu();
            self.cancel_context_menu();
        }
    }

    fn clipboard_text(&self) -> Option<String> {
        // SAFETY: the type is AppKit's constant.
        let kind = unsafe { NSPasteboardTypeString };
        NSPasteboard::generalPasteboard()
            .stringForType(kind)
            .map(|text| text.to_string())
    }

    fn set_clipboard_text(&mut self, text: &str) {
        // SAFETY: the type is AppKit's constant.
        let kind = unsafe { NSPasteboardTypeString };
        let pasteboard = NSPasteboard::generalPasteboard();
        pasteboard.clearContents();
        pasteboard.setString_forType(&NSString::from_str(text), kind);
    }

    fn set_clipboard_image(&mut self, png: &[u8]) {
        // SAFETY: the type is AppKit's constant.
        let kind = unsafe { NSPasteboardTypePNG };
        let pasteboard = NSPasteboard::generalPasteboard();
        pasteboard.clearContents();
        pasteboard.setData_forType(Some(&NSData::with_bytes(png)), kind);
    }

    fn keep_awake(&mut self, awake: Awake, reason: &str) {
        self.kept_awake.set(awake, reason);
    }

    fn show_save_panel(&mut self, window: WindowId, name: &str, message: &str) -> SavePanelId {
        let id = SavePanelId::new(self.next_id());
        match self.windows.get(&window) {
            Some(shown) => {
                let panel = save::begin(
                    self.mtm,
                    shown.ns_window(),
                    (name, message),
                    self.shared.clone(),
                    id,
                );
                self.save_panels.insert(id, Some((panel, window)));
            }
            // Of a window not there, a panel that the user never saw.
            None => {
                self.save_panels.insert(id, None);
                if let Some(shared) = self.shared.upgrade() {
                    shared.enqueue(Pending::App(AppEvent::SavePanelClosed {
                        panel: id,
                        path: None,
                    }));
                }
            }
        }
        id
    }

    fn show_folder_panel(
        &mut self,
        window: WindowId,
        start: Option<&std::path::Path>,
        message: &str,
    ) -> SavePanelId {
        self.show_open_panel(window, (None, start, message))
    }

    fn show_file_panel(
        &mut self,
        window: WindowId,
        start: Option<&std::path::Path>,
        extensions: &[String],
        message: &str,
    ) -> SavePanelId {
        self.show_open_panel(window, (Some(extensions), start, message))
    }

    fn choose_files(&mut self, window: WindowId, extensions: &[&str], message: &str) {
        match self.windows.get(&window) {
            Some(shown) => crate::open_panel::begin(
                self.mtm,
                shown.ns_window(),
                (extensions, message),
                self.shared.clone(),
            ),
            // Of a window not there, a panel that the user never saw.
            None => {
                if let Some(shared) = self.shared.upgrade() {
                    shared.enqueue(Pending::App(AppEvent::FilesChosen(Vec::new())));
                }
            }
        }
    }

    fn dismiss_save_panel(&mut self, panel: SavePanelId) {
        // Forgotten first, so that its sheet's end tells nothing.
        let Some(Some((panel, window))) = self.save_panels.remove(&panel) else {
            return;
        };
        if let Some(window) = self.windows.get(&window) {
            window.ns_window().endSheet(&panel);
        }
    }

    fn show_alert(&mut self, window: Option<WindowId>, alert: &Alert) -> AlertId {
        let id = AlertId::new(self.next_id());
        let ns_alert = alert::new(self.mtm, alert);
        let window = window.filter(|window| self.windows.contains_key(window));
        match window {
            Some(window) => {
                alert::begin_sheet(
                    &ns_alert,
                    self.windows[&window].ns_window(),
                    self.shared.clone(),
                    id,
                );
            }
            // Without a window, the alert runs its own loop, once the call
            // in progress has returned.
            None => {
                if let Some(shared) = self.shared.upgrade() {
                    shared.enqueue(Pending::Modal(id));
                }
            }
        }
        self.alerts.insert(
            id,
            OpenAlert {
                alert: ns_alert,
                window,
                buttons: alert.buttons.len(),
            },
        );
        id
    }

    fn dismiss_alert(&mut self, alert: AlertId) {
        // Forgotten first, so that its sheet's end answers nothing; one on
        // its own whose loop has not run finds itself gone.
        let Some(open) = self.alerts.remove(&alert) else {
            return;
        };
        if let Some(window) = open.window.and_then(|window| self.windows.get(&window)) {
            window.ns_window().endSheet(&open.alert.window());
        }
    }

    fn start_timer(&mut self, at: Instant) -> TimerId {
        let id = TimerId::new(self.next_id());
        let ns_timer = timer::start(self.shared.clone(), id, at);
        self.timers.insert(id, ns_timer);
        id
    }

    fn cancel_timer(&mut self, timer: TimerId) {
        if let Some(ns_timer) = self.timers.remove(&timer) {
            ns_timer.invalidate();
        }
    }

    fn set_text_area(&mut self, window: WindowId, origin: Point, size: Size) {
        if let Some(window) = self.windows.get(&window) {
            window.set_text_area(origin, size);
        }
    }

    fn set_sweeps(&mut self, window: WindowId, sweeps: &[Sweep]) {
        if let Some(window) = self.windows.get(&window) {
            window.set_sweeps(sweeps);
        }
    }

    fn draws_fills(&self) -> bool {
        true
    }

    fn set_fills(&mut self, window: WindowId, fills: &[Fill]) {
        if let Some(window) = self.windows.get(&window) {
            window.set_fills(fills);
        }
    }

    fn end_composition(&mut self, window: WindowId) {
        if let Some(window) = self.windows.get(&window) {
            window.end_composition();
        }
    }

    fn set_option_as_meta(&mut self, left: bool, right: bool) {
        self.keyboard.option_as_meta.set((left, right));
    }

    fn set_press_and_hold(&mut self, on: bool) {
        self.keyboard.press_and_hold.set(on);
    }

    fn set_recording_keys(&mut self, on: bool) {
        if let Some(shared) = self.shared.upgrade() {
            shared.set_recording_keys(on);
        }
    }

    fn set_editing_text(&mut self, on: bool) {
        if let Some(shared) = self.shared.upgrade() {
            shared.set_editing_text(on);
        }
    }

    fn track_mouse_moves(&mut self, window: WindowId, track: bool) {
        if let Some(window) = self.windows.get(&window) {
            window.track_mouse_moves(track);
        }
    }

    fn answer_drag(&mut self, window: WindowId, answer: DragAnswer) {
        if let Some(window) = self.windows.get(&window) {
            window.answer_drag(answer);
        }
    }

    fn dragged_data(&self, window: WindowId, kind: &str, most: usize) -> Option<Vec<u8>> {
        self.windows.get(&window)?.dragged_data(kind, most)
    }

    fn start_drag_out(&mut self, window: WindowId, drag: DragOut) -> bool {
        self.windows
            .get(&window)
            .is_some_and(|window| window.start_drag_out(&drag))
    }

    fn show_drag_out(&mut self, window: WindowId, picture: Option<Pixels>) {
        if let Some(window) = self.windows.get(&window) {
            window.show_drag_out(picture.as_ref());
        }
    }

    fn cancel_drag_out(&mut self, window: WindowId) {
        if let Some(window) = self.windows.get(&window) {
            window.cancel_drag_out();
        }
    }

    fn set_pointer_shape(&mut self, window: WindowId, shape: PointerShape) {
        if let Some(window) = self.windows.get(&window) {
            window.set_pointer_shape(shape);
        }
    }

    fn set_secure_input(&mut self, on: bool) {
        self.secure.set(on);
    }

    fn start_updates(&mut self, check: bool) -> bool {
        self.updates.start(check)
    }

    fn set_update_checks(&mut self, check: bool) {
        self.updates.set_checks(check);
    }

    fn check_for_updates(&mut self) {
        self.updates.check();
    }

    fn show_about(&mut self, about: &AboutPanel) {
        crate::about::show(self.mtm, about);
    }

    fn set_pointer_areas(&mut self, window: WindowId, areas: &[PointerArea]) {
        if let Some(window) = self.windows.get(&window) {
            window.set_pointer_areas(areas);
        }
    }

    fn hold_pointer(&mut self, window: WindowId, shape: Option<PointerShape>) {
        if let Some(window) = self.windows.get(&window) {
            window.hold_pointer(shape);
        }
    }

    fn set_title_accessory(&mut self, window: WindowId, text: Option<&str>) {
        if let Some(window) = self.windows.get(&window) {
            window.set_title_accessory(text);
        }
    }

    fn shortcut_writer(&self) -> fn(Shortcut) -> String {
        |shortcut| shortcut.mac_text()
    }

    fn set_titlebar(&mut self, window: WindowId, titlebar: Titlebar) {
        if let Some(window) = self.windows.get(&window) {
            window.set_titlebar(titlebar);
        }
    }

    fn set_title_buttons_room(&mut self, window: WindowId, width: f64) {
        if let Some(window) = self.windows.get(&window) {
            window.set_title_buttons_room(width);
        }
    }

    fn set_move_areas(&mut self, window: WindowId, areas: &[ContentRect]) {
        if let Some(window) = self.windows.get(&window) {
            window.set_move_areas(areas);
        }
    }

    fn set_titlebar_areas(&mut self, window: WindowId, areas: &[ContentRect]) {
        if let Some(window) = self.windows.get(&window) {
            window.set_titlebar_areas(areas);
        }
    }

    fn accessibility_asked(&self, window: WindowId) -> bool {
        self.windows
            .get(&window)
            .is_some_and(Window::accessibility_asked)
    }

    fn update_accessibility(&mut self, window: WindowId, update: accesskit::TreeUpdate) {
        if let Some(window) = self.windows.get(&window) {
            window.update_accessibility(update);
        }
    }

    fn request_attention(&mut self) {
        let app = NSApplication::sharedApplication(self.mtm);
        // AppKit asks for this only while the application is not active.
        if !app.isActive() {
            app.requestUserAttention(NSRequestUserAttentionType::InformationalRequest);
        }
    }

    fn play_alert_sound(&mut self) {
        NSBeep();
    }

    fn set_badge(&mut self, badge: Option<&str>) {
        // The system shows the badge of an app that may badge alone.
        if badge.is_some() && !self.badges_asked {
            self.badges_asked = true;
            let waker = self.waker.clone();
            if let Some(notifier) = self.notifier.get_or_insert_with(|| Notifier::new(waker)) {
                notifier.ask_badges();
            }
        }
        let tile = NSApplication::sharedApplication(self.mtm).dockTile();
        tile.setBadgeLabel(badge.map(NSString::from_str).as_deref());
    }

    fn resolve_target(&self, target: &str) -> Result<Target, Error> {
        open::resolve(target)
    }

    fn target_resolver(&self) -> lokyr_platform_core::TargetResolver {
        std::sync::Arc::new(open::resolve)
    }

    fn open(&mut self, target: &Target) -> Result<(), Error> {
        open::open(target)
    }

    fn system_version(&self) -> String {
        let version = sysctl_string(c"kern.osproductversion").unwrap_or_else(|| "?".to_owned());
        match sysctl_string(c"kern.osversion") {
            Some(build) => format!("macOS {version} ({build})"),
            None => format!("macOS {version}"),
        }
    }

    fn reveal(&mut self, target: &Target) -> Result<(), Error> {
        open::reveal(target)
    }

    fn preview_texts(&self) -> lokyr_platform_core::PreviewTexts {
        std::sync::Arc::new(crate::quick_look::text_of)
    }

    fn quick_look(
        &mut self,
        window: WindowId,
        target: &Target,
        text: Option<PreviewFile>,
    ) -> Result<(), Error> {
        target.check_previewed()?;
        let (Some(open), Some(shared)) = (self.windows.get(&window), self.shared.upgrade()) else {
            return Err(Error::Open(
                target.location.clone(),
                "its window closed".to_owned(),
            ));
        };
        let over = (window, open.ns_window());
        crate::quick_look::show(self.mtm, &shared, over, (target, text))
    }

    fn open_in_text_editor(&mut self, path: &Path) -> Result<(), Error> {
        open::in_text_editor(path, self.waker.clone())
    }

    fn trash(&mut self, path: &Path) -> Result<(), Error> {
        open::trash(path)
    }

    fn show_color_panel(&mut self, color: lokyr_platform_core::PanelColor, alpha: bool) {
        let (mtm, shared) = (self.mtm, self.shared.clone());
        self.color_target
            .get_or_insert_with(|| crate::color_panel::ColorTarget::new(mtm, shared))
            .show(color, alpha);
    }

    fn close_color_panel(&mut self) {
        if let Some(target) = &self.color_target {
            target.close();
        }
    }

    fn answer_automation(&mut self, id: u64, answer: lokyr_platform_core::automation::Answer) {
        if let Some(reply) = self.automation_replies.remove(&id) {
            reply(answer);
        }
    }

    fn notify(&mut self, window: WindowId, id: u64, title: &str, body: &str) {
        let waker = self.waker.clone();
        if let Some(notifier) = self.notifier.get_or_insert_with(|| Notifier::new(waker)) {
            notifier.notify(window, id, title, body);
        }
    }

    fn decode_image(&self, data: &[u8]) -> Option<lokyr_platform_core::Pixels> {
        decoded(data)
    }

    fn image_decoder(&self) -> Option<lokyr_platform_core::ImageDecoder> {
        // A thread of no run loop drains no pool of its own: each decode
        // drains its own.
        Some(std::sync::Arc::new(|data: &[u8]| {
            objc2::rc::autoreleasepool(|_| decoded(data))
        }))
    }

    fn image_sizer(&self) -> Option<lokyr_platform_core::ImageSizer> {
        Some(std::sync::Arc::new(
            |data: memmap2::MmapMut, wanted: &dyn Fn((u32, u32)) -> (u32, u32)| {
                objc2::rc::autoreleasepool(|_| crate::image_files::sized(data, wanted))
            },
        ))
    }

    fn set_app_icon(&mut self, icon: Option<&Path>) -> Result<(), Error> {
        let image = match icon {
            Some(path) => {
                let file = NSString::from_str(&path.to_string_lossy());
                let image = NSImage::initWithContentsOfFile(NSImage::alloc(), &file)
                    .filter(|image| image.isValid())
                    .ok_or_else(|| Error::Icon(path.display().to_string()))?;
                Some(image)
            }
            None => None,
        };
        let app = NSApplication::sharedApplication(self.mtm);
        // SAFETY: AppKit takes an image, or nil, which gives the bundle's
        // own icon back, as its documentation says.
        unsafe { app.setApplicationIconImage(image.as_deref()) };
        keep_dock_tile_icon(icon);
        Ok(())
    }

    fn set_translucent(&mut self, window: WindowId, backdrop: Option<Backdrop>) {
        if let Some(window) = self.windows.get(&window) {
            window.set_translucent(backdrop);
        }
    }

    fn set_window_appearance(&mut self, window: WindowId, appearance: Option<Appearance>) {
        if let Some(window) = self.windows.get(&window) {
            window
                .ns_window()
                .setAppearance(appearance::named(appearance).as_deref());
        }
    }
}

/// `motion`, of the screens' plane, in AppKit's coordinates, whose top is
/// `top`.
fn drag_motion(motion: DragMotion, top: f64) -> drag_image::Motion {
    drag_image::Motion {
        at: screens::in_appkit(motion.at, top),
        time: motion.duration,
    }
}

/// The string of the system's control `name`, as `sysctl` tells it.
fn sysctl_string(name: &std::ffi::CStr) -> Option<String> {
    let mut size = 0;
    // SAFETY: a null buffer asks for the value's size alone.
    if unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            std::ptr::null_mut(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    } != 0
    {
        return None;
    }
    let mut buffer = vec![0_u8; size];
    // SAFETY: the buffer holds `size` bytes, which `sysctlbyname` fills.
    if unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            buffer.as_mut_ptr().cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    } != 0
    {
        return None;
    }
    buffer.truncate(size);
    let text = std::ffi::CStr::from_bytes_until_nul(&buffer).ok()?;
    Some(text.to_string_lossy().into_owned())
}

/// Whether the file at `path` holds the quarantine's attribute of a
/// download, of no approval of Gatekeeper's.
fn downloaded(path: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    /// The flag of a quarantined file that the user let open, as
    /// Gatekeeper sets it.
    const USER_APPROVED: u32 = 0x0040;
    let Ok(path) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };
    // The attribute reads `flags;time;agent;id`, its flags in hex.
    let mut value = [0u8; 128];
    // SAFETY: both strings are NUL-terminated and live through the
    // call, which writes `value.len()` bytes at most into `value`.
    let size = unsafe {
        libc::getxattr(
            path.as_ptr(),
            c"com.apple.quarantine".as_ptr(),
            value.as_mut_ptr().cast(),
            value.len(),
            0,
            0,
        )
    };
    if size < 0 {
        // No attribute, or one longer than any that the system
        // writes, which asks all the same.
        return std::io::Error::last_os_error().raw_os_error() == Some(libc::ERANGE);
    }
    let value = &value[..size.unsigned_abs()];
    let flags = value
        .split(|&byte| byte == b';')
        .next()
        .and_then(|flags| std::str::from_utf8(flags).ok())
        .and_then(|flags| u32::from_str_radix(flags, 16).ok());
    flags.is_none_or(|flags| flags & USER_APPROVED == 0)
}

/// Marks the file at `path` as a download that the user has not let open,
/// as a browser marks it, of Lokyr the agent: Gatekeeper and [`downloaded`]
/// ask before it opens as a program.
fn quarantine(path: &Path) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    /// The flag of a file that came from elsewhere, of no approval.
    const FROM_ELSEWHERE: u32 = 0x0001;
    let path = std::ffi::CString::new(path.as_os_str().as_bytes())
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidInput, "a path of a NUL"))?;
    let since = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    // `flags;time;agent;id`, its flags and time in hex.
    let value = format!("{FROM_ELSEWHERE:04x};{since:08x};Lokyr;");
    // SAFETY: both strings are NUL-terminated and `value`'s bytes live
    // through the call, which reads `value.len()` of them.
    let set = unsafe {
        libc::setxattr(
            path.as_ptr(),
            c"com.apple.quarantine".as_ptr(),
            value.as_ptr().cast(),
            value.len(),
            0,
            0,
        )
    };
    if set == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

/// The key of the app's defaults that holds the name of the icon's variant
/// shown, which the bundle's Dock tile plug-in draws of its own bundle while
/// the app is not running.
const DOCK_TILE_ICON: &str = "DockTileIcon";

/// What ends the distributed notification by which the plug-in learns that
/// the icon changed, after the app's bundle identifier, so that each
/// identity's app tells its own plug-in alone.
const DOCK_TILE_ICON_CHANGED: &str = ".DockTileIconChanged";

/// Keeps the icon's variant of the image at `icon`, or the bundle's own of
/// none, for the Dock tile plug-in: its name in the app's defaults, written
/// to the disk at once, as the app may quit next, and the plug-in told.
fn keep_dock_tile_icon(icon: Option<&Path>) {
    let defaults = objc2_foundation::NSUserDefaults::standardUserDefaults();
    let key = NSString::from_str(DOCK_TILE_ICON);
    match icon.and_then(variant_of) {
        Some(name) => {
            let name = NSString::from_str(&name);
            // SAFETY: a string is a property list's value, which the
            // defaults take.
            unsafe { defaults.setObject_forKey(Some(&name), &key) };
        }
        None => defaults.removeObjectForKey(&key),
    }
    defaults.synchronize();
    // Outside a bundle, no plug-in listens.
    let Some(identifier) = objc2_foundation::NSBundle::mainBundle().bundleIdentifier() else {
        return;
    };
    let center = objc2_foundation::NSDistributedNotificationCenter::defaultCenter();
    // SAFETY: a notification of a name alone, of no object nor user info.
    unsafe {
        center.postNotificationName_object_userInfo_deliverImmediately(
            &NSString::from_str(&format!("{identifier}{DOCK_TILE_ICON_CHANGED}")),
            None,
            None,
            true,
        );
    }
}

/// The variant's name of an icon's file, `lokyr-<name>.icns`.
fn variant_of(icon: &Path) -> Option<String> {
    let name = icon.file_name()?.to_str()?;
    let variant = name.strip_prefix("lokyr-")?.strip_suffix(".icns")?;
    (!variant.is_empty()).then(|| variant.to_owned())
}

/// The most pixels of an image that the platform decodes.
const MOST_DECODED: usize = 16_000_000;

/// The pixels of the image that `data` encodes, PNG, JPEG, GIF, TIFF or
/// BMP of its
/// first frame, as AppKit decodes it, drawn into a bitmap of sRGB of
/// premultiplied RGBA; none of data that does not decode, or of an image
/// of more pixels than [`MOST_DECODED`].
fn decoded(data: &[u8]) -> Option<lokyr_platform_core::Pixels> {
    let data = NSData::with_bytes(data);
    let rep = objc2_app_kit::NSBitmapImageRep::imageRepWithData(&data)?;
    let image = rep.CGImage()?;
    let (width, height) = crate::image_files::size_of(&image);
    if width.saturating_mul(height) > MOST_DECODED {
        return None;
    }
    crate::image_files::pixels_of(&image)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quarantined_file_is_downloaded_until_gatekeeper_approves_it() {
        let path = std::env::temp_dir().join(format!("lokyr-quarantined-{}", std::process::id()));
        std::fs::write(&path, b"#!/bin/sh\n").unwrap();
        assert!(!downloaded(&path));
        quarantine(&path).unwrap();
        assert!(downloaded(&path));
        std::fs::remove_file(&path).unwrap();
        assert!(quarantine(&path).is_err(), "of no file");
    }

    #[test]
    fn the_system_s_version_is_macos_s_with_its_build() {
        let version = sysctl_string(c"kern.osproductversion").unwrap();
        assert!(
            version.split('.').all(|part| part.parse::<u32>().is_ok()),
            "{version}"
        );
        assert!(sysctl_string(c"kern.osversion").is_some_and(|build| !build.is_empty()));
        assert_eq!(sysctl_string(c"kern.no-such-control"), None);
    }

    #[test]
    fn a_file_is_downloaded_of_its_quarantine_until_gatekeeper_approves_it() {
        let directory =
            std::env::temp_dir().join(format!("lokyr-quarantine-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let file = |name: &str, quarantine: Option<&str>| {
            let path = directory.join(name);
            std::fs::write(&path, "echo\n").unwrap();
            if let Some(value) = quarantine {
                let status = std::process::Command::new("/usr/bin/xattr")
                    .args(["-w", "com.apple.quarantine", value])
                    .arg(&path)
                    .status()
                    .unwrap();
                assert!(status.success());
            }
            path
        };
        assert!(downloaded(&file(
            "safari.command",
            Some("0083;6720a000;Safari;")
        )));
        assert!(!downloaded(&file(
            "approved.command",
            Some("00c3;6720a000;Safari;")
        )));
        assert!(downloaded(&file(
            "unreadable.command",
            Some("zz;6720a000;Safari;")
        )));
        assert!(!downloaded(&file("made.command", None)));
        assert!(!downloaded(&directory.join("gone")));
        let _ = std::fs::remove_dir_all(directory);
    }
}
