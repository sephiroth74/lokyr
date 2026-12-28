//! The word at the end of a command line's text, as a shell reads it: its
//! quotes, its escapes and `~` taken for what they stand for, and whether
//! it stands for a command's name or for one of its parameters; and the
//! text that a shell reads as a name, of the quote that is open.

use std::fmt::Write;

use lokyr_plugin_sdk::text::is_hidden;

/// The quote that is open where a text goes on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Quote {
    /// None.
    #[default]
    None,
    /// `'`.
    Single,
    /// `"`.
    Double,
}

/// The words of a command line after which a command's name comes still.
const BEFORE_A_COMMAND: [&str; 12] = [
    "!",
    "{",
    "if",
    "then",
    "elif",
    "else",
    "while",
    "until",
    "do",
    "time",
    "noglob",
    "nocorrect",
];

/// The commands whose parameters are a command, after their own options.
const TAKE_A_COMMAND: [&str; 9] = [
    "sudo", "doas", "env", "nohup", "command", "builtin", "exec", "xargs", "nice",
];

/// The commands whose parameters are folders alone.
const TAKE_FOLDERS: [&str; 4] = ["cd", "chdir", "pushd", "rmdir"];

/// The commands whose parameters are assignments, as `export FOLDER=~/x`.
const TAKE_ASSIGNMENTS: [&str; 5] = ["export", "typeset", "declare", "local", "readonly"];

/// The word at the end of a line's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    /// Whether it stands for a command's name, rather than a parameter.
    pub command: bool,
    /// Whether its command takes folders alone, as `cd`.
    pub folders: bool,
    /// Its text; none of one that a look at the line cannot tell, as of a
    /// variable, a command's output or a pattern.
    pub text: Option<Text>,
}

/// A word's text as the shell reads it, and where each of its characters
/// was typed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Text {
    characters: Vec<Character>,
    /// The quote open at its end.
    quote: Quote,
    /// Where the text after its first `=` starts, outside of quotes, if it
    /// has one.
    value: Option<usize>,
    /// Whether it is an assignment or an option of a value, whose value
    /// alone is a path.
    value_alone: bool,
}

/// A character of a word's text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Character {
    character: char,
    /// The bytes of the line before what typed it.
    at: usize,
    /// The quote open there.
    quote: Quote,
}

/// A path in a word's text: its folders, as `src/`, and the start of the
/// name after them, which completions go on from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Typed<'a> {
    text: &'a Text,
    /// Where the path starts in the text, and where its name does.
    path: usize,
    name: usize,
}

impl Text {
    /// The paths that it may be of: the text, and what follows its first
    /// `=`, as `if=disk.img`'s.
    pub fn paths(&self) -> impl Iterator<Item = Typed<'_>> {
        let whole = (!self.value_alone).then_some(0);
        whole.into_iter().chain(self.value).map(|path| Typed {
            text: self,
            path,
            name: self.characters[path..]
                .iter()
                .rposition(|typed| typed.character == '/')
                .map_or(path, |slash| path + slash + 1),
        })
    }

    fn characters(&self, range: std::ops::Range<usize>) -> String {
        self.characters[range]
            .iter()
            .map(|typed| typed.character)
            .collect()
    }
}

impl Typed<'_> {
    /// Its folders, up to its last `/`; empty of a name alone.
    pub fn folder(&self) -> String {
        self.text.characters(self.path..self.name)
    }

    /// The start of the name after them; empty of none typed yet.
    pub fn name(&self) -> String {
        self.text.characters(self.name..self.text.characters.len())
    }

    /// Where its name starts, in the bytes of the line; none of none typed
    /// yet, which starts at the line's end.
    pub fn starts_at(&self) -> Option<usize> {
        Some(self.text.characters.get(self.name)?.at)
    }

    /// Whether it starts with a `-`, as an option does.
    pub fn is_option(&self) -> bool {
        self.path == 0
            && self
                .text
                .characters
                .first()
                .is_some_and(|typed| typed.character == '-')
    }

    /// What completes it with `name` and `end` after it, in `line`, its
    /// line's text: the characters to erase at the line's end, and the text
    /// to type after; none of a name that does not start as it does,
    /// whatever the case of its small letters, or whose erased part holds
    /// more than ASCII, of which a shell may erase otherwise than a
    /// character a time.
    pub fn completed(&self, line: &str, name: &str, end: End) -> Option<(usize, String)> {
        let typed = &self.text.characters[self.name..];
        let mut rest = name.chars();
        let mut exact = 0;
        let mut same = 0;
        for typed in typed {
            let of_name = rest.next()?;
            if of_name == typed.character && exact == same {
                exact += 1;
            } else if of_name != typed.character
                && !(typed.character.is_lowercase()
                    && of_name.to_lowercase().eq(std::iter::once(typed.character)))
            {
                return None;
            }
            same += 1;
        }
        let kept: usize = name.chars().take(exact).map(char::len_utf8).sum();
        let (erase, quote) = match typed.get(exact) {
            Some(from) if exact < same => {
                let erased = line.get(from.at..)?;
                if !erased.is_ascii() {
                    return None;
                }
                (erased.len(), from.quote)
            }
            _ => (0, self.text.quote),
        };
        // A name that would pass for an option is of its folder.
        let own_folder = self.path == 0 && self.name == 0 && typed.is_empty();
        let starts = self.path == self.name && exact == 0;
        let mut text = String::new();
        if own_folder && name.starts_with('-') {
            text.push_str("./");
        }
        write_name(&mut text, &name[kept..], quote, starts);
        match (end, quote) {
            (End::Folder, _) => text.push('/'),
            (End::Name, Quote::Single) => text.push('\''),
            (End::Name, Quote::Double) => text.push('"'),
            (End::Name, Quote::None) => {}
        }
        Some((erase, text))
    }
}

/// What follows a name that completes a word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// A `/`, after which the word goes on, its quote open still.
    Folder,
    /// Nothing but the end of its quote, if one is open.
    Name,
}

/// Writes `name` after `out` as zsh and bash read it where `quote` is open,
/// as zsh's own completions write it; `starts`, where it starts a word. A
/// control character, or one that hides, goes as its code in `$'…'`, so
/// that what is typed runs nothing and shows whole.
fn write_name(out: &mut String, name: &str, quote: Quote, starts: bool) {
    let mark = match quote {
        Quote::None => "",
        Quote::Single => "'",
        Quote::Double => "\"",
    };
    let coded = |c: char| c.is_control() || is_hidden(c);
    let mut rest = name.char_indices().peekable();
    while let Some((at, c)) = rest.next() {
        if coded(c) {
            out.push_str(mark);
            out.push_str("$'");
            let mut next = Some(c);
            while let Some(c) = next {
                match c {
                    '\n' => out.push_str("\\n"),
                    '\t' => out.push_str("\\t"),
                    '\r' => out.push_str("\\r"),
                    c => {
                        for byte in c.encode_utf8(&mut [0; 4]).bytes() {
                            let _ = write!(out, "\\{byte:03o}");
                        }
                    }
                }
                next = rest.next_if(|&(_, c)| coded(c)).map(|(_, c)| c);
            }
            out.push('\'');
            out.push_str(mark);
            continue;
        }
        match quote {
            Quote::None => {
                let special = " !\"$&'()*;<>?[\\]^`{|}#".contains(c)
                    || (at == 0 && starts && matches!(c, '~' | '='));
                if special {
                    out.push('\\');
                }
                out.push(c);
            }
            Quote::Single if c == '\'' => out.push_str("'\\''"),
            Quote::Single => out.push(c),
            // A history's search, which each shell escapes its own way in
            // the quotes, and both out of them.
            Quote::Double if c == '!' => out.push_str("\"\\!\""),
            Quote::Double => {
                if matches!(c, '$' | '`' | '"' | '\\') {
                    out.push('\\');
                }
                out.push(c);
            }
        }
    }
}

/// Reads the word at the end of `line`, a command line's text up to the
/// cursor, of `home` for `~`: empty of a text that a space ends, or of
/// nothing typed.
pub fn at_end(line: &str, home: Option<&str>) -> Word {
    let mut reader = Reader {
        line: line.chars().collect(),
        home,
        ..Reader::default()
    };
    reader.read();
    reader.end()
}

/// A command as it is read, up to where the reader is.
#[derive(Debug, Default)]
struct Command {
    /// Its name, once it is read.
    name: Option<String>,
    /// Whether it comes after one that takes a command, as `sudo`, whose
    /// options come before its name.
    after_another: bool,
    /// Whether the next word is a redirection's file.
    redirects: bool,
    /// Whether its words are values rather than a command's, as an array's.
    values: bool,
    /// The word that is read, if one started, and the quote open in it.
    word: Option<Part>,
    quote: Quote,
    /// What ends it, of one within another, as `$(…)`.
    closes: Option<char>,
}

/// A word as it is read.
#[derive(Debug, Default)]
struct Part {
    text: Text,
    /// Whether what it stands for cannot be told.
    unknown: bool,
    /// Whether it holds a quote or an escape.
    quoted: bool,
    /// Whether it starts with a home's path, of no `/` after it yet.
    home_alone: bool,
}

/// Reads a command line's text, a character after the other.
#[derive(Default)]
struct Reader<'a> {
    line: Vec<char>,
    home: Option<&'a str>,
    at: usize,
    /// The bytes read.
    bytes: usize,
    command: Command,
    /// The commands that the one read is within, the innermost last.
    around: Vec<Command>,
}

/// The most commands within each other that are read, past which the rest
/// of the line is of none.
const DEEPEST: usize = 32;

impl Reader<'_> {
    fn peek(&self) -> Option<char> {
        self.line.get(self.at).copied()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.at += 1;
        self.bytes += c.len_utf8();
        Some(c)
    }

    /// The word that is read, which starts now if none did.
    fn part(&mut self) -> &mut Part {
        self.command.word.get_or_insert_default()
    }

    fn unknown(&mut self) {
        self.part().unknown = true;
    }

    /// Takes `character`, typed from the byte `at` on, for the word's.
    fn take(&mut self, character: char, at: usize) {
        let quote = self.command.quote;
        let part = self.part();
        part.text.characters.push(Character {
            character,
            at,
            quote,
        });
        part.home_alone &= character != '/';
    }

    /// Takes the home's path for the word's start, or for its value's; a
    /// word that cannot be told of no home.
    fn take_home(&mut self, at: usize) {
        match self.home {
            Some(home) => {
                for character in home.trim_end_matches('/').chars() {
                    self.take(character, at);
                }
                self.part().home_alone = true;
            }
            None => self.unknown(),
        }
    }

    fn read(&mut self) {
        while self.around.len() <= DEEPEST {
            let at = self.bytes;
            let before = self.at.checked_sub(1).map(|before| self.line[before]);
            let Some(c) = self.next() else {
                return;
            };
            match self.command.quote {
                Quote::Single => match c {
                    '\'' => self.command.quote = Quote::None,
                    _ => self.take(c, at),
                },
                Quote::Double => match c {
                    '"' => self.command.quote = Quote::None,
                    '\\' => match self.peek() {
                        Some(escaped @ ('$' | '`' | '"' | '\\')) => {
                            self.next();
                            self.take(escaped, at);
                        }
                        // zsh takes it for a `!`, and bash for both.
                        None | Some('!') => self.unknown(),
                        Some(_) => self.take(c, at),
                    },
                    '$' => self.dollar(at),
                    '`' => self.backtick(),
                    _ => self.take(c, at),
                },
                Quote::None => self.plain(c, at, before),
            }
        }
        self.command = Command::default();
        self.unknown();
    }

    /// Reads `c`, of no quote, after the character `before`.
    fn plain(&mut self, c: char, at: usize, before: Option<char>) {
        let redirected = self.command.redirects && matches!(before, Some('<' | '>'));
        match c {
            ' ' | '\t' => self.end_word(),
            // As in `2>&1` and `>|`.
            '&' | '|' if redirected => {}
            ';' | '&' | '|' | '\n' => {
                self.next_command();
            }
            '<' | '>' => {
                // The number of a redirection's stream, as in `2>`.
                let number = self.command.word.as_ref().is_some_and(|word| {
                    let digits = &word.text.characters;
                    !word.quoted
                        && !word.unknown
                        && !digits.is_empty()
                        && digits.iter().all(|typed| typed.character.is_ascii_digit())
                });
                if number {
                    self.command.word = None;
                } else {
                    self.end_word();
                }
                self.command.redirects = true;
            }
            '(' => {
                // `name=(` holds values, `<(` a command whose output is a
                // file, and any other, of no word, commands.
                let values = self.command.word.is_some();
                if values || redirected {
                    self.unknown();
                }
                self.go_in(')', values);
            }
            ')' | '`' if self.command.closes == Some(c) => {
                self.command = self.around.pop().unwrap_or_default();
            }
            ')' => self.next_command(),
            '`' => self.backtick(),
            '$' => self.dollar(at),
            '\\' => match self.next() {
                Some(escaped) => {
                    self.part().quoted = true;
                    self.take(escaped, at);
                }
                None => self.unknown(),
            },
            '\'' => {
                self.part().quoted = true;
                self.command.quote = Quote::Single;
            }
            '"' => {
                self.part().quoted = true;
                self.command.quote = Quote::Double;
            }
            '*' | '?' | '[' => self.unknown(),
            // `{` alone starts a list of commands; any other, a pattern.
            '{' if self.command.word.is_none() && matches!(self.peek(), None | Some(' ')) => {
                self.take(c, at);
            }
            '{' => self.unknown(),
            '~' if self.starts_a_path() => {
                if self.peek() == Some('/') && self.expands_home() {
                    self.take_home(at);
                } else {
                    self.unknown();
                }
            }
            '=' => {
                self.take(c, at);
                let text = &mut self.part().text;
                let after = text.characters.len();
                text.value.get_or_insert(after);
            }
            _ => self.take(c, at),
        }
    }

    /// Ends the command that is read, for the next one of its list.
    fn next_command(&mut self) {
        self.command = Command {
            closes: self.command.closes,
            ..Command::default()
        };
    }

    /// Whether the word is at its start, or at its value's.
    fn starts_a_path(&self) -> bool {
        self.command.word.as_ref().is_none_or(|word| {
            let read = word.text.characters.len();
            !word.unknown && (read == 0 && !word.quoted || word.text.value == Some(read))
        })
    }

    /// Whether `~` is the home there: at a word's start, and at the value's
    /// of an assignment.
    fn expands_home(&self) -> bool {
        self.command
            .word
            .as_ref()
            .is_none_or(|word| word.text.characters.is_empty() || self.is_assignment(word))
    }

    /// Whether `word`, the one that is read, assigns its value to a name.
    fn is_assignment(&self, word: &Part) -> bool {
        let takes = match &self.command.name {
            None => !self.command.values,
            Some(name) => TAKE_ASSIGNMENTS.contains(&name.as_str()),
        };
        takes
            && word.text.value.is_some_and(|value| {
                let name = &word.text.characters[..value.saturating_sub(1)];
                let start = |c: char| c.is_ascii_alphabetic() || c == '_';
                name.first().is_some_and(|typed| start(typed.character))
                    && name
                        .iter()
                        .all(|typed| start(typed.character) || typed.character.is_ascii_digit())
            })
    }

    /// Reads what follows a `$`, typed at the byte `at`.
    fn dollar(&mut self, at: usize) {
        let quoted = self.command.quote == Quote::Double;
        match self.peek() {
            Some('(') => {
                self.next();
                self.unknown();
                self.go_in(')', false);
            }
            Some('{') => {
                self.unknown();
                while self.next().is_some_and(|c| c != '}') {}
            }
            Some('\'') if !quoted => {
                self.unknown();
                self.next();
                while let Some(c) = self.next() {
                    match c {
                        '\\' => {
                            self.next();
                        }
                        '\'' => break,
                        _ => {}
                    }
                }
            }
            Some(c) if c.is_ascii_alphanumeric() || c == '_' => {
                let mut name = String::new();
                while let Some(c) = self
                    .peek()
                    .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
                {
                    self.next();
                    name.push(c);
                }
                if name == "HOME" && (self.starts_a_path() || self.is_empty()) {
                    self.take_home(at);
                } else {
                    self.unknown();
                }
            }
            None | Some('?' | '!' | '$' | '#' | '@' | '*' | '-' | '"') => self.unknown(),
            Some(_) => self.take('$', at),
        }
    }

    /// Whether nothing of the word was read but a quote.
    fn is_empty(&self) -> bool {
        self.command
            .word
            .as_ref()
            .is_none_or(|word| word.text.characters.is_empty() && !word.unknown)
    }

    /// Reads a `` ` ``, which starts a command within the word, or ends it.
    fn backtick(&mut self) {
        let within = self
            .around
            .iter()
            .rposition(|command| command.closes == Some('`'));
        if self.command.closes == Some('`') || within.is_some() {
            // The one that it ends, and what it left open within it.
            while self.command.closes != Some('`') {
                self.command = self.around.pop().unwrap_or_default();
            }
            self.command = self.around.pop().unwrap_or_default();
        } else {
            self.unknown();
            self.go_in('`', false);
        }
    }

    /// Goes into a command, or into values, within the word that is read,
    /// up to `closes`.
    fn go_in(&mut self, closes: char, values: bool) {
        let command = Command {
            closes: Some(closes),
            values,
            ..Command::default()
        };
        self.around
            .push(std::mem::replace(&mut self.command, command));
    }

    /// Ends the word that is read, if one is, for its command to know what
    /// comes next.
    fn end_word(&mut self) {
        let Some(word) = self.command.word.take() else {
            return;
        };
        if std::mem::take(&mut self.command.redirects)
            || self.command.values
            || self.command.name.is_some()
            || self.is_assignment(&word)
        {
            return;
        }
        let text = word.text.characters(0..word.text.characters.len());
        if !word.quoted && !word.unknown {
            if BEFORE_A_COMMAND.contains(&text.as_str())
                || self.command.after_another && text.starts_with('-')
            {
                return;
            }
            if TAKE_A_COMMAND.contains(&text.as_str()) {
                self.command.after_another = true;
                return;
            }
        }
        self.command.name = Some(text);
    }

    /// The word at the line's end.
    fn end(mut self) -> Word {
        let part = self.command.word.take().unwrap_or_default();
        let command = &self.command;
        let assigns = self.is_assignment(&part);
        let of_option = part
            .text
            .characters
            .first()
            .is_some_and(|typed| typed.character == '-');
        let names_command = command.name.is_none()
            && !command.values
            && !command.redirects
            && !assigns
            && !(command.after_another && of_option);
        let folders = !command.redirects
            && command
                .name
                .as_deref()
                .is_some_and(|name| TAKE_FOLDERS.contains(&name));
        let text = Text {
            quote: command.quote,
            value_alone: part.text.value.is_some() && (assigns || of_option),
            ..part.text
        };
        Word {
            command: names_command,
            folders,
            text: (!part.unknown && !part.home_alone).then_some(text),
        }
    }
}
