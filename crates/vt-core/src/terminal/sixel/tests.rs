use super::*;
use crate::parser::{Handler, Parser};
use crate::terminal::Options;

const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];
const BLACK: [u8; 4] = [0, 0, 0, 255];
/// No pixel: what is under the image shows.
const NONE: [u8; 4] = [0; 4];
/// The VT340's color of register 1, 20, 20 and 80 percents.
const VT340_1: [u8; 4] = [51, 51, 204, 255];
/// The VT340's color of register 3, 20, 80 and 20 percents.
const VT340_3: [u8; 4] = [51, 204, 51, 255];

const QUAD_IMG2SIXEL: &[u8] = include_bytes!("../../../testdata/sixel/quad-img2sixel.six");
const QUAD_CHAFA: &[u8] = include_bytes!("../../../testdata/sixel/quad-chafa.six");
const STRIPES_IMG2SIXEL: &[u8] = include_bytes!("../../../testdata/sixel/stripes-img2sixel.six");
const STRIPES_CHAFA: &[u8] = include_bytes!("../../../testdata/sixel/stripes-chafa.six");

/// The fixtures' images: `quad`'s pixel of its column and its row, of 8 by
/// 12 pixels.
fn quad(x: u32, y: u32) -> [u8; 4] {
    match (x < 4, y < 6) {
        (true, true) => RED,
        (false, true) => GREEN,
        (true, false) => BLUE,
        (false, false) => WHITE,
    }
}

/// `stripes`' pixel of its column and its row, of 5 by 7 pixels.
fn stripes(x: u32, y: u32) -> [u8; 4] {
    [RED, GREEN, BLUE][((x + 2 * y) % 3) as usize]
}

/// A picture of `width` by `height` pixels of `pixel`'s colors.
fn picture_of(width: u32, height: u32, pixel: impl Fn(u32, u32) -> [u8; 4]) -> Picture {
    let pixels = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .flat_map(|(x, y)| pixel(x, y))
        .collect();
    Picture {
        width,
        height,
        pixels,
    }
}

/// `image`'s pixels within its `width` by `height`, padded with none to
/// `canvas`'s size, as chafa pads them.
fn padded(
    canvas: (u32, u32),
    (width, height): (u32, u32),
    image: impl Fn(u32, u32) -> [u8; 4],
) -> Picture {
    picture_of(canvas.0, canvas.1, |x, y| {
        if x < width && y < height {
            image(x, y)
        } else {
            NONE
        }
    })
}

/// The pixel of `picture` at its column `x` and its row `y`.
fn at(picture: &Picture, x: u32, y: u32) -> [u8; 4] {
    let start = ((y * picture.width + x) * 4) as usize;
    picture.pixels[start..start + 4].try_into().unwrap()
}

/// A parser's handler that decodes its sixel strings, of pictures of
/// `most_bytes` at most.
struct Decoding {
    decoder: Option<Decoder>,
    pictures: Vec<Option<Picture>>,
    most_bytes: usize,
}

impl Decoding {
    fn new(most_bytes: usize) -> Self {
        Self {
            decoder: None,
            pictures: Vec::new(),
            most_bytes,
        }
    }
}

impl Handler for Decoding {
    fn dcs_start(&mut self, params: &Params, _: &[u8], _: u8) {
        let registers = Registers::default();
        self.decoder = Some(Decoder::new(params, registers, self.most_bytes));
    }

    fn dcs_put(&mut self, data: &[u8]) {
        self.decoder.as_mut().unwrap().put(data);
    }

    fn dcs_end(&mut self, _: StringEnd) {
        let (picture, _) = self.decoder.take().unwrap().end();
        self.pictures.push(picture);
    }
}

/// The pictures of the sixel strings of `reads`, within `most_bytes`.
fn decoded_within<'a>(
    most_bytes: usize,
    reads: impl IntoIterator<Item = &'a [u8]>,
) -> Vec<Option<Picture>> {
    let mut parser = Parser::new();
    let mut decoding = Decoding::new(most_bytes);
    for read in reads {
        parser.advance(&mut decoding, read);
    }
    decoding.pictures
}

/// The picture of the stream of one sixel string, read whole.
fn decoded(stream: &[u8]) -> Option<Picture> {
    let mut pictures = decoded_within(usize::MAX, [stream]);
    assert_eq!(pictures.len(), 1);
    pictures.pop().unwrap()
}

/// The picture of the sixel string of `params` and `data`.
fn sixels(params: &str, data: &str) -> Option<Picture> {
    decoded(format!("\x1bP{params}q{data}\x1b\\").as_bytes())
}

/// The picture of the sixel string of `data`, of no parameters, which
/// draws one.
fn drawn(data: &str) -> Picture {
    sixels("", data).expect("the string draws a picture")
}

#[test]
fn the_encoders_images_are_their_pixels() {
    let cases: [(&[u8], Picture); 4] = [
        (QUAD_IMG2SIXEL, picture_of(8, 12, quad)),
        (QUAD_CHAFA, padded((10, 20), (8, 12), quad)),
        (STRIPES_IMG2SIXEL, picture_of(5, 7, stripes)),
        (STRIPES_CHAFA, padded((10, 20), (5, 7), stripes)),
    ];
    for (stream, picture) in cases {
        assert_eq!(decoded(stream), Some(picture), "{}", stream.escape_ascii());
    }
}

#[test]
fn a_stream_read_in_any_parts_is_the_same_picture() {
    for stream in [QUAD_IMG2SIXEL, QUAD_CHAFA, STRIPES_IMG2SIXEL, STRIPES_CHAFA] {
        let whole = decoded(stream);
        for at in 0..=stream.len() {
            let (first, second) = stream.split_at(at);
            assert_eq!(
                decoded_within(usize::MAX, [first, second]),
                std::slice::from_ref(&whole)
            );
        }
        let bytes = stream.chunks(1);
        assert_eq!(decoded_within(usize::MAX, bytes), [whole]);
    }
}

#[test]
fn a_sixel_draws_its_bits_from_the_band_s_top_in_the_register_s_color() {
    // `?` plus 1, 2, 4, 8, 16 and 32: each bit alone, one a column.
    let picture = drawn("#1;2;100;0;0@ACGO_");
    assert_eq!((picture.width, picture.height), (6, 6));
    for x in 0..6 {
        for y in 0..6 {
            let color = if x == y { RED } else { NONE };
            assert_eq!(at(&picture, x, y), color, "{x}, {y}");
        }
    }
}

#[test]
fn sixels_draw_in_register_3_until_a_string_selects_another() {
    assert_eq!(drawn("~"), picture_of(1, 6, |_, _| VT340_3));
    assert_eq!(drawn("#1~"), picture_of(1, 6, |_, _| VT340_1));
}

#[test]
fn a_repeat_draws_its_sixel_its_times_and_once_of_none_or_0() {
    assert_eq!(drawn("#1;2;100;0;0!3~"), picture_of(3, 6, |_, _| RED));
    assert_eq!(drawn("#1;2;100;0;0!~"), picture_of(1, 6, |_, _| RED));
    assert_eq!(drawn("#1;2;100;0;0!0~"), picture_of(1, 6, |_, _| RED));
    // A sixel of no bits moves past its columns.
    let picture = drawn("#1;2;100;0;0!3?~");
    assert_eq!(
        picture,
        picture_of(4, 6, |x, _| if x == 3 { RED } else { NONE })
    );
}

#[test]
fn a_carriage_return_draws_over_the_band_and_a_new_line_below_it() {
    // Red over the whole column, then green over its top four rows.
    let picture = drawn("#1;2;100;0;0#2;2;0;100;0#1~$#2N");
    assert_eq!(
        picture,
        picture_of(1, 6, |_, y| if y < 4 { GREEN } else { RED })
    );
    let picture = drawn("#1;2;100;0;0#2;2;0;100;0#1~~-#2~");
    assert_eq!(
        picture,
        picture_of(2, 12, |x, y| match (x, y < 6) {
            (_, true) => RED,
            (0, false) => GREEN,
            _ => NONE,
        })
    );
}

#[test]
fn a_register_s_color_is_rgb_or_hls_in_percents() {
    let color = |definition: &str| at(&drawn(&format!("#7;{definition}~")), 0, 0);
    assert_eq!(color("2;100;50;0"), [255, 128, 0, 255]);
    // Past 100 percents, 100.
    assert_eq!(color("2;150;0;300"), [255, 0, 255, 255]);
    // DEC's hues: blue at 0 degrees, red at 120, green at 240, and between.
    assert_eq!(color("1;0;50;100"), BLUE);
    assert_eq!(color("1;120;50;100"), RED);
    assert_eq!(color("1;240;50;100"), GREEN);
    assert_eq!(color("1;60;50;100"), [255, 0, 255, 255]);
    assert_eq!(color("1;360;50;100"), BLUE);
    assert_eq!(color("1;0;25;0"), [64, 64, 64, 255]);
    assert_eq!(color("1;120;100;100"), WHITE);
    // A space other than HLS and RGB leaves the register's color.
    assert_eq!(drawn("#1;3;10;10;10~"), picture_of(1, 6, |_, _| VT340_1));
}

#[test]
fn a_register_s_number_wraps_past_the_registers() {
    assert_eq!(drawn("#1025;2;100;0;0#1~"), picture_of(1, 6, |_, _| RED));
    assert_eq!(drawn("#1024;2;100;0;0#0~"), picture_of(1, 6, |_, _| RED));
    // Of too many digits, the most, register 1023's of 4294967295, black.
    assert_eq!(drawn("#99999999999~"), picture_of(1, 6, |_, _| BLACK));
}

#[test]
fn spaces_line_breaks_and_stray_digits_draw_nothing() {
    let red = picture_of(2, 12, |_, _| RED);
    assert_eq!(drawn("#1;2;1 0 0;0;0~~\r\n-12~ ~"), red);
    // Another byte ends a command, as a repeat's here.
    assert_eq!(drawn("#1;2;100;0;0!5%~"), picture_of(1, 6, |_, _| RED));
}

#[test]
fn the_raster_s_size_is_the_least_and_its_undrawn_pixels_take_register_0_s_color() {
    let picture = drawn("\"1;1;3;6#1~");
    assert_eq!(
        picture,
        picture_of(3, 6, |x, _| if x == 0 { VT340_1 } else { BLACK })
    );
    // Of a transparent background, none.
    let picture = sixels("0;1", "\"1;1;3;6#1~").unwrap();
    assert_eq!(
        picture,
        picture_of(3, 6, |x, _| if x == 0 { VT340_1 } else { NONE })
    );
    // Register 0's color as the first sixel came.
    let picture = drawn("\"1;1;2;6#0;2;100;100;100#1~#0;2;0;100;0");
    assert_eq!(
        picture,
        picture_of(2, 6, |x, _| if x == 0 { VT340_1 } else { WHITE })
    );
    // A raster of no sixel is no picture, one of sixels of no bits is all
    // background.
    assert_eq!(sixels("", "\"1;1;4;4"), None);
    assert_eq!(drawn("\"1;1;2;3?"), picture_of(2, 3, |_, _| BLACK));
    assert_eq!(sixels("", "?-?"), None);
}

#[test]
fn sixels_past_the_raster_grow_the_picture_of_no_background_past_it() {
    let picture = drawn("\"1;1;1;6-#1?~");
    assert_eq!(
        picture,
        picture_of(2, 12, |x, y| match (x, y < 6) {
            (0, true) => BLACK,
            (1, false) => VT340_1,
            _ => NONE,
        })
    );
}

#[test]
fn the_raster_s_aspect_ratio_makes_a_pixel_of_more_than_one() {
    let size = |data: &str| {
        let picture = drawn(data);
        (picture.width, picture.height)
    };
    assert_eq!(size("\"2;1#1~"), (1, 12));
    assert_eq!(size("\"1;2#1~"), (2, 6));
    assert_eq!(size("\"3;2#1~"), (2, 18));
    assert_eq!(size("\"20;20#1~"), (1, 6));
    // At most 10 of a side to the other's, as xterm bounds it.
    assert_eq!(size("\"100;1#1~"), (1, 60));
    assert_eq!(size("\"1;100#1~"), (10, 6));
    assert_eq!(size("\"30;20#1~"), (2, 18));
    // Of numbers of a `u32`'s most and past it.
    assert_eq!(size("\"1;99999999999#1~"), (10, 6));
    assert_eq!(size("\"4294967295;4294967294#1~"), (1, 6));
    assert_eq!(size("\"4294967294;4294967295#1~"), (1, 6));
    // The raster's size in pixels of the ratio.
    assert_eq!(size("\"2;1;3;4?"), (3, 8));
    // Set for good at the first sixel.
    assert_eq!(size("#1~\"2;1~"), (2, 6));
    // Of P1's ratio, xterm's square pixels.
    assert_eq!(
        sixels("2", "#1~").map(|p| (p.width, p.height)),
        Some((1, 6))
    );
    // Every pixel drawn in the color.
    assert_eq!(drawn("\"3;2#1~"), picture_of(2, 18, |_, _| VT340_1));
}

#[test]
fn a_picture_past_4096_pixels_of_a_side_is_refused_whole() {
    let size = |data: &str| sixels("", data).map(|picture| (picture.width, picture.height));
    assert_eq!(size("\"1;1;4096;1?"), Some((4096, 1)));
    assert_eq!(size("\"1;1;4097;1?"), None);
    assert_eq!(size("\"1;1;1;4097?"), None);
    assert_eq!(size("!4095?~"), Some((4096, 6)));
    assert_eq!(size("!4096?~"), None);
    assert_eq!(size("!4096~"), Some((4096, 6)));
    assert_eq!(size("!4097~"), None);
    assert_eq!(size("~!4294967295~"), None);
    assert_eq!(size("!99999999999999?~"), None);
    // 682 bands down, the 4092nd row: four rows of it fit, not five.
    let bands = "-".repeat(682);
    assert_eq!(size(&format!("{bands}N")), Some((1, 4096)));
    assert_eq!(size(&format!("{bands}O")), None);
    assert_eq!(size(&format!("~{bands}O~")), None);
    // Of a ratio's pixels.
    assert_eq!(size(&format!("\"10;1{}~", "-".repeat(69))), None);
    assert_eq!(size("\"1;10;410;1?"), None);
}

#[test]
fn a_picture_past_its_bytes_is_refused_whole() {
    // Four columns of six rows.
    let most = 4 * 6 * 4;
    let sizes = |stream: &str| {
        decoded_within(most, [stream.as_bytes()])
            .into_iter()
            .map(|picture| picture.map(|p| (p.width, p.height)))
            .collect::<Vec<_>>()
    };
    assert_eq!(sizes("\x1bPq!4~\x1b\\"), [Some((4, 6))]);
    assert_eq!(sizes("\x1bPq!5~\x1b\\"), [None]);
    assert_eq!(sizes("\x1bPq~-~\x1b\\"), [Some((1, 12))]);
    assert_eq!(sizes("\x1bPq!4~-!4~\x1b\\"), [None]);
    assert_eq!(sizes("\x1bPq\"1;1;5;6\x1b\\"), [None]);
    assert_eq!(sizes("\x1bPq~\"1;1;2;12\x1b\\"), [Some((2, 12))]);
    assert_eq!(sizes("\x1bPq~\"1;1;3;12\x1b\\"), [None]);
    // Past the limit, the rest draws nothing more.
    assert_eq!(sizes("\x1bPq!5~$!2~\x1b\\"), [None]);
}

#[test]
fn a_sixel_string_passes_the_limit_of_the_other_dcs_strings() {
    struct Ends(Vec<StringEnd>);
    impl Handler for Ends {
        fn dcs_end(&mut self, end: StringEnd) {
            self.0.push(end);
        }
    }
    let payload = "~".repeat(100 * 1024);
    let stream = format!("\x1bPq{payload}\x1b\\\x1bP$q{payload}\x1b\\\x1bP+q{payload}\x1b\\");
    let mut ends = Ends(Vec::new());
    Parser::new().advance(&mut ends, stream.as_bytes());
    assert_eq!(
        ends.0,
        [StringEnd::St, StringEnd::TooLong, StringEnd::TooLong]
    );
}

/// A terminal of 20 by 5 cells, of `memory` bytes for images.
fn made(memory: usize) -> Terminal {
    let options = Options {
        image_memory: memory,
        ..Options::default()
    };
    Terminal::new(20, 5, options)
}

/// The pictures that `terminal` keeps, the oldest first.
fn kept(terminal: &Terminal) -> Vec<Picture> {
    let (ids, _) = terminal.kept_images();
    ids.into_iter()
        .map(|id| {
            let image = terminal.kept_image(id).unwrap();
            assert_eq!(image.format, ImageFormat::Rgba);
            Picture {
                width: image.width,
                height: image.height,
                pixels: image.data.to_vec(),
            }
        })
        .collect()
}

#[test]
fn a_terminal_keeps_the_picture_of_a_sixel_string_within_the_images_memory() {
    let mut terminal = made(crate::terminal::IMAGE_MEMORY);
    terminal.feed(QUAD_IMG2SIXEL);
    assert_eq!(kept(&terminal), [picture_of(8, 12, quad)]);
    assert_eq!(terminal.kept_images().1, 8 * 12 * 4);
    // Of no memory for images, none, and no reply of DECRQSS's.
    let mut terminal = made(0);
    terminal.feed(QUAD_IMG2SIXEL);
    terminal.feed(b"ok");
    assert!(kept(&terminal).is_empty());
    assert_eq!(terminal.row_text(0).trim_end(), "ok");
    assert!(terminal.take_replies().is_empty());
}

#[test]
fn a_sixel_string_cut_at_any_byte_shows_nothing_and_the_text_goes_on() {
    for stream in [QUAD_IMG2SIXEL, STRIPES_CHAFA] {
        // Its last ESC ends it, as ST would.
        let end = stream.iter().rposition(|&byte| byte == 0x1b).unwrap();
        for at in 0..end {
            let mut terminal = made(crate::terminal::IMAGE_MEMORY);
            terminal.feed(&stream[..at]);
            terminal.feed(b"\x18ok");
            assert!(kept(&terminal).is_empty(), "{at}");
            assert_eq!(terminal.row_text(0).trim_end(), "ok", "{at}");
            // Ended there, the picture of what came.
            let mut terminal = made(crate::terminal::IMAGE_MEMORY);
            let ended = [&stream[..at], b"\x1b\\"].concat();
            terminal.feed(&ended);
            let picture = decoded_within(usize::MAX, [ended.as_slice()])
                .pop()
                .flatten();
            assert_eq!(
                kept(&terminal),
                picture.into_iter().collect::<Vec<_>>(),
                "{at}"
            );
        }
    }
}

#[test]
fn each_image_has_registers_of_its_own_unless_mode_1070_is_reset() {
    let define = b"\x1bPq#1;2;100;0;0~\x1b\\";
    let draw = b"\x1bPq#1~\x1b\\";
    let mut terminal = made(crate::terminal::IMAGE_MEMORY);
    terminal.feed(b"\x1b[?1070$p");
    assert_eq!(terminal.take_replies(), b"\x1b[?1070;1$y");
    terminal.feed(define);
    terminal.feed(draw);
    let colors: Vec<[u8; 4]> = kept(&terminal).iter().map(|p| at(p, 0, 0)).collect();
    assert_eq!(colors, [RED, VT340_1]);
    // Shared: an image's colors stay for the next, a cut one's too.
    let mut terminal = made(crate::terminal::IMAGE_MEMORY);
    terminal.feed(b"\x1b[?1070l\x1b[?1070$p");
    assert_eq!(terminal.take_replies(), b"\x1b[?1070;2$y");
    terminal.feed(define);
    terminal.feed(draw);
    terminal.feed(b"\x1bPq#1;2;0;100;0\x18");
    terminal.feed(draw);
    let colors: Vec<[u8; 4]> = kept(&terminal).iter().map(|p| at(p, 0, 0)).collect();
    assert_eq!(colors, [RED, RED, GREEN]);
    // Set again, the first colors.
    terminal.feed(b"\x1b[?1070h");
    terminal.feed(draw);
    let colors: Vec<[u8; 4]> = kept(&terminal).iter().map(|p| at(p, 0, 0)).collect();
    assert_eq!(colors, [RED, RED, GREEN, VT340_1]);
    // A reset brings mode 1070 back, and the shared registers' first
    // colors.
    terminal.feed(b"\x1b[?1070l");
    terminal.feed(define);
    terminal.feed(b"\x1bc\x1b[?1070$p");
    assert_eq!(terminal.take_replies(), b"\x1b[?1070;1$y");
    terminal.feed(b"\x1b[?1070l");
    terminal.feed(draw);
    let colors: Vec<[u8; 4]> = kept(&terminal).iter().map(|p| at(p, 0, 0)).collect();
    assert_eq!(colors, [VT340_1]);
}
