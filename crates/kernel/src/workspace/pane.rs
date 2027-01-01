//! A pane: the program that runs in it, in a session, the screen that its
//! frames draw, and what its window does once the program ends.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use lokyr_pty::{Exit, Program, Size};
use lokyr_search::Triggers;
pub use lokyr_session::Restored;
use lokyr_session::{
    ControlEvent, Drag, DragAsk, Dropped, Options, Reader, Session, Source, TmuxInput, TriggerMatch,
};
use lokyr_vt_core::input::{KeyEvent, KeyOptions, MouseEvent};
use lokyr_vt_core::page::Style;
use lokyr_vt_core::page::{Rgb, Scrollback};
use lokyr_vt_core::parser::Parser;
use lokyr_vt_core::terminal::{
    self, ClipboardRequest, Colors, FoldMark, InputModes, Look, Origin, PromptShell, RowCells,
    Scroll, Selected, SelectedCells, SelectionShape, SelectionUnit, Snapshot, StickyWhileRunning,
    Terminal, WORD_SEPARATORS,
};
use lokyr_vt_core::unicode::{Normalization, Tables, Widths};

use lokyr_plugin_sdk::host::{AskShell, ShellCommand, TypedLine, ViewFold, Viewport};

use super::agent::{Agent, Told};
use super::gateway::{Gateway, Promise};
use super::{PaneId, WindowId};
use crate::config::CloseOnExit;
use crate::l10n::{Arg, Texts};

/// How long a pane waits for the status of a program whose output ended,
/// before it tells that the program ended, without its status.
const EXIT_WAIT: Duration = Duration::from_secs(1);

/// How often a pane tells its program a new size at most, as Ghostty
/// coalesces a resize's steps: the program, which redraws on each
/// SIGWINCH, learns of the steps up to 40 times a second, and of the last
/// one.
pub const RESIZE_PACE: Duration = Duration::from_millis(25);

/// How long a pane's screen waits, as its program learns of a new size, for
/// the program's output, its drawing at that size, before it shows the
/// terminal: shown at once, the screen would show the program's old
/// drawing at the new size, a shell's prompt cut or a full-screen program's
/// rows out of place, until its drawing came, a frame later, so that they
/// flickered through a resize. A program that draws nothing at a new size,
/// or takes longer to, as a shell whose prompt asks git for a large
/// repository's state, has its screen shown this late, the shell's prompt
/// as it was drawn last.
pub const ANSWER_WAIT: Duration = Duration::from_millis(50);

/// The shortest time between two looks at what a pane's session told, its
/// bells and its terminal's events: a frame's at 60 Hz.
pub const TOLD_PACE: Duration = Duration::from_micros(16_667);

/// How long a pane's program is taken to print after its last output of its
/// own, which no input asked for: a few seconds, so that a program that
/// prints now and then, as a build between its steps, keeps printing.
pub const PRINTING: Duration = Duration::from_secs(3);

/// The most names of this machine that a pane keeps, as the system gave
/// them since it started.
pub const MOST_HOSTS: usize = 16;

/// A pane's grid: its columns and rows, and the pixels of its cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    /// Its columns.
    pub columns: u16,
    /// Its rows.
    pub rows: u16,
    /// A cell's width, in pixels.
    pub cell_width: u16,
    /// A cell's height, in pixels.
    pub cell_height: u16,
}

impl Grid {
    /// The size that the PTY tells the program.
    fn size(self) -> Size {
        Size {
            cols: self.columns,
            rows: self.rows,
            width: self.columns.saturating_mul(self.cell_width),
            height: self.rows.saturating_mul(self.cell_height),
        }
    }
}

/// What the window does once its program has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exited {
    /// It closes.
    Close,
    /// It keeps its screen, with a line that tells how the program ended,
    /// until a key closes it.
    Keep,
}

/// The environment of the programs that panes start, past what the PTY
/// sets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Environment {
    /// The app's resources, as its bundle has them, if it runs from one.
    pub resources: Option<PathBuf>,
    /// The locale that `LANG` takes when the environment sets none.
    pub locale: String,
    /// The directory of the terminal's own terminfo entry, if the app has
    /// one, which `TERMINFO` names for a `TERM` of it.
    pub terminfo: Option<PathBuf>,
    /// The directory of the app's command, as its bundle has it, if it runs
    /// from one, which the programs' `PATH` takes at its end.
    pub binaries: Option<PathBuf>,
    /// The directory that the program starts in; the home directory
    /// without one.
    pub directory: Option<PathBuf>,
    /// The app's version, which the programs find in
    /// `TERM_PROGRAM_VERSION` and which XTVERSION reports: this crate's by
    /// default.
    pub version: String,
    /// The directory of the shells' integration, which the user's shell
    /// loads, if the config has it.
    pub shell_integration: Option<PathBuf>,
    /// The file that is there while the suggestions of a plugin show in
    /// place of the shells' own, which the shells' integration looks for.
    pub shell_suggestions: Option<PathBuf>,
    /// The socket that the shells tell what completes a word by, as
    /// [`Completions::set_shells`](crate::completions::Completions::set_shells)
    /// gives it.
    pub shell_completions: Option<PathBuf>,
    /// What the pane shows before its program's first output, as a pane
    /// that opens again shows what it showed as the app quit; none of a
    /// new pane.
    pub restored: Option<Restored>,
    /// Variables that the program takes over the terminal's own, by their
    /// names, as a plugin asked for its new pane; the shells' integration
    /// keeps its own.
    pub variables: Vec<(String, String)>,
}

impl Default for Environment {
    fn default() -> Self {
        Self {
            resources: None,
            locale: "en_US.UTF-8".to_owned(),
            terminfo: None,
            binaries: None,
            directory: None,
            version: env!("CARGO_PKG_VERSION").to_owned(),
            shell_integration: None,
            shell_suggestions: None,
            shell_completions: None,
            restored: None,
            variables: Vec::new(),
        }
    }
}

/// What a pane's terminal is made with, as the config has it.
#[derive(Clone, Debug)]
pub struct Settings {
    /// The `TERM` that its programs see: `xterm-256color` by default, which
    /// remote hosts know too.
    pub term: String,
    /// How it counts the cells of text.
    pub widths: Widths,
    /// The normal form that printed text takes.
    pub normalization: Normalization,
    /// The limits of its scrollback, the budget that the panes share
    /// among them.
    pub scrollback: Scrollback,
    /// The memory that its inline images take at most, none of 0.
    pub image_memory: usize,
    /// The triggers that each line of its program's output is matched
    /// against as it completes; none of none.
    pub triggers: Option<Arc<Triggers>>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            term: "xterm-256color".to_owned(),
            widths: Widths::default(),
            normalization: Normalization::default(),
            scrollback: Scrollback::default(),
            image_memory: lokyr_vt_core::terminal::IMAGE_MEMORY,
            triggers: None,
        }
    }
}

/// Whether `terminal` shows the screen of a trigger's match `matched`, of
/// the rows' epoch that numbered it.
fn matched_here(terminal: &Terminal, matched: &TriggerMatch) -> bool {
    terminal.is_alternate_screen() == matched.alternate && terminal.origin().epoch == matched.epoch
}

/// A paste, or a text of a command's, that went to a program: how many
/// slices of its output had been parsed by then, and when.
#[derive(Debug)]
struct Sent {
    slices: u64,
    at: Instant,
}

/// `mutex`'s value, whether or not a thread panicked with it.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The most highlights, and marks, of the triggers' matches that wait
/// behind the alternate screen, past which the oldest go.
const MOST_BEHIND: usize = 1024;

/// The triggers' matches of the primary screen that came to draw once the
/// program showed the alternate one, as `less` started right after a
/// build: the terminal takes them as the primary screen comes back, each
/// its id, the match, of its cells and its text alone, and its look.
#[derive(Debug, Default)]
struct Behind {
    highlights: VecDeque<(u64, TriggerMatch, Look)>,
    marks: VecDeque<(u64, TriggerMatch, Rgb)>,
}

impl Behind {
    /// Whether `matched` waits, as `terminal` shows the alternate screen
    /// and it is the primary's: `kept` then holds it, as `id` and of its
    /// look, `look`.
    fn holds<T>(
        terminal: &Terminal,
        kept: &mut VecDeque<(u64, TriggerMatch, T)>,
        (id, matched, look): (u64, &TriggerMatch, T),
    ) -> bool {
        if matched.alternate || !terminal.is_alternate_screen() {
            return false;
        }
        if kept.len() >= MOST_BEHIND {
            kept.pop_front();
        }
        let cells = TriggerMatch {
            groups: Vec::new(),
            line: String::new(),
            text: matched.text.clone(),
            ..*matched
        };
        kept.push_back((id, cells, look));
        true
    }

    /// Gives `terminal` the matches that wait, once it shows the primary
    /// screen again: those of its rows' epoch, as a resize behind the
    /// alternate screen renumbered the others' rows.
    fn come_back(&mut self, terminal: &mut Terminal) {
        if terminal.is_alternate_screen() {
            return;
        }
        for (id, matched, look) in self.highlights.drain(..) {
            highlight(terminal, id, &matched, look);
        }
        for (id, matched, color) in self.marks.drain(..) {
            mark(terminal, id, &matched, color);
        }
    }

    fn is_empty(&self) -> bool {
        self.highlights.is_empty() && self.marks.is_empty()
    }
}

/// Decorates the cells of a trigger's match `matched` with `look`, as the
/// decoration `id`, of the screen and the rows' epoch that it was found in
/// alone, as a resize renumbers the rows and the other screen has rows of
/// its own, while its cells read its text, as [`Terminal::decorate_text`]
/// holds it to; whether `terminal` took it.
fn highlight(terminal: &mut Terminal, id: u64, matched: &TriggerMatch, look: Look) -> bool {
    matched_here(terminal, matched)
        && terminal.decorate_text(id, matched.start, matched.end, look, &matched.text)
}

/// Lays a mark of `color` in the gutter at the first row of a trigger's
/// match `matched`, which the jumps between the prompts stop at, as the
/// mark `id`, as [`Terminal::mark_line`] does, of the screen and the rows'
/// epoch that it was found in alone; whether `terminal` took it.
fn mark(terminal: &mut Terminal, id: u64, matched: &TriggerMatch, color: Rgb) -> bool {
    matched_here(terminal, matched) && terminal.mark_line(id, matched.start.1, color)
}

/// The program of a pane, in its session, and the screen that its frames
/// draw.
pub struct Pane {
    id: PaneId,
    /// The session, unless the program could not start.
    session: Option<Session>,
    /// The names that the system gave this machine since the pane started,
    /// as it started and as its output told a folder: its shell tells the
    /// one of its own start in OSC 7, which the network may change since,
    /// as macOS does of a name that `scutil` does not set. A folder told of
    /// one of them is this machine's.
    hosts: Vec<String>,
    /// The screen, as the last frame copied it.
    snapshot: Snapshot,
    /// The grid that the session's terminal has.
    grid: Grid,
    /// The grid that the program was told last, through the PTY, and when,
    /// unless it was told only as it started.
    told: (Grid, Option<Instant>),
    /// The grid that a resize gave last and that the program cannot be told
    /// yet, within [`RESIZE_PACE`] of the last signal, of a live resize's
    /// steps, its end and the others alike, which the terminal takes with
    /// the program's signal; `None` once it took it.
    held: Option<Grid>,
    /// The slices of output that the session had parsed as the program last
    /// learnt of a new size, and when the screen stops waiting for more: the
    /// screen shows the terminal once a slice comes, or then, which is
    /// [`ANSWER_WAIT`] after the first of the sizes that the program has
    /// not answered; `None` once it does.
    answer: Option<(u64, Instant)>,
    /// When the animated images that the screen shows have another frame,
    /// as the last update told.
    images_due: Option<Instant>,
    /// Whether the terminal's grid changed since the program was told,
    /// though it may be back at the grid told: a resize there and back
    /// changes the screen, as it clears the prompt and cuts the alternate
    /// screen, which the program must draw again.
    changed: bool,
    /// When the program's output ended, while the pane waits for its status.
    ended: Option<Instant>,
    /// The program's status, once it ended and the pane read it.
    exit: Option<Exit>,
    /// Whether the pane keeps the screen of a program that ended, or that
    /// could not start.
    kept: bool,
    /// Whether the program is the login shell, which `login` starts on
    /// macOS, hiding its status, which the shell's wrapper tells through
    /// the terminal instead.
    through_login: bool,
    /// How many times the bell had rung when the workspace last looked.
    bells: u64,
    /// When the workspace last took what the session told.
    told_at: Option<Instant>,
    /// Whether the app changed the selection since the last frame copied
    /// the screen, which the contexts read from the terminal until then.
    selection_touched: AtomicBool,
    /// The triggers' matches that wait for the primary screen.
    behind: Behind,
    /// How many times something selected in it, as [`Pane::selections`]
    /// tells it.
    selections: AtomicU64,
    /// Whether the workspace told that the program's output ended.
    ended_told: bool,
    /// The title that its program set last, which its tab takes while it
    /// has the tab's keyboard.
    pub(super) title: String,
    /// The tab's color that its program set last, if it set one.
    pub(super) tab_color: Option<Rgb>,
    /// The progress that its program tells last, OSC 9;4's, if it tells
    /// one.
    pub(super) progress: Option<terminal::Progress>,
    /// Whether its program prints of its own, as the workspace last found
    /// it: output that no input asked for came within [`PRINTING`].
    printing: bool,
    /// Whether a program other than a shell runs in its foreground, and
    /// whether it shows the alternate screen, as the app last found them.
    pub(super) program: (bool, bool),
    /// The title in force as a program other than a shell came to the
    /// foreground, and whether the program set its own since, which goes
    /// as the program leaves.
    program_title: Option<(String, bool)>,
    /// Whether that program left the foreground since the workspace last
    /// took the pane's output, whose title it then gives back or keeps.
    program_left: bool,
    /// Whether a program other than a shell left the foreground since the
    /// workspace last took the pane's output: the progress that it told
    /// goes, whatever of it that output still holds, as a program stopped
    /// before it told its end, as a build's Ctrl-C, leaves its last.
    program_gone: bool,
    /// The title that the app gave its header, in place of its program's
    /// and of its places.
    own_title: Option<String>,
    /// The title that its header showed as the workspace last looked, of
    /// [`Pane::header_title`], and its label, of [`Pane::label`], whose
    /// change tells `pane-changed`.
    pub(super) header: Option<String>,
    pub(super) label: lokyr_plugin_sdk::host::PaneLabel,
    /// How many slices of output the session had parsed when the
    /// workspace last looked.
    slices: u64,
    /// The view that a frame showed as it was last told, whose change
    /// tells `viewport-changed`.
    told_viewport: Option<Viewport>,
    /// Whether its terminal's snapshots take the line typed at the prompt,
    /// as the app asked last.
    tells_line: bool,
    /// Whether its terminal keeps the lines of the commands that start, as
    /// the app asked last.
    tells_entered: bool,
    /// The line typed at the prompt as the last frame that changed it
    /// showed it, with the number of its cursor's row, and as
    /// `line-changed` told it.
    line_seen: Option<terminal::TypedLine>,
    line_row: Option<i64>,
    /// The last paste or text of a command's that went to the program, until
    /// a frame shows the output that came since.
    sent_unseen: Mutex<Option<Sent>>,
    line_told: Option<TypedLine>,
    /// Whether the shell that shows that line suggests lines of its own.
    line_suggested: bool,
    /// Whether it is the pane's own, which tells what completes a word.
    line_completed: bool,
    /// Whether it is the pane's own, in which Escape alone does nothing.
    line_idle_escape: bool,
    /// Whether its terminal pins the prompt rows of the block at the view's
    /// top, as the app asked last.
    sticky_prompts: bool,
    /// Whether they stay while the block's command runs, as the app asked
    /// last.
    sticky_while_running: StickyWhileRunning,
    /// Whether its terminal puts a blank row before each prompt that
    /// follows a command that ended, as the last ask said.
    block_spacing: bool,
    /// The command that started last, of its id, and when the workspace's
    /// look found its start, until its end.
    pub(super) command_started: Option<(u64, Instant)>,
    /// Whether its shell marked a command's start, as a shell of its
    /// integration does.
    pub(super) commands_told: bool,
    /// The AI agent that runs in its foreground, as the app finds it, and
    /// its state.
    pub(super) agent: Option<Agent>,
    /// The ssh session that runs in its foreground, as the app finds it.
    pub(super) ssh: Option<crate::ssh::Seen>,
    /// The status that its program told of its session, OSC 21337's.
    pub(super) session_status: Option<terminal::SessionStatus>,
    /// Whether it is left out of its window's broadcast of the typed input,
    /// taking its own alone.
    pub(super) broadcast_left: bool,
    /// Whether it is read-only: its program takes no input of the keys,
    /// the mouse, a paste, the broadcast, a plugin or a script, nor learns
    /// of the focus, while its output and the mouse's selection go on.
    pub(super) read_only: bool,
    /// The plugin that opened it, a popup, by its name.
    opener: Option<String>,
    /// Its gateway to tmux, while its program runs tmux's control mode.
    pub(super) gateway: Option<Gateway>,
    /// The window of tmux's tabs that its gateway showed, as its control
    /// mode ended, for the workspace to close.
    ended_tmux: Option<WindowId>,
    /// Whether its terminal's size is its source's, which tells it between
    /// the output, as the program's own sizes elsewhere: the pane's grid
    /// then places it, and resizes its terminal no more.
    sized_by_source: bool,
    /// The device of the terminal that its program runs in elsewhere, of a
    /// pane of tmux's on this Mac, whose settings tell whether it hides
    /// what is typed, as its source has no PTY of its own.
    source_terminal: Option<PathBuf>,
    /// What the last look at `source_terminal`'s settings found, kept until
    /// output comes, a key is typed or the device changes, as each look
    /// opens the device: [`UNLOOKED`], [`SHOWN`] or [`HIDDEN`].
    source_hides: AtomicU8,
    /// How many times the device of `source_terminal` was opened.
    #[cfg(test)]
    source_looks: std::sync::atomic::AtomicUsize,
}

/// The settings of a pane's terminal elsewhere not looked at since its
/// last output, key or device.
const UNLOOKED: u8 = 0;
/// The terminal elsewhere shows what is typed, as its last look found.
const SHOWN: u8 = 1;
/// The terminal elsewhere hides what is typed, as its last look found.
const HIDDEN: u8 = 2;

impl std::fmt::Debug for Pane {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pane")
            .field("id", &self.id)
            .field("running", &self.session.is_some())
            .field("grid", &self.grid)
            .field("told", &self.told)
            .field("ended", &self.ended)
            .field("kept", &self.kept)
            .finish_non_exhaustive()
    }
}

/// A view of the first row `origin`, of `rows` rows, `offset` rows above
/// the screen, over a scrollback of `scrollback` rows, of the alternate
/// screen or not, of the folds `folds`.
fn viewport(
    origin: Origin,
    rows: u16,
    (offset, scrollback): (usize, usize),
    alternate: bool,
    folds: Vec<FoldMark>,
) -> Viewport {
    // Fewer rows than an `i64` holds.
    let screen = origin.top.saturating_add(offset as i64);
    Viewport {
        top: origin.top,
        rows,
        screen,
        oldest: screen.saturating_sub(scrollback as i64),
        epoch: origin.epoch,
        alternate,
        folds: folds
            .into_iter()
            .map(|fold| ViewFold {
                command: fold.command,
                whole: fold.whole,
                first: fold.first,
                last: fold.last,
            })
            .collect(),
    }
}

/// The PTY's options for `program`, in `environment`, with `term`, at the
/// size of `grid`.
fn pty_options(
    program: &Program,
    environment: &Environment,
    term: &str,
    grid: Grid,
) -> lokyr_pty::Options {
    let mut pty = lokyr_pty::Options::new(program.clone(), term);
    pty.size = grid.size();
    pty.resources_dir.clone_from(&environment.resources);
    pty.terminfo_dir.clone_from(&environment.terminfo);
    pty.binaries_dir.clone_from(&environment.binaries);
    pty.working_directory.clone_from(&environment.directory);
    pty.fallback_locale.clone_from(&environment.locale);
    pty.version.clone_from(&environment.version);
    pty.shell_integration
        .clone_from(&environment.shell_integration);
    pty.shell_suggestions
        .clone_from(&environment.shell_suggestions);
    pty.shell_completions
        .clone_from(&environment.shell_completions);
    pty.env = environment
        .variables
        .iter()
        .map(|(name, value)| (name.into(), value.into()))
        .collect();
    pty
}

/// The session's options of `pty`, in `environment`, of `settings`, at the
/// size of `grid`, in `colors`.
fn session_options(
    pty: lokyr_pty::Options,
    environment: &Environment,
    settings: &Settings,
    grid: Grid,
    colors: &Colors,
) -> Options {
    let mut options = Options::new(pty);
    // The wheel scrolls programs of the alternate screen, as `less`, by
    // the cursor keys, unless they say otherwise.
    options.terminal.alternate_scroll = true;
    settings.term.clone_into(&mut options.terminal.term);
    environment
        .version
        .clone_into(&mut options.terminal.version);
    options.terminal.widths = settings.widths;
    options.terminal.normalization = settings.normalization;
    options.terminal.image_memory = settings.image_memory;
    options.terminal.scrollback = settings.scrollback.clone();
    // The terminal of the theme's colors before the program runs: a
    // change of them after it, as a program that turns the reports of
    // the color scheme on at once would be told of, is the user's.
    options.colors = Some(colors.clone());
    options.cell_size = Some((grid.cell_width, grid.cell_height));
    options.restored.clone_from(&environment.restored);
    options.triggers.clone_from(&settings.triggers);
    options
}

/// What a pane's session told since the workspace last looked.
pub(super) struct Happened {
    /// The terminal's events.
    pub(super) events: Vec<terminal::Event>,
    /// The terminal's title, when it changed.
    pub(super) title: Option<String>,
    /// Whether the bell rang.
    pub(super) bell: bool,
    /// Whether the program's output ended, told once.
    pub(super) ended: bool,
    /// Whether output came.
    pub(super) output: bool,
    /// What the program's records of OSC 7501 tell, if they changed: none
    /// of no record left.
    pub(super) told: Option<Option<Told>>,
    /// The session's status that OSC 21337 tells, if it changed.
    pub(super) session: Option<terminal::SessionStatus>,
    /// The triggers' matches of the lines that completed.
    pub(super) triggered: Vec<TriggerMatch>,
    /// What tmux's control mode told, in order.
    pub(super) control: Vec<ControlEvent>,
    /// Whether the program asked something of the drag that it starts.
    pub(super) drags: bool,
}

impl Pane {
    /// A pane that runs `program` in a terminal of `settings` and `grid`,
    /// in `colors`, whose changes call `wake`, from the session's threads;
    /// or, when the program cannot start, a pane whose screen tells why, in
    /// `texts`.
    pub fn spawn(
        program: &Program,
        environment: &Environment,
        settings: &Settings,
        grid: Grid,
        colors: &Colors,
        texts: &Texts,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let id = PaneId::new();
        Self::spawn_as(
            id,
            program,
            environment,
            settings,
            grid,
            colors,
            texts,
            wake,
        )
    }

    /// A pane of the id `id`, which nothing of the process took, as the
    /// host gives a plugin's new pane as it asks, as [`Pane::spawn`] makes
    /// one.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_as(
        id: PaneId,
        program: &Program,
        environment: &Environment,
        settings: &Settings,
        grid: Grid,
        colors: &Colors,
        texts: &Texts,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let pty = pty_options(program, environment, &settings.term, grid);
        let mut pane = Self::of_grid(id, grid, colors, through_login(program));
        let options = session_options(pty, environment, settings, grid, colors);
        pane.saw_host(&lokyr_pty::host_name());
        match Session::spawn(&options, wake) {
            Ok(session) => {
                pane.session = Some(session);
            }
            Err(error) => pane.cannot_start(&error, colors, texts),
        }
        pane
    }

    /// A pane of the id `id` whose program runs elsewhere, as a pane of a
    /// remote multiplexer's does, of no PTY nor process here, in a
    /// terminal of `settings` and `grid`, in `colors`, of `environment`'s
    /// version alone: its output comes of the [`Source`] that this gives,
    /// its input goes to `input`, and its new sizes to `resized`, as
    /// [`Session::of_source`] has them; its changes call `wake`. When its
    /// terminal cannot start, a pane whose screen tells why, in `texts`,
    /// and no source.
    #[allow(clippy::too_many_arguments)]
    pub fn of_source(
        id: PaneId,
        environment: &Environment,
        settings: &Settings,
        grid: Grid,
        colors: &Colors,
        texts: &Texts,
        input: impl std::io::Write + Send + 'static,
        resized: impl Fn(Size) + Send + Sync + 'static,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> (Self, Option<Source>) {
        // Of its size alone, as no program starts here.
        let mut pty = lokyr_pty::Options::new(Program::LoginShell, &settings.term);
        pty.size = grid.size();
        let mut pane = Self::of_grid(id, grid, colors, false);
        let mut options = session_options(pty, environment, settings, grid, colors);
        // Nothing of the app's last run comes back in it.
        options.restored = None;
        pane.saw_host(&lokyr_pty::host_name());
        match Session::of_source(&options, input, resized, wake) {
            Ok((session, source)) => {
                pane.session = Some(session);
                (pane, Some(source))
            }
            Err(error) => {
                pane.cannot_start(&error, colors, texts);
                (pane, None)
            }
        }
    }

    /// A pane of no session yet, of the id `id`, of `grid`, in `colors`,
    /// whose program starts through `login` as `through_login` says.
    fn of_grid(id: PaneId, grid: Grid, colors: &Colors, through_login: bool) -> Self {
        Self {
            id,
            session: None,
            hosts: Vec::new(),
            // Of the terminal's colors before its first screen is copied,
            // as the window draws its background of the pane that has the
            // keyboard, and a floating pane its box, a frame before.
            snapshot: Snapshot::of_colors(colors.clone()),
            grid,
            told: (grid, None),
            held: None,
            answer: None,
            images_due: None,
            changed: false,
            ended: None,
            exit: None,
            kept: false,
            through_login,
            bells: 0,
            ended_told: false,
            told_at: None,
            printing: false,
            program: (false, false),
            program_title: None,
            program_left: false,
            program_gone: false,
            own_title: None,
            header: None,
            label: lokyr_plugin_sdk::host::PaneLabel::default(),
            selection_touched: AtomicBool::new(false),
            behind: Behind::default(),
            selections: AtomicU64::new(0),
            title: String::new(),
            tab_color: None,
            progress: None,
            slices: 0,
            told_viewport: None,
            tells_line: false,
            tells_entered: false,
            line_seen: None,
            line_row: None,
            sent_unseen: Mutex::new(None),
            line_told: None,
            line_suggested: false,
            line_completed: false,
            line_idle_escape: false,
            sticky_prompts: false,
            sticky_while_running: StickyWhileRunning::Auto,
            block_spacing: false,
            command_started: None,
            commands_told: false,
            agent: None,
            ssh: None,
            session_status: None,
            broadcast_left: false,
            read_only: false,
            opener: None,
            gateway: None,
            ended_tmux: None,
            sized_by_source: false,
            source_terminal: None,
            source_hides: AtomicU8::new(UNLOOKED),
            #[cfg(test)]
            source_looks: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    /// Shows why the pane's program cannot start, `error`, in `colors` and
    /// `texts`, the pane kept until a key closes it.
    fn cannot_start(&mut self, error: &lokyr_session::Error, colors: &Colors, texts: &Texts) {
        eprintln!("lokyr: the program cannot start: {error}");
        let grid = self.grid;
        let mut terminal = Terminal::new(grid.columns, grid.rows, terminal::Options::default());
        terminal.set_default_colors(colors.clone());
        let error = error.to_string();
        let why = texts.text_with("program-cannot-start", &[("error", Arg::Text(&error))]);
        let line = format!("\x1b[2m[{why}]\x1b[0m");
        Parser::new().advance(&mut terminal, line.as_bytes());
        terminal.snapshot(&mut self.snapshot);
        // A key closes the pane, as after a program that ended.
        self.kept = true;
    }

    /// The pane's id.
    pub fn id(&self) -> PaneId {
        self.id
    }

    /// Keeps `name`, which the system gives this machine now, among the
    /// ones that a folder told of is this machine's, of [`MOST_HOSTS`] at
    /// most, the first, the one of the pane's start, staying.
    pub fn saw_host(&mut self, name: &str) {
        if name.is_empty()
            || self
                .hosts
                .iter()
                .any(|seen| seen.eq_ignore_ascii_case(name))
        {
            return;
        }
        if self.hosts.len() >= MOST_HOSTS {
            self.hosts.remove(1);
        }
        self.hosts.push(name.to_owned());
    }

    /// Whether `host`, of a folder that the pane's output told, is this
    /// machine, whose name the system gives as `here` now, or gave as one
    /// of the names that the pane kept since it started.
    pub fn is_here(&self, host: &str, here: &str) -> bool {
        lokyr_plugin_sdk::host::is_local_host(host, here)
            || self
                .hosts
                .iter()
                .any(|name| lokyr_plugin_sdk::host::is_local_host(host, name))
    }

    /// When the workspace can take what the session told next: a pace
    /// after the last time, so that a stream of bells or of events wakes
    /// the main thread that often at most; `None` before the first.
    pub(super) fn told_due(&self) -> Option<Instant> {
        self.told_at.map(|at| at + TOLD_PACE)
    }

    /// Whether its program prints of its own, as the workspace last found
    /// it: output that no input asked for, nor a new size, came within
    /// [`PRINTING`].
    pub fn printing(&self) -> bool {
        self.printing
    }

    /// Whether what its program prints at `now` answers the user's input,
    /// or a new size, rather than being output of its own.
    pub fn answers(&self, now: Instant) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.answers(now))
    }

    /// Whether a program other than a shell runs in its foreground, as the
    /// app last found it.
    pub fn runs_program(&self) -> bool {
        self.program.0
    }

    /// Whether its program runs elsewhere, of a source, of no process here
    /// whose foreground the app could look at.
    pub fn runs_elsewhere(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| !session.has_pty())
    }

    /// The AI agent that runs in its foreground, as the app finds it, and
    /// its state.
    pub fn agent(&self) -> Option<&Agent> {
        self.agent.as_ref()
    }

    /// The ssh session that runs in its foreground, as the app finds it:
    /// its program, its arguments and its folder; none of a pane that
    /// keeps the screen of a program that ended, whose foreground holds
    /// nothing.
    pub fn ssh(&self) -> Option<&crate::ssh::Seen> {
        self.ssh.as_ref().filter(|_| !self.kept)
    }

    /// When its program last printed of its own, as its session tells it.
    pub(super) fn printed_at(&self) -> Option<Instant> {
        self.session.as_ref()?.printed_at()
    }

    /// Whether the progress that its program tells runs: of a value, or
    /// indeterminate, rather than failed or paused.
    pub(super) fn progress_runs(&self) -> bool {
        matches!(
            self.progress,
            Some(terminal::Progress::Set(_) | terminal::Progress::Indeterminate)
        )
    }

    /// When its program, found printing, is quiet unless it prints again:
    /// [`PRINTING`] after its last output of its own.
    pub(super) fn printing_due(&self) -> Option<Instant> {
        if !self.printing {
            return None;
        }
        Some(self.session.as_ref()?.printed_at()? + PRINTING)
    }

    /// Finds whether its program prints at `now`, of output of its own
    /// within [`PRINTING`]; whether that changed. Its session tells the
    /// main thread of the next output of its own of a program found quiet.
    pub(super) fn look_at_printing(&mut self, now: Instant) -> bool {
        let Some(session) = &self.session else {
            return false;
        };
        let printing =
            |session: &Session| session.printed_at().is_some_and(|at| now < at + PRINTING);
        // Cleared before the second look, so that output that came between
        // the two tells the main thread.
        let printing = printing(session) || {
            session.clear_printed();
            printing(session)
        };
        std::mem::replace(&mut self.printing, printing) != printing
    }

    /// What the session told since the last look, at `now`; `None` for a
    /// pane whose program could not start.
    pub(super) fn happened(&mut self, now: Instant) -> Option<Happened> {
        let session = self.session.as_ref()?;
        self.told_at = Some(now);
        let (events, title, bells, (told, session_status), (triggered, control)) = {
            let mut terminal = session.lock();
            // What the terminal tells from now on wakes the main thread
            // again, whether the pane is drawn or not.
            session.clear_told();
            let events = terminal.take_events();
            let triggered = session.take_trigger_matches();
            let control = session.take_control_events();
            let titled = events.contains(&terminal::Event::TitleChanged);
            let title = titled.then(|| terminal.title().to_owned());
            let told = events
                .contains(&terminal::Event::StatusChanged)
                .then(|| Told::of(&terminal));
            let session_status = events
                .contains(&terminal::Event::SessionStatusChanged)
                .then(|| terminal.session_status().clone());
            (
                events,
                title,
                terminal.bells(),
                (told, session_status),
                (triggered, control),
            )
        };
        let bell = bells != self.bells;
        self.bells = bells;
        let slices = session.slices();
        let output = slices != self.slices;
        self.slices = slices;
        let ended = !self.ended_told && session.has_ended();
        self.ended_told |= ended;
        Some(Happened {
            events,
            title,
            bell,
            ended,
            output,
            told,
            session: session_status,
            triggered,
            control,
            drags: session.has_drag_asks(),
        })
    }

    /// A program other than a shell came to the foreground, `running`, or
    /// left it, as the app found it: the title in force kept as it comes,
    /// to give back as it leaves.
    pub(super) fn set_running(&mut self, running: bool) {
        match (self.program.0, running) {
            (false, true) => {
                self.program_gone = false;
                // A program that came before its predecessor's leave was
                // taken keeps the title of before both.
                if !self.program_left || self.program_title.is_none() {
                    self.program_title = Some((self.title.clone(), false));
                }
                self.program_left = false;
            }
            (true, false) => {
                self.program_left = self.program_title.is_some();
                self.program_gone = true;
                // What it asked to be dropped on it goes with it, as one
                // that was stopped does not say.
                if let Some(session) = &self.session {
                    session.forget_drops();
                }
            }
            _ => {}
        }
    }

    /// Whether a program other than a shell left the foreground since the
    /// workspace last took the pane's output, which it takes.
    pub(super) fn take_program_gone(&mut self) -> bool {
        std::mem::take(&mut self.program_gone)
    }

    /// What the program's title becomes as the workspace takes output whose
    /// title changed, `titled`, or not: a title while a program other than
    /// a shell runs is its; once it left, the title of before, to give
    /// back, if it set its own and no title came as the shell came back, as
    /// a shell's prompt sets.
    pub(super) fn title_left(&mut self, titled: bool) -> Option<String> {
        if !self.program_left {
            if titled
                && self.program.0
                && let Some((_, set)) = &mut self.program_title
            {
                *set = true;
            }
            return None;
        }
        self.program_left = false;
        let (before, set) = self.program_title.take()?;
        (set && !titled).then_some(before)
    }

    /// Gives the terminal its title `before` back, unless a title came
    /// since its program's, `set`, which the workspace takes next.
    pub(super) fn give_title_back(&self, before: &str, set: &str) {
        if let Some(session) = &self.session {
            let mut terminal = session.lock();
            if terminal.title() == set {
                terminal.restore_title(before);
            }
        }
    }

    /// The terminal's grid.
    pub fn grid(&self) -> Grid {
        self.grid
    }

    /// Has its terminal pin, over the view's first rows, the prompt rows of
    /// the block whose output the view's top shows, or not, as
    /// [`Terminal::set_sticky_prompts`] does: of the terminal's lock only as
    /// the ask changes.
    pub fn set_sticky_prompts(&mut self, on: bool) {
        if self.sticky_prompts == on {
            return;
        }
        if let Some(session) = &self.session {
            session.lock().set_sticky_prompts(on);
            self.sticky_prompts = on;
        }
    }

    /// Has its terminal's snapshots take the line typed at the prompt, or
    /// not, for [`Pane::line_changed`], as
    /// [`Terminal::set_snapshots_typed_line`] does: of the terminal's lock
    /// only as the ask changes.
    pub fn set_tells_line(&mut self, on: bool) {
        if self.tells_line == on {
            return;
        }
        if let Some(session) = &self.session {
            session.lock().set_snapshots_typed_line(on);
            self.tells_line = on;
        }
    }

    /// Has its terminal keep the line of each command that starts, or not,
    /// for [`Pane::take_started`], as [`Terminal::set_tells_entered`] does:
    /// of the terminal's lock only as the ask changes.
    pub fn set_tells_entered(&mut self, on: bool) {
        if self.tells_entered == on {
            return;
        }
        if let Some(session) = &self.session {
            session.lock().set_tells_entered(on);
            self.tells_entered = on;
        }
    }

    /// The commands that started since the last call, for the history of
    /// them, while [`Pane::set_tells_entered`] asks for them: those of its
    /// own shell, of this machine, and, while an `ssh` is in its foreground,
    /// as [`Pane::ssh`] keeps it, the others, of its host. None of any other
    /// marks, as a program's output may hold them.
    pub fn take_started(&self) -> Vec<crate::history::Started> {
        if !self.tells_entered {
            return Vec::new();
        }
        let Some(session) = &self.session else {
            return Vec::new();
        };
        let entered = session.lock().take_entered();
        if entered.is_empty() {
            return Vec::new();
        }
        let ssh = self.ssh_destination().map(|destination| destination.host);
        let here = lokyr_pty::host_name();
        entered
            .into_iter()
            .filter_map(|entered| {
                let away = !entered.own;
                if away && ssh.is_none() {
                    return None;
                }
                let (host, folder) = self.told_place(entered.folder.as_deref(), &here);
                let is_there = host.is_some() == away;
                Some(crate::history::Started {
                    run: crate::history::Run {
                        pane: self.id.get(),
                        command: entered.id,
                    },
                    line: entered.line,
                    folder: folder.filter(|_| is_there),
                    machine: away.then(|| crate::history::Machine {
                        ssh: ssh.clone(),
                        host,
                    }),
                    time: entered.started,
                })
            })
            .collect()
    }

    /// The machine that `told`, a folder of OSC 7, is of, by its name, none
    /// of this one, whose name is `here`; and its path.
    fn told_place(
        &self,
        told: Option<&terminal::WorkingDirectory>,
        here: &str,
    ) -> (Option<String>, Option<String>) {
        let Some(told) = told else {
            return (None, None);
        };
        let host = (!self.is_here(&told.host, here)).then(|| told.host.clone());
        (host, Some(told.path.clone()))
    }

    /// Where the shell at its prompt is, as the history of the commands
    /// looks for them: its machine, the folder that it told, and the file of
    /// its own history, of the pane's own shell, as it noted it. None of a
    /// pane that shows no prompt, as [`Pane::typed_line`] tells it; one that
    /// its shell draws again, which shows no line for a moment, is where
    /// the last frame told it, [`Pane::shown_line`].
    pub fn history_place(&self) -> Option<crate::history::Place> {
        use crate::history::{Machine, Place, ShellFile, ShellKind};
        let (line, told, note) = {
            let terminal = self.session.as_ref()?.lock();
            (
                terminal.typed_line(),
                terminal.working_directory().cloned(),
                terminal.shell_note(),
            )
        };
        let line = match line {
            Some(line) => self.of_line(line)?,
            None => self.line_told.clone()?,
        };
        let away = line.host.is_some();
        let (host, folder) = self.told_place(told.as_ref(), &lokyr_pty::host_name());
        let is_there = host.is_some() == away;
        Some(Place {
            machine: away.then(|| Machine {
                ssh: self.ssh_destination().map(|destination| destination.host),
                host,
            }),
            folder: folder.filter(|_| is_there),
            shell: note.filter(|_| !away).and_then(|note| {
                Some(ShellFile {
                    kind: ShellKind::of_name(&note.shell)?,
                    path: PathBuf::from(note.history.as_ref()?),
                })
            }),
        })
    }

    /// Where the shell at its prompt edits a line, for a look at what may
    /// complete the word at the cursor: of a shell of this machine alone,
    /// whose line is one, and not fish's, which completes words itself; the
    /// line and the folder as [`Pane::history_place`] takes them, and the
    /// folder that the system tells, of its shell or of its program. The
    /// pane's own shell tells its own completions while its prompt shows, as
    /// its note says, unless the pane takes no keys.
    pub fn completion_place(&self) -> Option<crate::completions::Place> {
        let (line, told, note, cursor) = {
            let terminal = self.session.as_ref()?.lock();
            (
                terminal.typed_line(),
                terminal.working_directory().cloned(),
                terminal.shell_note(),
                crate::completions::Cursor {
                    cell: terminal.cursor_cell(),
                    columns: self.grid.columns,
                    widths: terminal.widths(),
                },
            )
        };
        // The cursor of a prompt that its shell draws again is anywhere.
        let cursor = line.is_some().then_some(cursor);
        let completes = !self.read_only
            && line
                .as_ref()
                .is_some_and(|line| line.shell == PromptShell::Own)
            && note.as_ref().is_some_and(|note| note.completes);
        let line = match line {
            Some(line) => self.of_line(line)?,
            None => self.line_told.clone()?,
        };
        if line.host.is_some() || line.below {
            return None;
        }
        let shell = match &note {
            Some(note) => Some(note.shell.clone()),
            None => self
                .foreground_program()
                .filter(|program| is_shell(program)),
        };
        if shell.as_deref() == Some("fish") {
            return None;
        }
        let (host, told) = self.told_place(told.as_ref(), &lokyr_pty::host_name());
        Some(crate::completions::Place {
            line: line.before,
            told: told.filter(|_| host.is_none()).map(PathBuf::from),
            folder: self.new_pane_directory(),
            path: note
                .and_then(|note| note.path.clone())
                .or_else(|| std::env::var("PATH").ok()),
            shell,
            cursor,
            completes,
        })
    }

    /// What asks the shell of [`Pane::completion_place`] for what completes
    /// the word at its cursor, as `asks` says: where what it told last does
    /// not, or anew, and for what it alone tells; none of a pane of no such
    /// shell.
    pub fn completer(&self, asks: AskShell) -> Option<crate::completions::Shell> {
        let session = self.session.as_ref()?;
        let token = session.shell_token()?.to_owned();
        let input = session.input();
        Some(crate::completions::Shell {
            token,
            anew: asks != AskShell::Again,
            alone: asks == AskShell::Alone,
            ask: Box::new(move || input.write(crate::completions::KEY)),
        })
    }

    /// Matches each line of its program's output against `triggers` from
    /// now, as [`Session::set_triggers`] does; nothing of a pane whose
    /// program did not start.
    pub fn set_triggers(&self, triggers: Option<Arc<Triggers>>) {
        if let Some(session) = &self.session {
            session.set_triggers(triggers);
        }
    }

    /// The triggers' matches in its program's output since the last call,
    /// in the order of their lines, as its session found them.
    pub fn take_trigger_matches(&self) -> Vec<TriggerMatch> {
        self.session
            .as_ref()
            .map_or_default(Session::take_trigger_matches)
    }

    /// Has its terminal keep the prompt rows that it pins while their
    /// block's command runs as `mode` says, as
    /// [`Terminal::set_sticky_while_running`] does: of the terminal's lock
    /// only as the ask changes.
    pub fn set_sticky_while_running(&mut self, mode: StickyWhileRunning) {
        if self.sticky_while_running == mode {
            return;
        }
        if let Some(session) = &self.session {
            session.lock().set_sticky_while_running(mode);
            self.sticky_while_running = mode;
        }
    }

    /// Has its terminal put a blank row before each prompt that follows a
    /// command that ended, or not, as [`Terminal::set_block_spacing`] does:
    /// of the terminal's lock only as the ask changes.
    pub fn set_block_spacing(&mut self, on: bool) {
        if self.block_spacing == on {
            return;
        }
        if let Some(session) = &self.session {
            session.lock().set_block_spacing(on);
            self.block_spacing = on;
        }
    }

    /// The screen, as the last frame copied it.
    pub fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }

    /// Brings the screen up to date with the session's, unless a
    /// synchronized update holds it, or the program has not answered a new
    /// size that it learnt of within [`ANSWER_WAIT`], when it stays as it
    /// was. Returns whether the screen changed, but its images' frames,
    /// which come at their times, as [`Pane::images_due`] tells.
    pub fn update(&mut self) -> bool {
        // A screen that waits brings its images' frames with it.
        self.images_due = None;
        // As its program draws again at a new size, the screen waits for its
        // drawing, as a synchronized update would.
        if let Some((slices, until)) = self.answer {
            let answered = self
                .session
                .as_ref()
                .is_none_or(|session| session.slices() > slices);
            if !answered && Instant::now() < until {
                return false;
            }
            self.answer = None;
        }
        if !self.behind.is_empty()
            && let Some(session) = &self.session
        {
            self.behind.come_back(&mut session.lock());
        }
        // Counted before the copy, which holds what each of them did.
        let slices = self.session.as_ref().map_or(0, Session::slices);
        let copied = self
            .session
            .as_ref()
            .and_then(|session| session.snapshot(&mut self.snapshot, Instant::now()));
        if let Some(copied) = copied {
            self.selection_touched.store(false, Ordering::Relaxed);
            self.images_due = copied.images_due;
            // The output may change no row, as a cursor that moves alone, or
            // a bell.
            lock(&self.sent_unseen).take_if(|sent| sent.slices < slices);
        }
        let updated = copied.is_some_and(|copied| copied.rows > 0);
        // Output may follow a change of the settings of a terminal
        // elsewhere, as a password's prompt follows its echo turned off.
        if updated {
            self.look_at_input_again();
        }
        updated
    }

    /// Notes that the app changed the selection, which the snapshot learns
    /// at its next update.
    fn touch_selection(&self) {
        self.selection_touched.store(true, Ordering::Relaxed);
    }

    /// Gives the terminal `grid`, when it has another, as the program learns
    /// of it: at once when the program was told no grid within
    /// [`RESIZE_PACE`], and at that pace after, holding it meanwhile, in
    /// place of one that it held. Taken before its signal, its screen
    /// would show the prompt of the grid before, which the shell draws again
    /// only as it learns of the grid, so that the prompt flickered, through
    /// a live resize as at its end. Returns when to take it, if it waits. A
    /// pane whose source tells its terminal's size, as tmux's do, takes
    /// `grid` at once as its place alone, of its cells' size.
    pub fn resize(&mut self, grid: Grid, now: Instant) -> Option<Instant> {
        if self.sized_by_source {
            // Its terminal's columns and rows its source's, its cells the
            // font's.
            if grid != self.grid {
                self.grid = grid;
                if let Some(session) = &self.session {
                    session
                        .lock()
                        .set_cell_size(grid.cell_width, grid.cell_height);
                }
            }
            return None;
        }
        self.held = (grid != self.grid).then_some(grid);
        self.pace(now)
    }

    /// Ends the live resize: the terminal takes its last grid with the
    /// program's signal, within [`RESIZE_PACE`], as [`Pane::pace`] does.
    pub fn end_live_resize(&mut self, now: Instant) -> Option<Instant> {
        self.pace(now)
    }

    /// Gives the terminal `grid` now, reflowing its screen, for the program
    /// to learn of it.
    fn take_grid(&mut self, grid: Grid) {
        if grid == self.grid {
            return;
        }
        self.grid = grid;
        self.changed = true;
        if let Some(session) = &self.session {
            let mut terminal = session.lock();
            terminal.set_cell_size(grid.cell_width, grid.cell_height);
            terminal.resize(grid.columns, grid.rows);
        }
    }

    /// Tells the program the terminal's grid, when it changed since it was
    /// told, so that it draws again at that size; unless it was told one
    /// within [`RESIZE_PACE`] before `now`: then returns when to tell it,
    /// and when the terminal takes the grid that it holds. A grid back at
    /// the one told is told by SIGWINCH alone, as the PTY's size,
    /// unchanged, would not signal it. And tells tmux, of a pane in its
    /// control mode, the sizes of its windows that wait, as
    /// [`Pane::tell_tmux_size`] holds them.
    pub fn pace(&mut self, now: Instant) -> Option<Instant> {
        let grid = self.pace_grid(now);
        let sizes = self.gateway.as_mut().and_then(|gateway| {
            let session = self.session.as_ref();
            gateway.pace(now, &mut |command| {
                session.and_then(|session| session.send_tmux(command))
            })
        });
        match (grid, sizes) {
            (Some(grid), Some(sizes)) => Some(grid.min(sizes)),
            (grid, sizes) => grid.or(sizes),
        }
    }

    /// Paces the grid's changes, as [`Pane::pace`] tells.
    fn pace_grid(&mut self, now: Instant) -> Option<Instant> {
        let (told, at) = self.told;
        // A grid held the terminal takes as the program learns of it, at the
        // pace.
        if let Some(grid) = self.held {
            if let Some(at) = at
                && now < at + RESIZE_PACE
            {
                return Some(at + RESIZE_PACE);
            }
            self.held = None;
            self.take_grid(grid);
        }
        if !self.changed || self.kept {
            return None;
        }
        if let Some(at) = at
            && now < at + RESIZE_PACE
        {
            return Some(at + RESIZE_PACE);
        }
        self.told = (self.grid, Some(now));
        self.changed = false;
        let Some(session) = &self.session else {
            return None;
        };
        // The screen waits for the program's drawing at this size, as its
        // answer to a size before, which a frame may not have shown yet,
        // drew another, whose prompt this size cleared: until output comes
        // after this signal. A program that has not answered the size
        // before waits no longer than from that size's signal.
        let slices = session.slices();
        let until = match self.answer {
            Some((before, until)) if slices == before => until,
            _ => now + ANSWER_WAIT,
        };
        self.answer = Some((slices, until));
        let told = if told == self.grid {
            session.signal_resize()
        } else {
            session.resize_pty(self.grid.size())
        };
        if let Err(error) = told {
            eprintln!("lokyr: the terminal cannot take its new size: {error}");
        }
        None
    }

    /// When the first of the animated images that the screen shows has
    /// another frame, which a frame then shows; `None` of none that moves,
    /// and while the screen waits, whose own frame tells it anew.
    pub fn images_due(&self) -> Option<Instant> {
        self.images_due
    }

    /// When the screen stops waiting for the program's drawing at the size
    /// that it learnt of, if it waits, as a frame then shows the terminal.
    pub fn answer_due(&self) -> Option<Instant> {
        self.answer.map(|(_, until)| until)
    }

    /// The grid that the program was told last.
    pub fn told(&self) -> Grid {
        self.told.0
    }

    /// Sends `event` to the program, with `options`. A key with Command
    /// held, which the menus did not take, is the app's: it reaches the
    /// program only through the kitty protocol, which reports Super, as
    /// xterm's sequences have no Command, of the terminal's flags as they
    /// are now, whether a frame showed the pane since or not.
    /// A read-only pane's program takes no key.
    pub fn key(&self, event: &KeyEvent<'_>, options: KeyOptions) {
        if let Some(session) = self.writable() {
            session.key(event, options);
        }
    }

    /// Sends `text`, which an input method committed, but to a read-only
    /// pane's program.
    pub fn text(&self, text: &str) {
        if let Some(session) = self.writable() {
            session.text(text);
        }
    }

    /// Whether [`Pane::key`] would send something of `event` to the
    /// program, as its modes and keyboard flags have it now, whether the
    /// pane is read-only or not, sending nothing: a modifier alone sends
    /// nothing but to a program that asked for every key.
    pub fn sends_key(&self, event: &KeyEvent<'_>, options: KeyOptions) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.sends_key(event, options))
    }

    /// Its session, to which input goes, of a pane that is not read-only.
    fn writable(&self) -> Option<&Session> {
        self.session.as_ref().filter(|_| !self.read_only)
    }

    /// Sends what a click of the left button at column `col` of the row
    /// numbered `row` sends the shell at its prompt, as its prompt
    /// announced: the arrows that move its cursor there, or the click
    /// itself. Whether it sent something; never to a read-only pane's.
    pub fn prompt_click(&self, col: u16, row: i64) -> bool {
        self.writable()
            .is_some_and(|session| session.prompt_click(col, row))
    }

    /// Sends what the key `event`, which deletes or types, sends in place
    /// of the selection that lies within the command line that the shell
    /// edits, as its prompt announced: the arrows to the selection's end,
    /// as many Backspaces as it holds characters, then the key. Whether it
    /// did, as the selection was there; never of a read-only pane.
    pub fn replace_selection(&self, event: &KeyEvent<'_>, options: KeyOptions) -> bool {
        self.writable()
            .is_some_and(|session| session.replace_selection(event, options))
    }

    /// Sends what the mouse's `event` sends, as the program's mouse modes
    /// have it, and returns whether the program took it, rather than the
    /// pane, which scrolls its view with the wheel and selects of a press,
    /// as a read-only pane's program takes nothing.
    pub fn mouse(&self, event: &MouseEvent) -> bool {
        self.writable().is_some_and(|session| session.mouse(event))
    }

    /// Whether the program would take the mouse's `event`, as
    /// [`Pane::mouse`] tells, sending nothing.
    pub fn takes_mouse(&self, event: &MouseEvent) -> bool {
        self.writable()
            .is_some_and(|session| session.takes_mouse(event))
    }

    /// Its session, where its program takes what is dropped on it, as it
    /// asked: never a read-only pane's, nor one that a program that ended
    /// left, whose drops paste their paths as any other's.
    fn drops(&self) -> Option<&Session> {
        self.writable()
            .filter(|session| !self.is_kept() && session.takes_drops())
    }

    /// Whether the program asked for what is dragged over the pane, and
    /// takes it.
    pub fn takes_drops(&self) -> bool {
        self.drops().is_some()
    }

    /// Tells the program of `drag`, over the pane, and gives what it would
    /// do of a drop there; none where it asked for no drags, and a drop is
    /// the pane's.
    pub fn drag(&self, drag: &Drag<'_>) -> Option<terminal::DropAction> {
        self.drops()?.drag(drag)
    }

    /// Tells the program that the drag that was over the pane left it.
    pub fn drag_left(&self) {
        if let Some(session) = &self.session {
            session.drag_left();
        }
    }

    /// The types that the program takes of the drag over the pane, whose
    /// data [`Pane::drop_on`] wants; none where it takes no drop of it.
    pub fn drop_types(&self) -> Option<Vec<String>> {
        self.drops()?.drop_types()
    }

    /// Drops what `drag` held, `dropped`, on the pane for its program;
    /// whether it took it.
    pub fn drop_on(&self, drag: &Drag<'_>, dropped: Dropped) -> std::io::Result<bool> {
        self.drops()
            .map_or(Ok(false), |session| session.drop_on(drag, dropped))
    }

    /// Whether the program has something to drag out of the pane, as it
    /// told: never a read-only pane's, nor one that a program that ended
    /// left, nor while the program hides what is typed, as a password.
    pub fn offers_drags(&self) -> bool {
        self.writable()
            .is_some_and(|session| !self.is_kept() && session.offers_drags())
            && !self.hides_input()
    }

    /// Tells the program that the user drags from the pane, from `cell`, by
    /// its column and row on the screen, and from `pixel`, from the screen's
    /// top left: whether it has something to drag, and learned of it.
    pub fn pull_drag(&self, cell: (u16, u16), pixel: (u32, u32)) -> bool {
        self.offers_drags()
            && self
                .session
                .as_ref()
                .is_some_and(|session| session.pull_drag(cell, pixel))
    }

    /// The user let go before the program asked for its drag to start.
    pub fn let_drag_go(&self) {
        if let Some(session) = &self.session {
            session.let_drag_go();
        }
    }

    /// Takes what the program asked of its drag since the last call.
    pub fn take_drag_asks(&self) -> Vec<DragAsk> {
        self.session
            .as_ref()
            .map_or_default(Session::take_drag_asks)
    }

    /// Tells the program that the drag that it asked for starts: whether it
    /// asks for it still.
    pub fn start_drag(&self) -> bool {
        self.session.as_ref().is_some_and(Session::start_drag)
    }

    /// Tells the program that the drag that it asked for does not start, of
    /// `error`, a POSIX name, and `text`.
    pub fn refuse_drag(&self, error: &'static str, text: &'static str) {
        if let Some(session) = &self.session {
            session.refuse_drag(error, text);
        }
    }

    /// Tells the program that its drag ended: `taken` where it was dropped
    /// on something that took it, which did `action` with it, where the
    /// system tells.
    pub fn end_drag(&self, taken: bool, action: Option<terminal::DropAction>) {
        if let Some(session) = &self.session {
            session.end_drag(taken, action);
        }
    }

    /// The modes that the program set of what the keys, the mouse and a
    /// paste send, as they are now, under the lock; of a read-only pane,
    /// whose program takes no mouse, of no mouse tracking, so that a click
    /// selects there.
    pub fn input_modes(&self) -> Option<InputModes> {
        self.session
            .as_ref()
            .map(|session| self.taken(session.lock().input_modes()))
    }

    /// The same modes, as the last frame copied them, without the lock,
    /// for what the frame shows of them: the pointer's shape, and the moves
    /// that the platform tells.
    pub fn shown_modes(&self) -> Option<InputModes> {
        self.session
            .as_ref()
            .map(|_| self.taken(self.snapshot.input_modes()))
    }

    /// `modes` as the pane takes the mouse for its program: none of a
    /// read-only pane's.
    fn taken(&self, modes: InputModes) -> InputModes {
        if self.read_only {
            InputModes {
                mouse_tracking: terminal::MouseTracking::None,
                ..modes
            }
        } else {
            modes
        }
    }

    /// The pane's terminal, locked ahead of its I/O thread's next slice
    /// and of the next part of a thread's read, as the main thread takes
    /// it; none for a pane whose program did not start.
    pub fn terminal(&self) -> Option<std::sync::MutexGuard<'_, Terminal>> {
        self.session.as_ref().map(Session::lock)
    }

    /// The pane's primary screen and scrollback as the bytes that write
    /// them again, within `bound` bytes, as [`Terminal::archive`] gives
    /// them: the folders of the commands of this machine, as the pane
    /// tells it of the names that it kept, of no host, so that they stay
    /// its own after a rename; none of a pane of no terminal.
    pub fn archive(&self, bound: usize) -> Option<Vec<u8>> {
        let mut machine = Machine::of(&self.hosts);
        let terminal = self.terminal()?;
        Some(terminal.archive_of_hosts(bound, |host| machine.is_local(host)))
    }

    /// How many times the pane's terminal was locked, as each lock waits
    /// for a slice of its I/O thread at most.
    pub fn locks(&self) -> u64 {
        self.session.as_ref().map_or(0, Session::locks)
    }

    /// The selection, if there is one, as the terminal has it now, which
    /// the snapshot learns at its next update.
    pub fn selection(&self) -> Option<Selected> {
        self.session.as_ref()?.lock().selection()
    }

    /// The selection's shape, its first cell and its last, each by its
    /// column and its row's number, as the terminal has it now, if there is
    /// one.
    pub fn selected_cells(&self) -> Option<SelectedCells> {
        self.session.as_ref()?.lock().selected_cells()
    }

    /// The text of the selection, if there is one.
    pub fn selection_text(&self) -> Option<String> {
        self.session
            .as_ref()
            .and_then(|session| session.lock().selection_text())
    }

    /// Selects from the cell `from` to the cell `to`, each by its column
    /// and its row's number, in `shape`, grown to `unit`, as
    /// [`Terminal::select`] does.
    pub fn select(
        &self,
        from: (u16, i64),
        to: (u16, i64),
        shape: SelectionShape,
        unit: SelectionUnit,
    ) {
        if let Some(session) = &self.session {
            session
                .lock()
                .select(from, to, shape, unit, WORD_SEPARATORS);
            self.touch_selection();
            self.selections.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// How many times the mouse or a command selected in the pane, which
    /// tells one that selected from one that did not, where it takes the
    /// cells that were selected already too.
    pub fn selections(&self) -> u64 {
        self.selections.load(Ordering::Relaxed)
    }

    /// The row of the view `y` now, by the numbers of the rows that it
    /// shows, as [`Terminal::shown_row`] gives it; none for a pane whose
    /// program did not start.
    pub fn shown_row_now(&self, y: u16) -> Option<terminal::ShownRow> {
        self.session.as_ref()?.lock().shown_row(y)
    }

    /// Scrolls the view, through the scrollback, so that the row numbered
    /// `row` shows: at the view's edge that it comes past, as it does
    /// already, its fold's placeholder for a row of a fold, or not at all,
    /// of a row that the list does not hold.
    pub fn show_row(&self, row: i64) {
        if let Some(session) = &self.session {
            session.lock().show_row(row);
        }
    }

    /// Anchors the selection that the mouse makes at the cell `at`, its
    /// column and its row's number, as [`Terminal::anchor_selection`] does:
    /// the anchor moves with its text.
    pub fn anchor_selection(&self, at: (u16, i64)) {
        if let Some(session) = &self.session {
            session.lock().anchor_selection(at);
            self.touch_selection();
        }
    }

    /// The cell that the selection by the mouse grows from, now, by its
    /// column and its row's number, as [`Terminal::selection_anchor`] tells
    /// it.
    pub fn selection_anchor(&self) -> Option<(u16, i64)> {
        self.session.as_ref()?.lock().selection_anchor()
    }

    /// How many rows the view is above the screen's top, as the terminal
    /// has it now, which the snapshot learns at its next update.
    pub fn view_offset(&self) -> usize {
        self.session
            .as_ref()
            .map_or(0, |session| session.lock().viewport_offset())
    }

    /// Where the rows are now, as [`Terminal::origin`] tells: their epoch,
    /// and the number of the view's first row, which output can have moved
    /// since the snapshot's, the drawn frame's.
    pub fn origin(&self) -> Option<Origin> {
        Some(self.session.as_ref()?.lock().origin())
    }

    /// The view, the rows that it shows by their numbers, as the last
    /// frame showed it, or as the terminal has it now before the first;
    /// none for a pane whose program did not start.
    pub fn viewport(&self) -> Option<Viewport> {
        let snapshot = &self.snapshot;
        if let Some(origin) = snapshot.origin() {
            return Some(viewport(
                origin,
                snapshot.rows(),
                (snapshot.offset(), snapshot.scrollback()),
                snapshot.alternate_screen(),
                snapshot.shown_folds(),
            ));
        }
        let terminal = self.session.as_ref()?.lock();
        Some(viewport(
            terminal.origin(),
            terminal.rows(),
            (terminal.viewport_offset(), terminal.scrollback_rows()),
            terminal.is_alternate_screen(),
            terminal.shown_folds(),
        ))
    }

    /// The view as the last frame showed it, if it changed since the last
    /// time that this told it, which it notes: so that each frame tells its
    /// change once, and the first frame tells the view.
    pub fn viewport_changed(&mut self) -> Option<Viewport> {
        self.snapshot.origin()?;
        let now = self.viewport()?;
        (self.told_viewport.replace(now.clone()).as_ref() != Some(&now)).then_some(now)
    }

    /// Forgets the view that [`Pane::viewport_changed`] told, so that the
    /// next frame tells it again, as a plugin that starts following the
    /// views hears it.
    pub fn tell_viewport_again(&mut self) {
        self.told_viewport = None;
    }

    /// The line typed at the prompt as the last frame showed it, or none
    /// once the shell edits none, if it changed since the last time that
    /// this told it, or its prompt moved to other rows, as Control-L does,
    /// which it notes, while [`Pane::set_tells_line`] asks for it. The
    /// processes are looked at only as the line changes, and only of a shell
    /// that its token does not tell for the pane's own.
    pub fn line_changed(&mut self) -> Option<Option<TypedLine>> {
        let row = self.snapshot.typed_line_row();
        let moved = row != self.line_row;
        if !moved && self.snapshot.typed_line() == self.line_seen.as_ref() {
            return None;
        }
        self.line_row = row;
        self.line_seen = self.snapshot.typed_line().cloned();
        let line = self.line_seen.clone().and_then(|line| self.of_line(line));
        if line == self.line_told && !(moved && line.is_some()) {
            return None;
        }
        self.line_told.clone_from(&line);
        let note = line.as_ref().and_then(|_| self.shell_note());
        self.line_suggested = note.as_ref().is_some_and(|note| suggests(note));
        let own = |line: &terminal::TypedLine| line.shell == PromptShell::Own;
        let note = note.filter(|_| self.line_seen.as_ref().is_some_and(own));
        self.line_completed = note.as_ref().is_some_and(|note| note.completes);
        self.line_idle_escape = note.is_some_and(|note| note.idle_escape);
        Some(line)
    }

    /// The line typed at the prompt as [`Pane::line_changed`] told it last,
    /// which the last frame shows.
    pub fn shown_line(&self) -> Option<&TypedLine> {
        self.line_told.as_ref()
    }

    /// Whether the shell of that line suggests lines of its own, as
    /// [`Pane::shell_suggests`] had it as the line came: of no lock of the
    /// terminal's, for each frame.
    pub fn shown_line_suggested(&self) -> bool {
        self.line_told.is_some() && self.line_suggested
    }

    /// Whether the shell of that line is the pane's own, which tells what
    /// completes a word of it, as zsh does by Lokyr's integration, as
    /// [`Pane::completion_place`] has it: of no lock either.
    pub fn shown_line_completed(&self) -> bool {
        self.line_told.is_some() && self.line_completed
    }

    /// Whether the shell of that line is the pane's own, in which Escape
    /// alone does nothing but wait for the key after it, as it notes, so
    /// that the app may take one: of no lock either.
    pub fn shown_line_idle_escape(&self) -> bool {
        self.line_told.is_some() && self.line_idle_escape
    }

    /// Whether the shell at the pane's prompt suggests lines of its own as
    /// one types, as fish does, as the pane's own shell noted itself.
    pub fn shell_suggests(&self) -> bool {
        self.shell_note().is_some_and(|note| suggests(&note))
    }

    /// What the pane's own shell noted of itself last.
    fn shell_note(&self) -> Option<Arc<terminal::ShellNote>> {
        self.session
            .as_ref()
            .and_then(|session| session.lock().shell_note())
    }

    /// Forgets the line that [`Pane::line_changed`] told, so that the next
    /// frame tells the one that shows, as a plugin that starts following
    /// the lines hears it.
    pub fn tell_line_again(&mut self) {
        self.line_seen = None;
        self.line_told = None;
    }

    /// The line typed at the prompt now, as [`Terminal::typed_line`] gives
    /// it; none while the pane hides what is typed, nor of a program's
    /// output that holds a prompt's marks.
    pub fn typed_line(&self) -> Option<TypedLine> {
        let line = self.session.as_ref()?.lock().typed_line()?;
        self.of_line(line)
    }

    /// `line` of its terminal, of the machine whose shell shows it; none of
    /// a program's output rather than a shell's, of a pane that hides what
    /// is typed, or of one whose program ended.
    fn of_line(&self, line: terminal::TypedLine) -> Option<TypedLine> {
        if self.ended.is_some() || self.hides_input() {
            return None;
        }
        Some(TypedLine {
            host: self.prompt_host(line.shell)?,
            before: line.before,
            after: line.after,
            suggested: line.suggested,
            below: line.below,
        })
    }

    /// The machine whose shell shows the prompt, a shell of `shell`: this
    /// one, `Some(None)`, of the pane's own shell; another, by its name,
    /// while the pane's foreground reaches it, as [`Pane::remote`] tells,
    /// or as tmux's pane told its folder there. None of a prompt that no
    /// shell is known to show, as of a file's output that holds its marks.
    fn prompt_host(&self, shell: PromptShell) -> Option<Option<String>> {
        if shell == PromptShell::Own {
            return Some(None);
        }
        if self.runs_elsewhere() {
            let told = self.session.as_ref()?.lock().working_directory().cloned();
            let away = told.filter(|told| !self.is_here(&told.host, &lokyr_pty::host_name()));
            return match away {
                Some(told) => Some(Some(told.host)),
                None => self.source_terminal.is_some().then_some(None),
            };
        }
        if let Some(remote) = self.remote() {
            return remote.names().next().map(|name| Some(name.to_owned()));
        }
        (shell == PromptShell::Untold && self.shell_in_front()).then_some(None)
    }

    /// The commands that the shell marked whose rows meet the rows
    /// numbered from `top` to before `bottom`, as
    /// [`Terminal::commands_meeting`] gives them.
    pub fn commands_meeting(&self, top: i64, bottom: i64) -> Vec<ShellCommand> {
        let Some(session) = &self.session else {
            return Vec::new();
        };
        let commands = session.lock().commands_meeting(top, bottom);
        let mut machine = Machine::of(&self.hosts);
        commands
            .into_iter()
            .map(|marks| shell_command(&marks, &mut machine))
            .collect()
    }

    /// The command of the id `command`, as [`Terminal::command`] gives it.
    pub fn shell_command(&self, command: u64) -> Option<ShellCommand> {
        self.session
            .as_ref()?
            .lock()
            .command(command)
            .map(|marks| shell_command(&marks, &mut Machine::of(&self.hosts)))
    }

    /// The command whose block holds the row numbered `row`, as
    /// [`Terminal::command_at`] gives it.
    pub fn command_at(&self, row: i64) -> Option<ShellCommand> {
        self.session
            .as_ref()?
            .lock()
            .command_at(row)
            .map(|marks| shell_command(&marks, &mut Machine::of(&self.hosts)))
    }

    /// The command line that the shell edits at its prompt, as
    /// [`Terminal::edited_command_line`] gives it, while a shell is in the
    /// terminal's foreground, as [`Pane::shell_in_front`] tells it: none of
    /// a program that it runs, whose output may hold a prompt's marks of
    /// its own, so that no line runs in it; none either for a pane whose
    /// program did not start or ended.
    pub fn edited_command_line(&self) -> Option<String> {
        let session = self.session.as_ref().filter(|_| self.ended.is_none())?;
        // The terminal's marks first, as the processes' look costs more.
        let edited = session.lock().edited_command_line()?;
        self.shell_in_front().then_some(edited)
    }

    /// The command line that a shell on another machine edits at its
    /// prompt, as the terminal's marks tell it, while the pane's
    /// foreground reaches that machine, as [`Pane::remote`] tells it: the
    /// host's own word, which no process of this machine confirms, so that
    /// a line typed of it is the user's ask's, of a text that the app
    /// fixed, never a plugin's.
    pub fn remote_edited_command_line(&self) -> Option<String> {
        self.remote()?;
        let session = self.session.as_ref().filter(|_| self.ended.is_none())?;
        session.lock().edited_command_line()
    }

    /// The command line of the command of the id `command`, as
    /// [`Terminal::command_line`] gives it.
    pub fn command_line(&self, command: u64) -> Option<String> {
        self.session.as_ref()?.lock().command_line(command)
    }

    /// Holds a cursor of a plugin's at the cell `at`, its column and its
    /// row's number, in place of the terminal's, or gives the terminal's
    /// back with `None`, as [`Terminal::hold_cursor`] does.
    pub fn hold_cursor(&self, at: Option<(u16, i64)>) {
        if let Some(session) = &self.session {
            session.lock().hold_cursor(at);
        }
    }

    /// The cell of the terminal's own cursor, as
    /// [`Terminal::cursor_cell`] gives it; none for a pane whose program
    /// did not start.
    pub fn cursor_cell(&self) -> Option<(u16, i64)> {
        Some(self.session.as_ref()?.lock().cursor_cell())
    }

    /// Lets the selection go.
    pub fn clear_selection(&self) {
        if let Some(session) = &self.session {
            self.touch_selection();
            session.lock().clear_selection();
        }
    }

    /// The text of the logical line that the row numbered `row` is in, as
    /// far as `reach` rows before it and after it, with each character's
    /// cell, as [`Terminal::line_text`] gives it.
    pub fn line_text(&self, row: i64, reach: usize) -> Option<(String, Vec<(u16, i64)>)> {
        self.session
            .as_ref()
            .and_then(|session| session.lock().line_text(row, reach))
    }

    /// The target of the OSC 8 link of the cell at `column` of the row
    /// numbered `row`, as [`Terminal::link_at`] gives it.
    pub fn link_at(&self, column: u16, row: i64) -> Option<String> {
        self.session
            .as_ref()
            .and_then(|session| session.lock().link_at(column, row))
    }

    /// The styles of the row numbered `row`, as runs, as
    /// [`Terminal::row_styles`] gives them.
    pub fn row_styles(&self, row: i64) -> Option<Vec<(u16, u16, Style)>> {
        self.session
            .as_ref()
            .and_then(|session| session.lock().row_styles(row))
    }

    /// The cells of the rows that the view shows, as
    /// [`Terminal::view_cells`] gives them; none without a terminal.
    pub fn view_cells(&self) -> Vec<RowCells> {
        self.session
            .as_ref()
            .map_or_default(|session| session.lock().view_cells())
    }

    /// The cells of `count` rows from the row numbered `first`, as
    /// [`Terminal::row_cells`] gives them; none without a terminal.
    pub fn row_cells(&self, first: i64, count: usize) -> Option<Vec<RowCells>> {
        self.session
            .as_ref()
            .and_then(|session| session.lock().row_cells(first, count))
    }

    /// The cells of the selection's rows, `most` at most, as
    /// [`Terminal::selection_cells`] gives them.
    pub fn selection_cells(&self, most: usize) -> Option<Vec<RowCells>> {
        self.session
            .as_ref()
            .and_then(|session| session.lock().selection_cells(most))
    }

    /// Whether the terminal holds the rows numbered `rows`, of its active
    /// screen.
    pub fn holds(&self, rows: &[i64]) -> bool {
        self.session.as_ref().is_some_and(|session| {
            let terminal = session.lock();
            rows.iter().all(|&row| terminal.line_text(row, 0).is_some())
        })
    }

    /// Decorates the cells from `from` to `to` with `look`, as the
    /// decoration `id`, as [`Terminal::decorate`] does; whether it took it.
    /// The next frame shows it.
    pub fn decorate(&self, id: u64, from: (u16, i64), to: (u16, i64), look: Look) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.lock().decorate(id, from, to, look))
    }

    /// Highlights each of `matches`, a decoration's id, a trigger's match
    /// and its look, under one lock of the terminal, and takes the
    /// decorations `gone` away; whether each took. A match of the primary
    /// screen while the program shows the alternate one takes too: it waits
    /// for the primary screen, and shows as it comes back.
    pub fn decorate_matches(
        &mut self,
        matches: &[(u64, &TriggerMatch, Look)],
        gone: &[u64],
    ) -> Vec<bool> {
        let Some(session) = &self.session else {
            return vec![false; matches.len()];
        };
        let waiting = &mut self.behind.highlights;
        if !gone.is_empty() {
            waiting.retain(|(id, ..)| !gone.contains(id));
        }
        let mut terminal = session.lock();
        for &id in gone {
            terminal.undecorate(id);
        }
        matches
            .iter()
            .map(|&(id, matched, look)| {
                Behind::holds(&terminal, waiting, (id, matched, look))
                    || highlight(&mut terminal, id, matched, look)
            })
            .collect()
    }

    /// Lays each of `marks`, a mark's id, a trigger's match and its color,
    /// in the gutter, as [`Pane::decorate_matches`] highlights them, and
    /// takes the marks `gone` away; whether each took.
    pub fn mark_matches(&mut self, marks: &[(u64, &TriggerMatch, Rgb)], gone: &[u64]) -> Vec<bool> {
        let Some(session) = &self.session else {
            return vec![false; marks.len()];
        };
        let waiting = &mut self.behind.marks;
        if !gone.is_empty() {
            waiting.retain(|(id, ..)| !gone.contains(id));
        }
        let mut terminal = session.lock();
        for &id in gone {
            terminal.unmark_gutter(id);
        }
        marks
            .iter()
            .map(|&(id, matched, color)| {
                Behind::holds(&terminal, waiting, (id, matched, color))
                    || mark(&mut terminal, id, matched, color)
            })
            .collect()
    }

    /// Takes the decoration `id` away, as [`Terminal::undecorate`] does.
    pub fn undecorate(&self, id: u64) {
        if let Some(session) = &self.session {
            session.lock().undecorate(id);
        }
    }

    /// Lays a mark of `color` in the gutter at the row numbered `row`, as
    /// the mark `id`, as [`Terminal::mark_gutter`] does; whether it took
    /// it. The next frame shows it.
    pub fn mark_gutter(&self, id: u64, row: i64, color: Rgb) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.lock().mark_gutter(id, row, color))
    }

    /// Takes the gutter's mark `id` away, as [`Terminal::unmark_gutter`]
    /// does.
    pub fn unmark_gutter(&self, id: u64) {
        if let Some(session) = &self.session {
            session.lock().unmark_gutter(id);
        }
    }

    /// A handle on the terminal for a thread of the host's, which reads
    /// it a part at a time, as [`Session::reader`] gives it; none for a
    /// pane whose program did not start.
    pub fn reader(&self) -> Option<Reader> {
        self.session.as_ref().map(Session::reader)
    }

    /// Annotates the selection's cells with `note`, as
    /// [`Terminal::annotate_selection`] does: its id, none where it took
    /// none. The next frame shows it.
    pub fn annotate_selection(&self, note: &str) -> Option<u64> {
        self.session.as_ref()?.lock().annotate_selection(note)
    }

    /// Whether the selection's text would take an annotation: of the
    /// primary screen, not all blank, of rows few enough, and over no
    /// other annotation.
    pub fn selection_annotatable(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.lock().selection_annotatable())
    }

    /// The annotation that holds the cell `at`, its column and its row's
    /// number, as [`Terminal::annotation_at`] finds it: its id, its note
    /// and the text that it annotates.
    pub fn annotation_at(&self, at: (u16, i64)) -> Option<(u64, String, String)> {
        let terminal = self.session.as_ref()?.lock();
        let id = terminal.annotation_at(at)?;
        Some((
            id,
            terminal.note(id)?.to_owned(),
            terminal.annotated_text(id)?.to_owned(),
        ))
    }

    /// The text that the annotation `id` annotates, if the pane keeps it.
    pub fn annotated_text(&self, id: u64) -> Option<String> {
        Some(self.session.as_ref()?.lock().annotated_text(id)?.to_owned())
    }

    /// The note of the annotation `id`, if the pane keeps it.
    pub fn note(&self, id: u64) -> Option<String> {
        Some(self.session.as_ref()?.lock().note(id)?.to_owned())
    }

    /// Gives the annotation `id` the note `note`, as [`Terminal::set_note`]
    /// does; whether the pane keeps it.
    pub fn set_note(&self, id: u64, note: &str) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.lock().set_note(id, note))
    }

    /// Takes the annotation `id` away; whether the pane kept it.
    pub fn unannotate(&self, id: u64) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.lock().unannotate(id))
    }

    /// Marks the cell `at`, its column and its row's number, as the one
    /// that a menu opened on, as [`Terminal::mark_cell`] does: the mark
    /// moves with its text.
    pub fn mark_cell(&self, at: (u16, i64)) {
        if let Some(session) = &self.session {
            session.lock().mark_cell(at);
        }
    }

    /// The cell that [`Pane::mark_cell`] marked, now, by its column and its
    /// row's number, as [`Terminal::marked_cell`] tells it.
    pub fn marked_cell(&self) -> Option<(u16, i64)> {
        self.session.as_ref()?.lock().marked_cell()
    }

    /// Lets the cell's mark go, if there is one.
    pub fn unmark_cell(&self) {
        if let Some(session) = &self.session {
            session.lock().unmark_cell();
        }
    }

    /// Tells the program that the pane gained or lost the focus, if it asked
    /// to learn of it (mode 1004), while it runs, but of a read-only pane.
    pub fn focus(&self, focused: bool) {
        if let Some(session) = self.writable().filter(|_| !self.kept) {
            session.focus(focused);
        }
    }

    /// The name of the program in the terminal's foreground, as `zsh` or
    /// `vim`, once the program runs.
    pub fn foreground_program(&self) -> Option<String> {
        let session = self.session.as_ref().filter(|_| self.ended.is_none())?;
        session.foreground_program()
    }

    /// Whether `program`, by its name, as [`Pane::foreground_program`] just
    /// told it, is at work there: any but a shell at its prompt, one that
    /// runs a script too, as `./build.sh`, whose name is its shell's; none
    /// of no name. A look at its arguments of a shell alone, a few
    /// microseconds.
    pub fn is_at_work(&self, program: &str) -> bool {
        if program.is_empty() {
            return false;
        }
        !is_shell(program)
            || self
                .session
                .as_ref()
                .filter(|_| self.ended.is_none())
                .is_some_and(Session::foreground_runs_script)
    }

    /// The process group in the terminal's foreground, once the program
    /// runs, and until it ends.
    pub fn foreground_group(&self) -> Option<u32> {
        let session = self.session.as_ref().filter(|_| self.ended.is_none())?;
        session.foreground_group()
    }

    /// The names that the programs in the terminal's foreground go by, as
    /// [`lokyr_session::Session::foreground_names`] gives them: none
    /// before the program runs, nor once it ended.
    pub fn foreground_names(&self) -> Vec<String> {
        self.session
            .as_ref()
            .filter(|_| self.ended.is_none())
            .map_or_default(Session::foreground_names)
    }

    /// The number of the terminal's device, as
    /// [`lokyr_session::Session::terminal_device`] gives it: none before
    /// the program runs, nor once it ended.
    pub fn terminal_device(&self) -> Option<u64> {
        let session = self.session.as_ref().filter(|_| self.ended.is_none())?;
        session.terminal_device()
    }

    /// The executable of the program in the terminal's foreground, by its
    /// path, as [`lokyr_session::Session::foreground_executable`] gives
    /// it: none before the program runs, nor once it ended.
    pub fn foreground_executable(&self) -> Option<PathBuf> {
        let session = self.session.as_ref().filter(|_| self.ended.is_none())?;
        session.foreground_executable()
    }

    /// The arguments of the program in the terminal's foreground, its name
    /// first, as [`lokyr_session::Session::foreground_arguments`] gives
    /// them: none before the program runs, nor once it ended.
    pub fn foreground_arguments(&self) -> Vec<String> {
        self.session
            .as_ref()
            .filter(|_| self.ended.is_none())
            .map_or_default(Session::foreground_arguments)
    }

    /// Whether a shell is in the terminal's foreground, whose line editor
    /// a click or a key over the command line's selection may move and a
    /// line run types to: every process of the foreground's group a shell,
    /// or `login` that starts one, by one of its names, and a shell among
    /// them. Not a program that a shell runs, whose output may hold
    /// prompts' marks of its own, as `cat` of a file or a remote shell over
    /// `ssh`, a script's too, whose shell stays in the group beside the
    /// program that it forked; nor tmux or screen, whose panes' prompts
    /// reach no terminal's marks; nor a process of no name that reads, nor
    /// a group that cannot be read.
    pub fn shell_in_front(&self) -> bool {
        let processes = self
            .session
            .as_ref()
            .filter(|_| self.ended.is_none())
            .map_or_default(Session::foreground_process_names);
        let shell = |name: &str| is_shell(name) && !matches!(name, "login" | "tmux" | "screen");
        let named = |names: &Vec<String>, what: &dyn Fn(&str) -> bool| {
            names.iter().any(|name| what(name.trim_start_matches('-')))
        };
        processes.iter().any(|names| named(names, &shell))
            && processes
                .iter()
                .all(|names| named(names, &|name| shell(name) || name == "login"))
    }

    /// Whether the terminal hides what is typed, as a password's prompt
    /// does, while the program runs: its PTY's, or, of a pane of tmux's on
    /// this Mac, the terminal of tmux's pane, as its device tells, looked
    /// at once until the pane's next output, a key or
    /// [`Pane::look_at_input_again`], as each look opens the device.
    pub fn hides_input(&self) -> bool {
        self.session
            .as_ref()
            .filter(|_| self.ended.is_none())
            .is_some_and(|session| session.hides_input() || self.source_hides_input())
    }

    /// Whether the terminal elsewhere hides what is typed, as its last look
    /// found, or a new look's.
    fn source_hides_input(&self) -> bool {
        let Some(device) = self.source_terminal.as_deref() else {
            return false;
        };
        match self.source_hides.load(Ordering::Relaxed) {
            SHOWN => false,
            HIDDEN => true,
            _ => {
                #[cfg(test)]
                self.source_looks.fetch_add(1, Ordering::Relaxed);
                let hides = lokyr_pty::terminal_hides_input(device);
                self.source_hides
                    .store(if hides { HIDDEN } else { SHOWN }, Ordering::Relaxed);
                hides
            }
        }
    }

    /// Forgets what the last look at the settings of the terminal that the
    /// pane's program runs in elsewhere found, as before a key, whose
    /// program may have changed them of no output, as `stty -echo` does.
    pub fn look_at_input_again(&self) {
        self.source_hides.store(UNLOOKED, Ordering::Relaxed);
    }

    /// Takes `device` as the terminal that its program runs in elsewhere,
    /// as [`Pane::hides_input`] reads it, or none.
    pub(super) fn set_source_terminal(&mut self, device: Option<PathBuf>) {
        if self.source_terminal != device {
            self.source_terminal = device;
            self.look_at_input_again();
        }
    }

    /// How many times the device of the terminal that its program runs in
    /// elsewhere was opened.
    #[cfg(test)]
    pub(super) fn source_looks(&self) -> usize {
        self.source_looks.load(Ordering::Relaxed)
    }

    /// The terminal that its program runs in elsewhere, as
    /// [`Pane::set_source_terminal`] took it.
    #[cfg(test)]
    pub(super) fn source_terminal(&self) -> Option<&std::path::Path> {
        self.source_terminal.as_deref()
    }

    /// How many bytes of output the pane's program has written since it
    /// started.
    pub fn output_bytes(&self) -> u64 {
        self.session.as_ref().map_or(0, Session::output_bytes)
    }

    /// The working directory of the program in the terminal's foreground,
    /// once the program runs.
    pub fn working_directory(&self) -> Option<PathBuf> {
        let session = self.session.as_ref().filter(|_| self.ended.is_none())?;
        session.foreground_directory()
    }

    /// Notes that `plugin`, by its name, opened it, a popup.
    pub fn set_opener(&mut self, plugin: &str) {
        self.opener = Some(plugin.to_owned());
    }

    /// The plugin that opened it, a popup, by its name, as its header names
    /// it first, so that no title of its program passes for Lokyr's own.
    pub fn opener(&self) -> Option<&str> {
        self.opener.as_deref()
    }

    /// Gives its header `title`, a text of the app's own, in place of its
    /// program's title and of its places: a pane of the app's that asks
    /// its user something tells what it is by nothing that the program in
    /// it, or the folder that it runs in, names.
    pub fn set_own_title(&mut self, title: &str) {
        self.own_title = Some(title.to_owned());
    }

    /// Its title as its header shows it: the one that the app gave it; or
    /// its program's; or, of `places`, its folder and the program in its
    /// foreground, as a tab without a title shows them, or its place on
    /// another machine, as [`RemotePlace::title`] names it; none without
    /// any.
    pub fn header_title(&self, places: bool) -> Option<String> {
        if let Some(own) = &self.own_title {
            return Some(own.clone());
        }
        if !self.title.is_empty() {
            return Some(self.title.clone());
        }
        if !places {
            return None;
        }
        let program = self.foreground_program().unwrap_or_default();
        if let Some(remote) = self.told_host(&lokyr_pty::host_name(), &program) {
            return Some(remote.title());
        }
        let directory = self.working_directory()?;
        let name = directory_name(&directory, std::env::home_dir().as_deref());
        Some(place_label(&name, &program))
    }

    /// Its title of its parts, as a plugin that reads the processes reads
    /// it: the name of the program in its foreground, the title that its
    /// program gave it, and its folder, the one that its shell told last of
    /// this machine, of OSC 7, the path that it named of no look at the
    /// disk, or else the one that the system tells its program works in;
    /// its home as `~`. Of its place on another machine, as
    /// [`Pane::told_host`] finds it, the folder's whole path there and the
    /// machine's name; of the `ssh` in its foreground, its destination's
    /// host as typed.
    pub fn label(&self) -> lokyr_plugin_sdk::host::PaneLabel {
        let program = self.foreground_program();
        let here = lokyr_pty::host_name();
        let title = (!self.title.is_empty()).then(|| self.title.clone());
        let ssh_host = self.ssh_destination().map(|destination| destination.host);
        if let Some(remote) = self.told_host(&here, program.as_deref().unwrap_or_default()) {
            return lokyr_plugin_sdk::host::PaneLabel {
                program,
                title,
                folder: Some(remote.path),
                host: Some(remote.host),
                ssh_host,
            };
        }
        let session = self.session.as_ref().filter(|_| self.ended.is_none());
        let told = session.and_then(|session| {
            let told = session.lock().working_directory().cloned()?;
            self.is_here(&told.host, &here)
                .then_some(told.path)
                .filter(|path| path.starts_with('/'))
        });
        let folder = told.or_else(|| {
            self.working_directory()
                .map(|path| path.to_string_lossy().into_owned())
        });
        let home = std::env::home_dir();
        let home = home.as_deref().and_then(std::path::Path::to_str);
        lokyr_plugin_sdk::host::PaneLabel {
            program,
            title,
            folder: folder.map(|folder| lokyr_plugin_sdk::host::folder_label(&folder, home)),
            host: None,
            ssh_host,
        }
    }

    /// Its title of its parts as [`Workspace::look_at_headers`] looked at it
    /// last, as [`Pane::label`] gives it: none of its parts before the
    /// first look, a look of the processes of no frame's.
    pub fn kept_label(&self) -> &lokyr_plugin_sdk::host::PaneLabel {
        &self.label
    }

    /// Its header's title as [`Workspace::look_at_headers`] looked at it
    /// last, as [`Pane::header_title`] gives it of its places: none before
    /// the first look, a look of the processes of no frame's.
    pub fn kept_header(&self) -> Option<&str> {
        self.header.as_deref()
    }

    /// Whether its shell marks its commands' starts, of OSC 133, as a shell
    /// of its integration does, once it marked one.
    pub fn tells_commands(&self) -> bool {
        self.commands_told
    }

    /// Whether a command that its shell marked runs, from its start's mark
    /// to its end's.
    pub fn runs_command(&self) -> bool {
        self.command_started.is_some()
    }

    /// The working directory that the terminal's output told last, by OSC
    /// 7, if it is of this machine, whose name is `host`, and a directory
    /// there. Any output may print it, a remote host's or a file's too: its
    /// shell's, or not.
    pub fn told_directory(&self, host: &str) -> Option<PathBuf> {
        let session = self.session.as_ref().filter(|_| self.ended.is_none())?;
        let told = session.lock().working_directory().cloned()?;
        if !self.is_here(&told.host, host) {
            return None;
        }
        Some(PathBuf::from(told.path)).filter(|path| path.is_dir())
    }

    /// Its place on another machine, as a shell there told it last, by OSC
    /// 7, while `program`, the one in its foreground, is not a shell: the
    /// machine's name and the folder's path there, of a remote shell's, as
    /// over `ssh`, which its title names, and whose paths are no files of
    /// this machine, whose name is `here`. None once a shell is in front
    /// again, as its remote session ended, though a shell of no
    /// integration tells no folder of its own after it; nor of no program
    /// that the system names.
    pub fn told_host(&self, here: &str, program: &str) -> Option<RemotePlace> {
        if program.is_empty() || is_shell(program) {
            return None;
        }
        let session = self.session.as_ref().filter(|_| self.ended.is_none())?;
        let told = session.lock().working_directory().cloned()?;
        if self.is_here(&told.host, here) || !told.path.starts_with('/') {
            return None;
        }
        Some(RemotePlace {
            host: told.host,
            path: told.path,
        })
    }

    /// Its remote host, of two names, none of either: the one that a shell
    /// on another machine told last, of OSC 7, while a program other than
    /// a shell runs here, as [`Pane::told_host`] finds it, and the
    /// destination of the `ssh` in its foreground as typed, as
    /// [`Pane::ssh`] keeps it. Through nested sessions they may name two
    /// machines: ssh's the first, the told one the last whose shell told
    /// its folder.
    pub fn remote(&self) -> Option<RemoteHost> {
        let program = self.foreground_program().unwrap_or_default();
        let told = self
            .told_host(&lokyr_pty::host_name(), &program)
            .map(|place| place.host);
        let ssh = self.ssh_destination();
        (told.is_some() || ssh.is_some()).then_some(RemoteHost { told, ssh })
    }

    /// The destination of the `ssh` in its foreground, as [`Pane::ssh`]
    /// keeps it, of its arguments as typed.
    pub fn ssh_destination(&self) -> Option<crate::ssh::Destination> {
        crate::ssh::destination(&self.ssh()?.args)
    }

    /// The directory that a pane opened from it starts in, or that its
    /// window keeps for it: the one that the program in its foreground
    /// works in, or, where that cannot be read, as another user's, as
    /// `sudo`'s, its shell's, as the system tells them, as through `ssh` the
    /// program's is the client's. Never one that its output told, by OSC
    /// 7, which any output may print, a remote host's or a file's too, as
    /// the new pane's programs would run in it; nor read on the main
    /// thread of a path that output named, which a volume that does not
    /// answer would hold.
    pub fn new_pane_directory(&self) -> Option<PathBuf> {
        let session = self.session.as_ref().filter(|_| self.ended.is_none())?;
        session
            .foreground_directory()
            .or_else(|| session.session_directory())
    }

    /// Selects the scrollback and the screen, whole.
    pub fn select_all(&self) {
        if let Some(session) = &self.session {
            session.lock().select_all();
            self.touch_selection();
            self.selections.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Clears the scrollback.
    pub fn clear_scrollback(&self) {
        if let Some(session) = &self.session {
            session.lock().clear_scrollback();
            self.touch_selection();
        }
    }

    /// Clears the scrollback, and the screen but the prompt that the cursor
    /// is in, which goes to the top.
    pub fn clear(&self) {
        if let Some(session) = &self.session {
            session.lock().clear_to_prompt();
            self.touch_selection();
        }
    }

    /// Sends `text` to the program as it is, as typed keys would, and
    /// brings the view back to the screen, but to a read-only pane's.
    pub fn send_text(&self, text: &str) {
        if let Some(session) = self.writable() {
            self.note_sent(Instant::now());
            session.send(text);
        }
    }

    /// Pastes `text`, bracketed when the program asks, without its control
    /// characters but tab and the line breaks, but into a read-only pane.
    pub fn paste(&self, text: &str) {
        if let Some(session) = self.writable() {
            self.note_sent(Instant::now());
            session.paste(text);
        }
    }

    /// Notes that a paste, or a text of a command's, goes to the program at
    /// `at`, which [`Pane::sent_unseen`] tells.
    pub fn note_sent(&self, at: Instant) {
        let slices = self.session.as_ref().map_or(0, Session::slices);
        *lock(&self.sent_unseen) = Some(Sent { slices, at });
    }

    /// When the last paste, or text of a command's, went to the program, if
    /// no frame showed the output that came after it yet: the line typed at
    /// the prompt may be another than the one that shows. It may stay so, as
    /// of a key that the program prints nothing for.
    pub fn sent_unseen(&self) -> Option<Instant> {
        lock(&self.sent_unseen).as_ref().map(|sent| sent.at)
    }

    /// The marks of the searches' matches that the view shows, along the
    /// rows that the terminal holds, parted into `slots` runs, as
    /// [`Terminal::match_marks`] tells them.
    pub fn match_marks(&self, slots: usize) -> Vec<(usize, bool)> {
        self.session
            .as_ref()
            .map_or_else(Vec::new, |session| session.lock().match_marks(slots))
    }

    /// Scrolls the view, through the scrollback.
    pub fn scroll(&self, scroll: Scroll) {
        if let Some(session) = &self.session {
            session.scroll(scroll);
        }
    }

    /// Scrolls the view by `rows`, up into the scrollback where positive,
    /// of a share of a row too, as a trackpad's points scroll it: whole
    /// rows move the view, and the rest is the share of a row that the
    /// next snapshot shows the view scrolled past its first row, of the row
    /// past its last, [`Snapshot::fraction`]; the view's reads and its
    /// event of whole rows, as [`Pane::viewport`] tells.
    pub fn scroll_by(&self, rows: f64) {
        if let Some(session) = &self.session {
            session.scroll_by(rows);
        }
    }

    /// Scrolls the view so that its first row is the row numbered
    /// `place`'s whole part, and the share of a row past it the rest, as a
    /// scroll bar's knob dragged by pixels or a wheel's glide puts it, as
    /// [`Terminal::scroll_viewport_to`] does.
    pub fn scroll_to(&self, place: f64) {
        if let Some(session) = &self.session {
            session.scroll_to(place);
        }
    }

    /// Lets the view's share of a row go, its rows where they are, as
    /// scrolling by pixels turns off.
    pub fn drop_fraction(&self) {
        if let Some(session) = &self.session {
            session.drop_fraction();
        }
    }

    /// Where the view is now while it is above the screen, which only a
    /// scroll moves while output comes: its rows' origin and its share of a
    /// row; none at the screen, where output moves the view, and for a pane
    /// whose program did not start.
    pub fn scrolled_place(&self) -> Option<(Origin, f32)> {
        self.session.as_ref()?.scrolled_place()
    }

    /// The numbers of the oldest row, the scrollback's first, and of the
    /// screen's first row, between which the view scrolls, as output has
    /// them now; none for a pane whose program did not start.
    pub fn row_ends(&self) -> Option<(i64, i64)> {
        Some(self.session.as_ref()?.row_ends())
    }

    /// Whether the program's output brings the view back to the screen.
    pub fn scroll_on_output(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.lock().scroll_on_output())
    }

    /// Sets whether the program's output brings the view back to the
    /// screen.
    pub fn set_scroll_on_output(&self, scroll: bool) {
        if let Some(session) = &self.session {
            session.lock().set_scroll_on_output(scroll);
        }
    }

    /// Sets whether the program's reads of the clipboard come as events,
    /// for the embedder to answer, or get no reply.
    pub fn set_clipboard_reads(&self, reads: bool) {
        if let Some(session) = &self.session {
            session.lock().set_clipboard_reads(reads);
        }
    }

    /// Answers the program's read of the clipboard, `request`, with
    /// `text`, what the clipboard holds.
    pub fn reply_clipboard(&self, request: ClipboardRequest, text: &str) {
        if let Some(session) = &self.session {
            session.reply_clipboard(request, text.as_bytes());
        }
    }

    /// Sets the width tables of the text to come, and whether East Asian
    /// Ambiguous characters take two cells.
    pub fn set_width_tables(&self, tables: Tables, ambiguous_wide: bool) {
        if let Some(session) = &self.session {
            session.lock().set_width_tables(tables, ambiguous_wide);
        }
    }

    /// Sets the normal form of the text to come.
    pub fn set_normalization(&self, normalization: Normalization) {
        if let Some(session) = &self.session {
            session.lock().set_normalization(normalization);
        }
    }

    /// Sets the bytes that the scrollback may take, which its oldest rows
    /// give back as they pass them.
    pub fn set_scrollback_limit(&self, limit: usize) {
        if let Some(session) = &self.session {
            session.lock().set_scrollback_limit(limit);
        }
    }

    /// Gives the terminal the theme's `colors`.
    pub fn set_colors(&self, colors: &Colors) {
        if let Some(session) = &self.session {
            session.set_default_colors(colors.clone());
        }
    }

    /// Gives the terminal the theme's `colors` where its own are others,
    /// as of a closed tab's pane given back after the appearance or the
    /// theme changed; the colors that its program set stay otherwise.
    pub fn renew_colors(&self, colors: &Colors) {
        if let Some(session) = &self.session
            && session.lock().default_colors() != colors
        {
            session.set_default_colors(colors.clone());
        }
    }

    /// What the window does, as `close` says, once the program has ended:
    /// `None` while it runs, once the pane keeps its screen, and while its
    /// status is still to come, for [`EXIT_WAIT`] after its output ended.
    /// The line that a kept screen shows is in `texts`.
    pub fn exited(&mut self, close: CloseOnExit, now: Instant, texts: &Texts) -> Option<Exited> {
        self.ended_as(
            |exit| match close {
                CloseOnExit::Always => true,
                CloseOnExit::Never => false,
                CloseOnExit::Clean => exit.is_some_and(Exit::success),
            },
            now,
            texts,
        )
    }

    /// What a popup does once its command has ended, as
    /// [`Pane::exited`] tells it: it closes as the command exits with 0 or
    /// an interrupt ends it, as Control-C, and keeps its screen otherwise,
    /// with the line of how the command ended, until a key closes it.
    pub fn popup_exited(&mut self, now: Instant, texts: &Texts) -> Option<Exited> {
        self.ended_as(
            |exit| exit.is_some_and(|exit| exit.success() || exit.interrupted()),
            now,
            texts,
        )
    }

    /// What the window does once the program has ended, `closes` of its
    /// status telling whether it closes, as [`Pane::exited`] tells it.
    fn ended_as(
        &mut self,
        closes: impl FnOnce(Option<Exit>) -> bool,
        now: Instant,
        texts: &Texts,
    ) -> Option<Exited> {
        if self.kept {
            return None;
        }
        let session = self.session.as_mut()?;
        if !session.has_ended() {
            return None;
        }
        let since = *self.ended.get_or_insert(now);
        let exit = match session.exit() {
            Ok(Some(exit)) => Some(exit),
            // A source tells its status with its end, or never.
            Ok(None) if now < since + EXIT_WAIT && session.has_pty() => return None,
            Ok(None) => None,
            Err(error) => {
                eprintln!("lokyr: the program's status cannot be read: {error}");
                None
            }
        };
        let told = session.lock().command_status();
        let exit = status(exit, told, self.through_login);
        self.exit = exit;
        if closes(exit) {
            return Some(Exited::Close);
        }
        self.kept = true;
        let ended = match exit {
            Some(Exit::Code(code)) => {
                texts.text_with("program-exited", &[("code", Arg::Number(code.into()))])
            }
            Some(Exit::Signal(signal)) => texts.text_with(
                "program-signalled",
                &[("signal", Arg::Number(signal.into()))],
            ),
            None => texts.text("program-ended"),
        };
        // The character sets back to ASCII, insert mode off and autowrap on,
        // which a program that ended may have left otherwise, so that the
        // line reads as it is written.
        let line = format!("\x1b(B\x1b)B\x0f\x1b[4l\x1b[?7h\r\n\x1b[0;2m[{ended}]\x1b[0m");
        Parser::new().advance(&mut *session.lock(), line.as_bytes());
        Some(Exited::Keep)
    }

    /// The program's status, once it ended and [`Pane::exited`] read it:
    /// none while it runs, or of a status that it cannot tell.
    pub fn exit_status(&self) -> Option<Exit> {
        self.exit
    }

    /// Whether the pane waits for the status of a program whose output
    /// ended.
    pub fn is_waiting(&self) -> bool {
        self.ended.is_some() && !self.kept
    }

    /// Whether the program shows the alternate screen.
    pub fn is_alternate_screen(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.lock().is_alternate_screen())
    }

    /// The keymap's contexts that the pane holds, as a binding's `when`
    /// names them: `pane.read-only` while it is read-only,
    /// `alternate-screen` while its program shows a screen of its own, and
    /// `selection` while it has a selection. As the last frame showed them,
    /// without the lock; as the terminal has them now, once the app changed
    /// the selection since.
    pub fn contexts(&self) -> Vec<&'static str> {
        let mut names = Vec::new();
        if self.read_only {
            names.push("pane.read-only");
        }
        let Some(session) = &self.session else {
            return names;
        };
        let (alternate, selection) = if self.selection_touched.load(Ordering::Relaxed) {
            let mut terminal = session.lock();
            (
                terminal.is_alternate_screen(),
                terminal.selection().is_some(),
            )
        } else {
            (
                self.snapshot.alternate_screen(),
                self.snapshot.selection().is_some(),
            )
        };
        if alternate {
            names.push("alternate-screen");
        }
        if selection {
            names.push("selection");
        }
        names
    }

    /// Whether its program started: a pane whose program could not start
    /// shows why, and never tells an exit.
    pub fn started(&self) -> bool {
        self.session.is_some()
    }

    /// Whether the pane keeps the screen of a program that ended.
    pub fn is_kept(&self) -> bool {
        self.kept
    }

    /// Whether it is left out of its window's broadcast of the typed input.
    pub fn broadcast_left(&self) -> bool {
        self.broadcast_left
    }

    /// Whether it is read-only: its program takes no input, as
    /// [`Workspace::set_read_only`](super::Workspace::set_read_only) has it.
    pub fn read_only(&self) -> bool {
        self.read_only
    }

    /// Its gateway to tmux, while its program runs tmux's control mode, as
    /// the workspace last took what its session told: its program takes
    /// none of the keys, which tmux would read as its commands.
    pub fn gateway(&self) -> Option<&Gateway> {
        self.gateway.as_ref()
    }

    /// The tmux session that its control mode attached, its name and the
    /// path of its server's socket as tmux told it, for a start to attach
    /// it again: of this machine's tmux alone, which runs in its foreground
    /// itself; none of one over `ssh` or another program, nor of one that
    /// detaches, that Lokyr ended the control mode of, or of a version
    /// that it refuses.
    pub fn tmux_to_attach(&self) -> Option<(&str, Option<&str>)> {
        let gateway = self.gateway()?;
        let attached = gateway.takes() && !gateway.detaching() && !gateway.ended_here();
        let session = gateway.session().filter(|_| attached)?;
        let here = self.foreground_names().iter().any(|name| name == "tmux");
        here.then(|| (session, gateway.socket()))
    }

    /// Has the end of its control mode under way show `line` in its
    /// terminal, as [`Session::set_control_end_line`] does.
    pub fn set_control_end_line(&self, line: Option<String>) {
        if let Some(session) = &self.session {
            session.set_control_end_line(line);
        }
    }

    /// Turns tmux's integration off for the control mode that starts, one
    /// that waits for tmux's version: nothing of tmux's shows from then on,
    /// and [`Pane::detach_tmux`] detaches its client. Whether it did; a
    /// control mode whose version came keeps its windows.
    pub fn turn_tmux_off(&mut self) -> bool {
        self.gateway.as_mut().is_some_and(Gateway::turn_off)
    }

    /// Asks tmux to detach its client, in the control mode under way, the
    /// session's programs running on in tmux; tmux's `%exit` ends the
    /// control mode. Whether one was under way.
    pub fn detach_tmux(&mut self) -> bool {
        let Some(gateway) = &mut self.gateway else {
            return false;
        };
        let sent = self
            .session
            .as_ref()
            .and_then(|session| session.send_tmux(&lokyr_tmux::Command::detach_client()))
            .is_some();
        if sent {
            gateway.detach();
        }
        sent
    }

    /// Sends tmux `command` in its control mode under way, its gateway
    /// keeping `promise`, what the command's reply gives, if it holds
    /// one: whether it went.
    pub(super) fn send_tmux(
        &mut self,
        command: &lokyr_tmux::Command,
        promise: Option<Promise>,
    ) -> bool {
        let Some(gateway) = &mut self.gateway else {
            return false;
        };
        let Some(tag) = self
            .session
            .as_ref()
            .and_then(|session| session.send_tmux(command))
        else {
            return false;
        };
        if let Some(promise) = promise {
            gateway.promise(tag, promise);
        }
        true
    }

    /// Has its terminal take the sizes that its source tells between its
    /// output, as a pane of tmux's does: its grid places it alone from
    /// now, resizing its terminal no more, nor telling its program.
    pub(super) fn take_sizes_of_source(&mut self) {
        self.sized_by_source = true;
    }

    /// Tells tmux, in its control mode under way, that its client has
    /// `size`, its columns and its rows, for its `window`, at the pace of
    /// [`RESIZE_PACE`], as [`Pane::pace`] tells them: when to tell it, if
    /// it waits.
    pub(super) fn tell_tmux_size(
        &mut self,
        window: lokyr_tmux::WindowId,
        size: (u16, u16),
        now: Instant,
    ) -> Option<Instant> {
        let session = self.session.as_ref();
        self.gateway
            .as_mut()?
            .tell_size(window, size, now, &mut |command| {
                session.and_then(|session| session.send_tmux(command))
            })
    }

    /// Takes `events` of its control mode into its gateway, as
    /// [`gateway::take`] does, of its session's commands to tmux: the
    /// panes that tmux kept before the session attached captured, as
    /// [`Session::capture_tmux_pane`] does, as the first listing tells
    /// them, and those that tmux paused going on, as
    /// [`Session::continue_tmux_pane`] has them; the window of tmux's tabs
    /// kept, as its control mode ends, for
    /// [`Pane::take_ended_tmux_window`].
    pub(super) fn take_control(&mut self, events: &[ControlEvent]) -> bool {
        let shown = self.tmux_window();
        let session = self.session.as_ref();
        let changed = super::gateway::take(
            &mut self.gateway,
            &mut |command| session.and_then(|session| session.send_tmux(command)),
            events,
        );
        if let Some(window) = shown
            && events.contains(&ControlEvent::Ended)
        {
            self.ended_tmux = Some(window);
        }
        if let (Some(gateway), Some(session)) = (&mut self.gateway, session) {
            for (pane, columns) in gateway.take_captures() {
                session.capture_tmux_pane(pane, columns);
            }
            for (pane, columns) in gateway.take_paused() {
                session.continue_tmux_pane(pane, columns);
            }
        }
        changed
    }

    /// The window of tmux's tabs that this pane shows as their gateway, if
    /// it shows some.
    pub(super) fn tmux_window(&self) -> Option<WindowId> {
        self.gateway
            .as_ref()
            .and_then(|gateway| gateway.shown.window)
    }

    /// The window of tmux's tabs that its gateway showed, once, as its
    /// control mode ended: tmux's session goes on without it.
    pub(super) fn take_ended_tmux_window(&mut self) -> Option<WindowId> {
        self.ended_tmux.take()
    }

    /// What writes the input of tmux's `pane` in its control mode under
    /// way, as [`Session::tmux_input`] gives it.
    pub(super) fn tmux_input(&self, pane: lokyr_tmux::PaneId) -> Option<TmuxInput> {
        self.session.as_ref()?.tmux_input(pane)
    }

    /// Routes tmux's `pane`'s output to `source`, as
    /// [`Session::route_tmux_pane`] does.
    pub(super) fn route_tmux_pane(&self, pane: lokyr_tmux::PaneId, source: Source) {
        if let Some(session) = &self.session {
            session.route_tmux_pane(pane, source);
        }
    }

    /// Routes tmux's `pane`'s output nowhere, as
    /// [`Session::unroute_tmux_pane`] does.
    pub(super) fn unroute_tmux_pane(&self, pane: lokyr_tmux::PaneId) {
        if let Some(session) = &self.session {
            session.unroute_tmux_pane(pane);
        }
    }

    /// Ends the control mode under way of Lokyr's side, as
    /// [`Session::end_control_mode`] does, tmux's client running on in the
    /// program: whether one was under way.
    pub fn end_control_mode(&mut self) -> bool {
        let Some(gateway) = &mut self.gateway else {
            return false;
        };
        let ended = self.session.as_ref().is_some_and(Session::end_control_mode);
        if ended {
            gateway.end_here();
        }
        ended
    }

    /// The pane read-only, of `read_only`, as a kept window or a layout
    /// opens it, before the workspace holds it.
    #[must_use]
    pub fn kept_read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// The status that its program tells of its session, OSC 21337's, if
    /// it tells one.
    pub fn session_status(&self) -> Option<&terminal::SessionStatus> {
        self.session_status.as_ref()
    }

    /// Forgets the status that its program told of its session, as the
    /// program left: whether it told one.
    pub(super) fn forget_session_status(&mut self) -> bool {
        if let Some(mut terminal) = self.terminal() {
            terminal.clear_session_status();
        }
        self.session_status.take().is_some()
    }

    /// The progress that its program tells last, OSC 9;4's, if it tells
    /// one, or of none, its status's of OSC 7501.
    pub fn progress(&self) -> Option<terminal::Progress> {
        self.progress
            .or_else(|| self.agent.as_ref().and_then(Agent::progress))
    }

    /// What closing the pane would end, by its name, as `vim`, or empty
    /// when its name cannot be read: the first process of its terminal, the
    /// foreground's first, that is no shell, nor tmux or screen, whose
    /// sessions outlive the window. A job that the shell runs counts,
    /// stopped or in the background too, a program that started a shell, as
    /// vim's `:sh`, and a script that a shell runs in the foreground, by the
    /// script's name, as `build.sh`, between its programs or as it waits for
    /// an answer. `None` at a shell's prompt without a job,
    /// once the program ended, or of a program that runs elsewhere, of a
    /// source, which the pane's closing does not end.
    pub fn running(&self) -> Option<String> {
        let session = self.session.as_ref().filter(|_| self.ended.is_none())?;
        if session.has_ended() || !session.has_pty() {
            return None;
        }
        let programs = session.programs();
        if programs.is_empty() {
            // Without a list of the processes, the foreground tells.
            return match session.foreground_program() {
                Some(name) if is_shell(&name) => None,
                Some(name) => Some(name),
                None => Some(String::new()),
            };
        }
        programs
            .into_iter()
            .find(|name| !is_shell(name))
            .or_else(|| {
                // The last name of the group's first process: its script's,
                // or its own.
                let script = session.foreground_runs_script();
                let names = script.then(|| session.foreground_process_names());
                names.map(|names| {
                    let first = names.into_iter().next().unwrap_or_default();
                    first.into_iter().next_back().unwrap_or_default()
                })
            })
    }
}

/// Whether the shell of `note` suggests lines of its own as one types, as
/// fish does.
fn suggests(note: &terminal::ShellNote) -> bool {
    note.shell == "fish"
}

/// Whether `program`, by its name, is a shell at its prompt, or tmux or
/// screen, whose sessions go on without the pane, as a login shell's `-`
/// leaves it: the programs that closing a pane does not ask about.
pub fn is_shell(program: &str) -> bool {
    lokyr_pty::is_shell(program)
}

/// Whether `program` starts through `login`, whose own status tells
/// nothing, as the login shell does, a command too.
fn through_login(program: &Program) -> bool {
    matches!(
        program,
        Program::LoginShell | Program::LoginCommand { .. } | Program::LoginProgram { .. }
    )
}

/// The status of a program that ended: its own, which `exit` gives; or, for
/// the login shell that `login` starts, whose own status is `login`'s, the
/// one that the shell's wrapper `told` through the terminal, past 128 for a
/// signal, as shells give it.
fn status(exit: Option<Exit>, told: Option<i32>, through_login: bool) -> Option<Exit> {
    match told {
        Some(code) if through_login && code > 128 => Some(Exit::Signal(code - 128)),
        Some(code) if through_login => Some(Exit::Code(code)),
        _ => exit,
    }
}

/// What parts a title's parts.
pub const TITLE_DASH: &str = " — ";

/// A place of its folder's `name` and its `program`, as a window's title
/// and a pane's header have them: `src — vim`, the folder's alone of no
/// program or of one of its name.
pub fn place_label(name: &str, program: &str) -> String {
    if program.is_empty() || program == name {
        name.to_owned()
    } else {
        format!("{name}{TITLE_DASH}{program}")
    }
}

/// A pane's remote host, as [`Pane::remote`] finds it: the names that a
/// profile of a host matches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteHost {
    /// The machine's name as a shell there told it last, of OSC 7, as
    /// [`Pane::told_host`] finds it.
    pub told: Option<String>,
    /// The destination of the `ssh` in its foreground, as typed: an alias
    /// of ssh's config as it is, its user apart.
    pub ssh: Option<crate::ssh::Destination>,
}

impl RemoteHost {
    /// Its names, the told one first, then ssh's where it is another, of
    /// any case.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        let told = self.told.as_deref();
        let ssh = self
            .ssh
            .as_ref()
            .map(|destination| destination.host.as_str())
            .filter(|host| !told.is_some_and(|told| told.eq_ignore_ascii_case(host)));
        told.into_iter().chain(ssh)
    }
}

/// A pane's place on another machine, as [`Pane::told_host`] finds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemotePlace {
    /// The machine's name, as its shell told it.
    pub host: String,
    /// The folder's path there, from `/`.
    pub path: String,
}

impl RemotePlace {
    /// Its title, as a tab, a header and a window name it of no title of
    /// their program's: the machine's name and the folder's last part,
    /// `box: src`, or `/` of the root, of no program after them, as the
    /// one in the foreground here is the session's own, as `ssh`.
    pub fn title(&self) -> String {
        let name = directory_name(std::path::Path::new(&self.path), None);
        format!("{}: {name}", self.host)
    }
}

/// A title's name of `directory`: its last part, `~` for `home`, and `/`
/// for the root.
pub fn directory_name(directory: &std::path::Path, home: Option<&std::path::Path>) -> String {
    if Some(directory) == home {
        return "~".to_owned();
    }
    directory.file_name().map_or_else(
        || "/".to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// A command's marks, as the plugins read them.
fn shell_command(
    marks: &lokyr_vt_core::terminal::CommandMarks,
    machine: &mut Machine<'_>,
) -> ShellCommand {
    let millis = |time: std::time::SystemTime| {
        time.duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| {
                u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
            })
    };
    let (folder, host) = match marks.folder.as_deref() {
        Some(told) => {
            let other = !told.host.is_empty() && !machine.is_local(&told.host);
            (Some(told.path.clone()), other.then(|| told.host.clone()))
        }
        None => (None, None),
    };
    ShellCommand {
        id: marks.id,
        prompt: marks.prompt,
        input: marks.input,
        output: marks.output,
        end: marks.end,
        status: marks.status,
        started: marks.started.map(millis),
        ended: marks.ended.map(millis),
        folder,
        remote: marks.foreign || host.is_some(),
        host,
    }
}

/// This machine's name, read once a read of commands needs it, as a
/// folder of a host's name tells it, and the ones that a pane kept, as
/// [`Pane::saw_host`] keeps them.
struct Machine<'a> {
    name: Option<String>,
    hosts: &'a [String],
}

impl<'a> Machine<'a> {
    /// This machine, of the names that a pane kept.
    fn of(hosts: &'a [String]) -> Self {
        Self { name: None, hosts }
    }

    /// Whether `host`, as a shell told it of its folder, is this machine.
    fn is_local(&mut self, host: &str) -> bool {
        let name = self.name.get_or_insert_with(lokyr_pty::host_name);
        lokyr_plugin_sdk::host::is_local_host(host, name)
            || self
                .hosts
                .iter()
                .any(|name| lokyr_plugin_sdk::host::is_local_host(host, name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::l10n::KERNEL;

    #[test]
    fn a_program_starts_in_the_app_s_environment() {
        let environment = Environment {
            variables: vec![("EDITOR".to_owned(), "vim".to_owned())],
            resources: Some("/Applications/Lokyr.app/Contents/Resources".into()),
            locale: "it_CH.UTF-8".to_owned(),
            terminfo: Some("/Applications/Lokyr.app/Contents/Resources/terminfo".into()),
            binaries: Some("/Applications/Lokyr.app/Contents/MacOS".into()),
            directory: Some("/tmp".into()),
            version: "1.2.3-20261101".to_owned(),
            shell_integration: Some(
                "/Applications/Lokyr.app/Contents/Resources/shell-integration".into(),
            ),
            shell_suggestions: Some("/state/rest".into()),
            shell_completions: Some("/tmp/lokyr/zsh".into()),
            restored: None,
        };
        let grid = Grid {
            columns: 80,
            rows: 24,
            cell_width: 8,
            cell_height: 16,
        };
        let options = pty_options(&Program::LoginShell, &environment, "xterm-lokyr", grid);
        assert_eq!(options.resources_dir, environment.resources);
        assert_eq!(options.fallback_locale, "it_CH.UTF-8");
        assert_eq!(options.term, "xterm-lokyr");
        assert_eq!(options.terminfo_dir, environment.terminfo);
        assert_eq!(options.binaries_dir, environment.binaries);
        assert_eq!(options.working_directory, environment.directory);
        assert_eq!(options.version, "1.2.3-20261101");
        assert_eq!(options.env, [("EDITOR".into(), "vim".into())]);
        assert_eq!(options.shell_integration, environment.shell_integration);
        assert_eq!(options.shell_suggestions, environment.shell_suggestions);
        assert_eq!(options.shell_completions, environment.shell_completions);
        assert_eq!(Settings::default().term, "xterm-256color");
        assert_eq!(options.size, grid.size());
    }

    #[test]
    fn the_login_shell_s_status_is_the_one_that_it_told() {
        // `login`'s 0, and what the wrapper told.
        let login = Some(Exit::Code(0));
        assert_eq!(status(login, Some(3), true), Some(Exit::Code(3)));
        assert_eq!(status(login, Some(137), true), Some(Exit::Signal(9)));
        assert_eq!(status(login, None, true), login);
        // Another program's status is its own, whatever a shell in it told.
        let own = Some(Exit::Code(2));
        assert_eq!(status(own, Some(0), false), own);
        assert!(through_login(&Program::LoginShell));
        assert!(through_login(&Program::LoginCommand {
            command: "exec man -- ls".into()
        }));
        assert!(through_login(&Program::LoginProgram {
            program: "/bin/echo".into(),
            args: vec!["it".into()],
        }));
        assert!(!through_login(&Program::command("/bin/sh", ["-c", "true"])));
    }

    /// The rows of `pane`'s screen, once its output reaches it.
    fn rows(pane: &mut Pane) -> Vec<String> {
        pane.update();
        let snapshot = pane.snapshot();
        (0..snapshot.rows())
            .map(|row| {
                let line = snapshot.line(row);
                let text: String = line
                    .cells()
                    .iter()
                    .map(|cell| match cell.content() {
                        lokyr_vt_core::page::Content::Char(c) if c != '\0' => c,
                        _ => ' ',
                    })
                    .collect();
                text.trim_end().to_owned()
            })
            .collect()
    }

    /// The slices of output that `pane`'s session parsed.
    fn pane_slices(pane: &Pane) -> u64 {
        pane.session.as_ref().map_or(0, Session::slices)
    }

    /// Waits until `pane`'s screen has `count` rows of `text`, for a few
    /// seconds at most.
    fn wait_for(pane: &mut Pane, text: &str, count: usize) {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let rows = rows(pane);
            if rows.iter().filter(|row| *row == text).count() >= count {
                return;
            }
            assert!(Instant::now() < deadline, "{count} of {text:?}: {rows:?}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn a_pane_of_a_source_shows_its_output_and_gives_its_input_and_sizes() {
        let grid = |columns| Grid {
            columns,
            rows: 24,
            cell_width: 8,
            cell_height: 16,
        };
        let (input, written) = std::sync::mpsc::channel::<Vec<u8>>();
        let (sizes, told) = std::sync::mpsc::channel();
        let sizes = std::sync::Mutex::new(sizes);
        struct Sink(std::sync::mpsc::Sender<Vec<u8>>);
        impl std::io::Write for Sink {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                let _ = self.0.send(bytes.to_vec());
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let texts = Texts::new("en", &KERNEL);
        let (mut pane, source) = Pane::of_source(
            PaneId::new(),
            &Environment::default(),
            &Settings::default(),
            grid(80),
            &Colors::default(),
            &texts,
            Sink(input),
            move |size| {
                let _ = sizes.lock().unwrap().send(size);
            },
            || {},
        );
        let source = source.expect("the source");
        assert!(source.push(b"ready\r\n"));
        wait_for(&mut pane, "ready", 1);
        // Closing it ends nothing here.
        assert_eq!(pane.running(), None);
        pane.paste("typed");
        let wait = Duration::from_secs(10);
        assert_eq!(written.recv_timeout(wait).unwrap(), b"typed");
        assert_eq!(pane.resize(grid(90), Instant::now()), None);
        assert_eq!(told.recv_timeout(wait).unwrap(), grid(90).size());
        // Its end tells its status at once, of none.
        source.end(None);
        let start = Instant::now();
        while !pane.session.as_ref().is_some_and(Session::has_ended) {
            assert!(start.elapsed() < wait, "no end came");
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(
            pane.exited(CloseOnExit::Clean, Instant::now(), &texts),
            Some(Exited::Keep)
        );
        assert_eq!(pane.exit_status(), None);
        wait_for(&mut pane, "[the program ended; a key closes the pane]", 1);
    }

    /// A pane of no program, whose terminal the test writes to.
    fn pane_of_no_program(columns: u16) -> Pane {
        Pane::of_source(
            PaneId::new(),
            &Environment::default(),
            &Settings::default(),
            Grid {
                columns,
                rows: 8,
                cell_width: 8,
                cell_height: 16,
            },
            &Colors::default(),
            &Texts::new("en", &KERNEL),
            std::io::sink(),
            |_| {},
            || {},
        )
        .0
    }

    #[test]
    fn a_match_that_came_behind_the_alternate_screen_shows_as_the_primary_comes_back() {
        let mut pane = pane_of_no_program(20);
        let write = |pane: &Pane, text: &str| {
            Parser::new().advance(&mut *pane.terminal().unwrap(), text.as_bytes());
        };
        // The ids of the highlights and of the marks that the terminal has.
        let drawn = |pane: &Pane| {
            let terminal = pane.terminal().unwrap();
            let mut highlights = terminal.decorations();
            highlights.sort_unstable();
            let mut marks = terminal.gutter_marks();
            marks.sort_unstable();
            (highlights, marks)
        };
        write(&pane, "error one\r\nerror two\r\nerror six\r\n");
        let origin = pane.origin().unwrap();
        let error = |row: i64, alternate: bool| TriggerMatch {
            trigger: 0,
            epoch: origin.epoch,
            alternate,
            start: (0, row),
            end: (4, row),
            groups: vec![Some("one".to_owned())],
            line: "error one".to_owned(),
            text: "error".to_owned(),
        };
        let matches = [0, 1, 2].map(|row| error(origin.top + row, false));
        let color = Rgb { r: 200, g: 0, b: 0 };
        let look = Look {
            background: Some(color),
            ..Look::default()
        };
        // Found before the program shows its own screen, drawn after: none
        // on that screen, whose rows have the same numbers maybe.
        write(&pane, "\x1b[?1049h\x1b[Herror of its own");
        let took = pane.decorate_matches(&[(1, &matches[0], look), (2, &matches[1], look)], &[]);
        assert_eq!(took, [true, true]);
        assert_eq!(pane.mark_matches(&[(3, &matches[0], color)], &[]), [true]);
        assert_eq!(pane.mark_matches(&[(4, &matches[1], color)], &[]), [true]);
        pane.update();
        assert_eq!(drawn(&pane), (vec![], vec![]));
        // One taken away meanwhile, as the triggers keep so many.
        pane.decorate_matches(&[(5, &matches[2], look)], &[1]);
        pane.mark_matches(&[], &[3]);
        // As the program quits, the next frame shows the others.
        write(&pane, "\x1b[?1049l");
        pane.update();
        assert_eq!(drawn(&pane), (vec![2, 5], vec![4]));
        assert!(pane.behind.is_empty());
        // One of the program's own screen, gone, shows nowhere.
        assert_eq!(
            pane.decorate_matches(&[(6, &error(origin.top, true), look)], &[]),
            [false]
        );
        // Nor does one whose row a resize renumbered behind that screen.
        write(&pane, "\x1b[?1049h");
        assert_eq!(pane.mark_matches(&[(7, &matches[2], color)], &[]), [true]);
        let grid = Grid {
            columns: 6,
            ..pane.grid()
        };
        pane.resize(grid, Instant::now());
        // The program's answer to its new size, which the frames wait for.
        pane.answer = None;
        write(&pane, "\x1b[?1049l");
        pane.update();
        assert!(pane.behind.is_empty());
        assert!(!drawn(&pane).1.contains(&7));
    }

    #[test]
    fn the_matches_that_wait_behind_the_alternate_screen_are_bounded() {
        let mut pane = pane_of_no_program(20);
        Parser::new().advance(&mut *pane.terminal().unwrap(), b"error\r\n\x1b[?1049h");
        let matched = TriggerMatch {
            trigger: 0,
            epoch: 0,
            alternate: false,
            start: (0, 0),
            end: (4, 0),
            groups: Vec::new(),
            line: "error".to_owned(),
            text: "error".to_owned(),
        };
        let look = Look::default();
        for id in 0..MOST_BEHIND as u64 + 10 {
            pane.decorate_matches(&[(id, &matched, look)], &[]);
        }
        let waiting = &pane.behind.highlights;
        assert_eq!(waiting.len(), MOST_BEHIND);
        assert_eq!(waiting.front().map(|(id, ..)| *id), Some(10));
    }

    #[test]
    fn a_grid_back_at_the_size_told_within_the_pace_tells_nothing() {
        let grid = |columns| Grid {
            columns,
            rows: 24,
            cell_width: 8,
            cell_height: 16,
        };
        // A program that writes a line at each SIGWINCH.
        let script = "trap 'echo W' WINCH; echo ready; while :; do sleep 0.01; done";
        let program = Program::command("/bin/sh", ["-c", script]);
        let mut pane = Pane::spawn(
            &program,
            &Environment::default(),
            &Settings::default(),
            grid(80),
            &Colors::default(),
            &Texts::new("en", &KERNEL),
            || {},
        );
        wait_for(&mut pane, "ready", 1);
        // A step, told at once; then back and forth within the pace, to the
        // grid told, which the terminal never took, and tells nothing.
        let start = Instant::now();
        assert_eq!(pane.resize(grid(81), start), None);
        wait_for(&mut pane, "W", 1);
        let step = Duration::from_millis(10);
        assert!(pane.resize(grid(80), start + step).is_some());
        assert_eq!(pane.grid(), grid(81));
        assert_eq!(pane.resize(grid(81), start + step * 2), None);
        assert_eq!((pane.grid(), pane.told()), (grid(81), grid(81)));
        // Unchanged since, it tells nothing more.
        assert_eq!(pane.pace(start + RESIZE_PACE), None);
        assert_eq!(pane.told(), grid(81));
    }

    #[test]
    fn a_live_resize_s_grid_goes_with_its_signal_at_the_pace() {
        let grid = |columns| Grid {
            columns,
            rows: 24,
            cell_width: 8,
            cell_height: 16,
        };
        let script = "trap 'echo W' WINCH; echo ready; while :; do sleep 0.01; done";
        let program = Program::command("/bin/sh", ["-c", script]);
        let mut pane = Pane::spawn(
            &program,
            &Environment::default(),
            &Settings::default(),
            grid(80),
            &Colors::default(),
            &Texts::new("en", &KERNEL),
            || {},
        );
        wait_for(&mut pane, "ready", 1);
        // The first step at once, the terminal's grid and the program's
        // together.
        let start = Instant::now();
        assert_eq!(pane.resize(grid(90), start), None);
        assert_eq!((pane.grid(), pane.told()), (grid(90), grid(90)));
        wait_for(&mut pane, "W", 1);
        // A step within the pace waits for it, the terminal as it was.
        let step = Duration::from_millis(10);
        assert_eq!(
            pane.resize(grid(100), start + step),
            Some(start + RESIZE_PACE)
        );
        assert_eq!((pane.grid(), pane.told()), (grid(90), grid(90)));
        assert_eq!(pane.pace(start + RESIZE_PACE), None);
        assert_eq!((pane.grid(), pane.told()), (grid(100), grid(100)));
        wait_for(&mut pane, "W", 2);
        // A step back to the terminal's grid holds nothing; the end takes
        // the last with the program's signal, within the pace, the terminal
        // as it was until then.
        let later = start + RESIZE_PACE + step;
        assert!(pane.resize(grid(95), later).is_some());
        assert_eq!(pane.resize(grid(100), later), None);
        assert!(pane.resize(grid(95), later).is_some());
        let due = pane.end_live_resize(later).expect("the pace");
        assert_eq!((pane.grid(), pane.told()), (grid(100), grid(100)));
        assert_eq!(pane.pace(due), None);
        assert_eq!((pane.grid(), pane.told()), (grid(95), grid(95)));
        wait_for(&mut pane, "W", 3);
    }

    #[test]
    fn a_new_size_s_screen_waits_for_the_program_s_drawing_at_it() {
        let grid = |columns| Grid {
            columns,
            rows: 24,
            cell_width: 8,
            cell_height: 16,
        };
        let spawned = |script: &str| {
            Pane::spawn(
                &Program::command("/bin/sh", ["-c", script]),
                &Environment::default(),
                &Settings::default(),
                grid(80),
                &Colors::default(),
                &Texts::new("en", &KERNEL),
                || {},
            )
        };
        // A program that draws a while after its signal: the screen stays
        // as it was until its drawing comes.
        let mut answering =
            spawned("trap 'sleep 0.2; echo W' WINCH; echo ready; while :; do sleep 0.01; done");
        wait_for(&mut answering, "ready", 1);
        let start = Instant::now();
        assert_eq!(answering.resize(grid(90), start), None);
        assert!(answering.answer_due().is_some());
        // Unless the wait ended before the look, as a loaded machine can
        // take it whole: the time read after it, so that a look that came
        // before the wait's end never passes for one after.
        let shown = answering.update();
        if start.elapsed() < ANSWER_WAIT {
            assert!(!shown);
            assert_eq!(answering.snapshot().cols(), 80);
        }
        wait_for(&mut answering, "W", 1);
        assert_eq!(answering.snapshot().cols(), 90);
        assert_eq!(answering.answer_due(), None);
        // One that draws nothing: the screen shows once the wait ends, which
        // a size after, unanswered too, does not put off.
        let mut quiet = spawned("echo ready; sleep 30");
        wait_for(&mut quiet, "ready", 1);
        let start = Instant::now();
        assert_eq!(quiet.resize(grid(90), start), None);
        assert_eq!(quiet.answer_due(), Some(start + ANSWER_WAIT));
        assert_eq!(quiet.resize(grid(95), start + RESIZE_PACE), None);
        assert_eq!(quiet.grid().columns, 95);
        assert_eq!(quiet.answer_due(), Some(start + ANSWER_WAIT));
        // Before the wait's end, as a loaded machine can take it whole
        // between the sizes and this look: the time read after it.
        let shown = quiet.update();
        if start.elapsed() < ANSWER_WAIT {
            assert!(!shown);
            assert_eq!(quiet.snapshot().cols(), 80);
        }
        // Past the wait, it shows, unless the look above showed it.
        std::thread::sleep(ANSWER_WAIT);
        assert!(quiet.update() || shown);
        assert_eq!(quiet.snapshot().cols(), 95);
    }

    #[test]
    fn a_prompt_that_the_shell_is_slow_to_draw_again_shows_meanwhile() {
        let grid = |columns| Grid {
            columns,
            rows: 24,
            cell_width: 8,
            cell_height: 16,
        };
        // A prompt of two lines, which its shell draws again as it reads a
        // line, however long after the new size.
        let script = "stty -echo; printf 'out\\n'; \
            printf '\\033]133;A\\007left of the prompt, right of it\\n$ \\033]133;B\\007typed'; \
            read line; \
            printf '\\r\\033[A\\033[Jof the new size\\n$ typed'; \
            sleep 30";
        let mut pane = Pane::spawn(
            &Program::command("/bin/sh", ["-c", script]),
            &Environment::default(),
            &Settings::default(),
            grid(40),
            &Colors::default(),
            &Texts::new("en", &KERNEL),
            || {},
        );
        wait_for(&mut pane, "$ typed", 1);
        // Through a resize's steps, once the wait for its drawing is over,
        // the screen shows the prompt that the shell drew last, cut.
        for (columns, first) in [
            (30, "left of the prompt, right of i"),
            (20, "left of the prompt,"),
            (35, "left of the prompt, right of it"),
        ] {
            pane.resize(grid(columns), Instant::now());
            let deadline = Instant::now() + Duration::from_secs(5);
            while pane.snapshot().cols() != columns {
                assert!(Instant::now() < deadline, "no screen of {columns} columns");
                std::thread::sleep(Duration::from_millis(5));
                pane.pace(Instant::now());
                pane.update();
            }
            assert_eq!(rows(&mut pane)[..4], ["out", first, "$ typed", ""]);
        }
        // Its own drawing takes its place.
        pane.text("\n");
        wait_for(&mut pane, "of the new size", 1);
        assert_eq!(
            rows(&mut pane)[..4],
            ["out", "of the new size", "$ typed", ""]
        );
    }

    #[test]
    fn a_new_size_waits_for_its_own_drawing_not_for_the_answer_to_the_size_before() {
        let grid = |columns| Grid {
            columns,
            rows: 24,
            cell_width: 8,
            cell_height: 16,
        };
        // A shell that draws its prompt again a while after each signal.
        let mut pane = Pane::spawn(
            &Program::command(
                "/bin/sh",
                [
                    "-c",
                    "trap 'sleep 0.05; echo W' WINCH; echo ready; while :; do sleep 0.01; done",
                ],
            ),
            &Environment::default(),
            &Settings::default(),
            grid(80),
            &Colors::default(),
            &Texts::new("en", &KERNEL),
            || {},
        );
        wait_for(&mut pane, "ready", 1);
        let start = Instant::now();
        assert_eq!(pane.resize(grid(90), start), None);
        // Its answer to 90 comes before any frame copies the screen.
        let before = pane_slices(&pane);
        let deadline = Instant::now() + Duration::from_secs(5);
        while pane_slices(&pane) == before {
            assert!(Instant::now() < deadline, "no answer");
            std::thread::sleep(Duration::from_millis(5));
        }
        // The next size, as a live resize's step, takes the grid, which
        // clears the prompt, and tells the program: the screen waits for
        // the drawing at that size, as the one before is another's.
        let now = Instant::now();
        assert_eq!(pane.resize(grid(100), now), None);
        assert_eq!(pane.answer_due(), Some(now + ANSWER_WAIT));
        // Within the wait, of a test that a busy machine may hold past it.
        let shown = pane.update();
        if now.elapsed() < ANSWER_WAIT {
            assert!(!shown);
            assert_eq!(pane.snapshot().cols(), 80);
        }
        wait_for(&mut pane, "W", 2);
        assert_eq!(pane.snapshot().cols(), 100);
    }

    #[test]
    fn a_resize_s_steps_tell_the_program_at_its_pace() {
        let grid = |columns| Grid {
            columns,
            rows: 24,
            cell_width: 8,
            cell_height: 16,
        };
        let cat = Program::command("/bin/cat", [] as [&str; 0]);
        let mut pane = Pane::spawn(
            &cat,
            &Environment::default(),
            &Settings::default(),
            grid(80),
            &Colors::default(),
            &Texts::new("en", &KERNEL),
            || {},
        );
        // A second of steps, one every 8 ms, as a display of 120 Hz draws
        // them, with the timer that the app keeps for the pace.
        let start = Instant::now();
        let step = Duration::from_millis(8);
        let mut timer: Option<Instant> = None;
        let mut tells = Vec::new();
        for n in 0..125_u16 {
            let now = start + step * u32::from(n);
            if let Some(at) = timer.filter(|&at| at <= now) {
                let told = pane.told();
                timer = pane.pace(at);
                if pane.told() != told {
                    tells.push(at);
                }
            }
            let told = pane.told();
            timer = timer.or(pane.resize(grid(81 + n), now));
            if pane.told() != told {
                tells.push(now);
            }
        }
        // The steps' last size comes once more, at the end.
        assert_ne!(pane.told(), grid(205));
        assert_eq!(pane.pace(timer.unwrap()), None);
        assert_eq!(pane.told(), grid(205));
        // The first step at once, then one each pace at most.
        assert_eq!(tells[0], start);
        assert!(
            tells
                .windows(2)
                .all(|pair| pair[1] - pair[0] >= RESIZE_PACE)
        );
        let most = 1 + (step * 125).as_millis() / RESIZE_PACE.as_millis();
        assert!(tells.len() as u128 <= most, "{}", tells.len());
        // Unchanged, the grid tells nothing, and takes no timer.
        let later = timer.unwrap() + RESIZE_PACE;
        assert_eq!(pane.resize(grid(205), later), None);
        assert_eq!(pane.told(), grid(205));
    }

    #[test]
    fn a_told_directory_is_of_this_machine_alone() {
        for host in ["", "localhost", "LocalHost", "mac", "MAC", "mac.local"] {
            assert!(
                lokyr_plugin_sdk::host::is_local_host(host, "mac.local"),
                "{host}"
            );
        }
        assert!(lokyr_plugin_sdk::host::is_local_host(
            "mac.example.com",
            "mac"
        ));
        for host in ["server", "server.example.com", "mac-mini"] {
            assert!(
                !lokyr_plugin_sdk::host::is_local_host(host, "mac.local"),
                "{host}"
            );
        }
        // A machine of no name knows its own by none, or `localhost`.
        assert!(!lokyr_plugin_sdk::host::is_local_host("mac", ""));
    }
}
