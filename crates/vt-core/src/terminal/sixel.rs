//! Sixel graphics, as DEC's terminals drew them and xterm draws them: a DCS
//! string of the final `q` whose bytes draw an image six rows at a time,
//! decoded into pixels of RGBA as it streams
//! (<https://vt100.net/docs/vt3xx-gp/chapter14.html>).
//!
//! Its parameters, `P1 ; P2 ; P3 q`: the first an aspect ratio, which
//! xterm leaves out, as programs mean square pixels; the second whether
//! the pixels that no sixel draws within the raster's size take the color
//! of register 0, of 0 or 2, or show what is under them, of 1; the third
//! the grid's size, which no display of today has a use for.
//!
//! Its data: `"Pan;Pad;Ph;Pv`, the raster's attributes, the pixels' aspect
//! ratio and the image's size; `#Pc`, the register that sixels draw in,
//! and `#Pc;Pu;Px;Py;Pz`, which also gives it its color, of HLS (1) or RGB
//! (2) in percents; `!Pn`, the next sixel `Pn` times; `$`, back to the
//! band's first column; `-`, to the next band's; and a byte from `?` to
//! `~`, a column of six pixels, of its bits less `?`'s, the lowest the top.

use super::images::ImageFormat;
use super::{Params, Terminal};
use crate::parser::StringEnd;

/// The widest and the tallest that a sixel image is, in pixels: one past
/// either is refused whole.
pub(super) const MOST_SIDE: u32 = 4096;

/// The colors' registers of a sixel image. A register's number past them
/// wraps, as DEC's terminals and xterm wrap it.
pub(super) const REGISTERS: usize = 1024;

/// The most that a side of a pixel's aspect ratio is, of the other's, as
/// xterm bounds it.
const MOST_ASPECT: u32 = 10;

/// The register that sixels draw in until a string selects one, xterm's.
const FIRST_REGISTER: usize = 3;

/// The most numbers that a command takes.
const MOST_NUMBERS: usize = 5;

/// The VT340's colors of its sixteen registers, in percents of red, green
/// and blue, as xterm gives them.
const VT340: [[u32; 3]; 16] = [
    [0, 0, 0],
    [20, 20, 80],
    [80, 13, 13],
    [20, 80, 20],
    [80, 20, 80],
    [20, 80, 80],
    [80, 80, 20],
    [53, 53, 53],
    [26, 26, 26],
    [33, 33, 60],
    [60, 26, 26],
    [33, 60, 33],
    [60, 33, 60],
    [33, 60, 60],
    [60, 60, 33],
    [80, 80, 80],
];

/// The colors of the registers, red, green and blue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Registers(Box<[[u8; 3]; REGISTERS]>);

impl Default for Registers {
    /// The VT340's sixteen colors, and black past them.
    fn default() -> Self {
        let mut colors = Box::new([[0; 3]; REGISTERS]);
        for (color, &[red, green, blue]) in colors.iter_mut().zip(&VT340) {
            *color = [percent(red), percent(green), percent(blue)];
        }
        Self(colors)
    }
}

/// An image of sixels decoded: its width and its height in pixels, and its
/// pixels of RGBA, row by row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Picture {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) pixels: Vec<u8>,
}

/// What the digits that come go to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Command {
    /// None: sixels, and the commands of no number.
    Sixels,
    /// `!`, the times that the next sixel draws.
    Repeat,
    /// `#`, a register, and its color.
    Color,
    /// `"`, the raster's attributes.
    Raster,
}

/// An image of sixels as it streams.
#[derive(Debug)]
pub(super) struct Decoder {
    registers: Registers,
    /// The color that sixels draw in, its register's.
    color: [u8; 4],
    /// Whether the pixels that no sixel draws within the raster's size show
    /// what is under them, rather than take the background.
    transparent: bool,
    /// The color of the pixels that no sixel draws within the raster's
    /// size, register 0's as the first sixel came, of an image that has
    /// begun and is not transparent.
    background: Option<[u8; 4]>,
    /// Whether a sixel came, which sets the pixels' aspect ratio for good.
    begun: bool,
    /// A pixel's width and height, in the image's pixels.
    pixel: (u32, u32),
    /// The raster's width and height, in the image's pixels.
    raster: (u32, u32),
    /// The column of the next sixel, and the top row of its band, in
    /// sixels.
    column: u32,
    band: u32,
    /// The width and the height that the sixels drew, in the image's
    /// pixels.
    drawn: (u32, u32),
    command: Command,
    numbers: [u32; MOST_NUMBERS],
    /// The numbers that the command has, the one under way among them, of
    /// none while it has neither a digit nor a `;`.
    count: usize,
    canvas: Canvas,
    /// The bytes that the image's pixels may take.
    most_bytes: usize,
    /// Whether it passed a limit, which leaves it no picture.
    refused: bool,
}

impl Decoder {
    /// An image of the DCS string's `params`, of `registers`, whose pixels
    /// take `most_bytes` at most.
    pub(super) fn new(params: &Params, registers: Registers, most_bytes: usize) -> Self {
        let mut decoder = Self {
            registers,
            color: [0; 4],
            transparent: params.value(1) == 1,
            background: None,
            begun: false,
            pixel: (1, 1),
            raster: (0, 0),
            column: 0,
            band: 0,
            drawn: (0, 0),
            command: Command::Sixels,
            numbers: [0; MOST_NUMBERS],
            count: 0,
            canvas: Canvas::default(),
            most_bytes,
            refused: false,
        };
        decoder.select(FIRST_REGISTER);
        decoder
    }

    /// Reads the next chunk of the string.
    pub(super) fn put(&mut self, data: &[u8]) {
        for &byte in data {
            if self.refused {
                return;
            }
            match byte {
                b'0'..=b'9' => self.digit(byte - b'0'),
                b';' => self.separator(),
                b'?'..=b'~' => {
                    let times = match self.command {
                        Command::Sixels => 1,
                        Command::Repeat => self.numbers[0].max(1),
                        Command::Color | Command::Raster => {
                            self.end_command();
                            1
                        }
                    };
                    self.command = Command::Sixels;
                    self.sixel(byte - b'?', times);
                }
                b'!' => self.start(Command::Repeat),
                b'#' => self.start(Command::Color),
                b'"' => self.start(Command::Raster),
                b'$' => {
                    self.end_command();
                    self.column = 0;
                }
                b'-' => {
                    self.end_command();
                    self.column = 0;
                    self.band = self.band.saturating_add(6);
                }
                // Spaces and line breaks, which encoders put between the
                // bands, and other controls.
                0x00..=0x20 | 0x7f => {}
                _ => self.end_command(),
            }
        }
    }

    /// The image that the string drew, none of one that passed a limit or
    /// drew no sixel, and the registers, as the string left them.
    pub(super) fn end(mut self) -> (Option<Picture>, Registers) {
        self.end_command();
        let picture = self.picture();
        (picture, self.registers)
    }

    /// The registers, as the string left them, of an image that shows
    /// nothing.
    pub(super) fn into_registers(mut self) -> Registers {
        self.end_command();
        self.registers
    }

    /// The image that the string drew, of the raster's size at least.
    fn picture(&mut self) -> Option<Picture> {
        if self.refused || !self.begun {
            return None;
        }
        let width = self.drawn.0.max(self.raster.0);
        let height = self.drawn.1.max(self.raster.1);
        if width == 0 || height == 0 || !self.canvas.cover(width, height, self.most_bytes) {
            return None;
        }
        if let Some(background) = self.background {
            let (columns, rows) = self.raster;
            for row in 0..rows {
                for pixel in self.canvas.row(row, 0, columns).as_chunks_mut::<4>().0 {
                    if pixel[3] == 0 {
                        *pixel = background;
                    }
                }
            }
        }
        Some(self.canvas.take(width, height))
    }

    /// Starts `command`, after the one under way.
    fn start(&mut self, command: Command) {
        self.end_command();
        self.command = command;
        self.numbers = [0; MOST_NUMBERS];
        self.count = 0;
    }

    /// A digit of the command's number under way; none of no command.
    fn digit(&mut self, digit: u8) {
        if self.command == Command::Sixels {
            return;
        }
        self.count = self.count.max(1);
        if let Some(number) = self.numbers.get_mut(self.count - 1) {
            *number = number.saturating_mul(10).saturating_add(u32::from(digit));
        }
    }

    /// A `;` between the command's numbers.
    fn separator(&mut self) {
        if self.command != Command::Sixels {
            self.count = self.count.max(1).saturating_add(1);
        }
    }

    /// Ends the command under way, which acts if it is a register's or the
    /// raster's.
    fn end_command(&mut self) {
        if self.command == Command::Sixels {
            return;
        }
        let count = self.count.min(MOST_NUMBERS);
        let numbers = self.numbers;
        match std::mem::replace(&mut self.command, Command::Sixels) {
            Command::Sixels | Command::Repeat => {}
            Command::Color => self.color_command(&numbers[..count]),
            Command::Raster => self.raster_command(&numbers[..count]),
        }
    }

    /// `#Pc`, the register that sixels draw in, and `#Pc;Pu;Px;Py;Pz`,
    /// which also gives it its color, of HLS or RGB; a color of another
    /// space is left out.
    fn color_command(&mut self, numbers: &[u32]) {
        let Some(&register) = numbers.first() else {
            return;
        };
        let register = register as usize % REGISTERS;
        if let &[_, space, x, y, z] = numbers {
            let color = match space {
                1 => Some(hls(x, y, z)),
                2 => Some([percent(x), percent(y), percent(z)]),
                _ => None,
            };
            if let Some(color) = color {
                self.registers.0[register] = color;
            }
        }
        self.select(register);
    }

    /// Draws in the color of `register`.
    fn select(&mut self, register: usize) {
        let [red, green, blue] = self.registers.0[register];
        self.color = [red, green, blue, 0xff];
    }

    /// `"Pan;Pad;Ph;Pv`: the pixels' aspect ratio, before the first sixel,
    /// and the raster's size, past the most of which the image is refused.
    fn raster_command(&mut self, numbers: &[u32]) {
        let number = |index: usize| numbers.get(index).copied().unwrap_or(0);
        if !self.begun {
            self.pixel = aspect(number(0).max(1), number(1).max(1));
        }
        let (width, height) = (
            u64::from(number(2)) * u64::from(self.pixel.0),
            u64::from(number(3)) * u64::from(self.pixel.1),
        );
        let most = u64::from(MOST_SIDE);
        let bytes = width * height * 4;
        if width > most || height > most || bytes > self.most_bytes as u64 {
            self.refused = true;
            return;
        }
        self.raster = (width as u32, height as u32);
        if self.begun
            && !self
                .canvas
                .cover(self.raster.0, self.raster.1, self.most_bytes)
        {
            self.refused = true;
        }
    }

    /// The image begins at its first sixel: the background takes register
    /// 0's color, and the canvas the raster's size.
    fn begin(&mut self) {
        self.begun = true;
        if !self.transparent {
            let [red, green, blue] = self.registers.0[0];
            self.background = Some([red, green, blue, 0xff]);
        }
        if !self
            .canvas
            .cover(self.raster.0, self.raster.1, self.most_bytes)
        {
            self.refused = true;
        }
    }

    /// Draws the sixel of `bits` `times` at the cursor, which moves past
    /// them; the image is refused if they pass its most.
    fn sixel(&mut self, bits: u8, times: u32) {
        if !self.begun {
            self.begin();
        }
        let column = self.column;
        self.column = column.saturating_add(times);
        if bits == 0 || self.refused {
            return;
        }
        let (width, height) = self.pixel;
        let left = u64::from(column) * u64::from(width);
        let right = u64::from(self.column) * u64::from(width);
        // The row of the sixel's last bit, its first the band's top row.
        let last = 7 - bits.leading_zeros();
        let bottom = (u64::from(self.band) + u64::from(last) + 1) * u64::from(height);
        let most = u64::from(MOST_SIDE);
        if right > most || bottom > most {
            self.refused = true;
            return;
        }
        let (left, right, bottom) = (left as u32, right as u32, bottom as u32);
        if !self.canvas.cover(right, bottom, self.most_bytes) {
            self.refused = true;
            return;
        }
        let color = self.color;
        self.drawn = (self.drawn.0.max(right), self.drawn.1.max(bottom));
        if (width, height, times) == (1, 1, 1) {
            // A pixel a bit, as nearly every image draws them.
            self.canvas.column(left, self.band, bits, color);
            return;
        }
        for bit in 0..6 {
            if bits & (1 << bit) == 0 {
                continue;
            }
            let top = (self.band + bit) * height;
            for row in top..top + height {
                self.canvas
                    .row(row, left, right)
                    .as_chunks_mut::<4>()
                    .0
                    .fill(color);
            }
        }
    }
}

impl Terminal {
    /// Starts a sixel image of the DCS string's `params`, unless the
    /// terminal keeps no images: of registers of their first colors, or of
    /// the shared ones while mode 1070 is reset.
    pub(super) fn start_sixel(&mut self, params: &Params) {
        self.drop_sixel();
        let limit = self.images.limit();
        if limit == 0 {
            return;
        }
        let registers = if self.private_sixel_registers {
            Registers::default()
        } else {
            self.sixel_registers.take().unwrap_or_default()
        };
        let most = (MOST_SIDE as usize * MOST_SIDE as usize * 4).min(limit);
        self.sixel = Some(Box::new(Decoder::new(params, registers, most)));
    }

    /// Ends the sixel image under way: of a string that ended with ST, the
    /// terminal keeps its picture, within the images' memory.
    pub(super) fn end_sixel(&mut self, end: StringEnd) {
        if end != StringEnd::St {
            self.drop_sixel();
            return;
        }
        let Some(decoder) = self.sixel.take() else {
            return;
        };
        let (picture, registers) = decoder.end();
        self.give_back(registers);
        if let Some(Picture {
            width,
            height,
            pixels,
        }) = picture
        {
            self.keep_image(None, (ImageFormat::Rgba, width, height), pixels, false);
        }
    }

    /// Lets the sixel image under way go, of no picture.
    fn drop_sixel(&mut self) {
        if let Some(decoder) = self.sixel.take() {
            self.give_back(decoder.into_registers());
        }
    }

    /// Keeps `registers` as the shared ones, while mode 1070 is reset.
    fn give_back(&mut self, registers: Registers) {
        if !self.private_sixel_registers {
            self.sixel_registers = Some(registers);
        }
    }
}

/// The pixels that an image draws in, which grow as its sixels need them.
#[derive(Debug, Default)]
struct Canvas {
    /// Pixels of RGBA, `stride` a row, of `rows` rows; those of no sixel
    /// transparent.
    pixels: Vec<u8>,
    stride: u32,
    rows: u32,
}

impl Canvas {
    /// Makes room for `width` by `height` pixels, of `most_bytes` at most;
    /// whether it could.
    fn cover(&mut self, width: u32, height: u32, most_bytes: usize) -> bool {
        if width <= self.stride && height <= self.rows {
            return true;
        }
        let bytes = |stride: u32, rows: u32| u64::from(stride) * u64::from(rows) * 4;
        let (stride, rows) = (width.max(self.stride), height.max(self.rows));
        if bytes(stride, rows) > most_bytes as u64 {
            return false;
        }
        // More room than asked, so that an image that grows a band or a
        // column at a time is not copied at each.
        let grown = |asked: u32, has: u32| {
            if asked > has {
                asked.max(has.saturating_mul(2).min(MOST_SIDE))
            } else {
                has
            }
        };
        let (mut stride, mut rows) = (grown(width, self.stride), grown(height, self.rows));
        if bytes(stride, rows) > most_bytes as u64 {
            (stride, rows) = (width.max(self.stride), height.max(self.rows));
        }
        let length = (bytes(stride, rows)) as usize;
        if stride == self.stride {
            self.pixels.reserve_exact(length - self.pixels.len());
            self.pixels.resize(length, 0);
        } else {
            let mut pixels = Vec::with_capacity(length);
            let (old, new) = (self.stride as usize * 4, stride as usize * 4);
            for row in self.pixels.chunks_exact(old.max(1)) {
                pixels.extend_from_slice(row);
                pixels.resize(pixels.len() + new - old, 0);
            }
            pixels.resize(length, 0);
            self.pixels = pixels;
        }
        (self.stride, self.rows) = (stride, rows);
        true
    }

    /// The pixels of `row` from the column `left` to the column `right`,
    /// which the canvas covers.
    fn row(&mut self, row: u32, left: u32, right: u32) -> &mut [u8] {
        let start = (row as usize * self.stride as usize + left as usize) * 4;
        let end = start + (right - left) as usize * 4;
        &mut self.pixels[start..end]
    }

    /// Sets the pixels of `bits` in `color`, in the column `x` from the row
    /// `top` down, the lowest bit the top's, which the canvas covers.
    fn column(&mut self, x: u32, top: u32, mut bits: u8, color: [u8; 4]) {
        let stride = self.stride as usize * 4;
        let mut at = top as usize * stride + x as usize * 4;
        while bits != 0 {
            if bits & 1 != 0 {
                self.pixels[at..at + 4].copy_from_slice(&color);
            }
            bits >>= 1;
            at += stride;
        }
    }

    /// The pixels of `width` by `height` from the top left, which the
    /// canvas covers.
    fn take(&mut self, width: u32, height: u32) -> Picture {
        let mut pixels = std::mem::take(&mut self.pixels);
        if width != self.stride {
            let (old, new) = (self.stride as usize * 4, width as usize * 4);
            for row in 1..height as usize {
                pixels.copy_within(row * old..row * old + new, row * new);
            }
        }
        pixels.truncate(width as usize * height as usize * 4);
        Picture {
            width,
            height,
            pixels,
        }
    }
}

/// A pixel's width and height in the image's pixels, of the aspect ratio
/// of `vertical` to `horizontal`, in its lowest terms and within
/// [`MOST_ASPECT`], as xterm takes it, of no side 0.
fn aspect(vertical: u32, horizontal: u32) -> (u32, u32) {
    let divisor = gcd(vertical, horizontal);
    let most = u64::from(MOST_ASPECT);
    let (mut vertical, mut horizontal) = (
        u64::from(vertical / divisor),
        u64::from(horizontal / divisor),
    );
    vertical = vertical.min(most * horizontal);
    horizontal = horizontal.min(most * vertical);
    while vertical >= most && horizontal >= most {
        vertical = (vertical + most / 2) / most;
        horizontal = (horizontal + most / 2) / most;
    }
    // Below MOST_ASPECT, of the smallest pixel of their ratio, as the
    // rounding may leave them a divisor.
    let (vertical, horizontal) = (vertical as u32, horizontal as u32);
    let divisor = gcd(vertical, horizontal);
    (horizontal / divisor, vertical / divisor)
}

/// The greatest common divisor of `a` and `b`, which are not both 0.
fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// A color's component of a percent, of 100 at most.
fn percent(value: u32) -> u8 {
    ((value.min(100) * 255 + 50) / 100) as u8
}

/// The color of DEC's hue, lightness and saturation, the hue in degrees of
/// blue at 0, red at 120 and green at 240, the others in percents.
fn hls(hue: u32, lightness: u32, saturation: u32) -> [u8; 3] {
    let lightness = f64::from(lightness.min(100)) / 100.0;
    let saturation = f64::from(saturation.min(100)) / 100.0;
    // The usual hue, of red at 0.
    let hue = (hue % 360 + 240) % 360;
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let sector = f64::from(hue) / 60.0;
    let second = chroma * (1.0 - (sector % 2.0 - 1.0).abs());
    let (red, green, blue) = match hue / 60 {
        0 => (chroma, second, 0.0),
        1 => (second, chroma, 0.0),
        2 => (0.0, chroma, second),
        3 => (0.0, second, chroma),
        4 => (second, 0.0, chroma),
        _ => (chroma, 0.0, second),
    };
    let least = lightness - chroma / 2.0;
    let byte = |value: f64| ((value + least) * 255.0).round().clamp(0.0, 255.0) as u8;
    [byte(red), byte(green), byte(blue)]
}

#[cfg(test)]
mod tests;
