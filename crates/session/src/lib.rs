//! The session behind a pane.
//!
//! Owns a PTY, its child process and the terminal state, feeds the output to
//! the parser from a dedicated I/O thread, and produces the snapshots the
//! renderer reads.

#![forbid(unsafe_code)]

mod control;
mod drags;
mod drops;
mod image_files;
mod lock;
mod queue;

use std::fmt;
use std::io::{self, Write};
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use lokyr_pty::{Exit, Foreground, Next, Origin, Pty, Pusher, ReadAhead, Size, Waker};
use lokyr_search::Triggers;
use lokyr_vt_core::input::{self, KeyEvent, KeyOptions, MouseEvent};
use lokyr_vt_core::parser::{Parser, Stop};
use lokyr_vt_core::terminal::{
    self, ClipboardRequest, Colors, ImageFile, LineEnd, Scroll, Snapshot, Terminal,
};

use control::Control;
pub use control::{ControlEvent, MOST_HELD_OUTPUT};
use drags::Drags;
pub use drags::{DragAsk, DragData, DragOut};
use drops::Drops;
pub use drops::{Drag, Dropped, FILES};
use image_files::ImageFiles;
use lock::FairMutex;
use queue::Queue;

/// The most bytes that the I/O thread parses at a time, with the lock held.
const SLICE: usize = 64 * 1024;

/// The most time that the I/O thread spends a take matching the triggers
/// of the lines that it reads of their cells, under the terminal's lock,
/// which the frames wait for; the rest of the take's such lines, past the
/// first [`LEAST_ROWS_MATCHED`], go unmatched, as a flood of them would
/// hold the lock.
const ROWS_MATCHING: Duration = Duration::from_millis(4);

/// The lines of a take that the I/O thread matches whatever the time, about
/// a screen's: a busy system may set the thread aside for longer than
/// [`ROWS_MATCHING`] before it matched them, whose work is little.
const LEAST_ROWS_MATCHED: usize = 64;

/// The most batches of completed lines that wait for the triggers' thread,
/// each a slice's lines at most: past them, a batch goes unmatched.
const MATCHER_QUEUE: usize = 16;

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
    /// Its own text, as its cells read, which a highlight of it holds to.
    pub text: String,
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
    /// How many batches of lines the matcher's thread had no room for, as
    /// it matched slower than the output came, left unmatched.
    unmatched: AtomicU64,
    /// Whether the matcher's thread waits before each batch, as a slow one
    /// would, which the tests set.
    #[cfg(test)]
    matcher_held: AtomicBool,
    /// The lines that matched last, of the I/O thread's reads and of the
    /// matcher's texts, [`MOST_RECENT_LINES`] at most.
    recent: Mutex<std::collections::VecDeque<SeenLine>>,
    /// tmux's control mode, while the program's output is tmux's.
    control: Control,
    /// The drags over the terminal, and what is dropped there.
    drops: Drops,
    /// What the program drags out of it.
    drags: Drags,
    /// Whether the terminal answers its program's questions, such as its
    /// attributes or the cursor's place: a source's program runs under
    /// another terminal, which answers them already.
    answers: bool,
    /// Whether the owner dropped the session, which ends the output of a
    /// source, of no hang-up to end it.
    closed: AtomicBool,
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

    /// Tells the main thread of something told, unless something told
    /// waits for it already, of no change of the grid.
    fn told(&self) {
        if !self.told_woken.swap(true, Ordering::AcqRel) {
            (self.wake)();
        }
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

/// What [`Session::snapshot`] tells of the screen that it copied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Copied {
    /// How many of its rows changed.
    pub rows: usize,
    /// When the first of the animated images that it shows has another
    /// frame, which another snapshot then carries; `None` of none that
    /// moves by itself.
    pub images_due: Option<Instant>,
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
///
/// A program that runs elsewhere, of [`Session::of_source`], has no PTY:
/// its [`Source`] gives the output, from a thread of its owner's, which the
/// I/O thread parses as a PTY's, and the writer writes the input to its
/// sink; dropping the session ends its output and its threads.
pub struct Session {
    shared: Arc<Shared>,
    process: Process,
    /// Wakes the I/O thread's wait for output, as the control mode's end
    /// that the owner asks for does.
    waker: Waker,
}

/// What runs behind a session: a program in a PTY of its own, or a source
/// whose program runs elsewhere.
enum Process {
    Pty(Pty),
    Source(Sink),
}

/// A source's side of the session that keeps it: what the terminal's new
/// sizes are told to, the last size told, and the status that the source
/// gives at its end.
struct Sink {
    resized: Box<dyn Fn(Size) + Send + Sync>,
    told: Mutex<Size>,
    exit: Arc<Mutex<Option<Exit>>>,
}

/// The output of a session of no PTY, as [`Session::of_source`] gives it,
/// which its owner gives from any thread: the program's bytes, in order,
/// then its end. Dropping it ends the output, of no status.
#[derive(Debug)]
pub struct Source {
    pusher: Pusher,
    exit: Arc<Mutex<Option<Exit>>>,
    /// The columns and rows that its terminal started of.
    size: (u16, u16),
}

impl Source {
    /// Gives the terminal `bytes` of output, after those given before,
    /// waiting while the bytes that wait for the I/O thread fill its
    /// buffers, as a program waits while its terminal is behind. Whether
    /// the terminal takes them: none once the session has gone, nor after
    /// the end.
    pub fn push(&self, bytes: &[u8]) -> bool {
        self.pusher.push(bytes)
    }

    /// Resizes the terminal to `columns` by `rows`, after the bytes given
    /// before and before those given after, as the program's own terminal
    /// was resized between them, which it then draws again for: the
    /// prompt that it draws again is cleared as of a resize of a PTY's.
    /// Whether the terminal takes it: none once the session has gone, nor
    /// after the end.
    pub fn resize(&self, columns: u16, rows: u16) -> bool {
        self.pusher.push_size(Size {
            cols: columns,
            rows,
            width: 0,
            height: 0,
        })
    }

    /// Ends the output, after the bytes given before, the program having
    /// ended as `exit` tells, if the source knows: [`Session::exit`] gives
    /// it once [`Session::has_ended`] tells the end.
    pub fn end(self, exit: Option<Exit>) {
        *lock(&self.exit) = exit;
        self.pusher.end();
    }
}

/// What writes a terminal's input to a pane of tmux's, in the control mode
/// of the session that gave it, as `send-keys` commands: of what was
/// written since the last flush, which the writer thread does once no
/// input waits, so that the keys typed meanwhile go in one command. Its
/// writes fail once that control mode has ended, or its session has gone.
#[derive(Debug)]
pub struct TmuxInput {
    shared: Weak<Shared>,
    /// The number of its control mode.
    started: u64,
    pane: lokyr_tmux::PaneId,
    /// What was written since the last flush.
    pending: Vec<u8>,
}

impl TmuxInput {
    /// The most bytes that wait for a flush, past which they go.
    const MOST_PENDING: usize = 16 * lokyr_tmux::Command::KEYS_A_LINE;

    /// The session whose control mode is still its own.
    fn shared(&self) -> io::Result<Arc<Shared>> {
        self.shared
            .upgrade()
            .filter(|shared| shared.control.under_way() == Some(self.started))
            .ok_or_else(|| io::Error::from(io::ErrorKind::BrokenPipe))
    }
}

impl Write for TmuxInput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.shared()?;
        self.pending.extend_from_slice(bytes);
        if self.pending.len() >= Self::MOST_PENDING {
            self.flush()?;
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.pending.is_empty() {
            return Ok(());
        }
        let shared = self.shared()?;
        let pending = std::mem::take(&mut self.pending);
        let commands = lokyr_tmux::Command::send_keys(self.pane, &pending);
        for (at, command) in commands.iter().enumerate() {
            // A paste or a drop waits for tmux to answer some of what went
            // before, so that a key of another pane, a command alone, which
            // does not, is behind little of it.
            let waits = at > 0;
            // A full queue's room waited for, as a terminal's own writes
            // wait for a program that reads not; the control mode's end
            // ends the wait.
            while shared
                .control
                .send_in(self.started, command, waits, &shared.queue)
                .is_none()
            {
                self.shared()?;
                if !waits || shared.control.wait_for_answers(command) {
                    shared.queue.wait_for_room();
                }
            }
        }
        Ok(())
    }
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
        let pty = lokyr_pty::spawn(&options.pty)?;
        let programs = pty.foreground().map_err(Error::Threads)?;
        let output = pty
            .reader()
            .and_then(|reader| reader.read_ahead(SLICE, move || programs.may_relay()))
            .map_err(Error::Threads)?;
        let writer = pty.writer().map_err(Error::Threads)?;
        let foreground = pty.foreground().map_err(Error::Threads)?;
        let token = pty.shell_token().map(str::to_owned);
        Self::start(
            options,
            output,
            writer,
            Some(foreground),
            token.as_deref(),
            Process::Pty(pty),
            wake,
        )
    }

    /// Starts a terminal whose program runs elsewhere, of no PTY nor
    /// process of its own, as a pane of a remote multiplexer's is: its
    /// output comes of the [`Source`] that this gives, its input, the
    /// keys, the pastes and the focus's reports, goes to `input`, and its
    /// new sizes to `resized`, each as the PTY's would. The terminal
    /// answers none of its program's questions, which the terminal that
    /// the program runs under answers already. Its size is
    /// `options.pty.size`, of `options.pty`'s alone; the terminal's, the
    /// triggers' and the rest of `options` as [`Session::spawn`] takes
    /// them, as `wake` is. The process's reads tell none, as of a terminal
    /// that has none.
    pub fn of_source(
        options: &Options,
        input: impl Write + Send + 'static,
        resized: impl Fn(Size) + Send + Sync + 'static,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<(Self, Source), Error> {
        let (output, pusher) = ReadAhead::pushed(SLICE).map_err(Error::Threads)?;
        let exit = Arc::new(Mutex::new(None));
        let sink = Sink {
            resized: Box::new(resized),
            told: Mutex::new(options.pty.size),
            exit: Arc::clone(&exit),
        };
        let session = Self::start(
            options,
            output,
            input,
            None,
            None,
            Process::Source(sink),
            wake,
        )?;
        let size = (options.pty.size.cols, options.pty.size.rows);
        Ok((session, Source { pusher, exit, size }))
    }

    /// Starts the session's threads, of `output`'s bytes and of `writer`,
    /// as [`Session::spawn`] and [`Session::of_source`] give them.
    fn start(
        options: &Options,
        output: ReadAhead,
        writer: impl Write + Send + 'static,
        foreground: Option<Foreground>,
        shell_token: Option<&str>,
        process: Process,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, Error> {
        let size = options.pty.size;
        let waker = output.waker();
        let answers = matches!(process, Process::Pty(_));
        // Of the theme's colors and the cell's size before the output's
        // thread reads the program's first bytes.
        let mut terminal = Terminal::new(
            size.cols,
            size.rows,
            terminal::Options {
                // A source's program names files of its own machine.
                image_files: answers,
                ..options.terminal.clone()
            },
        );
        if let Some(colors) = &options.colors {
            terminal.set_default_colors(colors.clone());
        }
        if let Some((width, height)) = options.cell_size {
            terminal.set_cell_size(width, height);
        }
        // The marks of the shell's integration tell its token.
        terminal.set_shell_token(shell_token);
        terminal.set_takes_drops(true);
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
            unmatched: AtomicU64::new(0),
            #[cfg(test)]
            matcher_held: AtomicBool::new(false),
            recent: Mutex::new(std::collections::VecDeque::new()),
            control: Control::default(),
            drops: Drops::default(),
            drags: Drags::default(),
            answers,
            closed: AtomicBool::new(false),
        });
        let sync_timeout = options.sync_timeout;
        let restored = options.restored.clone();
        {
            let shared = Arc::clone(&shared);
            thread::Builder::new()
                .name("session-io".into())
                .spawn(move || {
                    read_output(&shared, output, foreground, sync_timeout, restored.as_ref());
                })
                .map_err(Error::Threads)?;
        }
        {
            let shared = Arc::clone(&shared);
            thread::Builder::new()
                .name("session-write".into())
                .spawn(move || write_input(&shared, writer))
                .map_err(Error::Threads)?;
        }
        Ok(Self {
            shared,
            process,
            waker,
        })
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

    /// Brings `snapshot` up to date with the terminal, under the lock, its
    /// animated images at their frames of `now`, and returns how many rows
    /// it copied, as [`Terminal::snapshot`] does, and when the images that
    /// it shows have another frame; or `None`, leaving it as it was, while
    /// a synchronized update holds the screen. Either way, the next change
    /// calls `wake` again.
    ///
    /// The I/O thread waits for the copy only, never for the drawing that
    /// follows it, and a renderer that falls behind copies the latest
    /// state.
    pub fn snapshot(&self, snapshot: &mut Snapshot, now: Instant) -> Option<Copied> {
        let mut terminal = self.lock();
        self.clear_wake();
        if terminal.synchronized_output() {
            return None;
        }
        // The frames of `now` first, of the images that the last snapshot
        // showed; then when the next is due, of those that this one shows.
        terminal.play_images(now);
        let rows = terminal.snapshot(snapshot);
        let images_due = terminal.play_images(now);
        Some(Copied { rows, images_due })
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
    /// now, as a line feed ends it: the lines that end from now, none that
    /// ended before. None matches no more. The matches of the triggers
    /// before that wait go.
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

    /// How many batches of completed lines went unmatched, as the
    /// triggers' thread matched slower than the output came.
    pub fn unmatched_batches(&self) -> u64 {
        self.shared.unmatched.load(Ordering::Relaxed)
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

    /// Whether what the program prints at `now` answers its owner: input
    /// reached it within [`ECHO`], or a new size, rather than output of
    /// its own.
    pub fn answers(&self, now: Instant) -> bool {
        self.shared
            .instant(self.shared.asked.load(Ordering::SeqCst))
            .is_some_and(|asked| now.saturating_duration_since(asked) < ECHO)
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
        self.pty().and_then(Pty::foreground_program)
    }

    /// Whether the program in the terminal's foreground is a shell that
    /// runs a script, as [`Pty::foreground_runs_script`] tells.
    pub fn foreground_runs_script(&self) -> bool {
        self.pty().is_some_and(Pty::foreground_runs_script)
    }

    /// Whether the terminal hides what is typed, as a password's prompt
    /// does, as [`Pty::hides_input`] tells.
    pub fn hides_input(&self) -> bool {
        self.pty().is_some_and(Pty::hides_input)
    }

    /// How many bytes of output the program has written, which the I/O
    /// thread has read, since the session started.
    pub fn output_bytes(&self) -> u64 {
        self.shared.bytes.load(Ordering::Relaxed)
    }

    /// The names of the processes of the terminal, the program's and its
    /// jobs', as [`Pty::programs`] gives them.
    pub fn programs(&self) -> Vec<String> {
        self.pty().map_or_default(Pty::programs)
    }

    /// The process group in the terminal's foreground, as
    /// [`Pty::foreground_process_group`] gives it.
    pub fn foreground_group(&self) -> Option<u32> {
        self.pty().and_then(Pty::foreground_process_group)
    }

    /// The number of the terminal's device, as
    /// [`Pty::terminal_device`] gives it.
    pub fn terminal_device(&self) -> Option<u64> {
        self.pty().and_then(Pty::terminal_device)
    }

    /// The names that the programs in the terminal's foreground go by, as
    /// [`Pty::foreground_names`] gives them.
    pub fn foreground_names(&self) -> Vec<String> {
        self.pty().map_or_default(Pty::foreground_names)
    }

    /// The executable of the program in the terminal's foreground, as
    /// [`Pty::foreground_executable`] gives it.
    pub fn foreground_executable(&self) -> Option<std::path::PathBuf> {
        self.pty().and_then(Pty::foreground_executable)
    }

    /// The arguments of the program in the terminal's foreground, its name
    /// first, as [`Pty::foreground_arguments`] gives them.
    pub fn foreground_arguments(&self) -> Vec<String> {
        self.pty().map_or_default(Pty::foreground_arguments)
    }

    /// The names that each process of the terminal's foreground's group
    /// goes by, as [`Pty::foreground_process_names`] gives them.
    pub fn foreground_process_names(&self) -> Vec<Vec<String>> {
        self.pty().map_or_default(Pty::foreground_process_names)
    }

    /// The working directory of the program in the terminal's foreground,
    /// as [`Pty::foreground_directory`] gives it.
    pub fn foreground_directory(&self) -> Option<std::path::PathBuf> {
        self.pty().and_then(Pty::foreground_directory)
    }

    /// The working directory of the terminal's session, its shell's, as
    /// [`Pty::session_directory`] gives it.
    pub fn session_directory(&self) -> Option<std::path::PathBuf> {
        self.pty().and_then(Pty::session_directory)
    }

    /// Whether the program runs in a PTY of the session's own, as
    /// [`Session::spawn`] starts it, rather than elsewhere, of a
    /// [`Source`], whose process's reads tell none.
    pub fn has_pty(&self) -> bool {
        self.pty().is_some()
    }

    /// The PTY of the program, unless it runs elsewhere.
    fn pty(&self) -> Option<&Pty> {
        match &self.process {
            Process::Pty(pty) => Some(pty),
            Process::Source(_) => None,
        }
    }

    /// How the program ended, if it has: of a [`Source`], the status that
    /// it gave at its end, if any.
    pub fn exit(&mut self) -> io::Result<Option<Exit>> {
        match &mut self.process {
            Process::Pty(pty) => pty.try_wait(),
            Process::Source(sink) => Ok(*lock(&sink.exit)),
        }
    }

    /// Sends `bytes` to the program, as they are, leaving the view where it
    /// is.
    pub fn write(&self, bytes: impl Into<Vec<u8>>) {
        self.shared.queue.push(bytes.into());
    }

    /// What writes to the program from another thread, which keeps nothing
    /// of the session.
    pub fn input(&self) -> Input {
        Input(Arc::downgrade(&self.shared))
    }

    /// The token of its program, a shell that loads the shells'
    /// integration, as [`Pty::shell_token`] gives it.
    pub fn shell_token(&self) -> Option<&str> {
        self.pty().and_then(Pty::shell_token)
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
            if !encode_key(&terminal, event, options, &mut bytes) {
                return;
            }
            typed(&mut terminal, &bytes);
        }
        self.write(bytes);
    }

    /// Whether [`Session::key`] would send something of `event`, as the
    /// terminal's modes and keyboard flags have it now, sending nothing: a
    /// modifier alone sends nothing but to a program that asked for every
    /// key, nor a key with Command held of no keyboard flags.
    pub fn sends_key(&self, event: &KeyEvent<'_>, options: KeyOptions) -> bool {
        let mut bytes = Vec::new();
        encode_key(&self.lock(), event, options, &mut bytes) && !bytes.is_empty()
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
        if !replies.is_empty() && self.shared.answers {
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
        self.tell_size(size)
    }

    /// Tells the program that its terminal's size changed, through SIGWINCH,
    /// without changing the PTY's: for an embedder whose grid came back to
    /// the size that the program was told last, which the program must
    /// draw again, as the grid's prompt or screen changed meanwhile.
    pub fn signal_resize(&self) -> io::Result<()> {
        self.shared.asked_now();
        match &self.process {
            Process::Pty(pty) => pty.signal_resize(),
            Process::Source(sink) => {
                (sink.resized)(*lock(&sink.told));
                Ok(())
            }
        }
    }

    /// Tells the program `size` through the PTY, without resizing the grid,
    /// which the embedder resized first: one that resizes the grid at each
    /// step of a live resize tells the program at its own pace, so that it
    /// redraws a few times a second rather than at each step.
    pub fn resize_pty(&self, size: Size) -> io::Result<()> {
        self.shared.asked_now();
        self.tell_size(size)
    }

    /// Tells the program `size`: through the PTY, or to the source.
    fn tell_size(&self, size: Size) -> io::Result<()> {
        match &self.process {
            Process::Pty(pty) => pty.resize(size),
            Process::Source(sink) => {
                *lock(&sink.told) = size;
                (sink.resized)(size);
                Ok(())
            }
        }
    }

    /// How many slices of output the I/O thread has parsed, as an embedder
    /// that waits for the program's answer to its new size counts them.
    pub fn slices(&self) -> u64 {
        self.shared.slices.load(Ordering::Acquire)
    }

    /// Whether tmux's control mode is under way in the terminal, as
    /// `tmux -CC` started it: the program's output is tmux's, which the
    /// terminal shows none of, and the program takes none of the keys,
    /// the pastes nor the terminal's replies, but tmux's commands of
    /// [`Session::send_tmux`].
    pub fn in_control_mode(&self) -> bool {
        self.shared.control.is_open()
    }

    /// Sends `command` to tmux, in the control mode under way: the tag
    /// that its reply comes with, as [`ControlEvent::Told`] tells it; none
    /// outside a control mode.
    pub fn send_tmux(&self, command: &lokyr_tmux::Command) -> Option<u64> {
        self.shared.control.send(command, &self.shared.queue)
    }

    /// Ends the control mode under way of Lokyr's side, of no word to tmux,
    /// whose client runs on: the program's output is the terminal's again,
    /// from the line that came of no end, and it takes the keys again, as
    /// after a client that was killed. The I/O thread ends it, at once,
    /// whether output comes or not. Whether a control mode was under way.
    pub fn end_control_mode(&self) -> bool {
        let asked = self.shared.control.ask_end();
        if asked {
            self.waker.wake();
        }
        asked
    }

    /// What tmux's control mode told since the last call, in order, which
    /// tells the main thread as an event of the terminal does: its start,
    /// tmux's replies and notifications, and its end.
    pub fn take_control_events(&self) -> Vec<ControlEvent> {
        self.shared.control.take_events()
    }

    /// How many of the panes' outputs that tmux told were dropped, as the
    /// output held for the panes not routed yet was [`MOST_HELD_OUTPUT`].
    pub fn dropped_control_output(&self) -> u64 {
        self.shared.control.dropped()
    }

    /// Routes what tmux tells of `pane`'s output, in the control mode under
    /// way, to `source`, of that pane's own terminal, from what was held
    /// for it, on the I/O thread; outside a control mode, `source` drops,
    /// which ends its terminal's output, as the control mode's end drops
    /// every source.
    pub fn route_tmux_pane(&self, pane: lokyr_tmux::PaneId, source: Source) {
        self.shared.control.route(pane, source, &self.shared.queue);
    }

    /// Captures tmux's `pane`, which tmux kept before the control mode
    /// attached, of `columns`, in the control mode under way: its
    /// history, within the rows that the terminal's scrollback holds at
    /// that width, its screens, its cursor and its modes, drawn in its own
    /// terminal before what it prints after, as [`ControlEvent::Told`]
    /// tells none of their replies. Whether its commands went.
    pub fn capture_tmux_pane(&self, pane: lokyr_tmux::PaneId, columns: u16) -> bool {
        let limit = self.lock().scrollback_limit();
        self.shared
            .control
            .capture(pane, history_rows(limit, columns), &self.shared.queue)
    }

    /// Has `pane`, which tmux paused as its client fell behind, go on, in
    /// the control mode under way, and draws it again as tmux has it: its
    /// screens alone where its terminal shows what it printed before, as
    /// what tmux dropped meanwhile is lost; of `columns`, the rows of its
    /// history that [`Session::capture_tmux_pane`] takes otherwise, as of a
    /// pane paused before its capture came. Whether its commands went.
    pub fn continue_tmux_pane(&self, pane: lokyr_tmux::PaneId, columns: u16) -> bool {
        let limit = self.lock().scrollback_limit();
        self.shared
            .control
            .continue_pane(pane, history_rows(limit, columns), &self.shared.queue)
    }

    /// Has the end of the control mode under way, of tmux's `%exit` or of
    /// [`Session::end_control_mode`], show `line` in the terminal, on a row
    /// of its own, dimmed, before what the program writes next: of the
    /// reason that `%exit` tells after it; none of none. A control mode
    /// that starts shows none until it is given one.
    pub fn set_control_end_line(&self, line: Option<String>) {
        self.shared.control.set_end_line(line);
    }

    /// Routes `pane`'s output nowhere from now, as its terminal goes: its
    /// source drops.
    pub fn unroute_tmux_pane(&self, pane: lokyr_tmux::PaneId) {
        self.shared.control.unroute(pane);
    }

    /// What writes the input of `pane`'s own terminal to tmux, in the
    /// control mode under way; none outside one.
    pub fn tmux_input(&self, pane: lokyr_tmux::PaneId) -> Option<TmuxInput> {
        Some(TmuxInput {
            shared: Arc::downgrade(&self.shared),
            started: self.shared.control.under_way()?,
            pane,
            pending: Vec::new(),
        })
    }
}

/// The rows of a scrollback of `limit` bytes at `columns`, of the pages
/// that it holds whole.
fn history_rows(limit: usize, columns: u16) -> u32 {
    let page = lokyr_vt_core::page::Capacity::standard(columns.max(1));
    let rows = limit / page.bytes().max(1) * usize::from(page.rows);
    u32::try_from(rows).unwrap_or(u32::MAX)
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

/// Encodes what `event` sends into `bytes`, as `terminal`'s modes and
/// keyboard flags have it, with the keyboard's `options`; false of a key
/// with Command held, of no keyboard flags, which reaches no program.
fn encode_key(
    terminal: &Terminal,
    event: &KeyEvent<'_>,
    options: KeyOptions,
    bytes: &mut Vec<u8>,
) -> bool {
    let flags = terminal.keyboard_flags();
    if event.mods.super_key && flags == lokyr_vt_core::terminal::KeyboardFlags::NONE {
        return false;
    }
    input::encode_key(event, &terminal.input_modes(), flags, options, bytes);
    true
}

/// Brings the view of `terminal` back to the screen for `bytes`, input
/// that the user sent, if it sends anything, and has it note them: a
/// modifier alone sends nothing, and leaves the view.
fn typed(terminal: &mut Terminal, bytes: &[u8]) {
    if !bytes.is_empty() {
        terminal.scroll_viewport(Scroll::Bottom);
        terminal.note_input(bytes);
    }
}

/// What writes to a session's program from any thread, as
/// [`Session::input`] gives it.
#[derive(Clone, Debug)]
pub struct Input(Weak<Shared>);

impl Input {
    /// Sends `bytes` to the program as [`Session::write`] does: nothing once
    /// the session has gone.
    pub fn write(&self, bytes: impl Into<Vec<u8>>) {
        if let Some(shared) = self.0.upgrade() {
            shared.queue.push(bytes.into());
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // The writer stops; the program's hang-up, as the PTY drops, ends
        // the output, and with it the I/O thread; a source's output ends
        // here, whatever its source gives after.
        self.shared.queue.close();
        self.shared.drops.close(&self.shared.queue);
        self.shared.drags.close();
        if let Process::Source(_) = self.process {
            self.shared.closed.store(true, Ordering::Release);
            self.waker.wake();
        }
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
        terminal.set_reading_archive(true);
        parser.advance(&mut *terminal, bytes);
        terminal.set_reading_archive(false);
        terminal.set_block_spacing(spacing);
        terminal.take_events();
        terminal.take_replies();
    };
    for part in rows.chunks(SLICE) {
        read(parser, part);
    }
    // An annotation's start in a slice waits for its end in a later one.
    shared.terminal.lock_in_turn().end_reading_archive();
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
    let mut terminal = shared.terminal.lock_in_turn();
    terminal.forget_told();
    // The archive told which of its commands were this machine's.
    terminal.take_new_commands();
    drop(terminal);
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
    shared: &Arc<Shared>,
    mut output: ReadAhead,
    foreground: Option<Foreground>,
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
    let mut reading = Reading {
        shared,
        parser,
        // The triggers match the lines that the program writes, none that
        // the pane showed again.
        matching: Matching::new(shared),
        foreground,
        origin: output.origin(),
        files: ImageFiles::default(),
        sync_timeout,
        update: 0,
        deadline: None,
    };
    loop {
        // The session has gone, of a source's output that ends of nothing
        // else.
        if shared.closed.load(Ordering::Acquire) {
            break;
        }
        // The control mode's end that the owner asked for, of the line
        // that came of no end, which is the terminal's, after the string
        // terminator that tmux would have written.
        if shared.control.take_end_asked()
            && let Some(partial) = shared.control.end(&shared.queue)
        {
            reading.end_control_mode();
            reading.parse_all(&partial);
        }
        // A wait past the deadline still takes what is there, so that output
        // that never stops never times a wait out: the deadline is looked
        // at before each slice, rather than left to the wait.
        if reading
            .deadline
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            reading.deadline = None;
            let mut terminal = shared.terminal.lock_in_turn();
            let late =
                terminal.synchronized_output() && terminal.synchronized_updates() == reading.update;
            if late {
                terminal.end_synchronized_output();
                drop(terminal);
                shared.changed(false);
            }
        }
        let slice = match output.next(reading.deadline) {
            Next::Output(slice) => slice,
            Next::TimedOut => continue,
            Next::End => break,
        };
        if let Some(size) = slice.size() {
            reading.resize(size);
        }
        shared
            .bytes
            .fetch_add(slice.len() as u64, Ordering::Relaxed);
        reading.parse_all(&slice);
        // Its buffer goes back to the reader.
        if reading.parser.in_ground() {
            drop(slice);
        } else {
            slice.goes_on();
        }
    }
    // The control mode under way ends with the output, of the line that
    // came of no end, which no one reads.
    shared.control.end(&shared.queue);
}

/// What the I/O thread keeps between its slices: the parser, the triggers'
/// matching, the terminal's foreground, none of a source, whether the slice
/// may come from another machine, the reads of the images' files, and the
/// synchronized update under way, by its number, and its deadline.
struct Reading<'a> {
    shared: &'a Arc<Shared>,
    parser: Parser,
    matching: Matching,
    foreground: Option<Foreground>,
    origin: Origin,
    files: ImageFiles,
    sync_timeout: Duration,
    update: u64,
    deadline: Option<Instant>,
}

impl Reading<'_> {
    /// Resizes the terminal to `size`'s columns and rows, as its source
    /// told, between its bytes.
    fn resize(&mut self, size: Size) {
        self.shared
            .terminal
            .lock_in_turn()
            .resize(size.cols, size.rows);
        self.shared.changed(false);
    }

    /// Takes `bytes` of output: the terminal's, parsed, and those of tmux's
    /// control mode, from its start to its end, its client's.
    fn parse_all(&mut self, bytes: &[u8]) {
        let mut rest = bytes;
        while !rest.is_empty() {
            let fed = (self.shared.control.is_open())
                .then(|| self.shared.control.feed(rest, &self.shared.queue));
            let taken = match fed {
                Some((taken @ 1.., told)) => {
                    if told {
                        self.shared.told();
                    }
                    // tmux's `%exit` ended it.
                    if !self.shared.control.is_open() {
                        self.end_control_mode();
                    }
                    taken
                }
                // Each parse takes a byte at least.
                _ => self.parse(rest),
            };
            rest = &rest[taken..];
        }
    }

    /// Shows, as tmux's control mode ended, the line that its owner gave
    /// for its end, on a row of its own: after the string terminator that
    /// ends the control mode's string, which tmux's own after it ends no
    /// more, and before what the program writes next.
    fn end_control_mode(&mut self) {
        let mut bytes = b"\x1b\\".to_vec();
        if let Some(line) = self.shared.control.take_end_line() {
            if self.shared.terminal.lock_in_turn().cursor().x > 0 {
                bytes.extend_from_slice(b"\r\n");
            }
            bytes.extend_from_slice(format!("\x1b[0;2m[{line}]\x1b[0m\r\n").as_bytes());
        }
        self.parse(&bytes);
    }

    /// Reads `file`, an image's that the program named, with the terminal
    /// let go, so that a frame waits for no disk, and gives it to the
    /// terminal, whose output after it waits.
    fn give_image(&mut self, file: ImageFile) {
        let data = if self.origin.may_be_elsewhere() {
            None
        } else {
            self.files.read(file)
        };
        let shared = self.shared;
        let mut terminal = shared.terminal.lock_in_turn();
        terminal.give_image_file(data);
        if terminal.output_scrolls_view() {
            terminal.scroll_viewport(Scroll::Bottom);
        }
        let replies = terminal.take_replies();
        shared.slices.fetch_add(1, Ordering::AcqRel);
        drop(terminal);
        if shared.answers {
            shared.queue.push_replies(replies);
        }
        shared.changed(false);
    }

    /// Parses `bytes` into the terminal, under its lock, up to tmux's
    /// control mode's start, if they hold it, which starts the control
    /// mode, up to an image that the program names by a file, which it
    /// reads, or up to commands on an animation's frames of much work, so
    /// that the lock is handed over meanwhile: how many it took.
    fn parse(&mut self, bytes: &[u8]) -> usize {
        let shared = self.shared;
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
        let mut terminal = shared.terminal.lock_in_turn();
        let bells = terminal.bells();
        self.matching.before(&mut terminal);
        // The control mode's start may end the read, as tmux writes it
        // alone: it starts there all the same.
        let stopped = self
            .parser
            .advance_until(&mut *terminal, bytes, Some((CONTROL_MODE, b'p')));
        let (control, taken) = match stopped {
            Some(Stop::Dcs(taken)) => (true, taken),
            Some(Stop::Held(taken)) => (false, taken),
            None => (false, bytes.len()),
        };
        let image = terminal.take_image_file();
        // The prompts that came are the terminal's own shell's while it is
        // in the foreground, as it draws them, and another machine's
        // otherwise, as of `ssh`, whose remote shell marks its commands:
        // a look at once, some microseconds, under the lock, so that no
        // read finds them of this machine's meanwhile. The output is read
        // behind the program, which may have ended as its marks are read:
        // a shell that tells its token tells whose they are itself. A
        // source's program, of no foreground here, runs elsewhere.
        if let Some(first) = terminal.take_new_commands()
            && !terminal.tells_shell_token()
            && !self
                .foreground
                .as_mut()
                .is_some_and(Foreground::is_own_shell)
        {
            terminal.set_foreign_since(first);
        }
        let matched = self.matching.after(&mut terminal);
        let told = started || matched || terminal.has_events() || terminal.bells() != bells;
        if terminal.output_scrolls_view() {
            terminal.scroll_viewport(Scroll::Bottom);
        }
        let replies = terminal.take_replies();
        let requests = terminal.take_drop_requests();
        let drags = terminal.take_drag_requests();
        let source = (!drags.is_empty())
            .then(|| terminal.drag_source().cloned())
            .flatten()
            .unwrap_or_default();
        let target = terminal
            .drop_target()
            .map(|target| (target.before, target.client));
        let synchronized = terminal
            .synchronized_output()
            .then(|| terminal.synchronized_updates());
        shared.slices.fetch_add(1, Ordering::AcqRel);
        drop(terminal);
        // The replies of the output before the control mode's start go
        // before it holds the queue; tmux's output starts after them.
        if shared.answers {
            shared.queue.push_replies(replies);
        }
        shared.drops.asked(requests, target, &shared.queue);
        let here = || !self.origin.may_be_elsewhere();
        let told = shared.drags.asked(drags, &source, here, shared) || told;
        if control {
            shared.control.start(&shared.queue);
        }
        // Each update that starts has its own deadline, which output does
        // not put off.
        if let Some(started) = synchronized.filter(|&started| started != self.update) {
            self.update = started;
            self.deadline = Some(Instant::now() + self.sync_timeout);
        }
        shared.changed(told || control);
        if let Some(file) = image {
            self.give_image(file);
        }
        taken
    }
}

/// The parameter of the DCS that starts tmux's control mode, `DCS 1000 p`.
const CONTROL_MODE: u16 = 1000;

/// The most lines that the I/O thread remembers having matched, of their
/// rows and texts, so that a line that a program ends again as it was, as
/// a status that it draws again, is not matched again.
const MOST_RECENT_LINES: usize = 256;

/// A line that matched: its rows' epoch and screen, its first row's
/// number, and its text, as [`lokyr_search::TriggerMatch::line`] has it.
type SeenLine = (u64, bool, i64, String);

/// The lines of a slice that the matcher matches of their texts: the
/// triggers in force as the slice ended, of their generation, and the
/// lines' ends and texts, as the terminal noted them.
struct Batch {
    triggers: Arc<Triggers>,
    generation: u64,
    ends: Vec<LineEnd>,
    text: Vec<u8>,
}

/// What the I/O thread matches the triggers of: the triggers that it holds,
/// of the generation of the session's, and the matcher's thread, once a
/// slice brought it a line's text.
///
/// A line completes as a line feed leaves its last row, which the terminal
/// notes while there are triggers: after each slice, under the lock, the
/// lines that streamed at the screen's bottom, of printable ASCII, go of
/// their texts to the matcher's thread, so that the I/O thread reads no
/// cell of them, and the others are matched there of their cells, as the
/// slice leaves their rows, wherever a scroll region or a clear moved them.
/// A line that a program ends again of the same text at the same row, as a
/// status drawn again, is not matched again; of other text, it is.
struct Matching {
    shared: Arc<Shared>,
    triggers: Option<Arc<Triggers>>,
    generation: u64,
    matcher: Option<mpsc::SyncSender<Batch>>,
}

impl Matching {
    /// What the I/O thread matches of `shared`'s triggers, of the lines
    /// that end from now.
    fn new(shared: &Arc<Shared>) -> Self {
        let generation = shared.triggers_changed.load(Ordering::Acquire);
        let triggers = lock(&shared.triggers).clone();
        shared
            .terminal
            .lock_in_turn()
            .set_noting_line_ends(triggers.is_some());
        Self {
            shared: Arc::clone(shared),
            triggers,
            generation,
            matcher: None,
        }
    }

    /// Takes the session's triggers again where they changed, of
    /// `terminal`, locked, before a slice's parse: the terminal notes the
    /// lines' ends while there are triggers, from the lines that end in the
    /// slice, those noted before forgotten.
    fn before(&mut self, terminal: &mut Terminal) {
        let generation = self.shared.triggers_changed.load(Ordering::Acquire);
        if generation == self.generation {
            return;
        }
        self.generation = generation;
        self.triggers = lock(&self.shared.triggers).clone();
        lock(&self.shared.recent).clear();
        terminal.set_noting_line_ends(false);
        terminal.set_noting_line_ends(self.triggers.is_some());
    }

    /// Matches the lines of `terminal`, locked, that ended since its last
    /// look and that it reads of their cells, and hands the others to the
    /// matcher, of their texts; whether it found a match.
    fn after(&mut self, terminal: &mut Terminal) -> bool {
        let Some(triggers) = self.triggers.clone() else {
            return false;
        };
        let taken = terminal.take_line_ends();
        if taken.ends.is_empty() {
            return false;
        }
        let mut found = Vec::new();
        let mut texts = Vec::new();
        let (room, mut shares) = {
            let matched = lock(&self.shared.matched);
            (
                MOST_TRIGGER_MATCHES.saturating_sub(matched.len()),
                Shares::of(&triggers, &matched),
            )
        };
        // The rows matched under the terminal's lock, each line once a
        // take, within a time's budget, as the I/O thread holds the lock
        // that the frames wait for.
        let mut budget = RowsBudget::from(Instant::now());
        let mut seen = std::collections::HashSet::new();
        for end in taken.ends {
            let LineEnd::Row { alternate, index } = end else {
                texts.push(end);
                continue;
            };
            let left = room.saturating_sub(found.len());
            if left == 0 || !budget.takes_one() {
                continue;
            }
            let screen = Screen::of(terminal, alternate);
            // A line that starts past the rows that its matched cells
            // take, as one of megabytes wrapped over the scrollback, is
            // left alone.
            let Some(first) = lokyr_search::trigger_line_start(screen.rows, index) else {
                continue;
            };
            if !seen.insert((alternate, first)) {
                continue;
            }
            let matches = lokyr_search::match_lines(screen.rows, first..first + 1, &triggers, left);
            let place = |(row, col): (usize, u16)| (col, screen.number(row));
            found.extend(
                matches
                    .into_iter()
                    .filter(|matched| shares.keep(matched.trigger))
                    .map(|matched| TriggerMatch {
                        trigger: matched.trigger,
                        epoch: screen.rows.epoch(),
                        alternate,
                        start: place(matched.start),
                        end: place(matched.end),
                        groups: matched.groups,
                        line: matched.line,
                        text: matched.text,
                    }),
            );
        }
        if !texts.is_empty() {
            self.hand_on(Batch {
                triggers,
                generation: self.generation,
                ends: texts,
                text: taken.text,
            });
        }
        deliver(&self.shared, self.generation, found)
    }

    /// Hands `batch` to the matcher's thread, which it starts the first
    /// time, and again if it ended; a thread that does not start leaves
    /// the batch unmatched, as the log tells.
    fn hand_on(&mut self, batch: Batch) {
        let batch = match &self.matcher {
            Some(matcher) => match matcher.try_send(batch) {
                Ok(()) => return,
                // A flood that the matcher does not keep up with: the
                // batch goes unmatched, as the queue's memory stays bounded.
                Err(mpsc::TrySendError::Full(_)) => {
                    self.shared.unmatched.fetch_add(1, Ordering::Relaxed);
                    return;
                }
                Err(mpsc::TrySendError::Disconnected(batch)) => batch,
            },
            None => batch,
        };
        let (sender, receiver) = mpsc::sync_channel(MATCHER_QUEUE);
        let shared = Arc::clone(&self.shared);
        let started = thread::Builder::new()
            .name("session-triggers".into())
            .spawn(move || match_texts(&shared, &receiver));
        match started {
            Ok(_) => {
                let _ = sender.try_send(batch);
                self.matcher = Some(sender);
            }
            Err(error) => eprintln!("lokyr: the triggers' thread does not start: {error}"),
        }
    }
}

/// How many of a take's lines the I/O thread matches of their cells: the
/// first [`LEAST_ROWS_MATCHED`], and the others within [`ROWS_MATCHING`].
struct RowsBudget {
    start: Instant,
    rows: usize,
}

impl RowsBudget {
    /// The budget of a take whose lines are matched from `start`.
    fn from(start: Instant) -> Self {
        Self { start, rows: 0 }
    }

    /// Whether one more line is matched.
    fn takes_one(&mut self) -> bool {
        self.rows += 1;
        self.rows <= LEAST_ROWS_MATCHED || self.start.elapsed() <= ROWS_MATCHING
    }
}

/// The matcher's thread: matches the lines of each of `batches` of their
/// texts, of the triggers of their batch, as long as they are the
/// session's, and hands the matches to the main thread; it ends as the I/O
/// thread does, which holds the batches' sender.
fn match_texts(shared: &Shared, batches: &mpsc::Receiver<Batch>) {
    while let Ok(batch) = batches.recv() {
        #[cfg(test)]
        while shared.matcher_held.load(Ordering::Acquire) {
            thread::sleep(Duration::from_millis(5));
        }
        if shared.triggers_changed.load(Ordering::Acquire) != batch.generation {
            continue;
        }
        let (room, mut shares) = {
            let matched = lock(&shared.matched);
            (
                MOST_TRIGGER_MATCHES.saturating_sub(matched.len()),
                Shares::of(&batch.triggers, &matched),
            )
        };
        let mut found = Vec::new();
        for end in &batch.ends {
            let &LineEnd::Text {
                ref text,
                alternate,
                epoch,
                first,
                cols,
            } = end
            else {
                continue;
            };
            let left = room.saturating_sub(found.len());
            if left == 0 {
                break;
            }
            let matches =
                lokyr_search::match_text(&batch.text[text.clone()], cols, &batch.triggers, left);
            // A line's rows fewer than an `i64` holds.
            let place = |(row, col): (usize, u16)| (col, first.saturating_add(row as i64));
            found.extend(
                matches
                    .into_iter()
                    .filter(|matched| shares.keep(matched.trigger))
                    .map(|matched| TriggerMatch {
                        trigger: matched.trigger,
                        epoch,
                        alternate,
                        start: place(matched.start),
                        end: place(matched.end),
                        groups: matched.groups,
                        line: matched.line,
                        text: matched.text,
                    }),
            );
        }
        if deliver(shared, batch.generation, found) {
            shared.changed(true);
        }
    }
}

/// The matches that each trigger has room for, of the room of
/// [`MOST_TRIGGER_MATCHES`] shared out among them, so that one trigger's
/// flood, as a highlight of every line of a log, leaves room for another's
/// match, as a notification's of its errors.
struct Shares {
    /// The matches of each trigger, by its index, that wait already or
    /// were kept.
    counts: Vec<usize>,
    /// The most of each trigger.
    share: usize,
}

impl Shares {
    /// The least share of a trigger, of many.
    const LEAST: usize = 16;

    /// The shares of `triggers`, of the matches that wait, `waiting`.
    fn of(triggers: &Triggers, waiting: &[TriggerMatch]) -> Self {
        let mut counts = vec![0; triggers.len()];
        for matched in waiting {
            if let Some(count) = counts.get_mut(matched.trigger) {
                *count += 1;
            }
        }
        Self {
            counts,
            share: (MOST_TRIGGER_MATCHES / triggers.len().max(1)).max(Self::LEAST),
        }
    }

    /// Whether a match of the trigger `trigger` has room, which it then
    /// takes.
    fn keep(&mut self, trigger: usize) -> bool {
        match self.counts.get_mut(trigger) {
            Some(count) if *count < self.share => {
                *count += 1;
                true
            }
            _ => false,
        }
    }
}

/// Hands `found`, matches of the triggers of `generation`, to the main
/// thread, but those of a line that matched last of the same text at the
/// same row, and all of them if the session's triggers changed since;
/// whether it handed one.
fn deliver(shared: &Shared, generation: u64, found: Vec<TriggerMatch>) -> bool {
    if found.is_empty() {
        return false;
    }
    let mut kept = Vec::with_capacity(found.len());
    {
        let mut recent = lock(&shared.recent);
        // The matches of a line come together: its first tells whether the
        // line matched last.
        let mut line: Option<(SeenLine, bool)> = None;
        for matched in found {
            let seen = (
                matched.epoch,
                matched.alternate,
                matched.start.1,
                matched.line.clone(),
            );
            let new = match &line {
                Some((last, new)) if *last == seen => *new,
                _ => {
                    let new = !recent.contains(&seen);
                    if new {
                        if recent.len() >= MOST_RECENT_LINES {
                            recent.pop_front();
                        }
                        recent.push_back(seen.clone());
                    }
                    line = Some((seen, new));
                    new
                }
            };
            if new {
                kept.push(matched);
            }
        }
    }
    if kept.is_empty() {
        return false;
    }
    // Of the triggers in force alone: those that the owner set while these
    // matched drop them, as their indexes are no longer theirs.
    let mut matched = lock(&shared.matched);
    if shared.triggers_changed.load(Ordering::Acquire) != generation {
        return false;
    }
    matched.extend(kept);
    true
}

/// A screen of a terminal, the alternate one or the primary one, active or
/// not: its rows, which their numbers are of.
struct Screen<'a> {
    rows: &'a lokyr_vt_core::page::PageList,
}

impl<'a> Screen<'a> {
    /// The alternate screen of `terminal`, or the primary one.
    fn of(terminal: &'a Terminal, alternate: bool) -> Self {
        Self {
            rows: terminal.rows_of(alternate),
        }
    }

    /// The number of its row at `index` of its list, as the terminal
    /// numbers the active screen's.
    fn number(&self, index: usize) -> i64 {
        // Fewer rows, and scrolls, than an `i64` holds.
        let first = self.rows.scrolled() as i64 - self.rows.scrollback_rows() as i64;
        first.saturating_add(index as i64)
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
fn write_input(shared: &Shared, mut writer: impl Write) {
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
        // What was written goes once no more waits, as a writer that
        // gathers its writes, as tmux's keys, sends them.
        if shared.queue.is_empty() && writer.flush().is_err() {
            shared.queue.close();
            return;
        }
    }
}

#[cfg(test)]
mod tests;
