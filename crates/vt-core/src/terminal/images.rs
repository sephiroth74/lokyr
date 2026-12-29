//! Inline images: the pictures that programs send to show in the
//! terminal's cells, as iTerm2's OSC 1337 `File=` sends them
//! (<https://iterm2.com/documentation-images.html>).
//!
//! The terminal keeps each image's bytes as they came, encoded, with its
//! size in pixels, read from its header, within a quota of memory past
//! which the oldest go; the embedder decodes them as it draws. A placement
//! shows an image over a rectangle of cells, from a pin of its top left
//! cell, so that it keeps its text as output scrolls it into the
//! scrollback and a resize reflows it, and goes as the scrollback's limit
//! or a clearing takes its row; one relative to another moves and goes with
//! it; a virtual one shows where the text holds its placeholders. The
//! snapshot carries the placements that the view shows.

mod carve;
pub(super) mod frames;
mod placeholders;
mod relative;

use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use std::sync::Arc;

use super::folds::ViewMap;
use super::snapshot::Line;
use super::{RegionScroll, Terminal};
use frames::Animation;
use placeholders::Tops;
use relative::{Anchor, Places};

/// The memory that a terminal's images take at most, of their bytes as
/// they came, by default: past it, the oldest go.
pub const IMAGE_MEMORY: usize = 64 * 1024 * 1024;

/// The most pixels of an image, its width by its height, so that one of a
/// small file and a huge size cannot take the memory of its decoding: those
/// of 4096 by 4096, the largest sixel image.
pub const MOST_PIXELS: u64 = 4096 * 4096;

/// The most placements that a terminal keeps, of both screens: each
/// snapshot looks at every one, which costs with their number.
pub const MOST_PLACEMENTS: usize = 1024;

/// The most images that a terminal keeps, placed or not, past which the
/// oldest go, so that a stream of tiny ones cannot keep millions.
pub const MOST_IMAGES: usize = 4096;

/// The least that an image counts against the images' memory, its own
/// keeping's, whatever its bytes.
pub(super) const LEAST_CHARGE: usize = 1024;

/// The most rows that a placement takes.
const MOST_ROWS: u16 = 1000;

/// The size of a cell in pixels that the sizing takes where the embedder
/// told none.
const CELL: (u16, u16) = (8, 16);

/// The ids of the images that a program does not number, as iTerm2's,
/// from this one up, apart from those that a program numbers.
const ANONYMOUS: u32 = 1 << 31;

/// How an image's bytes are encoded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub enum ImageFormat {
    /// PNG.
    Png,
    /// JPEG.
    Jpeg,
    /// GIF, its first frame.
    Gif,
    /// TIFF, its first image, as `chafa` sends iTerm2's images.
    Tiff,
    /// BMP.
    Bmp,
    /// Pixels of four bytes, red, green, blue and alpha, row by row.
    Rgba,
    /// Pixels of three bytes, red, green and blue, row by row.
    Rgb,
}

/// An image that a terminal keeps: its bytes as they came, and its size in
/// pixels.
#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub struct Image {
    /// Its id, the program's, or the terminal's of one that it did not
    /// number.
    pub id: u32,
    /// How its bytes are encoded.
    pub format: ImageFormat,
    /// Its width in pixels.
    pub width: u32,
    /// Its height in pixels.
    pub height: u32,
    /// Its bytes.
    pub data: Arc<[u8]>,
}

impl Image {
    /// Whether its id may be the terminal's, of an image that the program
    /// did not number, of which each has another: false of one that a
    /// program numbered, unless of an id as high.
    pub fn is_anonymous(&self) -> bool {
        self.id >= ANONYMOUS
    }

    /// How many pixels it has.
    fn pixels(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}

/// A placement of an image, as the view shows it: its rectangle of cells,
/// from the column and the row of the view of its top left cell, which can
/// be above the view, the image drawn over the rectangle, under the text
/// or over it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub struct Placed {
    /// The image.
    pub image: Arc<Image>,
    /// The column of its top left cell.
    pub column: u16,
    /// The row of the view of its top left cell, negative above it.
    pub row: i32,
    /// The columns that it takes.
    pub columns: u16,
    /// The rows that it takes.
    pub rows: u16,
    /// Under the text when negative, over it otherwise; the higher over the
    /// lower.
    pub z: i32,
    /// Whether the image keeps its proportions within the rectangle, from
    /// its top left, rather than filling it.
    pub fit: bool,
    /// The rectangle of the image's pixels that shows, of none the whole.
    pub source: Option<Source>,
    /// The larger rectangle that its cells are a part of, as text shows the
    /// cells of an image; of none, the image is the rectangle's alone.
    pub part: Option<Part>,
}

/// The place of a placement's cells in the rectangle of cells that the
/// image is fit to, in its middle: they show the image as the rectangle
/// would, cut to them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub struct Part {
    /// The column in the rectangle of their top left cell.
    pub column: u16,
    /// The row in the rectangle of their top left cell.
    pub row: u16,
    /// The rectangle's columns.
    pub columns: u16,
    /// The rectangle's rows.
    pub rows: u16,
}

/// A rectangle of an image's pixels: its left, its top, its width and its
/// height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub struct Source {
    /// Its left.
    pub x: u32,
    /// Its top.
    pub y: u32,
    /// Its width.
    pub width: u32,
    /// Its height.
    pub height: u32,
}

/// A size that a program gives an image, of a side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(any(docsrs, not(feature = "unstable")), non_exhaustive)]
pub enum Side {
    /// The image's own, or its proportions' of the other side.
    #[default]
    Auto,
    /// Cells.
    Cells(u32),
    /// Pixels.
    Pixels(u32),
    /// A share of the terminal's side, in percent.
    Percent(u32),
}

/// What a placement asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placing {
    /// Its width.
    pub width: Side,
    /// Its height.
    pub height: Side,
    /// Whether the image keeps its proportions.
    pub preserve: bool,
    /// Whether the cursor moves past the image, scrolling the screen to
    /// make room for it, rather than staying.
    pub move_cursor: bool,
    /// Under the text when negative, over it otherwise.
    pub z: i32,
    /// The rectangle of the image's pixels that shows, whose size its
    /// sides' sizing takes; of none the whole.
    pub source: Option<Source>,
    /// The placement's number, the program's, in place of its image's
    /// placement of that number; of none another.
    pub number: Option<u32>,
}

impl Default for Placing {
    fn default() -> Self {
        Self {
            width: Side::Auto,
            height: Side::Auto,
            preserve: true,
            move_cursor: true,
            z: -1,
            source: None,
            number: None,
        }
    }
}

/// A placement as a deletion looks at it: its image, its number, its top
/// left cell, its column, which may be left of the first, and its row's
/// number, none of a virtual one, nor of one that shows nowhere, its
/// columns, its rows, and its z.
#[derive(Clone, Copy, Debug)]
pub(super) struct Seen {
    pub(super) image: u32,
    pub(super) number: Option<u32>,
    pub(super) cell: Option<(i64, i64)>,
    pub(super) columns: u16,
    pub(super) rows: u16,
    pub(super) z: i32,
}

impl Seen {
    /// Whether it covers the cell of `column` and the row numbered `row`;
    /// either alone of none of the other.
    pub(super) fn covers(&self, column: Option<u16>, row: Option<i64>) -> bool {
        let Some((left, top)) = self.cell else {
            return false;
        };
        let columns = left..left + i64::from(self.columns);
        let rows = top..top + i64::from(self.rows);
        column.is_none_or(|column| columns.contains(&i64::from(column)))
            && row.is_none_or(|row| rows.contains(&row))
    }
}

/// Where a placement is, as the active screen has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// At a top left cell, its column, which may be left of the first, and
    /// its row's number.
    At((i64, i64)),
    /// At none that is known: virtual, or relative to a virtual one that no
    /// text shows.
    Nowhere,
    /// On the other screen, or of text that left.
    Away,
}

/// The part of an image that a placement shows, of none the whole, and the
/// columns and the rows that it takes.
type Shape = (Option<Source>, (u16, u16));

/// A placement that a terminal keeps.
#[derive(Debug)]
struct Placement {
    /// The terminal's own number of it, which one in its place takes.
    id: u64,
    image: u32,
    number: Option<u32>,
    anchor: Anchor,
    columns: u16,
    rows: u16,
    z: i32,
    fit: bool,
    source: Option<Source>,
    /// Whether text and erases carve the cells that they take out of it,
    /// as they do of sixel's images.
    carves: bool,
}

/// An image that a terminal keeps, the order in which it came, and whether
/// it stays without a placement, as a program that numbers its images may
/// place it again.
#[derive(Debug)]
struct Kept {
    image: Arc<Image>,
    order: u64,
    lasting: bool,
    /// The number that the program gave it, which it finds it again by.
    number: Option<u32>,
    /// Its placements.
    placed: usize,
    /// Its frames, of one that a program animates.
    animation: Option<Box<Animation>>,
    /// The bytes of its data that count for nothing: what pads a sixel image
    /// to whole cells, as far as it goes past the memory, so that one as
    /// large as the memory shows.
    padding: usize,
    /// Whether it was found too large for frames, which its bytes alone tell
    /// once they are decoded.
    frameless: bool,
}

/// A terminal's images and their placements.
#[derive(Debug)]
pub(super) struct Images {
    kept: BTreeMap<u32, Kept>,
    /// The kept images of no placement, and those of some, by their order,
    /// the oldest first.
    unplaced: BTreeMap<u64, u32>,
    placed: BTreeMap<u64, u32>,
    /// The kept images of a program's number, by the number and their
    /// order.
    numbers: BTreeMap<(u32, u64), u32>,
    placements: Vec<Placement>,
    /// The id of the last placement.
    last: u64,
    /// The placements that text and erases carve, of both screens.
    carving: usize,
    /// The placements that are relative to another, of both screens.
    relative: usize,
    /// The virtual placements, which the text shows.
    virtuals: usize,
    /// The kept images that a program animates.
    animated: usize,
    /// The pixels and the runs that the commands on frames and the sixel
    /// images went over since the parser last stopped for them.
    worked: u64,
    /// The bytes that the kept images take.
    bytes: usize,
    /// What they count against the memory, each [`LEAST_CHARGE`] at least.
    charged: usize,
    /// The bytes that they may take.
    limit: usize,
    order: u64,
    next_anonymous: u32,
    /// A file that comes in parts, as iTerm2's `MultipartFile=` sends it:
    /// its arguments, and its base64 so far.
    parts: Option<(Vec<u8>, Vec<u8>)>,
}

impl Images {
    /// Images of a memory of `limit` bytes at most, none for 0.
    pub(super) fn new(limit: usize) -> Self {
        Self {
            kept: BTreeMap::new(),
            unplaced: BTreeMap::new(),
            placed: BTreeMap::new(),
            numbers: BTreeMap::new(),
            placements: Vec::new(),
            last: 0,
            carving: 0,
            relative: 0,
            virtuals: 0,
            animated: 0,
            worked: 0,
            bytes: 0,
            charged: 0,
            limit,
            order: 0,
            next_anonymous: ANONYMOUS,
            parts: None,
        }
    }

    /// The memory that they may take.
    pub(super) fn limit(&self) -> usize {
        self.limit
    }

    /// Keeps `kept` as `id`, of no placement yet.
    fn insert(&mut self, id: u32, kept: Kept) {
        self.bytes += kept.bytes();
        self.charged += charge(kept.bytes());
        self.animated += usize::from(kept.animation.is_some());
        self.unplaced.insert(kept.order, id);
        if let Some(number) = kept.number {
            self.numbers.insert((number, kept.order), id);
        }
        self.kept.insert(id, kept);
    }

    /// Lets the kept image `id` go, but not its placements.
    fn remove(&mut self, id: u32) {
        let Some(kept) = self.kept.remove(&id) else {
            return;
        };
        self.bytes -= kept.bytes();
        self.charged -= charge(kept.bytes());
        self.animated -= usize::from(kept.animation.is_some());
        self.unplaced.remove(&kept.order);
        self.placed.remove(&kept.order);
        if let Some(number) = kept.number {
            self.numbers.remove(&(number, kept.order));
        }
    }

    /// An id for another placement.
    fn next_placement(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    /// Adds `placement`, which its image counts.
    fn add_placement(&mut self, placement: Placement) {
        self.count_placement(&placement);
        self.placements.push(placement);
    }

    /// Adds `placement` at `at` of the placements, which its image counts.
    fn insert_placement(&mut self, at: usize, placement: Placement) {
        self.count_placement(&placement);
        self.placements.insert(at, placement);
    }

    /// Counts `placement`, which comes into the placements.
    fn count_placement(&mut self, placement: &Placement) {
        self.carving += usize::from(placement.carves);
        self.relative += usize::from(placement.parent().is_some());
        self.virtuals += usize::from(matches!(placement.anchor, Anchor::Virtual));
        if let Some(kept) = self.kept.get_mut(&placement.image) {
            kept.placed += 1;
            if kept.placed == 1 {
                self.unplaced.remove(&kept.order);
                self.placed.insert(kept.order, placement.image);
            }
        }
    }

    /// Counts `placement` gone from the placements.
    fn removed_placement(&mut self, placement: &Placement) {
        self.carving -= usize::from(placement.carves);
        self.relative -= usize::from(placement.parent().is_some());
        self.virtuals -= usize::from(matches!(placement.anchor, Anchor::Virtual));
        let id = placement.image;
        if let Some(kept) = self.kept.get_mut(&id) {
            kept.placed = kept.placed.saturating_sub(1);
            if kept.placed == 0 {
                self.placed.remove(&kept.order);
                self.unplaced.insert(kept.order, id);
            }
        }
    }

    /// Whether the image `id` has a placement.
    fn is_placed(&self, id: u32) -> bool {
        self.kept.get(&id).is_some_and(|kept| kept.placed > 0)
    }
}

/// What an image of `bytes` counts against the images' memory.
fn charge(bytes: usize) -> usize {
    bytes.max(LEAST_CHARGE)
}

/// What each byte stands for in base64, of the standard alphabet; more than
/// 63 of a byte that it has not.
pub(super) const BASE64: [u8; 256] = {
    let mut table = [0xff; 256];
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut at = 0;
    while at < alphabet.len() {
        table[alphabet[at] as usize] = at as u8;
        at += 1;
    }
    table
};

/// The bytes that `text`, base64 of the standard alphabet, stands for, its
/// spaces and line breaks skipped, up to its padding; none of another byte.
pub(super) fn base64(text: &[u8]) -> Option<Vec<u8>> {
    let mut data = Vec::with_capacity(text.len() / 4 * 3);
    let (mut bits, mut count) = (0_u32, 0_u32);
    for &byte in text {
        if byte == b'=' {
            break;
        }
        if byte.is_ascii_whitespace() {
            continue;
        }
        let value = BASE64[usize::from(byte)];
        if value > 63 {
            return None;
        }
        bits = (bits << 6) | u32::from(value);
        count += 6;
        if count >= 8 {
            count -= 8;
            data.push((bits >> count) as u8);
            bits &= (1 << count) - 1;
        }
    }
    Some(data)
}

/// A side of an image as OSC 1337 writes it: `auto`, cells, `px` pixels or
/// a `%` share; none of another text.
fn side(text: &[u8]) -> Option<Side> {
    let text = std::str::from_utf8(text).ok()?;
    if text == "auto" {
        return Some(Side::Auto);
    }
    let number = |digits: &str| digits.parse::<u32>().ok();
    if let Some(digits) = text.strip_suffix("px") {
        return number(digits).map(Side::Pixels);
    }
    if let Some(digits) = text.strip_suffix('%') {
        return number(digits).map(Side::Percent);
    }
    number(text).map(Side::Cells)
}

/// The format, the width and the height in pixels of an image of `data`,
/// as its header tells them: PNG, JPEG, GIF, TIFF or BMP; none of another
/// format.
pub fn dimensions(data: &[u8]) -> Option<(ImageFormat, u32, u32)> {
    if let Some(found) = tiff(data) {
        return Some(found);
    }
    if data.starts_with(b"BM") && data.len() >= 26 {
        let le32 =
            |at: usize| i32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]);
        let (width, height) = (le32(18), le32(22).unsigned_abs());
        return (width > 0).then(|| (ImageFormat::Bmp, width.unsigned_abs(), height));
    }
    let be16 = |at: usize| {
        Some(u32::from(u16::from_be_bytes([
            *data.get(at)?,
            *data.get(at + 1)?,
        ])))
    };
    let le16 = |at: usize| {
        Some(u32::from(u16::from_le_bytes([
            *data.get(at)?,
            *data.get(at + 1)?,
        ])))
    };
    let be32 = |at: usize| {
        Some(u32::from_be_bytes([
            *data.get(at)?,
            *data.get(at + 1)?,
            *data.get(at + 2)?,
            *data.get(at + 3)?,
        ]))
    };
    if data.starts_with(b"\x89PNG\r\n\x1a\n") && data.get(12..16) == Some(b"IHDR") {
        return Some((ImageFormat::Png, be32(16)?, be32(20)?));
    }
    if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
        return Some((ImageFormat::Gif, le16(6)?, le16(8)?));
    }
    if data.starts_with(&[0xff, 0xd8]) {
        // The segments up to a frame's start, each of its length but the
        // markers of none.
        let mut at = 2;
        while at + 4 <= data.len() {
            if data[at] != 0xff {
                return None;
            }
            let marker = data[at + 1];
            if marker == 0xff {
                at += 1;
                continue;
            }
            if matches!(marker, 0x01 | 0xd0..=0xd9) {
                at += 2;
                continue;
            }
            let length = usize::try_from(be16(at + 2)?).ok()?;
            let frame = matches!(marker, 0xc0..=0xcf) && !matches!(marker, 0xc4 | 0xc8 | 0xcc);
            if frame {
                return Some((ImageFormat::Jpeg, be16(at + 7)?, be16(at + 5)?));
            }
            at += 2 + length;
        }
    }
    None
}

/// The size of a TIFF of `data`, of its first directory's width and
/// length, of either byte order; none of another format.
fn tiff(data: &[u8]) -> Option<(ImageFormat, u32, u32)> {
    let little = match data.get(..4)? {
        [b'I', b'I', 42, 0] => true,
        [b'M', b'M', 0, 42] => false,
        _ => return None,
    };
    let u16_at = |at: usize| -> Option<u32> {
        let bytes = [*data.get(at)?, *data.get(at + 1)?];
        Some(u32::from(if little {
            u16::from_le_bytes(bytes)
        } else {
            u16::from_be_bytes(bytes)
        }))
    };
    let u32_at = |at: usize| -> Option<u32> {
        let bytes = [
            *data.get(at)?,
            *data.get(at + 1)?,
            *data.get(at + 2)?,
            *data.get(at + 3)?,
        ];
        Some(if little {
            u32::from_le_bytes(bytes)
        } else {
            u32::from_be_bytes(bytes)
        })
    };
    let directory = usize::try_from(u32_at(4)?).ok()?;
    let entries = u16_at(directory)?;
    let (mut width, mut height) = (None, None);
    for entry in 0..entries as usize {
        let at = directory + 2 + entry * 12;
        let tag = u16_at(at)?;
        // A SHORT's value in the field's first two bytes, a LONG's in its
        // four.
        let value = match u16_at(at + 2)? {
            3 => u16_at(at + 8)?,
            4 => u32_at(at + 8)?,
            _ => continue,
        };
        match tag {
            256 => width = Some(value),
            257 => height = Some(value),
            _ => {}
        }
    }
    Some((ImageFormat::Tiff, width?, height?))
}

impl Terminal {
    /// OSC 1337 `File=`, as iTerm2 takes it: `File=` arguments of
    /// `key=value` between `;`, then `:` and the file in base64. Of
    /// `inline=1` alone, an image of its header's format shows at the
    /// cursor, of its `width` and `height`, `auto` by default, its
    /// proportions kept unless `preserveAspectRatio=0`, and the cursor past
    /// it unless `doNotMoveCursor=1`. A file to download, another format, or
    /// a terminal of no memory for images, shows nothing.
    ///
    /// A file in parts, as iTerm2's `imgcat` sends it by default: its
    /// arguments of `MultipartFile=`, its base64 in the `FilePart=` that
    /// follow, as much as the images' memory takes, and `FileEnd`, which
    /// shows it as `File=` would. Another `MultipartFile=` drops one under
    /// way.
    pub(super) fn osc_1337(&mut self, rest: &[u8]) {
        if let Some(arguments) = rest.strip_prefix(b"MultipartFile=") {
            self.images.parts = Some((arguments.to_vec(), Vec::new()));
            return;
        }
        if let Some(part) = rest.strip_prefix(b"FilePart=") {
            // The base64 of the memory's bytes, and a little more.
            let most = self.images.limit / 3 * 4 + 8;
            if let Some((_, payload)) = &mut self.images.parts {
                if payload.len() + part.len() > most {
                    self.images.parts = None;
                } else {
                    payload.extend_from_slice(part);
                }
            }
            return;
        }
        if rest == b"FileEnd" {
            if let Some((arguments, payload)) = self.images.parts.take() {
                self.file(&arguments, &payload);
            }
            return;
        }
        let Some(rest) = rest.strip_prefix(b"File=") else {
            return;
        };
        let Some(colon) = rest.iter().position(|&byte| byte == b':') else {
            return;
        };
        self.file(&rest[..colon], &rest[colon + 1..]);
    }

    /// The file of OSC 1337's `arguments` and `payload`, in base64.
    fn file(&mut self, arguments: &[u8], payload: &[u8]) {
        let mut placing = Placing::default();
        let mut inline = false;
        for argument in arguments.split(|&byte| byte == b';') {
            let Some(at) = argument.iter().position(|&byte| byte == b'=') else {
                continue;
            };
            let (key, value) = (&argument[..at], &argument[at + 1..]);
            match key {
                b"inline" => inline = value == b"1",
                b"width" => placing.width = side(value).unwrap_or_default(),
                b"height" => placing.height = side(value).unwrap_or_default(),
                b"preserveAspectRatio" => placing.preserve = value != b"0",
                b"doNotMoveCursor" => placing.move_cursor = value != b"1",
                _ => {}
            }
        }
        if !inline || self.images.limit == 0 {
            return;
        }
        let Some(data) = base64(payload) else {
            return;
        };
        let Some(found) = dimensions(&data) else {
            return;
        };
        let Some(id) = self.keep_image(None, found, data, false) else {
            return;
        };
        if !self.place_image(id, placing) {
            self.drop_image(id);
        }
    }

    unstable! {
    /// Keeps the image of `data`, in `format`, of `width` by `height`
    /// pixels, as `id`, the program's or, of none, one of the terminal's,
    /// in place of one of that id, `lasting` without a placement or going
    /// with its last: its id, or none of an image of no size, of more
    /// pixels than [`MOST_PIXELS`], or of more bytes than the memory that
    /// images may take. The oldest images go, as many as this one needs,
    /// those of no placement first.
    pub fn keep_image(
        &mut self,
        id: Option<u32>,
        found: (ImageFormat, u32, u32),
        data: Vec<u8>,
        lasting: bool,
    ) -> Option<u32> {
        let (_, width, height) = found;
        if u64::from(width) * u64::from(height) > MOST_PIXELS {
            return None;
        }
        self.keep_pixels(id, found, (data, 0), lasting)
    }
    }

    /// [`Terminal::keep_image`], of any number of pixels, and of `data`
    /// whose last `padding` bytes may go past the memory: they count as the
    /// others do, but for those that do.
    pub(super) fn keep_pixels(
        &mut self,
        id: Option<u32>,
        (format, width, height): (ImageFormat, u32, u32),
        (data, padding): (Vec<u8>, usize),
        lasting: bool,
    ) -> Option<u32> {
        let images = &self.images;
        let padding = padding.min(data.len().saturating_sub(images.limit));
        let charged = charge(data.len() - padding);
        if width == 0 || height == 0 || charged > images.limit {
            return None;
        }
        let id = match id {
            Some(id) => id,
            None => {
                // Past the ids that a program's images hold, which fewer
                // than all keep.
                let images = &mut self.images;
                loop {
                    let id = images.next_anonymous;
                    images.next_anonymous =
                        images.next_anonymous.checked_add(1).unwrap_or(ANONYMOUS);
                    if !images.kept.contains_key(&id) {
                        break id;
                    }
                }
            }
        };
        self.drop_image(id);
        while self.images.charged + charged > self.images.limit
            || self.images.kept.len() >= MOST_IMAGES
        {
            if !self.drop_oldest_image(None) {
                return None;
            }
        }
        let images = &mut self.images;
        images.order += 1;
        let image = Arc::new(Image {
            id,
            format,
            width,
            height,
            data: Arc::from(data),
        });
        let order = images.order;
        images.insert(
            id,
            Kept {
                image,
                order,
                lasting,
                number: None,
                placed: 0,
                animation: None,
                padding,
                frameless: false,
            },
        );
        Some(id)
    }

    unstable! {
    /// Lets the image `id` go, with its placements.
    pub fn drop_image(&mut self, id: u32) {
        let images = &mut self.images;
        let placed = images.is_placed(id);
        images.remove(id);
        if placed {
            let gone: Vec<_> = images.placements.iter().map(|placement| placement.image == id).collect();
            self.let_go(&gone, false);
        }
    }
    }

    /// Lets the images of `ids` go, with their placements.
    pub(super) fn drop_images(&mut self, ids: RangeInclusive<u32>) {
        if ids.is_empty() {
            return;
        }
        let kept: Vec<_> = self.images.kept.range(ids).map(|(&id, _)| id).collect();
        for id in kept {
            self.drop_image(id);
        }
    }

    /// Lets the placements go that `gone` tells, by their places, and those
    /// relative to them; then the images that they leave of no placement:
    /// every one if `free`, else those that go with their last, and those
    /// of the placements that went with another, as the protocol has it.
    fn let_go(&mut self, gone: &[bool], free: bool) {
        let images = &mut self.images;
        let led = if images.relative == 0 {
            Vec::new()
        } else {
            Places::of(&images.placements, images.relative).led(&images.placements, gone)
        };
        let led = |at: usize| led.get(at).is_some_and(|&led| led);
        let mut left = Vec::new();
        let mut kept = Vec::with_capacity(images.placements.len());
        for (at, placement) in std::mem::take(&mut images.placements)
            .into_iter()
            .enumerate()
        {
            if gone[at] || led(at) {
                left.push((placement, free || led(at)));
            } else {
                kept.push(placement);
            }
        }
        images.placements = kept;
        for (placement, _) in &left {
            self.images.removed_placement(placement);
            if let Some(pin) = placement.pin() {
                self.unpin_cell(pin);
            }
        }
        for (placement, free) in left {
            if !free {
                self.drop_unplaced(placement.image);
            } else if !self.images.is_placed(placement.image) {
                self.drop_image(placement.image);
            }
        }
    }

    /// Lets the oldest image go but `kept`, one of no placement before the
    /// others; whether there was one.
    fn drop_oldest_image(&mut self, kept: Option<u32>) -> bool {
        let images = &self.images;
        let oldest = images
            .unplaced
            .values()
            .chain(images.placed.values())
            .copied()
            .find(|&id| Some(id) != kept);
        match oldest {
            Some(id) => {
                self.drop_image(id);
                true
            }
            None => false,
        }
    }

    unstable! {
    /// Places the kept image `id` at the cursor, as `placing` asks: over
    /// the cells that its size takes, of the cell's size in pixels, within
    /// the screen's width; the cursor past its last column on its last row,
    /// the screen scrolling to make room for its rows, as `placing` moves
    /// it; whether it placed it. The oldest placement goes past
    /// [`MOST_PLACEMENTS`].
    pub fn place_image(&mut self, id: u32, placing: Placing) -> bool {
        self.place(id, placing, false)
    }
    }

    /// [`Terminal::place_image`], of a placement that text and erases carve
    /// if `carves`.
    pub(super) fn place(&mut self, id: u32, placing: Placing, carves: bool) -> bool {
        let screen = (self.cols, self.rows);
        let Some((mut source, (columns, mut rows))) = self.sized(id, &placing, screen) else {
            return false;
        };
        // What comes after the image joins no character before it, whose row
        // may have gone up.
        self.moved();
        let start = self.cursor();
        let margins = self.margins;
        // A scroll of the whole screen, of a region from its first row too,
        // whose rows below move back, keeps each row's number as the row
        // moves up, into the scrollback, or out of the list; a region's
        // other scrolls move the rows' text within numbers that stay, or
        // trade the rows above it with those that leave it.
        let whole = matches!(
            self.region_scroll,
            RegionScroll::Screen | RegionScroll::Below
        );
        let start_number = self.cursor_cell().1;
        let mut scrolls: i64 = 0;
        if placing.move_cursor {
            // The image's rows are no line of text.
            self.leave_line_text();
            for _ in 1..rows {
                if self.cursor().y == margins.bottom && self.index_moves_on() {
                    scrolls += 1;
                }
                self.index();
            }
        }
        // The rows of the image's top that left the list, or went above
        // the region, which its source loses.
        let (number, cut) = if whole {
            // A screen of no scrollback keeps the rows above it a while, as
            // its pages go whole, but shows none of them.
            let first = if self.alternate_active || self.scrollback_limit == 0 {
                self.screen_top()
            } else {
                self.row_number(0)
            };
            (start_number.max(first), (first - start_number).max(0))
        } else {
            let within = (margins.top..=margins.bottom).contains(&start.y);
            let top = i64::from(start.y) - if within { scrolls } else { 0 };
            let floor = i64::from(margins.top);
            let index = self.screen().rows.scrollback_rows() as i64 + top.max(floor);
            (self.row_number(index as usize), (floor - top).max(0))
        };
        if cut > 0 {
            if cut >= i64::from(rows) {
                return false;
            }
            let whole_source = source.unwrap_or_else(|| self.whole(id));
            // Fewer rows than a `u16` holds, and pixels than a `u32`.
            let lost = (u64::from(whole_source.height) * cut as u64 / u64::from(rows)) as u32;
            source = Some(Source {
                y: whole_source.y + lost,
                height: whole_source.height - lost,
                ..whole_source
            });
            rows -= cut as u16;
        }
        let Some(pin) = self.pin_cell((start.x, number)) else {
            return false;
        };
        let own = self.make_room(self.numbered_placement(id, placing.number));
        // The oldest that went to make room may have been the last that
        // kept the image.
        if !self.keeps_image(id) {
            self.unpin_cell(&pin);
            return false;
        }
        let shape = (source, (columns, rows));
        self.add_placed(id, &placing, shape, Anchor::Cell(pin), own, carves);
        if placing.move_cursor {
            let x = u32::from(start.x) + u32::from(columns);
            let cols = self.cols;
            let cursor = &mut self.screen_mut().cursor;
            if x >= u32::from(cols) {
                cursor.x = cols - 1;
                cursor.pending_wrap = true;
            } else {
                cursor.x = x as u16;
                cursor.pending_wrap = false;
            }
        }
        true
    }

    /// The part of the kept image `id` that `placing` shows, of none the
    /// whole, and the columns and the rows that it takes within `screen`;
    /// none of an image that is not kept, or of a part of no pixels.
    fn sized(&self, id: u32, placing: &Placing, screen: (u16, u16)) -> Option<Shape> {
        let image = &self.images.kept.get(&id)?.image;
        let own = (image.width, image.height);
        let source = placing.source.map(|source| clipped(source, own));
        let shown = source.map_or(own, |source| (source.width, source.height));
        if shown.0 == 0 || shown.1 == 0 {
            return None;
        }
        let cell = self.image_cell();
        Some((source, cells(placing, shown, cell, screen)))
    }

    /// The whole of the kept image `id`, as a source.
    fn whole(&self, id: u32) -> Source {
        let image = self.images.kept.get(&id).map(|kept| &kept.image);
        let (width, height) = image.map_or((0, 0), |image| (image.width, image.height));
        Source {
            x: 0,
            y: 0,
            width,
            height,
        }
    }

    /// The place of the active screen's placement of the image `id` of the
    /// program's `number`, of none of no number.
    fn numbered_placement(&self, id: u32, number: Option<u32>) -> Option<usize> {
        number?;
        let placements = &self.images.placements;
        let places = Places::of(placements, self.images.relative);
        placements.iter().position(|placement| {
            placement.image == id
                && placement.number == number
                && places.is_on(placements, placement, self.alternate_active)
        })
    }

    /// Makes room for a placement in place of the one at `old` of the
    /// placements: takes it away, and gives its id for the new one to take,
    /// so that those relative to it stay with it, or, of none, lets the
    /// oldest go past [`MOST_PLACEMENTS`].
    fn make_room(&mut self, old: Option<usize>) -> Option<u64> {
        let Some(at) = old else {
            self.keep_placements(MOST_PLACEMENTS - 1);
            return None;
        };
        let old = self.images.placements.remove(at);
        self.images.removed_placement(&old);
        if let Some(pin) = old.pin() {
            self.unpin_cell(pin);
        }
        Some(old.id)
    }

    /// Adds a placement of the image `id` at `anchor`, as `placing` asks, of
    /// its shape, in place of the one of the id `own`, if any, which text
    /// and erases carve if `carves`.
    fn add_placed(
        &mut self,
        id: u32,
        placing: &Placing,
        (source, (columns, rows)): Shape,
        anchor: Anchor,
        own: Option<u64>,
        carves: bool,
    ) {
        let own = own.unwrap_or_else(|| self.images.next_placement());
        self.images.add_placement(Placement {
            id: own,
            image: id,
            number: placing.number,
            anchor,
            columns,
            rows,
            z: placing.z,
            fit: placing.preserve,
            source,
            carves,
        });
    }

    /// Where each placement is, as the active screen has it, of the virtual
    /// placements' text where `tops` tells it.
    fn places(&self, tops: &Tops) -> Vec<Place> {
        let images = &self.images;
        let places = Places::of(&images.placements, images.relative);
        images
            .placements
            .iter()
            .map(|placement| {
                let (root, (right, down)) = places.root(&images.placements, placement);
                let top = match &root.anchor {
                    Anchor::Cell(pin) => match self.pinned_cell(pin) {
                        Some((column, row)) => (i64::from(column), row),
                        None => return Place::Away,
                    },
                    // A virtual placement has no place itself.
                    _ => match tops.of(root.id).filter(|_| root.id != placement.id) {
                        Some(top) => top,
                        None => return Place::Nowhere,
                    },
                };
                Place::At((top.0 + right, top.1 + down))
            })
            .collect()
    }

    /// The placements that the terminal keeps.
    pub(super) fn images_placed(&self) -> usize {
        self.images.placements.len()
    }

    /// The cells of the placement at `at` of the placements, of the active
    /// screen: its column and its row's number, its columns and its rows.
    pub(super) fn placed_cells(&self, at: usize) -> Option<(u16, i64, u16, u16)> {
        let placement = self.images.placements.get(at)?;
        let (column, row) = self.pinned_cell(placement.pin()?)?;
        Some((column, row, placement.columns, placement.rows))
    }

    /// The size of a cell in pixels, the embedder's, or [`CELL`] of none.
    pub(super) fn image_cell(&self) -> (u16, u16) {
        self.cell_size
            .filter(|&(width, height)| width > 0 && height > 0)
            .unwrap_or(CELL)
    }

    /// Lets the oldest placements go past `most`.
    pub(super) fn keep_placements(&mut self, most: usize) {
        while self.images.placements.len() > most {
            let mut gone = vec![false; self.images.placements.len()];
            gone[0] = true;
            self.let_go(&gone, false);
        }
    }

    /// Lets the image `id` go if it lasts with its placements alone and
    /// has none left.
    fn drop_unplaced(&mut self, id: u32) {
        let images = &self.images;
        let lasting = images.kept.get(&id).is_none_or(|kept| kept.lasting);
        if !lasting && !images.is_placed(id) {
            self.drop_image(id);
        }
    }

    /// Lets the placements of the alternate screen go, as it is erased or
    /// left, with the images that went with them; the virtual ones stay,
    /// with those relative to them, for the text that a program that comes
    /// back writes anew.
    pub(super) fn drop_alternate_images(&mut self) {
        let placements = &self.images.placements;
        if placements.is_empty() {
            return;
        }
        let places = Places::of(placements, self.images.relative);
        let gone: Vec<_> = placements
            .iter()
            .map(|placement| !places.is_on(placements, placement, false))
            .collect();
        self.let_go(&gone, false);
    }

    /// Gives the kept image `id` the program's `number`, which finds it
    /// again.
    pub(super) fn number_image(&mut self, id: u32, number: u32) {
        let images = &mut self.images;
        if let Some(kept) = images.kept.get_mut(&id) {
            if let Some(old) = kept.number.replace(number) {
                images.numbers.remove(&(old, kept.order));
            }
            images.numbers.insert((number, kept.order), id);
        }
    }

    /// The id of the newest kept image of the program's `number`.
    pub(super) fn numbered_image(&self, number: u32) -> Option<u32> {
        self.images
            .numbers
            .range((number, 0)..=(number, u64::MAX))
            .next_back()
            .map(|(_, &id)| id)
    }

    /// Whether the terminal keeps the image `id`.
    pub(super) fn keeps_image(&self, id: u32) -> bool {
        self.images.kept.contains_key(&id)
    }

    /// Lets the active screen's placements go that `which` takes, as their
    /// cells are now, and the virtual ones, and, `free`, the images that
    /// they leave of no placement; the placements whose text left go too.
    pub(super) fn drop_placements(&mut self, which: impl Fn(&Seen) -> bool, free: bool) {
        if self.images.placements.is_empty() {
            return;
        }
        self.drop_placed(&self.places(&self.screen_tops()), which, free);
    }

    /// [`Terminal::drop_placements`], of where each placement is.
    fn drop_placed(&mut self, places: &[Place], which: impl Fn(&Seen) -> bool, free: bool) {
        let gone: Vec<_> = self
            .images
            .placements
            .iter()
            .zip(places)
            .map(|(placement, place)| {
                let cell = match *place {
                    Place::At(cell) => Some(cell),
                    Place::Nowhere => None,
                    Place::Away => return placement.pin().is_some_and(|pin| self.is_lost(pin)),
                };
                which(&Seen {
                    image: placement.image,
                    number: placement.number,
                    cell,
                    columns: placement.columns,
                    rows: placement.rows,
                    z: placement.z,
                })
            })
            .collect();
        self.let_go(&gone, free);
    }

    /// The rows of the screen, from its top, down to the last that a
    /// placement of the primary screen covers: 0 of none.
    pub(super) fn rows_under_images(&self) -> u16 {
        if self.alternate_active {
            return 0;
        }
        let top = self.screen_top();
        let last = i64::from(self.rows);
        self.images
            .placements
            .iter()
            .zip(self.places(&Tops::default()))
            .filter_map(|(placement, place)| {
                let Place::At((_, row)) = place else {
                    return None;
                };
                let end = row - top + i64::from(placement.rows);
                (end > 0).then(|| end.min(last) as u16)
            })
            .max()
            .unwrap_or(0)
    }

    /// Lets the placements go that start on the active screen, as an
    /// erase of it in place takes their text; those relative to a virtual
    /// one stay, as it does, for the text that the program writes anew.
    pub(super) fn drop_screen_images(&mut self) {
        if self.images.placements.is_empty() {
            return;
        }
        let top = self.screen_top();
        let bottom = top + i64::from(self.rows);
        let starts = |seen: &Seen| {
            seen.cell
                .is_some_and(|(_, row)| (top..bottom).contains(&row))
        };
        self.drop_placed(&self.places(&Tops::default()), starts, false);
    }

    /// The kept image `id`.
    #[cfg(test)]
    pub(super) fn kept_image(&self, id: u32) -> Option<Arc<Image>> {
        self.images
            .kept
            .get(&id)
            .map(|kept| Arc::clone(&kept.image))
    }

    /// The number of the active screen's first row.
    pub(super) fn screen_top(&self) -> i64 {
        self.row_number(self.screen().rows.scrollback_rows())
    }

    unstable! {
    /// The kept images, by their ids, and the bytes that they take.
    pub fn kept_images(&self) -> (Vec<u32>, usize) {
        (
            self.images.kept.keys().copied().collect(),
            self.images.bytes,
        )
    }
    }

    /// The placements that the view `map`, of `lines`, shows of the active
    /// screen's images, the lowest first, in the order that they came of the
    /// same, after the images that the text shows, none whose first row a
    /// fold takes; the placements whose text left go, with the images that
    /// went with them. Nothing, and no cost, without placements.
    pub(super) fn images_view(&mut self, map: &ViewMap, lines: &[Line]) -> Vec<Placed> {
        if self.images.placements.is_empty() {
            self.show_frames(&mut []);
            return Vec::new();
        }
        let is_lost = |placement: &Placement| placement.pin().is_some_and(|pin| self.is_lost(pin));
        if self.images.placements.iter().any(is_lost) {
            let gone: Vec<_> = self.images.placements.iter().map(is_lost).collect();
            self.let_go(&gone, false);
        }
        // The view's rows, of the row below its last while it has one.
        // The view has at most `u16::MAX` rows, and one below.
        let shown = map.height() as i64;
        let (mut placed, tops) = self.text_images(lines);
        let images = &self.images;
        let places = Places::of(&images.placements, images.relative);
        placed.extend(images.placements.iter().filter_map(|placement| {
            let (root, (right, down)) = places.root(&images.placements, placement);
            let (column, row) = match &root.anchor {
                Anchor::Cell(pin) => {
                    let (column, row) = self.pinned_cell(pin)?;
                    // An image whose first row a fold takes shows
                    // nothing, nor one relative to it.
                    if map.showing(row).is_some() && map.own(row).is_none() {
                        return None;
                    }
                    (i64::from(column), map.place(row))
                }
                // A virtual placement shows nothing itself.
                _ if root.id == placement.id => return None,
                _ => tops.of(root.id)?,
            };
            let row = row + down;
            if row >= shown || row + i64::from(placement.rows) <= 0 {
                return None;
            }
            let image = Arc::clone(&images.kept.get(&placement.image)?.image);
            let (mut columns, mut source) = (placement.columns, placement.source);
            let mut column = column + right;
            if column >= i64::from(self.cols) {
                return None;
            }
            if column < 0 {
                let whole = source.unwrap_or_else(|| self.whole(placement.image));
                let size = (columns, placement.rows);
                let shown = (whole, placement.fit);
                let (left, part) = relative::cut_left(-column, size, shown, self.image_cell())?;
                (column, columns, source) = (0, left, Some(part));
            }
            Some(Placed {
                image,
                // Within the screen's columns, which a `u16` holds.
                column: column as u16,
                row: i32::try_from(row).ok()?,
                columns,
                rows: placement.rows,
                z: placement.z,
                fit: placement.fit,
                source,
                part: None,
            })
        }));
        self.show_frames(&mut placed);
        placed.sort_by_key(|placed| placed.z);
        placed
    }
}

/// `source` within an image of `width` by `height` pixels.
fn clipped(source: Source, (width, height): (u32, u32)) -> Source {
    let x = source.x.min(width);
    let y = source.y.min(height);
    let wide = |asked: u32, room: u32| if asked == 0 { room } else { asked.min(room) };
    Source {
        x,
        y,
        width: wide(source.width, width - x),
        height: wide(source.height, height - y),
    }
}

/// The columns and the rows that an image of `pixels` takes, as `placing`
/// sizes it, of cells of `cell` pixels in a terminal of `screen` columns
/// and rows: its own size, or that of a side and its proportions' of the
/// other; never wider than the screen, as its proportions keep it, one cell
/// at least.
fn cells(
    placing: &Placing,
    (width, height): (u32, u32),
    (cell_width, cell_height): (u16, u16),
    (columns, rows): (u16, u16),
) -> (u16, u16) {
    let (cell_width, cell_height) = (f64::from(cell_width), f64::from(cell_height));
    let side = |side: Side, cell: f64, cells: u16| -> Option<f64> {
        match side {
            Side::Auto => None,
            Side::Cells(n) => Some(f64::from(n) * cell),
            Side::Pixels(n) => Some(f64::from(n)),
            Side::Percent(n) => Some(f64::from(n.min(100)) / 100.0 * f64::from(cells) * cell),
        }
    };
    let (own_width, own_height) = (f64::from(width), f64::from(height));
    let asked = (
        side(placing.width, cell_width, columns),
        side(placing.height, cell_height, rows),
    );
    let (mut w, mut h) = match asked {
        (Some(w), Some(h)) => (w, h),
        (Some(w), None) if placing.preserve => (w, w * own_height / own_width),
        (None, Some(h)) if placing.preserve => (h * own_width / own_height, h),
        (Some(w), None) => (w, own_height),
        (None, Some(h)) => (own_width, h),
        (None, None) => (own_width, own_height),
    };
    let widest = f64::from(columns) * cell_width;
    if w > widest {
        if placing.preserve && asked.1.is_none() {
            h *= widest / w;
        }
        w = widest;
    }
    let count = |pixels: f64, cell: f64, most: u16| -> u16 {
        let cells = (pixels / cell).ceil();
        if cells.is_finite() && cells >= 1.0 {
            cells.min(f64::from(most)) as u16
        } else {
            1
        }
    };
    (
        count(w, cell_width, columns),
        count(h, cell_height, MOST_ROWS),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The header of a PNG of `width` by `height` pixels.
    pub(crate) fn png(width: u32, height: u32) -> Vec<u8> {
        let mut data = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        data.extend(width.to_be_bytes());
        data.extend(height.to_be_bytes());
        data.extend([8, 6, 0, 0, 0]);
        data
    }

    use crate::parser::Parser;
    use crate::terminal::{Options, Snapshot};

    /// A terminal of `cols` by `rows` cells of 10 by 20 pixels, of
    /// `memory` bytes for images, and its parser.
    fn made(cols: u16, rows: u16, memory: usize) -> (Terminal, Parser) {
        let options = Options {
            image_memory: memory,
            ..Options::default()
        };
        let mut terminal = Terminal::new(cols, rows, options);
        terminal.set_cell_size(10, 20);
        (terminal, Parser::new())
    }

    /// OSC 1337 `File=` of `arguments` and `data`, in base64.
    fn file(arguments: &str, data: &[u8]) -> Vec<u8> {
        let mut sequence = format!("\x1b]1337;File={arguments}:").into_bytes();
        sequence.extend(super::super::clipboard::tests_encode(data).bytes());
        sequence.push(0x07);
        sequence
    }

    /// The placements that the view of `terminal` shows: each image's id,
    /// its column, its row, its columns and its rows.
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

    #[test]
    fn an_inline_file_shows_at_the_cursor_and_moves_it_past_the_image() {
        let (mut terminal, mut parser) = made(20, 6, IMAGE_MEMORY);
        parser.advance(&mut terminal, b"ab");
        // 50 by 40 pixels: 5 columns by 2 rows of cells of 10 by 20.
        parser.advance(&mut terminal, &file("inline=1", &png(50, 40)));
        let placed = shown(&mut terminal);
        assert_eq!(placed.len(), 1);
        let (_, column, row, columns, rows) = placed[0];
        assert_eq!((column, row, columns, rows), (2, 0, 5, 2));
        // The cursor on the image's last row, past its last column.
        assert_eq!((terminal.cursor().x, terminal.cursor().y), (7, 1));
        let (ids, bytes) = terminal.kept_images();
        assert_eq!((ids.len(), bytes), (1, png(50, 40).len()));
        // A file to download, another format, or base64 that is not, shows
        // nothing.
        parser.advance(&mut terminal, &file("name=eA==", &png(10, 10)));
        parser.advance(&mut terminal, &file("inline=1", b"BM not an image"));
        parser.advance(&mut terminal, b"\x1b]1337;File=inline=1:!!!\x07");
        assert_eq!(terminal.kept_images().0.len(), 1);
    }

    #[test]
    fn an_image_scrolls_with_its_rows_and_goes_as_they_leave() {
        let (mut terminal, mut parser) = made(20, 4, IMAGE_MEMORY);
        // At the bottom, its rows scroll the screen to make room.
        parser.advance(&mut terminal, b"\r\n\r\n\r\n");
        parser.advance(
            &mut terminal,
            &file("inline=1;width=3;height=2", &png(30, 40)),
        );
        assert_eq!(shown(&mut terminal)[0].2, 2);
        // Output scrolls it up, then out of the view; the view scrolled
        // back shows it again.
        parser.advance(&mut terminal, b"\r\n");
        assert_eq!(shown(&mut terminal)[0].2, 1);
        parser.advance(&mut terminal, b"\r\n\r\n\r\n\r\n");
        assert!(shown(&mut terminal).is_empty());
        assert_eq!(terminal.kept_images().0.len(), 1);
        // A clearing of the scrollback takes its rows, and it goes.
        parser.advance(&mut terminal, b"\x1b[3J");
        shown(&mut terminal);
        assert_eq!(terminal.kept_images(), (Vec::new(), 0));
    }

    /// The rectangle of the image's pixels of the view's placements.
    fn sources(terminal: &mut Terminal) -> Vec<Option<Source>> {
        let mut snapshot = Snapshot::default();
        terminal.snapshot(&mut snapshot);
        snapshot
            .images()
            .iter()
            .map(|placed| placed.source)
            .collect()
    }

    /// A file in parts as iTerm2's `imgcat` sends it: `MultipartFile=` of
    /// `arguments`, the base64 of `data` in parts of 200 characters, and
    /// `FileEnd`.
    fn multipart(arguments: &str, data: &[u8]) -> Vec<u8> {
        let mut sequence = format!("\x1b]1337;MultipartFile={arguments}\x1b\\").into_bytes();
        let encoded = super::super::clipboard::tests_encode(data);
        for part in encoded.as_bytes().chunks(200) {
            sequence.extend(b"\x1b]1337;FilePart=");
            sequence.extend(part);
            sequence.extend(b"\x1b\\");
        }
        sequence.extend(b"\x1b]1337;FileEnd\x1b\\");
        sequence
    }

    #[test]
    fn a_file_in_parts_shows_at_its_end() {
        let (mut terminal, mut parser) = made(20, 6, IMAGE_MEMORY);
        // A header padded past one part.
        let mut data = png(50, 40);
        data.resize(1000, 0);
        let sequence = multipart(&format!("inline=1;size={}", data.len()), &data);
        let end = sequence.len() - b"\x1b]1337;FileEnd\x1b\\".len();
        parser.advance(&mut terminal, &sequence[..end]);
        assert!(shown(&mut terminal).is_empty());
        parser.advance(&mut terminal, &sequence[end..]);
        assert_eq!(shown(&mut terminal), [(ANONYMOUS, 0, 0, 5, 2)]);
        // A part of no start, and an end of none, show nothing.
        parser.advance(
            &mut terminal,
            b"\x1b]1337;FilePart=AAAA\x1b\\\x1b]1337;FileEnd\x1b\\",
        );
        assert_eq!(shown(&mut terminal).len(), 1);
        // Past the memory, the parts are dropped.
        let (mut terminal, mut parser) = made(20, 6, 2 * LEAST_CHARGE);
        let mut data = png(50, 40);
        data.resize(4 * LEAST_CHARGE, 0);
        parser.advance(&mut terminal, &multipart("inline=1", &data));
        assert!(shown(&mut terminal).is_empty());
    }

    #[test]
    fn an_image_taller_than_the_screen_starts_up_in_the_scrollback() {
        let (mut terminal, mut parser) = made(20, 6, IMAGE_MEMORY);
        parser.advance(&mut terminal, b"$ imgcat\r\n");
        // 30 by 200 pixels: 3 columns by 10 rows, of a screen of 6.
        parser.advance(&mut terminal, &file("inline=1", &png(30, 200)));
        let placed = shown(&mut terminal);
        assert_eq!(placed.len(), 1);
        let (_, column, row, columns, rows) = placed[0];
        assert_eq!((column, row, columns, rows), (0, -4, 3, 10));
        assert_eq!(sources(&mut terminal), [None]);
        // The cursor on the image's last row, the screen's.
        assert_eq!((terminal.cursor().x, terminal.cursor().y), (3, 5));
    }

    #[test]
    fn an_image_taller_than_the_alternate_screen_loses_its_top() {
        let (mut terminal, mut parser) = made(20, 6, IMAGE_MEMORY);
        parser.advance(&mut terminal, b"\x1b[?1049h\r\n");
        parser.advance(&mut terminal, &file("inline=1", &png(30, 200)));
        let placed = shown(&mut terminal);
        assert_eq!(placed.len(), 1);
        let (_, column, row, columns, rows) = placed[0];
        // Four of its ten rows scrolled off a screen of no scrollback.
        assert_eq!((column, row, columns, rows), (0, 0, 3, 6));
        assert_eq!(
            sources(&mut terminal),
            [Some(Source {
                x: 0,
                y: 80,
                width: 30,
                height: 120,
            })]
        );
    }

    #[test]
    fn an_image_taller_than_a_region_from_the_first_row_starts_up_in_the_scrollback() {
        // A status line on the last row, as a package manager's: the rows
        // that leave the region above it go into the scrollback, the
        // image's top with them.
        let (mut terminal, mut parser) = made(20, 6, IMAGE_MEMORY);
        parser.advance(&mut terminal, b"\x1b[6;1Hstatus\x1b[1;5r\x1b[5;1H");
        parser.advance(&mut terminal, &file("inline=1", &png(30, 200)));
        let placed = shown(&mut terminal);
        assert_eq!(placed.len(), 1);
        let (_, column, row, columns, rows) = placed[0];
        assert_eq!((column, row, columns, rows), (0, -5, 3, 10));
        assert_eq!(sources(&mut terminal), [None]);
        assert_eq!(terminal.cursor().y, 4);
        assert_eq!(terminal.row_text(5).trim_end(), "status");
        // The alternate screen's region of the same rows shows none of the
        // rows that leave it: the image loses its top.
        let (mut terminal, mut parser) = made(20, 6, IMAGE_MEMORY);
        parser.advance(&mut terminal, b"\x1b[?1049h\x1b[1;5r\x1b[5;1H");
        parser.advance(&mut terminal, &file("inline=1", &png(30, 200)));
        let (_, column, row, columns, rows) = shown(&mut terminal)[0];
        assert_eq!((column, row, columns, rows), (0, 0, 3, 5));
        assert_eq!(
            sources(&mut terminal),
            [Some(Source {
                x: 0,
                y: 100,
                width: 30,
                height: 100,
            })]
        );
    }

    #[test]
    fn an_image_in_a_scroll_region_scrolls_the_region_alone() {
        // Below the region, the last row stops the cursor: the image starts
        // at the cursor, over no row above it.
        let (mut terminal, mut parser) = made(20, 10, IMAGE_MEMORY);
        parser.advance(&mut terminal, b"\x1b[1;4r\x1b[10;1H");
        parser.advance(&mut terminal, &file("inline=1", &png(30, 60)));
        assert_eq!(shown(&mut terminal)[0].2, 9);
        // At the region's bottom, the region scrolls under the image.
        let (mut terminal, mut parser) = made(20, 10, IMAGE_MEMORY);
        parser.advance(&mut terminal, b"\x1b[1;4r\x1b[4;1H");
        parser.advance(&mut terminal, &file("inline=1", &png(30, 60)));
        assert_eq!(shown(&mut terminal)[0].2, 1);
        assert_eq!(terminal.cursor().y, 3);
        // Taller than the region, its top lost above the region's.
        let (mut terminal, mut parser) = made(20, 10, IMAGE_MEMORY);
        parser.advance(&mut terminal, b"\x1b[4;7r\x1b[7;1H");
        parser.advance(&mut terminal, &file("inline=1", &png(30, 120)));
        let (_, _, row, _, rows) = shown(&mut terminal)[0];
        assert_eq!((row, rows), (3, 4));
        assert_eq!(
            sources(&mut terminal),
            [Some(Source {
                x: 0,
                y: 40,
                width: 30,
                height: 80,
            })]
        );
    }

    #[test]
    fn a_clear_takes_the_screen_s_images_with_its_rows() {
        let (mut terminal, mut parser) = made(20, 6, IMAGE_MEMORY);
        // `clear; imgcat` in a loop: each image, of no text after it, goes
        // to the scrollback with the screen.
        for _ in 0..3 {
            parser.advance(&mut terminal, b"\x1b[H\x1b[2J");
            parser.advance(&mut terminal, &file("inline=1", &png(30, 40)));
            parser.advance(&mut terminal, b"\n");
        }
        let placed = shown(&mut terminal);
        assert_eq!(placed.len(), 1);
        assert_eq!(placed[0].2, 0);
        // Of ED 3 too, the others go with the scrollback.
        parser.advance(&mut terminal, b"\x1b[H\x1b[2J\x1b[3J");
        assert!(shown(&mut terminal).is_empty());
        // A selective erase, in place, takes the screen's images.
        parser.advance(&mut terminal, &file("inline=1", &png(30, 40)));
        assert_eq!(shown(&mut terminal).len(), 1);
        parser.advance(&mut terminal, b"\x1b[?2J");
        assert!(shown(&mut terminal).is_empty());
    }

    #[test]
    fn the_alternate_screen_s_images_go_as_it_is_left() {
        let (mut terminal, mut parser) = made(20, 6, IMAGE_MEMORY);
        parser.advance(&mut terminal, b"\x1b[?1049h");
        parser.advance(&mut terminal, &file("inline=1", &png(20, 20)));
        assert_eq!(shown(&mut terminal).len(), 1);
        parser.advance(&mut terminal, b"\x1b[?1049l");
        assert!(shown(&mut terminal).is_empty());
        assert_eq!(terminal.kept_images().0.len(), 0);
        // The primary's stay on the screen that it shows again.
        parser.advance(&mut terminal, &file("inline=1", &png(20, 20)));
        parser.advance(&mut terminal, b"\x1b[?1049h");
        assert!(shown(&mut terminal).is_empty());
        parser.advance(&mut terminal, b"\x1b[?1049l");
        assert_eq!(shown(&mut terminal).len(), 1);
    }

    #[test]
    fn the_images_stay_within_their_memory_and_their_pixels() {
        let image = png(10, 10);
        // Room for two, each of the least charge: the third takes the
        // first's place.
        let (mut terminal, mut parser) = made(20, 6, LEAST_CHARGE * 2);
        for _ in 0..3 {
            parser.advance(&mut terminal, &file("inline=1", &image));
        }
        let (ids, bytes) = terminal.kept_images();
        assert_eq!((ids.len(), bytes), (2, image.len() * 2));
        assert_eq!(shown(&mut terminal).len(), 2);
        // An image of too many pixels, and a terminal of no memory for
        // images, keep nothing.
        let (mut terminal, mut parser) = made(20, 6, IMAGE_MEMORY);
        parser.advance(&mut terminal, &file("inline=1", &png(10_000, 10_000)));
        assert_eq!(terminal.kept_images().0.len(), 0);
        let (mut terminal, mut parser) = made(20, 6, 0);
        parser.advance(&mut terminal, &file("inline=1", &png(10, 10)));
        assert_eq!(terminal.kept_images().0.len(), 0);
    }

    #[test]
    fn the_images_are_bounded_in_number_and_the_oldest_go_quickly() {
        let (mut terminal, _) = made(20, 6, IMAGE_MEMORY);
        let started = std::time::Instant::now();
        for _ in 0..MOST_IMAGES + 1000 {
            let kept = terminal.keep_image(None, (ImageFormat::Rgb, 1, 1), vec![0; 3], true);
            assert!(kept.is_some());
        }
        let (ids, bytes) = terminal.kept_images();
        assert_eq!((ids.len(), bytes), (MOST_IMAGES, MOST_IMAGES * 3));
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
        // Each counts the least charge against the memory.
        let (mut terminal, _) = made(20, 6, 8 * LEAST_CHARGE);
        for _ in 0..20 {
            terminal.keep_image(None, (ImageFormat::Rgb, 1, 1), vec![0; 3], true);
        }
        assert_eq!(terminal.kept_images().0.len(), 8);
        // A placed image goes after those of none.
        let (mut terminal, mut parser) = made(20, 6, 2 * LEAST_CHARGE);
        parser.advance(&mut terminal, &file("inline=1", &png(10, 10)));
        let placed = terminal.kept_images().0[0];
        terminal.keep_image(None, (ImageFormat::Rgb, 1, 1), vec![0; 3], true);
        terminal.keep_image(None, (ImageFormat::Rgb, 1, 1), vec![0; 3], true);
        assert!(terminal.kept_images().0.contains(&placed));
    }

    #[test]
    fn an_anonymous_image_never_takes_a_program_s_id() {
        let (mut terminal, _) = made(20, 6, IMAGE_MEMORY);
        let program =
            terminal.keep_image(Some(ANONYMOUS), (ImageFormat::Rgb, 1, 1), vec![0; 3], true);
        let anonymous = terminal.keep_image(None, (ImageFormat::Rgb, 1, 1), vec![0; 3], true);
        assert_eq!(program, Some(ANONYMOUS));
        assert_eq!(anonymous, Some(ANONYMOUS + 1));
        assert_eq!(terminal.kept_images().0.len(), 2);
    }

    #[test]
    fn base64_skips_line_breaks_and_refuses_other_bytes() {
        assert_eq!(base64(b"Zm9v\nYmFy"), Some(b"foobar".to_vec()));
        assert_eq!(base64(b"Zm8="), Some(b"fo".to_vec()));
        assert_eq!(base64(b"Zm9v!"), None);
    }

    #[test]
    fn an_image_s_header_tells_its_format_and_its_size() {
        assert_eq!(
            dimensions(&png(640, 480)),
            Some((ImageFormat::Png, 640, 480))
        );
        let mut gif = b"GIF89a".to_vec();
        gif.extend(320_u16.to_le_bytes());
        gif.extend(200_u16.to_le_bytes());
        assert_eq!(dimensions(&gif), Some((ImageFormat::Gif, 320, 200)));
        // A JPEG's frame after an APP0 segment.
        let mut jpeg = vec![0xff, 0xd8, 0xff, 0xe0, 0x00, 0x04, 0x00, 0x00];
        jpeg.extend([0xff, 0xc0, 0x00, 0x11, 0x08]);
        jpeg.extend(600_u16.to_be_bytes());
        jpeg.extend(800_u16.to_be_bytes());
        assert_eq!(dimensions(&jpeg), Some((ImageFormat::Jpeg, 800, 600)));
        // A TIFF of either byte order, as `chafa` sends one: a directory of
        // a SHORT width and a LONG length.
        let mut tiff = b"II*\0\x08\0\0\0\x02\0".to_vec();
        tiff.extend([0x00, 0x01, 3, 0, 1, 0, 0, 0, 0x40, 0x01, 0, 0]);
        tiff.extend([0x01, 0x01, 4, 0, 1, 0, 0, 0, 0xc8, 0, 0, 0]);
        assert_eq!(dimensions(&tiff), Some((ImageFormat::Tiff, 320, 200)));
        let mut big = b"MM\0*\0\0\0\x08\0\x02".to_vec();
        big.extend([0x01, 0x00, 0, 3, 0, 0, 0, 1, 0x01, 0x40, 0, 0]);
        big.extend([0x01, 0x01, 0, 4, 0, 0, 0, 1, 0, 0, 0, 0xc8]);
        assert_eq!(dimensions(&big), Some((ImageFormat::Tiff, 320, 200)));
        // A BMP, top-down of a negative height.
        let mut bmp = b"BM".to_vec();
        bmp.extend([0; 16]);
        bmp.extend(40_i32.to_le_bytes());
        bmp.extend((-30_i32).to_le_bytes());
        assert_eq!(dimensions(&bmp), Some((ImageFormat::Bmp, 40, 30)));
        // Another format, a header cut short, and nothing.
        assert_eq!(dimensions(b"BM\0\0"), None);
        assert_eq!(dimensions(b"II*\0\xff\xff\0\0"), None);
        assert_eq!(dimensions(&png(1, 1)[..18]), None);
        assert_eq!(dimensions(&[0xff, 0xd8, 0xff]), None);
        assert_eq!(dimensions(b""), None);
    }

    #[test]
    fn an_image_takes_the_cells_of_its_size_or_of_one_side_and_its_proportions() {
        let screen = (80, 24);
        let cell = (10, 20);
        let of = |width, height, preserve| Placing {
            width,
            height,
            preserve,
            ..Placing::default()
        };
        // Its own: 200 by 100 pixels, 20 columns by 5 rows.
        assert_eq!(
            cells(&of(Side::Auto, Side::Auto, true), (200, 100), cell, screen),
            (20, 5)
        );
        // A width of cells, its height of its proportions.
        assert_eq!(
            cells(
                &of(Side::Cells(10), Side::Auto, true),
                (200, 100),
                cell,
                screen
            ),
            (10, 3)
        );
        // Pixels, a share of the screen, and both sides of no proportions.
        assert_eq!(
            cells(
                &of(Side::Pixels(55), Side::Pixels(41), false),
                (200, 100),
                cell,
                screen
            ),
            (6, 3)
        );
        assert_eq!(
            cells(
                &of(Side::Percent(50), Side::Auto, true),
                (200, 100),
                cell,
                screen
            ),
            (40, 10)
        );
        // Wider than the screen, the screen's width, its proportions kept.
        assert_eq!(
            cells(&of(Side::Auto, Side::Auto, true), (1600, 400), cell, screen),
            (80, 10)
        );
        // One cell at least.
        assert_eq!(
            cells(&of(Side::Auto, Side::Auto, true), (1, 1), cell, screen),
            (1, 1)
        );
    }
}
