//! A click in the command line: the arrows to the clicked character, or
//! the click itself, as the shell's prompt announced.

use super::*;
use crate::parser::Parser;
use crate::terminal::Options;

/// A terminal of `cols` columns fed `bytes`.
fn fed(cols: u16, bytes: &str) -> Terminal {
    let mut terminal = Terminal::new(cols, 6, Options::default());
    Parser::new().advance(&mut terminal, bytes.as_bytes());
    terminal
}

/// The click at column `x` of the screen's row `y` of `terminal`.
fn click(terminal: &Terminal, x: u16, y: u16) -> Option<PromptClick> {
    terminal.prompt_click(x, terminal.origin().row(y))
}

/// A prompt of `options`, `$ `, and the input `typed` after it.
fn prompt(options: &str, typed: &str) -> String {
    format!("\x1b]133;A{options}\x07$ \x1b]133;B\x07{typed}")
}

#[test]
fn nothing_moves_of_a_shell_that_announced_nothing() {
    let terminal = fed(40, &prompt("", "echo hello"));
    assert_eq!(terminal.prompt_clicks(), None);
    assert_eq!(click(&terminal, 4, 0), None);
}

#[test]
fn a_click_sends_the_arrows_to_its_character_and_none_past_the_end() {
    // `echo hello` from column 2, the cursor at its end, column 12.
    let mut terminal = fed(40, &prompt(";cl=line", "echo hello"));
    assert_eq!(terminal.prompt_clicks(), Some(PromptClicks::Line));
    assert_eq!(click(&terminal, 4, 0), Some(PromptClick::Left(8)));
    // Past the end: at the end already.
    assert_eq!(click(&terminal, 30, 0), None);
    // On the prompt, and below the command line: nothing.
    assert_eq!(click(&terminal, 0, 0), None);
    assert_eq!(click(&terminal, 4, 2), None);
    // The cursor moved back to the `h`: a click past the end takes it to
    // the end.
    Parser::new().advance(&mut terminal, b"\x1b[8D");
    assert_eq!(click(&terminal, 30, 0), Some(PromptClick::Right(8)));
    assert_eq!(click(&terminal, 6, 0), Some(PromptClick::Right(2)));
}

#[test]
fn a_wide_character_is_one_arrow_its_second_half_too() {
    let terminal = fed(40, &prompt(";cl=line", "a漢b"));
    // `a` at 2, `漢` at 3 and 4, `b` at 5, the cursor at 6.
    assert_eq!(click(&terminal, 4, 0), Some(PromptClick::Left(2)));
    assert_eq!(click(&terminal, 3, 0), Some(PromptClick::Left(2)));
    assert_eq!(click(&terminal, 5, 0), Some(PromptClick::Left(1)));
}

#[test]
fn a_long_line_wrapped_over_rows_is_one_line() {
    // Ten columns: the prompt and 15 characters wrap into a second row.
    let terminal = fed(10, &prompt(";cl=line", "abcdefghijklmno"));
    let cursor = terminal.cursor();
    assert_eq!((cursor.x, cursor.y), (7, 1));
    // From the end, 15 characters in, to the `b`, the second.
    assert_eq!(click(&terminal, 3, 0), Some(PromptClick::Left(14)));
}

#[test]
fn the_line_s_arrows_stay_in_its_line_and_the_lines_arrows_cross_them() {
    // Two lines, the cursor at the second's end.
    let typed = "one\r\ntwo";
    let terminal = fed(40, &prompt(";cl=line", typed));
    assert_eq!(click(&terminal, 3, 0), None);
    assert_eq!(click(&terminal, 1, 1), Some(PromptClick::Left(2)));
    // Of `cl=m`, the line's end one arrow: from 7 steps in to 1.
    let terminal = fed(40, &prompt(";cl=m", typed));
    assert_eq!(terminal.prompt_clicks(), Some(PromptClicks::Lines));
    assert_eq!(click(&terminal, 3, 0), Some(PromptClick::Left(6)));
}

#[test]
fn click_events_hand_the_click_itself_before_the_arrows() {
    let terminal = fed(
        40,
        &format!("\r\n{}", prompt(";click_events=1;cl=line", "ls")),
    );
    assert_eq!(
        terminal.prompt_clicks(),
        Some(PromptClicks::Events { relative: false })
    );
    assert_eq!(
        click(&terminal, 3, 1),
        Some(PromptClick::Event { col: 4, row: 2 })
    );
    // Below the command line too, as the shell takes it; above the prompt,
    // nothing.
    assert_eq!(
        click(&terminal, 0, 3),
        Some(PromptClick::Event { col: 1, row: 4 })
    );
    assert_eq!(click(&terminal, 3, 0), None);
    // Of its row from the prompt's first.
    let terminal = fed(40, &format!("\r\n{}", prompt(";click_events=2", "ls")));
    assert_eq!(
        click(&terminal, 3, 1),
        Some(PromptClick::Event { col: 4, row: 1 })
    );
}

#[test]
fn nothing_moves_out_of_the_command_line_s_editing() {
    // Its command runs.
    let terminal = fed(40, &format!("{}\x1b]133;C\x07", prompt(";cl=line", "ls")));
    assert_eq!(click(&terminal, 2, 0), None);
    // A full-screen program's screen.
    let terminal = fed(40, &format!("{}\x1b[?1049h", prompt(";cl=line", "ls")));
    assert_eq!(click(&terminal, 2, 0), None);
}

#[test]
fn a_secondary_prompt_keeps_the_options_and_a_new_prompt_takes_its_own() {
    let mut terminal = fed(40, &prompt(";cl=line", "ls"));
    Parser::new().advance(&mut terminal, b"\x1b]133;A;k=s\x07");
    assert_eq!(terminal.prompt_clicks(), Some(PromptClicks::Line));
    Parser::new().advance(&mut terminal, b"\r\n\x1b]133;A\x07");
    assert_eq!(terminal.prompt_clicks(), None);
    Parser::new().advance(&mut terminal, b"\x1b]133;A;cl=other\x07");
    assert_eq!(terminal.prompt_clicks(), None);
}

/// What replaces the selection of `terminal` from column `from` to column
/// `to`, both of the screen's row `y`, as a key deletes or types over it.
fn replaced(
    terminal: &mut Terminal,
    (from, to): (u16, u16),
    y: u16,
) -> Option<(Option<PromptClick>, usize)> {
    let row = terminal.origin().row(y);
    terminal.select(
        (from, row),
        (to, row),
        crate::terminal::SelectionShape::Cells,
        crate::terminal::SelectionUnit::Cell,
        "",
    );
    terminal.command_line_selection()
}

#[test]
fn a_selection_in_the_command_line_goes_of_the_arrows_to_its_end_and_as_many_backspaces() {
    // `hel` of `echo hello`: two left arrows from the end, then three
    // Backspaces.
    let mut terminal = fed(40, &prompt(";cl=line", "echo hello"));
    assert_eq!(
        replaced(&mut terminal, (7, 9), 0),
        Some((Some(PromptClick::Left(2)), 3))
    );
    // To past the command's end: its characters alone, from the cursor.
    assert_eq!(replaced(&mut terminal, (7, 20), 0), Some((None, 5)));
    // A wide character one Backspace.
    let mut terminal = fed(40, &prompt(";cl=line", "a漢b"));
    assert_eq!(
        replaced(&mut terminal, (3, 4), 0),
        Some((Some(PromptClick::Left(1)), 1))
    );
    // Of a shell that takes the clicks too.
    let mut terminal = fed(40, &prompt(";click_events=1", "echo hello"));
    assert_eq!(
        replaced(&mut terminal, (2, 5), 0),
        Some((Some(PromptClick::Left(6)), 4))
    );
}

#[test]
fn a_selection_of_the_prompt_or_of_another_line_is_not_the_command_line_s() {
    let mut terminal = fed(40, &prompt(";cl=line", "echo hello"));
    assert_eq!(replaced(&mut terminal, (0, 4), 0), None);
    let typed = "one\r\ntwo";
    let mut terminal = fed(40, &prompt(";cl=line", typed));
    assert_eq!(replaced(&mut terminal, (2, 3), 0), None);
    // Of the lines' arrows: from 7 steps in to 2, one deleted.
    let mut terminal = fed(40, &prompt(";cl=m", typed));
    assert_eq!(
        replaced(&mut terminal, (3, 3), 0),
        Some((Some(PromptClick::Left(5)), 1))
    );
    // Of a shell that announced nothing, or a rectangle.
    let mut terminal = fed(40, &prompt("", "echo hello"));
    assert_eq!(replaced(&mut terminal, (7, 9), 0), None);
    let mut terminal = fed(40, &prompt(";cl=line", "echo hello"));
    let row = terminal.origin().row(0);
    terminal.select(
        (7, row),
        (9, row),
        crate::terminal::SelectionShape::Rectangle,
        crate::terminal::SelectionUnit::Cell,
        "",
    );
    assert_eq!(terminal.command_line_selection(), None);
}

/// `echo hello` after its prompt, then a right prompt, `main`, at column
/// 35 of 40, of the input's mark after it or not, and the cursor back at
/// the line's end, column 12, as zsh draws them.
fn with_right_prompt(input_after: bool) -> Terminal {
    let after = if input_after { "\x1b]133;B\x07" } else { "" };
    fed(
        40,
        &format!(
            "{}\x1b[23C\x1b]133;P;k=r\x07main{after}\x1b[27D",
            prompt(";cl=line", "echo hello")
        ),
    )
}

#[test]
fn a_right_prompt_is_no_part_of_the_command_line() {
    let mut terminal = with_right_prompt(true);
    assert_eq!(terminal.cursor().x, 12);
    for x in 35..39 {
        assert_eq!(terminal.cell(x, 0).semantic(), Semantic::Prompt, "{x}");
    }
    // The command line starts where its first `B` marked it.
    let row = terminal.origin().row(0);
    assert_eq!(terminal.commands().last().unwrap().input, Some((2, row)));
    // A click on it is a click past the input's end: at its end already.
    assert_eq!(click(&terminal, 36, 0), None);
    // A selection of it is no command line's; one past the text's end, of
    // blank cells alone, is.
    assert_eq!(replaced(&mut terminal, (35, 38), 0), None);
    assert_eq!(replaced(&mut terminal, (30, 38), 0), None);
    assert_eq!(replaced(&mut terminal, (9, 20), 0), Some((None, 3)));
    // What the user types goes on as input.
    Parser::new().advance(&mut terminal, b"!");
    assert_eq!(terminal.cell(12, 0).semantic(), Semantic::Input);
    // The cursor back at the `h`: a click on the right prompt takes it to
    // the end.
    Parser::new().advance(&mut terminal, b"\x1b[9D");
    assert_eq!(click(&terminal, 36, 0), Some(PromptClick::Right(9)));
}

#[test]
fn the_spaces_that_zsh_erases_with_are_no_part_of_the_command_line() {
    // zsh erases a character with `\b \b`: `echo hello` and three
    // Backspaces leave `echo he` and three spaces, the cursor at 9.
    let mut terminal = fed(
        40,
        &prompt(";cl=line", "echo hello\x08 \x08\x08 \x08\x08 \x08"),
    );
    assert_eq!(terminal.cursor().x, 9);
    // `he` to past the end: its two characters, from the cursor.
    assert_eq!(replaced(&mut terminal, (7, 20), 0), Some((None, 2)));
    // A click past the end: at the end already.
    assert_eq!(click(&terminal, 15, 0), None);
    // Control-W writes spaces over the word it takes: `echo hello world`,
    // Control-W, then a Backspace, leave `echo hello`.
    let mut terminal = fed(
        40,
        &prompt(
            ";cl=line",
            "echo hello world\x08\x08\x08\x08\x08     \x08\x08\x08\x08\x08\x08 \x08",
        ),
    );
    assert_eq!(terminal.cursor().x, 12);
    assert_eq!(replaced(&mut terminal, (7, 30), 0), Some((None, 5)));
    // Spaces typed within the line stay its characters.
    let mut terminal = fed(40, &prompt(";cl=line", "a  b"));
    assert_eq!(replaced(&mut terminal, (3, 5), 0), Some((None, 3)));
}

/// fish 4's prompt, as it draws it: its start of the clicks' events, its
/// input's mark, a right prompt of no mark at the row's end after a
/// carriage return, then the cursor back in the input, which `typed` fills.
fn fish(typed: &str) -> Terminal {
    fed(
        60,
        &format!(
            "\x1b]133;A;click_events=1\x07fish> \x1b]133;B\x07\r\x1b[54CRIGHTP\r\x1b[6C{typed}"
        ),
    )
}

#[test]
fn a_right_prompt_of_no_mark_is_no_part_of_the_command_line() {
    let mut terminal = fish("echo hi");
    assert_eq!(terminal.cell(55, 0).semantic(), Semantic::Input);
    assert_eq!(terminal.cursor().x, 13);
    // A selection of the right prompt, or up to it, is no command line's.
    assert_eq!(replaced(&mut terminal, (54, 59), 0), None);
    assert_eq!(replaced(&mut terminal, (11, 59), 0), None);
    // One of `hi` to the blank cells before it is: its two characters.
    assert_eq!(replaced(&mut terminal, (11, 40), 0), Some((None, 2)));
    // A click on the right prompt is past the input's end.
    Parser::new().advance(&mut terminal, b"\x1b[5D");
    let at = terminal.cursor().x;
    assert_eq!(at, 8);
    assert_eq!(
        replaced(&mut terminal, (6, 9), 0),
        Some((Some(PromptClick::Right(2)), 4))
    );
    // Of no input yet, the right prompt is no command line either.
    let mut empty = fish("");
    assert_eq!(replaced(&mut empty, (54, 59), 0), None);
}

#[test]
fn a_selection_on_fish_s_indented_continuation_line_takes_its_place() {
    // `begin`, Alt-Enter, then `echo hi`, which fish indents by moving the
    // cursor, the line's first cells blank.
    let mut terminal = fed(
        40,
        "\x1b]133;A;click_events=1\x07fish> \x1b]133;B\x07begin\r\n\x1b[10Cecho hi",
    );
    assert_eq!(terminal.cell(0, 1).semantic(), Semantic::Output);
    assert_eq!(terminal.cell(15, 1).semantic(), Semantic::Input);
    // `hi`, at the cursor's end: its two characters.
    assert_eq!(replaced(&mut terminal, (15, 16), 1), Some((None, 2)));
    // `echo`: the arrows to its end, then its four characters.
    assert_eq!(
        replaced(&mut terminal, (10, 13), 1),
        Some((Some(PromptClick::Left(3)), 4))
    );
}

#[test]
fn a_right_prompt_of_no_input_s_mark_ends_as_the_text_goes_back_before_it() {
    let mut terminal = with_right_prompt(false);
    for x in 35..39 {
        assert_eq!(terminal.cell(x, 0).semantic(), Semantic::Prompt, "{x}");
    }
    // Clicks go on while it is drawn, of its end told by no mark.
    assert_eq!(click(&terminal, 4, 0), Some(PromptClick::Left(8)));
    // What the shell prints back on its line is input.
    Parser::new().advance(&mut terminal, b"x");
    assert_eq!(terminal.cell(12, 0).semantic(), Semantic::Input);
    assert_eq!(click(&terminal, 4, 0), Some(PromptClick::Left(9)));
}

#[test]
fn the_clicks_options_go_as_the_command_s_output_or_end_comes() {
    let terminal = fed(40, &format!("{}\x1b]133;C\x07", prompt(";cl=line", "cat")));
    assert_eq!(terminal.prompt_clicks(), None);
    // Output that announces them holds them until its own end.
    let mut terminal = fed(40, "\x1b]133;A;click_events=1\x07\x1b]133;B\x07");
    assert!(terminal.prompt_clicks().is_some());
    Parser::new().advance(&mut terminal, b"\x1b]133;D\x07");
    assert_eq!(terminal.prompt_clicks(), None);
}

#[test]
fn a_cursor_of_a_pending_wrap_is_past_its_cell() {
    // `$ abcdefgh` fills ten columns, the cursor's wrap pending at the
    // `h`: eight characters before it.
    let terminal = fed(10, &prompt(";cl=line", "abcdefgh"));
    assert!(terminal.cursor().pending_wrap);
    assert_eq!(click(&terminal, 2, 0), Some(PromptClick::Left(8)));
    let mut terminal = fed(10, &prompt(";cl=line", "abcdefgh"));
    assert_eq!(replaced(&mut terminal, (8, 9), 0), Some((None, 2)));
}

#[test]
fn a_selection_past_the_most_arrows_or_deletes_sends_nothing() {
    let typed = "a".repeat(4200);
    // The cursor 4200 characters in: the first two, 4198 arrows away.
    let mut terminal = fed(4300, &prompt(";cl=line", &typed));
    assert_eq!(replaced(&mut terminal, (2, 3), 0), None);
    // All but the first two: 4198 deletes.
    assert_eq!(replaced(&mut terminal, (4, 4201), 0), None);
    // Within the bound, as before.
    assert_eq!(
        replaced(&mut terminal, (4000, 4001), 0),
        Some((Some(PromptClick::Left(200)), 2))
    );
}

#[test]
fn no_arrows_cross_a_grapheme_of_several_code_points() {
    // `a` at 2, `é` of `e` and its combining accent at 3, `b` at 4, the
    // cursor at 5.
    let mut terminal = fed(40, &prompt(";cl=line", "ae\u{301}b"));
    assert!(matches!(
        terminal.cell(3, 0).content(),
        Content::Grapheme(_)
    ));
    assert_eq!(click(&terminal, 2, 0), None);
    assert_eq!(click(&terminal, 4, 0), Some(PromptClick::Left(1)));
    assert_eq!(replaced(&mut terminal, (3, 3), 0), None);
    assert_eq!(replaced(&mut terminal, (4, 4), 0), Some((None, 1)));
}

#[test]
fn the_edited_command_line_is_the_input_typed_at_the_prompt_alone() {
    // An empty one, of zsh's, bash's and fish's prompts, and one typed.
    for options in ["", ";cl=line", ";click_events=1"] {
        let terminal = fed(40, &prompt(options, ""));
        assert_eq!(
            terminal.edited_command_line().as_deref(),
            Some(""),
            "{options}"
        );
    }
    let terminal = fed(40, &prompt("", "ls -l"));
    assert_eq!(terminal.edited_command_line().as_deref(), Some("ls -l"));
    // Spaces alone are nothing typed, and those that end a line go.
    let terminal = fed(40, &prompt("", "  "));
    assert_eq!(terminal.edited_command_line().as_deref(), Some(""));
    let terminal = fed(40, &prompt("", " ls  "));
    assert_eq!(terminal.edited_command_line().as_deref(), Some(" ls"));
    // Of no right prompt, typed or not.
    assert_eq!(
        with_right_prompt(true).edited_command_line().as_deref(),
        Some("echo hello")
    );
    let empty = fed(
        40,
        &format!(
            "{}\x1b[33C\x1b]133;P;k=r\x07main\x1b]133;B\x07\x1b[37D",
            prompt("", "")
        ),
    );
    assert_eq!(empty.cursor().x, 2);
    assert_eq!(empty.edited_command_line().as_deref(), Some(""));
    // fish 4's, of its right prompt drawn first.
    assert_eq!(fish("").edited_command_line().as_deref(), Some(""));
    assert_eq!(
        fish("echo hi").edited_command_line().as_deref(),
        Some("echo hi")
    );
    // A wide character, and the lines of a line editor's continuation.
    let terminal = fed(40, &prompt("", "echo 漢"));
    assert_eq!(terminal.edited_command_line().as_deref(), Some("echo 漢"));
    let terminal = fed(40, &prompt("", "for i in 1\r\n  echo $i"));
    assert_eq!(
        terminal.edited_command_line().as_deref(),
        Some("for i in 1\n  echo $i")
    );
}

#[test]
fn no_command_line_is_edited_while_a_command_runs_nor_off_the_prompt() {
    // A shell that marks no prompt.
    assert_eq!(fed(40, "$ ls").edited_command_line(), None);
    // A command that runs, then its end and the next prompt.
    let mut terminal = fed(40, &format!("{}\r\n\x1b]133;C\x07", prompt("", "sleep 9")));
    assert_eq!(terminal.edited_command_line(), None);
    Parser::new().advance(&mut terminal, b"\x1b]133;D;0\x07");
    Parser::new().advance(&mut terminal, prompt("", "").as_bytes());
    assert_eq!(terminal.edited_command_line().as_deref(), Some(""));
    // A program's own screen, over the prompt.
    Parser::new().advance(&mut terminal, b"\x1b[?1049h");
    assert_eq!(terminal.edited_command_line(), None);
    Parser::new().advance(&mut terminal, b"\x1b[?1049l");
    assert_eq!(terminal.edited_command_line().as_deref(), Some(""));
}

/// The line typed at the prompt that `terminal` shows, as its text before
/// and after the cursor and whether more lines show under it.
fn typed(terminal: &Terminal) -> Option<(String, String, bool)> {
    let line = terminal.typed_line()?;
    Some((line.before, line.after, line.below))
}

/// The same, of the texts.
fn line(before: &str, after: &str, below: bool) -> Option<(String, String, bool)> {
    Some((before.to_owned(), after.to_owned(), below))
}

#[test]
fn the_typed_line_is_the_text_before_the_cursor_and_after_it() {
    let mut terminal = fed(40, &prompt("", ""));
    assert_eq!(typed(&terminal), line("", "", false));
    let mut parser = Parser::new();
    parser.advance(&mut terminal, b"git st");
    assert_eq!(typed(&terminal), line("git st", "", false));
    // The space that ends it is typed too.
    parser.advance(&mut terminal, b" ");
    assert_eq!(typed(&terminal), line("git st ", "", false));
    parser.advance(&mut terminal, b"\x1b[3D");
    assert_eq!(typed(&terminal), line("git ", "st", false));
    // Erased from the cursor on, as a line editor does it.
    parser.advance(&mut terminal, b"\x1b[K");
    assert_eq!(typed(&terminal), line("git ", "", false));
    // A wide character's cells are one character, a cluster whole.
    parser.advance(&mut terminal, "漢e\u{301}x\x1b[D".as_bytes());
    assert_eq!(typed(&terminal), line("git 漢e\u{301}", "x", false));
}

#[test]
fn a_typed_line_that_wraps_is_one_line_and_a_right_prompt_none_of_it() {
    // Two cells of the prompt, eight of the text, then five.
    let mut terminal = fed(10, &prompt("", "abcdefghijklm"));
    assert_eq!(typed(&terminal), line("abcdefghijklm", "", false));
    Parser::new().advance(&mut terminal, b"\x1b[A");
    assert_eq!(typed(&terminal), line("abc", "defghijklm", false));
    // The row full, the cursor on its last cell until the next character.
    let terminal = fed(10, &prompt("", "abcdefgh"));
    assert_eq!(typed(&terminal), line("abcdefgh", "", false));
    // A right prompt, marked, as the shell draws it and comes back.
    let terminal = fed(
        30,
        "\x1b]133;A\x07$ \x1b]133;B\x07\x1b[20C\x1b]133;P;k=r\x07main\x1b]133;B\x07\r\x1b[2Cls",
    );
    assert_eq!(typed(&terminal), line("ls", "", false));
}

#[test]
fn a_space_that_an_erase_and_a_move_show_is_the_typed_line_s() {
    // As zsh draws one over what it takes away.
    let space = "\x1b[K\x1b[1C";
    let mut terminal = fed(30, &prompt(";cl=line", &format!("make{space}")));
    assert_eq!(typed(&terminal), line("make ", "", false));
    let mut parser = Parser::new();
    parser.advance(&mut terminal, format!("a{space}lint").as_bytes());
    assert_eq!(typed(&terminal), line("make a lint", "", false));
    parser.advance(&mut terminal, b"\x1b[7D");
    assert_eq!(typed(&terminal), line("make", " a lint", false));
    // Each of the arrows of a click too.
    assert_eq!(click(&terminal, 9, 0), Some(PromptClick::Right(3)));
    // A right prompt of no mark up to the row's edge is none of it, past
    // the cursor alone.
    let right = "\x1b7\x1b[25Gright\x1b8";
    let mut terminal = fed(30, &prompt("", &format!("make{space}all{right}")));
    assert_eq!(typed(&terminal), line("make all", "", false));
    parser.advance(&mut terminal, b"\x1b[2D");
    assert_eq!(typed(&terminal), line("make a", "ll", false));
    // One that ends a row, and one that starts the next.
    let terminal = fed(10, &prompt("", &format!("abcdefg{space} x")));
    assert_eq!(typed(&terminal), line("abcdefg x", "", false));
    let terminal = fed(10, &prompt("", &format!("abcdefgh \x1b[2D{space}x")));
    assert_eq!(typed(&terminal), line("abcdefgh x", "", false));
}

#[test]
fn an_input_s_mark_of_a_running_program_starts_no_line() {
    // Of a host's output, or of a file's that holds the mark, over the row
    // of its own command, or under it.
    for place in ["\x1b[1;3H", ""] {
        let mut terminal = fed(40, &prompt("", "ssh box"));
        let mut parser = Parser::new();
        parser.advance(&mut terminal, b"\r\n\x1b]133;C\x07");
        let text = format!("hello\r\n\x1b]133;B\x07{place}ls /usr/");
        parser.advance(&mut terminal, text.as_bytes());
        assert_eq!(typed(&terminal), None);
        assert_eq!(terminal.edited_command_line(), None);
        // Nor of an end that it tells of its command first.
        parser.advance(&mut terminal, b"\x1b]133;D\x07\x1b]133;B\x07ls");
        assert_eq!(typed(&terminal), None);
        // A whole prompt of its own has one.
        parser.advance(&mut terminal, b"\r\n");
        parser.advance(&mut terminal, prompt("", "ls").as_bytes());
        assert_eq!(typed(&terminal), line("ls", "", false));
    }
}

#[test]
fn lines_under_the_typed_one_are_told_and_a_cursor_in_them_has_none() {
    // A completions' list under it, the cursor back in the line.
    let terminal = fed(40, &prompt("", "cd al\r\nalpha/ alphabet/\x1b[A\r\x1b[7C"));
    assert_eq!(typed(&terminal), line("cd al", "", true));
    // A command of several lines, the cursor in its second.
    let terminal = fed(40, &prompt("", "echo 'one\r\nquote> two"));
    assert_eq!(typed(&terminal), None);
    let terminal = fed(40, &prompt("", "echo 'one\r\n"));
    assert_eq!(typed(&terminal), None);
    // readline's search of the history, over the prompt's own cells.
    let terminal = fed(
        60,
        &prompt("", "ls\r\x1b[K(reverse-i-search)`l': ls\x1b[2D"),
    );
    assert_eq!(typed(&terminal), None);
}

#[test]
fn the_line_starts_where_its_first_characters_are_deleted_and_inserted() {
    let two_rows = "\x1b]133;A\x07~/dir\r\n$ \x1b]133;B\x07sudo ls -l".to_owned();
    for start in [prompt("", "sudo ls -l"), two_rows] {
        // At the line's start, as a line editor moves there.
        let mut terminal = fed(40, &format!("{start}\x1b[10D"));
        let (_, y) = terminal.cursor_cell();
        let mut parser = Parser::new();
        let mut tells = |bytes: &str| {
            parser.advance(&mut terminal, bytes.as_bytes());
            let input = terminal.last_command().and_then(|command| command.input);
            assert_eq!(input, Some((2, y)), "{bytes:?}");
            typed(&terminal)
        };
        assert_eq!(tells(""), line("", "sudo ls -l", false));
        // The first word, and what is left, one at a time.
        assert_eq!(tells("\x1b[5P"), line("", "ls -l", false));
        assert_eq!(tells("\x1b[P\x1b[P"), line("", " -l", false));
        // Room for a character, then the character, twice.
        assert_eq!(tells("\x1b[@l"), line("l", " -l", false));
        assert_eq!(tells("\x1b[D\x1b[2@al"), line("al", "l -l", false));
        // To the row's end.
        assert_eq!(tells("\x1b[2D\x1b[99P"), line("", "", false));
        assert_eq!(tells("id"), line("id", "", false));
    }
}

#[test]
fn no_line_is_typed_while_a_command_runs_nor_on_the_alternate_screen() {
    let mut terminal = fed(40, "ls");
    assert_eq!(typed(&terminal), None, "no prompt");
    terminal = fed(40, &prompt("", "read x\r\n\x1b]133;C\x07abc"));
    assert_eq!(typed(&terminal), None);
    terminal = fed(40, &prompt("", "ls\x1b[?1049h"));
    assert_eq!(typed(&terminal), None);
}

#[test]
fn the_typed_line_tells_whose_shell_shows_it() {
    let shell = |terminal: &Terminal| terminal.typed_line().map(|line| line.shell);
    let mut terminal = Terminal::new(40, 6, Options::default());
    terminal.set_shell_token(Some("token"));
    let mut parser = Parser::new();
    parser.advance(&mut terminal, prompt("", "ls").as_bytes());
    assert_eq!(shell(&terminal), Some(PromptShell::Untold));
    let own = "\r\n\x1b]133;A;lokyr_token=token\x07$ \x1b]133;B;lokyr_token=token\x07ssh box";
    parser.advance(&mut terminal, own.as_bytes());
    assert_eq!(shell(&terminal), Some(PromptShell::Own));
    // The host's prompt, as `ssh` runs.
    parser.advance(&mut terminal, b"\r\n\x1b]133;C;lokyr_token=token\x07");
    assert_eq!(shell(&terminal), None);
    parser.advance(&mut terminal, prompt("", "ls").as_bytes());
    assert_eq!(shell(&terminal), Some(PromptShell::Another));
}

#[test]
fn the_shell_s_note_of_its_line_tells_what_the_screen_does_not() {
    let mut terminal = Terminal::new(40, 6, Options::default());
    terminal.set_shell_token(Some("token"));
    let mut parser = Parser::new();
    let own = "\x1b]133;A;lokyr_token=token\x07$ \x1b]133;B;lokyr_token=token\x07";
    parser.advance(&mut terminal, format!("{own}git").as_bytes());
    let after = |text: &str, suggested| Some((text.to_owned(), suggested));
    let mut tells = |bytes: String| {
        parser.advance(&mut terminal, bytes.as_bytes());
        let line = terminal.typed_line();
        line.map(|line| (line.after, line.suggested))
    };
    let of = |told: &str, token: &str| format!("\x1b]133;E;lokyr_token={token};line={told}\x07");
    // Spaces that follow the cursor, which an erased cell shows too.
    assert_eq!(tells(of("t", "token")), after(" ", false));
    assert_eq!(tells(of("", "token")), after("", false));
    // What shows after the cursor, of the line where the shell says so.
    assert_eq!(tells("\x1b7 log\x1b8".to_owned()), after(" log", true));
    assert_eq!(tells(of("t", "token")), after(" log", false));
    assert_eq!(tells(of("", "token")), after(" log", true));
    // Keys that are commands; another's note tells nothing.
    assert_eq!(tells(of("c", "token")), None);
    assert_eq!(tells(of("", "other")), None);
    assert_eq!(tells(of("ct", "token")), None);
    // With its process, as before a prompt; without, a shell that tells
    // nothing of its line.
    let noted = |more: &str| format!("\x1b]133;E;lokyr_token=token;pid=1{more}\x07");
    assert_eq!(tells(noted(";line=")), after(" log", true));
    assert_eq!(tells(noted("")), after(" log", false));
    assert_eq!(tells(of("c", "token")), None);
    // The next prompt's line is its own, and so is another shell's.
    let next = "\r\n\x1b]133;C;lokyr_token=token\x07";
    parser.advance(&mut terminal, format!("{next}{own}ls").as_bytes());
    assert_eq!(typed(&terminal), line("ls", "", false));
    parser.advance(&mut terminal, b"\x1b]133;E;lokyr_token=token;line=c\x07");
    parser.advance(&mut terminal, next.as_bytes());
    parser.advance(&mut terminal, prompt("", "ls").as_bytes());
    assert_eq!(typed(&terminal), line("ls", "", false));
}

#[test]
fn a_key_that_the_shell_waits_for_the_rest_of_leaves_no_line_to_type_in() {
    let mut terminal = fed(40, &prompt("", "git"));
    let shows = line("git", "", false);
    for key in [&b"\x1b"[..], b"\x18", b"\x16"] {
        terminal.note_input(key);
        assert_eq!(typed(&terminal), None, "{key:?}");
        // A modifier alone sends nothing.
        terminal.note_input(b"");
        assert_eq!(typed(&terminal), None, "{key:?}");
        // The next key goes with it, the same one too.
        for next in [&b"b"[..], b"\t", b"\x1b[C", b"\x1b"] {
            terminal.note_input(next);
            assert_eq!(typed(&terminal), shows, "{key:?} {next:?}");
            terminal.note_input(key);
        }
        terminal.note_input(b"b");
    }
    // Keys that are whole, and text that holds one.
    for key in [&b"\x1b[C"[..], b"\x1bb", b"\x01", b"a\x1b"] {
        terminal.note_input(key);
        assert_eq!(typed(&terminal), shows, "{key:?}");
    }
    // The next prompt is of another key's.
    terminal.note_input(b"\x1b");
    Parser::new().advance(
        &mut terminal,
        format!("\r\n{}", prompt("", "ls")).as_bytes(),
    );
    assert_eq!(typed(&terminal), line("ls", "", false));
}

#[test]
fn a_snapshot_takes_the_typed_line_where_asked() {
    let mut terminal = fed(40, &prompt("", "ls"));
    let mut snapshot = crate::terminal::Snapshot::default();
    terminal.snapshot(&mut snapshot);
    assert_eq!(snapshot.typed_line(), None);
    terminal.set_snapshots_typed_line(true);
    terminal.snapshot(&mut snapshot);
    let before = |snapshot: &crate::terminal::Snapshot| {
        snapshot.typed_line().map(|line| line.before.clone())
    };
    assert_eq!(before(&snapshot).as_deref(), Some("ls"));
    let row = snapshot.typed_line_row();
    assert_eq!(row, Some(terminal.cursor_cell().1));
    // The cursor alone moved.
    Parser::new().advance(&mut terminal, b"\x1b[D");
    terminal.snapshot(&mut snapshot);
    assert_eq!(before(&snapshot).as_deref(), Some("l"));
    assert_eq!(snapshot.typed_line_row(), row);
    // Its prompt alone did.
    let below = format!("\r\n\r\n{}", prompt("", "l"));
    Parser::new().advance(&mut terminal, below.as_bytes());
    terminal.snapshot(&mut snapshot);
    assert_eq!(before(&snapshot).as_deref(), Some("l"));
    assert_eq!(snapshot.typed_line_row(), row.map(|row| row + 2));
    // A reset keeps the asking, and has no prompt.
    Parser::new().advance(&mut terminal, b"\x1bc");
    terminal.snapshot(&mut snapshot);
    assert_eq!(snapshot.typed_line(), None);
    assert_eq!(snapshot.typed_line_row(), None);
    Parser::new().advance(&mut terminal, prompt("", "id").as_bytes());
    terminal.snapshot(&mut snapshot);
    assert_eq!(before(&snapshot).as_deref(), Some("id"));
}
