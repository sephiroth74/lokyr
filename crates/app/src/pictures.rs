//! Pictures in the terminal that runs a command: whether it shows them, and
//! of which protocol, as its own replies tell, and each written to it.
//!
//! - kitty's graphics protocol:
//!   <https://sw.kovidgoyal.net/kitty/graphics-protocol/>;
//! - sixel: <https://vt100.net/docs/vt3xx-gp/chapter14.html>.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{self, Write};
use std::time::Duration;

use base64::Engine as _;
use lokyr_text_core::sample::Sample;

/// What asks a terminal about itself, the cursor's place saved first, as
/// [`FORGET`] takes back what one that knows no such question may print of
/// it: its text's color and its background's, the size of a cell in pixels,
/// whether it takes kitty's graphics, unless it is a `multiplexer`, and its
/// attributes, last, as every terminal replies to them.
fn question(multiplexer: bool) -> String {
    let kitty = if multiplexer {
        ""
    } else {
        "\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\"
    };
    format!("\x1b7\x1b]10;?\x1b\\\x1b]11;?\x1b\\\x1b[16t{kitty}\x1b[c")
}

/// Whether the command runs in tmux or in screen, as the variables of the
/// environment that `variable` gives tell: neither shows a picture through
/// kitty's graphics, and tmux takes the question for its pane's title. Over
/// ssh the terminal's type alone tells.
fn in_multiplexer(variable: impl Fn(&str) -> Option<String>) -> bool {
    variable("TMUX").is_some_and(|tmux| !tmux.is_empty())
        || variable("TERM")
            .is_some_and(|term| term.starts_with("tmux") || term.starts_with("screen"))
}

/// Whether the terminal takes control sequences, as its type in the
/// environment that `variable` gives tells: one of no type, or `dumb`, as
/// an editor's, shows them as text and replies to none.
fn takes_sequences(variable: impl Fn(&str) -> Option<String>) -> bool {
    variable("TERM").is_some_and(|term| !term.is_empty() && term != "dumb")
}

/// The cursor back where the question began, and its line's end erased.
const FORGET: &str = "\x1b8\x1b[K";

/// How long a terminal has to reply, one at the end of a slow ssh too.
const WITHIN: Duration = Duration::from_secs(1);

/// The largest cell that a terminal is believed to have, in pixels a side.
const MOST_CELL: u32 = 512;

/// How a terminal takes a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Protocol {
    /// kitty's graphics protocol.
    Kitty,
    /// Sixel.
    Sixel,
}

/// A terminal that shows pictures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Screen {
    protocol: Protocol,
    /// The size of a cell, in pixels.
    pub(crate) cell: (u32, u32),
    /// The color of its text.
    pub(crate) foreground: [u8; 3],
    /// The color behind it.
    background: [u8; 3],
}

/// What the terminal told of itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Told {
    /// It shows pictures.
    Shows(Screen),
    /// It shows none, or tells too little to draw one; or the command runs
    /// in none.
    Text,
    /// The user interrupted the command meanwhile.
    Interrupted,
}

/// Asks the terminal that runs the command whether it shows pictures.
pub(crate) fn ask() -> Told {
    if !takes_sequences(|name| std::env::var(name).ok()) {
        return Told::Text;
    }
    let question = question(in_multiplexer(|name| std::env::var(name).ok()));
    let whole = |bytes: &[u8]| Replies::of(bytes).whole;
    let Some(replies) = lokyr_pty::ask_terminal(&question, WITHIN, whole) else {
        return Told::Text;
    };
    let mut out = io::stdout();
    let _ = out.write_all(FORGET.as_bytes()).and_then(|()| out.flush());
    if replies.contains(&lokyr_pty::INTERRUPT) {
        return Told::Interrupted;
    }
    Replies::of(&replies)
        .screen()
        .map_or(Told::Text, Told::Shows)
}

/// The replies to a [`question`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Replies {
    kitty: bool,
    sixel: bool,
    cell: Option<(u32, u32)>,
    foreground: Option<[u8; 3]>,
    background: Option<[u8; 3]>,
    /// Whether the last of them came, the attributes'.
    whole: bool,
}

impl Replies {
    /// The replies that `bytes` hold, whatever comes among them.
    fn of(bytes: &[u8]) -> Self {
        let mut replies = Self::default();
        let mut rest = bytes;
        while let Some(at) = rest.iter().position(|&byte| byte == 0x1b) {
            rest = &rest[at + 1..];
            match rest.first() {
                Some(b'[') => {
                    let body = &rest[1..];
                    let Some(end) = body.iter().position(|byte| (0x40..=0x7e).contains(byte))
                    else {
                        break;
                    };
                    replies.control(&body[..end], body[end]);
                    rest = &body[end + 1..];
                }
                Some(&kind @ (b']' | b'_')) => {
                    let body = &rest[1..];
                    let Some(end) = body.iter().position(|&byte| byte == 0x07 || byte == 0x1b)
                    else {
                        break;
                    };
                    let text = std::str::from_utf8(&body[..end]).unwrap_or_default();
                    if kind == b'_' {
                        replies.kitty |= text
                            .strip_prefix('G')
                            .and_then(|text| text.split_once(';'))
                            .is_some_and(|(keys, end)| {
                                keys.split(',').any(|key| key == "i=31") && end == "OK"
                            });
                    } else if let Some(color) = text.strip_prefix("10;") {
                        replies.foreground = color_of(color);
                    } else if let Some(color) = text.strip_prefix("11;") {
                        replies.background = color_of(color);
                    }
                    rest = &body[end..];
                }
                _ => {}
            }
        }
        replies
    }

    /// The reply CSI `params` `end`.
    fn control(&mut self, params: &[u8], end: u8) {
        let params = std::str::from_utf8(params).unwrap_or_default();
        match (end, params.strip_prefix('?')) {
            // The attributes: the terminal's class, then what it has, of
            // which 4 is sixel.
            (b'c', Some(params)) => {
                self.whole = true;
                self.sixel = params.split(';').skip(1).any(|param| param == "4");
            }
            (b't', None) => {
                let numbers: Vec<Option<u32>> =
                    params.split(';').map(|param| param.parse().ok()).collect();
                if let [Some(6), Some(height), Some(width)] = numbers[..] {
                    self.cell = Some((width, height));
                }
            }
            _ => {}
        }
    }

    /// The terminal that they tell, if it shows pictures and told all that
    /// drawing one takes.
    fn screen(self) -> Option<Screen> {
        let protocol = match (self.kitty, self.sixel) {
            (true, _) => Protocol::Kitty,
            (false, true) => Protocol::Sixel,
            (false, false) => return None,
        };
        let cell = self.cell.filter(|(width, height)| {
            (1..=MOST_CELL).contains(width) && (1..=MOST_CELL).contains(height)
        })?;
        Some(Screen {
            protocol,
            cell,
            foreground: self.foreground?,
            background: self.background?,
        })
    }
}

/// The color that a terminal writes as `rgb:` and three parts of one to four
/// hexadecimal digits each, as X11 does, or as `rgba:` and four.
fn color_of(text: &str) -> Option<[u8; 3]> {
    let parts = text
        .strip_prefix("rgb:")
        .or_else(|| text.strip_prefix("rgba:"))?;
    let mut color = [0; 3];
    let mut parts = parts.split('/');
    for own in &mut color {
        let part = parts.next().filter(|part| (1..=4).contains(&part.len()))?;
        let most = (1_u32 << (4 * part.len())) - 1;
        let value = u32::from_str_radix(part, 16).ok()?;
        *own = u8::try_from((value * 255 + most / 2) / most).ok()?;
    }
    Some(color)
}

impl Screen {
    /// Writes `sample` at the cursor's place, `rows` rows high, and leaves
    /// the cursor at the start of the row under it: the rows are made first,
    /// so that nothing scrolls between the picture and the text beside it.
    pub(crate) fn show(
        &self,
        before: &str,
        sample: Option<&Sample>,
        rows: u16,
        out: &mut dyn Write,
    ) -> io::Result<()> {
        let under = "\n".repeat(usize::from(rows));
        let Some(sample) = sample else {
            return writeln!(out, "{before}");
        };
        write!(out, "{under}\x1b[{rows}A{before}\x1b7")?;
        match self.protocol {
            Protocol::Kitty => kitty(sample, out)?,
            Protocol::Sixel => out.write_all(sixel(sample, self.background).as_bytes())?,
        }
        write!(out, "\x1b8{under}")
    }
}

/// Writes `sample` in kitty's graphics protocol, as a PNG at the cursor, in
/// its own size, which moves no cursor and has the terminal reply nothing.
fn kitty(sample: &Sample, out: &mut dyn Write) -> io::Result<()> {
    /// The most bytes of a chunk, as the protocol has it.
    const CHUNK: usize = 4096;
    let encoded = base64::engine::general_purpose::STANDARD.encode(png_of(sample)?);
    let mut chunks = encoded.as_bytes().chunks(CHUNK).peekable();
    let mut keys = "a=T,f=100,q=2,C=1,";
    while let Some(chunk) = chunks.next() {
        write!(out, "\x1b_G{keys}m={};", u8::from(chunks.peek().is_some()))?;
        out.write_all(chunk)?;
        out.write_all(b"\x1b\\")?;
        keys = "";
    }
    Ok(())
}

/// `sample` as a PNG: of a byte a pixel where it is of one color, as most
/// text is, a palette of that color at each of its coverages.
fn png_of(sample: &Sample) -> io::Result<Vec<u8>> {
    let inked = || sample.pixels.iter().filter(|pixel| pixel[3] > 0);
    let color = inked()
        .next()
        .map_or([0; 3], |pixel| [pixel[0], pixel[1], pixel[2]]);
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, sample.width, sample.height);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Balanced);
    let coverages: Vec<u8>;
    let data = if inked().all(|pixel| pixel[..3] == color) {
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_palette(color.repeat(256));
        encoder.set_trns((0..=255).collect::<Vec<u8>>());
        coverages = sample.pixels.iter().map(|pixel| pixel[3]).collect();
        &coverages
    } else {
        encoder.set_color(png::ColorType::Rgba);
        sample.pixels.as_flattened()
    };
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(data))
        .map_err(io::Error::other)?;
    Ok(png)
}

/// `sample` in sixel, over `background`, which its edges fade into: what it
/// leaves clear stays as the terminal has it.
fn sixel(sample: &Sample, background: [u8; 3]) -> String {
    /// The most colors, those that most terminals have registers for.
    const MOST: usize = 256;
    let width = sample.width as usize;
    // Each pixel's color in hundredths, as sixel has them, in steps of a
    // few, or of a fifth where those are too many colors.
    let colors = |step: u32| -> Vec<Option<[u32; 3]>> {
        sample
            .pixels
            .iter()
            .map(|pixel| {
                let alpha = u32::from(pixel[3]);
                let part = |index: usize| {
                    let over = u32::from(pixel[index]) * alpha
                        + u32::from(background[index]) * (255 - alpha);
                    let hundredths = (over * 100 + 255 * 255 / 2) / (255 * 255);
                    ((hundredths + step / 2) / step * step).min(100)
                };
                (alpha >= 8).then(|| [part(0), part(1), part(2)])
            })
            .collect()
    };
    let palette = |pixels: &[Option<[u32; 3]>]| -> BTreeMap<[u32; 3], usize> {
        let mut palette = BTreeMap::new();
        for color in pixels.iter().flatten() {
            let next = palette.len();
            palette.entry(*color).or_insert(next);
        }
        palette
    };
    let mut pixels = colors(4);
    let mut registers = palette(&pixels);
    if registers.len() > MOST {
        pixels = colors(20);
        registers = palette(&pixels);
    }

    let mut out = format!("\x1bP0;1;0q\"1;1;{};{}", sample.width, sample.height);
    for ([red, green, blue], register) in &registers {
        let _ = write!(out, "#{register};2;{red};{green};{blue}");
    }
    for (at, band) in pixels.chunks(6 * width).enumerate() {
        if at > 0 {
            out.push('-');
        }
        // Each color's sixels, a bit a row from the top.
        let mut bands: BTreeMap<usize, Vec<u8>> = BTreeMap::new();
        for (at, color) in band.iter().enumerate() {
            if let Some(color) = color {
                bands
                    .entry(registers[color])
                    .or_insert_with(|| vec![0; width])[at % width] |= 1 << (at / width);
            }
        }
        for (register, sixels) in bands {
            let _ = write!(out, "#{register}");
            let ink = sixels.iter().rposition(|&sixel| sixel != 0);
            for run in sixels[..ink.map_or(0, |last| last + 1)].chunk_by(|a, b| a == b) {
                let character = char::from(b'?' + run[0]);
                if run.len() > 3 {
                    let _ = write!(out, "!{}{character}", run.len());
                } else {
                    out.extend(std::iter::repeat_n(character, run.len()));
                }
            }
            out.push('$');
        }
    }
    out.push_str("\x1b\\");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use lokyr_vt_core::parser::Parser;
    use lokyr_vt_core::terminal::{ImageFormat, Options, Placed, Snapshot, Terminal};

    /// A terminal of 20 columns and 6 rows, of cells of 4 by 8 pixels.
    fn terminal() -> Terminal {
        let mut terminal = Terminal::new(20, 6, Options::default());
        terminal.set_cell_size(4, 8);
        terminal
    }

    fn print(terminal: &mut Terminal, text: &[u8]) {
        Parser::new().advance(terminal, text);
    }

    fn placed(terminal: &mut Terminal) -> Vec<Placed> {
        let mut snapshot = Snapshot::default();
        terminal.snapshot(&mut snapshot);
        snapshot.images().to_vec()
    }

    /// The rows of the screen, without the spaces at their ends.
    fn rows(terminal: &Terminal) -> Vec<String> {
        (0..6)
            .map(|y| terminal.row_text(y).trim_end().to_owned())
            .collect()
    }

    /// A sample of `width` by `height` pixels, each as `pixel` tells of its
    /// column and its row.
    fn sample(width: u32, height: u32, pixel: impl Fn(u32, u32) -> [u8; 4]) -> Sample {
        Sample {
            width,
            height,
            pixels: (0..height)
                .flat_map(|y| (0..width).map(move |x| (x, y)))
                .map(|(x, y)| pixel(x, y))
                .collect(),
        }
    }

    /// The PNG's size and its pixels, red, green, blue and alpha, and how
    /// many bytes each takes in the file.
    fn decoded(png: &[u8]) -> ((u32, u32), Vec<u8>, usize) {
        let mut decoder = png::Decoder::new(io::Cursor::new(png));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
        let mut reader = decoder.read_info().unwrap();
        let bytes = reader.info().bytes_per_pixel();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut pixels).unwrap();
        assert_eq!(info.color_type, png::ColorType::Rgba);
        ((info.width, info.height), pixels, bytes)
    }

    #[test]
    fn lokyr_s_own_terminal_tells_that_it_shows_pictures() {
        let mut terminal = terminal();
        print(&mut terminal, b"$ ");
        print(&mut terminal, question(false).as_bytes());
        let replies = Replies::of(&terminal.take_replies());
        assert!(replies.whole && replies.sixel);
        assert_eq!(
            replies.screen(),
            Some(Screen {
                protocol: Protocol::Kitty,
                cell: (4, 8),
                foreground: [229, 229, 229],
                background: [0, 0, 0],
            })
        );
        // The question shows nothing, nor does it keep a picture; what one
        // that knows it not prints goes.
        print(&mut terminal, b"Gi=31;AAAA");
        print(&mut terminal, FORGET.as_bytes());
        assert_eq!(rows(&terminal)[0], "$");
        assert_eq!(terminal.cursor().x, 2);
        assert_eq!(terminal.kept_images(), (Vec::new(), 0));
    }

    #[test]
    fn a_multiplexer_is_asked_nothing_that_it_takes_for_a_title() {
        assert!(!question(true).contains("\x1b_"));
        let mut terminal = terminal();
        print(&mut terminal, question(true).as_bytes());
        let screen = Replies::of(&terminal.take_replies()).screen().unwrap();
        assert_eq!(screen.protocol, Protocol::Sixel);

        let multiplexer = |variables: &[(&str, &str)]| {
            in_multiplexer(|name| {
                let found = variables.iter().find(|(own, _)| *own == name);
                found.map(|(_, value)| (*value).to_owned())
            })
        };
        assert!(multiplexer(&[("TMUX", "/tmp/tmux-501/default,1,0")]));
        assert!(multiplexer(&[("TERM", "tmux-256color")]));
        assert!(multiplexer(&[("TERM", "screen")]));
        assert!(!multiplexer(&[("TERM", "xterm-256color"), ("TMUX", "")]));
        assert!(!multiplexer(&[]));
    }

    /// A terminal's replies, all of them.
    const WHOLE: &str = "\x1b]10;rgb:ffff/8080/0000\x07\x1b]11;rgb:00/11/22\x1b\\\
                         \x1b[6;31;17t\x1b_Gi=31;OK\x1b\\\x1b[?62;4;22c";

    #[test]
    fn the_replies_are_read_among_whatever_else_comes() {
        let told = Replies {
            kitty: true,
            sixel: true,
            cell: Some((17, 31)),
            foreground: Some([255, 128, 0]),
            background: Some([0, 17, 34]),
            whole: true,
        };
        assert_eq!(Replies::of(WHOLE.as_bytes()), told);
        // Keys typed meanwhile, an arrow's and a letter of two bytes among
        // them, and another report.
        let noisy = WHOLE
            .replace("\x1b]", "x\x1b[A\x1b]")
            .replace("\x1b_", "è\x1b[4;800;600t\x1bOA\x1b_");
        assert_eq!(Replies::of(noisy.as_bytes()), told);
        // Cut anywhere, they are not whole, and tell nothing wrong.
        for end in 0..WHOLE.len() {
            let cut = Replies::of(&WHOLE.as_bytes()[..end]);
            assert!(!cut.whole && !cut.sixel, "{end}");
            for (part, whole) in [
                (cut.foreground, told.foreground),
                (cut.background, told.background),
            ] {
                assert!(part.is_none() || part == whole, "{end}");
            }
            assert!(cut.cell.is_none() || cut.cell == told.cell, "{end}");
        }
    }

    #[test]
    fn a_picture_s_protocol_is_the_one_that_the_replies_tell() {
        let protocol = |from: &str, to: &str| {
            Replies::of(WHOLE.replace(from, to).as_bytes())
                .screen()
                .map(|screen| screen.protocol)
        };
        assert_eq!(protocol("", ""), Some(Protocol::Kitty));
        assert_eq!(protocol(";4;", ";"), Some(Protocol::Kitty));
        // Without kitty's graphics, refused, of another picture's answer or
        // of none, sixel.
        for (from, to) in [
            ("i=31;OK", "i=31;EINVAL:no"),
            ("i=31;OK", "i=3;OK"),
            ("\x1b_Gi=31;OK\x1b\\", ""),
        ] {
            assert_eq!(protocol(from, to), Some(Protocol::Sixel), "{to}");
            let neither = WHOLE.replace(from, to).replace("62;4;22", "4;62;14;44");
            let replies = Replies::of(neither.as_bytes());
            assert!(replies.whole && !replies.sixel, "{to}");
            assert_eq!(replies.screen(), None, "{to}");
        }
        // Several keys, in any order, are of the same picture.
        assert_eq!(protocol("i=31;OK", "p=1,i=31;OK").unwrap(), Protocol::Kitty);
    }

    #[test]
    fn a_terminal_that_tells_too_little_shows_no_picture() {
        let screen = |from: &str, to: &str| {
            let replies = WHOLE.replace(from, to);
            assert_ne!(replies, WHOLE);
            Replies::of(replies.as_bytes()).screen()
        };
        assert_eq!(screen("\x1b[6;31;17t", ""), None);
        assert_eq!(screen("6;31;17t", "6;0;17t"), None);
        assert_eq!(screen("6;31;17t", "6;31;0t"), None);
        assert_eq!(screen("6;31;17t", "6;513;17t"), None);
        assert_eq!(screen("6;31;17t", "6;31;513t"), None);
        assert_eq!(screen("6;31;17t", "6;31t"), None);
        assert_eq!(screen("6;31;17t", "6;512;512t").unwrap().cell, (512, 512));
        assert_eq!(screen("\x1b]10;rgb:", "\x1b]10;"), None);
        assert_eq!(screen("\x1b]11;rgb:", "\x1b]12;rgb:"), None);
    }

    #[test]
    fn a_color_is_read_of_one_to_four_digits_a_part() {
        assert_eq!(color_of("rgb:f/8/0"), Some([255, 136, 0]));
        assert_eq!(color_of("rgb:ff/80/01"), Some([255, 128, 1]));
        assert_eq!(color_of("rgb:fff/800/000"), Some([255, 128, 0]));
        assert_eq!(color_of("rgb:ffff/8000/0101"), Some([255, 128, 1]));
        assert_eq!(color_of("rgba:ff/80/01/80"), Some([255, 128, 1]));
        for wrong in [
            "#ff8001",
            "rgb:ff/80",
            "rgb:fffff/0/0",
            "rgb://",
            "rgb:g/0/0",
            "",
        ] {
            assert_eq!(color_of(wrong), None, "{wrong}");
        }
    }

    /// The screens of both protocols, of a cell of 4 by 8 pixels and of a
    /// background, which shows through a half-covered pixel.
    fn screens() -> [Screen; 2] {
        [Protocol::Kitty, Protocol::Sixel].map(|protocol| Screen {
            protocol,
            cell: (4, 8),
            foreground: [255, 255, 255],
            background: [0, 0, 255],
        })
    }

    #[test]
    fn a_picture_shows_beside_its_text_and_the_next_line_under_it() {
        // Of two rows, three columns and a pixel wide.
        let sample = sample(13, 16, |_, _| [255, 0, 0, 255]);
        for screen in screens() {
            let mut terminal = terminal();
            let mut out = Vec::new();
            screen.show("ab ", Some(&sample), 2, &mut out).unwrap();
            screen.show("cd", None, 2, &mut out).unwrap();
            screen.show("", Some(&sample), 2, &mut out).unwrap();
            print(&mut terminal, &on_lines(&out));
            print(&mut terminal, b"end");
            assert_eq!(rows(&terminal), ["ab", "", "cd", "", "", "end"]);
            let places = |terminal: &mut Terminal| -> Vec<(u16, i32, u16, u16)> {
                placed(terminal)
                    .iter()
                    .map(|placed| (placed.column, placed.row, placed.columns, placed.rows))
                    .collect()
            };
            assert_eq!(places(&mut terminal), [(3, 0, 4, 2), (0, 3, 4, 2)]);
            // At the screen's bottom, the rows scroll before the picture
            // comes, which stays beside its text.
            let mut out = Vec::new();
            screen
                .show("\r\x1b[Kef ", Some(&sample), 2, &mut out)
                .unwrap();
            print(&mut terminal, &on_lines(&out));
            assert_eq!(rows(&terminal), ["cd", "", "", "ef", "", ""]);
            assert_eq!(places(&mut terminal), [(0, 1, 4, 2), (3, 3, 4, 2)]);
            assert_eq!((terminal.cursor().x, terminal.cursor().y), (0, 5));
            assert!(terminal.take_replies().is_empty());
        }
    }

    /// `out` as a terminal takes it, each line's end with the return to its
    /// start that the system adds.
    fn on_lines(out: &[u8]) -> Vec<u8> {
        let mut lines = Vec::new();
        for &byte in out {
            if byte == b'\n' {
                lines.push(b'\r');
            }
            lines.push(byte);
        }
        lines
    }

    #[test]
    fn a_line_of_one_color_goes_as_a_byte_a_pixel_and_a_picture_of_more_as_four() {
        // A color at every coverage, and none where there is no ink.
        let of_one = sample(256, 3, |x, _| match x {
            0 => [0; 4],
            _ => [10, 20, 30, x as u8],
        });
        let (size, pixels, bytes) = decoded(&png_of(&of_one).unwrap());
        assert_eq!((size, bytes), ((256, 3), 1));
        for (own, got) in of_one.pixels.iter().zip(pixels.as_chunks::<4>().0) {
            assert_eq!(own[3], got[3]);
            assert!(own[3] == 0 || own == got, "{own:?} {got:?}");
        }
        let of_two = sample(16, 3, |x, y| [x as u8, y as u8, 0, 255]);
        let (size, pixels, bytes) = decoded(&png_of(&of_two).unwrap());
        assert_eq!((size, bytes), ((16, 3), 4));
        assert_eq!(pixels, of_two.pixels.as_flattened());
    }

    /// The pixel at `x` and `y` of a picture whose colors are all apart, in
    /// no order.
    fn noise(x: u32, y: u32) -> [u8; 4] {
        let mut noise = (x + 120 * y + 1).wrapping_mul(0x9E37_79B9);
        noise = (noise ^ (noise >> 15)).wrapping_mul(0x85EB_CA6B);
        noise = (noise ^ (noise >> 13)).wrapping_mul(0xC2B2_AE35);
        let [red, green, blue, _] = (noise ^ (noise >> 16)).to_le_bytes();
        [red, green, blue, 255]
    }

    #[test]
    fn a_picture_goes_through_kitty_s_protocol_in_chunks() {
        // Of colors that no compression makes small.
        let sample = sample(120, 16, noise);
        let mut out = Vec::new();
        kitty(&sample, &mut out).unwrap();
        let text = std::str::from_utf8(&out).unwrap();
        let chunks: Vec<(&str, &str)> = text
            .split_terminator("\x1b\\")
            .map(|chunk| {
                chunk
                    .strip_prefix("\x1b_G")
                    .unwrap()
                    .split_once(';')
                    .unwrap()
            })
            .collect();
        assert!(chunks.len() > 1);
        assert_eq!(chunks[0].0, "a=T,f=100,q=2,C=1,m=1");
        for (at, (keys, data)) in chunks.iter().enumerate().skip(1) {
            let more = at + 1 < chunks.len();
            assert_eq!(*keys, if more { "m=1" } else { "m=0" });
            assert_eq!(data.len() == 4096, more);
        }
        let mut terminal = terminal();
        print(&mut terminal, &out);
        let placed = placed(&mut terminal);
        assert_eq!(placed.len(), 1);
        assert_eq!(placed[0].image.format, ImageFormat::Png);
        let (size, pixels, _) = decoded(&placed[0].image.data);
        assert_eq!(size, (120, 16));
        assert_eq!(pixels, sample.pixels.as_flattened());
    }

    /// The pixels that a terminal has of `sample` sent as sixel over
    /// `background`, those past it in the cells that it takes, all clear,
    /// left out.
    fn through_sixel(sample: &Sample, background: [u8; 3]) -> Vec<[u8; 4]> {
        let mut terminal = terminal();
        print(&mut terminal, sixel(sample, background).as_bytes());
        let placed = placed(&mut terminal);
        assert_eq!(placed.len(), 1);
        let image = &placed[0].image;
        assert_eq!(image.format, ImageFormat::Rgba);
        let (mut own, mut past) = (Vec::new(), Vec::new());
        for (at, pixel) in (0..).zip(image.data.as_chunks::<4>().0) {
            let (x, y) = (at % image.width, at / image.width);
            if x < sample.width && y < sample.height {
                own.push(*pixel);
            } else {
                past.push(pixel[3]);
            }
        }
        assert_eq!(own.len(), sample.pixels.len());
        assert!(past.iter().all(|&alpha| alpha == 0));
        own
    }

    #[test]
    fn a_picture_goes_through_sixel_as_it_is() {
        // Every row of its bands, runs of one color and single pixels, what
        // is clear, and what covers its background in part, a half red of a
        // blue one.
        let sample = sample(11, 15, |x, y| match (x, y % 7) {
            (0..=5, 0) => [255, 0, 0, 255],
            (6, _) => [255, 0, 0, 128],
            (x, y) if x % 3 == 0 && y % 2 == 0 => [0, 255, 0, 255],
            (9, _) => [255, 255, 255, 7],
            _ => [255, 255, 255, 0],
        });
        let got = through_sixel(&sample, [0, 0, 255]);
        for (at, (own, got)) in sample.pixels.iter().zip(got).enumerate() {
            let want = match own[3] {
                255 => [own[0], own[1], own[2], 255],
                // Half of each, 50 hundredths, in steps of four: 52.
                128 => [133, 0, 133, 255],
                _ => [0; 4],
            };
            assert_eq!(got, want, "{at}");
        }
    }

    /// How far a part of a pixel of `got` is from the same of `sample`, the
    /// farthest of them all.
    fn farthest(sample: &Sample, got: &[[u8; 4]]) -> u8 {
        let own = sample.pixels.as_flattened().iter();
        own.zip(got.as_flattened())
            .map(|(own, got)| own.abs_diff(*got))
            .max()
            .unwrap()
    }

    #[test]
    fn a_picture_of_many_colors_takes_fewer_registers_than_a_terminal_has() {
        let colors = sample(120, 16, noise);
        let text = sixel(&colors, [0; 3]);
        let registers = text.matches(";2;").count();
        assert!((36..=216).contains(&registers), "{registers}");
        // Each within half a step of a fifth, and a hundredth.
        assert!(farthest(&colors, &through_sixel(&colors, [0; 3])) <= 29);
        // As many as it has, as they are, in steps of a few.
        let grays = sample(26, 1, |x, _| {
            let gray = (x * 10) as u8;
            [gray, gray, gray, 255]
        });
        assert!(farthest(&grays, &through_sixel(&grays, [0; 3])) <= 7);
    }
}
