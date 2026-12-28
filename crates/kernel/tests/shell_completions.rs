//! What a real zsh completes a word with, as the popup asks it: a pane of
//! the shells' integration, the key that asks, the copy of the shell that
//! finds them and the socket that it tells by; and what is left of it all.
//! On a machine of no zsh, nothing runs.

#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use lokyr_kernel::completions::{Completions, Found, Place};
use lokyr_kernel::l10n::{KERNEL, Texts};
use lokyr_kernel::workspace::{Environment, Grid, Pane, Settings};
use lokyr_plugin_sdk::host::{AskShell, CompletionKind};
use lokyr_pty::Program;
use lokyr_vt_core::terminal::Colors;

/// Longer than any wait takes, however busy the machine.
const PATIENCE: Duration = Duration::from_secs(60);

/// What a shell of the tests starts with: its prompt, the system's own
/// completions, a command of its own, and a key that writes the line that it
/// holds to a file.
const START: &str = r#"
PS1='> '
bindkey -e
unsetopt beep
autoload -Uz compinit && compinit -i -d "$HOME/dump"
alias g=git
greet() { : }
_greet() {
    _arguments '--name=[whom to greet]:name:(Ada Grace)' '--loud[raise the voice]' \
        '1:greeting:(hello\ there bye)'
}
compdef _greet greet
spaced() { : }
_spaced() {
    compadd -Q -S '' -- 'one '
    compadd -S ' ' -- two
    compadd -- 'three '
    compadd -Q -S '' -- 'four='
}
compdef _spaced spaced
zmodload zsh/system
hang() { : }
_hang() {
    sleep 1000 &
    print -r -- $sysparams[pid] $! >>"$HOME/pids"
    wait
}
compdef _hang hang
_line() {
    print -rn -- "$BUFFER" >"$HOME/line.new" && mv "$HOME/line.new" "$HOME/line"
}
zle -N _line
bindkey '^X^B' _line
bindkey '^X^I' complete-word
"#;

/// A pane whose shell is zsh, in a home of the test's, and what asks it.
struct At {
    pane: Pane,
    completions: Completions,
    home: PathBuf,
}

/// The zsh that the machine has.
fn zsh() -> Option<PathBuf> {
    ["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"]
        .iter()
        .map(PathBuf::from)
        .find(|path| path.is_file())
}

/// Waits for `there` to give something.
fn until<T>(what: &str, mut there: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = there() {
            return found;
        }
        assert!(start.elapsed() < PATIENCE, "{what} never came");
        std::thread::sleep(Duration::from_millis(2));
    }
}

impl At {
    /// A shell whose files are [`START`]'s and `more`, at its prompt.
    fn start(test: &str, more: &str) -> Option<Self> {
        let zsh = zsh()?;
        let root = std::env::temp_dir().join(format!("lokyr-zsh-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let home = root.canonicalize().unwrap();
        std::fs::write(home.join(".zshrc"), format!("{START}\n{more}\n")).unwrap();
        let mut completions = Completions::default();
        let short = std::env::temp_dir().join(format!("lokyr-z-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&short);
        let of_home = home.to_str().unwrap().to_owned();
        let environment = Environment {
            directory: Some(home.clone()),
            shell_integration: Some(
                Path::new(env!("CARGO_MANIFEST_DIR")).join("../pty/shell-integration"),
            ),
            shell_completions: completions.set_shells(short),
            variables: vec![
                ("HOME".to_owned(), of_home.clone()),
                ("ZDOTDIR".to_owned(), of_home),
                ("LANG".to_owned(), "en_US.UTF-8".to_owned()),
                ("LC_ALL".to_owned(), "en_US.UTF-8".to_owned()),
            ],
            ..Environment::default()
        };
        assert!(environment.shell_completions.is_some());
        let pane = Pane::spawn(
            &Program::command(zsh, [""; 0]),
            &environment,
            &Settings::default(),
            Grid {
                columns: 120,
                rows: 24,
                cell_width: 8,
                cell_height: 16,
            },
            &Colors::default(),
            &Texts::new("en", &KERNEL),
            || {},
        );
        let at = Self {
            pane,
            completions,
            home,
        };
        at.shows("");
        Some(at)
    }

    /// Waits for the prompt of the line `line`, and gives its place.
    fn shows(&self, line: &str) -> Place {
        until(&format!("{line:?} at the prompt"), || {
            let place = self.pane.completion_place()?;
            (place.completes && place.line == line).then_some(place)
        })
    }

    /// Types `line` in the place of the one at the prompt.
    fn types(&self, line: &str) -> Place {
        self.pane.send_text(&format!("\x15{line}"));
        self.shows(line)
    }

    /// Asks the shell once for what completes the end of `line`, of which a
    /// look at the disk finds nothing in its place.
    fn ask(&self, line: &str) -> Found {
        let place = Place {
            told: None,
            folder: None,
            path: None,
            ..self.types(line)
        };
        let shell = self.pane.completer(AskShell::Now);
        assert!(shell.is_some());
        let asked = self.completions.ask(Some(place), 1000, shell);
        until(&format!("an answer for {line:?}"), || {
            asked.take().filter(|found| !found.pending)
        })
    }

    /// What the shell completes the end of `line` with, some of it: asked
    /// again of a machine so busy that the time of one ask was too short.
    fn tells(&self, line: &str) -> Found {
        let mut found = Found::default();
        for _ in 0..5 {
            found = self.ask(line);
            if !found.completions.is_empty() {
                break;
            }
        }
        assert!(!found.completions.is_empty(), "nothing for {line:?}");
        found
    }

    /// Runs `line`.
    fn runs(&self, line: &str) {
        self.pane.send_text(&format!("\x15{line}\r"));
    }

    /// What a command wrote to the file `name` of the home, ended by a line
    /// feed, once it has.
    fn wrote(&self, name: &str) -> String {
        until(name, || {
            let told = std::fs::read_to_string(self.home.join(name)).ok()?;
            Some(told.strip_suffix('\n')?.to_owned())
        })
    }

    /// Waits for the copy of the shell that told last to have gone.
    fn copy_ends(&self) {
        let _ = std::fs::remove_file(self.home.join("gone"));
        self.runs(
            "while kill -0 $sysparams[procsubstpid]; do :; done 2>/dev/null; print >$HOME/gone",
        );
        self.wrote("gone");
    }

    /// The processes that `hang`'s completion started, once it has, taken
    /// off its file.
    fn hung(&self) -> Vec<i32> {
        let file = self.home.join("pids");
        until("a completion that hangs", || {
            let told = std::fs::read_to_string(&file).ok()?;
            let told = told.strip_suffix('\n')?;
            let pids = told.split_whitespace().map(|pid| pid.parse().unwrap());
            let pids = pids.collect();
            std::fs::remove_file(&file).unwrap();
            Some(pids)
        })
    }
}

impl Drop for At {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.home);
    }
}

/// Whether the process `pid` runs.
fn lives(pid: i32) -> bool {
    let output = std::process::Command::new("ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .unwrap();
    let state = String::from_utf8_lossy(&output.stdout);
    // One that ended and that nobody waits for has gone.
    !matches!(state.trim().chars().next(), None | Some('Z'))
}

/// Waits for the processes `pids` to end.
fn end(what: &str, pids: &[i32]) {
    assert_eq!(pids.len(), 2, "{what}: {pids:?}");
    until(&format!("the end of {pids:?}, {what}"), || {
        pids.iter().all(|&pid| !lives(pid)).then_some(())
    });
}

/// The kind, the text typed and the description of the name `name`, and
/// whether the word goes on after it.
fn of<'a>(found: &'a Found, name: &str) -> (CompletionKind, &'a str, Option<&'a str>, bool) {
    let found = found
        .completions
        .iter()
        .find(|found| found.name == name)
        .unwrap_or_else(|| panic!("no {name} in {found:?}"));
    (
        found.kind,
        found.insert.as_str(),
        found.description.as_deref(),
        found.goes_on,
    )
}

/// The names of `found`, in their order.
fn names(found: &Found) -> Vec<&str> {
    let names = found.completions.iter();
    names.map(|found| found.name.as_str()).collect()
}

#[test]
fn zsh_tells_the_commands_options_and_arguments_that_it_knows() {
    use CompletionKind::{Argument, Command, Folder, Option as Flag};
    let Some(at) = At::start("knows", "") else {
        return;
    };
    // The system's own completions, of an alias too, with what each does.
    for line in ["git comm", "g comm"] {
        let found = at.tells(line);
        let (kind, insert, description, goes_on) = of(&found, "commit");
        assert_eq!((kind, insert, goes_on), (Argument, "it", false), "{line}");
        assert!(description.is_some_and(|text| !text.is_empty()), "{line}");
        assert_eq!(found.start, line.len() - 4);
        assert!(found.complete && found.cell.is_some());
    }
    // An option, whose completion may hold the space that ends it.
    let found = at.tells("git clone --ba");
    let (kind, insert, _, goes_on) = of(&found, "--bare");
    assert_eq!((kind, insert, goes_on), (Flag, "re", false));
    let found = at.tells("ls -");
    let (kind, insert, description, _) = of(&found, "-l");
    assert_eq!((kind, insert), (Flag, "l"));
    assert!(description.is_some());
    // One of the shell's own files.
    let found = at.tells("greet ");
    assert_eq!(names(&found), ["bye", "hello there"]);
    let there = (Argument, "hello\\ there", None, false);
    assert_eq!(of(&found, "hello there"), there);
    let found = at.tells("greet --");
    assert_eq!(names(&found), ["--loud", "--name"]);
    assert_eq!(
        of(&found, "--loud"),
        (Flag, "loud", Some("raise the voice"), false)
    );
    // An option of a value goes on into it, whose name starts after it.
    assert_eq!(
        of(&found, "--name"),
        (Flag, "name=", Some("whom to greet"), true)
    );
    let found = at.tells("greet --name=A");
    assert_eq!(
        (found.start, of(&found, "Ada")),
        (13, (Argument, "da", None, false))
    );
    // The names of the shell's functions and aliases are commands.
    let found = at.tells("gree");
    assert_eq!(of(&found, "greet"), (Command, "t", None, false));
    // A space that ends a name, one of a suffix, and one of the name's own.
    let found = at.tells("spaced ");
    assert_eq!(of(&found, "one"), (Argument, "one", None, false));
    assert_eq!(of(&found, "two"), (Argument, "two", None, false));
    assert_eq!(of(&found, "three "), (Argument, "three\\ ", None, false));
    assert_eq!(of(&found, "four="), (Argument, "four=", None, true));
    // Folders alone after `cd`.
    std::fs::create_dir_all(at.home.join("my folder")).unwrap();
    std::fs::write(at.home.join("my file"), "").unwrap();
    let found = at.tells("cd my");
    assert_eq!(names(&found), ["my folder"]);
    assert_eq!(of(&found, "my folder"), (Folder, "\\ folder/", None, true));
    // A word that is whole, and one that nothing completes.
    assert_eq!(names(&at.ask("greet bye")), [""; 0]);
    assert_eq!(names(&at.ask("greet zzz")), [""; 0]);
}

#[test]
fn a_word_is_typed_as_zsh_inserts_it_itself() {
    let Some(at) = At::start("quotes", "") else {
        return;
    };
    let hard = [
        "plain",
        "a b",
        "it's",
        "say \"hi\"",
        "do$llar",
        "back`tick",
        "a\\b",
        "semi;colon",
        "amp&",
        "pi|pe",
        "(paren)",
        "[brack]",
        "{brace}",
        "st*r",
        "qu?est",
        "#hash",
        "~tilde",
        "a~b",
        "!bang",
        "a!b",
        "=equals",
        "a=b",
        "<less>",
        "caf\u{e9}",
        "\u{65e5}\u{672c}",
        "a^b",
        "a:b",
        "-dash",
        "comma,x",
    ];
    let line = at.home.join("line");
    for (number, name) in hard.iter().enumerate() {
        let folder = at.home.join(number.to_string());
        std::fs::create_dir_all(&folder).unwrap();
        // Folders and files, in turn.
        let is_folder = number % 2 == 1;
        if is_folder {
            std::fs::create_dir(folder.join(name)).unwrap();
        } else {
            std::fs::write(folder.join(name), "").unwrap();
        }
        for quote in ["", "'", "\""] {
            // Which zsh itself leaves of a quote open.
            if quote == "'" && name.contains('\'') {
                continue;
            }
            let typed = format!("cat {quote}{number}/");
            let found = at.tells(&typed);
            let [found] = &found.completions[..] else {
                panic!("{typed}: {found:?}");
            };
            assert_eq!((found.name.as_str(), found.goes_on), (*name, is_folder));
            assert_eq!(found.erase, 0);
            let space = if is_folder { "" } else { " " };
            let ours = format!("{typed}{}{space}", found.insert);
            at.pane.send_text("\x18\x09\x18\x02");
            let theirs = until("zsh's own", || std::fs::read_to_string(&line).ok());
            std::fs::remove_file(&line).unwrap();
            assert_eq!(ours, theirs, "{name:?} after {quote}");
        }
    }
}

#[test]
fn a_completion_that_hangs_leaves_the_prompt_free_and_no_process_behind() {
    let Some(at) = At::start("hangs", "") else {
        return;
    };
    let asks = |line: &str| {
        let place = at.types(line);
        at.completions
            .ask(Some(place), 1000, at.pane.completer(AskShell::Now))
    };
    // Another ask ends it.
    let asked = asks("hang ");
    let hung = at.hung();
    assert!(hung.iter().all(|&pid| lives(pid)), "{hung:?}");
    drop(asked);
    // The prompt goes on meanwhile.
    at.types("hang xyz");
    assert_eq!(names(&at.tells("greet ")), ["bye", "hello there"]);
    end("asked again", &hung);
    // A line that is entered.
    let asked = asks("hang ");
    let hung = at.hung();
    drop(asked);
    at.runs(":");
    end("a line entered", &hung);
    // An interrupt, which takes nothing of the shell's away.
    let asked = asks("hang ");
    let hung = at.hung();
    drop(asked);
    at.pane.send_text("\x03");
    at.shows("");
    assert_eq!(names(&at.tells("greet ")), ["bye", "hello there"]);
    end("interrupted", &hung);
    // Its time, after which there is what the look at the folder found.
    let asked = asks("hang ");
    let hung = at.hung();
    let found = until("the end of its time", || {
        asked.take().filter(|found| !found.pending)
    });
    assert_eq!(names(&found), ["dump"]);
    end("out of time", &hung);
    // The pane that closes.
    let asked = asks("hang ");
    let hung = at.hung();
    drop(asked);
    drop(at);
    end("closed", &hung);
}

#[test]
fn a_menu_of_the_user_s_own_and_their_styles_change_nothing_told() {
    // As the plugins of zsh that show the completions their own way do, and
    // the options that a user's files set.
    let Some(at) = At::start(
        "menu",
        r#"
_main_complete() { print MENU; return 1 }
compadd() { print MENU; builtin compadd "$@" }
zle-line-pre-redraw() { : }
zle -N zle-line-pre-redraw
zstyle ':completion:*' menu select
zstyle ':completion:*' group-name ''
zstyle ':completion:*' completer _expand _complete _ignored _correct _approximate
zstyle ':completion:*:descriptions' format '%F{green}-- %d --%f'
zstyle ':completion:*' matcher-list '' 'm:{a-z}={A-Z}'
setopt no_unset err_return sh_word_split glob_dots correct_all auto_menu always_to_end
"#,
    ) else {
        return;
    };
    let found = at.tells("greet ");
    assert_eq!(names(&found), ["bye", "hello there"]);
    let found = at.tells("greet --l");
    assert_eq!(
        of(&found, "--loud"),
        (
            CompletionKind::Option,
            "oud",
            Some("raise the voice"),
            false
        )
    );
    std::fs::create_dir_all(at.home.join("Games")).unwrap();
    let found = at.tells("cd ga");
    assert_eq!(
        (names(&found), found.completions[0].erase),
        (vec!["Games"], 2)
    );
    // Nothing was drawn at the prompt.
    at.shows("cd ga");
    let rows: Vec<String> = {
        let terminal = at.pane.terminal().unwrap();
        (0..24).map(|row| terminal.row_text(row)).collect()
    };
    assert!(!rows.iter().any(|row| row.contains("MENU")), "{rows:#?}");
}

#[test]
fn asking_writes_no_history_and_runs_nothing_of_the_shell_s_exit() {
    let Some(at) = At::start(
        "history",
        r#"
HISTFILE="$HOME/history" HISTSIZE=1000 SAVEHIST=1000
zshexit() { print -r -- "$1" >>"$HOME/exits" }
TRAPEXIT() { print trap >>"$HOME/exits" }
"#,
    ) else {
        return;
    };
    at.runs("print once >$HOME/ran");
    at.wrote("ran");
    for _ in 0..3 {
        at.tells("greet ");
        at.copy_ends();
    }
    assert!(!at.home.join("history").exists());
    assert!(!at.home.join("exits").exists());
    // The shell's own exit alone writes them, each command once.
    at.runs("exit");
    let kept = at.wrote("history");
    assert_eq!(kept.matches("print once").count(), 1, "{kept}");
    assert!(kept.lines().all(|line| !line.is_empty()), "{kept}");
}

#[test]
fn a_completion_that_is_stopped_leaves_the_shell_and_its_jobs_alone() {
    // Where each job has a group of its own, and where none has.
    for (test, options) in [("jobs", ""), ("no-jobs", "unsetopt monitor")] {
        let Some(at) = At::start(test, options) else {
            return;
        };
        let asks = |line: &str| {
            let place = at.types(line);
            at.completions
                .ask(Some(place), 1000, at.pane.completer(AskShell::Now))
        };
        // First where the shell started nothing, then beside its job.
        for job in [false, true] {
            let job = job.then(|| {
                at.runs("sleep 1000 & print -r -- $! >$HOME/job");
                at.wrote("job").parse().unwrap()
            });
            let asked = asks("hang ");
            let hung = at.hung();
            drop(asked);
            // Which the next ask stops.
            assert_eq!(names(&at.tells("greet ")), ["bye", "hello there"]);
            let (maker, started) = (hung[0], hung[1]);
            until("the end of the one that hung", || {
                (!lives(maker)).then_some(())
            });
            let _ = std::process::Command::new("kill")
                .arg(started.to_string())
                .stderr(std::process::Stdio::null())
                .status();
            if let Some(job) = job {
                assert!(lives(job), "{test}: the shell's job was stopped");
                at.runs("kill $!");
                until("the job's end", || (!lives(job)).then_some(()));
            }
        }
    }
}

#[test]
fn a_text_that_a_completion_shows_runs_nothing() {
    let Some(at) = At::start(
        "texts",
        r#"
shown() { : }
_shown() {
    local text='one:$(touch "$HOME/ran")`touch "$HOME/ran"`'
    compadd -d "($text)" -- 1 2 3
}
compdef _shown shown
parted() { : }
_parted() { compadd -d '(o\ n\e, ,t\,w\)o	th\\ree* )never' -- 1 2 3 4 }
compdef _parted parted
"#,
    ) else {
        return;
    };
    let found = at.tells("shown ");
    let shown = |name| of(&found, name).2.map(str::to_owned);
    // As zsh itself reads the list, whose blanks and commas part it.
    assert_eq!(shown("1").as_deref(), Some("one:$(touch"));
    assert_eq!(shown("2").as_deref(), Some("\"$HOME/ran\""));
    // The first parenthesis ends it.
    assert_eq!(shown("3"), None);
    assert!(!at.home.join("ran").exists());
    let found = at.tells("parted ");
    let texts = found.completions.iter();
    let texts: Vec<_> = texts.map(|found| found.description.as_deref()).collect();
    let parts = ["o ne", "t,w)o", "th\\ree*"];
    assert_eq!(
        texts,
        [Some(parts[0]), Some(parts[1]), Some(parts[2]), None]
    );
    at.pane.send_text("\x18\x09");
    until("zsh's own list", || {
        let terminal = at.pane.terminal().unwrap();
        let rows: Vec<String> = (0..24).map(|row| terminal.row_text(row)).collect();
        let shows = |part: &&str| rows.iter().any(|row| row.contains(*part));
        parts.iter().all(shows).then_some(())
    });
}

#[test]
fn the_shell_s_options_neither_end_it_nor_leave_it_without_completions() {
    for (test, options) in [
        ("err-exit", "setopt err_exit"),
        ("no-braces", "setopt ignore_braces"),
        ("no-close-braces", "setopt ignore_close_braces"),
    ] {
        let Some(at) = At::start(test, options) else {
            return;
        };
        assert_eq!(names(&at.tells("greet ")), ["bye", "hello there"], "{test}");
        // Nothing that ends with a failure, as a word that nothing completes.
        assert_eq!(names(&at.ask("greet zzz")), [""; 0], "{test}");
        assert_eq!(names(&at.tells("greet ")), ["bye", "hello there"], "{test}");
    }
}
