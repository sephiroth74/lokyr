//! kitty's drag and drop protocol, OSC 72, of the drags that a program
//! starts from the terminal: it tells that it has something to drag; as the
//! user drags from the terminal, which the embedder tells it, it offers
//! what it holds there, some of the data and a picture sent ahead, then
//! asks for the drag to start. The embedder, which has the drags, starts it
//! and tells the program how it goes, as [`DragMessage`] writes it, and
//! asks for the data that was not sent ahead:
//! <https://sw.kovidgoyal.net/kitty/dnd-protocol/>.
//!
//! Nothing that a program says starts a drag, nor takes memory, but while
//! the user drags. The data of the files of another machine is not asked
//! for, and what a program says of them is ignored.

use std::fmt::Write as _;

use super::Terminal;
use super::drops::{DropAction, Keys, ended, machine};
use super::images::{BASE64, ImageFormat, dimensions};
use super::osc::percent_decoded;

/// The most bytes of the data of a drag, of all its types, what is sent
/// ahead of it and what is asked for as it goes on: what the protocol has
/// a terminal take at least.
pub const MOST_DRAG_DATA: usize = if cfg!(test) { 64 } else { 64 << 20 };

/// The most types that a program offers, and the most pictures.
const MOST_TYPES: usize = 64;
const MOST_PICTURES: usize = 16;

/// The most bytes of a drag's pictures, together, and the most pixels of a
/// side of one.
const MOST_PICTURE_BYTES: usize = if cfg!(test) { 1024 } else { 32 << 20 };
const MOST_PICTURE_SIDE: u32 = 2048;

/// The most refusals that wait for the embedder, past which the next are
/// not told.
const MOST_REFUSALS: usize = 64;

/// The most bytes of a picture's text.
const MOST_TEXT: usize = 1024;

/// A program that has something to drag from the terminal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DragSource {
    /// The number that every message to it tells again, as a multiplexer
    /// needs; 0 for none.
    pub client: u32,
    /// The id of the machine that it runs on, as it told it: none of a
    /// program that told none.
    pub machine: Option<String>,
}

/// What a program offers to drag.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DragOffer {
    /// Whether it lets it be copied.
    pub copies: bool,
    /// Whether it lets it be moved.
    pub moves: bool,
    /// Its types, from the first, as [`DragMessage::Wanted`] numbers them,
    /// each with the data that the program sent ahead, if it did.
    pub types: Vec<(String, Option<Vec<u8>>)>,
    /// Its pictures, from the first.
    pub pictures: Vec<DragPicture>,
    /// The picture that shows, by its place; none past the last, for no
    /// picture.
    pub shown: usize,
}

/// A picture that a program gives of what is dragged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DragPicture {
    /// Pixels in sRGB, of red, green, blue and opacity, a byte each, which
    /// is not multiplied into the colors, a row after the other from the
    /// top.
    Pixels {
        /// Its width, in pixels.
        width: u32,
        /// Its height, in pixels.
        height: u32,
        /// Its pixels.
        rgba: Vec<u8>,
    },
    /// A PNG.
    Png(Vec<u8>),
    /// A text, to draw in the terminal's font.
    Text {
        /// The text, of no control character.
        text: String,
        /// Its size, as a share of the terminal's text's: the first over
        /// the second, neither of them 0.
        size: (u32, u32),
    },
}

/// What a program asks of its drag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DragRequest {
    /// To start it, of what it offers, which [`Terminal::start_drag`] or
    /// [`Terminal::refuse_drag`] answers.
    Start(DragOffer),
    /// To show another of its pictures, by its place; none past the last,
    /// for no picture.
    Show(usize),
    /// Some of the data of a type that [`DragMessage::Wanted`] asked for.
    Data {
        /// The type's place.
        index: usize,
        /// The bytes, after those that came before.
        bytes: Vec<u8>,
    },
    /// All the data of a type came.
    End {
        /// The type's place.
        index: usize,
    },
    /// The program has no data of a type.
    Failed {
        /// The type's place.
        index: usize,
    },
    /// To give the drag up, as the program asks, or as it goes.
    Cancel,
    /// What it said of a drag was refused, as [`DragMessage::Refused`] is to
    /// tell it.
    Refused {
        /// The error's POSIX name.
        error: &'static str,
        /// What it says of it.
        text: &'static str,
    },
}

/// What the embedder tells the program of the drag that it starts from its
/// terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragMessage<'a> {
    /// The user drags from a cell: the program may offer something.
    Pulled {
        /// The cell's column and row, from the screen's top left.
        cell: (u16, u16),
        /// The place in pixels, from the screen's top left.
        pixel: (u32, u32),
    },
    /// The drag started.
    Started,
    /// The drag did not start, or was given up.
    Refused {
        /// The error's POSIX name, as `EPERM`.
        error: &'a str,
        /// What it says of it, of printable ASCII.
        text: &'a str,
    },
    /// What is dragged was dropped where it is taken.
    Dropped,
    /// The drag ended: what was done with what was dropped, where the
    /// system tells it, or nothing, of a drag that nothing took.
    Ended {
        /// Whether something took it.
        taken: bool,
        /// What it did, `Refuse` for nothing; none where it is not known.
        action: Option<DropAction>,
    },
    /// The data of a type is wanted.
    Wanted {
        /// The type's place, from 0.
        index: usize,
    },
}

impl DragMessage<'_> {
    /// Writes the message to `out`, for the program that told its drags as
    /// `client`.
    pub fn encode(&self, client: u32, out: &mut Vec<u8>) {
        let mut head = String::from("\x1b]72;t=");
        match *self {
            Self::Pulled { cell, pixel } => {
                let _ = write!(
                    head,
                    "o:x={}:y={}:X={}:Y={}",
                    cell.0, cell.1, pixel.0, pixel.1
                );
            }
            Self::Started => head.push('E'),
            // The place tells programs that read none of its default as an
            // error's that the drag ended.
            Self::Refused { .. } => head.push_str("E:y=0"),
            Self::Dropped => head.push_str("e:x=3"),
            Self::Ended { taken, action } => {
                let _ = write!(head, "e:x=4:y={}", u8::from(!taken));
                if let Some(action) = action.filter(|_| taken) {
                    let _ = write!(head, ":o={}", action.number());
                }
            }
            Self::Wanted { index } => {
                let _ = write!(head, "e:x=5:y={index}");
            }
        }
        match *self {
            Self::Started => told(&head, client, "OK", out),
            Self::Refused { error, text } => told(&head, client, &format!("{error}:{text}"), out),
            _ => ended(&head, client, out),
        }
    }
}

/// Writes a message of `head` and of `payload`.
fn told(head: &str, client: u32, payload: &str, out: &mut Vec<u8>) {
    out.extend_from_slice(head.as_bytes());
    if client != 0 {
        out.extend_from_slice(format!(":i={client}").as_bytes());
    }
    out.push(b';');
    out.extend_from_slice(payload.as_bytes());
    out.extend_from_slice(b"\x1b\\");
}

/// What the terminal keeps of the drags that its program starts.
#[derive(Debug, Default)]
pub(super) struct Drags {
    /// The program, once it told that it has something to drag.
    source: Option<DragSource>,
    stage: Stage,
    requests: Vec<DragRequest>,
}

/// How far a drag is.
#[derive(Debug, Default)]
enum Stage {
    /// The user drags nothing from the terminal, whose program may offer
    /// nothing.
    #[default]
    Still,
    /// The user drags from the terminal.
    Pulled,
    /// The program offers something, piece by piece.
    Offered(Box<Offered>),
    /// The offer was refused, or the user let go: what is left of it is
    /// skipped, and its start refused where the program did not learn of
    /// it.
    Refused { told: bool },
    /// The embedder has the offer, of so many types.
    Asked,
    /// The drag goes on, of so much data of its types so far.
    Going {
        types: Vec<Option<Base64>>,
        data: usize,
    },
}

/// An offer that comes piece by piece.
#[derive(Debug)]
struct Offered {
    offer: DragOffer,
    /// Where each type's base64 stands, and each picture's.
    types: Vec<Base64>,
    pictures: Vec<Coming>,
    /// The bytes of the types' data and of the pictures'.
    data: usize,
    pictured: usize,
}

/// A picture that comes piece by piece.
#[derive(Debug)]
struct Coming {
    /// `y`, `X` and `Y`: its format, and its size.
    format: i64,
    size: (u32, u32),
    text: Base64,
    bytes: Vec<u8>,
}

/// Why what a program says of its drag is refused, as its POSIX name and
/// what it says of it.
type Refusal = (&'static str, &'static str);

const NOT_BASE64: Refusal = ("EINVAL", "the data is not base64");
const TOO_MUCH: Refusal = ("EFBIG", "too much data");

/// Base64 that comes in pieces, cut anywhere.
#[derive(Clone, Copy, Debug, Default)]
struct Base64 {
    bits: u32,
    count: u8,
}

impl Base64 {
    /// Writes to `out` the bytes that `text` stands for, after what came
    /// before, spaces and line breaks skipped; padding ends a run, which
    /// another may follow. False at another byte.
    fn read(&mut self, text: &[u8], out: &mut Vec<u8>) -> bool {
        out.reserve(text.len() / 4 * 3 + 3);
        for &byte in text {
            if byte == b'=' {
                *self = Self::default();
                continue;
            }
            if byte.is_ascii_whitespace() {
                continue;
            }
            let value = BASE64[usize::from(byte)];
            if value > 63 {
                return false;
            }
            self.bits = (self.bits << 6) | u32::from(value);
            self.count += 6;
            if self.count >= 8 {
                self.count -= 8;
                // The bits before them are out already, and cut.
                out.push((self.bits >> self.count) as u8);
            }
        }
        true
    }
}

impl Offered {
    /// An offer of the types of `list`, a space between them, of the
    /// actions `actions`.
    fn new(actions: i64, list: &[u8]) -> Result<Self, Refusal> {
        if !(1..=3).contains(&actions) {
            return Err(("EINVAL", "neither a copy nor a move"));
        }
        let mut types = Vec::new();
        for name in list.split(|&byte| byte == b' ') {
            if name.is_empty() {
                continue;
            }
            if !name.iter().all(u8::is_ascii_graphic) {
                return Err(("EINVAL", "a type is not printable"));
            }
            types.push((String::from_utf8_lossy(name).into_owned(), None));
        }
        if types.is_empty() {
            return Err(("EINVAL", "no type is offered"));
        }
        if types.len() > MOST_TYPES {
            return Err(("EFBIG", "too many types"));
        }
        Ok(Self {
            types: vec![Base64::default(); types.len()],
            offer: DragOffer {
                copies: actions & 1 != 0,
                moves: actions & 2 != 0,
                types,
                pictures: Vec::new(),
                shown: 0,
            },
            pictures: Vec::new(),
            data: 0,
            pictured: 0,
        })
    }

    /// Takes `payload`, some of the data of the type `index`.
    fn take_data(&mut self, index: usize, payload: &[u8]) -> Result<(), Refusal> {
        let (Some((_, data)), Some(base64)) =
            (self.offer.types.get_mut(index), self.types.get_mut(index))
        else {
            return Err(("EINVAL", "no such type"));
        };
        let data = data.get_or_insert_default();
        let before = data.len();
        if !base64.read(payload, data) {
            return Err(NOT_BASE64);
        }
        self.data += data.len() - before;
        if self.data > MOST_DRAG_DATA {
            return Err(TOO_MUCH);
        }
        Ok(())
    }

    /// Takes `payload`, some of the picture `index`, of `keys`.
    fn take_picture(&mut self, index: usize, keys: Keys, payload: &[u8]) -> Result<(), Refusal> {
        if index >= MOST_PICTURES {
            return Err(("EFBIG", "too many pictures"));
        }
        if index == self.pictures.len() {
            let side = |side: i64| u32::try_from(side).unwrap_or(0);
            self.pictures.push(Coming {
                format: keys.y,
                size: (side(keys.across), side(keys.folder)),
                text: Base64::default(),
                bytes: Vec::new(),
            });
        }
        let Some(coming) = self.pictures.get_mut(index) else {
            return Err(("EINVAL", "a picture is missing before it"));
        };
        let before = coming.bytes.len();
        if !coming.text.read(payload, &mut coming.bytes) {
            return Err(NOT_BASE64);
        }
        self.pictured += coming.bytes.len() - before;
        if self.pictured > MOST_PICTURE_BYTES {
            return Err(("EFBIG", "the pictures are too large"));
        }
        Ok(())
    }

    /// The offer, whole.
    fn whole(self) -> Result<DragOffer, Refusal> {
        let mut offer = self.offer;
        for picture in self.pictures {
            offer.pictures.push(picture.whole()?);
        }
        Ok(offer)
    }
}

impl Coming {
    /// The picture, whole.
    fn whole(self) -> Result<DragPicture, Refusal> {
        const SIZE: Refusal = ("EINVAL", "a picture is not of its size");
        const LARGE: Refusal = ("EFBIG", "a picture is too large");
        let (width, height) = self.size;
        let within = |(width, height): (u32, u32)| {
            if width == 0 || height == 0 {
                Err(SIZE)
            } else if width > MOST_PICTURE_SIDE || height > MOST_PICTURE_SIDE {
                Err(LARGE)
            } else {
                Ok(width as usize * height as usize)
            }
        };
        match self.format {
            24 => {
                let (pixels, []) = self.bytes.as_chunks::<3>() else {
                    return Err(SIZE);
                };
                if pixels.len() != within(self.size)? {
                    return Err(SIZE);
                }
                Ok(DragPicture::Pixels {
                    width,
                    height,
                    rgba: pixels
                        .iter()
                        .flat_map(|&[red, green, blue]| [red, green, blue, u8::MAX])
                        .collect(),
                })
            }
            32 => {
                if self.bytes.len() != within(self.size)? * 4 {
                    return Err(SIZE);
                }
                Ok(DragPicture::Pixels {
                    width,
                    height,
                    rgba: self.bytes,
                })
            }
            // Of the size that it tells itself.
            100 => match dimensions(&self.bytes) {
                Some((ImageFormat::Png, width, height)) => {
                    within((width, height))?;
                    Ok(DragPicture::Png(self.bytes))
                }
                _ => Err(("EINVAL", "a picture is no PNG")),
            },
            0 => {
                let most = self.bytes.len().min(MOST_TEXT);
                let text: String = String::from_utf8_lossy(&self.bytes[..most])
                    .chars()
                    .map(|character| {
                        if character.is_control() {
                            ' '
                        } else {
                            character
                        }
                    })
                    .collect();
                Ok(DragPicture::Text {
                    text: text.trim().to_owned(),
                    size: (width.max(1), height.max(1)),
                })
            }
            _ => Err(("EINVAL", "no such picture format")),
        }
    }
}

impl Terminal {
    /// OSC 72 of a kind that a drag's source tells, but its data: `keys`
    /// and `payload`, none of one past the most that a list takes.
    pub(super) fn drag_source_says(&mut self, keys: Keys, payload: Option<&[u8]>) {
        match keys.kind() {
            b'o' if keys.x == 1 => {
                self.drags.source = Some(DragSource {
                    client: keys.client,
                    machine: payload.and_then(machine),
                });
            }
            b'o' if keys.x == 2 => {
                self.forget_drags();
            }
            b'o' => self.offer_drag(keys, payload),
            b'P' if keys.x == -1 => self.ask_drag(),
            b'P' => {
                // Past the last, no picture shows.
                let shown = usize::try_from(keys.x).unwrap_or(usize::MAX);
                match &mut self.drags.stage {
                    Stage::Offered(offered) => offered.offer.shown = shown,
                    Stage::Asked | Stage::Going { .. } => {
                        let requests = &mut self.drags.requests;
                        requests.retain(|request| !matches!(request, DragRequest::Show(_)));
                        requests.push(DragRequest::Show(shown));
                    }
                    _ => {}
                }
            }
            b'E' => self.drag_failed(keys),
            _ => {}
        }
    }

    /// The program offers the types of `payload` to the user's drag.
    fn offer_drag(&mut self, keys: Keys, payload: Option<&[u8]>) {
        let Some(source) = &mut self.drags.source else {
            return;
        };
        if keys.client != 0 {
            source.client = keys.client;
        }
        let offered = match self.drags.stage {
            Stage::Asked | Stage::Going { .. } => {
                // The one that goes on is left alone.
                self.refuse(("EPERM", "a drag goes on"));
                return;
            }
            Stage::Still | Stage::Refused { .. } => Err(("EPERM", "nothing is being dragged")),
            Stage::Pulled | Stage::Offered(_) => payload
                .ok_or(("EFBIG", "the list of types is too long"))
                .and_then(|list| Offered::new(keys.action, list)),
        };
        match offered {
            Ok(offered) => self.drags.stage = Stage::Offered(Box::new(offered)),
            Err(refusal) => self.give_up_offer(refusal),
        }
    }

    /// The program's offer is whole, and asks for its drag to start.
    fn ask_drag(&mut self) {
        match std::mem::take(&mut self.drags.stage) {
            Stage::Offered(offered) => match offered.whole() {
                Ok(offer) => {
                    self.drags.stage = Stage::Asked;
                    self.drags.requests.push(DragRequest::Start(offer));
                }
                Err(refusal) => self.give_up_offer(refusal),
            },
            Stage::Refused { told: false } => {
                self.give_up_offer(("EPERM", "nothing is being dragged"));
            }
            stage @ (Stage::Still | Stage::Pulled) if self.drags.source.is_some() => {
                self.drags.stage = stage;
                self.refuse(("EINVAL", "nothing is offered"));
            }
            stage => self.drags.stage = stage,
        }
    }

    /// Some data of a drag's source, `payload`, of `keys`, the first of its
    /// message's, `more` of which follows: of what it offers, sent ahead,
    /// or of what the embedder asked for.
    pub(super) fn drag_data(&mut self, keys: Keys, payload: &[u8], more: bool) {
        if keys.kind() == b'p' {
            let Stage::Offered(offered) = &mut self.drags.stage else {
                // Skipped of an offer that was refused, and of none.
                return;
            };
            let taken = match usize::try_from(keys.x) {
                Ok(index) => offered.take_data(index, payload),
                // The pictures' places go down from -1.
                Err(_) => {
                    let index = usize::try_from(-1 - keys.x).unwrap_or(usize::MAX);
                    offered.take_picture(index, keys, payload)
                }
            };
            if let Err(refusal) = taken {
                self.give_up_offer(refusal);
            }
            return;
        }
        let Stage::Going { types, data } = &mut self.drags.stage else {
            // Before the drag starts, there is none to ask for data.
            if matches!(self.drags.stage, Stage::Offered(_) | Stage::Asked) {
                self.give_up_drag(("EINVAL", "the drag did not start"));
            }
            return;
        };
        let index = usize::try_from(keys.y).unwrap_or(usize::MAX);
        let Some(base64) = types.get_mut(index).and_then(Option::as_mut) else {
            // Of a type that was not asked for, or that came whole.
            return;
        };
        let mut bytes = Vec::new();
        if !base64.read(payload, &mut bytes) {
            self.give_up_drag(NOT_BASE64);
            return;
        }
        *data += bytes.len();
        if *data > MOST_DRAG_DATA {
            self.give_up_drag(TOO_MUCH);
            return;
        }
        if payload.is_empty() && !more {
            types[index] = None;
            self.drags.requests.push(DragRequest::End { index });
        } else if !bytes.is_empty() {
            self.drags.requests.push(DragRequest::Data { index, bytes });
        }
    }

    /// The program has no data of a type, or gives its drag up: of -1, and
    /// of an error of no type.
    fn drag_failed(&mut self, keys: Keys) {
        match &mut self.drags.stage {
            Stage::Going { types, .. } if keys.told_y && keys.y >= 0 => {
                let index = usize::try_from(keys.y).unwrap_or(usize::MAX);
                if let Some(wanted) = types.get_mut(index)
                    && wanted.take().is_some()
                {
                    self.drags.requests.push(DragRequest::Failed { index });
                }
            }
            Stage::Going { .. } | Stage::Asked => {
                self.drags.stage = Stage::Still;
                self.drags.requests.push(DragRequest::Cancel);
            }
            Stage::Offered(_) => self.drags.stage = Stage::Refused { told: true },
            Stage::Still | Stage::Pulled | Stage::Refused { .. } => {}
        }
    }

    /// Refuses the offer, for `refusal`, and skips what is left of it.
    fn give_up_offer(&mut self, refusal: Refusal) {
        self.drags.stage = Stage::Refused { told: true };
        self.refuse(refusal);
    }

    /// Gives the drag up, for `refusal`: the embedder learns of it where
    /// it has it.
    fn give_up_drag(&mut self, refusal: Refusal) {
        if !matches!(self.drags.stage, Stage::Offered(_)) {
            self.drags.requests.push(DragRequest::Cancel);
        }
        self.give_up_offer(refusal);
    }

    /// Has the embedder tell the program of `refusal`, unless as many as
    /// there may be wait already.
    fn refuse(&mut self, (error, text): Refusal) {
        let refused = |request: &&DragRequest| matches!(request, DragRequest::Refused { .. });
        if self.drags.requests.iter().filter(refused).count() < MOST_REFUSALS {
            self.drags
                .requests
                .push(DragRequest::Refused { error, text });
        }
    }

    unstable! {
    /// The program that has something to drag from the terminal, if it told
    /// so.
    pub fn drag_source(&self) -> Option<&DragSource> {
        self.drags.source.as_ref()
    }
    }

    unstable! {
    /// Lets the program offer something to drag, as the user drags from the
    /// terminal, which [`DragMessage::Pulled`] tells it: whether it may, as
    /// it has something to drag, and no drag goes on.
    pub fn pull_drag(&mut self) -> bool {
        if self.drags.source.is_none()
            || matches!(self.drags.stage, Stage::Asked | Stage::Going { .. })
        {
            return false;
        }
        self.drags.stage = Stage::Pulled;
        true
    }
    }

    unstable! {
    /// The user let go of what the program did not offer whole yet, which
    /// it may no longer.
    pub fn let_drag_go(&mut self) {
        match self.drags.stage {
            Stage::Pulled => self.drags.stage = Stage::Still,
            Stage::Offered(_) => self.drags.stage = Stage::Refused { told: false },
            _ => {}
        }
    }
    }

    unstable! {
    /// Starts the drag that the program asked for, whose types of the
    /// places `wanted` it is to send as [`DragMessage::Wanted`] asks, `sent`
    /// bytes of the others sent ahead: whether it asks for it still.
    pub fn start_drag(&mut self, wanted: &[usize], sent: usize) -> bool {
        if !matches!(self.drags.stage, Stage::Asked) {
            return false;
        }
        let mut types = vec![None; MOST_TYPES];
        for &index in wanted {
            if let Some(base64) = types.get_mut(index) {
                *base64 = Some(Base64::default());
            }
        }
        self.drags.stage = Stage::Going { types, data: sent };
        true
    }
    }

    unstable! {
    /// Ends the drag, or leaves the one that the program asked for: whether
    /// there was one, whose end, or whose refusal, the program is to be told.
    pub fn end_drag(&mut self) -> bool {
        let there = matches!(self.drags.stage, Stage::Asked | Stage::Going { .. });
        if there {
            self.drags.stage = Stage::Still;
        }
        there
    }
    }

    unstable! {
    /// Takes what the program asked of its drag since the last call.
    pub fn take_drag_requests(&mut self) -> Vec<DragRequest> {
        std::mem::take(&mut self.drags.requests)
    }
    }

    /// Forgets the program that has something to drag, as it goes, and
    /// gives its drag up.
    pub(super) fn forget_drags(&mut self) {
        let Drags {
            stage,
            mut requests,
            ..
        } = std::mem::take(&mut self.drags);
        requests.clear();
        if matches!(stage, Stage::Asked | Stage::Going { .. }) {
            requests.push(DragRequest::Cancel);
        }
        self.drags.requests = requests;
    }
}

/// An entry of a list of URLs, `text/uri-list`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Listed {
    /// A file, by the bytes of its path, absolute, and by the host that the
    /// URL names, empty for none.
    File {
        /// The host.
        host: String,
        /// The path.
        path: Vec<u8>,
    },
    /// Another URL, as it is written, of printable ASCII.
    Url(String),
}

/// The entries of `list`, a line each: its comments, its empty lines and
/// what is no URL skipped.
pub fn uri_list(list: &[u8]) -> Vec<Listed> {
    list.split(|&byte| byte == b'\r' || byte == b'\n')
        .filter_map(|line| listed(line.trim_ascii()))
        .collect()
}

fn listed(line: &[u8]) -> Option<Listed> {
    // A comment's `#` starts no scheme.
    let (scheme, rest) = line.split_at_checked(line.iter().position(|&byte| byte == b':')?)?;
    if scheme.eq_ignore_ascii_case(b"file") {
        // An absolute path of no authority, `file:/path`, is one too.
        let rest = &rest[1..];
        let (host, path) = match rest.strip_prefix(b"//") {
            Some(rest) => rest.split_at_checked(rest.iter().position(|&byte| byte == b'/')?)?,
            None => (&[][..], rest),
        };
        let path = percent_decoded(path);
        return (path.starts_with(b"/") && !path.contains(&0)).then(|| Listed::File {
            host: String::from_utf8_lossy(&percent_decoded(host)).into_owned(),
            path,
        });
    }
    let reads = scheme.first().is_some_and(u8::is_ascii_alphabetic)
        && scheme
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || b"+-.".contains(byte))
        && line.iter().all(u8::is_ascii_graphic);
    reads.then(|| Listed::Url(String::from_utf8_lossy(line).into_owned()))
}

#[cfg(test)]
mod tests;
