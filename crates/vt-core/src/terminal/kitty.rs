//! kitty's graphics protocol, over APC `G`
//! (<https://sw.kovidgoyal.net/kitty/graphics-protocol/>), a subset: the
//! images transmitted in the stream (`t=d`), of RGB, RGBA or PNG (`f=24`,
//! `32`, `100`), compressed by zlib or not (`o=z`), in chunks or whole
//! (`m=1`); transmitted, displayed, deleted and queried (`a=t`, `T`, `p`,
//! `d`, `q`); placed by their ids and numbers, of a size in cells, a
//! rectangle of their pixels, a z, the cursor moving past them or not
//! (`C=1`), or some cells from another placement, which they move and go
//! with (`P`, `Q`, `H`, `V`), or virtual, for the text to show them where
//! it holds their placeholders (`U=1`); animated of their frames,
//! transmitted, composed and controlled (`a=f`, `c`, `a`). The images take
//! the terminal's store of inline images and its memory. A program asks
//! which of a command's keys the terminal takes by a query of its action
//! (`a=q`, `e`).
//!
//! The terminal reads no file itself: an image that a program names by a
//! file, a temporary file or shared memory (`t=f`, `t`, `s`) is the
//! embedder's to read, where its options say that it does, as
//! [`Terminal::take_image_file`] gives it, and refused otherwise. As a
//! program of another machine may name a file of this one, every failure
//! past the command's own keys, whatever its reason, has one reply, which
//! tells nothing of the file.

use std::collections::BTreeMap;

use super::Terminal;
use super::images::frames::{Area, Composed, Controls, Pixels, Sent, png_pixels};
use super::images::{ImageFormat, MOST_PIXELS, Placing, Side, Source, base64, dimensions};
use crate::parser::StringEnd;

/// The bytes that an APC string keeps at most, those of a string past them
/// going, as the parser's limit of APC strings keeps them: a whole image
/// in one string, as `kitten icat` sends it, or a chunk of one.
const MOST_APC: usize = 16 * 1024 * 1024;

/// The capacity of the APC string's buffer that stays for the next string,
/// so that a whole image's string leaves no buffer of its size behind.
const KEPT_APC: usize = 64 * 1024;

/// A command's keys, as its control data gives them, of the protocol's
/// defaults.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Control {
    action: u8,
    quiet: u8,
    format: u32,
    medium: u8,
    width: u32,
    height: u32,
    id: u32,
    number: u32,
    placement: u32,
    compressed: bool,
    more: bool,
    columns: u32,
    rows: u32,
    source: (u32, u32, u32, u32),
    /// `X` and `Y`, of a frame's composition alone.
    composition: (u32, u32),
    /// `C=1`: the cursor stays, or the pixels replace those under them.
    cursor_stays: bool,
    z: i32,
    delete: u8,
    cell: (u32, u32),
    /// The bytes of a file to read, 0 of none, and from where.
    size: u32,
    offset: u32,
    /// The image and the number of the placement that it is relative to, 0
    /// of none, and the cells right and down of it.
    parent: (u32, u32),
    apart: (i32, i32),
    /// Whether the placement is virtual, for the text to show.
    placeholders: bool,
    /// The action whose keys a query asks about.
    feature: Option<u8>,
    /// Whether its keys are a chunk's alone, which go on with a transmission
    /// under way: `m`, `q`, and the action of a transmission, which the
    /// protocol asks of an animation's chunks and `kitten icat` writes in
    /// every one.
    chunk: bool,
}

impl Default for Control {
    fn default() -> Self {
        Self {
            action: b't',
            quiet: 0,
            format: 32,
            medium: b'd',
            width: 0,
            height: 0,
            id: 0,
            number: 0,
            placement: 0,
            compressed: false,
            more: false,
            columns: 0,
            rows: 0,
            source: (0, 0, 0, 0),
            composition: (0, 0),
            cursor_stays: false,
            z: 0,
            delete: b'a',
            cell: (0, 0),
            size: 0,
            offset: 0,
            parent: (0, 0),
            apart: (0, 0),
            placeholders: false,
            feature: None,
            chunk: true,
        }
    }
}

/// The control data `text`, `key=value` between commas; a key of a value
/// that is not its kind's leaves the default.
fn control(text: &[u8]) -> Control {
    let mut control = Control::default();
    for pair in text.split(|&byte| byte == b',') {
        let Some(at) = pair.iter().position(|&byte| byte == b'=') else {
            continue;
        };
        let (key, value) = (&pair[..at], &pair[at + 1..]);
        control.chunk &= match key {
            b"m" | b"q" => true,
            b"a" => matches!(value, b"t" | b"T" | b"q" | b"f"),
            _ => false,
        };
        let number = || std::str::from_utf8(value).ok()?.parse::<u32>().ok();
        let letter = || (value.len() == 1).then(|| value[0]);
        let unsigned = |field: &mut u32| {
            if let Some(number) = number() {
                *field = number;
            }
        };
        let signed = |field: &mut i32| {
            if let Some(number) = std::str::from_utf8(value).ok().and_then(|n| n.parse().ok()) {
                *field = number;
            }
        };
        match key {
            b"a" => control.action = letter().unwrap_or(0),
            b"q" => control.quiet = number().map_or(0, |quiet| quiet.min(2) as u8),
            b"f" => unsigned(&mut control.format),
            b"t" => control.medium = letter().unwrap_or(0),
            b"s" => unsigned(&mut control.width),
            b"v" => unsigned(&mut control.height),
            b"i" => unsigned(&mut control.id),
            b"I" => unsigned(&mut control.number),
            b"p" => unsigned(&mut control.placement),
            b"o" => control.compressed = value == b"z",
            b"m" => control.more = value == b"1",
            b"S" => unsigned(&mut control.size),
            b"O" => unsigned(&mut control.offset),
            b"c" => unsigned(&mut control.columns),
            b"r" => unsigned(&mut control.rows),
            b"x" => unsigned(&mut control.source.0),
            b"y" => unsigned(&mut control.source.1),
            b"w" => unsigned(&mut control.source.2),
            b"h" => unsigned(&mut control.source.3),
            b"X" => unsigned(&mut control.composition.0),
            b"Y" => unsigned(&mut control.composition.1),
            b"C" => control.cursor_stays = value == b"1",
            b"P" => unsigned(&mut control.parent.0),
            b"Q" => unsigned(&mut control.parent.1),
            b"H" => signed(&mut control.apart.0),
            b"V" => signed(&mut control.apart.1),
            b"U" => control.placeholders = value == b"1",
            b"e" => control.feature = Some(letter().unwrap_or(0)),
            b"z" => signed(&mut control.z),
            b"d" => control.delete = letter().unwrap_or(0),
            _ => {}
        }
    }
    // A deletion's cell, by `x` and `y` from 1, whatever the keys' order.
    if control.action == b'd' {
        control.cell = (control.source.0, control.source.1);
    }
    control
}

/// A transmission under way, of chunks: its first chunk's keys, and the
/// bytes of its chunks so far.
#[derive(Debug)]
struct Transmission {
    control: Control,
    data: Vec<u8>,
}

/// How a program names the image that it transmits outside the stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub enum ImageMedium {
    /// A file, by its path (`t=f`), which stays; of a PNG alone, so that no
    /// reply tells whether another file is there.
    File,
    /// A temporary file, by its path (`t=t`), which its reader removes once
    /// read, where it is one of the protocol's: in a folder of temporary
    /// files, of a path that holds `tty-graphics-protocol`.
    Temporary,
    /// POSIX shared memory, by its name (`t=s`), which its reader unlinks
    /// once read.
    SharedMemory,
}

/// An image that a program names by a file, which the embedder reads and
/// gives, as [`Terminal::take_image_file`] tells.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub struct ImageFile {
    /// What names it.
    pub medium: ImageMedium,
    /// The path, or the shared memory's name, as the program wrote it, of
    /// no nul.
    pub name: Vec<u8>,
    /// How its bytes are encoded: PNG, RGB or RGBA.
    pub format: ImageFormat,
    /// Whether its bytes are compressed by zlib.
    pub compressed: bool,
    /// Where its bytes start.
    pub offset: u64,
    /// How many bytes it has, as the program tells them: of none, those to
    /// the end.
    pub size: Option<u64>,
    /// The most bytes to read, whatever the two above: those of its
    /// pixels, where it is of plain ones, or one past those that the
    /// terminal keeps.
    pub most: usize,
}

/// A command whose image is the embedder's to read.
#[derive(Debug)]
struct Waiting {
    control: Control,
    /// What to read, until the embedder takes it.
    file: Option<ImageFile>,
}

/// The longest name of a file, as of a path.
const MOST_NAME: usize = 1024;

/// The protocol's state: the APC string being read, a transmission under
/// way, and a command that waits for its image's file.
#[derive(Debug, Default)]
pub(super) struct Graphics {
    apc: Vec<u8>,
    transmission: Option<Transmission>,
    waiting: Option<Waiting>,
    /// Whether the embedder reads the images' files.
    files: bool,
}

impl Graphics {
    /// The protocol's state, `files` telling whether the embedder reads
    /// the images' files.
    pub(super) fn new(files: bool) -> Self {
        Self {
            files,
            ..Self::default()
        }
    }

    /// Whether the embedder reads the images' files.
    pub(super) fn files(&self) -> bool {
        self.files
    }
}

/// Why a command failed, as the protocol's error tells it.
type Failure = &'static str;

/// The one failure of an image named by a file, whatever its reason, so
/// that the program learns nothing of a file that it may not read itself.
const UNREAD: Failure = "EBADF:the image's file cannot be read";

/// An image's format, its width and its height in pixels, and its bytes.
type Decoded = ((ImageFormat, u32, u32), Vec<u8>);

impl Terminal {
    /// An APC string starts.
    pub(super) fn start_apc(&mut self) {
        self.images.rest();
        self.graphics.apc.clear();
    }

    /// The next chunk of the APC string.
    pub(super) fn read_apc(&mut self, data: &[u8]) {
        let room = MOST_APC.saturating_sub(self.graphics.apc.len());
        self.graphics
            .apc
            .extend_from_slice(&data[..data.len().min(room)]);
    }

    /// The APC string ended: kitty's graphics command of a string from `G`,
    /// if it ended with ST, as a cancelled one does nothing.
    pub(super) fn end_apc(&mut self, end: StringEnd) {
        let apc = std::mem::take(&mut self.graphics.apc);
        if end == StringEnd::St
            && let Some(command) = apc.strip_prefix(b"G")
        {
            self.graphics_command(command);
        }
        if apc.capacity() <= KEPT_APC {
            self.graphics.apc = apc;
        }
    }

    /// A graphics command: its control data, `;`, and its payload in
    /// base64. A chunk after a first of `m=1`, of a chunk's keys alone,
    /// takes that first's keys; the last runs the command. A command of
    /// other keys ends the transmission under way, which it drops.
    fn graphics_command(&mut self, command: &[u8]) {
        let (keys, payload) = match command.iter().position(|&byte| byte == b';') {
            Some(at) => (&command[..at], &command[at + 1..]),
            None => (command, &[][..]),
        };
        let text = keys;
        let keys = control(text);
        if keys.action == b'q'
            && let Some(action) = keys.feature
        {
            self.reply_features(&keys, action, text);
            return;
        }
        if !keys.chunk {
            self.graphics.transmission = None;
        }
        let limit = self.images.limit();
        let Some(chunk) = base64(payload) else {
            let mut control = self
                .graphics
                .transmission
                .take()
                .map_or(keys, |kept| kept.control);
            control.more = false;
            self.reply_graphics(&control, Err("EINVAL:the payload is not base64"));
            return;
        };
        let (mut control, data) = match self.graphics.transmission.take() {
            Some(mut transmission) => {
                transmission.data.extend_from_slice(&chunk);
                if keys.more {
                    if transmission.data.len() > limit {
                        self.reply_graphics(
                            &transmission.control,
                            Err("EFBIG:the image is too large"),
                        );
                        return;
                    }
                    self.graphics.transmission = Some(transmission);
                    return;
                }
                (transmission.control, transmission.data)
            }
            None if keys.more => {
                self.graphics.transmission = Some(Transmission {
                    control: keys,
                    data: chunk,
                });
                return;
            }
            None => (keys, chunk),
        };
        // An embedder that parsed on without the file of the command before.
        self.give_image_file(None);
        if control.action == b'f' {
            self.number_frame(&mut control);
        }
        if control.medium != b'd' && matches!(control.action, b'q' | b't' | b'T' | b'f') {
            let named = match control.action {
                b'f' => self.checked_frame(&control).map(|_| ()),
                _ => Ok(()),
            };
            match named.and_then(|()| self.named_file(&control, data)) {
                Ok(file) => {
                    self.graphics.waiting = Some(Waiting {
                        control: Control {
                            medium: b'd',
                            ..control
                        },
                        file: Some(file),
                    });
                }
                Err(failure) => self.reply_graphics(&control, Err(failure)),
            }
            return;
        }
        let done = self.run_graphics(&control, data);
        self.reply_graphics(&control, done);
    }

    /// The file that `control`'s command names by `name`, its payload: what
    /// fails here fails of the command's own keys, before any file is
    /// looked at.
    fn named_file(&self, control: &Control, name: Vec<u8>) -> Result<ImageFile, Failure> {
        let limit = self.images.limit();
        if limit == 0 {
            return Err("ENOSPC:the terminal keeps no images");
        }
        // The rows of an archive name no file of now.
        if !self.graphics.files || self.reading_archive {
            return Err("EINVAL:only a transmission in the stream is supported");
        }
        let medium = match control.medium {
            b'f' => ImageMedium::File,
            b't' => ImageMedium::Temporary,
            b's' => ImageMedium::SharedMemory,
            _ => return Err("EINVAL:the medium is not supported"),
        };
        let format = match control.format {
            100 => ImageFormat::Png,
            24 | 32 if medium == ImageMedium::File => {
                return Err("EINVAL:a file that is not temporary is a PNG alone");
            }
            24 => ImageFormat::Rgb,
            32 => ImageFormat::Rgba,
            _ => return Err("EINVAL:the format is not supported"),
        };
        // A byte past those that the terminal keeps tells too many.
        let mut most = limit.saturating_add(1);
        if format != ImageFormat::Png {
            let pixels = u64::from(control.width) * u64::from(control.height);
            if pixels == 0 {
                return Err("EINVAL:the pixels do not match their width and height");
            }
            if pixels > MOST_PIXELS {
                return Err("EINVAL:the image has too many pixels");
            }
            let bytes = pixels * if format == ImageFormat::Rgb { 3 } else { 4 };
            if bytes > limit as u64 {
                return Err("EFBIG:the image is too large");
            }
            if !control.compressed {
                most = bytes as usize;
            }
        }
        if name.is_empty() || name.len() > MOST_NAME || name.contains(&0) {
            return Err("EINVAL:the payload names no file");
        }
        Ok(ImageFile {
            medium,
            name,
            format,
            compressed: control.compressed,
            offset: u64::from(control.offset),
            size: (control.size > 0).then_some(u64::from(control.size)),
            most,
        })
    }

    /// Whether the bytes after a command, or a sixel image, are to wait: for
    /// its image's file, or for the embedder to hand on what it holds as it
    /// parses, after commands on an image's frames, or sixels, of much work.
    pub(super) fn holds_after_graphics(&self) -> bool {
        self.graphics.waiting.is_some() || self.images.is_worn()
    }

    /// The file of an image that a program named, for the embedder to read,
    /// once each, where [`Options::image_files`] says that it reads them;
    /// [`Terminal::give_image_file`] then takes its bytes, or none, which
    /// shows the image, or refuses it, and replies to the program.
    ///
    /// The command waits meanwhile, and so should the output after it,
    /// which writes after the image: [`Parser::advance_until`] stops right
    /// after the command, as [`Stop::Held`]. It stops so with no file too,
    /// after commands on an animation's frames, or sixels, that took some
    /// milliseconds, so that an embedder that parses under a lock can hand
    /// it on before it parses the rest. The read of a file can go on with the terminal
    /// let go, on any thread. [`Terminal::feed`] and
    /// [`Parser::advance`] stop nowhere: an image given after them shows
    /// where the cursor is by then, and the next graphics command refuses
    /// one that still waits.
    ///
    /// The name comes from whatever writes to the terminal, a program of
    /// another machine too: a reader takes regular files alone, of programs
    /// of its own machine, and gives none for any failure, whose reply is
    /// the same whatever its reason.
    ///
    /// ```
    /// use lokyr_vt_core::parser::{Parser, Stop};
    /// use lokyr_vt_core::terminal::{ImageMedium, Options, Terminal};
    ///
    /// let mut options = Options::default();
    /// options.image_files = true;
    /// let (mut terminal, mut parser) = (Terminal::new(20, 4, options), Parser::new());
    /// // A pixel of RGB in shared memory of the name `/pixel`, then text.
    /// let bytes = b"\x1b_Ga=T,i=1,t=s,f=24,s=1,v=1;L3BpeGVs\x1b\\after";
    /// let Some(Stop::Held(taken)) = parser.advance_until(&mut terminal, bytes, None) else {
    ///     panic!("the image's file comes before the text");
    /// };
    /// let file = terminal.take_image_file().unwrap();
    /// assert_eq!(file.medium, ImageMedium::SharedMemory);
    /// assert_eq!((&file.name[..], file.most), (&b"/pixel"[..], 3));
    /// // The embedder reads it, and unlinks it.
    /// terminal.give_image_file(Some(vec![255, 0, 0]));
    /// assert_eq!(terminal.take_replies(), b"\x1b_Gi=1;OK\x1b\\");
    /// parser.advance(&mut terminal, &bytes[taken..]);
    /// assert_eq!(terminal.row_text(0), " after");
    /// ```
    ///
    /// [`Options::image_files`]: super::Options::image_files
    /// [`Parser::advance_until`]: crate::parser::Parser::advance_until
    /// [`Parser::advance`]: crate::parser::Parser::advance
    /// [`Stop::Held`]: crate::parser::Stop::Held
    pub fn take_image_file(&mut self) -> Option<ImageFile> {
        self.graphics.waiting.as_mut()?.file.take()
    }

    /// Gives the bytes of the file that [`Terminal::take_image_file`] gave,
    /// or none of one that was not read, for any reason: runs the command
    /// that waits for them, if one does.
    pub fn give_image_file(&mut self, data: Option<Vec<u8>>) {
        let Some(Waiting { control, .. }) = self.graphics.waiting.take() else {
            return;
        };
        let limit = self.images.limit();
        let done = data
            .filter(|data| data.len() <= limit)
            .ok_or(UNREAD)
            .and_then(|data| self.run_graphics(&control, data).map_err(|_| UNREAD));
        self.reply_graphics(&control, done);
    }

    /// Runs `control`'s command, of `data`, the payload of its chunks: what
    /// its reply tells.
    fn run_graphics(&mut self, control: &Control, data: Vec<u8>) -> Result<(), Failure> {
        match control.action {
            // A terminal of no memory for images tells that it shows none.
            b'q' if self.images.limit() == 0 => Err("ENOSPC:the terminal keeps no images"),
            b'q' => decoded(control, data, self.images.limit()).and_then(|(_, data)| {
                if data.len().max(super::images::LEAST_CHARGE) > self.images.limit() {
                    Err("EFBIG:the image is too large")
                } else {
                    Ok(())
                }
            }),
            b't' | b'T' => {
                let id = self.transmit(control, data)?;
                if control.action == b'T' {
                    self.display(control, id)?;
                }
                Ok(())
            }
            b'p' => {
                let id = self.addressed(control)?;
                self.display(control, id)
            }
            b'd' => {
                self.delete(control);
                Ok(())
            }
            b'f' => {
                let (id, sent) = self.checked_frame(control)?;
                let ((format, width, height), data) = decoded(control, data, self.images.limit())?;
                let (at, size) = (sent.area, (width, height));
                let area = Area {
                    width,
                    height,
                    ..at
                };
                let sent = Sent { area, ..sent };
                // Its size, of a PNG's header, before its pixels.
                self.check_frame(id, &sent)?;
                let pixels = match format {
                    ImageFormat::Png => {
                        self.images.work(u64::from(width) * u64::from(height));
                        png_pixels(&data, size)?
                    }
                    _ => Pixels {
                        data,
                        alpha: format == ImageFormat::Rgba,
                    },
                };
                self.send_frame(id, sent, &pixels)
            }
            b'c' => self.compose(control),
            b'a' => {
                let id = self.addressed(control)?;
                self.control_animation(
                    id,
                    Controls {
                        state: control.width,
                        loops: control.height,
                        current: control.columns,
                        frame: control.rows,
                        gap: control.z,
                    },
                );
                Ok(())
            }
            _ => Err("EINVAL:the action is not supported"),
        }
    }

    /// Keeps the image that `control` transmits, of `data`: its id, the
    /// program's, or, of a number or of neither, one of the terminal's.
    fn transmit(&mut self, control: &Control, data: Vec<u8>) -> Result<u32, Failure> {
        if self.images.limit() == 0 {
            return Err("ENOSPC:the terminal keeps no images");
        }
        let (found, data) = decoded(control, data, self.images.limit())?;
        let asked = (control.id > 0).then_some(control.id);
        let id = self
            .keep_image(asked, found, data, true)
            .ok_or("ENOSPC:the image does not fit the terminal's memory")?;
        if control.number > 0 {
            self.number_image(id, control.number);
        }
        Ok(id)
    }

    /// Makes the number of `control`'s frame that of the one that it adds
    /// or edits, which its reply tells, where its image is there.
    fn number_frame(&self, control: &mut Control) {
        if let Ok(id) = self.addressed(control) {
            control.rows = self.frame_number(id, control.rows);
        }
    }

    /// The image and the frame that `control` transmits, of the size that its
    /// keys tell, checked of what does not take its pixels.
    fn checked_frame(&self, control: &Control) -> Result<(u32, Sent), Failure> {
        let id = self.addressed(control)?;
        let (x, y, ..) = control.source;
        // A PNG's own header tells its size.
        let (width, height) = match control.format {
            100 => (0, 0),
            _ => (control.width, control.height),
        };
        let sent = Sent {
            number: control.rows,
            over: control.columns,
            color: control.composition.1.to_be_bytes(),
            area: Area {
                x,
                y,
                width,
                height,
            },
            blends: control.composition.0 != 1,
            gap: control.z,
        };
        self.check_frame(id, &sent)?;
        Ok((id, sent))
    }

    /// Composes a rectangle of a frame onto another, as `control` tells: of
    /// the whole image's width and height by default.
    fn compose(&mut self, control: &Control) -> Result<(), Failure> {
        let id = self.addressed(control)?;
        let (x, y, width, height) = control.source;
        let (whole_width, whole_height) = self.image_size(id).unwrap_or_default();
        let area = |x: u32, y: u32| Area {
            x,
            y,
            width: if width > 0 { width } else { whole_width },
            height: if height > 0 { height } else { whole_height },
        };
        let (from_x, from_y) = control.composition;
        let composed = Composed {
            from: (control.rows, area(from_x, from_y)),
            onto: (control.columns, area(x, y)),
            blends: !control.cursor_stays,
        };
        self.compose_frames(id, composed)
    }

    /// The kept image that `control` names by its id or its number.
    fn addressed(&self, control: &Control) -> Result<u32, Failure> {
        let id = if control.id > 0 {
            Some(control.id).filter(|&id| self.keeps_image(id))
        } else if control.number > 0 {
            self.numbered_image(control.number)
        } else {
            return Err("EINVAL:no image is named");
        };
        id.ok_or("ENOENT:no such image")
    }

    /// Places the image `id` as `control` asks, at the cursor, relative to
    /// another placement, or for the text to show.
    fn display(&mut self, control: &Control, id: u32) -> Result<(), Failure> {
        let cells = |count: u32| {
            if count > 0 {
                Side::Cells(count)
            } else {
                Side::Auto
            }
        };
        let (x, y, width, height) = control.source;
        let placing = Placing {
            width: cells(control.columns),
            height: cells(control.rows),
            preserve: control.columns == 0 || control.rows == 0,
            move_cursor: !control.cursor_stays,
            z: control.z,
            source: ((x, y, width, height) != (0, 0, 0, 0)).then_some(Source {
                x,
                y,
                width,
                height,
            }),
            number: (control.placement > 0).then_some(control.placement),
        };
        if control.placeholders {
            if control.parent.0 > 0 {
                return Err("EINVAL:a virtual placement is relative to none");
            }
            return self.place_virtual(id, placing);
        }
        if control.parent.0 > 0 {
            let number = (control.parent.1 > 0).then_some(control.parent.1);
            return self.place_relative(id, placing, (control.parent.0, number), control.apart);
        }
        if self.place_image(id, placing) {
            Ok(())
        } else {
            Err("EINVAL:the image does not place there")
        }
    }

    /// Deletes what `control`'s `d` names, of the active screen: its
    /// placements, and, of an upper case letter, the images that they
    /// leave of none, or the images named; or a frame of the image that it
    /// names, or, of an upper case letter, the image whose only frame it
    /// is. The virtual placements go with
    /// their images' names alone, as they have no place, nor a z that
    /// shows.
    fn delete(&mut self, control: &Control) {
        let free = control.delete.is_ascii_uppercase();
        let top = self.screen_top();
        let rows = i64::from(self.rows);
        let cursor = self.cursor_cell();
        let cell_row = |y: u32| top + i64::from(y.saturating_sub(1));
        let cell_column = |x: u32| u16::try_from(x.saturating_sub(1)).unwrap_or(u16::MAX);
        let (x, y) = control.cell;
        match control.delete.to_ascii_lowercase() {
            b'a' => self.drop_placements(
                |seen| {
                    seen.cell.is_some_and(|(_, row)| {
                        row < top + rows && row + i64::from(seen.rows) > top
                    })
                },
                free,
            ),
            b'i' => {
                self.delete_image(control.id, control.placement, free);
            }
            b'n' => {
                if let Some(id) = self.numbered_image(control.number) {
                    self.delete_image(id, control.placement, free);
                }
            }
            b'r' => {
                let ids = x..=y;
                self.drop_placements(|seen| ids.contains(&seen.image), free);
                if free {
                    self.drop_images(ids);
                }
            }
            b'c' => self.drop_placements(|seen| seen.covers(Some(cursor.0), Some(cursor.1)), free),
            b'p' => self.drop_placements(
                |seen| seen.covers(Some(cell_column(x)), Some(cell_row(y))),
                free,
            ),
            b'q' => {
                let (cell, z) = ((Some(cell_column(x)), Some(cell_row(y))), control.z);
                self.drop_placements(|seen| seen.z == z && seen.covers(cell.0, cell.1), free);
            }
            b'x' => self.drop_placements(|seen| seen.covers(Some(cell_column(x)), None), free),
            b'y' => self.drop_placements(|seen| seen.covers(None, Some(cell_row(y))), free),
            b'f' => {
                if let Ok(id) = self.addressed(control) {
                    self.delete_frame(id, control.rows, free);
                }
            }
            b'z' => {
                let z = control.z;
                self.drop_placements(|seen| seen.z == z && seen.cell.is_some(), free);
            }
            _ => {}
        }
    }

    /// Deletes the placements of the image `id`, or, of a `placement` other
    /// than 0, the one of that number, and, `free`, the image that they
    /// leave of none.
    fn delete_image(&mut self, id: u32, placement: u32, free: bool) {
        self.drop_placements(
            |seen| seen.image == id && (placement == 0 || seen.number == Some(placement)),
            free,
        );
        if free && placement == 0 {
            self.drop_image(id);
        }
    }

    /// Replies to `control`'s query of what the terminal takes of `action`,
    /// as the protocol asks: the action, and each key of `keys`, the
    /// query's, that the action takes with its value, but those of their
    /// defaults; neither of an action that the terminal does not run.
    fn reply_features(&mut self, control: &Control, action: u8, keys: &[u8]) {
        if control.id == 0 || control.quiet >= 1 {
            return;
        }
        let mut reply = format!("\x1b_Gi={}", control.id);
        if self.images.limit() > 0
            && matches!(
                action,
                b't' | b'T' | b'q' | b'p' | b'd' | b'f' | b'c' | b'a'
            )
        {
            reply.push_str(&format!(",e={}", char::from(action)));
            let mut told = BTreeMap::new();
            for pair in keys.split(|&byte| byte == b',') {
                if let [key, b'=', value @ ..] = pair {
                    told.insert(*key, taken(action, *key, value, self.graphics.files));
                }
            }
            for (key, value) in told {
                if let Some(value) = value {
                    reply.push_str(&format!(",{}={value}", char::from(key)));
                }
            }
        }
        reply.push_str(";OK\x1b\\");
        self.reply(reply.as_bytes());
    }

    /// Replies to `control`'s command, of how it ended, as the protocol
    /// asks: to a command that names its image, by its id or its number,
    /// but where its `q` keeps quiet; `OK` or the error. A deletion that
    /// was done, and an animation's control, have none, which their
    /// programs do not read.
    fn reply_graphics(&mut self, control: &Control, done: Result<(), Failure>) {
        if control.id == 0 && control.number == 0 {
            return;
        }
        if done.is_ok() && matches!(control.action, b'd' | b'a') {
            return;
        }
        let quiet = match done {
            Ok(()) => control.quiet >= 1,
            Err(_) => control.quiet >= 2,
        };
        if quiet {
            return;
        }
        let mut reply = String::from("\x1b_G");
        if control.id > 0 {
            reply.push_str(&format!("i={}", control.id));
        } else if let Some(id) = self.numbered_image(control.number) {
            reply.push_str(&format!("i={id}"));
        }
        if control.number > 0 {
            if !reply.ends_with('G') {
                reply.push(',');
            }
            reply.push_str(&format!("I={}", control.number));
        }
        if control.placement > 0 {
            reply.push_str(&format!(",p={}", control.placement));
        }
        if control.action == b'f' && control.rows > 0 {
            reply.push_str(&format!(",r={}", control.rows));
        }
        reply.push(';');
        reply.push_str(done.err().unwrap_or("OK"));
        reply.push_str("\x1b\\");
        self.reply(reply.as_bytes());
    }
}

/// The `value` of `key`, as a reply writes it, if the terminal takes it in a
/// command of `action`, and it is not the key's default: of files where
/// `files` tells that the embedder reads them.
fn taken(action: u8, key: u8, value: &[u8], files: bool) -> Option<String> {
    let text = std::str::from_utf8(value).ok()?;
    let sends = matches!(action, b't' | b'T' | b'q' | b'f');
    let shows = matches!(action, b'T' | b'p');
    let deletes = action == b'd';
    // A frame, or a frame's composition.
    let paints = matches!(action, b'f' | b'c');
    let controls = action == b'a';
    let letter =
        |taken: &[u8]| matches!(value, [letter] if taken.contains(letter)).then(|| text.to_owned());
    let one = || (value == b"1").then(|| text.to_owned());
    let number = || text.parse::<u32>().ok().filter(|&number| number > 0);
    let signed = || text.parse::<i32>().ok().filter(|&number| number != 0);
    match key {
        b'f' if sends => number()
            .filter(|format| matches!(format, 24 | 100))
            .map(|format| format.to_string()),
        b't' if sends && files => letter(b"fts"),
        b'o' if sends => letter(b"z"),
        b's' | b'v' | b'S' | b'O' if sends => number().map(|number| number.to_string()),
        b's' if controls => letter(b"123"),
        b'v' if controls => number().map(|number| number.to_string()),
        b'x' | b'y' if shows || deletes || paints => number().map(|number| number.to_string()),
        b'w' | b'h' if shows || action == b'c' => number().map(|number| number.to_string()),
        b'c' | b'r' if shows || paints || controls => number().map(|number| number.to_string()),
        b'P' | b'Q' if shows => number().map(|number| number.to_string()),
        b'X' if action == b'f' => one(),
        b'X' | b'Y' if paints => number().map(|number| number.to_string()),
        b'p' if shows || deletes => number().map(|number| number.to_string()),
        b'C' if shows || action == b'c' => one(),
        b'U' if shows => one(),
        b'H' | b'V' if shows => signed().map(|number| number.to_string()),
        b'z' if shows || deletes || controls || action == b'f' => {
            signed().map(|number| number.to_string())
        }
        b'd' if deletes => letter(b"AiInNcCfFpPqQrRxXyYzZ"),
        _ => None,
    }
}

/// The format, the size in pixels and the bytes of the image that
/// `control` transmits as `data`: inflated by zlib, where it is compressed,
/// of `limit` bytes at most, or of the bytes that its pixels take; PNG of
/// its header's size, or pixels of RGB or RGBA of `control`'s, as many bytes
/// as they take; of [`MOST_PIXELS`] at most.
fn decoded(control: &Control, data: Vec<u8>, limit: usize) -> Result<Decoded, Failure> {
    let (width, height) = (control.width, control.height);
    let pixels = u64::from(width) * u64::from(height);
    let depth: u64 = if control.format == 24 { 3 } else { 4 };
    let raw = matches!(control.format, 24 | 32);
    if raw && pixels > MOST_PIXELS {
        return Err("EINVAL:the image has too many pixels");
    }
    let data = if control.compressed {
        // Of a byte more than its pixels take, which tells too many.
        let most = if raw {
            usize::try_from(pixels * depth + 1).map_or(limit, |most| most.min(limit))
        } else {
            limit
        };
        miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(&data, most)
            .map_err(|_| "EINVAL:the zlib data does not inflate within the image's size")?
    } else {
        data
    };
    match control.format {
        100 => match dimensions(&data) {
            Some((ImageFormat::Png, width, height))
                if u64::from(width) * u64::from(height) <= MOST_PIXELS =>
            {
                Ok(((ImageFormat::Png, width, height), data))
            }
            Some((ImageFormat::Png, ..)) => Err("EINVAL:the image has too many pixels"),
            _ => Err("EINVAL:the data is not a PNG"),
        },
        24 | 32 => {
            let wanted = pixels * depth;
            if width == 0 || height == 0 || wanted != data.len() as u64 {
                return Err("EINVAL:the pixels do not match their width and height");
            }
            let format = if depth == 3 {
                ImageFormat::Rgb
            } else {
                ImageFormat::Rgba
            };
            Ok(((format, width, height), data))
        }
        _ => Err("EINVAL:the format is not supported"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{Parser, Stop};
    use crate::terminal::{Options, Snapshot};

    /// A terminal of 20 by 6 cells of 10 by 20 pixels, and its parser.
    fn made() -> (Terminal, Parser) {
        let mut terminal = Terminal::new(20, 6, Options::default());
        terminal.set_cell_size(10, 20);
        (terminal, Parser::new())
    }

    /// The graphics command of `keys` and `data`, in base64.
    fn command(keys: &str, data: &[u8]) -> Vec<u8> {
        let mut sequence = format!("\x1b_G{keys};").into_bytes();
        sequence.extend(crate::terminal::clipboard::tests_encode(data).bytes());
        sequence.extend(b"\x1b\\");
        sequence
    }

    /// The replies that `terminal` queued, as text.
    fn replies(terminal: &mut Terminal) -> String {
        String::from_utf8(terminal.take_replies()).unwrap()
    }

    /// The placements that the view shows: each image's id, its column, its
    /// row, its columns and its rows.
    fn shown(terminal: &mut Terminal) -> Vec<(u32, u16, i32, u16, u16)> {
        let mut snapshot = Snapshot::default();
        terminal.snapshot(&mut snapshot);
        snapshot
            .images()
            .iter()
            .map(|placed| {
                (
                    placed.image.id,
                    placed.column,
                    placed.row,
                    placed.columns,
                    placed.rows,
                )
            })
            .collect()
    }

    /// The header of a PNG of `width` by `height` pixels.
    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut data = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        data.extend(width.to_be_bytes());
        data.extend(height.to_be_bytes());
        data.extend([8, 6, 0, 0, 0]);
        data
    }

    #[test]
    fn an_image_transmitted_then_displayed_shows_and_replies_ok() {
        let (mut terminal, mut parser) = made();
        // Pixels of RGBA, 30 by 20: kept, of a reply.
        parser.advance(
            &mut terminal,
            &command("a=t,f=32,s=30,v=20,i=7", &[0; 30 * 20 * 4]),
        );
        assert_eq!(replies(&mut terminal), "\x1b_Gi=7;OK\x1b\\");
        assert!(shown(&mut terminal).is_empty());
        // Displayed, of 3 columns and 1 row; the cursor past it.
        parser.advance(&mut terminal, b"\x1b_Ga=p,i=7\x1b\\");
        assert_eq!(shown(&mut terminal), [(7, 0, 0, 3, 1)]);
        assert_eq!(terminal.cursor().x, 3);
        assert_eq!(replies(&mut terminal), "\x1b_Gi=7;OK\x1b\\");
        // Of a size in cells, the cursor staying, a placement of a number
        // that a second of it replaces.
        parser.advance(&mut terminal, b"\x1b_Ga=p,i=7,p=2,c=5,r=2,C=1,q=1\x1b\\");
        parser.advance(&mut terminal, b"\x1b_Ga=p,i=7,p=2,c=4,r=2,C=1,q=1\x1b\\");
        assert_eq!(shown(&mut terminal), [(7, 0, 0, 3, 1), (7, 3, 0, 4, 2)]);
        assert_eq!(replies(&mut terminal), "");
        // An image that is not there.
        parser.advance(&mut terminal, b"\x1b_Ga=p,i=9\x1b\\");
        assert_eq!(
            replies(&mut terminal),
            "\x1b_Gi=9;ENOENT:no such image\x1b\\"
        );
    }

    #[test]
    fn a_command_during_a_transmission_ends_it_and_runs() {
        let (mut terminal, mut parser) = made();
        parser.advance(&mut terminal, &command("a=T,f=24,s=1,v=1,i=5,q=2", &[0; 3]));
        assert_eq!(shown(&mut terminal).len(), 1);
        // A transmission cut off after its first chunk.
        parser.advance(&mut terminal, &command("a=t,f=24,s=2,v=1,i=6,m=1", &[0; 3]));
        // A query names its own image and is answered.
        parser.advance(&mut terminal, &command("a=q,f=24,s=1,v=1,i=31", &[0; 3]));
        assert_eq!(replies(&mut terminal), "\x1b_Gi=31;OK\x1b\\");
        // The next transmission's chunks go on from its own first.
        parser.advance(&mut terminal, &command("a=t,f=24,s=2,v=1,i=7,m=1", &[0; 3]));
        parser.advance(&mut terminal, &command("m=1", &[]));
        parser.advance(&mut terminal, &command("m=0", &[0; 3]));
        assert_eq!(replies(&mut terminal), "\x1b_Gi=7;OK\x1b\\");
        // A deletion during a transmission deletes.
        parser.advance(&mut terminal, &command("a=t,f=24,s=2,v=1,i=8,m=1", &[0; 3]));
        parser.advance(&mut terminal, b"\x1b_Ga=d,d=A\x1b\\");
        assert!(shown(&mut terminal).is_empty());
    }

    #[test]
    fn an_inflation_stops_at_its_image_s_size_and_a_query_at_its_pixels() {
        let (mut terminal, mut parser) = made();
        // 1000 bytes inflated for a pixel of 3.
        let packed = miniz_oxide::deflate::compress_to_vec_zlib(&[0; 1000], 6);
        parser.advance(&mut terminal, &command("a=t,f=24,s=1,v=1,o=z,i=2", &packed));
        assert_eq!(
            replies(&mut terminal),
            "\x1b_Gi=2;EINVAL:the zlib data does not inflate within the image's size\x1b\\"
        );
        // A query of more pixels than a transmission takes fails as it would.
        parser.advance(
            &mut terminal,
            &command("a=q,f=24,s=5000,v=5000,o=z,i=3", &packed),
        );
        assert_eq!(
            replies(&mut terminal),
            "\x1b_Gi=3;EINVAL:the image has too many pixels\x1b\\"
        );
    }

    #[test]
    fn a_whole_image_in_one_string_past_64_kib_shows() {
        let (mut terminal, mut parser) = made();
        // As `kitten icat` sends a PNG of 200 by 100 pixels: one string of
        // some 130 KiB, its keys of a pixel offset that the subset leaves.
        let mut data = png(200, 100);
        data.extend(vec![0; 100_000]);
        parser.advance(
            &mut terminal,
            &command("a=T,q=2,f=100,s=200,v=100,X=9", &data),
        );
        let placed: Vec<_> = shown(&mut terminal)
            .into_iter()
            .map(|(_, column, row, columns, rows)| (column, row, columns, rows))
            .collect();
        assert_eq!(placed, [(0, 0, 20, 5)]);
        assert_eq!(replies(&mut terminal), "");
        // The buffer of its string goes, a small one staying.
        assert!(terminal.graphics.apc.capacity() <= KEPT_APC);
    }

    #[test]
    fn an_image_comes_in_chunks_compressed_or_not() {
        let (mut terminal, mut parser) = made();
        let data = png(40, 20);
        let (first, second) = data.split_at(12);
        parser.advance(&mut terminal, &command("a=T,f=100,i=3,m=1", first));
        assert!(shown(&mut terminal).is_empty());
        parser.advance(&mut terminal, &command("m=0", second));
        assert_eq!(shown(&mut terminal), [(3, 0, 0, 4, 1)]);
        assert_eq!(replies(&mut terminal), "\x1b_Gi=3;OK\x1b\\");
        // RGB compressed by zlib.
        let pixels = vec![200; 10 * 10 * 3];
        let compressed = miniz_oxide::deflate::compress_to_vec_zlib(&pixels, 6);
        parser.advance(
            &mut terminal,
            &command("a=t,f=24,s=10,v=10,o=z,i=4", &compressed),
        );
        assert_eq!(replies(&mut terminal), "\x1b_Gi=4;OK\x1b\\");
        assert_eq!(terminal.kept_images().0, [3, 4]);
    }

    #[test]
    fn a_chunk_goes_on_of_its_transmission_s_action_too() {
        let (mut terminal, mut parser) = made();
        // As `kitten icat` sends a file past a chunk's length: the action
        // and the quiet in every chunk, and no `m` in the last.
        let data = png(40, 20);
        let (first, rest) = data.split_at(12);
        let (second, last) = rest.split_at(12);
        parser.advance(&mut terminal, &command("a=T,q=1,f=100,m=1,i=3", first));
        parser.advance(&mut terminal, &command("a=T,q=1,m=1", second));
        assert!(shown(&mut terminal).is_empty());
        parser.advance(&mut terminal, &command("a=T,q=1", last));
        assert_eq!(shown(&mut terminal), [(3, 0, 0, 4, 1)]);
        assert_eq!(replies(&mut terminal), "");
        // A deletion of its action alone is a command of its own.
        parser.advance(&mut terminal, &command("a=T,f=100,m=1,i=4", first));
        parser.advance(&mut terminal, b"\x1b_Ga=d\x1b\\");
        assert!(shown(&mut terminal).is_empty());
    }

    #[test]
    fn what_the_subset_leaves_out_is_refused_with_the_protocol_s_error() {
        let (mut terminal, mut parser) = made();
        // A file of the user's, which the terminal would read.
        parser.advance(&mut terminal, &command("a=t,t=f,i=1", b"/etc/passwd"));
        assert_eq!(
            replies(&mut terminal),
            "\x1b_Gi=1;EINVAL:only a transmission in the stream is supported\x1b\\"
        );
        // Pixels that their size does not take, another format, a frame of
        // no image, and an action of none.
        parser.advance(&mut terminal, &command("a=t,f=32,s=10,v=10,i=2", &[0; 10]));
        assert!(replies(&mut terminal).contains("EINVAL:the pixels do not match"));
        parser.advance(&mut terminal, &command("a=t,f=7,i=2", b"x"));
        assert!(replies(&mut terminal).contains("EINVAL:the format is not supported"));
        parser.advance(&mut terminal, b"\x1b_Ga=f,i=2\x1b\\");
        assert!(replies(&mut terminal).contains("ENOENT:"));
        parser.advance(&mut terminal, b"\x1b_Ga=e,i=2\x1b\\");
        assert!(replies(&mut terminal).contains("EINVAL:the action is not supported"));
        // Quiet of errors too, and no reply of no id.
        parser.advance(&mut terminal, &command("a=t,t=s,i=3,q=2", b"x"));
        parser.advance(&mut terminal, &command("a=t,t=s", b"x"));
        assert_eq!(replies(&mut terminal), "");
        assert!(terminal.kept_images().0.is_empty());
    }

    /// A terminal whose embedder reads the images' files, of a memory of
    /// `memory` bytes, and its parser.
    fn reading(memory: usize) -> (Terminal, Parser) {
        let options = Options {
            image_files: true,
            image_memory: memory,
            ..Options::default()
        };
        let mut terminal = Terminal::new(20, 6, options);
        terminal.set_cell_size(10, 20);
        (terminal, Parser::new())
    }

    /// The bytes that `parser` takes of `bytes` before `terminal` waits
    /// for a file, if it does.
    fn held(parser: &mut Parser, terminal: &mut Terminal, bytes: &[u8]) -> Option<usize> {
        match parser.advance_until(terminal, bytes, None) {
            Some(Stop::Held(taken)) => Some(taken),
            stopped => {
                assert_eq!(stopped, None);
                None
            }
        }
    }

    #[test]
    fn an_image_s_file_is_the_embedder_s_and_the_output_after_it_waits() {
        let mut bytes = command("a=T,t=t,f=24,s=10,v=20,i=4,S=600,O=8", b"/tmp/some name");
        bytes.extend_from_slice(b"after");
        // Of a read cut anywhere, in the string's terminator too.
        for cut in 0..=bytes.len() {
            let (mut terminal, mut parser) = reading(1 << 20);
            let (mut taken, mut files) = (0, 0);
            for part in [cut, bytes.len()] {
                while taken < part {
                    let Some(more) = held(&mut parser, &mut terminal, &bytes[taken..part]) else {
                        break;
                    };
                    taken += more;
                    files += 1;
                    assert_eq!(terminal.row_text(0), "");
                    let file = terminal.take_image_file().unwrap();
                    assert_eq!(terminal.take_image_file(), None, "once");
                    assert_eq!(
                        file,
                        ImageFile {
                            medium: ImageMedium::Temporary,
                            name: b"/tmp/some name".to_vec(),
                            format: ImageFormat::Rgb,
                            compressed: false,
                            offset: 8,
                            size: Some(600),
                            most: 600,
                        }
                    );
                    terminal.give_image_file(Some(vec![9; 600]));
                }
                taken = part;
            }
            assert_eq!(files, 1, "cut at {cut}");
            assert_eq!(replies(&mut terminal), "\x1b_Gi=4;OK\x1b\\");
            assert_eq!(shown(&mut terminal), [(4, 0, 0, 1, 1)]);
            assert_eq!(terminal.row_text(0), " after");
        }
    }

    #[test]
    fn every_failure_of_an_image_s_file_has_the_same_reply() {
        let failed = |keys: &str, data: Option<Vec<u8>>| {
            let (mut terminal, mut parser) = reading(4096);
            let command = command(&format!("a=T,i=1,{keys}"), b"/name");
            assert!(held(&mut parser, &mut terminal, &command).is_some());
            assert!(terminal.take_image_file().is_some());
            terminal.give_image_file(data);
            assert!(terminal.kept_images().0.is_empty(), "{keys}");
            replies(&mut terminal)
        };
        let one = failed("t=f,f=100", None);
        assert_eq!(one, format!("\x1b_Gi=1;{UNREAD}\x1b\\"));
        for (keys, data) in [
            // Not there, not a PNG, a PNG of too many pixels.
            ("t=t,f=100", None),
            ("t=f,f=100", Some(b"root:*:0:0".to_vec())),
            ("t=s,f=100", Some(png(20_000, 20_000))),
            // Past the terminal's memory, and of fewer bytes than its pixels.
            ("t=f,f=100", Some(vec![0; 4097])),
            ("t=s,f=32,s=4,v=4", Some(vec![0; 63])),
            ("t=t,f=24,s=4,v=4", Some(Vec::new())),
            // Compressed of no zlib.
            ("t=s,f=24,s=4,v=4,o=z", Some(vec![1; 48])),
            ("t=f,f=100,o=z", Some(png(4, 4))),
        ] {
            assert_eq!(failed(keys, data), one, "{keys}");
        }
        // A query that would fail fails alike.
        let (mut terminal, mut parser) = reading(4096);
        parser.advance(&mut terminal, &command("a=q,i=1,t=t,f=100", b"/name"));
        terminal.give_image_file(Some(b"no".to_vec()));
        assert_eq!(replies(&mut terminal), one);
        parser.advance(
            &mut terminal,
            &command("a=q,i=1,t=t,f=24,s=1,v=1", b"/name"),
        );
        terminal.give_image_file(Some(vec![1, 2, 3]));
        assert_eq!(replies(&mut terminal), "\x1b_Gi=1;OK\x1b\\");
        assert!(terminal.kept_images().0.is_empty());
    }

    #[test]
    fn a_command_of_wrong_keys_names_no_file_to_read() {
        let long = vec![b'a'; MOST_NAME + 1];
        for (keys, name, failure) in [
            ("t=f,f=24,s=1,v=1", &b"/a"[..], "EINVAL:a file"),
            ("t=f,f=32,s=1,v=1", b"/a", "EINVAL:a file"),
            ("t=x,f=100", b"/a", "EINVAL:the medium"),
            ("t=t,f=7", b"/a", "EINVAL:the format"),
            ("t=t,f=24", b"/a", "EINVAL:the pixels"),
            ("t=s,f=24,s=5000,v=5000", b"/a", "EINVAL:the image has"),
            ("t=s,f=24,s=100,v=100", b"/a", "EFBIG:"),
            ("t=f,f=100", b"", "EINVAL:the payload"),
            ("t=f,f=100", b"/a\0b", "EINVAL:the payload"),
            ("t=f,f=100", &long, "EINVAL:the payload"),
        ] {
            let (mut terminal, mut parser) = reading(4096);
            let command = command(&format!("a=t,i=1,{keys}"), name);
            assert_eq!(held(&mut parser, &mut terminal, &command), None, "{keys}");
            assert_eq!(terminal.take_image_file(), None);
            let reply = replies(&mut terminal);
            assert!(
                reply.starts_with(&format!("\x1b_Gi=1;{failure}")),
                "{reply}"
            );
        }
        // The medium of a command that transmits nothing says nothing.
        let (mut terminal, mut parser) = reading(4096);
        let place = command("a=p,t=f,i=8", b"");
        assert_eq!(held(&mut parser, &mut terminal, &place), None);
        assert_eq!(
            replies(&mut terminal),
            "\x1b_Gi=8;ENOENT:no such image\x1b\\"
        );
        // No images, no files.
        let (mut terminal, mut parser) = reading(0);
        let file = command("a=t,i=1,t=f,f=100", b"/a");
        assert_eq!(held(&mut parser, &mut terminal, &file), None);
        assert!(replies(&mut terminal).contains("ENOSPC:"));
    }

    #[test]
    fn an_image_s_file_that_no_one_gave_is_refused_by_the_next_command() {
        let (mut terminal, mut parser) = reading(4096);
        // A name in chunks, and a full reset, which keeps what the embedder
        // does.
        parser.advance(&mut terminal, b"\x1bc");
        parser.advance(&mut terminal, &command("a=T,i=1,t=f,f=100,m=1", b"/na"));
        assert_eq!(terminal.take_image_file(), None);
        parser.advance(&mut terminal, &command("m=0", b"me"));
        // Parsed on, of an embedder that stops nowhere.
        parser.advance(&mut terminal, &command("a=T,i=2,t=f,f=100", b"/other"));
        assert_eq!(replies(&mut terminal), format!("\x1b_Gi=1;{UNREAD}\x1b\\"));
        let file = terminal.take_image_file().unwrap();
        assert_eq!((file.name, file.most), (b"/other".to_vec(), 4097));
        terminal.give_image_file(Some(png(10, 20)));
        assert_eq!(shown(&mut terminal), [(2, 0, 0, 1, 1)]);
        assert_eq!(replies(&mut terminal), "\x1b_Gi=2;OK\x1b\\");
        // What nothing waits for.
        terminal.give_image_file(Some(png(10, 20)));
        assert_eq!(replies(&mut terminal), "");
        // The rows of an archive name no file of now.
        terminal.set_reading_archive(true);
        parser.advance(&mut terminal, &command("a=T,i=3,t=f,f=100", b"/other"));
        assert_eq!(terminal.take_image_file(), None);
        assert!(replies(&mut terminal).contains("EINVAL:only a transmission"));
    }

    #[test]
    fn a_query_checks_an_image_and_keeps_nothing() {
        let (mut terminal, mut parser) = made();
        parser.advance(&mut terminal, &command("a=q,f=100,i=31", &png(2, 2)));
        assert_eq!(replies(&mut terminal), "\x1b_Gi=31;OK\x1b\\");
        parser.advance(&mut terminal, &command("a=q,f=100,i=31", b"not a png"));
        assert_eq!(
            replies(&mut terminal),
            "\x1b_Gi=31;EINVAL:the data is not a PNG\x1b\\"
        );
        assert!(terminal.kept_images().0.is_empty());
        // A terminal of no memory for images shows none.
        let options = Options {
            image_memory: 0,
            ..Options::default()
        };
        let mut none = Terminal::new(20, 6, options);
        parser.advance(&mut none, &command("a=q,f=100,i=31", &png(2, 2)));
        assert_eq!(
            replies(&mut none),
            "\x1b_Gi=31;ENOSPC:the terminal keeps no images\x1b\\"
        );
    }

    #[test]
    fn deletions_take_placements_and_upper_case_ones_the_images_too() {
        let (mut terminal, mut parser) = made();
        let pixels = [0; 10 * 20 * 4];
        parser.advance(
            &mut terminal,
            &command("a=T,f=32,s=10,v=20,i=1,q=1", &pixels),
        );
        parser.advance(
            &mut terminal,
            &command("a=T,f=32,s=10,v=20,i=2,q=1,z=5", &pixels),
        );
        assert_eq!(shown(&mut terminal).len(), 2);
        // By z, the placement alone: the image stays.
        parser.advance(&mut terminal, b"\x1b_Ga=d,d=z,z=5\x1b\\");
        assert_eq!(shown(&mut terminal), [(1, 0, 0, 1, 1)]);
        assert_eq!(terminal.kept_images().0, [1, 2]);
        // At a cell, from 1, and by id of an upper case letter.
        parser.advance(&mut terminal, b"\x1b_Ga=d,d=p,x=1,y=1\x1b\\");
        assert!(shown(&mut terminal).is_empty());
        parser.advance(&mut terminal, b"\x1b_Ga=d,d=I,i=2\x1b\\");
        assert_eq!(terminal.kept_images().0, [1]);
        // Every one of the screen's, the images too.
        parser.advance(&mut terminal, b"\x1b_Ga=p,i=1,q=1\x1b\\");
        parser.advance(&mut terminal, b"\x1b_Ga=d,d=A\x1b\\");
        assert!(shown(&mut terminal).is_empty());
        assert!(terminal.kept_images().0.is_empty());
    }

    #[test]
    fn an_image_numbered_by_the_program_is_found_by_its_number() {
        let (mut terminal, mut parser) = made();
        parser.advance(&mut terminal, &command("a=t,f=100,I=13", &png(10, 20)));
        let reply = replies(&mut terminal);
        assert!(
            reply.starts_with("\x1b_Gi=") && reply.ends_with(",I=13;OK\x1b\\"),
            "{reply}"
        );
        parser.advance(&mut terminal, b"\x1b_Ga=p,I=13,q=1\x1b\\");
        assert_eq!(shown(&mut terminal).len(), 1);
    }
}
