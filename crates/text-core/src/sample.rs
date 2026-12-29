//! A line of text drawn in one face, as a list of fonts shows each of them.

use std::time::{Duration, Instant};

use crate::backend::{
    Bitmap, BitmapFormat, FaceId, Features, FontBackend, Raster, Rendering, Synthesis,
};

/// What a sample writes: a sentence of every letter, then the characters
/// that code is full of, those that look alike beside each other, and a few
/// that some fonts join into ligatures.
pub const TEXT: &str = "Sphinx of black quartz, judge my vow 0O 1lI| -> => != {}[]() 23456789";

/// The most characters of a sample of a face's own, one that draws no Latin
/// text.
const OWN: usize = 32;

/// A line of text drawn, in pixels of its color and of what they cover.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sample {
    /// Its width, in pixels, as far as its ink goes.
    pub width: u32,
    /// Its height, in pixels, the one asked.
    pub height: u32,
    /// Its rows, from the top, each of `width` pixels: red, green, blue and
    /// alpha, not premultiplied.
    pub pixels: Vec<[u8; 4]>,
}

/// The text of [`TEXT`] that `face` draws, without the characters that it
/// lacks; of a face that lacks most of the letters, as an Arabic one's or an
/// emoji's, the first characters that it has; none of a face of neither.
pub fn text_of(backend: &mut dyn FontBackend, face: FaceId) -> String {
    let mut has = |character: char| {
        character == ' '
            || backend
                .glyph(face, character)
                .is_some_and(|glyph| glyph.0 != 0)
    };
    let letters = || TEXT.chars().filter(|character| character.is_alphabetic());
    let drawn = letters().filter(|&letter| has(letter)).count();
    if 2 * drawn >= letters().count() {
        return TEXT.chars().filter(|&character| has(character)).collect();
    }
    // Past Latin's blocks, whose signs many such faces have beside their own
    // letters: first its letters, then anything else, in the order of
    // Unicode's code points.
    let all = |letters: bool| {
        ('\u{370}'..='\u{1FFFF}').filter(move |character| character.is_alphabetic() == letters)
    };
    all(true)
        .chain(all(false))
        .filter(|&character| stands(character) && has(character))
        .take(OWN)
        .collect()
}

/// Whether `character` shows on its own: neither a mark that goes over the
/// one before it, nor one of no look, as a space or a joiner. Those of the
/// private use areas show, as the fonts of symbols have theirs there.
fn stands(character: char) -> bool {
    // What the standard library writes as an escape is the marks, and all
    // that does not print, the private use areas among them.
    matches!(character, '\u{E000}'..='\u{F8FF}') || character.escape_debug().len() == 1
}

/// `text` drawn in `face` of `color`, `size` pixels large, in the middle of
/// a line `height` pixels high, smaller where its ink would go past the line;
/// cut at the last character that ends within `width` pixels. None of a text
/// of no ink.
pub fn draw(
    backend: &mut dyn FontBackend,
    face: FaceId,
    (text, mut size): (&str, f32),
    color: [u8; 3],
    (width, height): (u32, u32),
) -> Option<Sample> {
    let tall = height as f32;
    let mut line = Line::of(backend, face, text, size, width)?;
    // Twice at most, as an ink in whole pixels is not quite as its size.
    for _ in 0..2 {
        let ink = line.top - line.bottom;
        if ink <= i64::from(height) {
            break;
        }
        size *= tall / ink as f32;
        line = Line::of(backend, face, text, size, width)?;
    }
    // The line of its metrics in the middle, moved as far as its ink takes.
    let metrics = backend.metrics(face, size);
    let middle = (tall - metrics.ascent - metrics.descent) / 2.0 + metrics.ascent;
    let baseline = (middle.round() as i64)
        .min(i64::from(height) + line.bottom)
        .max(line.top);
    let wide = line.width.clamp(1, width.max(1));

    // Premultiplied while the glyphs go over each other.
    let mut pixels = vec![[0.0_f32; 4]; (wide * height) as usize];
    for (left, top, bitmap) in line.glyphs {
        let top = baseline - top;
        for row in 0..bitmap.height {
            for column in 0..bitmap.width {
                let (x, y) = (left + i64::from(column), top + i64::from(row));
                if !(0..i64::from(wide)).contains(&x) || !(0..i64::from(height)).contains(&y) {
                    continue;
                }
                let at = (row * bitmap.width + column) as usize;
                let over = match bitmap.format {
                    BitmapFormat::Gray => {
                        let covered = f32::from(bitmap.data[at]) / 255.0;
                        let [red, green, blue] =
                            color.map(|part| f32::from(part) / 255.0 * covered);
                        [red, green, blue, covered]
                    }
                    BitmapFormat::Rgba => {
                        let part = |index: usize| f32::from(bitmap.data[4 * at + index]) / 255.0;
                        [part(0), part(1), part(2), part(3)]
                    }
                };
                let under = &mut pixels[(y as u32 * wide + x as u32) as usize];
                for (under, over_part) in under.iter_mut().zip(over) {
                    *under = over_part + *under * (1.0 - over[3]);
                }
            }
        }
    }
    let pixels = pixels
        .into_iter()
        .map(|[red, green, blue, alpha]| {
            let part = |part: f32| {
                let own = if alpha > 0.0 { part / alpha } else { 0.0 };
                (own * 255.0).round().clamp(0.0, 255.0) as u8
            };
            [
                part(red),
                part(green),
                part(blue),
                (alpha * 255.0).round().clamp(0.0, 255.0) as u8,
            ]
        })
        .collect();
    Some(Sample {
        width: wide,
        height,
        pixels,
    })
}

/// A line of text shaped at a size, and its glyphs' bitmaps.
struct Line {
    /// Its width, in pixels, to where its ink ends: past its advances, as an
    /// italic's last letter goes, or before.
    width: u32,
    /// How far above the baseline its ink goes.
    top: i64,
    /// How far above the baseline its ink's lowest edge is, below it where
    /// negative.
    bottom: i64,
    /// Each glyph of ink: its left edge from the line's start, its top edge
    /// above the baseline, and its pixels.
    glyphs: Vec<(i64, i64, Bitmap)>,
}

impl Line {
    /// `text` in `face` at `size` pixels, cut at the last character that
    /// ends within `width`; none of a text of no ink.
    fn of(
        backend: &mut dyn FontBackend,
        face: FaceId,
        text: &str,
        size: f32,
        width: u32,
    ) -> Option<Self> {
        let features = Features { ligatures: true };
        let mut text = text;
        loop {
            let wide = backend.width(face, size, text, features);
            if wide <= width as f32 {
                break;
            }
            // As many characters as the average one's width tells, one fewer
            // at least.
            let count = text.chars().count();
            let kept = ((count as f32 * width as f32 / wide) as usize).min(count.checked_sub(1)?);
            text = &text[..text.char_indices().nth(kept)?.0];
        }
        let mut shaped = Vec::new();
        backend.shape(face, size, text, features, &mut shaped);
        let rasters: Vec<Raster> = shaped
            .iter()
            .map(|glyph| Raster {
                face: glyph.face,
                glyph: glyph.glyph,
                size,
                synthesis: Synthesis::default(),
                rendering: Rendering::default(),
            })
            .collect();
        // Every glyph, whatever time it takes: the deadline of a backend
        // that draws on several threads at once, far away.
        let deadline = Instant::now() + Duration::from_secs(60);
        let glyphs: Vec<(i64, i64, Bitmap)> = shaped
            .iter()
            .zip(backend.rasterize_many(&rasters, deadline))
            .filter_map(|(glyph, bitmap)| {
                let bitmap = bitmap.filter(|bitmap| bitmap.width > 0 && bitmap.height > 0)?;
                let left = i64::from(bitmap.left) + glyph.x.round() as i64;
                let top = i64::from(bitmap.top) + glyph.y.round() as i64;
                Some((left, top, bitmap))
            })
            .collect();
        let right = glyphs
            .iter()
            .map(|(left, _, bitmap)| left + i64::from(bitmap.width))
            .max()?;
        Some(Self {
            width: u32::try_from(right).unwrap_or(0),
            top: glyphs.iter().map(|(_, top, _)| *top).max()?,
            bottom: glyphs
                .iter()
                .map(|(_, top, bitmap)| top - i64::from(bitmap.height))
                .min()?,
            glyphs,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::{FaceInfo, FaceMetrics, GlyphId, ShapedGlyph};

    /// Characters as wide as half of their size, each drawn as a block of
    /// solid ink of its own look, a space of none.
    const PLAIN: FaceId = FaceId(0);
    /// The same, of ink from twice its size above the baseline to once its
    /// size below it.
    const TALL: FaceId = FaceId(1);
    /// Arabic's letters and signs alone.
    const ARABIC: FaceId = FaceId(2);
    /// Pictures of half-covered red, premultiplied, each over half of the
    /// one before it.
    const COLOR: FaceId = FaceId(3);
    /// Nothing at all.
    const EMPTY: FaceId = FaceId(4);
    /// Symbols of a private use area, of the glyph 0 for what it lacks.
    const SYMBOLS: FaceId = FaceId(5);
    /// Ink that begins before its place, and goes past its advance.
    const SLANTED: FaceId = FaceId(6);
    /// A few letters and signs, of Latin's and of others.
    const FEW: FaceId = FaceId(7);
    /// Ink under the baseline alone, as far as one and a half of its size.
    const DEEP: FaceId = FaceId(8);

    struct Fonts;

    /// The glyph of `character`: its code point's low bits.
    fn glyph_of(character: char) -> GlyphId {
        GlyphId(character as u16)
    }

    impl FontBackend for Fonts {
        fn default_family(&mut self) -> String {
            String::new()
        }

        fn family(&mut self, _: &str) -> Option<Vec<FaceInfo>> {
            None
        }

        /// A line of 1.2 times its size, a fifth of its size below the
        /// baseline.
        fn metrics(&mut self, _: FaceId, size: f32) -> FaceMetrics {
            FaceMetrics {
                ascent: size,
                descent: size / 5.0,
                advance: size / 2.0,
                ..FaceMetrics::default()
            }
        }

        fn glyph(&mut self, face: FaceId, character: char) -> Option<GlyphId> {
            let has = match face {
                ARABIC => ('\u{600}'..='\u{6FF}').contains(&character),
                FEW => "Sphinx->\u{37E}Ωα→".contains(character),
                SYMBOLS => return Some(GlyphId(u16::from(('\u{E000}'..).contains(&character)))),
                EMPTY => false,
                _ => character.is_ascii() && !"! ".contains(character),
            };
            has.then_some(glyph_of(character))
        }

        fn fallback(&mut self, _: FaceId, _: &str) -> Option<FaceId> {
            None
        }

        /// Nothing at all without ligatures, which a sample shows; a `^` is
        /// a quarter of its size above the baseline.
        fn shape(
            &mut self,
            face: FaceId,
            size: f32,
            text: &str,
            features: Features,
            glyphs: &mut Vec<ShapedGlyph>,
        ) {
            if !features.ligatures {
                return;
            }
            glyphs.extend(
                text.char_indices()
                    .enumerate()
                    .map(|(index, (at, character))| ShapedGlyph {
                        face,
                        glyph: glyph_of(character),
                        cluster: at as u32,
                        x: index as f32 * size / 2.0,
                        y: if character == '^' { size / 4.0 } else { 0.0 },
                        right_to_left: false,
                    }),
            );
        }

        fn rasterize(
            &mut self,
            face: FaceId,
            glyph: GlyphId,
            size: f32,
            _: Synthesis,
            _: Rendering,
        ) -> Bitmap {
            if glyph == glyph_of(' ') {
                return Bitmap::empty(BitmapFormat::Gray);
            }
            let part = |share: f32| (size * share).round() as i32;
            // From where to where, of its size: its left, its right, its
            // top and its bottom, above the baseline.
            let (left, right, top, bottom) = match face {
                TALL => (0, part(0.5), part(2.0), -part(1.0)),
                COLOR => (0, part(1.0), part(1.0), 0),
                SLANTED => (-part(0.25), part(1.0), part(0.5), 0),
                DEEP => (0, part(0.5), 0, -part(1.5)),
                _ => (0, part(0.5), part(0.5), 0),
            };
            let (width, height) = ((right - left) as u32, (top - bottom) as u32);
            let (format, pixel): (_, &[u8]) = match face {
                COLOR => (BitmapFormat::Rgba, &[128, 0, 0, 128]),
                // The letter's code as its coverage, to tell it by.
                _ => (BitmapFormat::Gray, &[glyph.0 as u8]),
            };
            Bitmap {
                format,
                width,
                height,
                left,
                top,
                data: pixel.repeat((width * height) as usize),
            }
        }
    }

    /// The pixel of `sample` at `x` and `y`.
    fn pixel(sample: &Sample, x: u32, y: u32) -> [u8; 4] {
        sample.pixels[(y * sample.width + x) as usize]
    }

    /// The rows of `sample` that hold ink, its first and its last.
    fn inked(sample: &Sample) -> (u32, u32) {
        let rows: Vec<u32> = (0..sample.height)
            .filter(|&y| (0..sample.width).any(|x| pixel(sample, x, y)[3] > 0))
            .collect();
        (rows[0], *rows.last().unwrap())
    }

    #[test]
    fn a_face_of_latin_draws_the_sentence_without_what_it_lacks() {
        assert_eq!(text_of(&mut Fonts, PLAIN), TEXT.replace('!', ""));
    }

    #[test]
    fn a_face_of_another_script_draws_its_own_letters() {
        let text = text_of(&mut Fonts, ARABIC);
        assert_eq!(text.chars().count(), OWN);
        // Its letters from the first, without the marks above them, the
        // numbers' signs and the punctuation, which come before.
        assert!(text.starts_with("\u{620}\u{621}\u{622}"), "{text:?}");
        assert!(text.chars().all(char::is_alphabetic), "{text:?}");
        assert!(!text.contains('\u{64B}'), "{text:?}");
    }

    #[test]
    fn a_face_of_pictures_draws_what_stands_on_its_own_after_its_letters() {
        // Its letters come first, though a sign of a lower code point is
        // there, and none of the sentence's few that it has.
        assert_eq!(text_of(&mut Fonts, FEW), "Ωα\u{37E}→");
        // The private use areas stand on their own, though no letters; a
        // glyph 0 is what a font draws for a character that it lacks.
        let symbols = text_of(&mut Fonts, SYMBOLS);
        assert_eq!(symbols.chars().count(), OWN);
        assert!(!symbols.contains(char::is_whitespace));
        assert_eq!(text_of(&mut Fonts, EMPTY), "");
    }

    #[test]
    fn a_character_stands_on_its_own_but_for_marks_and_those_of_no_look() {
        for character in ['a', '\u{E000}', '\u{F8FF}', '→', '漢', '\u{1F600}'] {
            assert!(stands(character), "{character:?}");
        }
        // Combining marks, the keycap's among them, a joiner, a space, a
        // control character, and a code point of no character.
        for character in [
            '\u{301}', '\u{20E3}', '\u{64B}', '\u{200D}', '\u{2003}', '\u{85}', '\u{378}',
        ] {
            assert!(!stands(character), "{character:?}");
        }
    }

    #[test]
    fn a_line_is_drawn_of_its_color_in_the_middle_of_its_height() {
        let color = [10, 20, 30];
        let sample = draw(&mut Fonts, PLAIN, ("a b", 20.0), color, (400, 40)).unwrap();
        assert_eq!((sample.width, sample.height), (30, 40));
        assert_eq!(sample.pixels.len(), 30 * 40);
        // A line of 24 pixels has 8 above it: its baseline is 28 down, and
        // the letters take the 10 rows above it.
        assert_eq!(inked(&sample), (18, 27));
        // Each letter of its own coverage, all of the color; nothing at the
        // space.
        assert_eq!(pixel(&sample, 0, 18), [10, 20, 30, b'a']);
        assert_eq!(pixel(&sample, 9, 27), [10, 20, 30, b'a']);
        assert_eq!(pixel(&sample, 10, 20), [0, 0, 0, 0]);
        assert_eq!(pixel(&sample, 19, 20), [0, 0, 0, 0]);
        assert_eq!(pixel(&sample, 20, 20), [10, 20, 30, b'b']);
        assert_eq!(pixel(&sample, 29, 20), [10, 20, 30, b'b']);
        // A glyph that its shaping raises is as high above the baseline.
        let raised = draw(&mut Fonts, PLAIN, ("^", 20.0), color, (400, 40)).unwrap();
        assert_eq!(inked(&raised), (13, 22));
    }

    #[test]
    fn a_line_taller_than_its_height_is_smaller_and_whole() {
        // Ink of three times its size: 60 pixels of 40.
        let sample = draw(&mut Fonts, TALL, ("ab", 20.0), [0; 3], (400, 40)).unwrap();
        let (first, last) = inked(&sample);
        assert!(first <= 1 && last >= 38, "from {first} to {last}");
        assert!((13..=14).contains(&sample.width), "{}", sample.width);
        // One that fits keeps its size, and moves off its line's middle as
        // far as its ink takes: of a size of 12, 24 above the baseline and
        // 12 below it, in 37 pixels.
        let sample = draw(&mut Fonts, TALL, ("ab", 12.0), [0; 3], (400, 37)).unwrap();
        assert_eq!((sample.width, inked(&sample)), (12, (0, 35)));
        let sample = draw(&mut Fonts, TALL, ("ab", 12.0), [0; 3], (400, 50)).unwrap();
        assert_eq!(inked(&sample), (6, 41));
        let sample = draw(&mut Fonts, DEEP, ("ab", 20.0), [0; 3], (400, 40)).unwrap();
        assert_eq!((sample.width, inked(&sample)), (20, (10, 39)));
        // Of whole pixels, the ink of the size that would fit is still a row
        // too tall, which a size smaller again has not.
        let sample = draw(&mut Fonts, TALL, ("ab", 5.49), [0; 3], (400, 14)).unwrap();
        let (first, last) = inked(&sample);
        assert_eq!(last - first + 1, 13);
    }

    #[test]
    fn a_line_is_cut_at_the_last_character_that_fits() {
        let width = |text, width| {
            draw(&mut Fonts, PLAIN, (text, 20.0), [0; 3], (width, 40)).map(|sample| sample.width)
        };
        assert_eq!(width("abcdef", 60), Some(60));
        assert_eq!(width("abcdef", 59), Some(50));
        assert_eq!(width("àbcdef", 30), Some(30));
        assert_eq!(width("abcdef", 10), Some(10));
        // Not one fits; nor is there any ink to show.
        assert_eq!(width("abcdef", 9), None);
        assert_eq!(width("   ", 60), None);
        assert_eq!(width("", 60), None);
    }

    #[test]
    fn ink_past_the_advances_widens_the_line_as_far_as_its_room() {
        let sized = |width| draw(&mut Fonts, SLANTED, ("ab", 20.0), [0; 3], (width, 40)).unwrap();
        assert_eq!(sized(100).width, 30);
        assert_eq!(sized(25).width, 25);
        // What begins before the line's start is cut there: of `a` from -5
        // to 20, over it `b` from 5 to 30.
        let sample = sized(100);
        assert_eq!(pixel(&sample, 0, 20)[3], b'a');
        assert_eq!(pixel(&sample, 29, 20)[3], b'b');
        let (a, b) = (f32::from(b'a') / 255.0, f32::from(b'b') / 255.0);
        let both = ((b + a * (1.0 - b)) * 255.0).round() as u8;
        assert_eq!(pixel(&sample, 10, 20), [0, 0, 0, both]);
    }

    #[test]
    fn pictures_keep_their_colors_over_each_other() {
        let sample = draw(&mut Fonts, COLOR, ("Sp", 20.0), [1, 2, 3], (400, 40)).unwrap();
        assert_eq!(sample.width, 30);
        // Red as it is, not as its coverage dims it: half covered where one
        // is alone, three quarters under two.
        assert_eq!(pixel(&sample, 5, 20), [255, 0, 0, 128]);
        assert_eq!(pixel(&sample, 15, 20), [255, 0, 0, 192]);
        assert_eq!(pixel(&sample, 25, 20), [255, 0, 0, 128]);
    }
}
