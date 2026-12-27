//! Platform interface implemented by each OS backend.
//!
//! The app asks things of the platform through [`Platform`], and the
//! platform calls the app back through [`Handler`], on the main thread. A
//! backend's `run` starts the application, calls [`Handler::started`], and
//! hands the app every event that comes in until the app calls
//! [`Platform::quit`].
//!
//! Nothing here is a platform's own type: windows and alerts are numbers,
//! and the rest plain values, so that the crate builds, and the app's logic
//! runs, on every platform.

#![forbid(unsafe_code)]

use std::path::Path;

/// A function that marks the file at its path as come from elsewhere, as
/// [`Platform::quarantine`] gives it: its error, of a volume that keeps no
/// such mark, leaves the file unwritten.
pub type Quarantine = fn(&Path) -> std::io::Result<()>;
use std::time::{Duration, Instant, SystemTime};

use memmap2::MmapMut;

pub mod automation;
#[cfg(any(test, feature = "conformance"))]
pub mod conformance;
mod double_tap;
mod event;
#[cfg(any(test, feature = "fake"))]
pub mod fake;
mod geometry;
mod input;
mod menu;
mod preview;
mod quick;
mod runs;
#[cfg(test)]
mod tests;
mod tools;
mod trail;
mod waker;

pub use double_tap::{DoubleTap, DoubleTaps, Held, Modifier};
pub use event::{
    AppEvent, Appearance, DragAnswer, DragOutEnd, Dragged, Dropped, PLAIN_TEXT, WindowEvent,
};
pub use geometry::{
    ContentRect, PixelSize, Point, ScreenPoint, ScreenRect, Size, Titlebar, WindowSize,
};
pub use input::{
    FrameEdge, Ime, KeyCode, KeyEvent, KeyState, Modifiers, MouseButton, PointerArea, PointerShape,
    ScrollDelta, ScrollPhase,
};
pub use menu::{
    AboutLine, AboutPanel, Alert, AlertId, AlertStyle, ContextMenu, MainMenu, Menu, MenuItem,
    MenuRole, PopUpButton, SavePanelId, Shortcut, ShortcutKey, StandardAction,
};
pub use quick::{GlobalKey, Length, QuickEdge, QuickPlace, QuickScreen};

/// What the app keeps from idle sleep.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Awake {
    /// Nothing: the system's rules of sleep.
    #[default]
    Off,
    /// The system; the display may sleep.
    System,
    /// The system and the display.
    Display,
}
pub use preview::{MOST_TEXT, PreviewFile, sweep as sweep_previews};
pub use raw_window_handle::WindowHandle;
pub use runs::{RUNS, runs_by_itself};
pub use tools::{LinkOutcome, ToolLink};
pub use trail::Trail;
pub use waker::Waker;

/// What resolves a target, as [`Platform::resolve_target`] does, from any
/// thread.
pub type TargetResolver = std::sync::Arc<dyn Fn(&str) -> Result<Target, Error> + Send + Sync>;

/// What gives a target's text for the preview, as
/// [`Platform::preview_texts`] tells, from any thread.
pub type PreviewTexts = std::sync::Arc<dyn Fn(&Target) -> Option<PreviewFile> + Send + Sync>;

/// A window, which no other window of the process takes, even once it is
/// closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowId(u64);

impl WindowId {
    /// The window of the platform's number `id`, which it never gives
    /// another window of the process.
    pub fn new(id: u64) -> Self {
        Self(id)
    }

    /// The platform's number for the window.
    pub fn get(self) -> u64 {
        self.0
    }
}

/// A timer that the app started, which no other timer of the process
/// takes, even once it has fired.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TimerId(u64);

impl TimerId {
    /// The timer of the platform's number `id`, which it never gives
    /// another timer of the process.
    pub fn new(id: u64) -> Self {
        Self(id)
    }

    /// The platform's number for the timer.
    pub fn get(self) -> u64 {
        self.0
    }
}

/// How a new window starts.
#[derive(Clone, Debug, PartialEq)]
pub struct WindowAttributes {
    /// Its title.
    pub title: String,
    /// The size of its content, in points, below its titlebar.
    pub size: Size,
    /// Whether it keeps its frame, its place and its size, as the user
    /// moves or resizes it, for a window that restores it: not where the
    /// platform places it, as it opens.
    pub remember: bool,
    /// Whether it opens at the frame that a window kept last, if one did,
    /// rather than of `size`, cascaded or centred: on a screen that is
    /// still there.
    pub restore: bool,
    /// Whether it opens of the size of the frame that a window kept last,
    /// if one did and it does not restore it, rather than of `size`, where
    /// the platform places it, cascaded or centred; within the screen.
    pub restore_size: bool,
    /// The frame that its content opens at, under the titlebar too, on the
    /// screens, rather than `size` where the platform places it, or a frame
    /// that a window kept: moved onto the nearest screen, within its area
    /// for windows, if it lies on none, as a screen that held it went.
    pub frame: Option<ScreenRect>,
}

/// A layer of a window over its content, which the window server blinks
/// without the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Layer {
    /// The text that blinks, under the cursor's.
    BlinkingText,
    /// The cursor's cells, over everything else.
    Cursor,
}

/// Where a layer of a window goes, and how it blinks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerPlace {
    /// Its top left corner, in points from the content's.
    pub origin: Point,
    /// Its size, in points.
    pub size: Size,
    /// How it blinks; `None` to show it, steady.
    pub blink: Option<Blink>,
    /// How it slides there from where it shows, of the same size; `None`
    /// to go there at once.
    pub slide: Option<Slide>,
}

/// A layer's slide from where it shows, in the middle of a slide too, to
/// its new place, which the window server runs without the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slide {
    /// How long it takes.
    pub duration: Duration,
    /// Its curve.
    pub easing: Easing,
}

/// A blink of a layer, which the window server runs without the app: from `start`, on, it holds visible, fades out, holds hidden, and
/// fades in, and goes round again; without fades, it switches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blink {
    /// When it started, at its visible hold's start.
    pub start: Instant,
    /// How long it holds visible.
    pub visible: Duration,
    /// Its fade out.
    pub fade_out: Duration,
    /// The fade out's curve.
    pub fade_out_curve: Easing,
    /// How long it holds hidden.
    pub hidden: Duration,
    /// Its fade in.
    pub fade_in: Duration,
    /// The fade in's curve.
    pub fade_in_curve: Easing,
}

/// The image of a drag, as [`Platform::show_drag_image`] shows it: a
/// picture of what is dragged, as the card of a tab dragged out of its bar,
/// of a part that it comes from and goes back to, and may show alone, as
/// the tab's own node at the card's top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragImage {
    /// Where it shows, on the screens.
    pub frame: ScreenRect,
    /// Where its part shows, on the screens, the image at `frame`.
    pub part: ScreenRect,
    /// Whether it shows whole, or its part alone.
    pub whole: bool,
}

/// How a drag's image comes, changes or goes, where it does not at once,
/// which the system animates without a frame of the app's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragMotion {
    /// Where the image's part starts, as the image comes or changes, or
    /// ends, as it goes, on the screens: the part's middle at this frame's.
    pub at: ScreenRect,
    /// How long it takes: an image that comes seems to reach its place in
    /// it, and settles after.
    pub duration: Duration,
}

/// The part of an indeterminate progress that the window server moves
/// without the app's frames: a segment across a bar, from out of its left
/// edge to out of its right one, an arc round a ring, clockwise, round
/// again, or three dots lit in turn, within the bar, the ring or the dots'
/// square and the part of the window where it shows; where the system
/// reduces motion, held still, its opacity pulsing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sweep {
    /// The bar's top left corner, or the ring's square's, in points from
    /// the content's.
    pub origin: Point,
    /// Its size, in points.
    pub size: Size,
    /// The part of the window where it shows, its top left corner and its
    /// size, in points, which clips it.
    pub within: (Point, Size),
    /// The radius of the bar's corners and of the segment's, in points.
    pub radius: f64,
    /// What moves.
    pub shape: SweepShape,
    /// The segment's color: sRGB's encoded components, from 0 to 1, and its
    /// opacity.
    pub color: [f64; 4],
    /// How long a sweep takes, from one edge to the other.
    pub period: Duration,
    /// When the sweeps started, at the bar's left, so that a sweep placed
    /// again goes on where it was.
    pub start: Instant,
}

/// What a sweep moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SweepShape {
    /// A segment of a bar, across it.
    Bar {
        /// Its width, in points.
        width: f64,
    },
    /// An arc of a ring, round it, from its top.
    Ring {
        /// The part of the turn that it takes, from 0 to 1.
        span: f64,
        /// Its line's thickness, in points.
        thickness: f64,
    },
    /// A segment of an outline, a line along the box's edges, inside them,
    /// of its corners' radius, clockwise round it.
    Outline {
        /// The part of the outline's length that it takes, from 0 to 1.
        span: f64,
        /// Its line's thickness, in points.
        thickness: f64,
    },
    /// Three dots of its color, each lit in turn and fading as the next
    /// lights, a third of the period apart, the first first.
    Dots {
        /// A dot's diameter, in points.
        diameter: f64,
        /// The dots' centers, in points from the square's top left corner,
        /// in the order in which they light.
        centers: [(f64, f64); 3],
    },
}

/// The fill of a progress that is not indeterminate, as far as its value,
/// which the window server draws, so that a change of its value slides from
/// the value that it showed, eased, about 0.2 s, with no frame of the app's;
/// at once where the system reduces motion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fill {
    /// The progress, as the app tells it apart from the others of its
    /// window, from one placing to the next: a fill of the same id and box
    /// slides to its new value.
    pub id: u64,
    /// The bar's box, the ring's square or the outline's box: its top left
    /// corner, in points from the content's.
    pub origin: Point,
    /// Its size, in points.
    pub size: Size,
    /// The part of the window where it shows, its top left corner and its
    /// size, in points, which clips it.
    pub within: (Point, Size),
    /// The radius of the bar's corners, or of the outline's, in points.
    pub radius: f64,
    /// What it fills.
    pub shape: FillShape,
    /// Its color: sRGB's encoded components, from 0 to 1, and its opacity.
    pub color: [f64; 4],
    /// How far it fills, from 0 to 1.
    pub value: f64,
}

/// What a fill fills, as far as its value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FillShape {
    /// A bar, from its left, of its corners' radius.
    Bar,
    /// A ring, clockwise from its top.
    Ring {
        /// Its line's thickness, in points.
        thickness: f64,
    },
    /// An outline, a line along the box's edges, inside them, of its
    /// corners' radius, from its left along its top and its bottom at once.
    Outline {
        /// Its line's thickness, in points.
        thickness: f64,
    },
}

/// How a fade goes, from its start to its end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Easing {
    /// At a constant rate.
    #[default]
    Linear,
    /// Slow at its start.
    EaseIn,
    /// Slow at its end.
    EaseOut,
    /// Slow at its start and at its end.
    EaseInOut,
}

/// How the system shows its scroll bars, as its settings say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scrollers {
    /// Whether they show as the content scrolls and as the pointer comes
    /// over them alone, over the content, rather than always: Show scroll
    /// bars in macOS's settings, as a trackpad has it, or When scrolling.
    pub overlay: bool,
    /// Whether a click in a bar's track jumps to the spot clicked, rather
    /// than a page toward it: Click in the scroll bar to, in macOS's
    /// settings.
    pub jump_to_spot: bool,
}

impl Default for Scrollers {
    fn default() -> Self {
        Self {
            overlay: true,
            jump_to_spot: false,
        }
    }
}

/// What the process has used of the machine, as the system counts it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    /// The wakeups that brought the processor out of idle, since the
    /// process started.
    pub idle_wakeups: u64,
    /// The wakeups of interrupts, as a timer's, idle or not, since the
    /// process started.
    pub interrupt_wakeups: u64,
    /// The memory that the system counts against the process, in bytes:
    /// its footprint.
    pub footprint: u64,
}

/// The background of a translucent window, under what the app draws, and
/// through which what is behind the window shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Backdrop {
    /// Its color: sRGB's encoded components, from 0 to 1, and its opacity,
    /// from 0, clear, to 1, opaque.
    pub color: [f64; 4],
    /// The radius of the blur of what shows through it, in points; 0 for
    /// none.
    pub blur: f64,
}

/// What a target that opens is, as [`Platform::resolve_target`] tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetKind {
    /// A URL of another scheme than `file`, which its application opens.
    Url,
    /// A directory, which the file manager opens.
    Directory,
    /// A file, which its application opens.
    File,
    /// A file that would run rather than open, as a program, an
    /// application or a script that a terminal runs.
    Program,
}

/// The pixels of a decoded image, as [`Platform::decode_image`] gives
/// them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pixels {
    /// Its width.
    pub width: u32,
    /// Its height.
    pub height: u32,
    /// Its pixels, RGBA, premultiplied, a row after the other from the
    /// top.
    pub rgba: Vec<u8>,
}

/// A decoder of images that any thread calls, as
/// [`Platform::image_decoder`] gives it, of [`Platform::decode_image`]'s
/// pixels.
pub type ImageDecoder = std::sync::Arc<dyn Fn(&[u8]) -> Option<Pixels> + Send + Sync>;

/// An image of a file, decoded at the size that it shows at, as an
/// [`ImageSizer`] gives it.
#[derive(Debug)]
pub struct SizedImage {
    /// The image's own size, in pixels, upright.
    pub own: (u32, u32),
    /// The width of its pixels: of the size asked, or of its own where that
    /// is smaller.
    pub width: u32,
    /// Their height.
    pub height: u32,
    /// Its pixels, as [`Pixels::rgba`], in pages of their own, which go back
    /// to the system as they drop, as an allocator may keep blocks of tens
    /// of megabytes.
    pub rgba: MmapMut,
}

/// A decoder of the images of files, as photos, at the size that they show
/// at, which any thread calls: of the file's bytes, in pages of their own as
/// the image's, and of the size to decode it at, given its own.
pub type ImageSizer = std::sync::Arc<
    dyn Fn(MmapMut, &dyn Fn((u32, u32)) -> (u32, u32)) -> Option<SizedImage> + Send + Sync,
>;

/// What the app drags out of a window, onto any application, as
/// [`Platform::start_drag_out`] gives it to the system.
#[derive(Clone, Default)]
pub struct DragOut {
    /// Whether it may be copied.
    pub copies: bool,
    /// Whether it may be moved.
    pub moves: bool,
    /// Its files, by their absolute paths.
    pub files: Vec<std::path::PathBuf>,
    /// Whether a look at the first of them may wait, as on a share that
    /// does not answer: its icon is then its name's alone.
    pub file_may_wait: bool,
    /// Its links, as they are written.
    pub links: Vec<String>,
    /// Its data, by its MIME types, from the one that the app likes most:
    /// text of [`PLAIN_TEXT`].
    pub data: Vec<(String, DragOutData)>,
    /// What shows of it at the pointer, of the window's pixels; the icon of
    /// what it holds where there is none.
    pub picture: Option<Pixels>,
}

/// The data of a type that the app drags out of a window, read as what it
/// is dropped on asks for it: it may take a while to come, and calls
/// nothing of the platform's.
pub type DragOutData = std::sync::Arc<dyn Fn() -> Option<Vec<u8>> + Send + Sync>;

/// Of the same data, which is not read.
impl PartialEq for DragOut {
    fn eq(&self, other: &Self) -> bool {
        let same = |((name, data), (other, others)): (&(_, DragOutData), &(_, DragOutData))| {
            let (name, other): (&String, &String) = (name, other);
            name == other && std::sync::Arc::ptr_eq(data, others)
        };
        (self.copies, self.moves) == (other.copies, other.moves)
            && (&self.files, &self.links) == (&other.files, &other.links)
            && self.file_may_wait == other.file_may_wait
            && self.picture == other.picture
            && self.data.len() == other.data.len()
            && self.data.iter().zip(&other.data).all(same)
    }
}

impl std::fmt::Debug for DragOut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let types: Vec<&str> = self.data.iter().map(|(kind, _)| kind.as_str()).collect();
        f.debug_struct("DragOut")
            .field("copies", &self.copies)
            .field("moves", &self.moves)
            .field("files", &self.files)
            .field("links", &self.links)
            .field("data", &types)
            .field("picture", &self.picture.is_some())
            .finish()
    }
}

/// A target that opens, as [`Platform::resolve_target`] tells it: what it
/// is, by which the app decides what to do, and where it leads, which is
/// what opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    /// What it is.
    pub kind: TargetKind,
    /// A URL, as it was given, or the absolute path of the file that a
    /// path, or a `file` URL, leads to through its links and the system's
    /// aliases.
    pub location: String,
}

impl Target {
    /// Checks that the system's preview shows it: a file, a program or a
    /// directory of an absolute path, or the page of a URL of `http` or
    /// `https`.
    pub fn check_previewed(&self) -> Result<(), Error> {
        let failed = |why: &str| Err(Error::Open(self.location.clone(), why.to_owned()));
        if self.kind != TargetKind::Url {
            return if Path::new(&self.location).is_absolute() {
                Ok(())
            } else {
                failed("it has no path")
            };
        }
        let page = self.location.split_once(':').is_some_and(|(scheme, _)| {
            scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")
        });
        if page {
            Ok(())
        } else {
            failed("it is no page")
        }
    }
}

/// What the app asks of the platform, from the main thread.
///
/// A window that is closed, or that never was, takes nothing: what is done
/// to it does nothing, and what is asked of it gives `None`.
pub trait Platform {
    /// A handle that wakes the main thread from any thread.
    fn waker(&self) -> Waker;

    /// Ends the application once the current call of the [`Handler`]
    /// returns: no event comes after it, and the backend's `run` returns.
    /// After the system's request, [`AppEvent::QuitRequested`], it
    /// accepts it, and the system may end the process at once.
    fn quit(&mut self);

    /// Declines the system's request to quit, [`AppEvent::QuitRequested`],
    /// as the user cancelled it: what asked, as a logout, gives up. It does
    /// nothing without a request.
    fn refuse_quit(&mut self);

    /// The appearance that the app has: its own, or the system's.
    fn appearance(&self) -> Appearance;

    /// Whether the system's keyboard navigation reaches every control, as
    /// Tab moves the focus, the buttons too: Keyboard navigation in macOS's
    /// settings. Without it, Tab reaches the fields and the lists alone.
    fn keyboard_navigation(&self) -> bool;

    /// Whether the system reduces motion, Reduce motion in macOS's
    /// accessibility settings: the interface's transitions end at once.
    fn reduce_motion(&self) -> bool;

    /// How the system shows its scroll bars, as its settings say now; a
    /// change comes as [`AppEvent::ScrollersChanged`].
    fn scrollers(&self) -> Scrollers;

    /// How far past white the screen of `window` can show colors, as a
    /// multiple of white: 1 of a display of no extended dynamic range, more
    /// of one that has it, as macOS's XDR displays.
    fn screen_headroom(&self, window: WindowId) -> f32 {
        let _ = window;
        1.0
    }

    /// Whether the system started the app of its own, as from its icon, a
    /// command, a shell or a service: not to open files, folders or links,
    /// whose events come before the start, which the platform hands the
    /// app right after it, and which open its windows.
    fn default_launch(&self) -> bool;

    /// Whether the file at `path` came from the internet, as the system
    /// marks the files that a browser or a mail downloads, and the user has
    /// not let it open yet: on the Mac, their quarantine's attribute, of
    /// no approval of Gatekeeper's.
    fn downloaded(&self, path: &Path) -> bool;

    /// The function that marks a file that a plugin wrote, where the user
    /// chose, as come from elsewhere, so that [`Platform::downloaded`] and
    /// the system ask before they open it as a program: on the Mac, the
    /// quarantine's attribute of a download, of no approval. A function,
    /// which a thread may run as it writes the file.
    fn quarantine(&self) -> Quarantine;

    /// Whether the app is the system's default terminal: the application
    /// that it opens shell scripts and executables in, and `ssh` and
    /// `x-man-page` URLs, as the system told it last: after the start and
    /// as the app becomes active, as [`AppEvent::DefaultTerminalKnown`]
    /// tells of a new answer, and as the app's ask to be it ends; `false`
    /// before.
    fn is_default_terminal(&self) -> bool;

    /// Asks the system to make the app its default terminal, which it asks
    /// the user to confirm, change by change: whether it asked, as an app
    /// outside its bundle cannot be one. [`AppEvent::DefaultTerminalMade`]
    /// tells the answers, once they all came.
    fn make_default_terminal(&mut self) -> bool;

    /// Makes `links`, each a symbolic link at its path to its target, of
    /// what was there replaced, their folders made where they are not
    /// there: of the app's own rights where they are enough, else of an
    /// administrator's, which the system asks the user's password for,
    /// telling `reason`; on a thread of its own, as the question waits for
    /// the user. [`AppEvent::ToolsLinked`] tells how it ended.
    fn link_tools(&mut self, links: Vec<ToolLink>, reason: &str);

    /// Whether `path`, as the folder of the app's binaries, lies in a place
    /// that goes: on the Mac, a copy that Gatekeeper translocated, which
    /// runs from a folder of the system's until the app is moved, or a
    /// read-only volume under `/Volumes`, as a disk image's; links to it
    /// would lead nowhere once it goes.
    fn is_temporary_place(&self, path: &Path) -> bool;

    /// Whether the system's settings have an app's windows open again as
    /// it starts, as they were as it quit: on the Mac, "Close windows when
    /// quitting an application" off.
    fn keeps_windows(&self) -> bool;

    /// Gives the app the appearance `appearance`, its windows' and its
    /// menus' too, whatever the system's is, or the system's again with
    /// `None`. [`Platform::appearance`] tells it at once; a change can come
    /// as [`AppEvent::AppearanceChanged`] too.
    fn set_appearance(&mut self, appearance: Option<Appearance>);

    /// The user's languages, each with a region, in the order of the
    /// system's preferences, as the names of POSIX locales without their
    /// encoding, as `it_IT` and `en_IT`: the system's language and region
    /// first, then the other languages that the user prefers.
    fn locales(&self) -> Vec<String>;

    /// The pixels in a point of the screen that a new window opens on: 1 or
    /// 2 on the Mac.
    fn screen_scale(&self) -> f64;

    /// The room of the screen that a new window opens on, in points of a
    /// window's content below its titlebar, as [`WindowAttributes::size`]
    /// counts it: the screen's visible part, past the menu bar and the
    /// Dock, less a titlebar; none where the system does not tell.
    fn screen_room(&self) -> Option<Size>;

    /// What the process has used of the machine so far, as the system
    /// counts it; none where the system does not tell.
    fn usage(&self) -> Option<Usage>;

    /// When the process started, as the system recorded it; none where the
    /// system does not tell.
    fn process_started(&self) -> Option<SystemTime>;

    /// Puts a press of the key `code`, typing `text`, then its release, at
    /// the end of the app's queue of events, for `window`, as the keyboard
    /// would, stamped now: a bench's keys, which come back as
    /// [`WindowEvent::Key`] the way the keyboard's do.
    fn post_key(&mut self, window: WindowId, code: KeyCode, text: &str);

    /// Opens a window, in front of the others, where it takes the focus:
    /// down and to the right of the window that has the focus, or of the
    /// front one of the app's, as the system cascades windows, or in the
    /// screen's centre.
    fn create_window(&mut self, attributes: &WindowAttributes) -> Result<WindowId, Error>;

    /// Opens a quick window, of the title `title`, hidden: one without a
    /// titlebar, which slides in from an edge of a screen over every app's
    /// windows, those in full screen too, and out again, as
    /// [`Platform::show_quick_window`] says. It keeps no frame.
    fn create_quick_window(&mut self, title: &str) -> Result<WindowId, Error>;

    /// Slides the quick window `window` in, as `place` says, if it is
    /// hidden, at the size of its place, and gives it the keyboard's focus,
    /// which it takes from the app that has it; or, with `None`, slides it
    /// out, and gives the focus back to that app, if the focus is still
    /// the app's own. A window that is no quick window takes nothing.
    fn show_quick_window(&mut self, window: WindowId, place: Option<&QuickPlace>);

    /// Takes the keys of `keys` from every app, as the system gives them,
    /// in place of those that it took before: each press of one comes as
    /// [`AppEvent::GlobalKey`], with its index. Gives the indices of those
    /// that the system refused, as another app takes them.
    fn set_global_keys(&mut self, keys: &[GlobalKey]) -> Vec<usize>;

    /// Watches the double taps of `modifiers` in every app, in place of
    /// those before: each comes as [`AppEvent::DoubleTap`]. None watches
    /// nothing and costs nothing. Tells whether it watches, or waits for
    /// the system's leave to see the modifiers in other apps, which it asks
    /// for, and watches once it is given.
    fn watch_double_taps(&mut self, modifiers: &[Modifier]) -> DoubleTaps;

    /// Closes a window: no event comes from it any more.
    fn close_window(&mut self, window: WindowId);

    /// Whether `window` keeps its frame as the user moves or resizes it
    /// from now, as [`WindowAttributes::remember`] has it.
    fn set_window_remember(&mut self, window: WindowId, remember: bool);

    /// Sets the title of a window.
    fn set_title(&mut self, window: WindowId, title: &str);

    /// Shows `text` at the right of `window`'s titlebar, as the keys that
    /// bring it forward, in the secondary label's color, while its titlebar
    /// is the system's, of its title; nothing with `None`.
    fn set_title_accessory(&mut self, window: WindowId, text: Option<&str>);

    /// How the platform writes a shortcut, as its menus show it: on the
    /// Mac, `⌥⌘1`; a function that holds nothing of the platform, as the
    /// plugins' reads take it.
    fn shortcut_writer(&self) -> fn(Shortcut) -> String;

    /// `shortcut` as the platform writes it, as [`Platform::shortcut_writer`]
    /// does.
    fn shortcut_text(&self, shortcut: Shortcut) -> String {
        (self.shortcut_writer())(shortcut)
    }

    /// The size of a window's content.
    fn window_size(&self, window: WindowId) -> Option<WindowSize>;

    /// The pixels a point of a window's backing store, its size's `scale`,
    /// which the pointer's and the wheel's events ask at each of them: a
    /// platform that reads it for less than the whole size reads it alone.
    fn window_scale(&self, window: WindowId) -> Option<f64> {
        self.window_size(window).map(|size| size.scale)
    }

    /// The shortest time between two refreshes of the display that a
    /// window is on: a sixtieth of a second at 60 Hz.
    fn refresh_interval(&self, window: WindowId) -> Option<Duration>;

    /// What a renderer draws the window's content into: on the Mac, its
    /// content view, whose layer is a `CAMetalLayer`. It is valid while the
    /// platform is borrowed, as no window can close meanwhile; a renderer
    /// that keeps the layer retains it. `None` for a platform that draws
    /// nothing, such as the fake one.
    fn window_handle(&self, window: WindowId) -> Option<WindowHandle<'_>>;

    /// What a renderer draws a layer of a window into, over its content:
    /// on the Mac, a view of its own, whose layer is a `CAMetalLayer`, clear
    /// where nothing is drawn, which the window server blinks, as
    /// [`Platform::place_layer`] says. Valid as [`Platform::window_handle`]'s
    /// is; `None` for a platform that draws nothing, such as the fake one.
    fn layer_handle(&self, window: WindowId, layer: Layer) -> Option<WindowHandle<'_>>;

    /// Places `layer` of `window`, which shows what the renderer drew into
    /// it, blinking as the place says; `None` hides it.
    fn place_layer(&mut self, window: WindowId, layer: Layer, place: Option<&LayerPlace>);

    /// Shows `trail` in `window`, under the cursor's layer and over its
    /// other layers, from its start, in place of the one that it showed,
    /// if any; it goes by itself at its end. `None` takes away the one
    /// that shows.
    fn show_trail(&mut self, window: WindowId, trail: Option<&Trail>);

    /// Shows `sweeps` over `window`'s content, under its layers, in place of
    /// those that it showed: none hides them. Those as they were go on
    /// unchanged.
    fn set_sweeps(&mut self, window: WindowId, sweeps: &[Sweep]);

    /// Whether the window server draws the fills of the progresses that
    /// are not indeterminate, as [`Platform::set_fills`] gives them, which
    /// the app then leaves out of its frames; the app draws them otherwise.
    fn draws_fills(&self) -> bool;

    /// Shows `fills` over `window`'s content, under the layers of the text
    /// that blinks and of the cursor, in place of those that it showed: a
    /// fill of an id and a box that it showed slides from the value that it
    /// shows to its new one, at once where the system reduces motion.
    fn set_fills(&mut self, window: WindowId, fills: &[Fill]);

    /// Asks for one [`WindowEvent::Frame`] of a window: at once, once the
    /// current call returns, if the window drew no frame since its display's
    /// last refresh, as after a while without one; otherwise at the next
    /// refresh, so that frames keep to the display's pace. The requests made
    /// before a frame come as that one. A window that asks for no frame
    /// wakes nothing, and one that is hidden or covered, as
    /// [`WindowEvent::Occluded`] tells, gets the frame that it asked for
    /// once it shows again.
    fn request_frame(&mut self, window: WindowId);

    /// Asks for one [`WindowEvent::Frame`] of a window at `at`, of a pace of
    /// the app's own rather than the display's refreshes: at once, once the
    /// current call returns, where `at` is past. A frame asked for this way
    /// comes at the earliest of the times asked for. On the Mac the display
    /// link follows the input while a trackpad's events come, its ticks
    /// uneven, so that a scroll that moves the view at every refresh paces
    /// its frames itself. A window that is hidden or covered gets the frame
    /// once it shows again, as [`Platform::request_frame`]'s. By default, a
    /// frame at the display's pace.
    fn request_frame_at(&mut self, window: WindowId, at: Instant) {
        let _ = at;
        self.request_frame(window);
    }

    /// Brings a window in front of the others, with the focus; a hidden
    /// quick window, which [`Platform::show_quick_window`] shows, takes
    /// nothing. A window that [`Platform::set_window_hidden`] hid shows
    /// again.
    fn focus_window(&mut self, window: WindowId);

    /// Hides a window, as the windows of a session that is not active hide:
    /// off the screen, the Window menu and the windows' cycle, drawing
    /// nothing, as [`WindowEvent::Occluded`] tells, the frames that it asks
    /// for meanwhile held until it shows; or shows it again where it was, in
    /// front of the app's others, without the keyboard, which
    /// [`Platform::focus_window`] gives. A window in full screen leaves it
    /// first, as the system would show the app's next window in full screen
    /// too, and goes back into it as it shows: the windows shown, focused or
    /// opened meanwhile wait for it to have left. A quick window takes
    /// nothing.
    fn set_window_hidden(&mut self, window: WindowId, hidden: bool);

    /// The window that has the keyboard's focus, if one of the
    /// application's has it.
    fn focused_window(&self) -> Option<WindowId>;

    /// Where the pointer is now, over `window`'s content or out of it, in
    /// points from the content's top left corner, as a press of a modifier
    /// asks without a move; `None` for a window that is not open.
    fn pointer_position(&self, window: WindowId) -> Option<Point>;

    /// Answers what a drop of what is dragged over `window` would do, as
    /// its [`WindowEvent::DragOver`] asks: the system shows it at the
    /// pointer, and gives the drop, or takes it back. Of a drag that the
    /// app does not answer, files and text copy, and nothing else is taken.
    fn answer_drag(&mut self, window: WindowId, answer: DragAnswer);

    /// The data of the type `kind`, of the [`Dragged::types`] of what is
    /// dropped on `window`, while its [`WindowEvent::Dropped`] is handled;
    /// none of a type that it has not, or of more than `most` bytes.
    fn dragged_data(&self, window: WindowId, kind: &str, most: usize) -> Option<Vec<u8>>;

    /// Starts to drag `drag` out of `window`, whose left button went down
    /// and is held, as the pointer goes: whether it does, as it does not of
    /// a button let go already. The system has the pointer from then on,
    /// and tells the window of no move and of no release, until its
    /// [`WindowEvent::DragOutEnded`]; the app's own windows are told of the
    /// drag over them as of any other.
    fn start_drag_out(&mut self, window: WindowId, drag: DragOut) -> bool;

    /// Shows `picture` at the pointer of what `window` drags out, or
    /// nothing.
    fn show_drag_out(&mut self, window: WindowId, picture: Option<Pixels>);

    /// Gives up what `window` drags out: nothing takes it any more, though
    /// it ends as the user lets go.
    fn cancel_drag_out(&mut self, window: WindowId);

    /// The frame of `window`'s content on the screens, the part under its
    /// titlebar too, where the content runs under it; `None` for a window
    /// that is not open.
    fn window_frame(&self, window: WindowId) -> Option<ScreenRect>;

    /// The frame of `window`'s content as [`Platform::window_frame`] tells
    /// it, but out of full screen: for a window in full screen, the frame
    /// that it had before, which it takes back as it leaves it.
    fn windowed_frame(&self, window: WindowId) -> Option<ScreenRect>;

    /// Keeps `window` above the other applications' windows, or puts it
    /// back among them: in full screen, from when it leaves it.
    fn set_window_floating(&mut self, window: WindowId, floating: bool);

    /// Keeps `window`'s content at least `size`, in points below its
    /// titlebar, as [`WindowAttributes::size`] counts it, as it is
    /// resized by its edges or its corners.
    fn set_window_min_size(&mut self, window: WindowId, size: Size);

    /// Moves `window` so that its content's top left corner is at `origin`
    /// on the screens, or as near as keeps its titlebar on a screen, as a
    /// window opened for a tab dropped there goes under the pointer.
    fn set_window_origin(&mut self, window: WindowId, origin: ScreenPoint);

    /// Makes `window` `width` points wider and `height` points taller, or
    /// narrower and shorter of negative ones, its top left corner staying,
    /// within the visible part of its screen, as a window that shows
    /// another program's grid of a size of its own holds it; a window in
    /// full screen stays as it is, as [`Platform::window_size`] tells.
    fn resize_window_by(&mut self, window: WindowId, width: f64, height: f64);

    /// The application's window that shows at `at` on the screens, over
    /// the others: `None` where another application's window, the menu bar
    /// or the Dock shows, or no window, as a tab dropped there opens a
    /// window of its own. The drag's image, which the pointer goes through,
    /// is none of them.
    fn window_at(&self, at: ScreenPoint) -> Option<WindowId>;

    /// Shows `image`, the image of a drag, on the screens, over every
    /// window, the pointer going through it to what is under: a layer that
    /// the renderer draws, through [`Platform::drag_image_handle`], clear
    /// where it draws nothing. An image that shows already moves there, of
    /// the size of its frame, its layer keeping what it drew.
    ///
    /// Of no `from`, it shows as `image` says at once: whole, or its part
    /// alone. Of one, an image that comes starts small and clear, its
    /// part's middle where `from` says, and slides to its place as it
    /// grows to its size, a little past it and back, as a spring, and
    /// fades in: as the card of a tab comes out of the tab that leaves its
    /// bar. An image that shows already changes where it is, whatever
    /// `from` says of a place: its rest shrinks into its part and fades
    /// out, of one that shows its part alone, as a tab's card over a bar
    /// that takes the tab, or grows from the part again. The system
    /// animates it, of no frame of the app's, as the calls after it go on
    /// moving the image; at once where the system reduces motion.
    fn show_drag_image(&mut self, image: DragImage, from: Option<DragMotion>);

    /// The handle of the drag's image's layer, while the image shows, which
    /// the renderer draws into.
    fn drag_image_handle(&self) -> Option<WindowHandle<'_>>;

    /// Hides the drag's image, at once; or, of `to`, its part sliding to
    /// where `to` says, as a dragged tab goes back to its place in its
    /// bar, the image growing smaller and fading out as it goes, which the
    /// system animates, of no frame of the app's; at once where the system
    /// reduces motion.
    fn hide_drag_image(&mut self, to: Option<DragMotion>);

    /// Sets the main menu, in place of the one before it.
    fn set_main_menu(&mut self, menu: &MainMenu);

    /// Enables the main menu's items of `command`, or dims them, which then
    /// neither run nor take their keys; every command's are enabled until
    /// the app says otherwise, through a change of the menu too.
    fn set_command_enabled(&mut self, command: &str, enabled: bool);

    /// Ticks the main menu's items of `command`, or takes their tick away,
    /// as the choice that is in force among others; none is ticked until
    /// the app says so, and a change of the menu keeps the ticks.
    fn set_command_checked(&mut self, command: &str, checked: bool);

    /// Opens `menu` at `position` of `window`'s content, once the call in
    /// progress has returned, so that the windows go on drawing while it is
    /// open, or over its pop-up button, whose top left corner `position`
    /// is: its chosen item comes as [`WindowEvent::ContextCommand`]. A
    /// menu that is open, or that waits to open, closes first: each menu
    /// that the app asks for gets its [`WindowEvent::ContextMenuClosed`],
    /// in their order.
    fn show_context_menu(&mut self, window: WindowId, position: Point, menu: &ContextMenu);

    /// Closes `window`'s context menu, open or waiting to open, without a
    /// choice, which its [`WindowEvent::ContextMenuClosed`] tells.
    fn close_context_menu(&mut self, window: WindowId);

    /// Shows the system's definition of `text`, in its dictionary's panel,
    /// over `window`, where the text is: the left end of its baseline at
    /// `baseline`, from the content's top left corner, in `font`, the family
    /// and its size in points, or in the system's font of a fixed pitch.
    fn show_definition(
        &mut self,
        window: WindowId,
        text: &str,
        baseline: Point,
        font: Option<(&str, f64)>,
    );

    /// The text on the clipboard, if it holds text.
    fn clipboard_text(&self) -> Option<String>;

    /// Puts text on the clipboard, in place of what it held.
    fn set_clipboard_text(&mut self, text: &str);

    /// Puts the image of `png`, a PNG, on the clipboard, in place of what
    /// it held.
    fn set_clipboard_image(&mut self, png: &[u8]);

    /// Opens the save panel, a sheet on `window`, of the file's name `name`
    /// suggested, of its extension's type, of `message` over it, which
    /// names who saves, and returns at once:
    /// [`AppEvent::SavePanelClosed`] tells the path chosen, or none as the
    /// user cancelled or the window closed. The panel asks before it
    /// replaces a file; the app writes it.
    fn show_save_panel(&mut self, window: WindowId, name: &str, message: &str) -> SavePanelId;

    /// Opens the open panel of a folder, a sheet on `window`, which shows
    /// the folder `start` first, of `message` over it, which names who
    /// asks, and returns at once: [`AppEvent::SavePanelClosed`] tells the
    /// folder chosen, or none as the user cancelled or the window closed.
    /// A window shows one save or open panel at a time, which the app
    /// keeps to.
    fn show_folder_panel(
        &mut self,
        window: WindowId,
        start: Option<&std::path::Path>,
        message: &str,
    ) -> SavePanelId;

    /// Opens the open panel of a file, a sheet on `window`, as
    /// [`Platform::show_folder_panel`] opens a folder's: one file chosen, of
    /// the extensions `extensions`, or of any where it names none.
    fn show_file_panel(
        &mut self,
        window: WindowId,
        start: Option<&std::path::Path>,
        extensions: &[String],
        message: &str,
    ) -> SavePanelId;

    /// Withdraws the open save panel `panel`, or the open panel of a
    /// folder or of a file, as who asked is gone: no
    /// [`AppEvent::SavePanelClosed`] comes of it, and nothing is written.
    fn dismiss_save_panel(&mut self, panel: SavePanelId);

    /// Opens the open panel, a sheet on `window`, of the files of the
    /// extensions `extensions`, several chosen at once, of `message` over
    /// it, and returns at once: [`AppEvent::FilesChosen`] tells the files
    /// chosen, or none as the user cancelled or the window closed.
    fn choose_files(&mut self, window: WindowId, extensions: &[&str], message: &str);

    /// Keeps the system, or the system and the display, from idle sleep,
    /// of one power assertion named `reason`, which takes the place of the
    /// one before, or lets it sleep, of [`Awake::Off`]; the system releases
    /// it as the app ends.
    fn keep_awake(&mut self, awake: Awake, reason: &str);

    /// Opens an alert, on `window` or on its own when `None`, and returns
    /// at once: [`AppEvent::AlertClosed`] tells which button closed it.
    fn show_alert(&mut self, window: Option<WindowId>, alert: &Alert) -> AlertId;

    /// Withdraws the open alert `alert`, a window's sheet, or one on its
    /// own before its loop runs, as what it asks about is gone: no
    /// [`AppEvent::AlertClosed`] comes of it. One on its own that runs
    /// already stays until it is answered, of no answer then either.
    fn dismiss_alert(&mut self, alert: AlertId);

    /// Starts a timer that fires once, at `at` or a little after, as the
    /// system groups its wakeups, with an [`AppEvent::Timer`]; a time
    /// already past fires once the current call returns. It fires during a
    /// live resize and while a menu is open too.
    fn start_timer(&mut self, at: Instant) -> TimerId;

    /// Stops a timer, which then never fires; one that fired, or never was,
    /// takes nothing.
    fn cancel_timer(&mut self, timer: TimerId);

    /// Where the text that the user types goes in `window`: the cursor's
    /// cell, from the top left corner of its content, in points, by which
    /// the input method places its candidates.
    fn set_text_area(&mut self, window: WindowId, origin: Point, size: Size);

    /// Ends the input method's composition in `window`, whose text the app
    /// keeps as it stands, as a click elsewhere keeps it: the input method
    /// forgets it, and types nothing of it.
    fn end_composition(&mut self, window: WindowId);

    /// Makes `window` translucent, over `backdrop`, which covers its whole
    /// frame, the titlebar too, under what the app draws: what is behind
    /// the window shows through it, and through what the app draws clear;
    /// or, with `None`, keeps the window opaque, as it opens.
    fn set_translucent(&mut self, window: WindowId, backdrop: Option<Backdrop>);

    /// Gives `window` the appearance `appearance`, its titlebar's too,
    /// whatever the app's is, as a window of a light background needs a
    /// dark title over it; or the app's again with `None`.
    fn set_window_appearance(&mut self, window: WindowId, appearance: Option<Appearance>);

    /// Whether the pointer's moves over `window` with no button held come
    /// as [`WindowEvent::MouseMoved`]: not as it opens, as each move would
    /// wake the app. Moves with a button held always come.
    fn track_mouse_moves(&mut self, window: WindowId, track: bool);

    /// Gives `window` the parts of its content, in points from its top
    /// left corner, where the pointer's moves with no button held come as
    /// [`WindowEvent::MouseMoved`] whether the window tracks them all or
    /// not, and its leaving them as [`WindowEvent::MouseExited`], as the
    /// chrome's views take the hover; the moves over the rest wake the app
    /// no more than before. None until the app gives them.
    fn set_move_areas(&mut self, window: WindowId, areas: &[ContentRect]);

    /// Gives the pointer over `window`'s content `shape`; the arrow until
    /// the app asks for another.
    fn set_pointer_shape(&mut self, window: WindowId, shape: PointerShape);

    /// Turns the system's secure entry of the keyboard on or off, as the
    /// app's input is a password's: on the Mac, Secure Keyboard Entry,
    /// which keeps other apps from reading the keys. Off until the app
    /// turns it on, and off again as the app ends.
    fn set_secure_input(&mut self, on: bool);

    /// Whether the keys are recorded, as a field that records a shortcut
    /// has the keyboard: every key comes as it is, of the window with the
    /// focus, never through the input method, those of the menus' key
    /// equivalents too, whose items do not run meanwhile; but those that
    /// the system takes for itself, as Command-Tab. Off until the app turns
    /// it on.
    fn set_recording_keys(&mut self, on: bool);

    /// Whether a field that edits text has the keyboard: the keys of the
    /// menus' key equivalents that edit text, the arrows, Home, End,
    /// Delete and Forward Delete of Command, Option or Shift, come as keys
    /// of the window with the focus, whose field takes them, not as the
    /// menus' items, as macOS's text fields take them. Off until the app
    /// turns it on.
    fn set_editing_text(&mut self, on: bool);

    /// Gives the pointer over each of `areas` of `window`'s content its own
    /// shape, the first area over those after it, and all over the shape
    /// of the rest, in place of the areas before; none until the app asks.
    /// The pointer changes as it moves, without waking the app.
    fn set_pointer_areas(&mut self, window: WindowId, areas: &[PointerArea]);

    /// Holds the pointer over `window` at `shape`, wherever it goes over
    /// the window and whatever its areas, as a drag under way keeps the
    /// shape that it started of; `None` gives the areas and the content's
    /// shape the pointer back.
    fn hold_pointer(&mut self, window: WindowId, shape: Option<PointerShape>);

    /// Gives `window` the titlebar `titlebar`, of the system's title by
    /// default: its content's size then comes anew as
    /// [`WindowEvent::Resized`], of the titlebar's height and of the room
    /// of the window's buttons, as a titlebar of [`Titlebar::Tabs`] comes
    /// or goes; the system's of its title and of none are of one size.
    fn set_titlebar(&mut self, window: WindowId, titlebar: Titlebar);

    /// Keeps `width` points of `window`'s titlebar, right after the
    /// window's buttons, for the content's own small buttons there, which
    /// the system's title of [`Titlebar::Titled`] then leaves: on the Mac,
    /// the title stands centred in the window, starting past the room where
    /// the window is too narrow for it, cut. None until the app gives some;
    /// the other titlebars, of no system's title, take nothing of it.
    fn set_title_buttons_room(&mut self, window: WindowId, width: f64);

    /// The parts of `window`'s titlebar that are its content's, as the tabs
    /// of a bar that it draws there, in place of those before: a press
    /// there, its drags and its release come to the app, and the pointer's
    /// moves over the titlebar too while the window's titlebar is of
    /// [`Titlebar::Tabs`]. A press elsewhere on the titlebar is the
    /// window's, which a drag moves and a double click zooms or minimizes,
    /// as the system's settings say. None until the app gives them.
    fn set_titlebar_areas(&mut self, window: WindowId, areas: &[ContentRect]);

    /// Whether an accessibility client asked for the tree of `window`,
    /// which [`WindowEvent::AccessibilityAsked`] told: its changes go to
    /// [`Platform::update_accessibility`] from then on.
    fn accessibility_asked(&self, window: WindowId) -> bool;

    /// Gives the accessibility tree of `window` `update`: whole the first
    /// time after [`WindowEvent::AccessibilityAsked`], its nodes changed
    /// after; nothing before a client asked.
    fn update_accessibility(&mut self, window: WindowId, update: accesskit::TreeUpdate);

    /// Which Option keys act as Meta, the left one and the right one: their
    /// keys come as they are, never through the input method, so that a
    /// dead key that Option makes does not compose.
    fn set_option_as_meta(&mut self, left: bool, right: bool);

    /// Whether a held key that types a letter offers its accents, as the
    /// system's press and hold does on the Mac, or repeats as every other
    /// key does, from the next key on. `true` leaves it to the system, and
    /// to the user's own setting of it; `false` makes the held key repeat
    /// in the application alone, changing no setting of the system's.
    fn set_press_and_hold(&mut self, on: bool);

    /// Starts the application's updates, where it can update itself, as
    /// its bundle holds an updater on the Mac: a check for a newer version
    /// now and then, a day apart at least, while `check` holds, and those
    /// that [`Platform::check_for_updates`] asks. Whether the application
    /// can update itself; the updater may still be loading, out of the
    /// main thread, as the call returns. A second call changes nothing.
    fn start_updates(&mut self, check: bool) -> bool;

    /// Turns the updates' checks now and then on or off, once
    /// [`Platform::start_updates`] has started them.
    fn set_update_checks(&mut self, check: bool);

    /// Checks for a newer version now, and shows what it finds, a newer
    /// version to install or none, in the updater's own window; once the
    /// updater has loaded, for a check asked before. Nothing where the
    /// application cannot update itself.
    fn check_for_updates(&mut self);

    /// Opens the application's About panel, or brings it to the front: the
    /// platform's own, of the application's name, icon, version, build and
    /// copyright, with `about`'s credits.
    fn show_about(&mut self, about: &AboutPanel);

    /// The pixels of the image that `data` encodes, PNG, JPEG, GIF, TIFF
    /// or BMP, its
    /// first frame: RGBA, 8 bits a component in sRGB, premultiplied by
    /// their opacity, a row after the other from the top; none of data that
    /// does not decode, or of a platform that decodes none.
    fn decode_image(&self, data: &[u8]) -> Option<Pixels> {
        let _ = data;
        None
    }

    /// [`Platform::decode_image`] for any thread, so that images decode off
    /// the main thread; none of a platform that decodes on the main thread
    /// alone, through `decode_image`.
    fn image_decoder(&self) -> Option<ImageDecoder> {
        None
    }

    /// A decoder of the images of files at the size that they show at, for
    /// any thread: of every format that the system opens, its first image,
    /// upright as its orientation says, its size no more than its own, the
    /// shape of the asked size being its own; none of a platform that
    /// decodes none.
    fn image_sizer(&self) -> Option<ImageSizer> {
        None
    }

    /// Shows the image of the file at `icon` as the application's icon
    /// while it runs, where the system shows running applications, as the
    /// Dock and the application switcher on the Mac; or, with `None`, the
    /// application's own, as its bundle has it. What shows the application
    /// while it does not run, as the Finder, keeps its own.
    fn set_app_icon(&mut self, icon: Option<&Path>) -> Result<(), Error>;

    /// Asks for the user's attention while the application is not the
    /// active one, as the Dock's icon bounces once on the Mac; nothing
    /// while it is.
    fn request_attention(&mut self);

    /// Shows `badge`, a short text, as a count, on the application's icon,
    /// as the Dock's badge on the Mac, or takes it away, of `None`.
    fn set_badge(&mut self, badge: Option<&str>);

    /// Plays the system's alert sound, as the user chose it.
    fn play_alert_sound(&mut self);

    /// Shows a notification of the system's, of `title` and `body`, for
    /// `window`, of the app's number `id`: a click on it comes as
    /// [`AppEvent::NotificationClicked`] of both. The system may keep the
    /// notifications of an earlier launch, whose windows and numbers this
    /// launch has too: a click on one of them comes as none, and a new one
    /// takes none's place.
    /// The first asks the user for the permission to show them, which the
    /// system keeps; without it, nothing shows. On the Mac, the application
    /// needs its bundle's identifier: from outside its bundle, nothing shows.
    fn notify(&mut self, window: WindowId, id: u64, title: &str, body: &str);

    /// Gives the script or the shortcut that made the automation's request
    /// `id`, which came as [`AppEvent::Automation`], its answer; a request
    /// that does not wait, answered already, takes none.
    fn answer_automation(&mut self, id: u64, answer: automation::Answer);

    /// What `target`, a URL or an absolute path, is, and where it leads: a
    /// `file` URL is its path's, if it names this machine; a path's links
    /// and the system's aliases are followed, so that what the app decides
    /// by is what opens. A path that leads nowhere, a `file` URL of another
    /// machine and a text that is no URL fail. The platform tells the
    /// facts, and decides nothing: the app decides what opens, and how.
    fn resolve_target(&self, target: &str) -> Result<Target, Error>;

    /// What resolves a target as [`Platform::resolve_target`] does, from
    /// any thread, so that a path of a file system that does not answer,
    /// as a network's volume, holds no main thread.
    fn target_resolver(&self) -> TargetResolver;

    /// Opens `target`, as [`Platform::resolve_target`] told it, with the
    /// system's handler: a URL in its application, as the browser; a file
    /// in its application, and a directory in the file manager. A
    /// [`TargetKind::Program`] fails, and nothing runs.
    fn open(&mut self, target: &Target) -> Result<(), Error>;

    /// The system's name and version, as a report of a problem tells
    /// them: `macOS 27.2 (27C5032e)` on the Mac, its build in brackets.
    fn system_version(&self) -> String;

    /// Shows `target`, as [`Platform::resolve_target`] told it, a file, a
    /// directory or a program, in the file manager, selected; a URL fails.
    fn reveal(&mut self, target: &Target) -> Result<(), Error>;

    /// What gives the text of a target that [`Platform::quick_look`] would
    /// show the icon alone of, as a source file whose name tells the system
    /// nothing: a copy of the preview's own, which it shows in the file's
    /// place; none of a target whose preview the system has, of a URL, and
    /// of a file that holds no text. From any thread, as it reads the file.
    fn preview_texts(&self) -> PreviewTexts;

    /// Shows `target`, as [`Platform::resolve_target`] told it, in the
    /// system's preview, in place of what it shows, over `window`, which
    /// has the keyboard: what a file holds, a program's too, as nothing
    /// runs, a directory's summary, or the page of a URL of `http` or
    /// `https`, which the system loads; another URL fails. Of `text`, as
    /// [`Platform::preview_texts`] gave it, the preview shows that, under
    /// the file's name, and opens the file itself. The preview takes
    /// the keyboard until it closes, as the user has it or as the window
    /// hides or closes, which comes as [`AppEvent::QuickLookClosed`]. On the
    /// Mac, Quick Look.
    fn quick_look(
        &mut self,
        window: WindowId,
        target: &Target,
        text: Option<PreviewFile>,
    ) -> Result<(), Error>;

    /// Opens `path`, a file, in the system's text editor: the application
    /// that opens plain text, whatever the file's own type opens in. What
    /// fails once the system took the open on, as an editor that does not
    /// start, comes as [`AppEvent::OpenFailed`].
    fn open_in_text_editor(&mut self, path: &Path) -> Result<(), Error>;

    /// Moves the file `path` to the system's Trash, from which the user can
    /// put it back.
    fn trash(&mut self, path: &Path) -> Result<(), Error>;

    /// Shows the system's color panel of `color`, of its opacity's slider
    /// where `alpha`, or gives it `color` where it shows: each color that
    /// the user chooses in it comes as [`AppEvent::ColorPicked`], and its
    /// closing as [`AppEvent::ColorPanelClosed`]. On the Mac, `NSColorPanel`.
    fn show_color_panel(&mut self, color: PanelColor, alpha: bool);

    /// Closes the color panel, if it shows, of no
    /// [`AppEvent::ColorPanelClosed`].
    fn close_color_panel(&mut self);
}

/// A color of the color panel, in sRGB, of 8 bits a component.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PanelColor {
    /// Its red.
    pub red: u8,
    /// Its green.
    pub green: u8,
    /// Its blue.
    pub blue: u8,
    /// Its opacity.
    pub alpha: u8,
}

/// What the platform calls on the app, on the main thread.
///
/// A call never starts inside another: what the app causes during a call,
/// such as the focus that a new window takes, comes as an event once the
/// call returns.
pub trait Handler {
    /// The application started: the app opens its first window here.
    fn started(&mut self, platform: &mut dyn Platform);

    /// The application's launch ended: after [`Handler::started`], and after
    /// the events of the files, folders or links that the system started it
    /// to open, whose windows the app opened. What no first window needs
    /// comes here, so that the first windows show sooner.
    fn launched(&mut self, _platform: &mut dyn Platform) {}

    /// Something happened to the application.
    fn app_event(&mut self, platform: &mut dyn Platform, event: AppEvent);

    /// Something happened to one of the windows that the app opened, and has
    /// not closed.
    fn window_event(&mut self, platform: &mut dyn Platform, window: WindowId, event: WindowEvent);
}

/// What the platform could not do.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The application could not start.
    #[error("the application could not start: {0}")]
    Start(String),
    /// A window could not be opened.
    #[error("the window could not be opened: {0}")]
    Window(String),
    /// An image could not be read as the application's icon.
    #[error("the icon {0} could not be read")]
    Icon(String),
    /// A URL or a path could not be opened.
    #[error("{0} could not be opened: {1}")]
    Open(String, String),
    /// A file could not be moved to the Trash.
    #[error("{0} could not be moved to the Trash: {1}")]
    Trash(String, String),
}
