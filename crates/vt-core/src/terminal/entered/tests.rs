//! The commands' lines as they start, and the own shell's notes.

use super::*;
use crate::parser::Parser;
use crate::terminal::Options;

const OWN: &str = ";lokyr_token=0f1e2d";

/// A terminal of `cols` columns whose own shell's token is [`OWN`]'s, which
/// tells the lines of the commands that start.
fn terminal(cols: u16) -> Terminal {
    let mut terminal = Terminal::new(cols, 8, Options::default());
    terminal.set_shell_token(Some("0f1e2d"));
    terminal.set_tells_entered(true);
    terminal
}

fn feed(terminal: &mut Terminal, bytes: impl AsRef<[u8]>) {
    Parser::new().advance(terminal, bytes.as_ref());
}

/// A prompt, `$ `, and the line `typed` entered at it, of marks of the
/// option `own`, whose output's mark tells `told`.
fn ran(own: &str, typed: &str, told: Option<&str>) -> String {
    let told = told.map_or_default(|told| format!(";cmdline_url={told}"));
    format!(
        "\x1b]133;A{own}\x07$ \x1b]133;B{own}\x07{typed}\r\n\x1b]133;C{told}{own}\x07\x1b]133;D;0{own}\x07"
    )
}

/// The lines that wait, of `terminal`.
fn lines(terminal: &mut Terminal) -> Vec<String> {
    terminal
        .take_entered()
        .into_iter()
        .map(|entered| entered.line)
        .collect()
}

#[test]
fn a_command_s_line_waits_from_its_start_as_the_shell_told_it_or_as_the_screen_shows_it() {
    let mut terminal = terminal(20);
    feed(&mut terminal, "\x1b]7;file://box/src\x07");
    feed(&mut terminal, ran(OWN, "git  log", Some("git%20%20log")));
    feed(&mut terminal, ran(OWN, "make test", None));
    // Wrapped over two rows.
    feed(&mut terminal, ran(OWN, "echo one two three four", None));
    let entered = terminal.take_entered();
    let told: Vec<(u64, &str, bool)> = entered
        .iter()
        .map(|entered| (entered.id, entered.line.as_str(), entered.own))
        .collect();
    assert_eq!(
        told,
        [
            (1, "git  log", true),
            (2, "make test", true),
            (3, "echo one two three four", true),
        ]
    );
    assert_eq!(entered[0].folder.as_ref().unwrap().path, "/src");
    // Each once.
    assert!(terminal.take_entered().is_empty());
}

#[test]
fn a_clear_that_a_command_runs_takes_nothing_of_its_line_away() {
    let mut terminal = terminal(20);
    feed(
        &mut terminal,
        format!(
            "\x1b]133;A{OWN}\x07$ \x1b]133;B{OWN}\x07clear\r\n\x1b]133;C{OWN}\x07\x1b[H\x1b[2J\x1b[3J"
        ),
    );
    assert_eq!(lines(&mut terminal), ["clear"]);
}

#[test]
fn a_line_keeps_the_space_typed_before_it_which_the_screen_shows_where_the_shell_lost_it() {
    let mut terminal = terminal(30);
    feed(&mut terminal, ran(OWN, " token x", Some("%20token%20x")));
    // As zsh tells it of `hist_reduce_blanks`.
    feed(&mut terminal, ran(OWN, "  token   x", Some("token%20x")));
    feed(&mut terminal, ran(OWN, " token x", None));
    // The spaces after a line go, but one that a backslash escapes.
    feed(&mut terminal, ran(OWN, "ls ", Some("ls%20")));
    feed(&mut terminal, ran(OWN, "cd a\\ ", Some("cd%20a%5C%20")));
    feed(
        &mut terminal,
        ran(OWN, "echo \\\\ ", Some("echo%20%5C%5C%20")),
    );
    assert_eq!(
        lines(&mut terminal),
        [
            " token x",
            " token x",
            " token x",
            "ls",
            "cd a\\ ",
            "echo \\\\"
        ]
    );
}

#[test]
fn a_line_that_is_not_known_whole_or_that_the_screen_hid_is_none() {
    let mut terminal = terminal(30);
    // Several lines, told or on the screen, whose second prompt, a blank
    // row aside, tells them.
    feed(&mut terminal, ran(OWN, "for\r\n> do", Some("for%0Ado")));
    feed(&mut terminal, ran(OWN, "for\r\n> do", None));
    // The line that a `!!` stands for, which bash prints under it.
    feed(&mut terminal, ran(OWN, "!!\r\nls", None));
    // A control character, bytes of no text, and one past the bound.
    feed(&mut terminal, ran(OWN, "a^Ib", Some("a%09b")));
    feed(&mut terminal, ran(OWN, "a", Some("a%FF")));
    feed(
        &mut terminal,
        ran(OWN, "x", Some(&"x".repeat(MOST_LINE + 1))),
    );
    // Typed while the shell showed none of it.
    feed(&mut terminal, ran(OWN, "", Some("secret")));
    feed(&mut terminal, ran(OWN, "", None));
    assert_eq!(lines(&mut terminal), Vec::<String>::new());
    // A blank row between a line and its output is none of it.
    feed(&mut terminal, ran(OWN, "ls\r\n", None));
    assert_eq!(lines(&mut terminal), ["ls"]);
}

#[test]
fn a_prompt_drawn_shorter_as_its_line_is_entered_leaves_the_line() {
    let mut terminal = terminal(40);
    // A prompt of two rows, which goes back to its first row as the line is
    // entered, and draws one sign and the line there.
    feed(
        &mut terminal,
        format!(
            "\x1b]133;A{OWN}\x07~/src/web\r\n>> \x1b]133;B{OWN}\x07ls -l\x1b[A\r\x1b[J> ls -l\r\n\x1b]133;C;cmdline_url=ls%20-l{OWN}\x07"
        ),
    );
    assert_eq!(lines(&mut terminal), ["ls -l"]);
}

#[test]
fn a_line_of_no_token_is_another_s_and_an_archive_s_none() {
    let mut terminal = terminal(20);
    feed(&mut terminal, ran(OWN, "ls", None));
    feed(&mut terminal, ran("", "rm x", Some("rm%20x")));
    feed(&mut terminal, ran(";lokyr_token=0f", "rm y", None));
    let told: Vec<(String, bool)> = terminal
        .take_entered()
        .into_iter()
        .map(|entered| (entered.line, entered.own))
        .collect();
    assert_eq!(
        told,
        [
            ("ls".to_owned(), true),
            ("rm x".to_owned(), false),
            ("rm y".to_owned(), false)
        ]
    );
    // An archive read back tells none of its commands.
    terminal.set_reading_archive(true);
    feed(&mut terminal, ran("", "old", None));
    terminal.end_reading_archive();
    assert!(terminal.take_entered().is_empty());
}

#[test]
fn the_lines_that_wait_are_bounded_and_none_of_a_terminal_that_tells_none() {
    let mut terminal = terminal(20);
    for at in 0..MOST_ENTERED + 3 {
        feed(&mut terminal, ran(OWN, &format!("echo {at}"), None));
    }
    let kept = terminal.take_entered();
    assert_eq!(kept.len(), MOST_ENTERED);
    assert_eq!(kept[0].line, "echo 3");
    // Off, those that wait go, and none comes.
    feed(&mut terminal, ran(OWN, "ls", None));
    terminal.set_tells_entered(false);
    feed(&mut terminal, ran(OWN, "ls", None));
    assert!(terminal.take_entered().is_empty());
    // A reset keeps the ask and the lines.
    terminal.set_tells_entered(true);
    feed(&mut terminal, ran(OWN, "one", None));
    feed(&mut terminal, "\x1bc");
    feed(&mut terminal, ran(OWN, "two", None));
    assert_eq!(lines(&mut terminal), ["one", "two"]);
}

#[test]
fn the_own_shell_s_note_tells_its_history_and_its_folders() {
    let mut terminal = terminal(20);
    assert_eq!(terminal.shell_note(), None);
    feed(
        &mut terminal,
        format!(
            "\x1b]133;E{OWN};pid=12;shell=zsh;completes=1;idle_escape=1;histfile_url=/Users/a%20b/.zsh_history;path_url=/bin:/usr/bin\x07"
        ),
    );
    let zsh = ShellNote {
        pid: 12,
        shell: "zsh".to_owned(),
        history: Some("/Users/a b/.zsh_history".to_owned()),
        path: Some("/bin:/usr/bin".to_owned()),
        completes: true,
        idle_escape: true,
    };
    assert_eq!(terminal.shell_note().as_deref(), Some(&zsh));
    // It marks no prompt, and leaves the note of the token before one.
    assert!(terminal.commands().is_empty());
    feed(
        &mut terminal,
        format!("\x1b]133;T{OWN}\x07\x1b]133;E{OWN};pid=12\x07\x1b]133;A\x07$ "),
    );
    assert!(!terminal.last_command().unwrap().foreign);
    // Another shell started in it, of its own note, then the first again,
    // of its process alone; and a reset between.
    feed(
        &mut terminal,
        format!("\x1b]133;E{OWN};pid=30;shell=bash\x07"),
    );
    let bash = terminal.shell_note().unwrap();
    assert_eq!((bash.shell.as_str(), &bash.history), ("bash", &None));
    assert!(!bash.completes && !bash.idle_escape);
    feed(&mut terminal, format!("\x1bc\x1b]133;E{OWN};pid=12\x07"));
    assert_eq!(terminal.shell_note().as_deref(), Some(&zsh));
    // A process that told none has none.
    feed(&mut terminal, format!("\x1b]133;E{OWN};pid=31\x07"));
    assert_eq!(terminal.shell_note(), None);
}

#[test]
fn a_note_of_no_token_or_of_no_path_tells_nothing() {
    let mut terminal = terminal(20);
    // A program's output, of no token or of another.
    feed(
        &mut terminal,
        "\x1b]133;E;pid=1;shell=zsh;histfile_url=/x\x07\x1b]133;E;lokyr_token=0f;pid=1;shell=zsh\x07",
    );
    assert_eq!(terminal.shell_note(), None);
    // A path of a control character, of bytes of no text or past its bound
    // is none.
    for path in [
        "/a%0Ab".to_owned(),
        "/%FF".to_owned(),
        "x".repeat(MOST_FILE + 1),
    ] {
        feed(
            &mut terminal,
            format!("\x1b]133;E{OWN};pid=1;shell=zsh;histfile_url={path}\x07"),
        );
        assert_eq!(terminal.shell_note().unwrap().history, None);
    }
    // The notes kept are bounded: the oldest goes.
    for pid in 1..=MOST_NOTES + 1 {
        feed(
            &mut terminal,
            format!("\x1b]133;E{OWN};pid={pid};shell=zsh\x07"),
        );
    }
    feed(&mut terminal, format!("\x1b]133;E{OWN};pid=1\x07"));
    assert_eq!(terminal.shell_note(), None);
    feed(&mut terminal, format!("\x1b]133;E{OWN};pid=2\x07"));
    assert_eq!(terminal.shell_note().unwrap().pid, 2);
    // A new token lets go of them.
    terminal.set_shell_token(Some("other"));
    assert_eq!(terminal.shell_note(), None);
}
