//! The prompt rows of the block whose output the view's top shows, pinned
//! over the view's first rows.

use crate::page::{Content, Scrollback};
use crate::parser::Parser;
use crate::terminal::{Options, Scroll, Snapshot, StickyWhileRunning, Terminal};

fn feed(terminal: &mut Terminal, text: &str) {
    Parser::new().advance(terminal, text.as_bytes());
}

/// A command of a prompt of `prompt_rows` rows, the last `$ `, its line
/// `line` and its output `lines` rows of numbers from 1, ended.
fn command(prompt_rows: usize, line: &str, lines: usize) -> String {
    let mut text = String::from("\x1b]133;A\x07");
    for row in 1..prompt_rows {
        text.push_str(&format!("user {row} ~/dir\r\n"));
    }
    text.push_str(&format!("$ \x1b]133;B\x07{line}\r\n\x1b]133;C\x07"));
    for n in 1..=lines {
        text.push_str(&format!("{line} {n}\r\n"));
    }
    text.push_str("\x1b]133;D;0\x07");
    text
}

/// The text of `snapshot`'s line `y`, without the spaces that end it.
fn text(snapshot: &Snapshot, y: u16) -> String {
    let text: String = snapshot
        .line(y)
        .cells()
        .iter()
        .map(|cell| match cell.content() {
            Content::Char(c) if c != '\0' => c,
            _ => ' ',
        })
        .collect();
    text.trim_end().to_owned()
}

/// The pinned rows' texts of `terminal`'s snapshot updated now.
fn pinned(terminal: &mut Terminal, snapshot: &mut Snapshot) -> Vec<String> {
    terminal.snapshot(snapshot);
    snapshot.sticky().map_or_else(Vec::new, |sticky| {
        (0..sticky.rows()).map(|y| text(sticky, y)).collect()
    })
}

/// A terminal of 40 columns and 10 rows of `ls`, of a prompt of two rows
/// and 50 rows of output, then the prompt where the user types; the
/// snapshots pin the prompt rows.
fn terminal() -> Terminal {
    let options = Options {
        scrollback: Scrollback {
            limit: 1 << 30,
            budget: None,
        },
        ..Options::default()
    };
    let mut terminal = Terminal::new(40, 10, options);
    feed(&mut terminal, &command(2, "ls", 50));
    feed(&mut terminal, "\x1b]133;A\x07$ \x1b]133;B\x07");
    terminal.set_sticky_prompts(true);
    terminal
}

#[test]
fn a_block_s_prompt_rows_pin_while_its_output_fills_the_view_s_top() {
    let mut terminal = terminal();
    let mut snapshot = Snapshot::default();
    let ls = terminal.commands()[0].clone();
    let prompt = ls.prompt.unwrap().1;
    let output = ls.output.unwrap().1;
    // At the screen, `ls`' output fills it: its prompt's two rows pinned.
    assert_eq!(
        pinned(&mut terminal, &mut snapshot),
        ["user 1 ~/dir", "$ ls"]
    );
    assert_eq!(snapshot.sticky_prompt(), Some((ls.id, prompt)));
    // Up, the output's rows at the top, the same rows.
    terminal.scroll_viewport(Scroll::Row(output + 5));
    assert_eq!(
        pinned(&mut terminal, &mut snapshot),
        ["user 1 ~/dir", "$ ls"]
    );
    assert_eq!(text(&snapshot, 0), "ls 6");
    terminal.scroll_viewport(Scroll::Row(output));
    assert_eq!(pinned(&mut terminal, &mut snapshot).len(), 2);
    // The prompt's first row gone, the command's line at the top: pinned
    // already, over it, as a sticky header.
    terminal.scroll_viewport(Scroll::Row(output - 1));
    assert_eq!(
        pinned(&mut terminal, &mut snapshot),
        ["user 1 ~/dir", "$ ls"]
    );
    // The prompt's first row at the top pins nothing.
    terminal.scroll_viewport(Scroll::Row(prompt));
    assert!(pinned(&mut terminal, &mut snapshot).is_empty());
    assert_eq!(snapshot.sticky_prompt(), None);
    // Not asked for, none; nor on the alternate screen.
    terminal.scroll_viewport(Scroll::Row(output + 5));
    terminal.set_sticky_prompts(false);
    assert!(pinned(&mut terminal, &mut snapshot).is_empty());
    terminal.set_sticky_prompts(true);
    assert_eq!(pinned(&mut terminal, &mut snapshot).len(), 2);
    feed(&mut terminal, "\x1b[?1049h");
    assert!(pinned(&mut terminal, &mut snapshot).is_empty());
    feed(&mut terminal, "\x1b[?1049l");
    // RIS keeps the embedder's ask.
    feed(&mut terminal, "\x1bc");
    feed(&mut terminal, &command(1, "seq", 30));
    feed(&mut terminal, "\x1b]133;A\x07$ \x1b]133;B\x07");
    assert_eq!(pinned(&mut terminal, &mut snapshot), ["$ seq"]);
}

#[test]
fn a_long_prompt_pins_its_first_three_rows_and_a_short_view_fewer() {
    let mut terminal = Terminal::new(40, 10, Options::default());
    feed(&mut terminal, &command(5, "make", 30));
    feed(&mut terminal, "\x1b]133;A\x07$ \x1b]133;B\x07");
    terminal.set_sticky_prompts(true);
    let mut snapshot = Snapshot::default();
    assert_eq!(
        pinned(&mut terminal, &mut snapshot),
        ["user 1 ~/dir", "user 2 ~/dir", "user 3 ~/dir"]
    );
    // A view of three rows pins two, so that one row shows.
    terminal.resize(40, 3);
    assert_eq!(pinned(&mut terminal, &mut snapshot).len(), 2);
}

#[test]
fn a_prompt_s_empty_first_line_pins_from_its_first_row_of_text() {
    let mut terminal = Terminal::new(40, 10, Options::default());
    // A theme's empty line before its prompt, of two rows of text, the
    // command's line wrapped on two rows: its three rows of text pinned,
    // the command's line whole, as the empty line's row is not.
    let line = format!("echo {}", "x".repeat(40));
    let mut text = String::from("\x1b]133;A\x07\r\nuser ~/dir\r\n$ \x1b]133;B\x07");
    text.push_str(&format!("{line}\r\n\x1b]133;C\x07"));
    for n in 1..=30 {
        text.push_str(&format!("out {n}\r\n"));
    }
    text.push_str("\x1b]133;D;0\x07");
    feed(&mut terminal, &text);
    feed(&mut terminal, "\x1b]133;A\x07\r\n$ \x1b]133;B\x07");
    terminal.set_sticky_prompts(true);
    let mut snapshot = Snapshot::default();
    let echo = terminal.commands()[0].clone();
    let start = echo.prompt.unwrap().1;
    assert_eq!(
        pinned(&mut terminal, &mut snapshot),
        ["user ~/dir", &format!("$ {}", &line[..38]), &line[38..]]
    );
    // A click on them scrolls to the block's first row, its empty one.
    assert_eq!(snapshot.sticky_prompt(), Some((echo.id, start)));
    // The empty row alone gone above the view, the prompt's text at its
    // top: nothing pinned, as the prompt shows whole.
    terminal.scroll_viewport(Scroll::Row(start + 1));
    assert!(pinned(&mut terminal, &mut snapshot).is_empty());
    terminal.scroll_viewport(Scroll::Row(start + 2));
    assert_eq!(pinned(&mut terminal, &mut snapshot).len(), 3);
}

#[test]
fn the_pinned_rows_carry_their_gutter_s_marks_and_their_block() {
    use crate::page::Rgb;
    use crate::terminal::GutterKind;
    let mut terminal = Terminal::new(40, 10, Options::default());
    feed(&mut terminal, &command(2, "make", 30));
    // A failed command, its prompt of two rows, then the prompt where the
    // user types.
    let failed = command(2, "false", 30).replace("133;D;0", "133;D;1");
    feed(&mut terminal, &failed);
    feed(&mut terminal, "\x1b]133;A\x07$ \x1b]133;B\x07");
    terminal.set_sticky_prompts(true);
    let commands = terminal.commands();
    let (make, fails) = (&commands[0], &commands[1]);
    let red = Rgb { r: 255, g: 0, b: 0 };
    // A laid mark on the failed command's line, its prompt's second row,
    // and one on its output's tenth row.
    let output = fails.output.unwrap().1;
    assert!(terminal.mark_gutter(1, output - 1, red));
    assert!(terminal.mark_gutter(2, output + 9, red));
    let mut snapshot = Snapshot::default();
    terminal.scroll_viewport(Scroll::Row(output + 5));
    assert_eq!(
        pinned(&mut terminal, &mut snapshot),
        ["user 1 ~/dir", "$ false"]
    );
    let sticky = snapshot.sticky().unwrap();
    // The command's mark at its prompt's row, the laid one at the line's;
    // not the one of the output's row under them.
    let marks: Vec<_> = sticky
        .gutter()
        .iter()
        .map(|mark| (mark.row, mark.kind))
        .collect();
    assert_eq!(marks, [(0, GutterKind::Failed), (1, GutterKind::Laid(red))]);
    // Its block, of the view's rows, from above the view to past it, as
    // the view shows it.
    let block = snapshot
        .blocks()
        .iter()
        .find(|block| block.id == fails.id)
        .copied()
        .unwrap();
    assert!(block.first < 0);
    assert_eq!(sticky.blocks(), [block]);
    assert_eq!(block.kind, Some(GutterKind::Failed));
    // The block of `make`, which succeeded, pushed up by its end: its own
    // block, of its last row at the pinned rows' last.
    let output = make.output.unwrap().1;
    terminal.scroll_viewport(Scroll::Row(output + 29));
    pinned(&mut terminal, &mut snapshot);
    let sticky = snapshot.sticky().unwrap();
    assert!(snapshot.sticky_pushed());
    assert_eq!(sticky.blocks().len(), 1);
    assert_eq!(sticky.blocks()[0].id, make.id);
    assert_eq!(sticky.blocks()[0].last, i32::from(sticky.rows()) - 1);
    // Its prompt's first row, of its mark, not pinned.
    assert_eq!(pinned(&mut terminal, &mut snapshot), ["$ make"]);
    assert!(snapshot.sticky().unwrap().gutter().is_empty());
}

#[test]
fn the_block_s_end_pushes_its_pinned_rows_up_off_the_next_block() {
    let mut terminal = terminal();
    feed(&mut terminal, "seq\r\n\x1b]133;C\x07");
    for n in 1..=20 {
        feed(&mut terminal, &format!("seq {n}\r\n"));
    }
    feed(
        &mut terminal,
        "\x1b]133;D;0\x07\x1b]133;A\x07$ \x1b]133;B\x07",
    );
    let mut snapshot = Snapshot::default();
    let ls = terminal.commands()[0].clone();
    let prompt = ls.prompt.unwrap().1;
    let end = ls.end.unwrap().1;
    // The block's last two rows at the top: both rows pinned.
    terminal.scroll_viewport(Scroll::Row(end - 2));
    assert_eq!(
        pinned(&mut terminal, &mut snapshot),
        ["user 1 ~/dir", "$ ls"]
    );
    // Its last row alone: the command's line alone, which the next
    // block's prompt shows under.
    terminal.scroll_viewport(Scroll::Row(end - 1));
    assert_eq!(pinned(&mut terminal, &mut snapshot), ["$ ls"]);
    assert_eq!(snapshot.sticky_prompt(), Some((ls.id, prompt)));
    assert_eq!(text(&snapshot, 0), "ls 50");
    assert_eq!(text(&snapshot, 1), "$ seq");
    // The next block's prompt at the top pins nothing.
    terminal.scroll_viewport(Scroll::Row(end));
    assert!(pinned(&mut terminal, &mut snapshot).is_empty());
}

#[test]
fn at_a_share_of_a_row_the_prompt_rows_pin_at_once_and_their_push_moves_with_the_rows() {
    let mut terminal = terminal();
    feed(&mut terminal, "seq\r\n\x1b]133;C\x07");
    for n in 1..=20 {
        feed(&mut terminal, &format!("seq {n}\r\n"));
    }
    feed(
        &mut terminal,
        "\x1b]133;D;0\x07\x1b]133;A\x07$ \x1b]133;B\x07",
    );
    let mut snapshot = Snapshot::default();
    let ls = terminal.commands()[0].clone();
    let prompt = ls.prompt.unwrap().1;
    let end = ls.end.unwrap().1;
    // The prompt's first row at the top pins nothing; a share of a row
    // past it, partly above the view, pins its rows at once, which stay at
    // the view's top.
    terminal.scroll_viewport(Scroll::Row(prompt));
    assert!(pinned(&mut terminal, &mut snapshot).is_empty());
    terminal.scroll_viewport_by(-0.25);
    assert_eq!(
        pinned(&mut terminal, &mut snapshot),
        ["user 1 ~/dir", "$ ls"]
    );
    assert!(!snapshot.sticky_pushed());
    // Far from the block's end, the same.
    terminal.scroll_viewport(Scroll::Row(end - 10));
    terminal.scroll_viewport_by(-0.5);
    assert_eq!(pinned(&mut terminal, &mut snapshot).len(), 2);
    assert!(!snapshot.sticky_pushed());
    // The block's last two rows at the top: its end pushes them, so that
    // they move up with the rows; then its last row alone.
    terminal.scroll_viewport(Scroll::Row(end - 2));
    terminal.scroll_viewport_by(-0.5);
    assert_eq!(pinned(&mut terminal, &mut snapshot).len(), 2);
    assert!(snapshot.sticky_pushed());
    terminal.scroll_viewport(Scroll::Row(end - 1));
    terminal.scroll_viewport_by(-0.5);
    assert_eq!(pinned(&mut terminal, &mut snapshot), ["$ ls"]);
    assert!(snapshot.sticky_pushed());
    // The next block's prompt a share past the top: its own row pinned at
    // once, which its long block does not push.
    terminal.scroll_viewport(Scroll::Row(end));
    terminal.scroll_viewport_by(-0.5);
    assert_eq!(pinned(&mut terminal, &mut snapshot), ["$ seq"]);
    assert!(!snapshot.sticky_pushed());
}

#[test]
fn a_command_that_did_not_end_ends_its_pinned_rows_at_the_next_prompt() {
    let options = Options {
        scrollback: Scrollback {
            limit: 1 << 30,
            budget: None,
        },
        ..Options::default()
    };
    let mut terminal = Terminal::new(40, 10, options);
    // `make` of no end's mark, then `seq`, then the prompt.
    feed(
        &mut terminal,
        "\x1b]133;A\x07user ~/dir\r\n$ \x1b]133;B\x07make\r\n\x1b]133;C\x07",
    );
    for n in 1..=30 {
        feed(&mut terminal, &format!("make {n}\r\n"));
    }
    feed(&mut terminal, &command(1, "seq", 20));
    feed(&mut terminal, "\x1b]133;A\x07$ \x1b]133;B\x07");
    terminal.set_sticky_prompts(true);
    let mut snapshot = Snapshot::default();
    let next = terminal.commands()[1].prompt.unwrap().1;
    terminal.scroll_viewport(Scroll::Row(next - 2));
    assert_eq!(
        pinned(&mut terminal, &mut snapshot),
        ["user ~/dir", "$ make"]
    );
    terminal.scroll_viewport(Scroll::Row(next - 1));
    assert_eq!(pinned(&mut terminal, &mut snapshot), ["$ make"]);
    assert_eq!(text(&snapshot, 1), "$ seq");
}

#[test]
fn a_running_command_s_rows_pin_only_as_the_view_leaves_the_screen() {
    let options = Options {
        scrollback: Scrollback {
            limit: 1 << 30,
            budget: None,
        },
        ..Options::default()
    };
    let mut terminal = Terminal::new(40, 10, options);
    // `git log` that runs, its pager on the primary screen at the screen's
    // top, of no end's mark yet.
    feed(
        &mut terminal,
        "\x1b]133;A\x07$ \x1b]133;B\x07git log\r\n\x1b]133;C\x07",
    );
    for n in 1..=30 {
        feed(&mut terminal, &format!("commit {n}\r\n"));
    }
    feed(&mut terminal, "\x1b[H\x1b[2Jcommit 1\r\nAuthor\r\n");
    terminal.set_sticky_prompts(true);
    let mut snapshot = Snapshot::default();
    // At the screen, what the pager draws stays in sight.
    assert!(pinned(&mut terminal, &mut snapshot).is_empty());
    assert_eq!(text(&snapshot, 0), "commit 1");
    // Scrolled into the scrollback, its output: its rows pinned.
    let output = terminal.commands()[0].output.unwrap().1;
    terminal.scroll_viewport(Scroll::Row(output + 3));
    assert_eq!(pinned(&mut terminal, &mut snapshot), ["$ git log"]);
    // Ended, at the screen too, the view's top of its output.
    terminal.scroll_viewport(Scroll::Bottom);
    feed(&mut terminal, "\x1b]133;D;0\x07");
    assert_eq!(pinned(&mut terminal, &mut snapshot), ["$ git log"]);
}

#[test]
fn a_running_command_s_lines_that_scroll_keep_its_rows_pinned_at_the_screen() {
    let options = Options {
        scrollback: Scrollback {
            limit: 1 << 30,
            budget: None,
        },
        ..Options::default()
    };
    let mut terminal = Terminal::new(40, 10, options);
    // A build that runs: its lines scroll past its prompt under a
    // progress of two lines that it draws again below them, a row up of
    // its own each time, at the screen's top too while its prompt shows.
    feed(
        &mut terminal,
        "\x1b]133;A\x07$ \x1b]133;B\x07cargo build\r\n\x1b]133;C\x07",
    );
    for n in 1..=30 {
        feed(&mut terminal, &format!("\x1b[KCompiling crate{n}\r\n"));
        feed(
            &mut terminal,
            &format!("\x1b[KBuilding {n}/30\r\n\x1b[Kstatus\r\x1b[1A"),
        );
    }
    terminal.set_sticky_prompts(true);
    let mut snapshot = Snapshot::default();
    assert_eq!(pinned(&mut terminal, &mut snapshot), ["$ cargo build"]);
    // A `clear` of its own, of the cursor home: what it draws at the top
    // stays in sight.
    feed(&mut terminal, "\x1b[H\x1b[2Jdone\r\n");
    assert!(pinned(&mut terminal, &mut snapshot).is_empty());
    // The next command draws of its own: its lines that scroll pin its
    // prompt's rows again.
    feed(
        &mut terminal,
        "\x1b]133;D;0\x07\x1b]133;A\x07$ \x1b]133;B\x07make\r\n\x1b]133;C\x07",
    );
    for n in 1..=30 {
        feed(&mut terminal, &format!("cc file{n}.c\r\n"));
    }
    assert_eq!(pinned(&mut terminal, &mut snapshot), ["$ make"]);
    // The alternate screen's drawing at its top is not the primary's.
    feed(&mut terminal, "\x1b[?1049h\x1b[H\x1b[2Jvim\x1b[?1049l");
    assert_eq!(pinned(&mut terminal, &mut snapshot), ["$ make"]);
}

#[test]
fn while_a_command_runs_its_rows_pin_as_the_mode_says() {
    let options = Options {
        scrollback: Scrollback {
            limit: 1 << 30,
            budget: None,
        },
        ..Options::default()
    };
    // A build whose lines scroll past its prompt, a pager that draws at the
    // screen's top, and one that prints its page line after line once it
    // has the keys send it the application's sequences, as `less -X`
    // does, each running at the screen.
    let build = |terminal: &mut Terminal| {
        feed(
            terminal,
            "\x1b]133;A\x07$ \x1b]133;B\x07cargo build\r\n\x1b]133;C\x07",
        );
        for n in 1..=30 {
            feed(terminal, &format!("Compiling crate{n}\r\n"));
        }
    };
    let pager = |terminal: &mut Terminal| {
        feed(
            terminal,
            "\x1b]133;A\x07$ \x1b]133;B\x07git log\r\n\x1b]133;C\x07",
        );
        for n in 1..=30 {
            feed(terminal, &format!("commit {n}\r\n"));
        }
        feed(terminal, "\x1b[H\x1b[2Jcommit 1\r\nAuthor\r\n");
    };
    let pages_by_lines = |terminal: &mut Terminal| {
        feed(
            terminal,
            "\x1b]133;A\x07$ \x1b]133;B\x07less -X\r\n\x1b]133;C\x07\x1b[?1h\x1b=\r",
        );
        for n in 1..=9 {
            feed(terminal, &format!("line {n}\r\n"));
        }
        feed(terminal, "\x1b[7mlong.txt\x1b[27m\x1b[K");
    };
    let build_rows: &[&str] = &["$ cargo build"];
    let pager_rows: &[&str] = &["$ git log"];
    let by_lines_rows: &[&str] = &["$ less -X"];
    for (mode, builds, pages, by_lines) in [
        (StickyWhileRunning::Auto, build_rows, &[][..], &[][..]),
        (
            StickyWhileRunning::Always,
            build_rows,
            pager_rows,
            by_lines_rows,
        ),
        (StickyWhileRunning::Never, &[][..], &[][..], &[][..]),
    ] {
        for (run, running) in [
            (&build as &dyn Fn(&mut Terminal), builds),
            (&pager, pages),
            (&pages_by_lines, by_lines),
        ] {
            let mut terminal = Terminal::new(40, 10, options.clone());
            run(&mut terminal);
            terminal.set_sticky_prompts(true);
            terminal.set_sticky_while_running(mode);
            let mut snapshot = Snapshot::default();
            assert_eq!(pinned(&mut terminal, &mut snapshot), running, "{mode:?}");
            // Ended, every mode pins its rows.
            feed(&mut terminal, "\x1b]133;D;0\x07");
            assert_eq!(pinned(&mut terminal, &mut snapshot).len(), 1, "{mode:?}");
        }
    }
}

#[test]
fn a_nested_shell_s_line_editor_keeps_the_rows_pinned_and_its_pager_hides_them() {
    let options = Options {
        scrollback: Scrollback {
            limit: 1 << 30,
            budget: None,
        },
        ..Options::default()
    };
    let mut terminal = Terminal::new(40, 10, options);
    terminal.set_sticky_prompts(true);
    terminal.set_sticky_while_running(StickyWhileRunning::Auto);
    feed(
        &mut terminal,
        "\x1b]133;A\x07$ \x1b]133;B\x07ssh host\r\n\x1b]133;C\x07",
    );
    // The remote shell, of no marks: its line editor has the keys send it
    // the application's sequences at each prompt, as `smkx`, and gives them
    // back as its command runs, as `rmkx`.
    let prompt = "\x1b[?1h\x1b=remote$ ";
    for _ in 0..3 {
        feed(&mut terminal, &format!("{prompt}seq 12\x1b[?1l\x1b>\r\n"));
        for line in 1..=12 {
            feed(&mut terminal, &format!("{line}\r\n"));
        }
    }
    feed(&mut terminal, prompt);
    let mut snapshot = Snapshot::default();
    assert_eq!(pinned(&mut terminal, &mut snapshot), ["$ ssh host"]);
    // A page of `less -X` of the remote shell's, printed line after line
    // once it has the keys: what it prints stays in sight.
    feed(&mut terminal, "less -X\x1b[?1l\x1b>\r\n\x1b[?1h\x1b=\r");
    for n in 1..=9 {
        feed(&mut terminal, &format!("line {n}\r\n"));
    }
    feed(&mut terminal, "\x1b[7mlong.txt\x1b[27m\x1b[K");
    assert!(pinned(&mut terminal, &mut snapshot).is_empty());
    // As it quits, it gives the keys back; at the shell's next prompt, the
    // rows pin again.
    feed(&mut terminal, "\r\x1b[K\x1b[?1l\x1b>");
    assert_eq!(pinned(&mut terminal, &mut snapshot), ["$ ssh host"]);
    feed(&mut terminal, prompt);
    assert_eq!(pinned(&mut terminal, &mut snapshot), ["$ ssh host"]);
    // A soft reset gives them back too.
    feed(&mut terminal, "less -X\x1b[?1l\x1b>\r\n\x1b[?1h\x1b=\r");
    for n in 1..=9 {
        feed(&mut terminal, &format!("line {n}\r\n"));
    }
    assert!(pinned(&mut terminal, &mut snapshot).is_empty());
    feed(&mut terminal, "\x1b[!p");
    assert_eq!(pinned(&mut terminal, &mut snapshot), ["$ ssh host"]);
}

#[test]
fn a_running_command_s_clear_over_an_earlier_block_at_the_screen_s_top_unpins_its_rows() {
    let options = Options {
        scrollback: Scrollback {
            limit: 1 << 30,
            budget: None,
        },
        ..Options::default()
    };
    let mut terminal = Terminal::new(40, 10, options);
    // A short block whole at the screen's top, its prompt in sight, then a
    // command that clears the screen and prints past its own prompt.
    feed(&mut terminal, &command(1, "ls", 2));
    feed(
        &mut terminal,
        "\x1b]133;A\x07$ \x1b]133;B\x07clear; seq 1 50\r\n\x1b]133;C\x07\x1b[H\x1b[2J",
    );
    for n in 1..=50 {
        feed(&mut terminal, &format!("{n}\r\n"));
    }
    terminal.set_sticky_prompts(true);
    let mut snapshot = Snapshot::default();
    // At the screen, what it drew from the top stays in sight.
    assert!(pinned(&mut terminal, &mut snapshot).is_empty());
    // Scrolled up into its output, its rows pin.
    terminal.scroll_viewport(Scroll::Up(5));
    assert_eq!(pinned(&mut terminal, &mut snapshot), ["$ clear; seq 1 50"]);
}
