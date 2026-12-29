//! The line typed at the prompt of zsh, bash and fish, of Lokyr's shell
//! integration, as the terminal's snapshots take it: around the cursor,
//! none of a command that runs, nor of the line editor's own drawing over
//! its prompt.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use lokyr_pty::{Program, Size};
use lokyr_session::{Options, Session};
use lokyr_vt_core::terminal::{PromptShell, Snapshot, TypedLine};

fn found(paths: &[&str]) -> Option<PathBuf> {
    paths.iter().map(PathBuf::from).find(|path| path.is_file())
}

/// A shell and the snapshot that takes its line.
struct Shell {
    session: Session,
    snapshot: Snapshot,
    home: PathBuf,
    /// The keys that take a line away: Control-C, unless the shell may
    /// lose one.
    clear: &'static str,
}

impl Shell {
    /// The shell at `path`, of Lokyr's integration, in a home of its own
    /// that holds the file `file` of `text`, and two folders whose names
    /// start alike, at its first prompt, `> `.
    fn start(test: &str, path: &Path, file: &str, text: &str) -> Self {
        let home = std::env::temp_dir().join(format!("lokyr-typed-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        // fish makes completions of every manual where it has none yet, on
        // and on once the test took the home away.
        let made = ".cache/fish/generated_completions";
        for folder in ["alpha", "alphabet", made] {
            std::fs::create_dir_all(home.join(folder)).unwrap();
        }
        let config = home.join(file);
        std::fs::create_dir_all(config.parent().unwrap()).unwrap();
        std::fs::write(config, text).unwrap();
        let mut pty = lokyr_pty::Options::new(
            Program::command(path, Vec::<String>::new()),
            "xterm-256color",
        );
        pty.shell_integration =
            Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../pty/shell-integration"));
        pty.working_directory = Some(home.clone());
        pty.size = Size {
            cols: 60,
            rows: 20,
            ..Size::default()
        };
        pty.env = vec![
            ("HOME".into(), home.clone().into()),
            ("BASH_SILENCE_DEPRECATION_WARNING".into(), "1".into()),
            ("ZDOTDIR".into(), home.clone().into()),
        ];
        let session = Session::spawn(&Options::new(pty), || {}).unwrap();
        session.lock().set_snapshots_typed_line(true);
        let mut shell = Self {
            session,
            snapshot: Snapshot::default(),
            home,
            clear: "\x03",
        };
        shell.shows("its first prompt", &typed("", ""));
        shell
    }

    /// Waits until a snapshot's line makes `done` hold, for ten seconds at
    /// most.
    fn until(&mut self, what: &str, done: impl Fn(Option<&TypedLine>) -> bool) {
        let start = Instant::now();
        loop {
            self.session.snapshot(&mut self.snapshot, Instant::now());
            let line = self.snapshot.typed_line();
            if done(line) {
                return;
            }
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "{what} never came: {line:?} of {:?}",
                {
                    let terminal = self.session.lock();
                    (0..terminal.rows())
                        .map(|y| terminal.row_text(y).trim_end().to_owned())
                        .filter(|row| !row.is_empty())
                        .collect::<Vec<_>>()
                }
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Waits until the line is `line`.
    fn shows(&mut self, what: &str, line: &TypedLine) {
        self.until(what, |shown| shown == Some(line));
    }

    /// Waits until a row of the screen is `text`.
    fn prints(&mut self, text: &str) {
        let start = Instant::now();
        while !{
            let terminal = self.session.lock();
            (0..terminal.rows()).any(|y| terminal.row_text(y).trim_end() == text)
        } {
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "`{text}` never came"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Waits until a row of the screen is `text`, right under one that is
    /// `above`.
    fn prints_under(&mut self, above: &str, text: &str) {
        let start = Instant::now();
        while !{
            let terminal = self.session.lock();
            let is = |y, text: &str| terminal.row_text(y).trim_end() == text;
            (1..terminal.rows()).any(|y| is(y - 1, above) && is(y, text))
        } {
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "`{text}` under `{above}` never came"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Takes the line away, of the shell's keys for it.
    fn clears(&mut self) {
        self.session.send(self.clear);
        self.shows("an empty line", &typed("", ""));
    }

    /// What every shell's line shows alike.
    fn follows_the_line(&mut self) {
        self.session.send("git st");
        self.shows("the line", &typed("git st", ""));
        // The spaces before the cursor are the line's.
        self.session.send(" ");
        self.shows("a space", &typed("git st ", ""));
        self.session.send("\x1b[D\x1b[D");
        self.shows("the cursor in the line", &typed("git s", "t"));
        self.clears();

        // A line that wraps is one.
        let long = format!("echo {}", "a".repeat(100));
        self.session.send(&long);
        self.shows("the wrapped line", &typed(&long, ""));
        self.clears();

        // None of a command that runs, whose program reads what is typed,
        // once it tells that it is in the foreground.
        self.session.send("sh -c 'echo reads; exec cat'\r");
        self.prints("reads");
        self.until("no line", |line| line.is_none());
        self.session.send("typed");
        self.prints("typed");
        self.session.snapshot(&mut self.snapshot, Instant::now());
        assert_eq!(self.snapshot.typed_line(), None, "`cat` reads it");
        self.session.send("\x03");
        self.shows("the prompt after it", &typed("", ""));

        // What is typed ahead of the prompt is the line once it comes.
        self.session
            .send("sh -c 'echo waits; until [ -e go ]; do sleep 0.02; done'\r");
        self.prints("waits");
        self.until("no line", |line| line.is_none());
        self.session.send("typed ahead");
        self.prints("typed ahead");
        std::fs::write(self.home.join("go"), "").unwrap();
        self.shows("the line typed ahead", &typed("typed ahead", ""));
        self.clears();
    }

    /// The line that `read` reads is none of the prompt's.
    fn reads_no_line_of_read(&mut self) {
        self.session.send("read line\r");
        self.until("no line", |line| line.is_none());
        self.session.send("typed");
        self.prints("typed");
        self.session.snapshot(&mut self.snapshot, Instant::now());
        assert_eq!(self.snapshot.typed_line(), None, "`read` reads it");
        self.session.send("\r");
        self.shows("the prompt after it", &typed("", ""));
    }
}

impl Drop for Shell {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.home);
    }
}

/// A line of `before` and `after` around the cursor, of the terminal's own
/// shell.
fn typed(before: &str, after: &str) -> TypedLine {
    TypedLine {
        before: before.to_owned(),
        after: after.to_owned(),
        suggested: false,
        below: false,
        shell: PromptShell::Own,
    }
}

const ZSH: &str = "PROMPT='> '\nHISTFILE=$HOME/history\nHISTSIZE=100\n";
const BASH: &str = "PS1='> '\n";
const FISH: &str = "set -g fish_greeting\nset -g fish_autosuggestion_enabled 0\nfunction fish_prompt; echo -n '> '; end\n";

#[test]
fn zsh_s_line_follows_its_keys() {
    let Some(path) = found(&["/bin/zsh", "/usr/bin/zsh"]) else {
        return;
    };
    let mut shell = Shell::start("zsh", &path, ".zshrc", ZSH);
    shell.follows_the_line();
    shell.reads_no_line_of_read();
    // The names that Tab lists, and the history's search, show under it.
    shell.session.send("cd al");
    shell.shows("the word", &typed("cd al", ""));
    shell.session.send("\t");
    shell.shows("what the names share", &typed("cd alpha", ""));
    shell.session.send("\t");
    shell.until("the names under the line", |line| {
        line.is_some_and(|line| line.below && line.before.starts_with("cd alpha"))
    });
    shell.clears();
    shell.session.send("\x12");
    shell.until("the search under the line", |line| {
        line.is_some_and(|line| line.below)
    });
    shell.clears();
    // The second line of a command is no line of it, once its own prompt
    // shows, before which the shell may not hear Control-C.
    shell.session.send("echo 'one\r");
    shell.prints("quote>");
    shell.until("the second line", |line| line.is_none());
    shell.clears();
}

#[test]
fn zsh_s_line_is_whole_beside_a_right_prompt_and_after_a_recall() {
    let Some(path) = found(&["/bin/zsh", "/usr/bin/zsh"]) else {
        return;
    };
    let right = format!("{ZSH}RPROMPT='[right]'\n");
    let mut shell = Shell::start("zsh-right", &path, ".zshrc", &right);
    // Each length around the right prompt, which goes as the line reaches
    // it, and around the row's end, a space at each place.
    for length in 44..66 {
        let long = format!("echo {}", "ab c ".repeat(20));
        let (first, rest) = long[..length].split_at(length - 6);
        shell.session.send(first);
        shell.shows("the line", &typed(first, ""));
        // Then a key at a time.
        for at in 1..=rest.len() {
            shell.session.send(&rest[at - 1..at]);
            let line = &long[..length - rest.len() + at];
            shell.shows("the line, a key more", &typed(line, ""));
        }
        shell.clears();
    }
    // One of the history in the place of a longer one, then typed on.
    for line in [": make lint ", ": make test --all"] {
        shell.session.send(line);
        shell.session.send("\r");
        shell.shows("the prompt after it", &typed("", ""));
    }
    shell.session.send("\x1b[A");
    shell.shows("the last line", &typed(": make test --all", ""));
    shell.session.send("\x1b[A");
    shell.shows("the one before", &typed(": make lint ", ""));
    shell.session.send("all");
    shell.shows("typed on", &typed(": make lint all", ""));
}

#[test]
fn a_suggestion_of_zsh_s_own_is_the_text_after_the_cursor() {
    let Some(path) = found(&["/bin/zsh", "/usr/bin/zsh"]) else {
        return;
    };
    let suggests = format!(
        "{ZSH}autoload -Uz add-zle-hook-widget\n\
         _suggest() {{ [[ $BUFFER == ech ]] && POSTDISPLAY='o hello' || POSTDISPLAY= }}\n\
         add-zle-hook-widget line-pre-redraw _suggest\n"
    );
    let mut shell = Shell::start("zsh-suggests", &path, ".zshrc", &suggests);
    shell.session.send("ech");
    let suggested = TypedLine {
        suggested: true,
        ..typed("ech", "o hello")
    };
    shell.shows("its suggestion", &suggested);
    shell.session.send("\x1b[D");
    shell.until("text typed before it", |line| {
        line.is_some_and(|line| line.after.starts_with('h') && !line.suggested)
    });
    shell.session.send("\x1b[C");
    shell.shows("the line's end again", &suggested);
    shell.session.send("o");
    shell.shows("the line typed on", &typed("echo", ""));
}

#[test]
fn zsh_tells_its_vi_command_mode_and_the_spaces_after_the_cursor() {
    let Some(path) = found(&["/bin/zsh", "/usr/bin/zsh"]) else {
        return;
    };
    // A plugin that puts its own widget in the place of the integration's,
    // as it loads after the first prompt.
    let late = "bindkey -v\nKEYTIMEOUT=1\ndrawn() { : }\n\
                late() { zle -N zle-line-pre-redraw drawn; precmd_functions=(${precmd_functions:#late}) }\n\
                precmd_functions+=(late)\n";
    for (test, more) in [("zsh-vi", "bindkey -v\nKEYTIMEOUT=1\n"), ("zsh-late", late)] {
        let mut shell = Shell::start(test, &path, ".zshrc", &format!("{ZSH}{more}"));
        // The one put there late stays until the next prompt.
        shell.session.send("echo next\r");
        shell.prints("next");
        shell.shows("the prompt after it", &typed("", ""));
        shell.session.send("git st");
        shell.shows("the line", &typed("git st", ""));
        // Its keys are commands: no line to type in.
        shell.session.send("\x1b");
        shell.until("no line", |line| line.is_none());
        shell.session.send("a at");
        shell.shows("the line typed on", &typed("git st at", ""));
        // One entered from there leaves the next prompt its line.
        shell.clears();
        shell.session.send(": ok\x1b");
        shell.until("no line", |line| line.is_none());
        shell.session.send("\r");
        shell.shows("the prompt after it", &typed("", ""));
        // As one taken away does.
        shell.session.send("ls\x1b");
        shell.until("no line", |line| line.is_none());
        shell.clears();
        // Spaces alone after the cursor are text still.
        shell.session.send("git ");
        shell.shows("the line and its space", &typed("git ", ""));
        shell.session.send("\x1b[D");
        shell.shows("the cursor before it", &typed("git", " "));
        shell.clears();
    }
}

#[test]
fn bash_s_line_follows_its_keys() {
    let Some(path) = found(&[
        "/opt/homebrew/bin/bash",
        "/usr/bin/bash",
        "/usr/local/bin/bash",
    ]) else {
        return;
    };
    let mut shell = Shell::start("bash", &path, ".bashrc", BASH);
    // Control-E, then Control-U: readline loses a Control-C that comes as
    // it starts to wait for a key, keeps the line and takes the next key.
    shell.clear = "\x05\x15";
    shell.follows_the_line();
    shell.reads_no_line_of_read();
    // Its history's search is drawn over its prompt: no line of it.
    shell.session.send("\x12");
    shell.until("the search", |line| line.is_none());
    shell.session.send("\x07");
    shell.shows("the prompt after the search", &typed("", ""));
    // Nor is a command's second line, under its own prompt.
    shell.session.send("echo 'one\r");
    shell.prints_under("> echo 'one", ">");
    shell.until("the second line", |line| line.is_none());
    shell.session.send("two'\r");
    shell.shows("the prompt after the quote", &typed("", ""));
}

#[test]
fn fish_s_line_follows_its_keys() {
    let Some(path) = found(&[
        "/opt/homebrew/bin/fish",
        "/usr/bin/fish",
        "/usr/local/bin/fish",
    ]) else {
        return;
    };
    let mut shell = Shell::start("fish", &path, ".config/fish/config.fish", FISH);
    shell.follows_the_line();
}

#[test]
fn the_lines_that_zsh_and_bash_run_are_told_as_they_were_typed() {
    let zsh = found(&["/bin/zsh", "/usr/bin/zsh"]).map(|path| ("zsh", path, ".zshrc", ZSH));
    let bash = found(&[
        "/opt/homebrew/bin/bash",
        "/usr/bin/bash",
        "/usr/local/bin/bash",
    ])
    .map(|path| ("bash", path, ".bashrc", BASH));
    for (name, path, file, text) in [zsh, bash].into_iter().flatten() {
        let mut shell = Shell::start(&format!("runs-{name}"), &path, file, text);
        shell.session.lock().set_tells_entered(true);
        let long = format!("echo {} >/dev/null", "wraps ".repeat(20));
        for line in [
            "cd alpha",
            " echo spaced",
            "clear; echo \"caffè | 日\"",
            &long,
            "false # the last",
        ] {
            shell.session.send(line);
            shell.shows("the line", &typed(line, ""));
            shell.session.send("\r");
            shell.shows("the prompt after it", &typed("", ""));
        }
        let entered = shell.session.lock().take_entered();
        let lines: Vec<&str> = entered
            .iter()
            .map(|entered| entered.line.as_str())
            .collect();
        assert_eq!(
            lines,
            [
                "cd alpha",
                " echo spaced",
                "clear; echo \"caffè | 日\"",
                &long,
                "false # the last"
            ],
            "{name}"
        );
        assert!(entered.iter().all(|entered| entered.own), "{name}");
        // Each in the folder that it started in.
        let folders: Vec<bool> = entered
            .iter()
            .map(|entered| {
                let folder = entered.folder.as_ref().expect("a folder");
                folder.path.ends_with("/alpha")
            })
            .collect();
        assert_eq!(folders, [false, true, true, true, true], "{name}");
    }
}
