//! The prompts of zsh, bash and fish, of Lokyr's shell integration, through
//! a resize: a prompt of two lines keeps both, and is there once, as is a
//! command of several lines typed at it.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use lokyr_pty::{Program, Size};
use lokyr_session::{Options, Session};

fn found(paths: &[&str]) -> Option<PathBuf> {
    paths.iter().map(PathBuf::from).find(|path| path.is_file())
}

/// The shell at `path`, of Lokyr's integration, in a home of the test's own
/// that holds `file` of `text`.
fn shell(name: &str, path: &Path, file: &str, text: &str) -> Session {
    let home = std::env::temp_dir().join(format!("lokyr-prompt-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let file = home.join(file);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
    let mut pty = lokyr_pty::Options::new(
        Program::command(path, Vec::<String>::new()),
        "xterm-256color",
    );
    pty.shell_integration =
        Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../pty/shell-integration"));
    pty.working_directory = Some(home.clone());
    pty.env = vec![
        ("HOME".into(), home.clone().into()),
        ("ZDOTDIR".into(), home.into()),
    ];
    Session::spawn(&Options::new(pty), || {}).unwrap()
}

/// The screen's rows down to the last that holds text, their trailing
/// spaces aside.
fn screen(session: &Session) -> Vec<String> {
    let terminal = session.lock();
    let mut rows: Vec<String> = (0..terminal.rows())
        .map(|y| terminal.row_text(y).trim_end().to_owned())
        .collect();
    while rows.last().is_some_and(String::is_empty) {
        rows.pop();
    }
    rows
}

/// Waits until the screen's rows are `expected`, for ten seconds at most.
fn until(session: &Session, expected: &[&str]) {
    let start = Instant::now();
    loop {
        let rows = screen(session);
        if rows == expected {
            return;
        }
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "{expected:?} never came: {rows:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Resizes the shell's terminal at its prompt of the lines `top of it` and
/// `> `, after a command's output, and runs a command after each size: the
/// prompt of each is whole and there once, as the command's line comes after
/// the shell drew its prompt again, which reads it only then.
fn keeps_its_prompt(session: &Session) {
    until(session, &["top of it", ">"]);
    session.send("echo one\r");
    let mut expected = vec!["top of it", "> echo one", "one", "top of it", ">"];
    until(session, &expected);
    for (columns, line, output) in [
        (60, "> echo two", "two"),
        (50, "> echo three", "three"),
        (100, "> echo four", "four"),
    ] {
        let before = session.slices();
        let size = Size {
            cols: columns,
            rows: 24,
            ..Size::default()
        };
        session.resize(size).unwrap();
        let start = Instant::now();
        while session.slices() == before {
            assert!(start.elapsed() < Duration::from_secs(10), "no answer");
            std::thread::sleep(Duration::from_millis(5));
        }
        session.send(&format!("{}\r", line.trim_start_matches("> ")));
        *expected.last_mut().unwrap() = line;
        expected.extend([output, "top of it", ">"]);
        until(session, &expected);
    }
}

#[test]
fn zsh_s_prompt_of_two_lines_keeps_them_through_a_resize() {
    let Some(zsh) = found(&["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"]) else {
        eprintln!("no zsh here");
        return;
    };
    keeps_its_prompt(&shell("zsh", &zsh, ".zshrc", "PS1=$'top of it\\n> '\n"));
}

/// A bash of the integration, of the prompt `top of it` and `> `, in the
/// home `name`: none where there is none.
fn bash(name: &str) -> Option<Session> {
    // macOS's own bash, 3.2, takes no integration.
    let bash = found(if cfg!(target_os = "macos") {
        &["/opt/homebrew/bin/bash", "/usr/local/bin/bash"]
    } else {
        &["/bin/bash", "/usr/bin/bash"]
    });
    if bash.is_none() {
        eprintln!("no bash of 4 or later here");
    }
    let file = "PS1='top of it\\n> '\nPS2='+ '\n";
    Some(shell(name, &bash?, ".bashrc", file))
}

/// Gives the terminal `cols` columns, for the shell to draw `expected`.
fn of_columns(session: &Session, cols: u16, expected: &[&str]) {
    let size = Size {
        cols,
        rows: 24,
        ..Size::default()
    };
    session.resize(size).unwrap();
    until(session, expected);
    // Drawn by the shell, as a letter typed and deleted tells: what the
    // resize showed until then goes.
    session.send("#");
    let typed = format!("{}#", expected.last().unwrap());
    let mut with = expected.to_vec();
    *with.last_mut().unwrap() = &typed;
    until(session, &with);
    session.send("\x7f");
    until(session, expected);
}

#[test]
fn bash_s_prompt_of_two_lines_keeps_them_through_a_resize() {
    if let Some(session) = bash("bash") {
        keeps_its_prompt(&session);
    }
}

#[test]
fn bash_s_command_of_several_lines_is_there_once_through_a_resize() {
    let Some(session) = bash("bash-pasted") else {
        return;
    };
    until(&session, &["top of it", ">"]);
    // A paste, whose line breaks run nothing.
    session
        .send("\x1b[200~for i in 1 2 3; do echo a line that wraps $i\necho another\ndone\x1b[201~");
    let whole = [
        "top of it",
        "> for i in 1 2 3; do echo a line that wraps $i",
        "echo another",
        "done",
    ];
    until(&session, &whole);
    of_columns(
        &session,
        30,
        &[
            "top of it",
            "> for i in 1 2 3; do echo a li",
            "ne that wraps $i",
            "echo another",
            "done",
        ],
    );
    of_columns(
        &session,
        20,
        &[
            "top of it",
            "> for i in 1 2 3; do",
            " echo a line that wr",
            "aps $i",
            "echo another",
            "done",
        ],
    );
    of_columns(&session, 90, &whole);
}

#[test]
fn bash_s_lines_entered_before_the_last_stay_through_a_resize() {
    let Some(session) = bash("bash-entered") else {
        return;
    };
    until(&session, &["top of it", ">"]);
    session.send("for i in 1 2 3; do\r");
    until(&session, &["top of it", "> for i in 1 2 3; do", "+"]);
    session.send("echo a line that wraps $i");
    let first = ["top of it", "> for i in 1 2 3; do"];
    let of = |last: &[&'static str]| [&first[..], last].concat();
    until(&session, &of(&["+ echo a line that wraps $i"]));
    of_columns(&session, 22, &of(&["+ echo a line that wra", "ps $i"]));
    of_columns(&session, 90, &of(&["+ echo a line that wraps $i"]));
}

#[test]
fn fish_s_prompt_of_two_lines_keeps_them_through_a_resize() {
    let Some(fish) = found(&[
        "/opt/homebrew/bin/fish",
        "/usr/local/bin/fish",
        "/usr/bin/fish",
    ]) else {
        eprintln!("no fish here");
        return;
    };
    keeps_its_prompt(&shell(
        "fish",
        &fish,
        ".config/fish/config.fish",
        "function fish_prompt; echo 'top of it'; echo -n '> '; end\nfunction fish_greeting; end\n",
    ));
}
