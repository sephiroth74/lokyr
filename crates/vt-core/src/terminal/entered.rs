//! The command lines that the shell ran, for an embedder that keeps a
//! history of them: each as it was typed, told as its command starts, of
//! one line alone that is known whole; and what the terminal's own shell
//! notes of itself, the file of its history and the folders that it looks
//! for its commands in.
//!
//! The line is taken as its output's mark comes, before the command draws:
//! a `clear` would leave nothing of it on the screen by its end.

use std::sync::Arc;
use std::time::SystemTime;

use super::marks::MOST_LINE;
use super::osc::percent_decoded;
use super::{Terminal, WorkingDirectory};

/// The most lines that wait for [`Terminal::take_entered`], the oldest
/// going first, as of a shell that runs a pasted list of commands at once.
pub const MOST_ENTERED: usize = 256;

/// The most shells whose notes the terminal keeps, as one started in
/// another tells its own and gives the first back as it ends.
const MOST_NOTES: usize = 8;

/// The most bytes of a history file's path, and of a list of folders, past
/// which a note tells none.
const MOST_FILE: usize = 4096;
const MOST_FOLDERS: usize = 32 * 1024;

/// The most rows of a command's line that are read.
const MOST_ROWS: usize = 256;

/// The line of a command that started, as it was typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entered {
    /// The command's id, as [`super::CommandMarks::id`] has it.
    pub id: u64,
    /// The line, with the spaces typed before it, as a shell leaves such a
    /// line out of its history, and without those after it.
    pub line: String,
    /// Whether the terminal's own shell started it, as the token of
    /// [`Terminal::set_shell_token`] in its mark tells: otherwise a program's
    /// output may have, as a file's that holds the marks, or another
    /// machine's shell.
    pub own: bool,
    /// The working directory that OSC 7 told last as it started, if one was
    /// told.
    pub folder: Option<Arc<WorkingDirectory>>,
    /// The time of the system's clock as it started.
    pub started: SystemTime,
}

/// What the terminal's own shell notes of itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShellNote {
    /// The shell's process.
    pub pid: u32,
    /// Its name, as `zsh`.
    pub shell: String,
    /// The path of its history's file, if it keeps one.
    pub history: Option<String>,
    /// The folders that it looks for programs in, parted by colons.
    pub path: Option<String>,
    /// Whether it tells what completes a word of its line, by a socket of
    /// the embedder's, as a key of Lokyr's own asks it.
    pub completes: bool,
    /// Whether Escape alone does nothing at its prompt but wait for the key
    /// after it, as in emacs's keys and not in vi's.
    pub idle_escape: bool,
}

/// The lines that wait, and the shells' notes, the one of the shell at the
/// prompt last.
#[derive(Debug, Default)]
pub(super) struct Entering {
    tells: bool,
    lines: Vec<Entered>,
    notes: Vec<Arc<ShellNote>>,
    /// Whether the last of `notes` is of the shell at the prompt.
    noted: bool,
    /// What that shell tells of the line at its prompt, if it does.
    line: Option<LineNote>,
}

/// What the terminal's own shell tells of the line that it edits, which its
/// cells do not show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct LineNote {
    /// Whether its keys are commands, as in vi's command mode.
    pub(super) commands: bool,
    /// Whether text of the line follows the cursor, spaces alone too: what
    /// shows after the cursor is no text of the line otherwise.
    pub(super) follows: bool,
}

impl LineNote {
    /// The one that a note's `line=` tells, a letter of each that holds.
    fn of(told: &[u8]) -> Self {
        Self {
            commands: told.contains(&b'c'),
            follows: told.contains(&b't'),
        }
    }
}

impl Terminal {
    unstable! {
    /// Whether the terminal keeps each command's line as it starts, for
    /// [`Terminal::take_entered`]; off, it reads none, and lets go of those
    /// that wait.
    pub fn set_tells_entered(&mut self, on: bool) {
        self.entering.tells = on;
        if !on {
            self.entering.lines = Vec::new();
        }
    }
    }

    unstable! {
    /// The lines of the commands that started since the last call, oldest
    /// first, [`MOST_ENTERED`] of them at most, while
    /// [`Terminal::set_tells_entered`] asks for them. A command of several
    /// lines, of a control character, longer than 2048 bytes, or whose text
    /// the screen did not show, as one typed while the shell hid it, tells
    /// none.
    pub fn take_entered(&mut self) -> Vec<Entered> {
        std::mem::take(&mut self.entering.lines)
    }
    }

    unstable! {
    /// What the shell at the terminal's prompt notes of itself, of the
    /// token of [`Terminal::set_shell_token`], if it does.
    pub fn shell_note(&self) -> Option<Arc<ShellNote>> {
        self.entering
            .noted
            .then(|| self.entering.notes.last().cloned())
            .flatten()
    }
    }

    /// Takes the note that the terminal's own shell tells before a prompt,
    /// of `options`: its process, `pid=`, and, where they changed since its
    /// last, its name, `shell=`, whether it tells its completions,
    /// `completes=1`, whether Escape alone does nothing there,
    /// `idle_escape=1`, and its history's file, `histfile_url=`, and the
    /// folders of its programs, `path_url=`, percent-encoded; of its process
    /// alone, the note that it told before holds, as after another shell
    /// that it started ended. Of `line=` too, it tells of the line that it
    /// edits, there and in a note of that alone as it changes: `c` of keys
    /// that are commands, `t` of text of the line after the cursor.
    pub(super) fn note_shell<'a>(&mut self, options: impl Iterator<Item = &'a [u8]> + Clone) {
        let of = |name: &'static [u8]| {
            let mut options = options.clone();
            options.find_map(|option| option.strip_prefix(name))
        };
        self.entering.line = of(b"line=").map(LineNote::of);
        if self.entering.line.is_some() && of(b"pid=").is_none() {
            return;
        }
        let text = |value: &[u8], most: usize| {
            let decoded = String::from_utf8(percent_decoded(value)).ok()?;
            (!decoded.is_empty() && decoded.len() <= most && !decoded.chars().any(char::is_control))
                .then_some(decoded)
        };
        let mut note = ShellNote::default();
        for option in options {
            let Some(at) = option.iter().position(|&byte| byte == b'=') else {
                continue;
            };
            let value = &option[at + 1..];
            match &option[..at] {
                b"pid" => {
                    note.pid = std::str::from_utf8(value)
                        .ok()
                        .and_then(|pid| pid.parse().ok())
                        .unwrap_or_default();
                }
                b"shell" => note.shell = text(value, 32).unwrap_or_default(),
                b"histfile_url" => note.history = text(value, MOST_FILE),
                b"path_url" => note.path = text(value, MOST_FOLDERS),
                b"completes" => note.completes = value == b"1",
                b"idle_escape" => note.idle_escape = value == b"1",
                _ => {}
            }
        }
        let entering = &mut self.entering;
        let before = entering
            .notes
            .iter()
            .position(|kept| kept.pid == note.pid)
            .map(|at| entering.notes.remove(at));
        let now = if note.shell.is_empty() {
            before
        } else {
            Some(Arc::new(note))
        };
        entering.noted = now.is_some();
        if let Some(now) = now {
            if entering.notes.len() >= MOST_NOTES {
                entering.notes.remove(0);
            }
            entering.notes.push(now);
        }
    }

    /// Lets go of the shells' notes, as a new token does.
    pub(super) fn forget_shell_notes(&mut self) {
        self.entering.notes = Vec::new();
        self.entering.noted = false;
        self.forget_line_note();
    }

    /// What the terminal's own shell tells of the line that it edits, if it
    /// does.
    pub(super) fn line_note(&self) -> Option<LineNote> {
        self.entering.line
    }

    /// Lets go of it, as the line is entered.
    pub(super) fn forget_line_note(&mut self) {
        self.entering.line = None;
    }

    /// Keeps the line of the last command, which its output's mark just
    /// started, as [`Terminal::take_entered`] gives it: `told`, as the shell
    /// told it, percent-encoded, or else as the screen shows it; `own`,
    /// whether that mark told the shell's token.
    pub(super) fn keep_entered(&mut self, told: Option<&[u8]>, own: bool) {
        if !self.entering.tells || self.reading_archive || self.alternate_active {
            return;
        }
        let Some(command) = self.last_command() else {
            return;
        };
        let (Some(started), Some(line)) = (command.started, self.entered_line(&command, told))
        else {
            return;
        };
        let lines = &mut self.entering.lines;
        if lines.len() >= MOST_ENTERED {
            lines.remove(0);
        }
        lines.push(Entered {
            id: command.id,
            line,
            own,
            folder: command.folder,
            started,
        });
    }

    /// The line of `command`, as it was typed, of `told` or of the screen;
    /// none that is not known whole, of one line, nor that the screen does
    /// not show.
    fn entered_line(&self, command: &super::CommandMarks, told: Option<&[u8]>) -> Option<String> {
        let (_, output) = command.output?;
        let Some(told) = told else {
            let (column, row) = command.input?;
            let (text, cells) = self.line_text(row, MOST_ROWS)?;
            let from = text
                .chars()
                .zip(&cells)
                .take_while(|&(_, &(x, y))| (y, x) < (row, column))
                .map(|(character, _)| character.len_utf8())
                .sum();
            // What shows under its line, before its output, is the rest of
            // it, or what the shell printed of it, as the command that a
            // `!!` stands for.
            let last = cells.last()?.1;
            let under = (last.saturating_add(1)..output).any(|row| {
                self.line_text(row, 0)
                    .is_none_or(|(text, _)| !is_blank(&text))
            });
            return (!under && last < output).then(|| kept_line(&text[from..]))?;
        };
        let decoded = String::from_utf8(percent_decoded(told)).ok()?;
        if decoded.len() > MOST_LINE || decoded.chars().any(char::is_control) {
            return None;
        }
        let line = kept_line(&decoded)?;
        // The screen shows it, on the rows from its prompt's to its output's,
        // wherever a prompt that is drawn anew as the line is entered leaves
        // it, or it was typed where the shell hid it. Of no spaces, as a cell
        // of none and one typed look alike.
        let typed = unspaced(&line);
        let mut row = command.prompt.or(command.input)?.1;
        let mut shown = false;
        while !shown && row < output {
            let (text, cells) = self.line_text(row, MOST_ROWS)?;
            shown = unspaced(&text).contains(&typed);
            row = cells.last().map_or(row, |&(_, last)| last.max(row)) + 1;
        }
        if !shown {
            return None;
        }
        // The space before it, which some shells' settings take away from
        // what they tell, as the screen shows it from the input's start.
        let spaced = command.input.is_some_and(|(column, row)| {
            self.line_text(row, MOST_ROWS).is_some_and(|(text, cells)| {
                let input: String = text
                    .chars()
                    .zip(cells)
                    .filter(|&(_, (x, y))| (y, x) >= (row, column))
                    .map(|(character, _)| character)
                    .collect();
                input.starts_with(' ') && unspaced(&input).starts_with(&typed)
            })
        });
        Some(if spaced && !line.starts_with(' ') {
            format!(" {line}")
        } else {
            line
        })
    }
}

/// `line` without the spaces after it, but one that a backslash escapes;
/// none of no text.
fn kept_line(line: &str) -> Option<String> {
    let kept = line.trim_end();
    if kept.is_empty() {
        return None;
    }
    let escapes = kept.len() - kept.trim_end_matches('\\').len();
    let end = if escapes % 2 == 1 && kept.len() < line.len() {
        kept.len() + 1
    } else {
        kept.len()
    };
    line.get(..end).map(str::to_owned)
}

/// Whether `text` holds spaces alone.
fn is_blank(text: &str) -> bool {
    text.trim().is_empty()
}

/// `text` without its spaces.
fn unspaced(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

#[cfg(test)]
mod tests;
