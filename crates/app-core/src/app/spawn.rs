//! The panes' programs: a window's, and those of the tabs and the splits
//! that plugins open, which start alike, the app's program in the
//! directory that the config gives, of the config's terminal.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use lokyr_kernel::config::{self, ClipboardRead, Config, NewDirectory};
use lokyr_kernel::l10n::Texts;
use lokyr_kernel::plugins::Panes;
use lokyr_kernel::workspace::{Environment, Grid, Pane, PaneId, Settings, Source};
use lokyr_platform_core::Waker;
use lokyr_pty::Program;
use lokyr_vt_core::page::{Budget, Scrollback};
use lokyr_vt_core::terminal::Colors;

use super::{FALLBACK_TERM, PaneWake};

/// What a new pane's terminal takes of `config`: its `TERM`, its widths and
/// normal form, and its scrollback's limit, within the `budget` that the
/// windows share. The terminal's own `TERM`, without its entry in
/// `environment`, as outside the bundle before `cargo xtask terminfo`,
/// gives way to `xterm-256color`, as the log tells, rather than leave the
/// programs a terminal that they cannot know.
pub(super) fn settings(
    config: &Config,
    environment: &Environment,
    budget: &Arc<Budget>,
) -> Settings {
    let terminal = &config.terminal;
    let mut term = terminal.term.as_str();
    if matches!(term, "xterm-lokyr" | "lokyr") && environment.terminfo.is_none() {
        eprintln!(
            "lokyr: `{term}` has no terminfo entry here, outside the bundle: the window takes `{FALLBACK_TERM}`; `cargo xtask terminfo` compiles the entry for `cargo run`"
        );
        term = FALLBACK_TERM;
    }
    Settings {
        term: term.to_owned(),
        widths: terminal.widths(),
        normalization: terminal.normalization.form(),
        scrollback: Scrollback {
            limit: config.scrollback.limit.bytes(),
            budget: Some(Arc::clone(budget)),
        },
        image_memory: terminal.image_memory.bytes(),
        triggers: config.triggers.compiled(),
    }
}

/// What a pane's program starts of: the program, where and of which
/// terminal it runs, the texts of a program that does not start, and
/// what wakes the app as its session tells something.
pub(super) struct Start<'a> {
    pub(super) program: &'a Program,
    pub(super) environment: &'a Environment,
    pub(super) settings: &'a Settings,
    pub(super) colors: &'a Colors,
    pub(super) texts: &'a Texts,
    pub(super) config: &'a Config,
    pub(super) waker: Waker,
    pub(super) wakes: &'a mut BTreeMap<PaneId, Arc<PaneWake>>,
}

impl Start<'_> {
    /// The pane of the id `id` and `grid`, whose session wakes the app as
    /// it tells something, of the config's scrolling and clipboard's reads.
    pub(super) fn pane(&mut self, id: PaneId, grid: Grid) -> Pane {
        let wake = Arc::new(PaneWake::default());
        let woken = Arc::clone(&wake);
        let waker = self.waker.clone();
        let pane = Pane::spawn_as(
            id,
            self.program,
            self.environment,
            self.settings,
            grid,
            self.colors,
            self.texts,
            move || {
                woken.wake();
                waker.wake();
            },
        );
        self.wakes.insert(id, wake);
        pane.set_scroll_on_output(self.config.scrollback.scroll_on_output);
        pane.set_clipboard_reads(self.config.clipboard.read == ClipboardRead::Ask);
        pane
    }

    /// A pane of `grid` whose program runs elsewhere, as tmux's does: its
    /// output comes of the source that this gives, its input goes to
    /// `input`; its session wakes the app as [`Start::pane`]'s does.
    pub(super) fn pane_of_source(
        &mut self,
        grid: Grid,
        input: Box<dyn std::io::Write + Send>,
    ) -> (Pane, Option<Source>) {
        let id = PaneId::new();
        let wake = Arc::new(PaneWake::default());
        let woken = Arc::clone(&wake);
        let waker = self.waker.clone();
        let (pane, source) = Pane::of_source(
            id,
            self.environment,
            self.settings,
            grid,
            self.colors,
            self.texts,
            input,
            |_| {},
            move || {
                woken.wake();
                waker.wake();
            },
        );
        self.wakes.insert(id, wake);
        pane.set_scroll_on_output(self.config.scrollback.scroll_on_output);
        pane.set_clipboard_reads(self.config.clipboard.read == ClipboardRead::Ask);
        (pane, source)
    }
}

/// What starts the panes of the tabs and the splits that plugins open: the
/// app's program, in the directory that `new-directory` gives of the pane
/// beside, of that pane's size, which the window's layout then gives its
/// own.
pub(super) struct Spawner<'a> {
    pub(super) program: &'a Program,
    /// The shell that runs a popup's command, in place of the login shell,
    /// as the tests give one.
    pub(super) popup_shell: Option<&'a Path>,
    pub(super) environment: &'a Environment,
    pub(super) budget: &'a Arc<Budget>,
    pub(super) colors: &'a Colors,
    pub(super) texts: &'a Texts,
    pub(super) config: &'a Config,
    pub(super) waker: Waker,
    pub(super) wakes: &'a mut BTreeMap<PaneId, Arc<PaneWake>>,
}

/// The program of a popup of `command`: the login shell's, or `shell`'s of
/// its `-c`, as the tests give one.
pub(super) fn popup_program(shell: Option<&Path>, command: &str) -> Program {
    match shell {
        Some(shell) => Program::command(shell, ["-c", command]),
        None => Program::LoginCommand {
            command: command.into(),
        },
    }
}

/// The program of `program` of `args` that needs the user's environment, as
/// the install on a host's: run by the login shell, of what its login files
/// set, or by `shell` as the tests give one, of its command that runs a
/// program of its arguments, which no shell reads as its words.
pub(super) fn login_program(
    shell: Option<&Path>,
    program: PathBuf,
    args: Vec<std::ffi::OsString>,
) -> Program {
    match shell {
        Some(shell) => {
            let mut all = vec![
                "-c".into(),
                lokyr_pty::RUN_ARGUMENTS.into(),
                program.into_os_string(),
            ];
            all.extend(args);
            Program::command(shell, all)
        }
        None => Program::LoginProgram { program, args },
    }
}

/// The grid of a new pane beside no pane, which the window's layout then
/// gives its own.
const ALONE: Grid = Grid {
    columns: 80,
    rows: 24,
    cell_width: 8,
    cell_height: 16,
};

/// The folder that `directory`, a path absolute or from `~`, gives a new
/// pane: itself, or the folder that holds the file of its path; `None` for
/// a path that is not there.
pub(super) fn folder_of(directory: &str) -> Option<PathBuf> {
    let path = config::expanded(directory, std::env::home_dir().as_deref())?;
    if path.is_dir() {
        Some(path)
    } else if path.is_file() {
        path.parent().map(Path::to_path_buf)
    } else {
        None
    }
}

impl Panes for Spawner<'_> {
    fn spawn_popup(
        &mut self,
        id: PaneId,
        near: Option<&Pane>,
        directory: Option<&str>,
        command: &str,
    ) -> Pane {
        let program = popup_program(self.popup_shell, command);
        Spawner {
            program: &program,
            popup_shell: self.popup_shell,
            environment: self.environment,
            budget: self.budget,
            colors: self.colors,
            texts: self.texts,
            config: self.config,
            waker: self.waker.clone(),
            wakes: &mut *self.wakes,
        }
        .spawn(id, near, directory)
    }

    fn spawn(&mut self, id: PaneId, near: Option<&Pane>, asked: Option<&str>) -> Pane {
        self.spawn_with(
            id,
            near,
            asked,
            &lokyr_kernel::plugins::host::Variables::new(),
        )
    }

    fn spawn_with(
        &mut self,
        id: PaneId,
        near: Option<&Pane>,
        asked: Option<&str>,
        variables: &lokyr_kernel::plugins::host::Variables,
    ) -> Pane {
        let new = match &self.config.window.new_directory {
            NewDirectory::Home => None,
            // Its program's directory, or its shell's, as the system tells
            // them, as through ssh its program's is the client's.
            NewDirectory::Inherit => near.and_then(Pane::new_pane_directory),
            NewDirectory::Path(path) => config::expanded(path, std::env::home_dir().as_deref()),
        }
        .filter(|directory| directory.is_dir());
        // The folder that the plugin asked for, if it is there.
        let directory = asked.and_then(folder_of).or(new);
        let environment = Environment {
            directory,
            variables: variables
                .iter()
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect(),
            ..self.environment.clone()
        };
        let settings = settings(self.config, self.environment, self.budget);
        let mut start = Start {
            program: self.program,
            environment: &environment,
            settings: &settings,
            colors: self.colors,
            texts: self.texts,
            config: self.config,
            waker: self.waker.clone(),
            wakes: self.wakes,
        };
        start.pane(id, near.map_or(ALONE, Pane::grid))
    }
}
