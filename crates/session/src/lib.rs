//! The session behind a pane.
//!
//! Owns a PTY, its child process and the terminal state, feeds the output to
//! the parser from a dedicated I/O thread, and produces the snapshots the
//! renderer reads.

#![forbid(unsafe_code)]

mod lock;
mod queue;

use std::fmt;
use std::io::{self, Write};
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use lokyr_pty::{Exit, Next, Pty, PtyWriter, ReadAhead, Size};
use lokyr_search::Triggers;
use lokyr_vt_core::input::{self, KeyEvent, KeyOptions, MouseEvent};
use lokyr_vt_core::parser::Parser;
use lokyr_vt_core::terminal::{self, ClipboardRequest, Colors, Scroll, Snapshot, Terminal};

use lock::FairMutex;
use queue::Queue;

/// The most bytes that the I/O thread parses at a time, with the lock held.
const SLICE: usize = 64 * 1024;

/// The most bytes that the writer writes at a time.
const PASTE_CHUNK: usize = 4 * 1024;

/// How long after the owner's last input, or a new size, the program's
/// output is taken for its answer, the echo of keys or a redraw, rather
/// than for output of its own: the round trip of a remote shell's echo
/// over a slow link, with room to spare.
pub const ECHO: Duration = Duration::from_millis(500);

/// The most matches of the triggers that wait for the main thread, past
/// which the next are dropped until it takes them, as a line of a pattern
/// that matches everywhere, printed again and again, would fill memory.
pub const MOST_TRIGGER_MATCHES: usize = 1024;

/// A trigger's match in a line of the program's output, which the line's
/// completion found, as [`Session::take_trigger_matches`] gives it: the
/// trigger, by its index in the triggers' order; the rows' epoch and the
/// screen, the alternate one or not, of its rows' numbers, which mean
/// nothing past them; its first and its last cell, each of its column and
/// its row's number, the last the first half of a wide character that
/// ends it; its groups' texts, `$1` on; and its line's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TriggerMatch {
    /// The trigger's index.
    pub trigger: usize,
    /// The epoch of its rows' numbers.
    pub epoch: u64,
    /// Whether its rows are the alternate screen's.
    pub alternate: bool,
    /// Its first cell: its column and its row's number.
    pub start: (u16, i64),
    /// Its last cell: its column and its row's number.
    pub end: (u16, i64),
    /// Its groups' texts, `$1` on, none of a group that took no part.
    pub groups: Vec<Option<String>>,
    /// The text of its line, of its first 256 characters.
    pub line: String,
}

/// How to start a session.
#[derive(Clone, Debug)]
pub struct Options {
    /// The program and its terminal; the terminal starts at the size that
    /// this gives.
    pub pty: lokyr_pty::Options,
    /// How the terminal behaves.
    pub terminal: terminal::Options,
    /// How long a synchronized update (mode 2026) may hold the screen
    /// before it is ended, from the moment it starts.
    pub sync_timeout: Duration,
    /// The theme's colors, which the terminal holds before the program
    /// writes anything, so that a program that turns the reports of the
    /// color scheme on at once is told of no change; the terminal's own
    /// if none.
    pub colors: Option<Colors>,
    /// The size of a cell in pixels, which CSI 14 t and 16 t report, held
    /// alike from the start, if it is known.
    pub cell_size: Option<(u16, u16)>,
    /// What the terminal shows before the program's first output, as a
    /// pane that opens again shows what it showed as the app quit.
    pub restored: Option<Restored>,
    /// The triggers that each line of the program's output is matched
    /// against as it completes; none of no trigger, which costs nothing.
    pub triggers: Option<Arc<Triggers>>,
}

/// What a pane showed as the app quit, which it shows again as it opens,
/// above its new program's output.
#[derive(Clone)]
pub struct Restored {
    /// Gives the bytes that write its rows again, as [`Terminal::archive`]
    /// gave them, on the output's thread, as reading them, as of a file,
    /// may take a while; none of rows that cannot be read, which shows
    /// nothing, not even the line.
    pub rows: Arc<dyn Fn() -> Option<Vec<u8>> + Send + Sync>,
    /// The line under them that tells when they were kept, which the
    /// terminal dims.
    pub line: String,
}

impl Restored {
    /// What shows `rows` again, already read, then `line`.
    pub fn of(rows: Vec<u8>, line: String) -> Self {
        Self {
            rows: Arc::new(move || Some(rows.clone())),
            line,
        }
    }
}

impl fmt::Debug for Restored {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Restored")
            .field("line", &self.line)
            .finish_non_exhaustive()
    }
}

impl PartialEq for Restored {
    /// The same rows, of the same reader, and the same line.
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.rows, &other.rows) && self.line == other.line
    }
}

impl Eq for Restored {}

impl Options {
    /// Options for `pty`, with the terminal's defaults and a second for
    /// synchronized updates.
    pub fn new(pty: lokyr_pty::Options) -> Self {
        Self {
            pty,
            terminal: terminal::Options::default(),
            sync_timeout: Duration::from_secs(1),
            colors: None,
            cell_size: None,
            restored: None,
            triggers: None,
        }
    }
}

/// Why a session could not start.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The program, or its terminal, could not start.
    #[error(transparent)]
    Pty(#[from] lokyr_pty::Error),
    /// The session's threads, or their ends of the terminal, could not be
    /// made.
    #[error("cannot start the session's threads")]
    Threads(#[source] io::Error),
}

/// What the threads of a session share.
struct Shared {
    /// The terminal, under the grid lock.
    terminal: FairMutex<Terminal>,
    /// The writes on their way to the program.
    queue: Queue,
    /// Calls the main thread back, once a change is waiting for it.
    wake: Box<dyn Fn() + Send + Sync>,
    /// Whether a change of the grid waits for the main thread to look,
    /// which a snapshot lets wake again: a pane that is not drawn asks
    /// for no more.
    grid_woken: AtomicBool,
    /// Whether something told waits for the main thread to take it, a
    /// terminal's event or a bell, which taking the events lets wake again,
    /// whether the pane is drawn or not.
    told_woken: AtomicBool,
    /// Whether the program's output has ended.
    ended: AtomicBool,
    /// How many slices of output the I/O thread has parsed.
    slices: AtomicU64,
    /// How many bytes of output it has read.
    bytes: AtomicU64,
    /// How many times the session's owner locked the terminal.
    locks: AtomicU64,
    /// The moment that the times below count from.
    born: Instant,
    /// When the owner's input last reached the program, or the program was
    /// last told a new size, as [`Shared::stamp`] gives it; 0 before.
    asked: AtomicU64,
    /// When the last slice of output of the program's own came, as
    /// [`Shared::stamp`] gives it; 0 before.
    printed: AtomicU64,
    /// Whether a slice of the program's own woke the main thread, which
    /// [`Session::clear_printed`] lets wake again.
    printed_woken: AtomicBool,
    /// The triggers that the I/O thread matches each line against, which
    /// it takes again as their generation changes.
    triggers: Mutex<Option<Arc<Triggers>>>,
    /// How many times the triggers changed, which the I/O thread reads at
    /// each slice, so that it locks nothing while they do not change.
    triggers_changed: AtomicU64,
    /// The triggers' matches that wait for the main thread, as their lines
    /// completed, [`MOST_TRIGGER_MATCHES`] at most.
    matched: Mutex<Vec<TriggerMatch>>,
}

impl Shared {
    /// `at`, as the stamps of the times above keep it: past 0, which is
    /// none.
    fn stamp(&self, at: Instant) -> u64 {
        u64::try_from(at.saturating_duration_since(self.born).as_nanos()).unwrap_or(u64::MAX - 1)
            + 1
    }

    /// The moment of `stamp`, as [`Shared::stamp`] gave it, if any.
    fn instant(&self, stamp: u64) -> Option<Instant> {
        (stamp != 0).then(|| self.born + Duration::from_nanos(stamp - 1))
    }

    /// Notes that the program is asked something now: input, or a new
    /// size.
    fn asked_now(&self) {
        self.asked
            .store(self.stamp(Instant::now()), Ordering::SeqCst);
    }

    /// Tells the main thread of a change of the grid, unless it has one to
    /// look at already; and of something `told`, unless something told
    /// waits for it already.
    fn changed(&self, told: bool) {
        let grid = !self.grid_woken.swap(true, Ordering::AcqRel);
        let told = told && !self.told_woken.swap(true, Ordering::AcqRel);
        if grid || told {
            (self.wake)();
        }
    }
}

/// A handle on a session's terminal for a thread of its owner's, as
/// [`Session::reader`] gives it, which outlives neither the terminal's
/// state nor its program: the session that it came from hangs the program
/// up as it goes.
#[derive(Clone)]
pub struct Reader {
    shared: Arc<Shared>,
}

impl Reader {
    /// Locks the terminal for a part of a read, once the threads that
    /// asked for it before, as a frame's copy, have had it, as the I/O
    /// thread takes its slices: a read takes it again and again, a part at
    /// a time, which the lock of `std`, unfair, would let keep a frame
    /// waiting for many parts.
    pub fn lock(&self) -> MutexGuard<'_, Terminal> {
        self.shared.terminal.lock_in_turn()
    }

    /// Wakes the main thread, as a change of the terminal does.
    pub fn wake(&self) {
        (self.shared.wake)();
    }

    /// How many slices of output the I/O thread has parsed, which grows
    /// under the terminal's lock, as each slice's parse ends: read under
    /// the lock, it tells whether output changed the terminal since a look.
    pub fn slices(&self) -> u64 {
        self.shared.slices.load(Ordering::Acquire)
    }
}

impl std::fmt::Debug for Reader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Reader").finish_non_exhaustive()
    }
}

/// A program running in a terminal: its PTY, the terminal's state, and the
/// threads that move the bytes between them.
///
/// A thread of the PTY's reads the program's output ahead of its parse, so
/// that the program does not wait for it; an I/O thread parses it, at most
/// [`SLICE`] bytes at a time, each slice under the grid lock, which it hands
/// over, between two slices, to any thread that waits for it; it also ends
/// a synchronized update that outlasts its deadline, its wait for output
/// lasting until that at most. A writer thread writes the keys, the pastes and the
/// terminal's replies to the program, so that a program that does not read
/// its input never keeps its output from being read; the replies that wait
/// take at most about a MiB, past which the next are dropped. Dropping the session
/// hangs the program up, ends its threads, and closes the terminal.
pub struct Session {
    shared: Arc<Shared>,
    pty: Pty,
}

impl Session {
    /// Starts the program of `options` in a new terminal. `wake` is called,
    /// from the session's threads, when the terminal changes and the main
    /// thread has looked at the last change, as [`Session::snapshot`] does;
    /// when the terminal tells something, an event or a bell, and the main
    /// thread has taken what it told last, as [`Session::clear_told`] lets
    /// it; when the program prints of its own, the first time and the
    /// first after [`Session::clear_printed`]; and when the output ends.
    pub fn spawn(
        options: &Options,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, Error> {
        let size = options.pty.size;
        let pty = lokyr_pty::spawn(&options.pty)?;
        let output = pty
            .reader()
            .and_then(|reader| reader.read_ahead(SLICE))
            .map_err(Error::Threads)?;
        let writer = pty.writer().map_err(Error::Threads)?;
        // Of the theme's colors and the cell's size before the output's
        // thread reads the program's first bytes.
        let mut terminal = Terminal::new(size.cols, size.rows, options.terminal.clone());
        if let Some(colors) = &options.colors {
            terminal.set_default_colors(colors.clone());
        }
        if let Some((width, height)) = options.cell_size {
            terminal.set_cell_size(width, height);
        }
        let shared = Arc::new(Shared {
            terminal: FairMutex::new(terminal),
            queue: Queue::default(),
            wake: Box::new(wake),
            grid_woken: AtomicBool::new(false),
            told_woken: AtomicBool::new(false),
            ended: AtomicBool::new(false),
            slices: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            locks: AtomicU64::new(0),
            born: Instant::now(),
            asked: AtomicU64::new(0),
            printed: AtomicU64::new(0),
            printed_woken: AtomicBool::new(false),
            triggers: Mutex::new(options.triggers.clone()),
            triggers_changed: AtomicU64::new(0),
            matched: Mutex::new(Vec::new()),
        });
        let sync_timeout = options.sync_timeout;
        let restored = options.restored.clone();
        {
            let shared = Arc::clone(&shared);
            thread::Builder::new()
                .name("session-io".into())
                .spawn(move || read_output(&shared, output, sync_timeout, restored.as_ref()))
                .map_err(Error::Threads)?;
        }
        {
            let shared = Arc::clone(&shared);
            thread::Builder::new()
                .name("session-write".into())
                .spawn(move || write_input(&shared, writer))
                .map_err(Error::Threads)?;
        }
        Ok(Self { shared, pty })
    }

    /// Locks the terminal, ahead of the I/O thread's next slice.
    pub fn lock(&self) -> MutexGuard<'_, Terminal> {
        self.shared.locks.fetch_add(1, Ordering::Relaxed);
        self.shared.terminal.lock()
    }

    /// A handle on the terminal for a thread of the owner's, as one that
    /// reads much of its text, under the lock a part at a time, apart from
    /// the main thread, which it wakes once it is done.
    pub fn reader(&self) -> Reader {
        Reader {
            shared: Arc::clone(&self.shared),
        }
    }

    /// How many times the session's owner locked the terminal, as each
    /// lock waits for a slice of the I/O thread at most.
    pub fn locks(&self) -> u64 {
        self.shared.locks.load(Ordering::Relaxed)
    }

    /// Brings `snapshot` up to date with the terminal, under the lock, and
    /// returns how many rows it copied, as [`Terminal::snapshot`] does; or
    /// `None`, leaving it as it was, while a synchronized update holds the
    /// screen. Either way, the next change calls `wake` again.
    ///
    /// The I/O thread waits for the copy only, never for the drawing that
    /// follows it, and a renderer that falls behind copies the latest
    /// state.
    pub fn snapshot(&self, snapshot: &mut Snapshot) -> Option<usize> {
        let mut terminal = self.lock();
        self.clear_wake();
        if terminal.synchronized_output() {
            return None;
        }
        Some(terminal.snapshot(snapshot))
    }

    /// Lets the next change call `wake` again. The main thread calls it
    /// before it looks at the terminal, or with the lock held, so that a
    /// change made after its look calls `wake`.
    pub fn clear_wake(&self) {
        self.shared.grid_woken.store(false, Ordering::Release);
    }

    /// Lets the next event or bell call `wake` again, as the main thread
    /// takes the events: it calls it with the lock held, so that one told
    /// after it took them calls `wake`.
    pub fn clear_told(&self) {
        self.shared.told_woken.store(false, Ordering::Release);
    }

    /// Matches each line of the program's output against `triggers` from
    /// now, as it completes: the lines that complete after the cursor's
    /// line now, none of the rows that it holds, nor of those above it,
    /// which were there before. None matches no more. The matches of the
    /// triggers before that wait go.
    pub fn set_triggers(&self, triggers: Option<Arc<Triggers>>) {
        *lock(&self.shared.triggers) = triggers;
        self.shared.triggers_changed.fetch_add(1, Ordering::AcqRel);
        // The matches of the triggers before, whose indexes are no longer
        // theirs, go; the I/O thread drops those that it finds of them
        // after this.
        lock(&self.shared.matched).clear();
    }

    /// The triggers' matches since the last call, in the order of their
    /// lines, which the lines' completion found on the I/O thread, telling
    /// the main thread as an event does: a matched line wakes it, unless
    /// something told waits for it already.
    pub fn take_trigger_matches(&self) -> Vec<TriggerMatch> {
        std::mem::take(&mut *lock(&self.shared.matched))
    }

    /// When the program last printed of its own: the last slice of output
    /// that came [`ECHO`] or more after the owner's input last reached it,
    /// or it was last told a new size, rather than as its answer; `None`
    /// before the first. The first slice of its own calls `wake`, as one
    /// told does, and the next after [`Session::clear_printed`].
    pub fn printed_at(&self) -> Option<Instant> {
        self.shared
            .instant(self.shared.printed.load(Ordering::SeqCst))
    }

    /// Lets the program's next slice of its own call `wake` again, as the
    /// owner, having found it quiet, waits for it to print: it calls it
    /// before it looks at [`Session::printed_at`], so that a slice that
    /// came after its look calls `wake`.
    pub fn clear_printed(&self) {
        self.shared.printed_woken.store(false, Ordering::SeqCst);
    }

    /// Whether the program's output has ended: the program, and every
    /// process that it left, have closed the terminal; or the session can
    /// no longer read it, as when its I/O thread panicked, with the program
    /// still there.
    pub fn has_ended(&self) -> bool {
        self.shared.ended.load(Ordering::Acquire)
    }

    /// The name of the program in the terminal's foreground, as
    /// [`Pty::foreground_program`] gives it.
    pub fn foreground_program(&self) -> Option<String> {
        self.pty.foreground_program()
    }

    /// Whether the terminal hides what is typed, as a password's prompt
    /// does, as [`Pty::hides_input`] tells.
    pub fn hides_input(&self) -> bool {
        self.pty.hides_input()
    }

    /// How many bytes of output the program has written, which the I/O
    /// thread has read, since the session started.
    pub fn output_bytes(&self) -> u64 {
        self.shared.bytes.load(Ordering::Relaxed)
    }

    /// The names of the processes of the terminal, the program's and its
    /// jobs', as [`Pty::programs`] gives them.
    pub fn programs(&self) -> Vec<String> {
        self.pty.programs()
    }

    /// The process group in the terminal's foreground, as
    /// [`Pty::foreground_process_group`] gives it.
    pub fn foreground_group(&self) -> Option<u32> {
        self.pty.foreground_process_group()
    }

    /// The names that the programs in the terminal's foreground go by, as
    /// [`Pty::foreground_names`] gives them.
    pub fn foreground_names(&self) -> Vec<String> {
        self.pty.foreground_names()
    }

    /// The working directory of the program in the terminal's foreground,
    /// as [`Pty::foreground_directory`] gives it.
    pub fn foreground_directory(&self) -> Option<std::path::PathBuf> {
        self.pty.foreground_directory()
    }

    /// The working directory of the terminal's session, its shell's, as
    /// [`Pty::session_directory`] gives it.
    pub fn session_directory(&self) -> Option<std::path::PathBuf> {
        self.pty.session_directory()
    }

    /// How the program ended, if it has.
    pub fn exit(&mut self) -> io::Result<Option<Exit>> {
        self.pty.try_wait()
    }

    /// Sends `bytes` to the program, as they are, leaving the view where it
    /// is.
    pub fn write(&self, bytes: impl Into<Vec<u8>>) {
        self.shared.queue.push(bytes.into());
    }

    /// Scrolls the view of the terminal's primary screen, as
    /// [`Terminal::scroll_viewport`] does.
    pub fn scroll(&self, scroll: Scroll) {
        self.lock().scroll_viewport(scroll);
    }

    /// Scrolls the view of the terminal's primary screen by `rows`, up
    /// where positive, of a share of a row too, as
    /// [`Terminal::scroll_viewport_by`] does.
    pub fn scroll_by(&self, rows: f64) {
        self.lock().scroll_viewport_by(rows);
    }

    /// Scrolls the view of the terminal's primary screen to `place`, its
    /// first row's number and a share of a row past it, as
    /// [`Terminal::scroll_viewport_to`] does.
    pub fn scroll_to(&self, place: f64) {
        self.lock().scroll_viewport_to(place);
    }

    /// Lets the view's share of a row go, as
    /// [`Terminal::drop_viewport_fraction`] does.
    pub fn drop_fraction(&self) {
        self.lock().drop_viewport_fraction();
    }

    /// Where the view is while it is above the screen, as only a scroll
    /// moves it there: its rows' origin and its share of a row, as
    /// [`Terminal::viewport_fraction`] tells it; none at the screen, where
    /// output moves the view.
    pub fn scrolled_place(&self) -> Option<(terminal::Origin, f32)> {
        let terminal = self.lock();
        (terminal.viewport_offset() > 0).then(|| (terminal.origin(), terminal.viewport_fraction()))
    }

    /// The numbers of the primary screen's oldest row, the scrollback's
    /// first, and of the screen's first row, between which the view
    /// scrolls, as output has them now.
    pub fn row_ends(&self) -> (i64, i64) {
        let terminal = self.lock();
        (
            terminal.row_number(0),
            terminal.row_number(terminal.scrollback_rows()),
        )
    }

    /// Sends what `event` sends, as the terminal's modes and keyboard flags
    /// have it, with the keyboard's `options`. A key that sends something
    /// brings the view back to the screen, as typing does. A key with
    /// Command held reaches the program only through the kitty protocol,
    /// which reports Super, as xterm's sequences have no Command: of no
    /// keyboard flags now, it sends nothing.
    pub fn key(&self, event: &KeyEvent<'_>, options: KeyOptions) {
        let mut bytes = Vec::new();
        {
            let mut terminal = self.lock();
            let flags = terminal.keyboard_flags();
            if event.mods.super_key && flags == lokyr_vt_core::terminal::KeyboardFlags::NONE {
                return;
            }
            input::encode_key(event, &terminal.input_modes(), flags, options, &mut bytes);
            typed(&mut terminal, &bytes);
        }
        self.write(bytes);
    }

    /// Sends what a click of the left button at column `col` of the row
    /// numbered `row` sends the shell at its prompt, as its prompt
    /// announced, [`Terminal::prompt_click`]: the arrows to the clicked
    /// character, as the keys and the keyboard's protocol send them now,
    /// or the click itself, of SGR's encoding. Whether it sent something.
    pub fn prompt_click(&self, col: u16, row: i64) -> bool {
        let mut bytes = Vec::new();
        {
            let mut terminal = self.lock();
            let Some(click) = terminal.prompt_click(col, row) else {
                return false;
            };
            match click {
                terminal::PromptClick::Event { col, row } => bytes.extend_from_slice(
                    format!("\x1b[<0;{col};{row}M\x1b[<0;{col};{row}m").as_bytes(),
                ),
                arrows => push_arrows(&terminal, Some(arrows), &mut bytes),
            }
            typed(&mut terminal, &bytes);
        }
        self.write(bytes);
        true
    }

    /// Sends what the key `event`, which deletes or types, sends in place
    /// of the selection, where it lies within the command line that the
    /// shell edits, as its prompt announced that its line editor takes the
    /// arrows or the clicks, [`Terminal::command_line_selection`]: the
    /// arrows to the selection's end, as many Backspaces as it holds
    /// characters, then the key, but a Backspace or a Delete, which they
    /// took; the selection goes. Whether it did, of nothing sent otherwise.
    pub fn replace_selection(&self, event: &KeyEvent<'_>, options: KeyOptions) -> bool {
        let mut bytes = Vec::new();
        {
            let mut terminal = self.lock();
            let Some((arrows, deletes)) = terminal.command_line_selection() else {
                return false;
            };
            push_arrows(&terminal, arrows, &mut bytes);
            push_keys(&terminal, input::Key::Backspace, deletes, &mut bytes);
            if !matches!(event.key, input::Key::Backspace | input::Key::Delete) {
                let flags = terminal.keyboard_flags();
                input::encode_key(event, &terminal.input_modes(), flags, options, &mut bytes);
            }
            terminal.clear_selection();
            typed(&mut terminal, &bytes);
        }
        self.write(bytes);
        true
    }

    /// Sends what `event` sends, and returns whether the program takes the
    /// mouse, as [`input::encode_mouse`] does.
    pub fn mouse(&self, event: &MouseEvent) -> bool {
        let mut bytes = Vec::new();
        let taken = {
            let terminal = self.lock();
            let alternate = terminal.is_alternate_screen();
            input::encode_mouse(event, &terminal.input_modes(), alternate, &mut bytes)
        };
        self.write(bytes);
        taken
    }

    /// Whether the program would take the mouse's `event`, as
    /// [`Session::mouse`] tells, sending nothing.
    pub fn takes_mouse(&self, event: &MouseEvent) -> bool {
        let terminal = self.lock();
        let alternate = terminal.is_alternate_screen();
        input::encode_mouse(event, &terminal.input_modes(), alternate, &mut Vec::new())
    }

    /// Tells the program that the terminal gained or lost the focus, if it
    /// asked.
    pub fn focus(&self, focused: bool) {
        let mut bytes = Vec::new();
        input::encode_focus(focused, &self.lock().input_modes(), &mut bytes);
        self.write(bytes);
    }

    /// Gives the terminal the theme's `colors`: a program that asked is told
    /// their scheme at once, as their change's report waits for no output.
    pub fn set_default_colors(&self, colors: Colors) {
        let replies = {
            let mut terminal = self.lock();
            terminal.set_default_colors(colors);
            terminal.take_replies()
        };
        if !replies.is_empty() {
            self.shared.queue.push_replies(replies);
        }
    }

    /// Answers `request`, a program's read of the clipboard that the user
    /// allowed, with `data`, what the clipboard holds: the answer goes to
    /// the program at once, whole, as keys do, as a program can wait for it
    /// without writing anything.
    pub fn reply_clipboard(&self, request: ClipboardRequest, data: &[u8]) {
        self.shared
            .queue
            .push(Terminal::clipboard_answer(request, data));
    }

    /// Sends `text`, which an input method committed rather than a key
    /// typed, as the kitty protocol's flags have it, and brings the view
    /// back to the screen.
    pub fn text(&self, text: &str) {
        let mut bytes = Vec::new();
        {
            let mut terminal = self.lock();
            input::encode_text(text, terminal.keyboard_flags(), &mut bytes);
            typed(&mut terminal, &bytes);
        }
        self.write(bytes);
    }

    /// Sends `text` as it is, its control characters too, as keys that
    /// typed it would, and brings the view back to the screen.
    pub fn send(&self, text: &str) {
        let bytes = text.as_bytes().to_vec();
        typed(&mut self.lock(), &bytes);
        self.write(bytes);
    }

    /// Pastes `text`, in one entry of the queue, so that no reply comes
    /// between its brackets; the writer writes it in chunks. The view comes
    /// back to the screen.
    pub fn paste(&self, text: &str) {
        let mut bytes = Vec::new();
        {
            let mut terminal = self.lock();
            input::encode_paste(text, &terminal.input_modes(), &mut bytes);
            typed(&mut terminal, &bytes);
        }
        self.write(bytes);
    }

    /// Gives the terminal and the program `size`: the grid first, so that
    /// the program redraws, on SIGWINCH, at the new size.
    pub fn resize(&self, size: Size) -> io::Result<()> {
        self.lock().resize(size.cols, size.rows);
        self.shared.asked_now();
        self.pty.resize(size)
    }

    /// Tells the program that its terminal's size changed, through SIGWINCH,
    /// without changing the PTY's: for an embedder whose grid came back to
    /// the size that the program was told last, which the program must
    /// draw again, as the grid's prompt or screen changed meanwhile.
    pub fn signal_resize(&self) -> io::Result<()> {
        self.shared.asked_now();
        self.pty.signal_resize()
    }

    /// Tells the program `size` through the PTY, without resizing the grid,
    /// which the embedder resized first: one that resizes the grid at each
    /// step of a live resize tells the program at its own pace, so that it
    /// redraws a few times a second rather than at each step.
    pub fn resize_pty(&self, size: Size) -> io::Result<()> {
        self.shared.asked_now();
        self.pty.resize(size)
    }

    /// How many slices of output the I/O thread has parsed, as an embedder
    /// that waits for the program's answer to its new size counts them.
    pub fn slices(&self) -> u64 {
        self.shared.slices.load(Ordering::Acquire)
    }
}

/// Appends to `bytes` the left or the right arrows of `arrows`, as the
/// keys and the keyboard's protocol of `terminal` send them now.
fn push_arrows(terminal: &Terminal, arrows: Option<terminal::PromptClick>, bytes: &mut Vec<u8>) {
    match arrows {
        Some(terminal::PromptClick::Left(times)) => {
            push_keys(terminal, input::Key::Left, times, bytes);
        }
        Some(terminal::PromptClick::Right(times)) => {
            push_keys(terminal, input::Key::Right, times, bytes);
        }
        _ => {}
    }
}

/// Appends to `bytes` what `key`, of no modifier, sends `times` times, a
/// press and a release each, as the keys and the keyboard's protocol of
/// `terminal` send them now.
fn push_keys(terminal: &Terminal, key: input::Key, times: usize, bytes: &mut Vec<u8>) {
    let (modes, flags) = (terminal.input_modes(), terminal.keyboard_flags());
    for _ in 0..times {
        for action in [input::KeyAction::Press, input::KeyAction::Release] {
            let event = KeyEvent {
                key,
                action,
                mods: input::Mods::default(),
                text: "",
                unmodified: "",
                base_layout: None,
            };
            input::encode_key(&event, &modes, flags, KeyOptions::default(), bytes);
        }
    }
}

/// Brings the view of `terminal` back to the screen for `bytes`, input
/// that the user sent, if it sends anything: a modifier alone sends
/// nothing, and leaves the view.
fn typed(terminal: &mut Terminal, bytes: &[u8]) {
    if !bytes.is_empty() {
        terminal.scroll_viewport(Scroll::Bottom);
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // The writer stops; the program's hang-up, as the PTY drops, ends
        // the output, and with it the I/O thread.
        self.shared.queue.close();
    }
}

/// Reads `restored`'s rows and writes them in the terminal before the
/// program's first output, a slice at a time under the lock, as output is, so that the main thread
/// waits for a slice at most, its frames showing the rows as they come:
/// its rows, read as though a program printed them, then its line, dimmed,
/// from a row's start, the cursor on the row after. The archive's prompts
/// tell their own blank rows, so that each slice reads of the blocks'
/// spacing off, which the main thread may turn on meanwhile. What the
/// reading told, as the commands' starts and ends, is past, and dropped.
fn replay(shared: &Shared, parser: &mut Parser, restored: &Restored) {
    let Some(rows) = (restored.rows)() else {
        return;
    };
    let read = |parser: &mut Parser, bytes: &[u8]| {
        let mut terminal = shared.terminal.lock_in_turn();
        let spacing = terminal.block_spacing();
        terminal.set_block_spacing(false);
        parser.advance(&mut *terminal, bytes);
        terminal.set_block_spacing(spacing);
        terminal.take_events();
        terminal.take_replies();
    };
    for part in rows.chunks(SLICE) {
        read(parser, part);
    }
    let after_text = shared.terminal.lock_in_turn().cursor_cell().0 > 0;
    let mut line = String::new();
    if after_text {
        line.push_str("\r\n");
    }
    line.push_str("\x1b[0;2m");
    line.push_str(&restored.line);
    line.push_str("\x1b[0m\r\n");
    // What the rows left but the rows, as a file's bytes may: the pen and
    // the modes of a soft reset, the mouse's, the focus's, bracketed paste,
    // the alternate screen, the keyboard's flags, the titles; then the
    // folder, the tab's color and the bells, which the new shell tells.
    line.push_str(LEFT_AS_NEW);
    read(parser, line.as_bytes());
    shared.terminal.lock_in_turn().forget_told();
    shared.changed(false);
}

/// The sequences that leave a terminal of the modes that a reading may set
/// as a new one has them, its rows kept: DECSTR, the mouse's reports and
/// encodings off, the focus's reports, bracketed paste, the primary screen,
/// the keyboard's flags of none, and empty titles.
const LEFT_AS_NEW: &str = concat!(
    "\x1b[!p",
    "\x1b[?9;1000;1001;1002;1003;1005;1006;1015;1016l",
    "\x1b[?1004;2004l",
    "\x1b[?1049l",
    "\x1b[=0;1u",
    "\x1b]0;\x1b\\",
);

fn read_output(
    shared: &Shared,
    mut output: ReadAhead,
    sync_timeout: Duration,
    restored: Option<&Restored>,
) {
    let _ending = Ending(shared);
    let mut parser = Parser::new();
    // What the pane showed as the app quit, before what its program
    // writes, which waits in the reader meanwhile.
    if let Some(restored) = restored {
        replay(shared, &mut parser, restored);
    }
    // The triggers match the lines that the program writes, none that the
    // pane showed again.
    let mut matching = Matching::new(shared);
    // The synchronized update under way, by its number, and its deadline.
    let mut update = 0;
    let mut deadline = None;
    loop {
        // A wait past the deadline still takes what is there, so that output
        // that never stops never times a wait out: the deadline is looked
        // at before each slice, rather than left to the wait.
        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            deadline = None;
            let mut terminal = shared.terminal.lock_in_turn();
            let late = terminal.synchronized_output() && terminal.synchronized_updates() == update;
            if late {
                terminal.end_synchronized_output();
                drop(terminal);
                shared.changed(false);
            }
        }
        let slice = match output.next(deadline) {
            Next::Output(slice) => slice,
            Next::TimedOut => continue,
            Next::End => break,
        };
        // Output of the program's own, rather than its answer to input or
        // to a new size; its first since the main thread found it quiet
        // tells it.
        let came = Instant::now();
        let own = shared
            .instant(shared.asked.load(Ordering::SeqCst))
            .is_none_or(|asked| came.saturating_duration_since(asked) >= ECHO);
        let started = own && {
            shared.printed.store(shared.stamp(came), Ordering::SeqCst);
            !shared.printed_woken.swap(true, Ordering::SeqCst)
        };
        let n = slice.len();
        let mut terminal = shared.terminal.lock_in_turn();
        let bells = terminal.bells();
        matching.before(shared, &terminal);
        parser.advance(&mut *terminal, &slice);
        // Its buffer goes back to the reader.
        drop(slice);
        let matched = matching.after(shared, &terminal);
        let told = started || matched || terminal.has_events() || terminal.bells() != bells;
        if terminal.output_scrolls_view() {
            terminal.scroll_viewport(Scroll::Bottom);
        }
        let replies = terminal.take_replies();
        let synchronized = terminal
            .synchronized_output()
            .then(|| terminal.synchronized_updates());
        shared.slices.fetch_add(1, Ordering::AcqRel);
        drop(terminal);
        shared.bytes.fetch_add(n as u64, Ordering::Relaxed);
        shared.queue.push_replies(replies);
        // Each update that starts has its own deadline, which output does
        // not put off.
        if let Some(started) = synchronized.filter(|&started| started != update) {
            update = started;
            deadline = Some(Instant::now() + sync_timeout);
        }
        shared.changed(told);
    }
}

/// Where the lines that the triggers matched last end on a screen: the
/// number of the row past them, the first of a line not matched yet, of
/// the rows' epoch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Mark {
    epoch: u64,
    row: i64,
}

/// What the I/O thread matches the triggers of: the triggers that it holds,
/// of the generation of the session's, where the lines that it matched
/// last end on each screen, the primary's first, and whether the alternate
/// screen showed at its last look.
///
/// A line completes as the cursor goes past it: the logical lines that end
/// above the cursor's own are matched once each, after each slice, those
/// that the cursor goes back over to write again not again. The rows that
/// a resize renumbers, and those of a screen whose epoch changed, start
/// again from the cursor's line, as do the triggers that the owner sets.
/// The alternate screen, which a program clears as it shows it, starts
/// from its first row each time.
struct Matching {
    triggers: Option<Arc<Triggers>>,
    generation: u64,
    marks: [Option<Mark>; 2],
    alternate: bool,
}

impl Matching {
    /// What the I/O thread matches of `shared`'s triggers, from the
    /// cursor's line now.
    fn new(shared: &Shared) -> Self {
        let generation = shared.triggers_changed.load(Ordering::Acquire);
        let triggers = lock(&shared.triggers).clone();
        let terminal = shared.terminal.lock_in_turn();
        let mut matching = Self {
            triggers,
            generation,
            marks: [None, None],
            alternate: terminal.is_alternate_screen(),
        };
        matching.mark_at_cursor(&terminal);
        matching
    }

    /// Takes the session's triggers again where they changed, from the
    /// cursor's line, and starts again from it on the active screen of
    /// `terminal`, locked, where a resize renumbered its rows: before a
    /// slice's parse, so that the lines that it brings are matched.
    fn before(&mut self, shared: &Shared, terminal: &Terminal) {
        let generation = shared.triggers_changed.load(Ordering::Acquire);
        if generation != self.generation {
            self.generation = generation;
            self.triggers = lock(&shared.triggers).clone();
            self.marks = [None, None];
            self.mark_at_cursor(terminal);
            return;
        }
        if self.triggers.is_none() {
            return;
        }
        let alternate = usize::from(terminal.is_alternate_screen());
        if self.marks[alternate].is_some_and(|mark| mark.epoch != terminal.origin().epoch) {
            self.mark_at_cursor(terminal);
        }
    }

    /// Marks the active screen of `terminal` as matched up to the cursor's
    /// line.
    fn mark_at_cursor(&mut self, terminal: &Terminal) {
        let alternate = terminal.is_alternate_screen();
        let screen = Screen::of(terminal, alternate);
        self.marks[usize::from(alternate)] = Some(Mark {
            epoch: screen.epoch(),
            row: screen.number(screen.cursor_line()),
        });
    }

    /// Matches the lines of `terminal`, locked, that completed since its
    /// last look, and hands their matches to the main thread; whether it
    /// found one. The lines of the active screen, and those of the screen
    /// that the slice left, before the switch, first. A screen that it has
    /// not marked, as the alternate one each time that it shows, is matched
    /// from its first row; one whose epoch changed, from its cursor's line.
    fn after(&mut self, shared: &Shared, terminal: &Terminal) -> bool {
        let Some(triggers) = self.triggers.clone() else {
            return false;
        };
        let alternate = terminal.is_alternate_screen();
        let left = std::mem::replace(&mut self.alternate, alternate);
        let mut found = Vec::new();
        if left != alternate {
            self.match_screen(&Screen::of(terminal, left), &triggers, shared, &mut found);
            if alternate {
                self.marks[1] = None;
            }
        }
        self.match_screen(
            &Screen::of(terminal, alternate),
            &triggers,
            shared,
            &mut found,
        );
        if found.is_empty() {
            return false;
        }
        // Of the triggers in force alone: those that the owner set while
        // these matched drop them, as their indexes are no longer theirs.
        let mut matched = lock(&shared.matched);
        if shared.triggers_changed.load(Ordering::Acquire) != self.generation {
            return false;
        }
        matched.extend(found);
        true
    }

    /// Adds to `found` the matches of `triggers` in the lines of `screen`
    /// that completed since its last look, within the room that `shared`'s
    /// matches leave, and marks it matched up to its cursor's line.
    fn match_screen(
        &mut self,
        screen: &Screen<'_>,
        triggers: &Triggers,
        shared: &Shared,
        found: &mut Vec<TriggerMatch>,
    ) {
        let epoch = screen.epoch();
        let at = usize::from(screen.alternate);
        let cursor = screen.cursor_line();
        let mark = match self.marks[at] {
            None => Mark {
                epoch,
                row: screen.number(0),
            },
            Some(mark) if mark.epoch == epoch => mark,
            Some(_) => {
                self.marks[at] = Some(Mark {
                    epoch,
                    row: screen.number(cursor),
                });
                return;
            }
        };
        // A row that left the list was matched or lost with it.
        let first = screen.index(mark.row).unwrap_or_else(|| {
            if mark.row < screen.number(0) {
                0
            } else {
                cursor
            }
        });
        let room = MOST_TRIGGER_MATCHES
            .saturating_sub(lock(&shared.matched).len())
            .saturating_sub(found.len());
        if first < cursor && room > 0 {
            let place = |(row, col): (usize, u16)| (col, screen.number(row));
            found.extend(
                lokyr_search::match_lines(screen.rows, first..cursor, triggers, room)
                    .into_iter()
                    .map(|found| TriggerMatch {
                        trigger: found.trigger,
                        epoch,
                        alternate: screen.alternate,
                        start: place(found.start),
                        end: place(found.end),
                        groups: found.groups,
                        line: found.line,
                    }),
            );
        }
        // The cursor that goes back up leaves the lines past it matched.
        self.marks[at] = Some(Mark {
            epoch,
            row: mark.row.max(screen.number(cursor)),
        });
    }
}

/// A screen of a terminal, the alternate one or the primary one, active or
/// not: its rows and its cursor, which the rows' numbers are of.
struct Screen<'a> {
    alternate: bool,
    rows: &'a lokyr_vt_core::page::PageList,
    cursor: terminal::Cursor,
}

impl<'a> Screen<'a> {
    /// The alternate screen of `terminal`, or the primary one.
    fn of(terminal: &'a Terminal, alternate: bool) -> Self {
        Self {
            alternate,
            rows: terminal.rows_of(alternate),
            cursor: terminal.cursor_of(alternate),
        }
    }

    /// The epoch of its rows' numbers.
    fn epoch(&self) -> u64 {
        self.rows.epoch()
    }

    /// The number of its row at `index` of its list, as the terminal
    /// numbers the active screen's.
    fn number(&self, index: usize) -> i64 {
        // Fewer rows, and scrolls, than an `i64` holds.
        let first = self.rows.scrolled() as i64 - self.rows.scrollback_rows() as i64;
        first.saturating_add(index as i64)
    }

    /// The index in its list of the row numbered `row`, if the list holds
    /// it.
    fn index(&self, row: i64) -> Option<usize> {
        let index = usize::try_from(row.checked_sub(self.number(0))?).ok()?;
        (index < self.rows.total_rows()).then_some(index)
    }

    /// The index of the first row of the cursor's logical line, past the
    /// lines that completed.
    fn cursor_line(&self) -> usize {
        let index = (self.rows.scrollback_rows() + usize::from(self.cursor.y))
            .min(self.rows.total_rows().saturating_sub(1));
        lokyr_search::line_start(self.rows, index)
    }
}

/// The value under `mutex`, whatever thread panicked with it held, as the
/// triggers and their matches stay whole through any panic.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Ends the session as the I/O thread ends, as the output does or by a
/// panic, so that a pane whose thread panicked does not hang without a
/// word: the update under way ends, and the main thread is told.
struct Ending<'a>(&'a Shared);

impl Drop for Ending<'_> {
    fn drop(&mut self) {
        // No more output can end the update under way.
        self.0.terminal.lock_in_turn().end_synchronized_output();
        self.0.ended.store(true, Ordering::Release);
        self.0.grid_woken.store(true, Ordering::Release);
        self.0.told_woken.store(true, Ordering::Release);
        if thread::panicking() {
            // A wake that panics again, as the thread unwinds, would abort
            // the app.
            let _ = std::panic::catch_unwind(AssertUnwindSafe(|| (self.0.wake)()));
        } else {
            (self.0.wake)();
        }
    }
}

/// The writer thread: writes what the queue holds, in order, each entry in
/// writes of [`PASTE_CHUNK`] bytes at most, so that it stops between two
/// of them once the session closes.
fn write_input(shared: &Shared, mut writer: PtyWriter) {
    while let Some((bytes, reply)) = shared.queue.next() {
        for chunk in bytes.chunks(PASTE_CHUNK) {
            if shared.queue.is_closed() {
                return;
            }
            // The owner's input, whose echo, which the terminal's line
            // discipline may give as it is written, is not the program's
            // own output; the replies to the program's queries are not
            // asked.
            if !reply {
                shared.asked_now();
            }
            // The program has gone, or the PTY has: what follows has no one
            // to read it.
            if writer.write_all(chunk).is_err() {
                shared.queue.close();
                return;
            }
            if !reply {
                shared.asked_now();
            }
        }
    }
}

#[cfg(test)]
mod tests;
