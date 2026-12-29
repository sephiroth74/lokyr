//! The terminal state: the screens with their cursor, the modes, and what
//! the parser's actions do to them.

mod annotations;
mod archive;
mod charsets;
mod cleared_prompt;
mod clipboard;
mod colors;
mod control;
mod csi;
mod cursor;
mod decorations;
mod desktop_notifications;
mod drags;
mod drops;
mod edit;
mod entered;
mod erase;
mod escape;
mod events;
mod folds;
mod gutter;
mod images;
mod keyboard;
mod kitty;
mod line_ends;
mod marks;
mod matches;
mod modes;
mod osc;
mod print;
mod prompt_click;
mod rectangles;
mod reports;
mod selection;
mod session_status;
mod sgr;
mod sixel;
mod snapshot;
mod status;
mod terminfo;
mod viewport;
mod window;

unstable! {
    pub use annotations::{Annotated, MOST_ANNOTATED_ROWS, MOST_ANNOTATIONS, MOST_NOTE};
}
unstable! {
    pub use charsets::{Charset, Charsets, Shift};
}
pub use clipboard::{ClipboardRequest, ClipboardTarget};
pub use colors::{ColorScheme, Colors, SPECIAL_COLORS};
unstable! {
    pub use decorations::{Decorated, Label, Look, MOST_DECORATIONS};
}
unstable! {
    pub use drags::{
        DragMessage,
        DragOffer,
        DragPicture,
        DragRequest,
        DragSource,
        Listed,
        MOST_DRAG_DATA,
        uri_list,
    };
}
unstable! {
    pub use drops::{
        DropAction,
        DropAnswer,
        DropData,
        DropMessage,
        DropRequest,
        DropTarget,
        MOST_DROP_REQUESTS,
    };
}
unstable! {
    pub use folds::{FoldMark, MOST_FOLDS, ShownRow, ViewRow};
}
unstable! {
    pub use gutter::{BlockMark, GutterKind, GutterMark, MOST_GUTTER_MARKS};
}
pub use images::{IMAGE_MEMORY, Image, ImageFormat, MOST_PIXELS, Part, Placed, Side, Source};
unstable! {
    pub use images::{MOST_PLACEMENTS, Placing, dimensions};
}
unstable! {
    pub use entered::{Entered, MOST_ENTERED, ShellNote};
}
pub use keyboard::KeyboardFlags;
pub use kitty::{ImageFile, ImageMedium};
unstable! {
    pub use line_ends::{
        LineEnd,
        LineEnds,
        MOST_LINE_ENDS,
        MOST_LINE_TEXT,
        MOST_TEXT_BYTES,
        MOST_TEXT_ENDS,
    };
}
unstable! {
    pub use marks::{CommandMarks, MOST_COMMANDS};
}
unstable! {
    pub use matches::{Highlighted, MatchCells};
}
pub use osc::{Event, Progress, WorkingDirectory};
unstable! {
    pub use prompt_click::{PromptClick, PromptClicks, PromptShell, TypedLine};
}
unstable! {
    pub use selection::{
        CellPin,
        RowCells,
        RowText,
        Selected,
        SelectedCells,
        SelectionShape,
        SelectionUnit,
        WORD_SEPARATORS,
    };
}
unstable! {
    pub use session_status::SessionStatus;
}
pub use snapshot::{Line, Snapshot, SnapshotCursor};
unstable! {
    pub use snapshot::MOST_STICKY_ROWS;
}
unstable! {
    pub use status::{MOST_REPORT, MOST_STATUSES, Status, StatusKind, StatusState};
}
pub use viewport::Scroll;
unstable! {
    pub use viewport::Origin;
}
pub use window::Window;

use std::ops::Range;
use std::sync::Arc;
use std::time::SystemTime;

use crate::page::{
    Cell, Content, Grow, PageList, PinId, Position, Rgb, RowFlag, Scrollback, Semantic, Style,
    StyleId, Width,
};
use crate::parser::{Handler, Params, Parser, StringEnd};
use crate::unicode::{Normalization, Segmenter, Tables, Widths};

/// The reply to DA: a VT220 with ANSI colors.
const DA1: &[u8] = b"\x1b[?62;22c";

/// The reply to DA of a terminal that keeps images: a VT220 with sixel
/// graphics and ANSI colors.
const DA1_SIXEL: &[u8] = b"\x1b[?62;4;22c";

/// What a terminal is made with.
#[derive(Clone, Debug)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub struct Options {
    /// The limits of the primary screen's scrollback. The alternate screen
    /// has none.
    pub scrollback: Scrollback,
    /// How the terminal counts the cells of text.
    pub widths: Widths,
    /// The normal form that printed text takes.
    pub normalization: Normalization,
    /// The `TERM` that programs see, which XTGETTCAP reports as `TN`:
    /// `xterm-256color` by default.
    pub term: String,
    /// The version that XTVERSION reports after the terminal's name: the
    /// crate's by default.
    pub version: String,
    /// Whether programs may read the title back (CSI 20 t and 21 t), the
    /// classic way of injecting text into a shell: off by default.
    pub title_reports: bool,
    /// Whether programs may ask to read the clipboard (OSC 52 with `?`),
    /// which the embedder still confirms: off by default.
    pub clipboard_reads: bool,
    /// Whether programs may ask for the checksum of a rectangle of the
    /// screen (DECRQCRA), through which a program can read the screen, cell
    /// by cell, what others wrote there too, as test suites do: off by
    /// default.
    pub rectangle_checksums: bool,
    /// The schemes that links (OSC 8) may have, in any case: `http`,
    /// `https`, `mailto` and `file` by default.
    pub link_schemes: Vec<String>,
    /// Whether programs may operate on the window, as xterm's
    /// `allowWindowOps` lets them: change the terminal's size (XTWINOPS 4
    /// t and 8 t, DECSLPP and DECSNLS), which the embedder then gives the
    /// window, iconify, move, maximize the window or make it fill the
    /// display, and ask where it is and how large the display is: off by
    /// default.
    pub window_ops: bool,
    /// Whether output brings the view back to the screen from the
    /// scrollback, where input always does: off by default, so that the
    /// view stays where it was scrolled to.
    pub scroll_on_output: bool,
    /// Whether alternate scroll (mode 1007) is on as the terminal starts,
    /// and as a full reset makes it again: off by default, as xterm's
    /// `alternateScroll` is.
    pub alternate_scroll: bool,
    /// The memory that the inline images that programs send take at most,
    /// in bytes, past which the oldest go: [`IMAGE_MEMORY`] by default, and
    /// none for 0, which shows no image.
    pub image_memory: usize,
    /// Whether the embedder reads the images that a program names by a
    /// file, a temporary file or shared memory (kitty's `t=f`, `t` and
    /// `s`), as [`Terminal::take_image_file`] gives them: off by default,
    /// which refuses them.
    pub image_files: bool,
    /// What tells the time, for a command's start and its end (OSC 133):
    /// the system's clock by default. A test gives one of its own, so that
    /// what it reads of a terminal is the same from run to run.
    pub clock: fn() -> SystemTime,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            scrollback: Scrollback::default(),
            widths: Widths::default(),
            normalization: Normalization::default(),
            term: "xterm-256color".to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            title_reports: false,
            clipboard_reads: false,
            rectangle_checksums: false,
            link_schemes: ["http", "https", "mailto", "file"]
                .map(str::to_owned)
                .to_vec(),
            window_ops: false,
            scroll_on_output: false,
            alternate_scroll: false,
            image_memory: IMAGE_MEMORY,
            image_files: false,
            clock: SystemTime::now,
        }
    }
}

/// The most columns, or rows, that a program can ask the terminal to take.
pub const ASKED_SIZE: u16 = 1000;

/// Where the cursor of a screen is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub struct Cursor {
    /// The column, from 0.
    pub x: u16,
    /// The row of the screen, from 0.
    pub y: u16,
    /// Printing reached the right margin: the cursor stays on the last
    /// column, and the next character goes to the next row first.
    pub pending_wrap: bool,
}

/// What a shell draws again of its prompt once the terminal's size
/// changes, as `OSC 133 ; A`'s `redraw` option tells it: kitty's `0` and
/// `1`, and Ghostty's `last`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Redraw {
    /// The whole prompt, as zsh does: `redraw=1`, and the default.
    #[default]
    Whole,
    /// Its last line alone, as bash does: `redraw=last`.
    Last,
    /// Nothing: `redraw=0`.
    Nothing,
}

/// The shape of the cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub enum CursorShape {
    /// A block over the cell.
    Block,
    /// A line under the cell.
    Underline,
    /// A bar at the left of the cell.
    Bar,
}

/// How the cursor looks, as a program sets it with DECSCUSR.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub struct CursorStyle {
    /// Its shape.
    pub shape: CursorShape,
    /// Whether it blinks.
    pub blinking: bool,
}

unstable! {
/// Whether a block's prompt rows, pinned at the view's top, stay while its
/// command runs and the view shows the screen, where its program draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StickyWhileRunning {
    /// They stay as its output scrolls past its prompt, and go once its
    /// program draws at the screen's top, under them.
    #[default]
    Auto,
    /// They stay, over what its program draws at the screen's top too.
    Always,
    /// They go while it runs.
    Never,
}
}

/// Which mouse events a program asks for (modes 9, 1000, 1002 and 1003).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub enum MouseTracking {
    /// None.
    #[default]
    None,
    /// Presses only, as X10 sent them (9).
    X10,
    /// Presses and releases (1000).
    Normal,
    /// Presses, releases, and motion with a button down (1002).
    ButtonEvent,
    /// Presses, releases, and any motion (1003).
    AnyEvent,
}

/// How mouse events are encoded (modes 1006 and 1016).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub enum MouseEncoding {
    /// Bytes after `CSI M`, as X10 encoded them.
    #[default]
    X10,
    /// `CSI <` with decimal numbers, in cells (1006).
    Sgr,
    /// The same, in pixels (1016).
    SgrPixels,
}

/// The modes that change what keys, the mouse and pastes send to the
/// program.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub struct InputModes {
    /// The cursor keys send application sequences (DECCKM, mode 1).
    pub cursor_keys_application: bool,
    /// The keypad sends application sequences (DECKPAM, rather than
    /// DECKPNM).
    pub keypad_application: bool,
    /// Return sends CR LF rather than CR (LNM).
    pub newline: bool,
    /// The mouse events the program asks for.
    pub mouse_tracking: MouseTracking,
    /// How they are encoded.
    pub mouse_encoding: MouseEncoding,
    /// Focus changes send `CSI I` and `CSI O` (mode 1004).
    pub focus_events: bool,
    /// On the alternate screen, the wheel sends cursor keys (mode 1007).
    pub alternate_scroll: bool,
    /// Meta, or Option, sends ESC before the key (mode 1036).
    pub meta_sends_escape: bool,
    /// Pastes come between `CSI 200 ~` and `CSI 201 ~` (mode 2004).
    pub bracketed_paste: bool,
    /// Backspace sends BS, and Control with it DEL, rather than the other
    /// way round (DECBKM, mode 67).
    pub backspace_sends_bs: bool,
    /// xterm's `modifyOtherKeys`, which `CSI > 4 ; n m` sets: 0, keys as
    /// usual; 1, the keys whose usual sequence would lose a modifier as
    /// `CSI 27 ; modifiers ; code ~`; 2, every modified key so.
    pub modify_other_keys: u8,
}

/// The margins: the rows from `top` to `bottom` and the columns from `left`
/// to `right`, all included, within which the screen scrolls and origin
/// mode places the cursor. The whole screen until a program sets them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Margins {
    top: u16,
    bottom: u16,
    left: u16,
    right: u16,
}

impl Margins {
    /// The margins of the whole of a screen of `cols` columns and `rows`
    /// rows.
    fn screen(cols: u16, rows: u16) -> Self {
        Self {
            top: 0,
            bottom: rows - 1,
            left: 0,
            right: cols - 1,
        }
    }

    /// The columns from the left margin to the right one.
    fn columns(self) -> Range<u16> {
        self.left..self.right + 1
    }

    /// Whether column `x` is between the left and right margins.
    fn has_column(self, x: u16) -> bool {
        (self.left..=self.right).contains(&x)
    }

    /// Whether the left and right margins are the edges of a screen of
    /// `cols` columns.
    fn is_full_width(self, cols: u16) -> bool {
        self.left == 0 && self.right == cols - 1
    }
}

/// How a scroll of the region up goes, of the margins, the screen's size
/// and the screen in use, which the terminal keeps as they change, so that
/// a line feed at the bottom margin tests one value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RegionScroll {
    /// The margins hold the whole screen, which scrolls, its top rows into
    /// the scrollback.
    Screen,
    /// A region of whole rows from the first: the whole screen scrolls, its
    /// top rows into the scrollback, and the rows below move back. On the
    /// primary screen, whatever the rows below; on the alternate, of few
    /// rows below, as a status line leaves, where it is the faster.
    Below,
    /// The alternate screen's region of whole rows, of few rows outside
    /// it: the whole screen scrolls, and the rows outside move back.
    Outside,
    /// As [`RegionScroll::Outside`], of more rows outside, though fewer
    /// than in it: the region's rows rotate in their page, if one holds
    /// them, or the whole screen scrolls.
    Rotate,
    /// Any other region: its rows shift, between the left and right
    /// margins.
    Shift,
}

/// What DECSC saves of a screen, and DECRC brings back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SavedCursor {
    cursor: Cursor,
    pen: Style,
    charsets: Charsets,
    origin: bool,
    protected: bool,
}

/// A screen: its rows, its cursor, the cursor that DECSC saved, if any,
/// and the flags of the kitty keyboard protocol. Each screen keeps its own.
#[derive(Debug)]
struct Screen {
    rows: PageList,
    cursor: Cursor,
    saved: Option<SavedCursor>,
    keyboard: keyboard::KeyboardStack,
}

/// The cell where the last cluster was printed, which a codepoint that
/// joins the cluster goes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cluster {
    x: u16,
    y: u16,
}

/// A terminal: what programs see, and what they change by writing to it.
///
/// [`Terminal::feed`] gives it the bytes that programs write. It
/// implements [`Handler`] too, so that a [`Parser`] of the caller's can
/// drive it.
#[derive(Debug)]
pub struct Terminal {
    cols: u16,
    rows: u16,
    primary: Screen,
    alternate: Screen,
    alternate_active: bool,
    widths: Widths,
    normalization: Normalization,
    /// The codepoints of a cluster being normalized, and its normal form,
    /// kept to be reused.
    scratch: (Vec<char>, Vec<char>),
    /// The buffers of a stretch being printed, kept to be reused.
    stretch: print::Stretch,
    /// The style that printed text takes.
    pen: Style,
    /// Whether the pen is the default style, which printed text then takes
    /// without the page's table: [`Terminal::pen_changed`] keeps it.
    pen_default: bool,
    /// The id that the pen's style last had in a page, which the next page
    /// written to is likely to give it too.
    pen_id: StyleId,
    /// Whether printed text is protected from the erases (DECSCA, or SPA
    /// and EPA).
    protected: bool,
    /// Whether the protection is ISO's, which SPA set, and which ED, EL and
    /// ECH respect, rather than DEC's, which DECSCA set, and which the
    /// selective erases respect.
    iso_protection: bool,
    /// Autowrap (DECAWM): printing past the right margin goes on to the
    /// next row.
    autowrap: bool,
    /// xterm's fix for a bug of curses (mode 41): a tab at a pending wrap
    /// wraps first.
    tab_wraps: bool,
    /// Insert mode (IRM): printing pushes the cells after it to the right.
    insert: bool,
    /// Whether each column is a tab stop.
    tab_stops: Box<[bool]>,
    margins: Margins,
    /// How the region scrolls, of the margins, the size and the screen in
    /// use, which [`Terminal::set_margins`] and the switch of screens keep.
    region_scroll: RegionScroll,
    /// Left and right margin mode (DECLRMM): DECSLRM can set the left and
    /// right margins, which are otherwise the edges of the screen.
    left_right_margins: bool,
    /// Origin mode (DECOM): the cursor's positions count from the top left
    /// of the margins, and stay within them.
    origin: bool,
    /// How a program asked the cursor to look; `None` leaves it to the
    /// configuration.
    cursor_style: Option<CursorStyle>,
    charsets: Charsets,
    input: InputModes,
    /// Reverse video (DECSCNM, mode 5): the screen's colors swap.
    reverse_video: bool,
    /// The cursor shows (DECTCEM, mode 25).
    cursor_visible: bool,
    /// The cursor blinks (mode 12).
    cursor_blink: bool,
    /// Smooth scrolling (DECSCLM, mode 4), which a program asks for and the
    /// screen keeps for whoever draws it; it scrolls at once.
    smooth_scroll: bool,
    /// The conformance level that DECSCL set, 61 or 62: 62 at first, the
    /// VT220 that DA tells of.
    conformance: u16,
    /// The extent of the attribute changes in rectangles that DECSACE set:
    /// 0 or 1 the stream of characters, 2 the rectangle.
    attribute_extent: u16,
    /// Whether DECCOLM may switch between 80 and 132 columns (mode 40),
    /// whether it did to 132 (mode 3), and whether the switch keeps the
    /// screen rather than erase it (DECNCSM, mode 95).
    column_switch: bool,
    columns_132: bool,
    keep_screen: bool,
    /// The DEC private modes that XTSAVE saved, with their states, for
    /// XTRESTORE.
    saved_modes: Vec<(u16, bool)>,
    /// Reverse wraparound (mode 45): with autowrap, moving left past the
    /// left margin goes on at the end of the row above, when that row wraps
    /// into this one.
    reverse_wrap: bool,
    /// Extended reverse wraparound (mode 1045), xterm's mode 45 as it was:
    /// with autowrap, moving left past the left margin goes on at the end
    /// of the row above, whether it wraps or not, and past the top margin
    /// at the end of the bottom one.
    reverse_wrap_extended: bool,
    /// Synchronized output (mode 2026): the screen should not be drawn
    /// until the program ends the update.
    synchronized_output: bool,
    /// The reports of the color scheme (mode 2031): as the theme's colors
    /// change, the program is told their scheme, as `CSI ? 996 n` answers.
    color_scheme_reports: bool,
    /// How many synchronized updates programs started.
    synchronized_updates: u64,
    /// The widths the terminal was made with, which RIS brings back after
    /// mode 2027 changed them.
    configured_widths: Widths,
    /// Whether alternate scroll is on as the terminal starts.
    configured_alternate_scroll: bool,
    /// What the terminal sends back to the program, such as replies to
    /// queries, for the embedder to write to the PTY.
    replies: Vec<u8>,
    /// The bytes of the replies to queries among them, which the limit of
    /// the replies counts.
    reply_bytes: usize,
    /// The `TERM` that programs see.
    term: String,
    /// The version that XTVERSION reports.
    version: String,
    /// Whether programs may read the title back.
    title_reports: bool,
    /// Whether programs may ask to read the clipboard.
    clipboard_reads: bool,
    /// Whether programs may ask for the checksum of a rectangle.
    rectangle_checksums: bool,
    /// The schemes that links may have.
    link_schemes: Vec<String>,
    /// Whether programs may operate on the window.
    window_ops: bool,
    /// The width that the embedder gave last, and the scrollback's limit as
    /// it was configured, which the sizes that programs set start from.
    given_cols: u16,
    scrollback_limit: usize,
    /// The link that the text printed next is part of (OSC 8).
    link: osc::Link,
    /// The zone of the text printed next (OSC 133).
    zone: Semantic,
    /// What the shell draws again of its prompt on a resize (OSC 133).
    redraw: Redraw,
    /// Whether the shell tells more of its prompts than their starts (OSC
    /// 133's `B` of its input, `C` of its commands, or how it draws its
    /// prompt again, `redraw`), so that a resize clears its prompt: one of
    /// `A` alone runs its commands of their output in its prompt's zone.
    /// A prompt's start of no `redraw` that comes while a command runs sets
    /// it back, as a nested shell's, after `ssh` or `exec`, may tell its
    /// starts alone; until that shell tells more.
    prompts_told: bool,
    /// The prompt that a resize cleared, which the screen shows until the
    /// shell draws it again.
    cleared_prompt: Option<cleared_prompt::ClearedPrompt>,
    /// Whether a command that the shell marked with OSC 133's `C` runs, of
    /// no `D` told since: a prompt's start meanwhile is a program's, as a
    /// nested shell's.
    command_running: bool,
    /// Whether the command that runs drew at the screen's top since its
    /// output began: its program put the cursor into the rows that a
    /// sticky header of its block's prompt covers, as a pager, `watch` or
    /// a remote shell's `clear` does, which the header then leaves
    /// uncovered while the view shows the screen.
    drew_at_top: bool,
    /// The number of the primary screen's row where the cursor was as the
    /// command that runs had the keys send it the application's sequences,
    /// until it gives them back: what it printed since starts there, as a
    /// pager's page that it prints line after line.
    keys_taken_at: Option<i64>,
    /// The status of the last command that ended, as OSC 133's `D` tells
    /// it.
    command_status: Option<i32>,
    /// The commands that the shell marked, of the primary screen.
    commands: marks::Commands,
    /// Whether the output read is an archive, as
    /// [`Terminal::set_reading_archive`] tells, which RIS keeps.
    reading_archive: bool,
    /// The token of the terminal's own shell, as
    /// [`Terminal::set_shell_token`] gives it, which RIS keeps.
    shell_token: Option<Box<[u8]>>,
    /// Whether a mark told that token, from which a command is the own
    /// shell's only of its token, as [`Terminal::tells_shell_token`] has
    /// it; RIS keeps it.
    shell_told_token: bool,
    /// The cell where the shell's note of its token came, since which no
    /// other mark of OSC 133 did: the next prompt's start is its own, if
    /// no row from the note's to the cursor's holds anything, as
    /// [`Terminal::take_own_prompt_note`] reads them at that mark, so that
    /// a line feed reads nothing of it.
    own_prompt_note: Option<PinId>,
    /// The commands' lines that wait for the embedder, and the own shell's
    /// notes of itself, which RIS keeps.
    entering: entered::Entering,
    /// The theme's colors, which the resets bring back, and the colors
    /// now, which programs can change.
    default_colors: Colors,
    colors: Colors,
    /// The size of a cell in pixels, width then height, once the embedder
    /// knows it.
    cell_size: Option<(u16, u16)>,
    /// What the terminal knows of its window, the display's size in pixels
    /// once the embedder tells it, and the size before the window was
    /// maximized or filled the display, to bring back.
    window: Window,
    display_size: Option<(u16, u16)>,
    restored_size: Option<(u16, u16)>,
    /// The window's title (OSC 2) and the icon's (OSC 1).
    title: String,
    icon_title: String,
    /// The bytes of the window's title and the icon's as CSI 21 t and 20 t
    /// report them, which [`Terminal::titles_changed`] keeps, so that a
    /// report that the replies have no room for goes without being made.
    reported_titles: (usize, usize),
    /// The titles that CSI 22 t pushed, the latest last.
    title_stack: Vec<(Option<String>, Option<String>)>,
    /// xterm's title modes 0 and 1: titles are set, and reported, in
    /// hexadecimal.
    hex_titles: bool,
    hex_title_reports: bool,
    /// The OSC string being read.
    osc: Vec<u8>,
    /// What the embedder has to act on, oldest first.
    events: events::Events,
    /// The working directory that OSC 7 gave last, which the commands that
    /// start share.
    working_directory: Option<Arc<WorkingDirectory>>,
    /// The tab's color, from OSC 6;1.
    tab_color: Option<Rgb>,
    /// The programs' statuses that OSC 7501 told, from the least recently
    /// updated.
    statuses: Vec<Status>,
    /// The session's status that OSC 21337 told.
    session_status: SessionStatus,
    /// What the program asked of the drags over it, as OSC 72 told.
    drops: drops::Drops,
    /// What it offers to drag from it, as OSC 72 told.
    drags: drags::Drags,
    /// How the shell's line editor takes a click in its command line, as
    /// its last prompt announced it.
    prompt_clicks: Option<PromptClicks>,
    /// The right prompt that the shell draws, from its start (OSC 133
    /// `P;k=r`) until the input goes on, `B`, or the line's end.
    right_prompt: Option<prompt_click::RightPrompt>,
    /// The notifications of OSC 99 whose last part has not come.
    held_notifications: Vec<desktop_notifications::Held>,
    /// The DCS query being read, DECRQSS's or XTGETTCAP's, and its bytes.
    query: Option<reports::Query>,
    query_bytes: Vec<u8>,
    /// Where the clusters of the printed text start.
    segmenter: Segmenter,
    /// The last cluster printed, until the cursor moves.
    cluster: Option<Cluster>,
    /// The last character given to print, before the character sets, which
    /// REP repeats.
    last_printed: Option<char>,
    bells: u64,
    /// The first row of the primary screen's view, pinned, while the view
    /// is above the screen; `None` while it shows the screen.
    viewport: Option<PinId>,
    /// The share of a row that the view is scrolled past its first row, as
    /// a scroll by a fraction of a row left it, and where the view's rows
    /// were then: no share once they are elsewhere.
    fraction: Option<(viewport::Origin, f32)>,
    /// Whether output brings the view back to the screen.
    scroll_on_output: bool,
    /// The selection, if there is one.
    selection: Option<selection::Selection>,
    /// The cell that a selection by the mouse grows from, if one was
    /// anchored.
    selection_anchor: Option<selection::CellPin>,
    /// The cell that the embedder marked, as the one that a menu opened
    /// on, if one was.
    cell_mark: Option<selection::CellPin>,
    /// A cursor of the embedder's, which takes the place of the terminal's
    /// in the snapshots, as [`Terminal::hold_cursor`] pins it.
    held_cursor: Option<selection::CellPin>,
    /// The decorations that the embedder laid over the text.
    decorations: Vec<decorations::Decoration>,
    /// The annotations of the user's, of the primary screen.
    annotations: Vec<annotations::Annotation>,
    /// The next annotation's id, which RIS keeps.
    next_annotation: u64,
    /// The primary screen's rows' epoch and scrolls as the annotations'
    /// text was last looked at, so that the next look takes the rows that
    /// left the screen since too, whose text a program may have written
    /// over first; none before the first look, which takes every row.
    annotations_looked: Option<(u64, u64)>,
    /// The annotations' starts that an archive's reading met, waiting for
    /// their ends.
    archived_starts: Vec<annotations::ArchivedStart>,
    /// The gutter's marks that the embedder laid.
    gutter: Vec<gutter::Laid>,
    /// Whether it notes the ends of the lines that line feeds end, as an
    /// embedder asks, which RIS keeps.
    noting_line_ends: bool,
    /// The ends noted since the embedder last took them, each of the line's
    /// text or of a pin of its last row.
    line_ends: Vec<line_ends::Noted>,
    /// The texts of the ends noted, one after the other.
    line_ends_text: Vec<u8>,
    /// How many of the ends noted are of rows, each of a pin.
    line_end_rows: usize,
    /// The text of the cursor's line as printing writes it, while the
    /// terminal notes the lines' ends.
    line_text: line_ends::LineText,
    /// The folds of the primary screen, in their rows' order.
    folds: Vec<folds::Fold>,
    /// Whether the snapshot takes the line typed at the shell's prompt, as
    /// an embedder asks, which RIS keeps.
    snapshots_typed_line: bool,
    /// Whether the last input was a key that the shell waits for the rest
    /// of, as [`Terminal::note_input`] takes it.
    input_waits: bool,
    /// Whether the snapshot pins the prompt rows of the block whose output
    /// the view's top shows, as an embedder asks, which RIS keeps.
    sticky_prompts: bool,
    /// Whether they stay while the block's command runs and the view shows
    /// the screen, as an embedder asks, which RIS keeps.
    sticky_while_running: StickyWhileRunning,
    /// Whether a blank row comes before each prompt that follows a command
    /// that ended, as an embedder asks, which RIS keeps.
    block_spacing: bool,
    /// The matches of the searches that the embedder keeps, few at once.
    matches: Vec<matches::Matches>,
    /// The search whose matches' rows alone the primary screen's view
    /// shows, each run of the rows between them a blank row, as a view of
    /// folds shows a fold; none of the view as it is.
    filter: Option<u64>,
    /// The rows that the filter shows, as the view last found them, which
    /// a change of the matches or of the rows' numbering finds anew.
    filter_cache: std::cell::RefCell<matches::FilterCache>,
    /// A count of the changes of the matches that the terminal keeps, which
    /// tells the filter's cache stale.
    matches_revision: u64,
    /// The inline images that programs sent, and their placements.
    images: images::Images,
    /// kitty's graphics protocol's APC string and transmission under way.
    graphics: kitty::Graphics,
    /// The sixel image under way.
    sixel: Option<Box<sixel::Decoder>>,
    /// The colors' registers that sixel images share while mode 1070 is
    /// reset, of none their first colors.
    sixel_registers: Option<sixel::Registers>,
    /// Whether each sixel image has registers of its own, of their first
    /// colors, rather than the shared ones, as mode 1070 sets.
    private_sixel_registers: bool,
    /// Whether sixel's display mode (DECSDM, mode 80) is set: a sixel
    /// image shows at the screen's top left, of the rows that it has, and
    /// leaves the cursor where it was.
    sixel_display: bool,
    /// Whether the cursor goes past a sixel image, of mode 8452, rather
    /// than back to its first column.
    sixel_beside: bool,
    /// The colors' registers that a sixel image has, which XTSMGRAPHICS
    /// sets.
    sixel_colors: usize,
    /// The parser of [`Terminal::feed`], made at its first bytes: a terminal
    /// that a parser of the caller's drives holds none.
    parser: Option<Box<Parser>>,
    /// What tells the time, as [`Options::clock`] gave it.
    clock: fn() -> SystemTime,
}

impl Terminal {
    /// A terminal of `cols` columns and `rows` rows, at least two columns,
    /// so that a wide character always fits, and one row, with empty
    /// screens and the cursor at the top left.
    pub fn new(cols: u16, rows: u16, options: Options) -> Self {
        let (cols, rows) = (cols.max(2), rows.max(1));
        let screen = |scrollback| Screen {
            rows: PageList::new(cols, rows, scrollback),
            cursor: Cursor::default(),
            saved: None,
            keyboard: keyboard::KeyboardStack::default(),
        };
        let no_scrollback = Scrollback {
            limit: 0,
            budget: options.scrollback.budget.clone(),
        };
        let scrollback_limit = options.scrollback.limit;
        Self {
            cols,
            rows,
            primary: screen(options.scrollback),
            alternate: screen(no_scrollback),
            alternate_active: false,
            widths: options.widths,
            normalization: options.normalization,
            scratch: (Vec::new(), Vec::new()),
            stretch: print::Stretch::default(),
            pen: Style::DEFAULT,
            pen_default: true,
            pen_id: StyleId::DEFAULT,
            protected: false,
            iso_protection: false,
            autowrap: true,
            tab_wraps: false,
            insert: false,
            tab_stops: (0..cols).map(|x| x > 0 && x.is_multiple_of(8)).collect(),
            margins: Margins::screen(cols, rows),
            region_scroll: RegionScroll::Screen,
            left_right_margins: false,
            origin: false,
            cursor_style: None,
            charsets: Charsets::default(),
            input: InputModes {
                alternate_scroll: options.alternate_scroll,
                ..InputModes::default()
            },
            reverse_video: false,
            cursor_visible: true,
            cursor_blink: false,
            smooth_scroll: false,
            conformance: 62,
            attribute_extent: 0,
            column_switch: false,
            columns_132: false,
            keep_screen: false,
            saved_modes: Vec::new(),
            reverse_wrap: false,
            reverse_wrap_extended: false,
            synchronized_output: false,
            color_scheme_reports: false,
            synchronized_updates: 0,
            configured_widths: options.widths,
            configured_alternate_scroll: options.alternate_scroll,
            replies: Vec::new(),
            reply_bytes: 0,
            term: options.term,
            version: options.version,
            title_reports: options.title_reports,
            clipboard_reads: options.clipboard_reads,
            rectangle_checksums: options.rectangle_checksums,
            link_schemes: options.link_schemes,
            window_ops: options.window_ops,
            given_cols: cols,
            scrollback_limit,
            link: osc::Link::default(),
            zone: Semantic::Output,
            redraw: Redraw::Whole,
            prompts_told: false,
            cleared_prompt: None,
            command_running: false,
            drew_at_top: false,
            keys_taken_at: None,
            command_status: None,
            commands: marks::Commands::default(),
            reading_archive: false,
            shell_token: None,
            shell_told_token: false,
            own_prompt_note: None,
            entering: entered::Entering::default(),
            default_colors: Colors::default(),
            colors: Colors::default(),
            cell_size: None,
            window: Window::default(),
            display_size: None,
            restored_size: None,
            title: String::new(),
            icon_title: String::new(),
            reported_titles: (0, 0),
            title_stack: Vec::new(),
            hex_titles: false,
            hex_title_reports: false,
            query: None,
            query_bytes: Vec::new(),
            osc: Vec::new(),
            events: events::Events::default(),
            working_directory: None,
            tab_color: None,
            statuses: Vec::new(),
            session_status: SessionStatus::default(),
            drops: drops::Drops::default(),
            drags: drags::Drags::default(),
            prompt_clicks: None,
            right_prompt: None,
            held_notifications: Vec::new(),
            segmenter: Segmenter::new(),
            cluster: None,
            last_printed: None,
            bells: 0,
            viewport: None,
            fraction: None,
            scroll_on_output: options.scroll_on_output,
            selection: None,
            selection_anchor: None,
            cell_mark: None,
            held_cursor: None,
            decorations: Vec::new(),
            annotations: Vec::new(),
            next_annotation: 0,
            annotations_looked: None,
            archived_starts: Vec::new(),
            gutter: Vec::new(),
            noting_line_ends: false,
            line_ends: Vec::new(),
            line_ends_text: Vec::new(),
            line_end_rows: 0,
            line_text: line_ends::LineText::default(),
            folds: Vec::new(),
            snapshots_typed_line: false,
            input_waits: false,
            sticky_prompts: false,
            sticky_while_running: StickyWhileRunning::Auto,
            block_spacing: false,
            matches: Vec::new(),
            filter: None,
            filter_cache: std::cell::RefCell::default(),
            matches_revision: 0,
            images: images::Images::new(options.image_memory),
            graphics: kitty::Graphics::new(options.image_files),
            sixel: None,
            sixel_registers: None,
            private_sixel_registers: true,
            sixel_display: false,
            sixel_beside: false,
            sixel_colors: sixel::REGISTERS,
            parser: None,
            clock: options.clock,
        }
    }

    /// Gives the terminal `bytes` that a program wrote, as they come from
    /// the PTY. The terminal parses them with a parser of its own, which
    /// keeps its state from one call to the next, so that the bytes can be
    /// split anywhere, in the middle of an escape sequence or of a
    /// character too.
    ///
    /// What the terminal owes the program afterwards is in
    /// [`Terminal::take_replies`], to write to the PTY, and what the
    /// embedder has to act on in [`Terminal::take_events`].
    ///
    /// ```
    /// use lokyr_vt_core::terminal::{Options, Terminal};
    ///
    /// let mut terminal = Terminal::new(80, 24, Options::default());
    /// // Bold red text, split in the middle of a sequence.
    /// terminal.feed(b"\x1b[1;3");
    /// terminal.feed(b"1mhello\x1b[0m, world\r\n");
    /// assert_eq!(terminal.row_text(0), "hello, world");
    ///
    /// // A program asks where the cursor is: the answer goes back to it.
    /// terminal.feed(b"\x1b[6n");
    /// assert_eq!(terminal.take_replies(), b"\x1b[2;1R");
    /// ```
    ///
    /// A caller that keeps a [`Parser`] of its own, for its limits or for
    /// another [`Handler`] beside the terminal, gives the terminal to
    /// [`Parser::advance`] instead: one stream of bytes goes one way or the
    /// other, never both, as each parser holds the state of what it read.
    pub fn feed(&mut self, bytes: &[u8]) {
        let mut parser = self.parser.take().unwrap_or_default();
        parser.advance(self, bytes);
        self.parser = Some(parser);
    }

    /// How many columns the screens have.
    pub fn cols(&self) -> u16 {
        self.cols
    }

    /// How many rows the screens have.
    pub fn rows(&self) -> u16 {
        self.rows
    }

    /// The cursor of the active screen.
    pub fn cursor(&self) -> Cursor {
        self.screen().cursor
    }

    unstable! {
    /// The rows of the active screen, with the scrollback on the primary
    /// one.
    pub fn screen_rows(&self) -> &PageList {
        &self.screen().rows
    }
    }

    unstable! {
    /// The rows of the active screen, to pin cells in, as search and
    /// selection do. Laying the rows out, by scrolling,
    /// resizing or reflowing them, is the terminal's: doing it here would
    /// leave its cursor and margins behind.
    pub fn screen_rows_mut(&mut self) -> &mut PageList {
        &mut self.screen_mut().rows
    }
    }

    unstable! {
    /// The rows of the screen that is not active: the primary one, with
    /// its scrollback, while the alternate one is active, and the other way
    /// around.
    pub fn inactive_screen_rows(&self) -> &PageList {
        if self.alternate_active {
            &self.primary.rows
        } else {
            &self.alternate.rows
        }
    }
    }

    /// Whether the alternate screen is the active one.
    pub fn is_alternate_screen(&self) -> bool {
        self.alternate_active
    }

    unstable! {
    /// The rows of the alternate screen, or of the primary one with its
    /// scrollback, whichever is active, as a look at the lines that output
    /// completed on the screen that it then left reads them.
    pub fn rows_of(&self, alternate: bool) -> &PageList {
        if alternate {
            &self.alternate.rows
        } else {
            &self.primary.rows
        }
    }
    }

    unstable! {
    /// The cursor that DECSC saved on the primary screen, if any, which
    /// leaving the alternate screen with 1049 brings back.
    pub fn primary_saved_cursor(&self) -> Option<Cursor> {
        self.primary.saved.map(|saved| saved.cursor)
    }
    }

    unstable! {
    /// Makes the alternate screen, or the primary one, the active one. Each
    /// keeps its rows and its cursor.
    pub fn set_alternate_screen(&mut self, alternate: bool) {
        // The alternate screen shows whole, and the view comes back to the
        // primary one's screen with it.
        if alternate {
            self.set_viewport_offset(0);
        }
        // The selection is the other screen's.
        if alternate != self.alternate_active {
            self.clear_selection();
        }
        let switched = alternate != self.alternate_active;
        self.alternate_active = alternate;
        // The screen's rows that a resize wrote anew while it was the other.
        if switched {
            self.flag_carving_rows();
        }
        self.region_scroll = self.region_scroll_now();
        self.moved();
    }
    }

    /// How the terminal counts the cells of text.
    pub fn widths(&self) -> Widths {
        self.widths
    }

    /// The normal form that printed text takes.
    pub fn normalization(&self) -> Normalization {
        self.normalization
    }

    /// Sets the width tables that the terminal counts text by, and whether
    /// East Asian Ambiguous characters take two cells, from the next
    /// character on, and as a full reset brings the widths back; the mode
    /// that a program set, by clusters or by codepoints, stays.
    pub fn set_width_tables(&mut self, tables: Tables, ambiguous_wide: bool) {
        for widths in [&mut self.widths, &mut self.configured_widths] {
            widths.tables = tables;
            widths.ambiguous_wide = ambiguous_wide;
        }
    }

    /// Sets the normal form that printed text takes, from the next
    /// character on.
    pub fn set_normalization(&mut self, normalization: Normalization) {
        self.normalization = normalization;
    }

    unstable! {
    /// The style that printed text takes.
    pub fn pen(&self) -> &Style {
        &self.pen
    }
    }

    unstable! {
    /// Sets the style that printed text takes.
    pub fn set_pen(&mut self, style: Style) {
        self.pen = style;
        self.pen_changed();
    }
    }

    /// Notes whether the pen, which has just changed, is the default style.
    fn pen_changed(&mut self) {
        self.pen_default = self.pen == Style::DEFAULT;
    }

    /// Gives the terminal `cols` columns and `rows` rows, at least two
    /// columns and one row, as [`Terminal::new`] has them. The primary
    /// screen rewraps its lines, as `PageList::reflow`
    /// does; the alternate screen's are cut or extended, as
    /// `PageList::resize` does, its new rows at the bottom. Each cursor
    /// follows its cell, and the cursors that DECSC saved follow theirs,
    /// coming back within the screen when their text has gone; a wrap stays
    /// pending only at the last column, and otherwise goes on in the cell
    /// after. The margins become the whole screen, the tab stops go on
    /// every eight columns past the old width, and the cluster being
    /// printed ends.
    ///
    /// The width becomes the embedder's, which the sizes that programs set
    /// are measured against, and the scrollback's limit the configured one.
    /// A resize to the size that the terminal has changes nothing, so that
    /// the embedder, giving the window and the PTY a size that a program
    /// set, leaves the program's width a program's, and the scrollback the
    /// rows that it kept there.
    pub fn resize(&mut self, cols: u16, rows: u16) {
        if (cols.max(2), rows.max(1)) == (self.cols, self.rows) {
            return;
        }
        self.leave_line_text();
        self.clear_prompt(cols);
        self.resize_screens(cols, rows);
        self.show_cleared_prompt();
        self.flag_carving_rows();
        self.given_cols = self.cols;
        let limit = self.scrollback_limit;
        self.primary.rows.set_scrollback_limit(limit);
        // A taller screen that took the view's first row brings the view to
        // the screen, which it follows from now on.
        self.settle_viewport();
        self.resized_selection();
    }

    /// Clears the prompt that the cursor is in, as semantic prompts mark it,
    /// from the row where it starts to the bottom of the screen, before a
    /// resize: the shell draws it again once it learns the new size, from
    /// as many rows above the cursor as it took when the shell drew it,
    /// which a reflow of the prompt would change, leaving the first rows of
    /// a prompt that it made taller above the one drawn again. A shell that
    /// draws the prompt's last line alone, and what is typed after it, of
    /// several lines too, has the rows cleared from the line that the input
    /// starts in, or from its secondary prompt's, as the lines entered
    /// before that one stay; from the screen's first row when the line
    /// starts above it; and one that draws nothing keeps its prompt, which
    /// reflows. Only the primary
    /// screen's prompt clears, and of a whole prompt only one that starts on
    /// the screen; and only of a shell that tells more of its prompts than
    /// their starts, as one of OSC 133's `A` alone runs its commands in its
    /// prompt's zone, whose output would clear.
    ///
    /// The cleared rows take the default background, whatever the pen's;
    /// the row above no longer goes on into them, as output without a final
    /// newline does under a shell's mark of its end, so that a wider screen
    /// does not join that output to them, which the shell's drawing would
    /// erase; and the cursor comes within the `cols` columns that the screen
    /// takes, so that the reflow does not wrap its empty row down.
    ///
    /// What it clears, [`Terminal::show_cleared_prompt`] shows again once
    /// the screen has its new size, until the shell draws.
    fn clear_prompt(&mut self, cols: u16) {
        if self.alternate_active || self.zone == Semantic::Output || !self.prompts_told {
            // A prompt that shows still is no text of the screen's, which
            // the reflow would make it.
            self.hide_cleared_prompt();
            self.cleared_prompt = None;
            return;
        }
        let start = self.cleared_prompt_start().or_else(|| {
            let y = self.cursor().y;
            let rows = &self.screen().rows;
            let has = |y: u16, flag: RowFlag| {
                let (page, row) = rows.screen_row(y);
                page.row(row).has(flag)
            };
            match self.redraw {
                Redraw::Whole => (0..=y).rev().find(|&y| has(y, RowFlag::PromptStart)),
                // The first row of the line that the input starts in, or
                // of the cursor's, where no mark tells it.
                Redraw::Last => {
                    let from = self.input_drawn_from().map_or(y, |from| from.min(y));
                    Some(
                        (0..=from)
                            .rev()
                            .find(|&y| !has(y, RowFlag::Continuation))
                            .unwrap_or(0),
                    )
                }
                Redraw::Nothing => None,
            }
        });
        let Some(start) = start else {
            return;
        };
        self.keep_prompt(start);
        if start > 0 {
            self.end_soft_wrap(start - 1);
        }
        for y in start..self.rows {
            let width = self.cols;
            let (page, row) = self.screen_mut().rows.screen_row_mut(y);
            page.erase(row, 0..width, Cell::EMPTY, false);
            self.end_soft_wrap(y);
        }
        let last = cols.max(2) - 1;
        let cursor = &mut self.screen_mut().cursor;
        if cursor.x > last {
            cursor.x = last;
            cursor.pending_wrap = false;
        }
    }

    unstable! {
    /// Clears the scrollback, and the screen but the prompt that the cursor
    /// is in, which goes to the top: from the row where the shell's
    /// semantic prompt starts, while no command runs, or else from the
    /// first row of the cursor's line, to the last row of that line, as
    /// it wraps on. The program is told nothing: a shell that draws its
    /// line from the cursor goes on where it is. The alternate screen,
    /// which has no scrollback, keeps what it shows.
    pub fn clear_to_prompt(&mut self) {
        if self.alternate_active {
            return;
        }
        self.leave_line_text();
        self.forget_folds();
        let y = self.cursor().y;
        let (start, end) = {
            let rows = &self.screen().rows;
            let has = |y: u16, flag: RowFlag| {
                let (page, row) = rows.screen_row(y);
                page.row(row).has(flag)
            };
            let prompt = (self.zone != Semantic::Output)
                .then(|| (0..=y).rev().find(|&y| has(y, RowFlag::PromptStart)))
                .flatten();
            let line = (0..=y)
                .rev()
                .find(|&y| !has(y, RowFlag::Continuation))
                .unwrap_or(0);
            let end = (y..self.rows)
                .find(|&y| !has(y, RowFlag::SoftWrapped))
                .unwrap_or(self.rows - 1);
            (prompt.unwrap_or(line), end)
        };
        for y in end + 1..self.rows {
            let width = self.cols;
            let (page, row) = self.screen_mut().rows.screen_row_mut(y);
            page.erase(row, 0..width, Cell::EMPTY, false);
            // An empty row that neither goes on from another, nor to the
            // next, nor starts a prompt, as an erase leaves it.
            let flags = page.row_mut(row);
            for flag in [
                RowFlag::SoftWrapped,
                RowFlag::Continuation,
                RowFlag::PromptStart,
            ] {
                flags.set(flag, false);
            }
        }
        if start > 0 {
            // The row above no longer goes on into the prompt, as output
            // without a final newline does.
            self.end_soft_wrap(start - 1);
            let bottom = self.rows - 1;
            self.screen_mut().rows.shift_rows_up(0, bottom, start);
        }
        self.clear_scrollback();
        self.screen_mut().cursor.y -= start;
        self.moved_prompt_up(start);
        // The cluster in progress was the cursor's old row's.
        self.moved();
    }
    }

    /// The bytes that the primary screen's scrollback may take, as they
    /// were configured, of the options or of
    /// [`Terminal::set_scrollback_limit`].
    pub fn scrollback_limit(&self) -> usize {
        self.scrollback_limit
    }

    /// Sets the bytes that the primary screen's scrollback may take, as
    /// [`Scrollback::limit`] says, and drops the oldest rows that pass
    /// them. Past the width that the embedder gave, a program's, the
    /// scrollback keeps the rows that it has, within twice the limit.
    pub fn set_scrollback_limit(&mut self, limit: usize) {
        let (before, now) = (self.scrollback_limit, self.primary.rows.scrollback().limit);
        self.scrollback_limit = limit;
        let mut measured = self.primary_limit();
        // A limit that does not shrink keeps what a program's width grew,
        // which pages that compacting made smaller would measure less.
        if self.cols > self.given_cols && limit >= before {
            measured = measured.max(now).min(limit.saturating_mul(2));
        }
        self.primary.rows.set_scrollback_limit(measured);
    }

    /// The primary screen's limit at its width: the configured one, or past
    /// the embedder's width the bytes that its rows take there, within the
    /// configured limit and twice it.
    fn primary_limit(&self) -> usize {
        let configured = self.scrollback_limit;
        if self.cols > self.given_cols {
            self.primary
                .rows
                .memory()
                .clamp(configured, configured.saturating_mul(2))
        } else {
            configured
        }
    }

    /// Resizes the screens as [`Terminal::resize`] does, without taking the
    /// size for the embedder's.
    fn resize_screens(&mut self, cols: u16, rows: u16) {
        let (cols, rows) = (cols.max(2), rows.max(1));
        if (cols, rows) == (self.cols, self.rows) {
            return;
        }
        self.moved();
        resize_screen(&mut self.primary, cols, rows, true);
        resize_screen(&mut self.alternate, cols, rows, false);
        let stops = &self.tab_stops;
        self.tab_stops = (0..cols)
            .map(|x| {
                stops
                    .get(usize::from(x))
                    .copied()
                    .unwrap_or(x.is_multiple_of(8))
            })
            .collect();
        (self.cols, self.rows) = (cols, rows);
        self.set_margins(Margins::screen(cols, rows));
    }

    /// Takes the size that a program asked for, `cols` by `rows`, at once,
    /// so that the program's next query reads it, and tells the embedder,
    /// which gives it to the window and the PTY. A side that changes is
    /// [`ASKED_SIZE`] at most. Past the width that the embedder gave, the
    /// primary screen's rows rewrap with room for twice the scrollback's
    /// limit, which becomes the bytes that they take there, so that the
    /// scrollback keeps its rows, as it does when the program goes back.
    fn take_size(&mut self, cols: u16, rows: u16) {
        let asked = |asked: u16, now: u16| {
            if asked == now {
                asked
            } else {
                asked.min(ASKED_SIZE)
            }
        };
        let (cols, rows) = (asked(cols, self.cols), asked(rows, self.rows));
        let before = (self.cols, self.rows);
        // The rows rewrap within the larger limit, and the limit shrinks
        // to the new width's once they have.
        let configured = self.scrollback_limit;
        let room = if cols.max(2) > self.given_cols {
            configured.saturating_mul(2)
        } else {
            configured
        };
        let now = self.primary.rows.scrollback().limit;
        self.primary.rows.set_scrollback_limit(now.max(room));
        // A program that takes a size draws of it itself.
        self.cleared_prompt = None;
        self.resize_screens(cols, rows);
        let limit = self.primary_limit();
        self.primary.rows.set_scrollback_limit(limit);
        if (self.cols, self.rows) != before {
            self.events.push(Event::SizeChanged);
        }
    }

    unstable! {
    /// Keeps small the primary screen's pages that are three screens or
    /// more above its last row, as [`PageList::compact`] does, and returns
    /// the bytes that this gave back. For an idle terminal: compacting
    /// allocates, and output brings the pages back as it needs them.
    pub fn compact_scrollback(&mut self) -> usize {
        let keep = 3 * usize::from(self.rows);
        self.primary.rows.compact(keep)
    }
    }

    /// Whether autowrap (DECAWM) is on.
    pub fn autowrap(&self) -> bool {
        self.autowrap
    }

    unstable! {
    /// Turns autowrap (DECAWM) on or off.
    pub fn set_autowrap(&mut self, on: bool) {
        self.autowrap = on;
    }
    }

    unstable! {
    /// The last character given to print, before the character sets,
    /// which REP repeats, if any.
    pub fn last_printed(&self) -> Option<char> {
        self.last_printed
    }
    }

    /// Whether insert mode (IRM) is on.
    pub fn insert_mode(&self) -> bool {
        self.insert
    }

    unstable! {
    /// Turns insert mode (IRM) on or off.
    pub fn set_insert_mode(&mut self, on: bool) {
        self.insert = on;
    }
    }

    unstable! {
    /// The character sets, and which of them is in use.
    pub fn charsets(&self) -> Charsets {
        self.charsets
    }
    }

    /// Whether left and right margin mode (DECLRMM) is on.
    pub fn left_right_margin_mode(&self) -> bool {
        self.left_right_margins
    }

    unstable! {
    /// Turns left and right margin mode (DECLRMM) on or off. Off, the left
    /// and right margins go back to the edges of the screen.
    pub fn set_left_right_margin_mode(&mut self, on: bool) {
        self.left_right_margins = on;
        if !on {
            self.set_margins(Margins {
                left: 0,
                right: self.cols - 1,
                ..self.margins
            });
        }
    }
    }

    /// Whether origin mode (DECOM) is on.
    pub fn origin_mode(&self) -> bool {
        self.origin
    }

    /// The top and bottom margins (DECSTBM), the rows from 0 that the
    /// screen scrolls between, both included.
    pub fn scroll_region(&self) -> (u16, u16) {
        (self.margins.top, self.margins.bottom)
    }

    /// Whether column `x`, from 0, has a tab stop.
    pub fn tab_stop(&self, x: u16) -> bool {
        self.tab_stops.get(usize::from(x)).copied().unwrap_or(false)
    }

    unstable! {
    /// Turns origin mode (DECOM) on or off, which puts the cursor at the
    /// top left of the margins, or of the screen.
    pub fn set_origin_mode(&mut self, on: bool) {
        self.origin = on;
        self.goto(0, 0);
    }
    }

    /// How a program asked the cursor to look (DECSCUSR), or `None` for the
    /// configured cursor.
    pub fn cursor_style(&self) -> Option<CursorStyle> {
        self.cursor_style
    }

    /// Whether the keypad is in application mode (DECKPAM) rather than in
    /// numeric mode (DECKPNM).
    pub fn keypad_application(&self) -> bool {
        self.input.keypad_application
    }

    /// The modes that change what keys, the mouse and pastes send.
    pub fn input_modes(&self) -> InputModes {
        self.input
    }

    /// Whether reverse video (DECSCNM) is on.
    pub fn reverse_video(&self) -> bool {
        self.reverse_video
    }

    /// Whether the cursor shows (DECTCEM).
    pub fn cursor_visible(&self) -> bool {
        self.cursor_visible
    }

    unstable! {
    /// The status of the last command that ended, as OSC 133's `D ;
    /// status` tells it: the last command's of a shell that marks its
    /// commands, or a shell's own, as the wrapper between `login` and the
    /// login shell tells it on macOS.
    pub fn command_status(&self) -> Option<i32> {
        self.command_status
    }
    }

    /// Whether the program asked the cursor to blink (mode 12).
    pub fn cursor_blink(&self) -> bool {
        self.cursor_blink
    }

    /// Whether a program asked for smooth scrolling (DECSCLM, mode 4), for
    /// whoever draws the screen to honor.
    pub fn smooth_scroll(&self) -> bool {
        self.smooth_scroll
    }

    /// Whether reverse wraparound (mode 45) is on.
    pub fn reverse_wrap(&self) -> bool {
        self.reverse_wrap
    }

    /// Whether a synchronized update (mode 2026) is under way.
    pub fn synchronized_output(&self) -> bool {
        self.synchronized_output
    }

    unstable! {
    /// How many synchronized updates programs have started, one for each
    /// `CSI ? 2026 h` while none is under way, so that whoever draws the
    /// screen can tell a new update from the one it waits for, and give
    /// each its own deadline, which a start during the update, going on
    /// with it, does not put off.
    pub fn synchronized_updates(&self) -> u64 {
        self.synchronized_updates
    }
    }

    /// Ends the synchronized update under way, as whoever draws the screen
    /// does when the update takes too long.
    pub fn end_synchronized_output(&mut self) {
        self.synchronized_output = false;
    }

    /// The window's title.
    pub fn title(&self) -> &str {
        &self.title
    }

    unstable! {
    /// Gives the window's title back to `title`, as its host does once the
    /// program that set another left: the reports and the title stack take
    /// it, and no event tells it, as the host knows it.
    pub fn restore_title(&mut self, title: &str) {
        title.clone_into(&mut self.title);
        self.titles_changed();
    }
    }

    /// The icon's title.
    pub fn icon_title(&self) -> &str {
        &self.icon_title
    }

    /// The working directory that OSC 7 gave last.
    pub fn working_directory(&self) -> Option<&WorkingDirectory> {
        self.working_directory.as_deref()
    }

    unstable! {
    /// Forgets what a reading told of the shell rather than of its rows, as
    /// a pane's restored rows did: the working directory, the tab's color
    /// and the bells counted, which the new shell tells anew.
    pub fn forget_told(&mut self) {
        self.working_directory = None;
        self.tab_color = None;
        self.bells = 0;
    }
    }

    unstable! {
    /// The tab's color, from OSC 6;1.
    pub fn tab_color(&self) -> Option<Rgb> {
        self.tab_color
    }
    }

    unstable! {
    /// The URI of the link that the text printed next is part of.
    pub fn open_link(&self) -> Option<&[u8]> {
        self.link.is_open().then_some(&self.link.uri[..])
    }
    }

    unstable! {
    /// The zone of the text printed next, as semantic prompts mark it.
    pub fn semantic_zone(&self) -> Semantic {
        self.zone
    }
    }

    /// The colors to draw with: the theme's, as programs changed them.
    pub fn colors(&self) -> &Colors {
        &self.colors
    }

    /// Sets the theme's colors, which become the colors to draw with, and
    /// those that the resets bring back: of other colors than the theme's
    /// before, a program that set mode 2031 is told their scheme.
    pub fn set_default_colors(&mut self, colors: Colors) {
        let changed = colors != self.default_colors;
        self.colors.clone_from(&colors);
        self.default_colors = colors;
        if changed && self.color_scheme_reports {
            self.report_color_scheme();
        }
    }

    /// The theme's colors that the embedder gave, which a program's own
    /// changes and a reset go back to.
    pub fn default_colors(&self) -> &Colors {
        &self.default_colors
    }

    /// The scheme of the theme's colors, dark or light, as programs learn
    /// of it, whatever colors they set.
    pub fn color_scheme(&self) -> ColorScheme {
        self.default_colors.scheme()
    }

    /// Takes what the embedder has to act on, oldest first.
    pub fn take_events(&mut self) -> Vec<Event> {
        self.events.take()
    }

    /// Whether an event waits for the embedder to take it.
    pub fn has_events(&self) -> bool {
        !self.events.is_empty()
    }

    /// Sets the size of a cell in pixels, which CSI 14 t and 16 t report;
    /// until then, they get no reply.
    pub fn set_cell_size(&mut self, width: u16, height: u16) {
        self.cell_size = Some((width, height));
    }

    /// The size of a cell in pixels, width and height, once it is set.
    pub fn cell_size(&self) -> Option<(u16, u16)> {
        self.cell_size
    }

    /// Takes what the terminal has to send back to the program, such as
    /// replies to queries, oldest first, for the embedder to write to the
    /// PTY. The replies to queries that wait take a MiB at most: past it, a
    /// reply is dropped whole until the next take, as a program can ask for
    /// replies far longer than its queries. An answer to the clipboard,
    /// which the user allowed, goes whole.
    pub fn take_replies(&mut self) -> Vec<u8> {
        self.reply_bytes = 0;
        std::mem::take(&mut self.replies)
    }

    /// How many times BEL has rung.
    pub fn bells(&self) -> u64 {
        self.bells
    }

    /// The text of row `y` of the active screen: a character per cell, a
    /// space for an empty one, with the trailing spaces taken off. A spacer
    /// head reads as a space, so that the text keeps its columns where a
    /// wrap within left and right margins leaves one inside the row; one at
    /// the row's end goes with the trailing spaces.
    pub fn row_text(&self, y: u16) -> String {
        let (page, row) = self.screen().rows.screen_row(y);
        let mut text = String::new();
        for (x, cell) in page.cells(row).iter().enumerate() {
            // A row has `u16::MAX` cells at most.
            let x = x as u16;
            match (cell.width(), cell.content()) {
                (Width::SpacerHead, _) => text.push(' '),
                (Width::SpacerTail, _) => {}
                (_, Content::Char('\0') | Content::BgPalette(_) | Content::BgRgb(_)) => {
                    text.push(' ');
                }
                (_, Content::Char(c)) => text.push(c),
                (_, Content::Grapheme(c)) => {
                    text.push(c);
                    text.extend(page.grapheme(row, x));
                }
            }
        }
        text.truncate(text.trim_end_matches(' ').len());
        text
    }

    fn screen(&self) -> &Screen {
        if self.alternate_active {
            &self.alternate
        } else {
            &self.primary
        }
    }

    fn screen_mut(&mut self) -> &mut Screen {
        if self.alternate_active {
            &mut self.alternate
        } else {
            &mut self.primary
        }
    }

    /// The cell at column `x` of row `y` of the active screen.
    fn cell(&self, x: u16, y: u16) -> Cell {
        let (page, row) = self.screen().rows.screen_row(y);
        page.cells(row)[usize::from(x)]
    }

    /// Puts `cell`, whose style must be in its page's table, at column `x`
    /// of row `y` of the active screen.
    fn put(&mut self, x: u16, y: u16, cell: Cell) {
        let (page, row) = self.screen_mut().rows.screen_row_mut(y);
        page.set_cell(row, x, cell);
    }

    /// The cursor moved, or something other than text came: the next
    /// codepoint starts a cluster of its own.
    fn moved(&mut self) {
        self.segmenter.reset();
        self.cluster = None;
    }
}

impl Handler for Terminal {
    #[inline]
    fn input_start(&mut self) {
        if self.cleared_prompt.is_some() {
            self.hide_cleared_prompt();
        }
    }

    #[inline]
    fn input_end(&mut self) {
        if self.cleared_prompt.is_some() {
            self.settle_cleared_prompt();
        }
    }

    fn print(&mut self, c: char) {
        self.leave_line_text();
        self.print_translated(c);
    }

    fn print_ascii(&mut self, text: &[u8]) {
        self.print_ascii_run(text);
    }

    fn print_chars(&mut self, chars: &[char]) {
        self.leave_line_text();
        self.print_char_run(chars);
    }

    fn execute(&mut self, byte: u8) {
        self.control(byte);
    }

    fn execute_run(&mut self, controls: &[u8]) {
        if controls == b"\r\n" {
            self.carriage_return_line_feed();
        } else {
            for &byte in controls {
                self.control(byte);
            }
        }
    }

    fn esc_dispatch(&mut self, intermediates: &[u8], final_byte: u8) {
        // IND and NEL carry the line's text as a line feed does, and DECSC
        // moves nothing; any other may move the cursor or change the cells.
        if !matches!((intermediates, final_byte), ([], b'D' | b'E' | b'7')) {
            self.leave_line_text();
        }
        self.escape(intermediates, final_byte);
    }

    fn csi_dispatch(&mut self, params: &Params, intermediates: &[u8], final_byte: u8) {
        // SGR changes the pen alone; any other may move the cursor or change
        // the cells.
        if final_byte != b'm' {
            self.leave_line_text();
        }
        self.csi(params, intermediates, final_byte);
    }

    fn osc_start(&mut self) {
        self.start_osc();
    }

    fn osc_put(&mut self, data: &[u8]) {
        self.read_osc(data);
    }

    fn osc_end(&mut self, end: StringEnd) {
        self.end_osc(end);
    }

    fn dcs_start(&mut self, params: &Params, intermediates: &[u8], final_byte: u8) {
        self.images.rest();
        if intermediates.is_empty() && final_byte == b'q' {
            self.query = None;
            self.start_sixel(params);
        } else {
            self.start_query(intermediates, final_byte);
        }
    }

    fn dcs_put(&mut self, data: &[u8]) {
        if self.sixel.is_some() {
            self.read_sixel(data);
        } else {
            self.read_query(data);
        }
    }

    fn dcs_end(&mut self, end: StringEnd) {
        if self.sixel.is_some() {
            self.end_sixel(end);
        } else {
            self.end_query(end);
        }
    }

    fn apc_start(&mut self) {
        self.start_apc();
    }

    fn apc_put(&mut self, data: &[u8]) {
        self.read_apc(data);
    }

    fn apc_end(&mut self, end: StringEnd) {
        self.end_apc(end);
    }

    fn holds(&self) -> bool {
        self.holds_after_graphics()
    }
}

/// Resizes `screen` to `cols` columns and `rows` rows, rewrapping its lines
/// with `reflow` and cutting them without, and moves its cursors with
/// their cells.
fn resize_screen(screen: &mut Screen, cols: u16, rows: u16, reflow: bool) {
    let cursor = screen.cursor;
    // The saved cursor's cell is pinned, so that it follows its text; when
    // columns are cut, the cell in the last column that stays.
    let saved = screen.saved.map(|saved| {
        let (page, row) = screen.rows.screen_row_id(saved.cursor.y);
        let col = if reflow {
            saved.cursor.x
        } else {
            saved.cursor.x.min(cols - 1)
        };
        screen.rows.pin(Position { page, row, col })
    });
    let (x, y) = if reflow {
        screen.rows.reflow(cols, rows, (cursor.x, cursor.y))
    } else {
        screen
            .rows
            .resize(cols, rows, (cursor.x, cursor.y), Grow::AtTheBottom)
    };
    screen.cursor = after_resize(cursor.pending_wrap, x, y, cols);
    if let (Some(saved), Some(Some(pin))) = (&mut screen.saved, saved) {
        let old = saved.cursor;
        let (x, y) = match screen.rows.pin_on_screen(pin) {
            Some(point) => point,
            // Its text went to the scrollback.
            None if screen.rows.pin_position(pin).is_some() => (old.x.min(cols - 1), 0),
            // Its row was dropped.
            None => (old.x.min(cols - 1), old.y.min(rows - 1)),
        };
        saved.cursor = after_resize(old.pending_wrap, x, y, cols);
        screen.rows.unpin(pin);
    }
}

/// A cursor on the cell at column `x` of row `y` of a screen `cols` wide
/// after a resize, whose wrap was pending or not before it: the wrap stays
/// pending at the last column, and goes on in the cell after the text
/// otherwise.
fn after_resize(pending_wrap: bool, x: u16, y: u16, cols: u16) -> Cursor {
    if pending_wrap && x + 1 < cols {
        Cursor {
            x: x + 1,
            y,
            pending_wrap: false,
        }
    } else {
        Cursor { x, y, pending_wrap }
    }
}

#[cfg(test)]
mod tests;
