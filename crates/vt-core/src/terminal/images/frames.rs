//! The frames of an animated image, as kitty's graphics protocol has them
//! (<https://sw.kovidgoyal.net/kitty/graphics-protocol/#animation>): each
//! the image's size, made as it comes of some pixels over a color or over
//! another frame, then edited, composed or deleted by its number, which
//! moves as one before it goes.
//!
//! A frame keeps the pixels that differ from what it was made over alone,
//! as an animation's frames differ in few of theirs: a [`Layer`], over
//! another that never changes, whatever becomes of the frame that it was
//! made of. A chain of layers ends within [`DEEPEST`] layers and
//! [`MOST_PAINTED`] times the image's pixels, past which a frame is kept
//! whole, so that any frame reads in a bounded time.
//!
//! The terminal has no timer: [`Terminal::play_images`] moves the running
//! animations that the last snapshot shows on to the frames of a time that
//! the embedder gives, and tells when the next is due.

use std::io::Cursor;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::{Image, ImageFormat, Images, Kept, Placed, charge};
use crate::terminal::Terminal;

/// The milliseconds that a frame shows for where its program tells none.
const GAP: u32 = 40;

/// The most layers under a frame's own.
const DEEPEST: u32 = 64;

/// The most pixels that a frame's layers paint, times the image's.
const MOST_PAINTED: u64 = 4;

/// The pixels alike between two that differ that a run takes in, as
/// another run takes the memory of two.
const JOINED: usize = 2;

/// How late a frame may be for the animation to skip to the one of its
/// time: past it, as of a window that was hidden, the animation goes on
/// from the frame that it was at.
const LATE: Duration = Duration::from_secs(1);

/// The pixels and the runs that the commands on frames and the sixel images
/// go over before the parser stops, for the embedder to hand on what it
/// holds as it parses: a command or an image of a few bytes may take
/// milliseconds.
const MOST_WORK: u64 = 1 << 20;

/// Why a command on frames failed, as the protocol's error tells it.
type Failure = &'static str;

/// Of an image that went as others made room.
const NO_IMAGE: Failure = "ENOENT:no such image";

/// Of a frame that the images' memory has no room for.
const NO_ROOM: Failure = "ENOSPC:the frame does not fit the terminal's memory";

/// Pixels of RGB, or of RGBA with their alpha, row by row.
#[derive(Debug)]
pub(in crate::terminal) struct Pixels {
    pub(in crate::terminal) data: Vec<u8>,
    pub(in crate::terminal) alpha: bool,
}

impl Pixels {
    fn format(&self) -> ImageFormat {
        if self.alpha {
            ImageFormat::Rgba
        } else {
            ImageFormat::Rgb
        }
    }

    /// The pixel numbered `at`, of RGBA.
    fn at(&self, at: usize) -> [u8; 4] {
        if self.alpha {
            let from = at * 4;
            [0, 1, 2, 3].map(|part| self.data[from + part])
        } else {
            let from = at * 3;
            let [red, green, blue] = [0, 1, 2].map(|part| self.data[from + part]);
            [red, green, blue, 255]
        }
    }
}

/// A rectangle of an image's pixels, within the image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::terminal) struct Area {
    pub(in crate::terminal) x: u32,
    pub(in crate::terminal) y: u32,
    pub(in crate::terminal) width: u32,
    pub(in crate::terminal) height: u32,
}

impl Area {
    /// That of a whole image of `size`.
    fn whole((width, height): (u32, u32)) -> Self {
        Self {
            x: 0,
            y: 0,
            width,
            height,
        }
    }

    /// Whether it is within an image of `size`.
    fn is_within(self, (width, height): (u32, u32)) -> bool {
        let end = |from: u32, length: u32| u64::from(from) + u64::from(length);
        end(self.x, self.width) <= u64::from(width) && end(self.y, self.height) <= u64::from(height)
    }

    /// Whether it shares a pixel with `other`.
    fn meets(self, other: Self) -> bool {
        let shared = |from: u32, length: u32, other: u32, others: u32| {
            u64::from(from) < u64::from(other) + u64::from(others)
                && u64::from(other) < u64::from(from) + u64::from(length)
        };
        shared(self.x, self.width, other.x, other.width)
            && shared(self.y, self.height, other.y, other.height)
    }

    /// How many pixels it has.
    fn pixels(self) -> usize {
        self.width as usize * self.height as usize
    }
}

/// What a layer is over.
#[derive(Clone, Debug)]
enum Under {
    Color([u8; 4]),
    Layer(Arc<Layer>),
}

impl Under {
    /// The runs that reading it walks.
    fn walked(&self) -> u64 {
        match self {
            Self::Color(_) => 0,
            Self::Layer(layer) => layer.walked,
        }
    }
}

/// The pixels of a frame that differ from those of what is under it.
#[derive(Debug)]
struct Layer {
    /// Its number, of its animation's alone.
    id: u64,
    under: Under,
    /// Its runs of pixels, along the image's rows, one after another: how
    /// many to leave as they are under it, then how many it paints.
    runs: Box<[(u32, u32)]>,
    /// The pixels that it paints, of RGBA, or of RGB where all are opaque.
    pixels: Box<[u8]>,
    alpha: bool,
    /// The layers under it.
    deep: u32,
    /// The pixels that it paints, and those under it.
    painted: u64,
    /// Its runs, and those under it.
    walked: u64,
}

impl Layer {
    /// The bytes that it takes, of what an image counts at least, so that
    /// frames alike do not come without end.
    fn bytes(&self) -> usize {
        charge(self.pixels.len() + std::mem::size_of_val(&*self.runs))
    }

    /// The pixels of `area` of the frame of an image `width` pixels wide,
    /// of RGBA.
    fn read(&self, width: u32, area: Area) -> Vec<u8> {
        let mut layers = vec![self];
        let mut color = [0; 4];
        while let Some(layer) = layers.last() {
            match &layer.under {
                Under::Layer(under) => layers.push(under),
                Under::Color(under) => {
                    color = *under;
                    break;
                }
            }
        }
        let mut canvas = color.repeat(area.pixels());
        for layer in layers.into_iter().rev() {
            layer.paint(width, area, &mut canvas);
        }
        canvas
    }

    /// Paints its pixels of `area`, of an image `width` pixels wide, on
    /// `canvas`, the RGBA of the area alone.
    fn paint(&self, width: u32, area: Area, canvas: &mut [u8]) {
        let (width, left, top) = (width as usize, area.x as usize, area.y as usize);
        let (columns, rows) = (area.width as usize, area.height as usize);
        let depth = if self.alpha { 4 } else { 3 };
        // Where the run is, in the image's pixels and in the layer's.
        let (mut at, mut from) = (0, 0);
        for &(skipped, painted) in &self.runs {
            at += skipped as usize;
            let end = at + painted as usize;
            if at >= (top + rows) * width {
                return;
            }
            let first = (at / width).max(top);
            for row in first..end.div_ceil(width).min(top + rows) {
                // The run's pixels of the row, within the area.
                let start = at.max(row * width + left);
                let stop = end.min(row * width + left + columns);
                if start >= stop {
                    continue;
                }
                let source = &self.pixels[(from + start - at) * depth..][..(stop - start) * depth];
                let place = (row - top) * columns + (start - row * width - left);
                let target = &mut canvas[place * 4..][..(stop - start) * 4];
                if self.alpha {
                    target.copy_from_slice(source);
                } else {
                    for (target, source) in target
                        .as_chunks_mut::<4>()
                        .0
                        .iter_mut()
                        .zip(source.as_chunks::<3>().0)
                    {
                        target[..3].copy_from_slice(source);
                        target[3] = 255;
                    }
                }
            }
            from += painted as usize;
            at = end;
        }
    }
}

/// `over` over `under`, each of RGBA whose colors their alpha has not
/// multiplied.
fn blend(over: [u8; 4], under: [u8; 4]) -> [u8; 4] {
    let (above, below) = (u32::from(over[3]), u32::from(under[3]));
    if above == 255 {
        return over;
    }
    if above == 0 {
        return under;
    }
    // Each one's share, of 255 by 255.
    let (above, below) = (above * 255, below * (255 - above));
    let whole = above + below;
    let mixed = |part: usize| {
        let sum = u32::from(over[part]) * above + u32::from(under[part]) * below;
        // A mean of two bytes, rounded.
        ((sum + whole / 2) / whole) as u8
    };
    [mixed(0), mixed(1), mixed(2), ((whole + 127) / 255) as u8]
}

/// The runs of a layer as its pixels come, in their order.
#[derive(Default)]
struct Painter {
    runs: Vec<(u32, u32)>,
    pixels: Vec<u8>,
    alpha: bool,
    /// The pixel after the last run.
    end: usize,
}

impl Painter {
    /// Paints `pixels`, of RGBA, from the image's pixel numbered `at`,
    /// which the runs before end at or before.
    fn add(&mut self, at: usize, pixels: &[u8]) {
        let count = pixels.len() / 4;
        // An image has fewer pixels than a `u32` holds.
        match self.runs.last_mut() {
            Some((_, painted)) if at == self.end => *painted += count as u32,
            _ => self.runs.push(((at - self.end) as u32, count as u32)),
        }
        self.end = at + count;
        self.alpha |= pixels
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel[3] != 255);
        self.pixels.extend_from_slice(pixels);
    }

    /// Paints what `row`, some pixels of a row of RGBA from the image's
    /// pixel numbered `at`, has unlike `under`, those that it is over.
    fn add_row(&mut self, at: usize, row: &[u8], under: &[u8]) {
        let is_unlike = |x: usize| row[x * 4..][..4] != under[x * 4..][..4];
        let width = row.len() / 4;
        let mut x = 0;
        while x < width {
            if !is_unlike(x) {
                x += 1;
                continue;
            }
            // To the last that differs within a few of another.
            let (from, mut end) = (x, x + 1);
            while x < width && x <= end + JOINED {
                if is_unlike(x) {
                    end = x + 1;
                }
                x += 1;
            }
            self.add(at + from, &row[from * 4..end * 4]);
            x = end;
        }
    }

    /// The layer numbered `id` of them, over `under`.
    fn layer(self, id: u64, under: Under) -> Layer {
        let painted = (self.pixels.len() / 4) as u64;
        let (deep, below) = match &under {
            Under::Color(_) => (0, 0),
            Under::Layer(under) => (under.deep + 1, under.painted),
        };
        let walked = under.walked() + self.runs.len() as u64;
        let pixels = if self.alpha {
            self.pixels
        } else {
            let opaque = self.pixels.as_chunks::<4>().0.iter();
            opaque
                .flat_map(|pixel| [pixel[0], pixel[1], pixel[2]])
                .collect()
        };
        Layer {
            id,
            under,
            runs: self.runs.into(),
            pixels: pixels.into(),
            alpha: self.alpha,
            deep,
            painted: below + painted,
            walked,
        }
    }
}

/// The layer numbered `id` of a frame of an image of `size`: `pixels` at
/// `area`, whose part past the image's edges goes, over `under`, blended or
/// in place of what is there; whole, over nothing, where its chain would be
/// too long.
fn layer(
    id: u64,
    size: (u32, u32),
    under: Under,
    (area, pixels): (Area, &Pixels),
    blends: bool,
) -> Layer {
    let width = size.0 as usize;
    let shown = Area {
        width: area.width.min(size.0.saturating_sub(area.x)),
        height: area.height.min(size.1.saturating_sub(area.y)),
        ..area
    };
    let below = match &under {
        Under::Color(color) => color.repeat(shown.pixels()),
        Under::Layer(layer) => layer.read(size.0, shown),
    };
    let mut painter = Painter::default();
    let columns = shown.width as usize;
    let mut row = vec![0; columns * 4];
    for y in 0..shown.height as usize {
        let under = &below[y * columns * 4..][..columns * 4];
        for (x, place) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let over = pixels.at(y * area.width as usize + x);
            let pixel = if blends {
                blend(over, under.as_chunks().0[x])
            } else {
                over
            };
            *place = pixel;
        }
        let at = (shown.y as usize + y) * width + shown.x as usize;
        painter.add_row(at, &row, under);
    }
    let layer = painter.layer(id, under);
    let all = u64::from(size.0) * u64::from(size.1);
    let is_long = layer.deep > DEEPEST || layer.painted > MOST_PAINTED * all;
    let covers = layer.pixels.len() as u64 == all * if layer.alpha { 4 } else { 3 };
    if covers || !matches!(layer.under, Under::Layer(_)) || !is_long {
        // One that paints every pixel is over nothing.
        return if covers {
            Layer {
                under: Under::Color([0; 4]),
                deep: 0,
                painted: all,
                walked: layer.runs.len() as u64,
                ..layer
            }
        } else {
            layer
        };
    }
    let canvas = layer.read(size.0, Area::whole(size));
    let nothing = [0; 4].repeat(width);
    let mut painter = Painter::default();
    for (y, row) in canvas.chunks_exact(width * 4).enumerate() {
        painter.add_row(y * width, row, &nothing);
    }
    painter.layer(id, Under::Color([0; 4]))
}

/// A frame: how many milliseconds it shows for, 0 of one that never shows
/// as the animation runs, and its pixels, or none of the first alone of an
/// image that no program gave another: the image's own bytes.
#[derive(Debug)]
struct Frame {
    gap: u32,
    layer: Option<Arc<Layer>>,
}

/// Whether an animation moves on by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum State {
    /// It stays at its frame.
    #[default]
    Stopped,
    /// It waits at the last frame for others to come.
    Loading,
    /// It starts again after the last frame.
    Running,
}

/// An image's frames, and how they play.
#[derive(Debug)]
pub(super) struct Animation {
    /// The first, the image as it was transmitted, then the others.
    frames: Vec<Frame>,
    /// The place of the frame that shows.
    current: usize,
    state: State,
    /// How many times to play them, 0 of no end, and how many times they
    /// played.
    loops: u32,
    played: u32,
    /// When the current frame came, as the embedder's time told it.
    since: Option<Instant>,
    /// Whether it stays at its frame until another comes, or more loops.
    waits: bool,
    /// Whether the last snapshot shows the image.
    shows: bool,
    /// The layer whose frame the image's bytes are, of none another's.
    drawn: Option<u64>,
    /// The bytes that its layers take, and the number of the last.
    bytes: usize,
    last: u64,
}

impl Animation {
    /// That of an image of one frame, which has no gap yet.
    fn new() -> Self {
        Self {
            frames: vec![Frame {
                gap: 0,
                layer: None,
            }],
            current: 0,
            state: State::Stopped,
            loops: 0,
            played: 0,
            since: None,
            waits: false,
            shows: false,
            drawn: None,
            bytes: 0,
            last: 0,
        }
    }

    /// The bytes that it takes of an image of `pixels`, of none where the
    /// image's own bytes are its only frame: its layers', and those of the
    /// frame that shows, whole.
    pub(super) fn bytes(&self, pixels: u64) -> Option<usize> {
        // An image's pixels are few enough.
        (self.bytes > 0).then_some(self.bytes + pixels as usize * 4)
    }

    /// The layer of the frame numbered `number`, from 1.
    fn layer(&self, number: u32) -> Option<&Arc<Layer>> {
        let at = (number as usize).checked_sub(1)?;
        self.frames.get(at)?.layer.as_ref()
    }

    /// Lets `layer` go, and those under it that nothing else is over.
    fn let_go(&mut self, layer: Option<Arc<Layer>>) {
        let mut next = layer;
        while let Some(layer) = next.take().and_then(Arc::into_inner) {
            self.bytes -= layer.bytes();
            if let Under::Layer(under) = layer.under {
                next = Some(under);
            }
        }
    }

    /// Deletes the frame at `at`, one of several: the same shows on, or the
    /// one that takes its place.
    fn delete(&mut self, at: usize) {
        let frame = self.frames.remove(at);
        self.let_go(frame.layer);
        if at == self.current {
            // Another, for its whole time.
            self.since = None;
        }
        if at < self.current || self.current == self.frames.len() {
            self.current -= 1;
        }
    }

    /// Moves on to the next frame of a gap, if there is one, over the last
    /// one to the first as it runs; whether it did.
    fn step(&mut self) -> bool {
        let mut at = self.current;
        loop {
            at += 1;
            if at == self.frames.len() {
                if self.state == State::Loading {
                    return false;
                }
                self.played = self.played.saturating_add(1);
                if self.is_over() {
                    return false;
                }
                at = 0;
            }
            if self.frames[at].gap > 0 {
                self.current = at;
                return true;
            }
        }
    }

    /// Whether it played as many times as it was to.
    fn is_over(&self) -> bool {
        self.loops > 0 && self.played >= self.loops
    }

    /// Moves on to the frame of `now`: when the next is due, or none of an
    /// animation that stays at its frame until something else changes.
    fn play(&mut self, now: Instant) -> Option<Instant> {
        if !self.shows || self.state == State::Stopped {
            return None;
        }
        let mut since = *self.since.get_or_insert(now);
        // Of no other frame to show, it stays at its own.
        let mut others = self.frames.iter().enumerate();
        if self.is_over() || !others.any(|(at, frame)| at != self.current && frame.gap > 0) {
            self.waits = true;
            return None;
        }
        loop {
            let gap = Duration::from_millis(self.frames[self.current].gap.into());
            let due = since + gap;
            if due > now {
                return Some(due);
            }
            let stays = !self.step();
            let waited = std::mem::replace(&mut self.waits, stays);
            if stays {
                return None;
            }
            // Of its time, so that a frame that the display shows a little
            // late takes nothing from the next.
            since = if waited || now - due > LATE { now } else { due };
            self.since = Some(since);
        }
    }
}

/// How a program controls an animation, 0 of what it leaves.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::terminal) struct Controls {
    /// 1 to stop it, 2 to run it as its frames load, 3 to run it.
    pub(in crate::terminal) state: u32,
    /// 1 to play it without end, or one more than the times to.
    pub(in crate::terminal) loops: u32,
    /// The number of the frame to show.
    pub(in crate::terminal) current: u32,
    /// The number of a frame, and its gap, negative of none.
    pub(in crate::terminal) frame: u32,
    pub(in crate::terminal) gap: i32,
}

/// A frame that a program sends.
#[derive(Clone, Copy, Debug)]
pub(in crate::terminal) struct Sent {
    /// The number of the frame to edit, or that of another after the last.
    pub(in crate::terminal) number: u32,
    /// The number of the frame that a new one is made over, 0 of a color.
    pub(in crate::terminal) over: u32,
    pub(in crate::terminal) color: [u8; 4],
    /// Where its pixels are.
    pub(in crate::terminal) area: Area,
    /// Whether they blend with those under them.
    pub(in crate::terminal) blends: bool,
    /// Its gap, 0 of what it has, or the default, negative of none.
    pub(in crate::terminal) gap: i32,
}

/// Pixels to compose from a frame onto another.
#[derive(Clone, Copy, Debug)]
pub(in crate::terminal) struct Composed {
    /// The numbers of the two, and the area of each, of one size.
    pub(in crate::terminal) from: (u32, Area),
    pub(in crate::terminal) onto: (u32, Area),
    pub(in crate::terminal) blends: bool,
}

/// The gap that a program tells as `gap`, but 0.
fn told_gap(gap: i32) -> u32 {
    gap.max(0).unsigned_abs()
}

/// The pixels of `image`'s bytes, or why they are none.
fn image_pixels(image: &Image) -> Result<Pixels, Failure> {
    let alpha = match image.format {
        ImageFormat::Rgba => true,
        ImageFormat::Rgb => false,
        ImageFormat::Png => {
            return png_pixels(&image.data, (image.width, image.height));
        }
        _ => return Err("EINVAL:the image is of a format that has no frames"),
    };
    Ok(Pixels {
        data: image.data.to_vec(),
        alpha,
    })
}

/// The pixels of the PNG `data`, whose header tells `size`, of eight bits
/// each part.
pub(in crate::terminal) fn png_pixels(data: &[u8], size: (u32, u32)) -> Result<Pixels, Failure> {
    let read = || {
        let mut decoder = png::Decoder::new(Cursor::new(data));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info().ok()?;
        let mut data = vec![0; reader.output_buffer_size()?];
        let shown = reader.next_frame(&mut data).ok()?;
        if (shown.width, shown.height) != size {
            return None;
        }
        data.truncate(shown.buffer_size());
        let grays = |depth: usize| {
            let pixels = data.chunks_exact(depth);
            pixels
                .flat_map(|pixel| [[pixel[0]; 3].as_slice(), &pixel[1..]].concat())
                .collect()
        };
        Some(match shown.color_type {
            png::ColorType::Rgb => Pixels { data, alpha: false },
            png::ColorType::Rgba => Pixels { data, alpha: true },
            png::ColorType::Grayscale => Pixels {
                data: grays(1),
                alpha: false,
            },
            png::ColorType::GrayscaleAlpha => Pixels {
                data: grays(2),
                alpha: true,
            },
            // Expanded to its colors.
            png::ColorType::Indexed => return None,
        })
    };
    read().ok_or("EINVAL:the PNG does not decode")
}

impl Images {
    /// Counts `work`, the pixels and the runs that a command, or an image of
    /// sixels, goes over.
    pub(in crate::terminal) fn work(&mut self, work: u64) {
        self.worked += work;
    }

    /// Whether those since the parser last stopped for it went over
    /// [`MOST_WORK`].
    pub(in crate::terminal) fn is_worn(&self) -> bool {
        self.worked >= MOST_WORK
    }

    /// Counts anew, once the parser stopped for it.
    pub(in crate::terminal) fn rest(&mut self) {
        if self.is_worn() {
            self.worked = 0;
        }
    }

    /// Changes the kept image `id` as `change` does, its bytes counted
    /// anew; whether it is kept.
    fn change(&mut self, id: u32, change: impl FnOnce(&mut Kept)) -> bool {
        let Some(kept) = self.kept.get_mut(&id) else {
            return false;
        };
        let (before, still) = (kept.bytes(), kept.animation.is_none());
        change(kept);
        let after = kept.bytes();
        self.animated += usize::from(still && kept.animation.is_some());
        self.bytes = self.bytes - before + after;
        self.charged = self.charged - charge(before) + charge(after);
        true
    }
}

impl Terminal {
    /// The size in pixels of the kept image `id`.
    pub(in crate::terminal) fn image_size(&self, id: u32) -> Option<(u32, u32)> {
        let image = &self.images.kept.get(&id)?.image;
        Some((image.width, image.height))
    }

    /// The number of the frame that a program's `number` tells to edit, of
    /// the kept image `id`: that of a new one, after the last, of 0 or of
    /// none that is there; 0 of no image.
    pub(in crate::terminal) fn frame_number(&self, id: u32, number: u32) -> u32 {
        let Some(kept) = self.images.kept.get(&id) else {
            return 0;
        };
        let frames = kept.animation.as_ref().map_or(1, |it| it.frames.len());
        // The memory holds fewer than a `u32` does.
        let next = frames as u32 + 1;
        if number == 0 { next } else { number.min(next) }
    }

    /// What fails of `sent` on the kept image `id`, whatever its pixels.
    pub(in crate::terminal) fn check_frame(&self, id: u32, sent: &Sent) -> Result<(), Failure> {
        let image = &self.images.kept.get(&id).ok_or(NO_IMAGE)?.image;
        if sent.area.width > image.width || sent.area.height > image.height {
            return Err("EINVAL:the frame is larger than its image");
        }
        let next = self.frame_number(id, 0);
        if sent.number == next && sent.over >= next {
            return Err("EINVAL:no such frame to make another over");
        }
        Ok(())
    }

    /// Adds the frame `sent` to the kept image `id`, of `pixels`, or edits
    /// the one of its number.
    pub(in crate::terminal) fn send_frame(
        &mut self,
        id: u32,
        sent: Sent,
        pixels: &Pixels,
    ) -> Result<(), Failure> {
        self.check_frame(id, &sent)?;
        let is_new = sent.number == self.frame_number(id, 0);
        self.make_layers(id)?;
        let animation = self.animation(id)?;
        let over = if is_new { sent.over } else { sent.number };
        let under = match animation.layer(over) {
            Some(layer) => Under::Layer(Arc::clone(layer)),
            None => Under::Color(sent.color),
        };
        let gap = (sent.gap != 0).then(|| told_gap(sent.gap));
        self.add_layer(id, sent.number, under, (sent.area, pixels), sent.blends)?;
        self.images.change(id, |kept| {
            let Some(animation) = &mut kept.animation else {
                return;
            };
            if let Some(frame) = animation.frames.get_mut(sent.number as usize - 1) {
                frame.gap = gap.unwrap_or(if is_new { GAP } else { frame.gap });
            }
        });
        Ok(())
    }

    /// Composes the pixels of a frame of the kept image `id` onto another,
    /// or onto others of its own, as `composed` tells.
    pub(in crate::terminal) fn compose_frames(
        &mut self,
        id: u32,
        composed: Composed,
    ) -> Result<(), Failure> {
        let image = &self.images.kept.get(&id).ok_or(NO_IMAGE)?.image;
        let size = (image.width, image.height);
        let ((from, area), (onto, place)) = (composed.from, composed.onto);
        let next = self.frame_number(id, 0);
        if from == 0 || from >= next {
            return Err("ENOENT:no such frame to compose from");
        }
        if onto == 0 || onto >= next {
            return Err("ENOENT:no such frame to compose onto");
        }
        if !area.is_within(size) || !place.is_within(size) {
            return Err("EINVAL:the rectangle is past the image's edges");
        }
        if from == onto && area.meets(place) {
            return Err("EINVAL:the rectangles of one frame overlap");
        }
        self.make_layers(id)?;
        let animation = self.animation(id)?;
        let layer = |number| animation.layer(number).ok_or(NO_IMAGE);
        let from = layer(from)?;
        let walked = from.walked;
        let pixels = Pixels {
            data: from.read(size.0, area),
            alpha: true,
        };
        let under = Under::Layer(Arc::clone(layer(onto)?));
        self.images.work(walked);
        self.add_layer(id, onto, under, (place, &pixels), composed.blends)
    }

    /// Controls the animation of the kept image `id` as `controls` tells; a
    /// frame that is not there leaves the others as they are.
    pub(in crate::terminal) fn control_animation(&mut self, id: u32, controls: Controls) {
        self.images.change(id, |kept| {
            let animation = kept
                .animation
                .get_or_insert_with(|| Box::new(Animation::new()));
            let place = |number: u32| (number as usize).checked_sub(1);
            if controls.gap != 0
                && let Some(at) = place(controls.frame)
                && let Some(frame) = animation.frames.get_mut(at)
            {
                frame.gap = told_gap(controls.gap);
            }
            if let Some(at) = place(controls.current)
                && at < animation.frames.len()
                && at != animation.current
            {
                animation.current = at;
                animation.since = None;
            }
            let state = match controls.state {
                1 => State::Stopped,
                2 => State::Loading,
                3 => State::Running,
                _ => animation.state,
            };
            if state == State::Stopped {
                animation.played = 0;
            } else if animation.state == State::Stopped {
                animation.since = None;
            }
            animation.state = state;
            if let Some(loops) = controls.loops.checked_sub(1) {
                animation.loops = loops;
            }
        });
    }

    /// Deletes the frame numbered `number` of the kept image `id`, the
    /// first of 0, the last of one past it; of an image of one alone, the
    /// image where `free` tells, and nothing otherwise.
    pub(in crate::terminal) fn delete_frame(&mut self, id: u32, number: u32, free: bool) {
        let frames = self.frame_number(id, 0).saturating_sub(1);
        if frames <= 1 {
            if free {
                self.drop_image(id);
            }
            return;
        }
        self.images.change(id, |kept| {
            if let Some(animation) = &mut kept.animation {
                animation.delete(number.clamp(1, frames) as usize - 1);
            }
        });
    }

    /// Moves the running animations on to their frames of `now`, those that
    /// the last snapshot shows, and tells when the first of the next ones is
    /// due: the embedder takes a snapshot then, after another call, which
    /// carries the frame. Of none, nothing moves until the program or the
    /// view changes something; the snapshot after a change is followed by
    /// another call.
    ///
    /// A frame that comes late takes nothing from the next one's time, and
    /// one whose time went by whole is skipped; past a second, as of a
    /// window that was hidden, the animation goes on from where it was.
    ///
    /// ```
    /// use std::time::{Duration, Instant};
    ///
    /// use lokyr_vt_core::terminal::{Options, Snapshot, Terminal};
    ///
    /// let mut terminal = Terminal::new(20, 4, Options::default());
    /// // A red pixel for 100 ms, then a green one for 50, without end.
    /// terminal.feed(b"\x1b_Ga=T,i=1,f=24,s=1,v=1;/wAA\x1b\\");
    /// terminal.feed(b"\x1b_Ga=f,i=1,f=24,s=1,v=1,z=50;AP8A\x1b\\");
    /// terminal.feed(b"\x1b_Ga=a,i=1,r=1,z=100,s=3\x1b\\");
    /// let mut snapshot = Snapshot::default();
    /// terminal.snapshot(&mut snapshot);
    /// assert_eq!(snapshot.images()[0].image.data[..3], [255, 0, 0]);
    /// let start = Instant::now();
    /// let due = terminal.play_images(start).unwrap();
    /// assert_eq!(due - start, Duration::from_millis(100));
    /// let next = terminal.play_images(due).unwrap();
    /// assert_eq!(next - due, Duration::from_millis(50));
    /// terminal.snapshot(&mut snapshot);
    /// assert_eq!(snapshot.images()[0].image.data[..3], [0, 255, 0]);
    /// ```
    pub fn play_images(&mut self, now: Instant) -> Option<Instant> {
        if self.images.animated == 0 {
            return None;
        }
        let animations = self
            .images
            .kept
            .values_mut()
            .filter_map(|kept| kept.animation.as_mut());
        animations.filter_map(|it| it.play(now)).min()
    }

    /// Gives `placed`, the placements that the view shows, the current
    /// frames of the animated images, and marks those that show.
    pub(super) fn show_frames(&mut self, placed: &mut [Placed]) {
        if self.images.animated == 0 {
            return;
        }
        for kept in self.images.kept.values_mut() {
            if let Some(animation) = &mut kept.animation {
                animation.shows = false;
            }
        }
        for placed in placed {
            if let Some(kept) = self.images.kept.get_mut(&placed.image.id) {
                kept.draw_frame();
                placed.image = Arc::clone(&kept.image);
            }
        }
    }

    /// The animation of the kept image `id`.
    fn animation(&self, id: u32) -> Result<&Animation, Failure> {
        let kept = self.images.kept.get(&id).ok_or(NO_IMAGE)?;
        kept.animation.as_deref().ok_or(NO_IMAGE)
    }

    /// Makes the first frame of the kept image `id` of its bytes, where it
    /// has none yet.
    fn make_layers(&mut self, id: u32) -> Result<(), Failure> {
        let kept = self.images.kept.get(&id).ok_or(NO_IMAGE)?;
        if kept.animation.as_ref().is_some_and(|it| it.bytes > 0) {
            return Ok(());
        }
        let image = Arc::clone(&kept.image);
        // Before the pixels are made: the frame that shows, whole, and what
        // an earlier command found of them.
        if kept.frameless || image.pixels() * 4 > self.images.limit as u64 {
            return Err(NO_ROOM);
        }
        self.images.work(image.pixels());
        let pixels = image_pixels(&image)?;
        let size = (image.width, image.height);
        let first = (Area::whole(size), &pixels);
        let made = layer(1, size, Under::Color([0; 4]), first, false);
        let bytes = made.bytes() + image.pixels() as usize * 4;
        if !self.make_frame_room(id, bytes) {
            if bytes > self.images.limit
                && let Some(kept) = self.images.kept.get_mut(&id)
            {
                kept.frameless = true;
            }
            return Err(NO_ROOM);
        }
        let done = self.images.change(id, |kept| {
            // Its pixels in place of a file's bytes, which nothing counts
            // from here on.
            if image.format == ImageFormat::Png {
                kept.image = Arc::new(Image {
                    format: pixels.format(),
                    data: pixels.data.into(),
                    ..*image
                });
            }
            let animation = kept
                .animation
                .get_or_insert_with(|| Box::new(Animation::new()));
            animation.drawn = Some(made.id);
            animation.last = made.id;
            animation.bytes = made.bytes();
            animation.frames[0].layer = Some(Arc::new(made));
        });
        if done { Ok(()) } else { Err(NO_IMAGE) }
    }

    /// Puts `pixels` over `under` as the frame `number` of the kept image
    /// `id`, in place of the one of that number, or after the last.
    fn add_layer(
        &mut self,
        id: u32,
        number: u32,
        under: Under,
        pixels: (Area, &Pixels),
        blends: bool,
    ) -> Result<(), Failure> {
        let kept = self.images.kept.get(&id).ok_or(NO_IMAGE)?;
        let size = (kept.image.width, kept.image.height);
        let walked = under.walked();
        let made = layer(self.animation(id)?.last + 1, size, under, pixels, blends);
        let bytes = kept.bytes() + made.bytes();
        // Those of the frame that it is over, its own, and the image's of
        // one kept whole.
        let is_whole = walked > 0 && made.deep == 0;
        let whole = if is_whole { kept.image.pixels() } else { 0 };
        let sent = pixels.0.pixels() as u64;
        self.images.work(walked + sent + whole);
        if !self.make_frame_room(id, bytes) {
            return Err(NO_ROOM);
        }
        let done = self.images.change(id, |kept| {
            let Some(animation) = &mut kept.animation else {
                return;
            };
            animation.last = made.id;
            animation.bytes += made.bytes();
            let layer = Some(Arc::new(made));
            let at = number as usize - 1;
            if let Some(frame) = animation.frames.get_mut(at) {
                let old = std::mem::replace(&mut frame.layer, layer);
                animation.let_go(old);
            } else {
                animation.frames.push(Frame { gap: GAP, layer });
            }
        });
        if done { Ok(()) } else { Err(NO_IMAGE) }
    }

    /// Lets as many of the oldest images go, but `id`, as it needs to take
    /// `bytes` in all: whether it can, none gone otherwise.
    fn make_frame_room(&mut self, id: u32, bytes: usize) -> bool {
        if bytes > self.images.limit {
            return false;
        }
        loop {
            let own = self.images.kept.get(&id).map(|kept| charge(kept.bytes()));
            let Some(own) = own else {
                return false;
            };
            if self.images.charged - own + charge(bytes) <= self.images.limit {
                return true;
            }
            if !self.drop_oldest_image(Some(id)) {
                return false;
            }
        }
    }
}

impl Kept {
    /// The bytes that it takes: its image's, or its frames', but those that
    /// pad it.
    pub(super) fn bytes(&self) -> usize {
        self.animation
            .as_ref()
            .and_then(|animation| animation.bytes(self.image.pixels()))
            .unwrap_or(self.image.data.len() - self.padding)
    }

    /// Marks its animation, if it has one, as one that shows, and makes its
    /// image the current frame's, where it is another's.
    fn draw_frame(&mut self) {
        let Some(animation) = &mut self.animation else {
            return;
        };
        animation.shows = true;
        let Some(layer) = &animation.frames[animation.current].layer else {
            return;
        };
        if animation.drawn == Some(layer.id) {
            return;
        }
        let (width, whole) = (
            self.image.width,
            Area::whole((self.image.width, self.image.height)),
        );
        let is_next =
            matches!(&layer.under, Under::Layer(under) if animation.drawn == Some(under.id));
        let data = if is_next && self.image.format == ImageFormat::Rgba {
            // Over the pixels of the frame before, which are there.
            let mut data = Arc::clone(&self.image.data);
            layer.paint(width, whole, Arc::make_mut(&mut data));
            data
        } else {
            Arc::from(layer.read(width, whole))
        };
        animation.drawn = Some(layer.id);
        self.image = Arc::new(Image {
            id: self.image.id,
            format: ImageFormat::Rgba,
            width,
            height: self.image.height,
            data,
        });
    }
}

#[cfg(test)]
mod tests;
