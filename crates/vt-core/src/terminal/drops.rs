//! kitty's drag and drop protocol, OSC 72, of the drags that come over the
//! terminal: a program asks for them, answers each one, and asks for the
//! data of what is dropped, of its files one at a time where it runs on
//! another machine. The terminal reads what the program asks; the
//! embedder, which the drags come to, tells the program of them and gives
//! it the data, as [`DropMessage`] writes them:
//! <https://sw.kovidgoyal.net/kitty/dnd-protocol/>.
//!
//! The drags that a program starts are [`super::drags`]'s.

use std::fmt::Write as _;

use super::{Terminal, clipboard};
use crate::parser::StringEnd;

/// The most bytes of a list of types, past which the whole of it is
/// ignored.
pub(super) const MOST_LIST: usize = 64 * 1024;

/// The most bytes of a machine's id, past which it is no machine's.
const MOST_MACHINE: usize = 256;

/// The most requests that wait for [`Terminal::take_drop_requests`]: past
/// them one [`DropRequest::TooMany`] tells the rest.
pub const MOST_DROP_REQUESTS: usize = 128;

/// The most bytes of a message's payload, as base64 or a list has them,
/// past which it goes in chunks; and those of data that they hold.
const CHUNK: usize = 4096;
const CHUNK_OF_DATA: usize = CHUNK / 4 * 3;

/// The answer to `t=q`, of what the terminal takes of the protocol's later
/// additions: the type of a link's target.
const FEATURES: &str = "T=1";

/// What a program asked of the drags over its terminal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DropTarget {
    /// The types that it named as it asked, which a system may tell a
    /// window of only once they are asked for.
    pub types: Vec<String>,
    /// The number that every message to it tells again, as a multiplexer
    /// needs; 0 for none.
    pub client: u32,
    /// The id of the machine that it runs on, as it told it: none of a
    /// program that told none.
    pub machine: Option<String>,
    /// How many programs that asked before it went: what is dropped for one
    /// is not the next one's to ask for.
    pub before: u64,
    /// Its answer to the drag that is over the terminal; none before it
    /// answered.
    pub answer: Option<DropAnswer>,
}

/// A program's answer to a drag over its terminal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropAnswer {
    /// What it would do of a drop.
    pub action: DropAction,
    /// The types that it wants, from the one that it likes the most; none
    /// for every type offered.
    pub types: Option<Vec<String>>,
}

/// What a program does with what is dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropAction {
    /// Nothing: it does not take it.
    Refuse,
    /// It copies it.
    Copy,
    /// It moves it.
    Move,
}

impl DropAction {
    /// The action of the protocol's number, `Refuse` of any other.
    fn of(number: i64) -> Self {
        match number {
            1 => Self::Copy,
            2 => Self::Move,
            _ => Self::Refuse,
        }
    }

    /// The protocol's number of the action.
    pub(super) fn number(self) -> u8 {
        match self {
            Self::Refuse => 0,
            Self::Copy => 1,
            Self::Move => 2,
        }
    }
}

/// What a program asks of a drop: every number is as it told it, from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropRequest {
    /// The data of a type, by its place in the list of the drop's message.
    Type {
        /// The type's place.
        index: i64,
    },
    /// A file of the drop's list of files.
    File {
        /// The place of `text/uri-list` among the types.
        index: i64,
        /// The file's place in the list.
        file: i64,
    },
    /// An entry of a folder that was listed.
    Entry {
        /// The folder's number, as its listing told it.
        folder: i64,
        /// The entry's place in the listing.
        entry: i64,
    },
    /// No more of a folder that was listed.
    Close {
        /// The folder's number.
        folder: i64,
    },
    /// The end of the drop, of what the program did with it: `Refuse`
    /// where it gave it up.
    End {
        /// What it did.
        action: DropAction,
    },
    /// More requests than [`MOST_DROP_REQUESTS`] came at once: the first
    /// that was let go.
    TooMany {
        /// The `x`, `y` and `Y` of the request.
        keys: [i64; 3],
    },
}

impl DropRequest {
    /// The `x`, `y` and `Y` that name the request in its answers.
    fn keys(self) -> [i64; 3] {
        match self {
            Self::Type { index } => [index, 0, 0],
            Self::File { index, file } => [index, file, 0],
            Self::Entry { folder, entry } => [entry, 0, folder],
            Self::Close { folder } => [0, 0, folder],
            Self::End { .. } => [0; 3],
            Self::TooMany { keys } => keys,
        }
    }
}

/// What the data given to a request is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropData {
    /// The bytes of a type or of a file.
    Bytes,
    /// The list of files, given to a program of another machine, which
    /// asks for each of them.
    RemoteFiles,
    /// The path that a link holds, and whether what it leads to is a
    /// folder, where that is known.
    Link {
        /// Whether its target is a folder.
        folder: Option<bool>,
    },
    /// The names of a folder's entries, a NUL between them, and the number
    /// that the folder's requests name it of, past 1.
    Folder(u32),
}

/// What the embedder tells the program of a drag over its terminal, or
/// answers to its requests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropMessage<'a> {
    /// The drag is over a cell, or was dropped there.
    Over {
        /// Whether it was dropped.
        dropped: bool,
        /// The cell's column and row, from the screen's top left.
        cell: (u16, u16),
        /// The place in pixels, from the screen's top left.
        pixel: (u32, u32),
        /// Whether its source lets it be copied.
        copies: bool,
        /// Whether its source lets it be moved.
        moves: bool,
        /// The types that it offers, told at each place, as programs read
        /// them there, though the protocol asks for them as it comes and as
        /// they change alone.
        types: &'a [String],
    },
    /// The drag left the terminal, or ended elsewhere.
    Left,
    /// Some of the data that answers a request, which
    /// [`DropMessage::End`] follows once it has all come; none of no
    /// bytes, which would end it.
    Data {
        /// The request.
        request: DropRequest,
        /// What the data is.
        data: DropData,
        /// The bytes.
        bytes: &'a [u8],
    },
    /// All the data that answers a request came.
    End {
        /// The request.
        request: DropRequest,
        /// What the data was.
        data: DropData,
    },
    /// A request failed, which ends the drop.
    Failed {
        /// The request.
        request: DropRequest,
        /// The error's POSIX name, as `ENOENT`.
        error: &'a str,
        /// What it says of it, of printable ASCII.
        text: &'a str,
    },
}

impl DropMessage<'_> {
    /// Writes the message to `out`, for the program that asked for the
    /// drags as `client`.
    pub fn encode(&self, client: u32, out: &mut Vec<u8>) {
        let mut head = String::from("\x1b]72;t=");
        match *self {
            Self::Over {
                dropped,
                cell,
                pixel,
                copies,
                moves,
                types,
            } => {
                let kind = if dropped { 'M' } else { 'm' };
                let actions = u8::from(copies) | u8::from(moves) << 1;
                let _ = write!(
                    head,
                    "{kind}:x={}:y={}:X={}:Y={}:o={actions}",
                    cell.0, cell.1, pixel.0, pixel.1
                );
                let list = types.join(" ");
                chunked(&head, client, list.as_bytes().chunks(CHUNK), out, |part| {
                    part.to_vec()
                });
            }
            Self::Left => {
                head.push_str("m:x=-1:y=-1");
                ended(&head, client, out);
            }
            Self::Data {
                request,
                data,
                bytes,
            } => {
                answers(&mut head, 'r', request, Some(data));
                chunked(&head, client, bytes.chunks(CHUNK_OF_DATA), out, |part| {
                    clipboard::encode(part).into_bytes()
                });
            }
            Self::End { request, data } => {
                answers(&mut head, 'r', request, Some(data));
                ended(&head, client, out);
            }
            Self::Failed {
                request,
                error,
                text,
            } => {
                answers(&mut head, 'R', request, None);
                let told = format!("{error}:{text}");
                chunked(&head, client, [told.as_bytes()].into_iter(), out, |part| {
                    part.to_vec()
                });
            }
        }
    }
}

/// Writes in `head` what an answer of `kind` to `request` starts with, of
/// `data`.
fn answers(head: &mut String, kind: char, request: DropRequest, data: Option<DropData>) {
    head.push(kind);
    for (key, value) in ['x', 'y', 'Y'].into_iter().zip(request.keys()) {
        if value != 0 {
            let _ = write!(head, ":{key}={value}");
        }
    }
    match data {
        None | Some(DropData::Bytes) => {}
        Some(DropData::RemoteFiles) => head.push_str(":X=1"),
        Some(DropData::Link { folder }) => {
            head.push_str(":X=1");
            if let Some(folder) = folder {
                let _ = write!(head, ":T={}", if folder { 2 } else { 1 });
            }
        }
        Some(DropData::Folder(number)) => {
            let _ = write!(head, ":X={number}");
        }
    }
}

/// Writes a message of `head` and of no payload.
pub(super) fn ended(head: &str, client: u32, out: &mut Vec<u8>) {
    out.extend_from_slice(head.as_bytes());
    if client != 0 {
        out.extend_from_slice(format!(":i={client}").as_bytes());
    }
    out.extend_from_slice(b"\x1b\\");
}

/// Writes a message of `head` for each of `parts`, as `write` gives it, all
/// but the last telling that more follows; one of no payload for none.
fn chunked<'a>(
    head: &str,
    client: u32,
    parts: impl ExactSizeIterator<Item = &'a [u8]>,
    out: &mut Vec<u8>,
    write: impl Fn(&[u8]) -> Vec<u8>,
) {
    let last = parts.len();
    if last == 0 {
        ended(head, client, out);
        return;
    }
    for (at, part) in parts.enumerate() {
        out.extend_from_slice(head.as_bytes());
        if client != 0 {
            out.extend_from_slice(format!(":i={client}").as_bytes());
        }
        out.extend_from_slice(if at + 1 < last { b":m=1;" } else { b":m=0;" });
        out.extend(write(part));
        out.extend_from_slice(b"\x1b\\");
    }
}

/// What the terminal keeps of the protocol.
#[derive(Debug, Default)]
pub(super) struct Drops {
    /// Whether the embedder gives its programs the drags.
    taken: bool,
    /// Whether the program asked for them, and as what.
    wanted: bool,
    target: DropTarget,
    /// The program's requests, which the embedder takes.
    requests: Vec<DropRequest>,
    /// The message that comes in chunks, until its last.
    chunks: Option<Chunks>,
}

/// A message that comes in chunks: the first's keys, and the payload so
/// far, none of one that nothing reads or past [`MOST_LIST`].
#[derive(Debug)]
struct Chunks {
    keys: Keys,
    payload: Option<Vec<u8>>,
}

impl Chunks {
    /// Takes `payload` after what came before.
    fn take(&mut self, payload: &[u8]) {
        let fits = |kept: &Vec<u8>| kept.len() + payload.len() <= MOST_LIST;
        match self.payload.as_mut().filter(|kept| fits(kept)) {
            Some(kept) => kept.extend_from_slice(payload),
            None => self.payload = None,
        }
    }
}

/// The keys of a message, each as the protocol has it where it is not
/// told.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Keys {
    /// `t`; none where it is not told, for `a`.
    kind: Option<u8>,
    /// `m`: whether more of the message follows.
    more: bool,
    /// `i`.
    pub(super) client: u32,
    /// `o`.
    pub(super) action: i64,
    pub(super) x: i64,
    pub(super) y: i64,
    /// Whether `y` is told.
    pub(super) told_y: bool,
    /// `X`.
    pub(super) across: i64,
    /// `Y`.
    pub(super) folder: i64,
}

impl Keys {
    /// The keys of `metadata`, `key=value` pairs between colons, those that
    /// the terminal does not know skipped; none where one that it knows has
    /// no value that it takes.
    fn read(metadata: &[u8]) -> Option<Self> {
        let mut keys = Self::default();
        for pair in metadata.split(|&byte| byte == b':') {
            let Some((&[key], value)) = pair
                .iter()
                .position(|&byte| byte == b'=')
                .map(|at| (&pair[..at], &pair[at + 1..]))
            else {
                continue;
            };
            match key {
                b't' => {
                    let &[kind] = value else { return None };
                    keys.kind = Some(kind);
                }
                b'm' => keys.more = number(value)? != 0,
                b'i' => keys.client = u32::try_from(number(value)?).ok()?,
                b'o' => keys.action = number(value)?,
                b'x' => keys.x = number(value)?,
                b'y' => (keys.y, keys.told_y) = (number(value)?, true),
                b'X' => keys.across = number(value)?,
                b'Y' => keys.folder = number(value)?,
                _ => {}
            }
        }
        Some(keys)
    }

    /// `t`, or its default.
    pub(super) fn kind(&self) -> u8 {
        self.kind.unwrap_or(b'a')
    }
}

/// The integer of 32 bits, signed or not, that `value` writes.
fn number(value: &[u8]) -> Option<i64> {
    let number: i64 = std::str::from_utf8(value).ok()?.parse().ok()?;
    (i64::from(i32::MIN)..=i64::from(u32::MAX))
        .contains(&number)
        .then_some(number)
}

/// The types of `list`, spaces between them, those of a character that no
/// type has skipped.
fn types(list: &[u8]) -> Vec<String> {
    list.split(|&byte| byte == b' ')
        .filter(|name| !name.is_empty() && name.iter().all(u8::is_ascii_graphic))
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .collect()
}

impl Terminal {
    /// OSC 72 of `fields`, the string after `72;`: the query answered, as
    /// it ended, and what the program asks of the drags kept, for the
    /// embedder that gives them.
    pub(super) fn drag_and_drop(&mut self, fields: &[u8], end: StringEnd) {
        if !self.drops.taken || self.reading_archive {
            return;
        }
        let (metadata, payload) = match fields.iter().position(|&byte| byte == b';') {
            Some(at) => (&fields[..at], &fields[at + 1..]),
            None => (fields, &[][..]),
        };
        let Some(keys) = Keys::read(metadata) else {
            return;
        };
        // A query comes between the chunks of a message too.
        if keys.kind() == b'q' {
            let client = match keys.client {
                0 => String::new(),
                client => format!(":i={client}"),
            };
            self.reply_osc(&format!("72;t=q{client};{FEATURES}"), end);
            return;
        }
        // A chunk after the first tells no kind, or the first's: another
        // starts a message of its own, as of a program that the one before
        // left its message to.
        let mut chunks = match self.drops.chunks.take() {
            Some(chunks) if keys.kind.is_none_or(|kind| kind == chunks.keys.kind()) => chunks,
            _ => Chunks {
                keys,
                payload: matches!(keys.kind(), b'a' | b'm' | b'o').then(Vec::new),
            },
        };
        // The data of a drag is taken as it comes, each chunk.
        if matches!(chunks.keys.kind(), b'p' | b'e') {
            let first = chunks.keys;
            self.drops.chunks = keys.more.then_some(chunks);
            self.drag_data(first, payload, keys.more);
            return;
        }
        chunks.take(payload);
        if keys.more {
            self.drops.chunks = Some(chunks);
            return;
        }
        let Chunks { keys, payload } = chunks;
        match (keys.kind(), payload) {
            (b'o' | b'P' | b'E', payload) => {
                self.drag_source_says(keys, payload.as_deref());
            }
            (b'a', Some(payload)) if keys.x == 1 => {
                self.drops.target.machine = machine(&payload);
            }
            (b'a', Some(payload)) => {
                self.drops.wanted = true;
                self.drops.target = DropTarget {
                    types: types(&payload),
                    client: keys.client,
                    before: self.drops.target.before,
                    ..DropTarget::default()
                };
            }
            (b'A', _) => {
                self.forget_drop_target();
            }
            (b'm', Some(payload)) => {
                let types = types(&payload);
                self.drops.target.answer = Some(DropAnswer {
                    action: DropAction::of(keys.action),
                    types: (!types.is_empty()).then_some(types),
                });
            }
            (b'r', _) => self.request_drop(keys),
            _ => {}
        }
    }

    /// Keeps the request of `keys`, for the embedder to take.
    fn request_drop(&mut self, keys: Keys) {
        let requests = &mut self.drops.requests;
        let request = match (keys.x, keys.y, keys.folder) {
            (0, 0, 0) => DropRequest::End {
                action: DropAction::of(keys.action),
            },
            (0, _, folder @ (..=-1 | 1..)) => DropRequest::Close { folder },
            (entry, _, folder @ (..=-1 | 1..)) => DropRequest::Entry { folder, entry },
            (index, 0, 0) => DropRequest::Type { index },
            (index, file, 0) => DropRequest::File { index, file },
        };
        if requests.len() < MOST_DROP_REQUESTS {
            requests.push(request);
        } else if requests.len() == MOST_DROP_REQUESTS {
            requests.push(DropRequest::TooMany {
                keys: request.keys(),
            });
        }
    }

    unstable! {
    /// Whether the embedder gives the terminal's program the drags that
    /// come over it, and answers what the program asks of them: OSC 72 is
    /// ignored, its query too, until it does.
    pub fn set_takes_drops(&mut self, taken: bool) {
        self.drops.taken = taken;
    }
    }

    unstable! {
    /// What the program asked of the drags over the terminal; none of one
    /// that asked for none, or no longer.
    pub fn drop_target(&self) -> Option<&DropTarget> {
        self.drops.wanted.then_some(&self.drops.target)
    }
    }

    unstable! {
    /// Forgets the program's answer, as another drag comes over the
    /// terminal, which the program answers anew.
    pub fn forget_drop_answer(&mut self) {
        self.drops.target.answer = None;
    }
    }

    unstable! {
    /// Takes what the program asked of a drop since the last call.
    pub fn take_drop_requests(&mut self) -> Vec<DropRequest> {
        std::mem::take(&mut self.drops.requests)
    }
    }

    unstable! {
    /// Forgets that the program asked for the drags, as it goes, and what
    /// it offered to drag: whether it had asked for them.
    pub fn forget_drops(&mut self) -> bool {
        self.forget_drags();
        self.forget_drop_target()
    }
    }

    /// Forgets that the program asked for the drags: whether it had.
    fn forget_drop_target(&mut self) -> bool {
        let Drops {
            taken,
            wanted,
            ref target,
            ..
        } = self.drops;
        self.drops = Drops {
            taken,
            target: DropTarget {
                before: target.before + u64::from(wanted),
                ..DropTarget::default()
            },
            ..Drops::default()
        };
        wanted
    }
}

/// The machine that a program told as `payload`: none of an empty one, and
/// one that is no machine's, of no name, where it does not read as an id.
pub(super) fn machine(payload: &[u8]) -> Option<String> {
    if payload.is_empty() {
        return None;
    }
    let reads = payload.len() <= MOST_MACHINE && payload.iter().all(u8::is_ascii_graphic);
    Some(if reads {
        String::from_utf8_lossy(payload).into_owned()
    } else {
        String::new()
    })
}

#[cfg(test)]
mod tests;
