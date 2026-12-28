//! The OSC strings: what programs tell the terminal, and through it the
//! embedder, besides text: titles, the working directory, notifications,
//! progress, statuses and the tab's color.

use super::marks::Mark;
use super::{ClipboardRequest, ClipboardTarget, Redraw, Terminal};
use crate::page::{Rgb, RowFlag, Semantic};
use crate::parser::StringEnd;

/// The most that the buffer of OSC strings keeps between them. A larger
/// buffer, which OSC 52 can need, is let go after its string.
const KEPT_BYTES: usize = 4 * 1024;

/// The longest URI and `id` of a link, as the specification of OSC 8
/// limits them.
const MAX_URI: usize = 2083;
const MAX_LINK_ID: usize = 250;

/// The longest folder's path, and its host's name, that OSC 7 tells, in
/// bytes: past `PATH_MAX`'s 1024 of macOS and Linux's 4096, and a DNS
/// name's 253, so that each command, which keeps the folder where it
/// started, keeps a bounded one.
const MOST_FOLDER: usize = 4096;
const MOST_HOST: usize = 255;

/// The link that OSC 8 opened, with no URI while none is open. Its buffers
/// stay from one link to the next.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Link {
    pub(super) id: Vec<u8>,
    pub(super) uri: Vec<u8>,
}

impl Link {
    pub(super) fn is_open(&self) -> bool {
        !self.uri.is_empty()
    }
}

/// What the embedder has to act on, which programs asked for.
///
/// The events of what comes with the `unstable` feature, the programs'
/// statuses, the session's and the tab's color, are told without it too,
/// outside semver's promise: match the others, and leave these to `_`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub enum Event {
    /// The window's or the icon's title changed (OSC 0, 1 and 2).
    TitleChanged,
    /// The working directory changed (OSC 7).
    WorkingDirectory(WorkingDirectory),
    /// A notification (OSC 9, 777 and 99), whose title can be empty.
    Notification {
        /// Its title.
        title: String,
        /// Its text.
        body: String,
    },
    /// The progress of a task (OSC 9;4).
    Progress(Progress),
    /// The programs' statuses changed (OSC 7501), which
    /// `Terminal::statuses` tells: a record kept, cleared, or dropped at a
    /// prompt or a reset.
    #[cfg_attr(not(feature = "unstable"), doc(hidden))]
    StatusChanged,
    /// The session's status changed (OSC 21337), which
    /// `Terminal::session_status` tells.
    #[cfg_attr(not(feature = "unstable"), doc(hidden))]
    SessionStatusChanged,
    /// The tab's color changed, or went back to the default (OSC 6;1).
    #[cfg_attr(not(feature = "unstable"), doc(hidden))]
    TabColor(Option<Rgb>),
    /// A program changed the colors (OSC 4, 10 to 12, and their resets).
    ColorsChanged,
    /// A program wrote to the clipboards (OSC 52).
    ClipboardWrite {
        /// The clipboards.
        target: ClipboardTarget,
        /// What it wrote, decoded.
        data: Vec<u8>,
    },
    /// A program changed the terminal's size, which [`Terminal::cols`] and
    /// [`Terminal::rows`] tell (DECCOLM, DECSLPP, DECSNLS, XTWINOPS 4 t, 8
    /// t, 9 t and 10 t, and RIS from 132 columns):
    /// the embedder gives it to the window and the PTY, or gives the
    /// terminal back the window's.
    SizeChanged,
    /// A program asked the window to iconify, move, be maximized or fill
    /// the display, which [`Terminal::window`] tells: the embedder does
    /// what it can, and tells the terminal how the window ended with
    /// [`Terminal::set_window`].
    WindowChanged,
    /// A command that the shell marked started, as its output's mark came
    /// (OSC 133 `C`), of its id among the terminal's commands, as
    /// `Terminal::commands` gives them.
    CommandStarted(u64),
    /// A command that started ended, as its end's mark came (OSC 133 `D`),
    /// of its id and the exit status that the shell told, if it told one.
    CommandEnded {
        /// Its id.
        id: u64,
        /// Its exit status.
        status: Option<i32>,
    },
    /// A program asks to read the clipboards (OSC 52), which the
    /// configuration allows. An embedder with a session answers with the
    /// session's `reply_clipboard`; one without, with
    /// [`Terminal::reply_clipboard`].
    ClipboardRead(ClipboardRequest),
}

/// Where a shell works, as OSC 7 tells it: a host and a path on it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub struct WorkingDirectory {
    /// The host, empty for the local one.
    pub host: String,
    /// The path, decoded.
    pub path: String,
}

/// The progress of a task, as ConEmu and Windows Terminal report it with
/// OSC 9;4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub enum Progress {
    /// No task: the progress goes away (0).
    Remove,
    /// A task, this far along, from 0 to 100 (1).
    Set(u8),
    /// A task that failed, this far along if known (2).
    Error(Option<u8>),
    /// A task whose progress is not known (3).
    Indeterminate,
    /// A task paused, this far along if known (4).
    Paused(Option<u8>),
}

impl Terminal {
    /// Starts an OSC string.
    pub(super) fn start_osc(&mut self) {
        self.osc.clear();
    }

    /// Reads the next chunk of the OSC string.
    pub(super) fn read_osc(&mut self, data: &[u8]) {
        self.osc.extend_from_slice(data);
    }

    /// Acts on the OSC string, if it ended with ST or BEL.
    pub(super) fn end_osc(&mut self, end: StringEnd) {
        let osc = std::mem::take(&mut self.osc);
        if matches!(end, StringEnd::St | StringEnd::Bel) {
            self.dispatch_osc(&osc, end);
        }
        if osc.capacity() <= KEPT_BYTES {
            self.osc = osc;
        }
    }

    fn dispatch_osc(&mut self, osc: &[u8], end: StringEnd) {
        let (number, rest) = match osc.iter().position(|&byte| byte == b';') {
            Some(at) => (&osc[..at], &osc[at + 1..]),
            None => (osc, &[][..]),
        };
        match number {
            b"0" => self.set_titles(rest, true, true),
            b"1" => self.set_titles(rest, false, true),
            b"2" => self.set_titles(rest, true, false),
            b"6" => self.set_tab_color(rest),
            b"4" => self.set_palette(rest, end, false),
            b"5" => self.set_palette(rest, end, true),
            b"7" => self.set_working_directory(rest),
            b"8" => self.set_link(rest),
            b"10" => self.set_dynamic_colors(10, rest, end),
            b"11" => self.set_dynamic_colors(11, rest, end),
            b"12" => self.set_dynamic_colors(12, rest, end),
            b"52" => self.clipboard(rest, end),
            b"72" => self.drag_and_drop(rest, end),
            b"104" => self.reset_palette(rest, false),
            b"105" => self.reset_palette(rest, true),
            b"110" => self.reset_dynamic_color(10),
            b"111" => self.reset_dynamic_color(11),
            b"112" => self.reset_dynamic_color(12),
            b"133" => self.mark_prompt(rest),
            b"9" => self.osc_9(rest),
            b"1337" => self.osc_1337(rest),
            b"7501" => self.report_status(rest, end),
            b"21337" => self.set_session_status(rest),
            b"99" => self.desktop_notification(rest, end),
            b"777" => {
                let mut fields = rest.splitn(3, |&byte| byte == b';');
                match fields.next() {
                    Some(b"notify") => {
                        let title = text(fields.next().unwrap_or_default());
                        let body = text(fields.next().unwrap_or_default());
                        self.notify(title, body);
                    }
                    // An annotation's mark of Lokyr's archive, which no
                    // other output tells.
                    Some(kind @ (b"lokyr-note-start" | b"lokyr-note-end")) => {
                        self.read_archived_note(kind, fields);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// OSC 8, `params;uri`: opens the link to `uri`, which the text printed
    /// next is part of, or closes it with no URI. The `id` parameter ties
    /// the cells of one link together. A link whose scheme the
    /// configuration does not allow, or longer than the limits of the
    /// specification (<https://gist.github.com/egmontkob/eb114294efbcd5adb1944c9f3cb5feda>),
    /// or with control characters, closes the link instead.
    fn set_link(&mut self, fields: &[u8]) {
        let Some(at) = fields.iter().position(|&byte| byte == b';') else {
            return;
        };
        let (params, uri) = (&fields[..at], &fields[at + 1..]);
        let id = params
            .split(|&byte| byte == b':')
            .find_map(|param| param.strip_prefix(b"id="))
            .unwrap_or_default();
        let opens = !uri.is_empty()
            && uri.len() <= MAX_URI
            && id.len() <= MAX_LINK_ID
            && without_controls(uri)
            && without_controls(id)
            && self.allows_scheme(uri);
        self.link.id.clear();
        self.link.uri.clear();
        if opens {
            self.link.id.extend_from_slice(id);
            self.link.uri.extend_from_slice(uri);
        }
    }

    /// Whether the configuration allows the scheme of `uri`, what comes
    /// before its first `:`, in any case.
    fn allows_scheme(&self, uri: &[u8]) -> bool {
        let Some(colon) = uri.iter().position(|&byte| byte == b':') else {
            return false;
        };
        let scheme = &uri[..colon];
        self.link_schemes
            .iter()
            .any(|allowed| allowed.as_bytes().eq_ignore_ascii_case(scheme))
    }

    /// OSC 133, FinalTerm's semantic prompts: `A` starts a prompt, which
    /// also marks its row, `B` the command that the user types, and `C`
    /// its output, of the command's line, percent-encoded, after
    /// `cmdline_url=`, as fish and kitty's shells tell it, as `D` ends the
    /// command, with its status when a number follows. The text printed
    /// next is in that zone. `A`'s `redraw` option tells what the shell
    /// draws again of that prompt on a resize: `1`, the whole prompt, as by
    /// default; `last`, its last line; `0`, nothing. An `A` of no `redraw`
    /// that comes while a command runs is taken for a nested shell's, which
    /// may tell its prompts' starts alone: a resize clears none of its
    /// prompts until it tells more. One that comes at the prompt is the
    /// shell's own, drawing its prompt again, as at a resize.
    /// `P;k=r` starts a right prompt, of the prompt's zone, which the `B`
    /// after it ends without marking the input again; `P`'s other kinds
    /// change nothing.
    ///
    /// Lokyr's archive of a pane, [`Terminal::archive`], tells four options
    /// of its own: `A`'s `lokyr_spaced`, that the blank row before the
    /// prompt is there already; `C`'s `lokyr_started=` and `D`'s
    /// `lokyr_ended=`, the times of the command's start and end in
    /// milliseconds since the Unix epoch, in place of the times of their
    /// reading; and each mark's `lokyr_local`, that its command was this
    /// machine's, which counts while [`Terminal::set_reading_archive`] has
    /// the archive read alone. Lokyr's shells' integration tells each mark's
    /// `lokyr_token=`, the token of [`Terminal::set_shell_token`], and a
    /// kind of its own, `T`, a note of the token before a prompt that a
    /// shell marks itself, so that the next prompt's start, before another
    /// mark or a line feed of a row that holds text, is the shell's own;
    /// and `E`, what the shell notes of itself, [`Terminal::shell_note`],
    /// which counts of its token alone and marks nothing.
    /// Where the shell tells its token, a command that a mark of none makes
    /// is another's, as [`super::CommandMarks::foreign`] tells; otherwise, a
    /// prompt's start while a command runs makes its command another
    /// machine's.
    fn mark_prompt(&mut self, fields: &[u8]) {
        let mut fields = fields.split(|&byte| byte == b';');
        let kind = fields.next().unwrap_or_default();
        let options = fields.clone();
        let token = self.told_shell_token(options.clone());
        // The own shell's notes of itself, no mark of a prompt.
        if kind == b"E" {
            if token {
                self.note_shell(options);
            }
            return;
        }
        if kind == b"T" {
            self.note_own_prompt(token);
            return;
        }
        let noted = self.take_own_prompt_note();
        let own = token || noted;
        // Whose the command that the mark makes is, as its token tells,
        // where the shell tells one.
        let origin = self.shell_told_token.then_some(own);
        if kind == b"P" {
            match fields.find(|field| field.starts_with(b"k=")) {
                Some(b"k=r") => self.start_right_prompt(),
                Some(b"k=s") => self.start_secondary_prompt(),
                _ => {}
            }
            return;
        }
        // The input that goes on after a right prompt is the command
        // line's, whose start stays where its first `B` marked it.
        if kind == b"B" && self.end_right_prompt() {
            self.zone = Semantic::Input;
            return;
        }
        self.right_prompt = None;
        if kind == b"A" {
            // A program took the key, as one that Escape ends.
            self.input_waits = false;
        }
        if matches!(kind, b"C" | b"D") {
            self.forget_prompt_clicks();
            self.forget_line_note();
        }
        let mut status = None;
        if kind == b"D"
            && let Some(told) = fields
                .next()
                .and_then(|status| std::str::from_utf8(status).ok())
                .and_then(|status| status.parse().ok())
        {
            self.command_status = Some(told);
            status = Some(told);
        }
        // The line of the command that `C` starts, as the shell tells it.
        let line = (kind == b"C")
            .then(|| {
                fields
                    .clone()
                    .find_map(|field| field.strip_prefix(b"cmdline_url="))
            })
            .flatten();
        // The command's mark, of the cursor's cell, before the zone's.
        let mark = match kind {
            b"A" => Some(Mark::Prompt),
            b"B" => Some(Mark::Input),
            b"C" => Some(Mark::Output),
            b"D" => Some(Mark::End(status)),
            _ => None,
        };
        let kept_space = kind == b"A" && options.clone().any(|option| option == b"lokyr_spaced");
        let started = mark.is_some_and(|mark| self.mark_command(mark, kept_space, origin));
        // An archive's command of this machine's tells it at its marks.
        if self.reading_archive
            && mark.is_some()
            && !self.alternate_active
            && options.clone().any(|option| option == b"lokyr_local")
        {
            self.mark_last_local();
        }
        self.take_archived_times(options, kind == b"C" && started, kind == b"D");
        // The line that the mark that starts the command tells alone, as a
        // program that the command runs may print the mark too.
        if started && let Some(line) = line {
            self.tell_command_line(line);
        }
        if started {
            self.keep_entered(line, token);
        }
        // A new prompt drops the statuses of programs that worked or
        // waited (OSC 7501).
        if kind == b"A" {
            self.drop_statuses_at_prompt();
        }
        // A prompt's start while a command runs may be of a nested shell,
        // after `ssh` or `exec`, that tells its starts alone: its commands
        // print in its prompt's zone, which a resize would clear, until it
        // tells more, a `redraw` of this mark too. One at the prompt is the
        // shell's own, as it draws its prompt again after a resize.
        let nested = kind == b"A" && self.command_running;
        // Its command is another machine's, as far as the terminal tells,
        // where the shell's token does not tell it.
        if nested && origin.is_none() && !self.alternate_active {
            self.mark_last_foreign();
        }
        // The program that asked for the drags went with its command, one
        // that did not tell it too.
        if matches!(kind, b"A" | b"D") && self.command_running {
            self.forget_drops();
        }
        match kind {
            b"C" => self.command_running = true,
            b"A" | b"D" => self.command_running = false,
            _ => {}
        }
        // Each command's drawing and keys its own, from its output's start.
        if matches!(kind, b"A" | b"C" | b"D") {
            self.drew_at_top = false;
            self.keys_taken_at = None;
        }
        self.zone = match kind {
            b"A" => {
                self.take_prompt_options(fields.clone());
                if nested {
                    self.prompts_told = false;
                }
                // Each prompt's own, as the next may be another shell's.
                self.redraw = Redraw::Whole;
                for option in fields {
                    self.redraw = match option.strip_prefix(b"redraw=") {
                        Some(b"1") => Redraw::Whole,
                        Some(b"last") => Redraw::Last,
                        Some(b"0") => Redraw::Nothing,
                        _ => continue,
                    };
                    self.prompts_told = true;
                }
                let y = self.cursor().y;
                let (page, row) = self.screen_mut().rows.screen_row_mut(y);
                page.row_mut(row).set(RowFlag::PromptStart, true);
                Semantic::Prompt
            }
            b"B" => {
                self.prompts_told = true;
                Semantic::Input
            }
            b"C" => {
                self.prompts_told = true;
                Semantic::Output
            }
            b"D" => Semantic::Output,
            _ => return,
        };
    }

    /// OSC 0, 1 and 2: the window's title, the icon's, or both. In title
    /// mode 0, the title comes in hexadecimal, two digits a byte, and one
    /// that is not is ignored.
    fn set_titles(&mut self, title: &[u8], window: bool, icon: bool) {
        let title = if self.hex_titles {
            let Some(bytes) = title.chunks(2).map(hex_byte).collect::<Option<Vec<u8>>>() else {
                return;
            };
            text(&bytes)
        } else {
            text(title)
        };
        if icon {
            self.icon_title.clone_from(&title);
        }
        if window {
            self.title = title;
        }
        self.titles_changed();
        self.events.push(Event::TitleChanged);
    }

    /// OSC 7: the working directory, as a `file:` URL, of a path of
    /// [`MOST_FOLDER`] bytes at most and a host of [`MOST_HOST`].
    fn set_working_directory(&mut self, url: &[u8]) {
        let Some(rest) = url.strip_prefix(b"file://") else {
            return;
        };
        let slash = rest
            .iter()
            .position(|&byte| byte == b'/')
            .unwrap_or(rest.len());
        let (host, path) = rest.split_at(slash);
        if path.is_empty() {
            return;
        }
        self.take_working_directory(WorkingDirectory {
            host: text(&percent_decoded(host)),
            path: text(&percent_decoded(path)),
        });
    }

    /// OSC 9: a notification of its text, as iTerm2 takes it, but for
    /// ConEmu's numbered commands, a number from 1 to 12 followed by `;` or
    /// the string's end
    /// (<https://conemu.github.io/en/AnsiEscapeCodes.html#ConEmu_specific_OSC>):
    /// 9;4, the progress of a task, and 9;9, the working directory, taken;
    /// the others, as a message box or a tab's title, ignored. A text that
    /// starts with a number, as `3 files changed`, stays a notification.
    fn osc_9(&mut self, rest: &[u8]) {
        let at = rest
            .iter()
            .position(|&byte| byte == b';')
            .unwrap_or(rest.len());
        match decimal(&rest[..at]) {
            Some(4) => self.report_progress(rest),
            Some(9) => self.set_conemu_directory(rest.get(at + 1..).unwrap_or_default()),
            Some(1..=12) => {}
            _ => self.notify(String::new(), text(rest)),
        }
    }

    /// OSC 9;9: the working directory, as a path, quoted or not, which an
    /// absolute one alone gives, of the local host.
    fn set_conemu_directory(&mut self, path: &[u8]) {
        let path = path
            .strip_prefix(b"\"")
            .and_then(|quoted| quoted.strip_suffix(b"\""))
            .unwrap_or(path);
        if !path.starts_with(b"/") {
            return;
        }
        self.take_working_directory(WorkingDirectory {
            host: String::new(),
            path: text(path),
        });
    }

    /// Takes `directory` as the working directory, which a program told.
    fn take_working_directory(&mut self, directory: WorkingDirectory) {
        // A folder past the bounds, which no system's paths reach, is none,
        // as each command keeps the folder where it started.
        if directory.path.len() > MOST_FOLDER || directory.host.len() > MOST_HOST {
            self.working_directory = None;
            return;
        }
        self.working_directory = Some(std::sync::Arc::new(directory.clone()));
        self.events.push(Event::WorkingDirectory(directory));
    }

    /// OSC 9;4: the progress of a task, `4;state;progress`.
    fn report_progress(&mut self, fields: &[u8]) {
        let mut fields = fields.split(|&byte| byte == b';').skip(1);
        let mut number = || fields.next().and_then(decimal);
        let state = number().unwrap_or(0);
        let value = number().map(|value| value.min(100) as u8);
        let progress = match state {
            0 => Progress::Remove,
            1 => Progress::Set(value.unwrap_or(0)),
            2 => Progress::Error(value),
            3 => Progress::Indeterminate,
            4 => Progress::Paused(value),
            _ => return,
        };
        self.events.push(Event::Progress(progress));
    }

    /// A notification, from OSC 9 or 777.
    fn notify(&mut self, title: String, body: String) {
        self.events.push(Event::Notification { title, body });
    }

    /// OSC 6;1, iTerm2's tab color: `1;bg;red;brightness;N` sets one of
    /// red, green and blue, and `1;bg;*;default` goes back to the default.
    fn set_tab_color(&mut self, fields: &[u8]) {
        let fields: Vec<&[u8]> = fields.split(|&byte| byte == b';').collect();
        let color = match fields[..] {
            [b"1", b"bg", b"*", b"default"] => None,
            [b"1", b"bg", component, b"brightness", value] => {
                let Some(value) = decimal(value).and_then(|value| u8::try_from(value).ok()) else {
                    return;
                };
                let mut color = self.tab_color.unwrap_or_default();
                match component {
                    b"red" => color.r = value,
                    b"green" => color.g = value,
                    b"blue" => color.b = value,
                    _ => return,
                }
                Some(color)
            }
            _ => return,
        };
        self.tab_color = color;
        self.events.push(Event::TabColor(color));
    }
}

/// The text of `bytes`, as UTF-8, without its control characters.
pub(super) fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .chars()
        .filter(|c| !c.is_control())
        .collect()
}

/// Whether `bytes` are UTF-8 without control characters.
fn without_controls(bytes: &[u8]) -> bool {
    std::str::from_utf8(bytes).is_ok_and(|text| !text.chars().any(char::is_control))
}

/// The byte that `pair`, two hexadecimal digits, stands for.
pub(super) fn hex_byte(pair: &[u8]) -> Option<u8> {
    let &[high, low] = pair else {
        return None;
    };
    let digit = |byte: u8| char::from(byte).to_digit(16);
    // Two digits make at most 0xFF.
    Some((digit(high)? * 16 + digit(low)?) as u8)
}

/// The number that `digits` write in decimal, if they all are digits.
pub(super) fn decimal(digits: &[u8]) -> Option<u32> {
    if digits.is_empty() || digits.len() > 9 || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(digits).ok()?.parse().ok()
}

/// `bytes` with each `%` and two hexadecimal digits replaced by the byte
/// they stand for, as URLs encode them.
pub(super) fn percent_decoded(bytes: &[u8]) -> Vec<u8> {
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut rest = bytes;
    while let Some((&byte, after)) = rest.split_first() {
        let escaped = after.get(..2).and_then(hex_byte);
        match (byte, escaped) {
            (b'%', Some(value)) => {
                decoded.push(value);
                rest = &after[2..];
            }
            _ => {
                decoded.push(byte);
                rest = after;
            }
        }
    }
    decoded
}
