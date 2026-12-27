use super::*;
use crate::parser::{Handler, Parser};
use crate::terminal::{Options, Placed, Snapshot};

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
        self.decoder = Some(Decoder::new(params, registers, REGISTERS, self.most_bytes));
    }

    fn dcs_put(&mut self, data: &[u8]) {
        self.decoder.as_mut().unwrap().put(data);
    }

    fn dcs_end(&mut self, _: StringEnd) {
        let (picture, _) = self.decoder.take().unwrap().end((1, 1));
        self.pictures.push(picture.map(|(picture, padding)| {
            assert_eq!(padding, 0);
            picture
        }));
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
    // However absurd.
    assert_eq!(size("\"1;1;4294967295;4294967295?"), None);
    assert_eq!(size("\"10;1;99999999999;99999999999?"), None);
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

/// A terminal of 20 by 5 cells of a pixel, of `memory` bytes for images,
/// whose pictures are as their strings drew them.
fn made(memory: usize) -> Terminal {
    let options = Options {
        image_memory: memory,
        ..Options::default()
    };
    let mut terminal = Terminal::new(20, 5, options);
    terminal.set_cell_size(1, 1);
    terminal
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
fn an_image_as_large_as_the_memory_shows_in_cells_that_it_does_not_fill() {
    // 60 by 55 pixels, in 6 by 3 cells of 10 by 20.
    let options = Options {
        image_memory: 60 * 55 * 4,
        ..Options::default()
    };
    let mut terminal = Terminal::new(20, 5, options);
    terminal.set_cell_size(10, 20);
    terminal.feed(&image(60, 55));
    let whole = [(0, 0, 6, 3, (0, 0, 60, 60))];
    assert_eq!(shown(&mut terminal), whole);
    // It counts the whole memory, not what pads it past that.
    assert_eq!(terminal.kept_images().1, 60 * 55 * 4);
    // Another takes its place, and one a row larger is none.
    terminal.feed(b"\x1b[H\x1b[2J");
    terminal.feed(&image(60, 55));
    assert_eq!(terminal.kept_images().0.len(), 1);
    assert_eq!(terminal.kept_images().1, 60 * 55 * 4);
    terminal.feed(b"\x1b[H");
    terminal.feed(&image(60, 56));
    assert_eq!(terminal.kept_images().0.len(), 1);
    assert_eq!(cursor(&terminal), (0, 0, false));
    terminal.feed(b"\x1bc");
    assert_eq!(terminal.kept_images(), (vec![], 0));
}

#[test]
fn many_images_of_a_row_of_pixels_count_the_cells_that_they_are_padded_to() {
    const MEMORY: usize = 1 << 20;
    let options = Options {
        image_memory: MEMORY,
        ..Options::default()
    };
    let mut terminal = Terminal::new(120, 60, options);
    terminal.set_cell_size(16, 32);
    // 1024 pixels in a row, of cells of 32 rows: 4 KiB of pixels in 128.
    for _ in 0..50 {
        terminal.feed(b"\x1bP7;1;q\"1;1;1024;1#0!1024@\x1b\\\r\n");
    }
    let held: usize = kept(&terminal).iter().map(|each| each.pixels.len()).sum();
    assert_eq!(kept(&terminal).len(), 8);
    assert_eq!((held, terminal.kept_images().1), (MEMORY, MEMORY));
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
    // Each on rows of its own, so that none carves another.
    let define = b"\x1bPq#1;2;100;0;0~\x1b\\\r\n";
    let draw = b"\x1bPq#1~\x1b\\\r\n";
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

/// A terminal of `cols` by `rows` cells of 10 by 20 pixels, of the images'
/// memory by default.
fn sized(cols: u16, rows: u16) -> Terminal {
    let mut terminal = Terminal::new(cols, rows, Options::default());
    terminal.set_cell_size(10, 20);
    terminal
}

/// A sixel string of an image of `width` by `height` pixels, of register
/// 0's color.
fn image(width: u32, height: u32) -> Vec<u8> {
    format!("\x1bPq\"1;1;{width};{height}?\x1b\\").into_bytes()
}

/// A placement as the view shows it: its column and its row, its columns
/// and its rows, and the pixels that it shows, their left, top, width and
/// height.
type Shown = (u16, i32, u16, u16, (u32, u32, u32, u32));

/// The placements that the view of `terminal` shows, each under the text
/// and spread over its cells.
fn shown(terminal: &mut Terminal) -> Vec<Shown> {
    let mut snapshot = Snapshot::default();
    terminal.snapshot(&mut snapshot);
    snapshot
        .images()
        .iter()
        .map(|placed: &Placed| {
            assert_eq!((placed.z, placed.fit), (-1, false));
            let source = placed.source.expect("a sixel's pixels");
            (
                placed.column,
                placed.row,
                placed.columns,
                placed.rows,
                (source.x, source.y, source.width, source.height),
            )
        })
        .collect()
}

/// The cursor's column, row and pending wrap.
fn cursor(terminal: &Terminal) -> (u16, u16, bool) {
    let cursor = terminal.cursor();
    (cursor.x, cursor.y, cursor.pending_wrap)
}

#[test]
fn an_image_shows_at_the_cursor_over_its_cells_and_the_cursor_goes_to_its_last_row() {
    let mut terminal = sized(20, 6);
    terminal.feed(b"ab");
    // 25 by 30 pixels: 3 columns by 2 rows of cells of 10 by 20, the
    // picture transparent past them.
    terminal.feed(&image(25, 30));
    assert_eq!(shown(&mut terminal), [(2, 0, 3, 2, (0, 0, 30, 40))]);
    let (ids, _) = terminal.kept_images();
    let kept = terminal.kept_image(ids[0]).unwrap();
    assert_eq!((kept.width, kept.height), (30, 40));
    let picture = Picture {
        width: 30,
        height: 40,
        pixels: kept.data.to_vec(),
    };
    assert_eq!(
        (
            at(&picture, 24, 29),
            at(&picture, 25, 0),
            at(&picture, 0, 30)
        ),
        (BLACK, NONE, NONE)
    );
    // On its last row, at its first column, as xterm leaves it: a line
    // feed goes past it.
    assert_eq!(cursor(&terminal), (2, 1, false));
    // Of mode 8452, past its last column.
    terminal.feed(b"\x1b[?8452h\r\n");
    terminal.feed(&image(25, 30));
    assert_eq!(cursor(&terminal), (3, 3, false));
    // Past the right margin, at the left one, a row down, which scrolls at
    // the bottom one.
    terminal.feed(b"\x1b[5;18H");
    terminal.feed(&image(25, 30));
    assert_eq!(cursor(&terminal), (0, 5, false));
    terminal.feed(b"\x1b[6;18H");
    terminal.feed(&image(25, 30));
    assert_eq!(cursor(&terminal), (0, 5, false));
    assert_eq!(
        shown(&mut terminal).last(),
        Some(&(17, 3, 3, 2, (0, 0, 30, 40)))
    );
}

#[test]
fn an_image_scrolls_the_screen_for_its_rows_and_shows_within_its_width() {
    let mut terminal = sized(20, 6);
    terminal.feed(b"\x1b[5;15H");
    // 8 columns by 3 rows, from the 15th column of the 5th row: the screen
    // scrolls a row, and the columns past the screen go.
    terminal.feed(&image(80, 60));
    assert_eq!(shown(&mut terminal), [(14, 3, 6, 3, (0, 0, 60, 60))]);
    assert_eq!(cursor(&terminal), (14, 5, false));
    // Taller than the screen: its top in the scrollback.
    let mut terminal = sized(20, 6);
    terminal.feed(&image(10, 160));
    assert_eq!(shown(&mut terminal), [(0, -2, 1, 8, (0, 0, 10, 160))]);
    assert_eq!(cursor(&terminal), (0, 5, false));
    // A text row's worth: the cursor stays on its row, where text writes
    // over the image.
    let mut terminal = sized(20, 6);
    terminal.feed(b"\x1b[3;4H");
    terminal.feed(&image(10, 6));
    assert_eq!(cursor(&terminal), (3, 2, false));
}

#[test]
fn sixel_display_mode_shows_an_image_at_the_top_left_of_the_screen_s_rows() {
    let mut terminal = sized(20, 6);
    terminal.feed(b"\x1b[?80h\x1b[?80$p");
    assert_eq!(terminal.take_replies(), b"\x1b[?80;1$y");
    terminal.feed(b"\x1b[4;5H");
    terminal.feed(&image(30, 200));
    // Of the rows that the screen has, nothing scrolled, the cursor where
    // it was.
    assert_eq!(shown(&mut terminal), [(0, 0, 3, 6, (0, 0, 30, 120))]);
    assert_eq!(cursor(&terminal), (4, 3, false));
    // Reset, at the cursor again; a reset of the terminal resets it.
    terminal.feed(b"\x1b[?80l");
    terminal.feed(&image(30, 20));
    assert_eq!(
        shown(&mut terminal).last(),
        Some(&(4, 3, 3, 1, (0, 0, 30, 20)))
    );
    terminal.feed(b"\x1b[?80h\x1b[?8452h\x1bc\x1b[?80$p\x1b[?8452$p");
    assert_eq!(terminal.take_replies(), b"\x1b[?80;2$y\x1b[?8452;2$y");
}

#[test]
fn text_and_erases_carve_the_cells_that_they_take_out_of_an_image() {
    let mut terminal = sized(20, 6);
    terminal.feed(&image(30, 60));
    assert_eq!(shown(&mut terminal), [(0, 0, 3, 3, (0, 0, 30, 60))]);
    // A character in its middle: the rows above and below it, and the
    // cells beside it.
    terminal.feed(b"\x1b[2;2Hx");
    assert_eq!(
        shown(&mut terminal),
        [
            (0, 0, 3, 1, (0, 0, 30, 20)),
            (0, 1, 1, 1, (0, 20, 10, 20)),
            (2, 1, 1, 1, (20, 20, 10, 20)),
            (0, 2, 3, 1, (0, 40, 30, 20)),
        ]
    );
    // An erase of the last row, and of the first's from the second cell.
    terminal.feed(b"\x1b[3;1H\x1b[2K\x1b[1;2H\x1b[K");
    assert_eq!(
        shown(&mut terminal),
        [
            (0, 0, 1, 1, (0, 0, 10, 20)),
            (0, 1, 1, 1, (0, 20, 10, 20)),
            (2, 1, 1, 1, (20, 20, 10, 20)),
        ]
    );
    // Wide characters, ECH, DECERA and DECFRA too; once every cell went,
    // the image goes.
    terminal.feed("\x1b[1;1H\u{4e2d}\x1b[2;1H\x1b[X".as_bytes());
    assert_eq!(shown(&mut terminal), [(2, 1, 1, 1, (20, 20, 10, 20))]);
    terminal.feed(b"\x1b[2;3;2;3$z");
    assert!(shown(&mut terminal).is_empty());
    assert!(terminal.kept_images().0.is_empty());
    terminal.feed(b"\x1b[H");
    terminal.feed(&image(30, 20));
    assert_eq!(shown(&mut terminal).len(), 1);
    terminal.feed(b"\x1b[65;1;1;1;3$x");
    assert!(shown(&mut terminal).is_empty());
}

#[test]
fn text_carves_an_image_after_a_resize_and_back_from_the_alternate_screen() {
    // A narrower screen reflows the rows, which text writes over then.
    let mut terminal = sized(20, 6);
    terminal.feed(&image(30, 60));
    terminal.resize(10, 6);
    assert_eq!(shown(&mut terminal), [(0, 0, 3, 3, (0, 0, 30, 60))]);
    terminal.feed(b"\x1b[1;2Hx");
    assert_eq!(
        shown(&mut terminal),
        [
            (0, 0, 1, 1, (0, 0, 10, 20)),
            (2, 0, 1, 1, (20, 0, 10, 20)),
            (0, 1, 3, 2, (0, 20, 30, 40)),
        ]
    );
    // A taller screen takes back the image's first row of the scrollback,
    // where the image pushed it.
    let mut terminal = sized(20, 4);
    terminal.feed(&image(30, 100));
    terminal.resize(20, 6);
    assert_eq!(shown(&mut terminal), [(0, 0, 3, 5, (0, 0, 30, 100))]);
    terminal.feed(b"\x1b[1;2Hx");
    assert_eq!(
        shown(&mut terminal),
        [
            (0, 0, 1, 1, (0, 0, 10, 20)),
            (2, 0, 1, 1, (20, 0, 10, 20)),
            (0, 1, 3, 4, (0, 20, 30, 80)),
        ]
    );
    // The primary screen reflowed while the alternate one showed.
    let mut terminal = sized(20, 6);
    terminal.feed(&image(30, 60));
    terminal.feed(b"\x1b[?1049h");
    terminal.resize(10, 6);
    terminal.feed(b"\x1b[?1049l\x1b[1;2Hx");
    assert_eq!(shown(&mut terminal).len(), 3);
}

#[test]
fn an_image_carves_the_sixel_images_under_it_and_text_no_other_image() {
    let mut terminal = sized(20, 6);
    terminal.feed(&image(30, 40));
    terminal.feed(b"\x1b[2;2H");
    terminal.feed(&image(30, 40));
    assert_eq!(
        shown(&mut terminal),
        [
            (0, 0, 3, 1, (0, 0, 30, 20)),
            (0, 1, 1, 1, (0, 20, 10, 20)),
            (1, 1, 3, 2, (0, 0, 30, 40)),
        ]
    );
    // An image of the same cells: the one under it goes, as an animation's
    // frames replace each other.
    let mut terminal = sized(20, 6);
    for _ in 0..100 {
        terminal.feed(b"\x1b[H");
        terminal.feed(&image(30, 40));
    }
    assert_eq!(shown(&mut terminal), [(0, 0, 3, 2, (0, 0, 30, 40))]);
    assert_eq!(terminal.kept_images().0.len(), 1);
    // Text over another protocol's image leaves it whole: kitty's, of 3
    // by 4 pixels of RGBA.
    let mut terminal = sized(20, 6);
    let pixels = "A".repeat(64);
    terminal.feed(format!("\x1b_Gf=32,s=3,v=4,a=T;{pixels}\x1b\\").as_bytes());
    terminal.feed(b"\x1b[Hxyz");
    let mut snapshot = Snapshot::default();
    terminal.snapshot(&mut snapshot);
    assert_eq!(snapshot.images().len(), 1);
}

#[test]
fn an_image_goes_with_its_rows_its_screen_and_a_reset() {
    let mut terminal = sized(20, 6);
    terminal.feed(&image(30, 40));
    // Into the scrollback with its rows, where the view finds it.
    terminal.feed(b"\x1b[6;1H\n\n\n\n");
    assert!(shown(&mut terminal).is_empty());
    terminal.scroll_viewport(crate::terminal::Scroll::Up(4));
    assert_eq!(shown(&mut terminal), [(0, 0, 3, 2, (0, 0, 30, 40))]);
    terminal.scroll_viewport(crate::terminal::Scroll::Bottom);
    // A clear moves the screen into the scrollback, the image with it, and
    // text on the new screen carves nothing.
    terminal.feed(b"\x1b[H");
    terminal.feed(&image(30, 40));
    terminal.feed(b"\x1b[2J\x1b[Hxyz");
    terminal.scroll_viewport(crate::terminal::Scroll::Up(6));
    assert!(shown(&mut terminal).contains(&(0, 0, 3, 2, (0, 0, 30, 40))));
    // The alternate screen's images go as it is left.
    let mut terminal = sized(20, 6);
    terminal.feed(b"\x1b[?1049h");
    terminal.feed(&image(30, 40));
    assert_eq!(shown(&mut terminal).len(), 1);
    terminal.feed(b"\x1b[?1049l");
    assert!(shown(&mut terminal).is_empty());
    assert!(terminal.kept_images().0.is_empty());
    // A reset lets every image go.
    terminal.feed(&image(30, 40));
    terminal.feed(b"\x1bc");
    assert!(shown(&mut terminal).is_empty());
    assert!(terminal.kept_images().0.is_empty());
}

#[test]
fn the_primary_attributes_tell_sixel_while_the_terminal_keeps_images() {
    let mut terminal = sized(20, 6);
    terminal.feed(b"\x1b[c");
    assert_eq!(terminal.take_replies(), b"\x1b[?62;4;22c");
    let mut terminal = made(0);
    terminal.feed(b"\x1b[c");
    assert_eq!(terminal.take_replies(), b"\x1b[?62;22c");
}

#[test]
fn xtsmgraphics_tells_and_sets_the_registers_and_tells_the_geometry() {
    let mut terminal = sized(20, 6);
    let mut asked = |query: &[u8]| {
        terminal.feed(query);
        String::from_utf8(terminal.take_replies()).unwrap()
    };
    assert_eq!(asked(b"\x1b[?1;1;0S"), "\x1b[?1;0;1024S");
    assert_eq!(asked(b"\x1b[?1;4S"), "\x1b[?1;0;1024S");
    assert_eq!(asked(b"\x1b[?1;3;16S"), "\x1b[?1;0;16S");
    assert_eq!(asked(b"\x1b[?1;1S"), "\x1b[?1;0;16S");
    assert_eq!(asked(b"\x1b[?1;3;1S"), "\x1b[?1;3S");
    assert_eq!(asked(b"\x1b[?1;3;1025S"), "\x1b[?1;3S");
    assert_eq!(asked(b"\x1b[?1;2;0S"), "\x1b[?1;0;1024S");
    // The screen's pixels, and the most of a side.
    assert_eq!(asked(b"\x1b[?2;1;0S"), "\x1b[?2;0;200;120S");
    assert_eq!(asked(b"\x1b[?2;4;0S"), "\x1b[?2;0;4096;4096S");
    assert_eq!(asked(b"\x1b[?2;3;100;100S"), "");
    assert_eq!(asked(b"\x1b[?2;3;100S"), "\x1b[?2;3S");
    assert_eq!(asked(b"\x1b[?2;2;0S"), "\x1b[?2;3S");
    // ReGIS, and actions unknown.
    assert_eq!(asked(b"\x1b[?3;1;0S"), "\x1b[?3;1S");
    assert_eq!(asked(b"\x1b[?1;5;0S"), "\x1b[?1;2S");
    assert_eq!(asked(b"\x1b[?1S"), "");
    // Of no images, a failure.
    let mut terminal = made(0);
    terminal.feed(b"\x1b[?1;1;0S\x1b[?2;4;0S");
    assert_eq!(terminal.take_replies(), b"\x1b[?1;3S\x1b[?2;3S");
}

#[test]
fn an_image_s_registers_are_those_that_xtsmgraphics_sets() {
    let mut terminal = made(crate::terminal::IMAGE_MEMORY);
    // Register 17 of 16 is register 1.
    terminal.feed(b"\x1b[?1;3;16S\x1bPq#17~\x1b\\\r\n");
    terminal.feed(b"\x1b[?1;2;0S\x1bPq#17~\x1b\\");
    let colors: Vec<[u8; 4]> = kept(&terminal).iter().map(|p| at(p, 0, 0)).collect();
    assert_eq!(colors, [VT340_1, BLACK]);
    // A reset of the terminal gives the registers back.
    terminal.take_replies();
    terminal.feed(b"\x1b[?1;3;16S\x1bc\x1b[?1;1;0S");
    assert_eq!(terminal.take_replies(), b"\x1b[?1;0;16S\x1b[?1;0;1024S");
}

/// Where the parser stops in `bytes`, for the embedder to hand on what it
/// holds.
fn stops(terminal: &mut Terminal, bytes: &[u8]) -> Vec<usize> {
    let mut parser = Parser::new();
    let mut stops = Vec::new();
    let mut from = 0;
    while let Some(stopped) = parser.advance_until(terminal, &bytes[from..], None) {
        let crate::parser::Stop::Held(taken) = stopped else {
            panic!("{stopped:?}")
        };
        from += taken;
        stops.push(from);
    }
    stops
}

#[test]
fn the_parser_stops_after_images_of_many_pixels() {
    // An image of a raster of some bytes, of one sixel that draws nothing.
    let image = |side: u32| format!("\x1bPq\"1;1;{side};{side}?\x1b\\").into_bytes();
    let mut terminal = made(1 << 26);
    // Many that are small, no more.
    assert_eq!(stops(&mut terminal, &image(8).repeat(500)), []);
    // Each of 512 by 512, of its canvas, its background and its copies, at
    // its end; each of 2048 by 2048 as its canvas is made too.
    let (small, large) = (image(512), image(2048));
    let ends = |len: usize, of: &[usize]| -> Vec<usize> {
        (0..3)
            .flat_map(|at| of.iter().map(move |end| at * len + end))
            .collect()
    };
    let mut terminal = made(1 << 26);
    assert_eq!(
        stops(&mut terminal, &small.repeat(3)),
        ends(small.len(), &[small.len() - 1])
    );
    // Before the string's terminator, then as its first byte ends it.
    assert_eq!(
        stops(&mut terminal, &large.repeat(3)),
        ends(large.len(), &[large.len() - 2, large.len() - 1])
    );
    // What follows goes on, a query of another DCS string of no stop.
    assert_eq!(stops(&mut terminal, b"text\x1bP$qm\x1b\\after"), []);
    assert!(
        terminal
            .row_text(terminal.cursor().y)
            .ends_with("textafter")
    );
}

#[test]
fn the_parser_stops_within_a_string_whose_repeats_draw_many_pixels() {
    // Each repeat draws the band over again, of 1024 by 60 pixels.
    let mut bytes = b"\x1bPq\"10;1;1024;60".to_vec();
    let from = bytes.len() - "\"10;1;1024;60".len();
    bytes.extend(b"#2!1024~$".repeat(1000));
    let end = bytes.len();
    bytes.extend(b"\x1b\\");
    let mut terminal = made(1 << 26);
    // As each kilobyte of it came.
    let mut parts: Vec<usize> = (from + 1024..end).step_by(1024).collect();
    parts.push(end);
    let mut stopped = stops(&mut terminal, &bytes);
    assert_eq!(stopped.pop(), Some(end + 1));
    assert_eq!(stopped, parts);
    // The picture is the one of a parser that never stops.
    let mut whole = made(1 << 26);
    whole.feed(&bytes);
    assert_eq!(kept(&terminal), kept(&whole));
    assert_eq!(kept(&terminal).len(), 1);
}

#[test]
fn the_parser_stops_no_more_in_the_light_part_of_a_string_after_a_heavy_one() {
    let mut bytes = b"\x1bPq\"10;1;1024;60".to_vec();
    let from = bytes.len() - "\"10;1;1024;60".len();
    // A kilobyte of repeats, then ten that draw nothing much.
    bytes.extend(b"#2!1024~$".repeat(120));
    bytes.extend(b"#3?$".repeat(2560));
    let mut terminal = made(1 << 26);
    let stopped = stops(&mut terminal, &bytes);
    let last = stopped.last().copied().unwrap();
    assert!(
        (from + 1024..from + 3 * 1024).contains(&last),
        "{stopped:?}"
    );
}

#[test]
fn a_mark_after_an_image_that_scrolled_joins_no_character_before_it() {
    for image in [
        &b"\x1b_Ga=T,f=32,s=1,v=1,c=2,r=2;/////w==\x1b\\"[..],
        b"\x1bPq\"1;1;2;2#1B\x1b\\",
    ] {
        for after in ["\u{301}", "\x1b[3b"] {
            // On the last row, so that the rows go up as the image takes
            // its own, of a text that the cursor stands right after.
            let mut terminal = made(1 << 26);
            terminal.feed(&b"\r\n".repeat(4));
            terminal.feed(b"typed at some length");
            terminal.feed(image);
            let shown = |terminal: &Terminal| -> Vec<String> {
                (0..5)
                    .map(|y| terminal.row_text(y).trim_end().to_owned())
                    .collect()
            };
            let before = shown(&terminal);
            assert_eq!(before[3], "typed at some length");
            terminal.feed(after.as_bytes());
            let now = shown(&terminal);
            if after == "\u{301}" {
                assert_eq!(now, before);
            } else {
                // The repeats start where the image left the cursor.
                let repeated = now.concat();
                assert!(now.contains(&before[3]), "{now:?}");
                assert!(repeated.ends_with("hhh"), "{now:?}");
            }
        }
    }
}
