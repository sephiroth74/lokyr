//! What a client that attaches takes of each pane that tmux kept before
//! it: its history, its screen, the screen that its alternate screen
//! hides, its cursor and the modes that its program set, of four commands
//! sent together, read back into the bytes that draw them again in a
//! terminal of the pane's size.

use crate::command::{Command, captured_of};
use crate::id::PaneId;
use crate::parser::Reply;

/// The format of [`Command::pane_state`]'s line: a field each, after a
/// space, empty of a format that an older tmux has not.
pub(crate) const STATE_FORMAT: &str = concat!(
    "#{pane_width} #{pane_height} #{history_size} ",
    "#{alternate_on} #{alternate_saved_x} #{alternate_saved_y} ",
    "#{cursor_x} #{cursor_y} #{scroll_region_upper} #{scroll_region_lower} ",
    "#{cursor_flag} #{cursor_shape} #{cursor_blinking} ",
    "#{keypad_cursor_flag} #{keypad_flag} ",
    "#{mouse_standard_flag} #{mouse_button_flag} #{mouse_all_flag} ",
    "#{mouse_sgr_flag} #{mouse_utf8_flag} ",
    "#{bracket_paste_flag} #{insert_flag} #{origin_flag} #{wrap_flag}"
);

/// The fields of [`STATE_FORMAT`].
const STATE_FIELDS: usize = 24;

/// How many commands [`capture_commands`] gives, and replies [`drawn`]
/// reads.
pub const CAPTURE_COMMANDS: usize = 4;

/// The commands that capture `pane`, of `history` rows of its history at
/// most, in the order that [`drawn`] reads their replies: its state, its
/// history, the screen that its alternate screen hides and its screen.
/// Sent together, tmux runs them of no output of the pane between.
pub fn capture_commands(pane: PaneId, history: u32) -> [Command; CAPTURE_COMMANDS] {
    [
        Command::pane_state(pane),
        Command::capture_history(pane, history),
        Command::capture_saved_screen(pane),
        Command::capture_screen(pane),
    ]
}

/// The shape of a pane's cursor, as its program set it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorShape {
    /// A block over the cell.
    Block,
    /// A line under the cell.
    Underline,
    /// A bar before the cell.
    Bar,
}

/// A pane's state, as `display -p` tells it of [`Command::pane_state`]:
/// what draws it again besides its rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaneState {
    /// Its columns.
    pub width: u32,
    /// Its rows.
    pub height: u32,
    /// The rows of its history.
    pub history: u32,
    /// Whether its alternate screen shows.
    pub alternate: bool,
    /// The cursor of the screen that the alternate screen hides, its
    /// column and its row from 0.
    pub saved_cursor: (u32, u32),
    /// Its cursor, its column and its row from 0.
    pub cursor: (u32, u32),
    /// Its scroll region's first and last rows, from 0.
    pub scroll_region: (u32, u32),
    /// Whether its cursor shows.
    pub cursor_visible: bool,
    /// Its cursor's shape and whether it blinks, none of the terminal's
    /// own.
    pub cursor_shape: Option<(CursorShape, bool)>,
    /// Whether the cursor keys send their application sequences.
    pub cursor_keys: bool,
    /// Whether the keypad sends its application sequences.
    pub keypad: bool,
    /// Whether clicks are reported.
    pub mouse_standard: bool,
    /// Whether clicks and drags are reported.
    pub mouse_button: bool,
    /// Whether every move of the mouse is reported.
    pub mouse_all: bool,
    /// Whether the mouse's reports are of the SGR form.
    pub mouse_sgr: bool,
    /// Whether the mouse's reports are of the UTF-8 form.
    pub mouse_utf8: bool,
    /// Whether pastes are bracketed.
    pub bracketed_paste: bool,
    /// Whether printed text is inserted.
    pub insert: bool,
    /// Whether the cursor's rows are of the scroll region.
    pub origin: bool,
    /// Whether text wraps at the right edge.
    pub wrap: bool,
}

impl PaneState {
    /// The state of `display -p`'s reply of [`Command::pane_state`]: none
    /// of a line of another shape, or of no size or one past
    /// [`MOST_SIZE`](crate::MOST_SIZE); a field that an older tmux leaves
    /// empty, its default.
    pub fn of(lines: &[Vec<u8>]) -> Option<Self> {
        let [line] = lines else { return None };
        let fields: Vec<&[u8]> = line.split(|&byte| byte == b' ').collect();
        if fields.len() != STATE_FIELDS {
            return None;
        }
        let number = |at: usize| {
            std::str::from_utf8(fields[at])
                .ok()
                .and_then(|text| text.parse::<u32>().ok())
        };
        let flag = |at: usize, default: bool| match fields[at] {
            b"1" => true,
            b"0" => false,
            _ => default,
        };
        let size = |at: usize| number(at).filter(|size| (1..=crate::MOST_SIZE).contains(size));
        let width = size(0)?;
        let height = size(1)?;
        let shape = match fields[11] {
            b"block" => Some(CursorShape::Block),
            b"underline" => Some(CursorShape::Underline),
            b"bar" => Some(CursorShape::Bar),
            _ => None,
        };
        Some(Self {
            width,
            height,
            history: number(2).unwrap_or(0),
            alternate: flag(3, false),
            saved_cursor: (number(4).unwrap_or(0), number(5).unwrap_or(0)),
            cursor: (number(6).unwrap_or(0), number(7).unwrap_or(0)),
            scroll_region: (number(8).unwrap_or(0), number(9).unwrap_or(height - 1)),
            cursor_visible: flag(10, true),
            cursor_shape: shape.map(|shape| (shape, flag(12, false))),
            cursor_keys: flag(13, false),
            keypad: flag(14, false),
            mouse_standard: flag(15, false),
            mouse_button: flag(16, false),
            mouse_all: flag(17, false),
            mouse_sgr: flag(18, false),
            mouse_utf8: flag(19, false),
            bracketed_paste: flag(20, false),
            insert: flag(21, false),
            origin: flag(22, false),
            wrap: flag(23, true),
        })
    }
}

/// The bytes that draw again, in a terminal of the pane's size that shows
/// nothing yet, what the replies of [`capture_commands`] tell, in their
/// order: none of other replies, or of a state that failed or that tmux
/// told not; a capture that failed, of no rows.
pub fn drawn(replies: &[Reply]) -> Option<Vec<u8>> {
    let [state, history, saved, screen] = replies else {
        return None;
    };
    if state.failed {
        return None;
    }
    let state = PaneState::of(&state.lines)?;
    let rows = |reply: &Reply| {
        if reply.failed {
            Vec::new()
        } else {
            captured_of(&reply.lines)
        }
    };
    Some(draw(&state, &rows(history), &rows(saved), &rows(screen)))
}

/// What sets a terminal that shows a pane back to one that shows nothing,
/// of its scrollback kept: the screen that the alternate screen hides
/// shown, the modes that [`draw`] sets at their defaults, the character
/// sets ASCII, the pen reset, the screen cleared and the cursor home.
const SET_BACK: &[u8] = concat!(
    "\x1b[?1049l\x1b[?6l\x1b[r\x1b[?7h\x1b[4l\x1b[?25h\x1b[0 q",
    "\x1b[?1l\x1b>",
    "\x1b[?1000l\x1b[?1002l\x1b[?1003l\x1b[?1005l\x1b[?1006l\x1b[?2004l",
    "\x1b(B\x1b)B\x0f\x1b[0m\x1b[H\x1b[2J"
)
.as_bytes();

/// The bytes that draw again, in a terminal that shows the pane as it was
/// before tmux paused it, what the replies of [`capture_commands`] tell of
/// its screens, its cursor and its modes, as tmux has them now: its
/// history left as the terminal has it, as what tmux dropped meanwhile is
/// not the client's. None as [`drawn`] gives none.
pub fn caught_up(replies: &[Reply]) -> Option<Vec<u8>> {
    let [state, _, saved, screen] = replies else {
        return None;
    };
    if state.failed {
        return None;
    }
    let state = PaneState {
        history: 0,
        ..PaneState::of(&state.lines)?
    };
    let rows = |reply: &Reply| {
        if reply.failed {
            Vec::new()
        } else {
            captured_of(&reply.lines)
        }
    };
    let mut bytes = SET_BACK.to_vec();
    bytes.extend(draw(&state, &[], &rows(saved), &rows(screen)));
    Some(bytes)
}

/// The bytes that draw a pane of `state` again, of its `history`'s rows,
/// the newest last, `saved`, the screen that its alternate screen hides,
/// and `screen`, each row's text and its escape sequences.
pub fn draw(
    state: &PaneState,
    history: &[Vec<u8>],
    saved: &[Vec<u8>],
    screen: &[Vec<u8>],
) -> Vec<u8> {
    let mut bytes = Vec::new();
    let height = state.height as usize;
    // A pane of no history has its screen's first row in its place.
    let history = if state.history == 0 { &[][..] } else { history };
    let normal = if state.alternate { saved } else { screen };
    // The history scrolls up as the rows after it come, the screen's
    // rows staying.
    push_rows(
        &mut bytes,
        history
            .iter()
            .map(Vec::as_slice)
            .chain(screen_rows(normal, height)),
    );
    if state.alternate {
        // The alternate screen saves the cursor of the screen that it
        // hides as it shows.
        push_cursor(&mut bytes, state.saved_cursor, 0, state);
        bytes.extend_from_slice(b"\x1b[?1049h\x1b[H");
        push_rows(&mut bytes, screen_rows(screen, height));
    }
    // The scroll region, which takes the cursor home, before the cursor.
    let (upper, lower) = state.scroll_region;
    let region = upper < lower && lower < state.height && (upper, lower) != (0, state.height - 1);
    if region {
        push_csi(&mut bytes, &format!("{};{}r", upper + 1, lower + 1));
    }
    if state.origin {
        bytes.extend_from_slice(b"\x1b[?6h");
        // The cursor's row of the region's, which is the whole screen
        // where none was set.
        let top = if region { upper.min(state.cursor.1) } else { 0 };
        push_cursor(&mut bytes, state.cursor, top, state);
    } else {
        push_cursor(&mut bytes, state.cursor, 0, state);
    }
    push_modes(&mut bytes, state);
    bytes
}

/// The `height` rows of a screen of `lines`: past them none, short of
/// them empty ones.
fn screen_rows(lines: &[Vec<u8>], height: usize) -> impl Iterator<Item = &[u8]> {
    (0..height).map(move |row| lines.get(row).map_or(&[][..], Vec::as_slice))
}

/// Pushes `rows`, each after the line before, the pen reset after a row
/// of escape sequences.
fn push_rows<'a>(bytes: &mut Vec<u8>, rows: impl Iterator<Item = &'a [u8]>) {
    for (at, row) in rows.enumerate() {
        if at > 0 {
            bytes.extend_from_slice(b"\r\n");
        }
        bytes.extend_from_slice(row);
        if row.contains(&0x1b) {
            bytes.extend_from_slice(b"\x1b[0m");
        }
    }
}

/// Pushes the cursor's move to `(column, row)` of the pane of `state`, its
/// row less `top`, within the pane.
fn push_cursor(bytes: &mut Vec<u8>, (column, row): (u32, u32), top: u32, state: &PaneState) {
    let column = column.min(state.width - 1);
    let row = row.min(state.height - 1).saturating_sub(top);
    push_csi(bytes, &format!("{};{}H", row + 1, column + 1));
}

/// Pushes the modes of `state` that differ from a terminal's own.
fn push_modes(bytes: &mut Vec<u8>, state: &PaneState) {
    if !state.cursor_visible {
        push_csi(bytes, "?25l");
    }
    if let Some((shape, blinking)) = state.cursor_shape {
        let steady = u8::from(!blinking);
        let style = match shape {
            CursorShape::Block => 1,
            CursorShape::Underline => 3,
            CursorShape::Bar => 5,
        } + steady;
        push_csi(bytes, &format!("{style} q"));
    }
    if state.cursor_keys {
        push_csi(bytes, "?1h");
    }
    if state.keypad {
        bytes.extend_from_slice(b"\x1b=");
    }
    for (on, mode) in [
        (state.mouse_standard, "?1000h"),
        (state.mouse_button, "?1002h"),
        (state.mouse_all, "?1003h"),
        (state.mouse_utf8, "?1005h"),
        (state.mouse_sgr, "?1006h"),
        (state.bracketed_paste, "?2004h"),
        (state.insert, "4h"),
        (!state.wrap, "?7l"),
    ] {
        if on {
            push_csi(bytes, mode);
        }
    }
}

fn push_csi(bytes: &mut Vec<u8>, sequence: &str) {
    bytes.extend_from_slice(b"\x1b[");
    bytes.extend_from_slice(sequence.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Guard;

    fn state(line: &str) -> PaneState {
        PaneState::of(&[line.as_bytes().to_vec()]).unwrap()
    }

    /// A pane of 30 columns and 5 rows, of no history, as tmux 3.8a tells
    /// it, of `alternate` and its other fields as given.
    fn line(alternate: bool, rest: &str) -> String {
        format!("30 5 0 {} 2 4 3 2 0 4 {rest}", u8::from(alternate))
    }

    /// The fields after the scroll region of a pane of a cursor that
    /// shows, of the terminal's own shape, and of no mode but the wrap.
    const PLAIN: &str = "1 default 0 0 0 0 0 0 0 0 0 0 0 1";

    fn reply(lines: &[&[u8]]) -> Reply {
        Reply {
            guard: Guard {
                time: 0,
                number: 0,
                flags: 1,
            },
            failed: false,
            lines: lines.iter().map(|line| line.to_vec()).collect(),
            cut: false,
        }
    }

    #[test]
    fn a_state_reads_its_fields_and_an_older_tmux_s_empty_ones() {
        let told = state(&line(true, "1 underline 0 1 1 1 0 0 1 0 1 0 0 1"));
        assert_eq!((told.width, told.height, told.history), (30, 5, 0));
        assert!(told.alternate);
        assert_eq!(told.saved_cursor, (2, 4));
        assert_eq!(told.cursor, (3, 2));
        assert_eq!(told.scroll_region, (0, 4));
        assert_eq!(told.cursor_shape, Some((CursorShape::Underline, false)));
        assert!(told.cursor_keys && told.keypad && told.mouse_standard && told.mouse_sgr);
        assert!(told.bracketed_paste && told.wrap);
        assert!(!told.mouse_button && !told.insert && !told.origin);
        // A tmux that knows not a format leaves its field empty.
        let older = state(&line(false, "1   0 0 0 0 0 0 0  0 0 "));
        assert_eq!(older.cursor_shape, None);
        assert!(!older.bracketed_paste);
        assert!(older.wrap);
        // Of another shape, or of no size, none.
        assert_eq!(PaneState::of(&[b"30 5".to_vec()]), None);
        assert_eq!(
            PaneState::of(&[line(false, PLAIN).replacen("30", "0", 1).into_bytes()]),
            None
        );
    }

    #[test]
    fn a_pane_draws_its_history_then_its_screen_and_its_cursor() {
        let mut told = state(&line(false, PLAIN));
        told.history = 2;
        let bytes = draw(
            &told,
            &[b"one".to_vec(), b"\x1b[1mtwo".to_vec()],
            &[],
            &[b"three".to_vec(), b"four".to_vec()],
        );
        assert_eq!(
            String::from_utf8(bytes).unwrap(),
            "one\r\n\x1b[1mtwo\x1b[0m\r\nthree\r\nfour\r\n\r\n\r\n\x1b[3;4H"
        );
        // Of no history, tmux's row in its place is not drawn.
        told.history = 0;
        let bytes = draw(&told, &[b"three".to_vec()], &[], &[b"three".to_vec()]);
        assert_eq!(
            String::from_utf8(bytes).unwrap(),
            "three\r\n\r\n\r\n\r\n\x1b[3;4H"
        );
    }

    #[test]
    fn an_alternate_screen_draws_over_the_screen_that_it_hides() {
        let told = state(&line(true, "0 bar 1 1 1 0 1 0 1 0 1 1 0 0"));
        let bytes = draw(
            &told,
            &[],
            &[b"normal".to_vec()],
            &[b"vim".to_vec(), b"~".to_vec()],
        );
        assert_eq!(
            String::from_utf8(bytes).unwrap(),
            concat!(
                "normal\r\n\r\n\r\n\r\n",
                // The hidden screen's cursor, saved as the alternate one
                // shows.
                "\x1b[5;3H\x1b[?1049h\x1b[H",
                "vim\r\n~\r\n\r\n\r\n",
                "\x1b[3;4H",
                "\x1b[?25l\x1b[5 q\x1b[?1h\x1b=",
                "\x1b[?1002h\x1b[?1006h\x1b[?2004h\x1b[4h\x1b[?7l"
            )
        );
    }

    #[test]
    fn a_scroll_region_and_its_origin_place_the_cursor_within_it() {
        let mut told = state(&line(false, "1 default 0 0 0 0 0 0 0 0 0 0 1 1"));
        told.scroll_region = (1, 3);
        let bytes = draw(&told, &[], &[], &[]);
        assert!(
            String::from_utf8(bytes)
                .unwrap()
                .ends_with("\x1b[2;4r\x1b[?6h\x1b[2;4H")
        );
    }

    #[test]
    fn a_state_past_tmux_s_sizes_is_refused() {
        let tall = format!("30 {} 0 0 2 4 3 2 0 4 {PLAIN}", u32::MAX);
        assert_eq!(PaneState::of(&[tall.into_bytes()]), None);
        let wide = format!("{} 5 0 0 2 4 3 2 0 4 {PLAIN}", crate::MOST_SIZE + 1);
        assert_eq!(PaneState::of(&[wide.into_bytes()]), None);
        let most = format!("{0} {0} 0 0 2 4 3 2 0 4 {PLAIN}", crate::MOST_SIZE);
        assert!(PaneState::of(&[most.into_bytes()]).is_some());
    }

    #[test]
    fn a_cursor_past_a_region_past_the_screen_is_drawn_within_it() {
        // A region past the screen, which is not set, and its origin: the
        // cursor's row of the whole screen, its last.
        let mut told = state(&line(false, "1 default 0 0 0 0 0 0 0 0 0 0 1 1"));
        told.scroll_region = (50, 60);
        told.cursor = (0, 60);
        let bytes = String::from_utf8(draw(&told, &[], &[], &[])).unwrap();
        assert!(bytes.ends_with("\x1b[?6h\x1b[5;1H"), "{bytes:?}");
    }

    #[test]
    fn replies_draw_of_a_state_alone() {
        let state = reply(&[line(false, PLAIN).as_bytes()]);
        let screen = reply(&[b"\\033[1mbold"]);
        let bold = drawn(&[state.clone(), reply(&[]), reply(&[b""]), screen.clone()]).unwrap();
        assert!(bold.starts_with(b"\x1b[1mbold\x1b[0m\r\n"));
        // A capture that failed, of no rows.
        let mut failed = screen.clone();
        failed.failed = true;
        let drawn_of_none = drawn(&[state.clone(), reply(&[]), reply(&[]), failed]).unwrap();
        assert!(drawn_of_none.starts_with(b"\r\n\r\n\r\n\r\n\x1b[3;4H"));
        // A state that failed, or too few replies, none.
        let mut no_state = state.clone();
        no_state.failed = true;
        assert_eq!(
            drawn(&[no_state, reply(&[]), reply(&[]), screen.clone()]),
            None
        );
        assert_eq!(drawn(&[state, screen]), None);
    }

    #[test]
    fn a_pane_caught_up_is_set_back_and_draws_its_screens_alone() {
        let mut told = line(true, "1 default 0 0 0 0 0 0 0 0 0 0 0 1");
        // Of a history of 9 rows, which tmux's capture gives and the
        // terminal keeps as it had it.
        told.replace_range(5..6, "9");
        let replies = [
            reply(&[told.as_bytes()]),
            reply(&[b"old"]),
            reply(&[b"normal"]),
            reply(&[b"vim"]),
        ];
        let bytes = String::from_utf8(caught_up(&replies).unwrap()).unwrap();
        let drawn_again = bytes.strip_prefix(std::str::from_utf8(SET_BACK).unwrap());
        assert_eq!(
            drawn_again,
            Some(concat!(
                "normal\r\n\r\n\r\n\r\n",
                "\x1b[5;3H\x1b[?1049h\x1b[H",
                "vim\r\n\r\n\r\n\r\n",
                "\x1b[3;4H"
            ))
        );
        assert!(!bytes.contains("old"));
        // As a capture that tmux told not, none.
        let mut no_state = replies[0].clone();
        no_state.failed = true;
        assert_eq!(
            caught_up(&[no_state, reply(&[]), reply(&[]), reply(&[])]),
            None
        );
        assert_eq!(caught_up(&replies[..3]), None);
    }
}
