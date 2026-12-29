//! The frames of the animated images: what makes them, what their programs
//! compose, control and delete, how they play, and the memory that they
//! take.

use std::collections::BTreeMap;

use super::*;
use crate::parser::Parser;
use crate::terminal::images::LEAST_CHARGE;
use crate::terminal::{Options, Snapshot};

const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const WHITE: [u8; 4] = [255; 4];
const NONE: [u8; 4] = [0; 4];

/// A terminal of 20 by 6 cells of 10 by 20 pixels, of `memory` bytes for
/// its images.
fn made(memory: usize) -> Terminal {
    let options = Options {
        image_memory: memory,
        ..Options::default()
    };
    let mut terminal = Terminal::new(20, 6, options);
    terminal.set_cell_size(10, 20);
    terminal
}

/// Of memory enough.
fn roomy() -> Terminal {
    made(1 << 24)
}

/// What the terminal replies to the graphics command of `keys` and `data`,
/// between the sequence's ends.
fn run(terminal: &mut Terminal, keys: &str, data: &[u8]) -> String {
    let data = crate::terminal::clipboard::tests_encode(data);
    terminal.feed(format!("\x1b_G{keys};{data}\x1b\\").as_bytes());
    let reply = String::from_utf8(terminal.take_replies()).unwrap();
    let reply = reply.strip_prefix("\x1b_G").unwrap_or(&reply);
    reply.trim_end_matches("\x1b\\").to_owned()
}

/// The pixels of every frame of the image `id`, from the first.
fn frames(terminal: &Terminal, id: u32) -> Vec<Vec<[u8; 4]>> {
    let kept = &terminal.images.kept[&id];
    let size = (kept.image.width, kept.image.height);
    let Some(animation) = &kept.animation else {
        let pixels = image_pixels(&kept.image).unwrap();
        return vec![(0..image_count(size)).map(|at| pixels.at(at)).collect()];
    };
    let frames = animation.frames.iter().map(|frame| match &frame.layer {
        Some(layer) => layer.read(size.0, Area::whole(size)).as_chunks().0.to_vec(),
        None => {
            let pixels = image_pixels(&kept.image).unwrap();
            (0..image_count(size)).map(|at| pixels.at(at)).collect()
        }
    });
    frames.collect()
}

fn image_count((width, height): (u32, u32)) -> usize {
    width as usize * height as usize
}

/// The gaps of the frames of the image `id`, and its current one's number.
fn gaps(terminal: &Terminal, id: u32) -> (Vec<u32>, usize) {
    let animation = terminal.images.kept[&id].animation.as_ref().unwrap();
    let gaps = animation.frames.iter().map(|frame| frame.gap).collect();
    (gaps, animation.current + 1)
}

/// The pixels of the images that the view shows, by their ids.
fn shown(terminal: &mut Terminal) -> BTreeMap<u32, Vec<[u8; 4]>> {
    let mut snapshot = Snapshot::default();
    terminal.snapshot(&mut snapshot);
    let images = snapshot.images().iter().map(|placed| {
        let image = &placed.image;
        let pixels = image_pixels(image).unwrap();
        let count = image_count((image.width, image.height));
        assert_eq!(
            pixels.data.len(),
            count * if pixels.alpha { 4 } else { 3 },
            "whole"
        );
        (image.id, (0..count).map(|at| pixels.at(at)).collect())
    });
    images.collect()
}

/// The first pixel of the image 1, as the view shows it.
fn first(terminal: &mut Terminal) -> [u8; 4] {
    shown(terminal)[&1][0]
}

/// Asserts that what the images count is what they take, and that no
/// frame is over more than it may be.
fn check(terminal: &Terminal) {
    let images = &terminal.images;
    let (mut bytes, mut charged, mut animated) = (0, 0, 0);
    for kept in images.kept.values() {
        bytes += kept.bytes();
        charged += charge(kept.bytes());
        let Some(animation) = &kept.animation else {
            continue;
        };
        animated += 1;
        let mut layers = BTreeMap::new();
        for frame in &animation.frames {
            let mut next = frame.layer.as_ref();
            let (mut under, mut painted, mut walked) = (0, 0, 0);
            while let Some(layer) = next {
                layers.insert(layer.id, layer.bytes());
                painted += layer.runs.iter().map(|&(_, it)| u64::from(it)).sum::<u64>();
                walked += layer.runs.len() as u64;
                next = match &layer.under {
                    Under::Layer(layer) => Some(layer),
                    Under::Color(_) => None,
                };
                under += 1;
            }
            // What the layer tells of its chain.
            if let Some(layer) = &frame.layer {
                let told = (layer.deep + 1, layer.painted, layer.walked);
                assert_eq!(told, (under, painted, walked));
            }
            assert!(under <= DEEPEST + 1);
            assert!(painted <= MOST_PAINTED * kept.image.pixels());
        }
        assert_eq!(animation.bytes, layers.values().sum::<usize>());
        assert!(animation.current < animation.frames.len());
        let of_none = animation.frames.iter().filter(|it| it.layer.is_none());
        let is_whole = animation.bytes == 0 && animation.frames.len() == 1;
        assert_eq!(of_none.count(), usize::from(is_whole));
    }
    assert_eq!(images.bytes, bytes);
    assert_eq!(images.charged, charged);
    assert_eq!(images.animated, animated);
    assert!(images.charged <= images.limit);
}

/// The bytes of `pixels`.
fn of(pixels: &[[u8; 4]]) -> Vec<u8> {
    pixels.concat()
}

/// A terminal that shows the image 1 of two red pixels.
fn red() -> Terminal {
    let mut terminal = roomy();
    let sent = run(&mut terminal, "a=T,i=1,f=32,s=2,v=1", &of(&[RED, RED]));
    assert_eq!(sent, "i=1;OK");
    terminal
}

#[test]
fn a_frame_is_its_pixels_over_a_color_or_over_another_frame() {
    let mut terminal = red();
    // Over nothing, over a color, and over the first frame.
    let pixel = of(&[GREEN]);
    let sent = run(&mut terminal, "a=f,i=1,f=32,s=1,v=1", &pixel);
    assert_eq!(sent, "i=1,r=2;OK");
    let sent = run(
        &mut terminal,
        "a=f,i=1,f=32,s=1,v=1,x=1,Y=4278190335",
        &pixel,
    );
    assert_eq!(sent, "i=1,r=3;OK");
    let sent = run(&mut terminal, "a=f,i=1,f=32,s=1,v=1,c=1,p=9", &pixel);
    assert_eq!(sent, "i=1,p=9,r=4;OK");
    // Of RGB, over that one.
    let sent = run(&mut terminal, "a=f,i=1,f=24,s=1,v=1,x=1,c=4", &[0, 0, 255]);
    assert_eq!(sent, "i=1,r=5;OK");
    let mut all = vec![
        vec![RED, RED],
        vec![GREEN, NONE],
        vec![RED, GREEN],
        vec![GREEN, RED],
        vec![GREEN, BLUE],
    ];
    assert_eq!(frames(&terminal, 1), all);
    assert_eq!(gaps(&terminal, 1), (vec![0, 40, 40, 40, 40], 1));
    check(&terminal);
    // The one that shows is the first, whatever comes.
    assert_eq!(shown(&mut terminal)[&1], all[0]);
    // An edit is over the frame's own pixels, whatever its color and its
    // base say, and leaves its gap, and those made over it, as they were.
    let edit = "a=f,i=1,f=32,s=1,v=1,x=1,r=4,Y=4278190335,c=3";
    assert_eq!(run(&mut terminal, edit, &of(&[WHITE])), "i=1,r=4;OK");
    all[3] = vec![GREEN, WHITE];
    let edit = "a=f,i=1,f=32,s=2,v=1,r=1,z=70";
    assert_eq!(run(&mut terminal, edit, &of(&[BLUE, WHITE])), "i=1,r=1;OK");
    all[0] = vec![BLUE, WHITE];
    assert_eq!(frames(&terminal, 1), all);
    assert_eq!(gaps(&terminal, 1), (vec![70, 40, 40, 40, 40], 1));
    assert_eq!(shown(&mut terminal)[&1], all[0]);
    let edit = "a=f,i=1,f=32,s=2,v=1,r=1";
    assert_eq!(run(&mut terminal, edit, &of(&all[0])), "i=1,r=1;OK");
    assert_eq!(gaps(&terminal, 1).0, [70, 40, 40, 40, 40]);
    // Of a number past the last, one more.
    let more = run(&mut terminal, "a=f,i=1,f=32,s=1,v=1,r=99,z=-1", &pixel);
    assert_eq!(more, "i=1,r=6;OK");
    assert_eq!(gaps(&terminal, 1).0, [70, 40, 40, 40, 40, 0]);
    check(&terminal);
}

#[test]
fn a_frame_s_pixels_blend_or_replace() {
    let mut terminal = red();
    let half = [0, 0, 255, 128];
    let sent = of(&[half, NONE]);
    let mut run = |keys: &str| run(&mut terminal, keys, &sent);
    assert_eq!(run("a=f,i=1,f=32,s=2,v=1,c=1"), "i=1,r=2;OK");
    assert_eq!(run("a=f,i=1,f=32,s=2,v=1,c=1,X=1"), "i=1,r=3;OK");
    assert_eq!(run("a=f,i=1,f=32,s=2,v=1"), "i=1,r=4;OK");
    assert_eq!(run("a=f,i=1,f=32,s=2,v=1,Y=16711808"), "i=1,r=5;OK");
    assert_eq!(run("a=f,i=1,f=32,s=2,v=1,c=1,X=2"), "i=1,r=6;OK");
    let [_, blended, replaced, over_none, over_half, other] = &frames(&terminal, 1)[..] else {
        panic!("six frames");
    };
    assert_eq!(other, blended, "of another `X`");
    assert_eq!(blended[..], [[127, 0, 128, 255], RED]);
    assert_eq!(replaced[..], [half, NONE]);
    assert_eq!(over_none[..], [half, NONE]);
    // Half of blue over half of green, `00ff0080`: three quarters, of two
    // of blue and one of green.
    assert_eq!(over_half[..], [[0, 85, 170, 192], [0, 255, 0, 128]]);
}

#[test]
fn blended_colors_are_those_of_their_shares() {
    for (over, under) in [0, 1, 2, 63, 127, 128, 200, 254, 255]
        .iter()
        .flat_map(|&over| (0..=255).map(move |under| (over, under)))
    {
        let mixed = blend([200, 3, 255, over], [10, 250, 255, under]);
        let (above, below) = (f64::from(over) / 255.0, f64::from(under) / 255.0);
        let whole = above + below * (1.0 - above);
        assert!((f64::from(mixed[3]) - whole * 255.0).abs() <= 0.5 + 1e-9);
        let part = |over: f64, under: f64| (over * above + under * below * (1.0 - above)) / whole;
        if whole > 0.0 {
            for (mixed, wanted) in [
                (mixed[0], part(200.0, 10.0)),
                (mixed[1], part(3.0, 250.0)),
                (mixed[2], 255.0),
            ] {
                assert!((f64::from(mixed) - wanted).abs() <= 0.5 + 1e-9);
            }
        }
    }
}

#[test]
fn a_frame_past_its_image_s_edges_is_cut_and_a_larger_one_refused() {
    let mut terminal = roomy();
    let image = of(&[RED; 9]);
    assert_eq!(run(&mut terminal, "a=t,i=1,f=32,s=3,v=3", &image), "i=1;OK");
    let sent = of(&[[1, 1, 1, 255], [2, 2, 2, 255], [3, 3, 3, 255], WHITE]);
    let keys = "a=f,i=1,f=32,s=2,v=2,c=1,x=2,y=2";
    assert_eq!(run(&mut terminal, keys, &sent), "i=1,r=2;OK");
    let keys = "a=f,i=1,f=32,s=2,v=2,c=1,x=2,y=0";
    assert_eq!(run(&mut terminal, keys, &sent), "i=1,r=3;OK");
    let keys = "a=f,i=1,f=32,s=2,v=2,c=1,x=4294967295,y=3";
    assert_eq!(run(&mut terminal, keys, &sent), "i=1,r=4;OK");
    let mut cut = [vec![RED; 9], vec![RED; 9], vec![RED; 9]];
    cut[0][8] = [1, 1, 1, 255];
    cut[1][2] = [1, 1, 1, 255];
    cut[1][5] = [3, 3, 3, 255];
    assert_eq!(frames(&terminal, 1)[1..], cut);
    for size in ["s=4,v=1", "s=1,v=4"] {
        let told = run(&mut terminal, &format!("a=f,i=1,f=32,{size}"), &sent);
        assert_eq!(told, "i=1,r=5;EINVAL:the frame is larger than its image");
    }
    // Of a base that is not there, but for an edit, which has none.
    let keys = "a=f,i=1,f=32,s=2,v=2,c=5";
    let told = run(&mut terminal, keys, &sent);
    assert_eq!(told, "i=1,r=5;EINVAL:no such frame to make another over");
    let keys = "a=f,i=1,f=32,s=2,v=2,c=5,r=4";
    assert_eq!(run(&mut terminal, keys, &sent), "i=1,r=4;OK");
    // Of no size, of too few pixels, and of no image, or of one unnamed.
    let told = run(&mut terminal, "a=f,i=1,f=32", &[]);
    assert!(told.starts_with("i=1,r=5;EINVAL:"), "{told}");
    let told = run(&mut terminal, "a=f,i=1,f=32,s=2,v=2", &[0; 15]);
    assert!(told.starts_with("i=1,r=5;EINVAL:"), "{told}");
    let told = run(&mut terminal, "a=f,i=8,f=32,s=2,v=2", &sent);
    assert_eq!(told, "i=8;ENOENT:no such image");
    assert_eq!(run(&mut terminal, "a=f,f=32,s=2,v=2", &sent), "");
    assert_eq!(run(&mut terminal, "a=f,i=1,q=1,f=32,s=2,v=2", &sent), "");
    assert_eq!(run(&mut terminal, "a=f,i=1,q=2,f=32,s=9,v=2", &sent), "");
    assert_eq!(frames(&terminal, 1).len(), 5);
    assert_eq!(terminal.kept_images().0, [1]);
    check(&terminal);
}

#[test]
fn an_animation_s_image_is_named_by_its_number_too() {
    let mut terminal = roomy();
    let pixel = of(&[RED]);
    let told = run(&mut terminal, "a=T,I=7,f=32,s=1,v=1", &pixel);
    let id = told.strip_prefix("i=").unwrap();
    let id: u32 = id.strip_suffix(",I=7;OK").unwrap().parse().unwrap();
    let told = run(&mut terminal, "a=f,I=7,f=32,s=1,v=1", &of(&[GREEN]));
    assert_eq!(told, format!("i={id},I=7,r=2;OK"));
    assert_eq!(run(&mut terminal, "a=a,I=7,c=2", &[]), "");
    let told = run(&mut terminal, "a=c,I=7,r=1,c=2", &[]);
    assert_eq!(told, format!("i={id},I=7;OK"));
    assert_eq!(frames(&terminal, id), [[RED], [RED]]);
    assert_eq!(gaps(&terminal, id).1, 2);
    // The newest of the number, once another takes it.
    run(&mut terminal, "a=T,I=7,f=32,s=1,v=1", &pixel);
    let told = run(&mut terminal, "a=f,I=7,f=32,s=1,v=1", &of(&[BLUE]));
    assert_eq!(told, format!("i={},I=7,r=2;OK", id + 1));
    assert_eq!(frames(&terminal, id).len(), 2);
}

/// The PNG of `pixels`, of `colors` and `bits`, `width` pixels wide, of the
/// colors of `palette`.
fn png_of(
    (width, height): (u32, u32),
    (colors, bits): (png::ColorType, png::BitDepth),
    pixels: &[u8],
    palette: Option<(&[u8], &[u8])>,
) -> Vec<u8> {
    let mut data = Vec::new();
    let mut encoder = png::Encoder::new(&mut data, width, height);
    encoder.set_color(colors);
    encoder.set_depth(bits);
    if let Some((colors, alphas)) = palette {
        encoder.set_palette(colors.to_vec());
        encoder.set_trns(alphas.to_vec());
    }
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(pixels).unwrap();
    writer.finish().unwrap();
    data
}

#[test]
fn a_frame_and_its_image_are_pixels_or_a_png_of_any_kind() {
    use png::{BitDepth, ColorType};
    let gray = |light: u8| [light, light, light, 255];
    let (two, eight) = ((2, 1), BitDepth::Eight);
    let palette = Some((&[9, 8, 7, 6, 5, 4][..], &[255, 50][..]));
    let kinds = [
        (ColorType::Rgba, eight, of(&[GREEN, [1, 2, 3, 4]]), None),
        (ColorType::Rgb, eight, vec![0, 255, 0, 1, 2, 3], None),
        (ColorType::Grayscale, eight, vec![7, 200], None),
        (ColorType::GrayscaleAlpha, eight, vec![7, 9, 200, 255], None),
        (ColorType::Grayscale, BitDepth::One, vec![0b0100_0000], None),
        (
            ColorType::Indexed,
            BitDepth::Two,
            vec![0b0001_0000],
            palette,
        ),
        (
            ColorType::Rgb,
            BitDepth::Sixteen,
            [[0x12, 0xff], [0x34, 0], [0x56, 0]].concat().repeat(2),
            None,
        ),
    ];
    let wanted = [
        [GREEN, [1, 2, 3, 4]],
        [GREEN, [1, 2, 3, 255]],
        [gray(7), gray(200)],
        [[7, 7, 7, 9], gray(200)],
        [gray(0), gray(255)],
        [[9, 8, 7, 255], [6, 5, 4, 50]],
        [[0x12, 0x34, 0x56, 255]; 2],
    ];
    for ((colors, bits, pixels, palette), wanted) in kinds.into_iter().zip(wanted) {
        let png = png_of(two, (colors, bits), &pixels, palette);
        // As a frame, of the size that its header tells.
        let mut terminal = red();
        let told = run(&mut terminal, "a=f,i=1,f=100,X=1,s=1,v=9", &png);
        assert_eq!(told, "i=1,r=2;OK", "{colors:?}");
        assert_eq!(frames(&terminal, 1)[1], wanted, "{colors:?}");
        // As the image, whose bytes stay as they came until it has a frame.
        assert_eq!(run(&mut terminal, "a=T,i=1,f=100", &png), "i=1;OK");
        assert_eq!(terminal.kept_images().1, png.len());
        assert_eq!(terminal.images.kept[&1].image.format, ImageFormat::Png);
        let told = run(&mut terminal, "a=f,i=1,f=24,s=1,v=1", &[1, 1, 1]);
        assert_eq!(told, "i=1,r=2;OK", "{colors:?}");
        assert_eq!(frames(&terminal, 1)[0], wanted, "{colors:?}");
        assert_ne!(terminal.images.kept[&1].image.format, ImageFormat::Png);
        assert_eq!(shown(&mut terminal)[&1], wanted, "{colors:?}");
        check(&terminal);
    }
    // One that is larger, or cut, is no frame.
    let png = png_of((3, 1), (ColorType::Grayscale, eight), &[1, 2, 3], None);
    let mut terminal = red();
    let told = run(&mut terminal, "a=f,i=1,f=100", &png);
    assert_eq!(told, "i=1,r=2;EINVAL:the frame is larger than its image");
    let png = png_of(two, (ColorType::Grayscale, eight), &[1, 2], None);
    let told = run(&mut terminal, "a=f,i=1,f=100", &png[..png.len() - 20]);
    assert_eq!(told, "i=1,r=2;EINVAL:the PNG does not decode");
    // Nor is the first of an image cut so, which stays as it was.
    let cut = &png[..png.len() - 20];
    assert_eq!(run(&mut terminal, "a=t,i=2,f=100", cut), "i=2;OK");
    let told = run(&mut terminal, "a=f,i=2,f=24,s=1,v=1", &[1, 1, 1]);
    assert_eq!(told, "i=2,r=2;EINVAL:the PNG does not decode");
    assert_eq!(terminal.kept_images().1, 8 + cut.len());
    check(&terminal);
}

#[test]
fn a_large_png_s_other_chunks_are_not_kept_past_its_first_frame() {
    use png::{BitDepth, ColorType};
    let pixels = [3; 1];
    let png = png_of(
        (1, 1),
        (ColorType::Grayscale, BitDepth::Eight),
        &pixels,
        None,
    );
    // Bytes after its end, as a chunk that says nothing would be.
    let mut large = png.clone();
    large.resize(1 << 20, 0);
    let mut terminal = roomy();
    assert_eq!(run(&mut terminal, "a=t,i=1,f=100", &large), "i=1;OK");
    assert_eq!(terminal.kept_images().1, 1 << 20);
    let told = run(&mut terminal, "a=f,i=1,f=24,s=1,v=1", &[1, 1, 1]);
    assert_eq!(told, "i=1,r=2;OK");
    assert_eq!(terminal.images.kept[&1].image.data.len(), 3);
    assert_eq!(terminal.kept_images().1, 2 * LEAST_CHARGE + 4);
}

#[test]
fn an_image_of_another_protocol_has_no_frames() {
    let mut terminal = roomy();
    let kept = terminal.keep_image(Some(3), (ImageFormat::Jpeg, 1, 1), vec![1; 9], true);
    assert_eq!(kept, Some(3));
    let told = run(&mut terminal, "a=f,i=3,f=24,s=1,v=1", &[1, 1, 1]);
    assert!(told.starts_with("i=3,r=2;EINVAL:the image is of a format"));
    let told = run(&mut terminal, "a=c,i=3,r=1,c=1", &[]);
    assert!(told.starts_with("i=3;EINVAL:"), "{told}");
    check(&terminal);
}

/// The image 1, of 3 by 2 pixels, of three frames: the first red, the
/// others of pixels all apart.
fn three() -> Terminal {
    let mut terminal = roomy();
    let image = of(&[RED; 6]);
    assert_eq!(run(&mut terminal, "a=T,i=1,f=32,s=3,v=2", &image), "i=1;OK");
    for from in [10, 20] {
        let pixels: Vec<_> = (from..from + 6).map(|at| [at, 0, 0, 255]).collect();
        let told = run(&mut terminal, "a=f,i=1,f=32,s=3,v=2", &of(&pixels));
        assert!(told.ends_with(";OK"));
    }
    terminal
}

#[test]
fn a_rectangle_of_a_frame_is_composed_onto_another() {
    let reds = |terminal: &Terminal| -> Vec<Vec<u8>> {
        let frames = frames(terminal, 1);
        let reds = |frame: &Vec<[u8; 4]>| frame.iter().map(|pixel| pixel[0]).collect();
        frames.iter().map(reds).collect()
    };
    // From the source's `X` and `Y` to the other's `x` and `y`.
    let mut terminal = three();
    let keys = "a=c,i=1,r=2,c=3,X=1,Y=1,w=2,h=1";
    assert_eq!(run(&mut terminal, keys, &[]), "i=1;OK");
    let keys = "a=c,i=1,r=3,c=1,X=0,Y=0,x=2,y=1,w=1,h=1";
    assert_eq!(run(&mut terminal, keys, &[]), "i=1;OK");
    let all = [
        vec![255, 255, 255, 255, 255, 14],
        (10..16).collect(),
        vec![14, 15, 22, 23, 24, 25],
    ];
    assert_eq!(reds(&terminal), all);
    // Two of one frame, apart, and a whole one.
    let keys = "a=c,i=1,r=2,c=2,X=2,Y=0,x=0,y=0,w=1,h=2";
    assert_eq!(run(&mut terminal, keys, &[]), "i=1;OK");
    assert_eq!(reds(&terminal)[1], [12, 11, 12, 15, 14, 15]);
    assert_eq!(run(&mut terminal, "a=c,i=1,r=2,c=3", &[]), "i=1;OK");
    assert_eq!(reds(&terminal)[2], reds(&terminal)[1]);
    assert_eq!(reds(&terminal)[0], all[0]);
    check(&terminal);
    // Blended, or in place of what is there.
    let half = of(&[[0, 0, 255, 128], NONE]);
    let told = run(&mut terminal, "a=f,i=1,f=32,s=2,v=1", &half);
    assert_eq!(told, "i=1,r=4;OK");
    let keys = "a=c,i=1,r=4,c=1,w=2,h=1";
    assert_eq!(run(&mut terminal, keys, &[]), "i=1;OK");
    assert_eq!(frames(&terminal, 1)[0][..2], [[127, 0, 128, 255], RED]);
    assert_eq!(run(&mut terminal, &format!("{keys},C=1"), &[]), "i=1;OK");
    assert_eq!(frames(&terminal, 1)[0][..3], [[0, 0, 255, 128], NONE, RED]);
    // The frame that shows changed.
    assert_eq!(shown(&mut terminal)[&1], frames(&terminal, 1)[0]);
    check(&terminal);
}

#[test]
fn a_composition_of_no_frame_or_past_the_edges_changes_nothing() {
    let mut terminal = three();
    let before = frames(&terminal, 1);
    for (keys, told) in [
        ("r=4,c=1", "ENOENT:no such frame to compose from"),
        ("c=1", "ENOENT:no such frame to compose from"),
        ("r=1,c=4", "ENOENT:no such frame to compose onto"),
        ("r=1", "ENOENT:no such frame to compose onto"),
        (
            "r=1,c=2,w=4",
            "EINVAL:the rectangle is past the image's edges",
        ),
        (
            "r=1,c=2,x=1",
            "EINVAL:the rectangle is past the image's edges",
        ),
        (
            "r=1,c=2,Y=1",
            "EINVAL:the rectangle is past the image's edges",
        ),
        (
            "r=1,c=2,X=4294967295,w=1,h=1",
            "EINVAL:the rectangle is past the image's edges",
        ),
        ("r=2,c=2", "EINVAL:the rectangles of one frame overlap"),
        (
            "r=2,c=2,w=2,h=1,X=1",
            "EINVAL:the rectangles of one frame overlap",
        ),
    ] {
        let reply = run(&mut terminal, &format!("a=c,i=1,{keys}"), &[]);
        assert_eq!(reply, format!("i=1;{told}"), "{keys}");
    }
    assert_eq!(frames(&terminal, 1), before);
    // Those that touch do not overlap.
    let touch = "a=c,i=1,r=2,c=2,w=1,h=2,X=1";
    assert_eq!(run(&mut terminal, touch, &[]), "i=1;OK");
    let told = run(&mut terminal, "a=c,i=8,r=1,c=2", &[]);
    assert_eq!(told, "i=8;ENOENT:no such image");
    // An image of one frame alone, onto itself.
    let mut terminal = red();
    let told = run(&mut terminal, "a=c,i=1,r=1,c=2", &[]);
    assert_eq!(told, "i=1;ENOENT:no such frame to compose onto");
    let keys = "a=c,i=1,r=1,c=1,w=1,x=1";
    assert_eq!(run(&mut terminal, keys, &[]), "i=1;OK");
    check(&terminal);
}

/// The image 1 of a red, a green and a blue pixel, a frame each, of `gaps`
/// in milliseconds.
fn colors(gaps: [i32; 3]) -> Terminal {
    let mut terminal = roomy();
    run(&mut terminal, "a=T,i=1,f=32,s=1,v=1,C=1", &of(&[RED]));
    for (pixel, gap) in [GREEN, BLUE].into_iter().zip(&gaps[1..]) {
        let keys = format!("a=f,i=1,f=32,s=1,v=1,z={gap}");
        assert!(run(&mut terminal, &keys, &of(&[pixel])).ends_with(";OK"));
    }
    let keys = format!("a=a,i=1,r=1,z={}", gaps[0]);
    assert_eq!(run(&mut terminal, &keys, &[]), "");
    terminal
}

const fn ms(count: u64) -> Duration {
    Duration::from_millis(count)
}

#[test]
fn an_animation_plays_its_frames_at_their_gaps() {
    let mut terminal = colors([30, 100, 50]);
    let start = Instant::now();
    let at = |terminal: &mut Terminal, after: u64| {
        // As the embedder does, a snapshot before each call.
        first(terminal);
        let next = terminal.play_images(start + ms(after));
        let next = next.map(|due| (due - start).as_millis() as u64);
        (next, first(terminal))
    };
    // Stopped, as it comes.
    assert_eq!(at(&mut terminal, 0), (None, RED));
    assert_eq!(at(&mut terminal, 1000), (None, RED));
    assert_eq!(run(&mut terminal, "a=a,i=1,s=3", &[]), "");
    for (after, next, pixel) in [
        (2000, 2030, RED),
        (2029, 2030, RED),
        (2030, 2130, GREEN),
        // Late, and the next in its own time.
        (2140, 2180, BLUE),
        (2180, 2210, RED),
        // Past a frame whole, and twice round.
        (2311, 2360, BLUE),
        (2760, 2850, GREEN),
        // Past a second, from where it was.
        (3851, 3901, BLUE),
        (3901, 3931, RED),
    ] {
        let seen = at(&mut terminal, after);
        assert_eq!(seen, (Some(next), pixel), "{after}");
    }
    // A second late, still in its time.
    assert_eq!(at(&mut terminal, 4931), (Some(4981), BLUE));
    // Stopped, it stays, and goes on from there.
    run(&mut terminal, "a=a,i=1,s=1", &[]);
    assert_eq!(at(&mut terminal, 5000), (None, BLUE));
    run(&mut terminal, "a=a,i=1,s=3", &[]);
    assert_eq!(at(&mut terminal, 5500), (Some(5550), BLUE));
    assert_eq!(at(&mut terminal, 5550), (Some(5580), RED));
    // A frame's new gap, at once, and one that goes past.
    run(&mut terminal, "a=a,i=1,r=1,z=200", &[]);
    assert_eq!(at(&mut terminal, 5600), (Some(5750), RED));
    run(&mut terminal, "a=a,i=1,r=2,z=-1", &[]);
    assert_eq!(at(&mut terminal, 5750), (Some(5800), BLUE));
    // The one that the program shows, whole.
    run(&mut terminal, "a=a,i=1,c=1", &[]);
    assert_eq!(at(&mut terminal, 5790), (Some(5990), RED));
    // Its own number again changes nothing.
    run(&mut terminal, "a=a,i=1,c=1", &[]);
    assert_eq!(at(&mut terminal, 5800), (Some(5990), RED));
    // Those that are not there change nothing either, nor a frame of no gap
    // told.
    run(&mut terminal, "a=a,i=1,c=4,r=4,z=9", &[]);
    run(&mut terminal, "a=a,i=1,r=1", &[]);
    assert_eq!(at(&mut terminal, 5800), (Some(5990), RED));
    assert_eq!(gaps(&terminal, 1), (vec![200, 0, 50], 1));
    let told = run(&mut terminal, "a=a,i=8,s=3", &[]);
    assert_eq!(told, "i=8;ENOENT:no such image");
}

#[test]
fn an_animation_ends_after_its_loops() {
    let mut terminal = colors([10, 10, 10]);
    let start = Instant::now();
    let played = |terminal: &mut Terminal, from: u64| {
        let mut seen = Vec::new();
        first(terminal);
        for after in 0..20 {
            let next = terminal.play_images(start + ms(from + after * 10));
            seen.push((first(terminal), next.is_some()));
        }
        let still = seen.iter().position(|(_, runs)| !runs);
        let count = still.unwrap_or(seen.len());
        assert!(seen[count..].iter().all(|(pixel, _)| *pixel == BLUE));
        count
    };
    // Played twice, a loop less than the number: six frames, and still at
    // the last.
    run(&mut terminal, "a=a,i=1,s=3,v=3", &[]);
    assert_eq!(played(&mut terminal, 0), 6);
    // Over, it starts again as the program stops and runs it, from where it
    // is.
    run(&mut terminal, "a=a,i=1,s=3", &[]);
    assert_eq!(played(&mut terminal, 1000), 0);
    run(&mut terminal, "a=a,i=1,s=1", &[]);
    run(&mut terminal, "a=a,i=1,s=3", &[]);
    assert_eq!(played(&mut terminal, 2000), 4);
    run(&mut terminal, "a=a,i=1,s=1", &[]);
    run(&mut terminal, "a=a,i=1,s=3,c=1", &[]);
    assert_eq!(played(&mut terminal, 3000), 6);
    // More go on from those played, the one that did not come among them,
    // each frame for its whole time, and 1 has no end.
    run(&mut terminal, "a=a,i=1,v=5", &[]);
    assert_eq!(played(&mut terminal, 3100), 3);
    run(&mut terminal, "a=a,i=1,v=1", &[]);
    assert_eq!(played(&mut terminal, 5000), 20);
}

#[test]
fn an_animation_that_loads_waits_for_its_next_frame() {
    let mut terminal = roomy();
    let start = Instant::now();
    let at = |terminal: &mut Terminal, after: u64| {
        // As the embedder does, a snapshot before each call.
        first(terminal);
        let next = terminal.play_images(start + ms(after));
        let next = next.map(|due| (due - start).as_millis() as u64);
        (next, first(terminal))
    };
    run(&mut terminal, "a=T,i=1,f=32,s=1,v=1", &of(&[RED]));
    run(&mut terminal, "a=a,i=1,s=2,r=1,z=10", &[]);
    assert_eq!(at(&mut terminal, 0), (None, RED));
    let frame = "a=f,i=1,f=32,s=1,v=1,z=10";
    run(&mut terminal, frame, &of(&[GREEN]));
    assert_eq!(at(&mut terminal, 1), (Some(10), RED));
    assert_eq!(at(&mut terminal, 10), (Some(20), GREEN));
    // At the last, whatever the time.
    assert_eq!(at(&mut terminal, 20), (None, GREEN));
    assert_eq!(at(&mut terminal, 45), (None, GREEN));
    // One more, at once, and for its whole time.
    run(&mut terminal, frame, &of(&[BLUE]));
    assert_eq!(at(&mut terminal, 95), (Some(105), BLUE));
    assert_eq!(at(&mut terminal, 105), (None, BLUE));
    // One that shows for no time shows not even as the last.
    run(&mut terminal, "a=f,i=1,f=32,s=1,v=1,z=-1", &of(&[WHITE]));
    assert_eq!(at(&mut terminal, 106), (None, BLUE));
    // All there, it goes round.
    run(&mut terminal, "a=a,i=1,s=3", &[]);
    assert_eq!(at(&mut terminal, 110), (Some(120), RED));
    assert_eq!(at(&mut terminal, 120), (Some(130), GREEN));
    // The first of all that comes late is there at once too, for its whole
    // time.
    let mut terminal = roomy();
    run(&mut terminal, "a=T,i=1,f=32,s=1,v=1", &of(&[RED]));
    run(&mut terminal, "a=a,i=1,s=2,r=1,z=10", &[]);
    assert_eq!(at(&mut terminal, 0), (None, RED));
    run(&mut terminal, frame, &of(&[GREEN]));
    assert_eq!(at(&mut terminal, 500), (Some(510), GREEN));
}

#[test]
fn an_animation_that_shows_nowhere_or_has_one_frame_to_show_is_still() {
    let start = Instant::now();
    // Not displayed.
    let mut terminal = roomy();
    run(&mut terminal, "a=t,i=1,f=32,s=1,v=1", &of(&[RED]));
    run(&mut terminal, "a=f,i=1,f=32,s=1,v=1,z=10", &of(&[GREEN]));
    run(&mut terminal, "a=a,i=1,r=1,z=10,s=3", &[]);
    assert_eq!(shown(&mut terminal), BTreeMap::new());
    assert_eq!(terminal.play_images(start), None);
    // Nothing is known of it before a snapshot shows it.
    assert_eq!(run(&mut terminal, "a=p,i=1,C=1", &[]), "i=1;OK");
    assert_eq!(terminal.play_images(start), None);
    assert_eq!(first(&mut terminal), RED);
    assert_eq!(terminal.play_images(start), Some(start + ms(10)));
    assert_eq!(terminal.play_images(start + ms(10)), Some(start + ms(20)));
    // Above the view, or on the other screen, it goes nowhere.
    terminal.feed(b"\x1b[?1049h");
    assert_eq!(shown(&mut terminal), BTreeMap::new());
    assert_eq!(terminal.play_images(start + ms(20)), None);
    terminal.feed(b"\x1b[?1049l");
    assert_eq!(first(&mut terminal), GREEN);
    assert_eq!(terminal.play_images(start + ms(20)), Some(start + ms(30)));
    terminal.feed(b"\r\n\n\n\n\n\n\n");
    assert_eq!(shown(&mut terminal), BTreeMap::new());
    assert_eq!(terminal.play_images(start + ms(30)), None);
    terminal.scroll_viewport(crate::terminal::Scroll::Top);
    assert_eq!(first(&mut terminal), RED);
    // A long time after, from the frame that it was at.
    let late = start + ms(9000);
    assert_eq!(terminal.play_images(late), Some(late + ms(10)));
    assert_eq!(first(&mut terminal), GREEN);
    // Of no other frame of a gap, it stays; its own has none.
    for (gaps, stays) in [([0, -1, -1], RED), ([40, -1, -1], RED)] {
        let mut terminal = colors(gaps);
        run(&mut terminal, "a=a,i=1,s=3", &[]);
        assert_eq!(first(&mut terminal), stays);
        for after in [0, 40, 5000] {
            assert_eq!(terminal.play_images(start + ms(after)), None);
            assert_eq!(first(&mut terminal), stays);
        }
    }
    // The first, of no gap, shows for no time once it runs.
    let mut terminal = colors([0, 10, -1]);
    run(&mut terminal, "a=a,i=1,s=3", &[]);
    assert_eq!(first(&mut terminal), RED);
    let _ = terminal.play_images(start);
    assert_eq!(first(&mut terminal), GREEN);
    // Of none animated, nothing.
    let mut terminal = red();
    assert_eq!(first(&mut terminal), RED);
    assert_eq!(terminal.play_images(start), None);
}

#[test]
fn many_animations_tell_the_first_that_is_due() {
    let mut terminal = roomy();
    let start = Instant::now();
    for (id, gap) in [(1, 70), (2, 30), (3, 50)] {
        run(
            &mut terminal,
            &format!("a=T,i={id},f=32,s=1,v=1"),
            &of(&[RED]),
        );
        let keys = format!("a=f,i={id},f=32,s=1,v=1,z={gap}");
        run(&mut terminal, &keys, &of(&[GREEN]));
        run(&mut terminal, &format!("a=a,i={id},r=1,z={gap},s=3"), &[]);
    }
    shown(&mut terminal);
    for (after, next) in [(0, 30), (30, 50), (50, 60), (60, 70), (70, 90)] {
        let due = terminal.play_images(start + ms(after));
        assert_eq!(due, Some(start + ms(next)), "{after}");
    }
    let colors: Vec<_> = shown(&mut terminal).values().map(|it| it[0]).collect();
    assert_eq!(colors, [GREEN, RED, GREEN]);
    // One that is deleted is due no more.
    run(&mut terminal, "a=d,d=I,i=2", &[]);
    shown(&mut terminal);
    let due = terminal.play_images(start + ms(90));
    assert_eq!(due, Some(start + ms(100)));
    check(&terminal);
}

#[test]
fn a_frame_deleted_leaves_the_one_that_shows_or_the_next() {
    // The number to delete, the current one's, and what is left.
    for (keys, current, left, shows) in [
        ("r=1", 1, vec![GREEN, BLUE], GREEN),
        ("r=2", 1, vec![RED, BLUE], RED),
        ("r=2", 2, vec![RED, BLUE], BLUE),
        ("r=1", 3, vec![GREEN, BLUE], BLUE),
        ("r=3", 3, vec![RED, GREEN], GREEN),
        ("r=9", 1, vec![RED, GREEN], RED),
        ("x=1", 2, vec![GREEN, BLUE], GREEN),
    ] {
        let mut terminal = colors([10, 20, 30]);
        run(&mut terminal, &format!("a=a,i=1,c={current}"), &[]);
        assert_eq!(run(&mut terminal, &format!("a=d,d=f,i=1,{keys}"), &[]), "");
        let frames: Vec<_> = frames(&terminal, 1).concat();
        assert_eq!(frames, left, "{keys} at {current}");
        assert_eq!(first(&mut terminal), shows, "{keys} at {current}");
        check(&terminal);
    }
    // The one that takes its place shows for its whole time, and one that
    // shows on for what is left of its own.
    let start = Instant::now();
    for (keys, due) in [("r=1", 25), ("r=2", 10), ("r=3", 10)] {
        let mut terminal = colors([10, 20, 30]);
        run(&mut terminal, "a=a,i=1,s=3", &[]);
        first(&mut terminal);
        assert_eq!(terminal.play_images(start), Some(start + ms(10)));
        run(&mut terminal, &format!("a=d,d=f,i=1,{keys}"), &[]);
        first(&mut terminal);
        let next = terminal.play_images(start + ms(5));
        assert_eq!(next, Some(start + ms(due)), "{keys}");
    }
    // One made over a deleted one stays as it was.
    let mut terminal = red();
    run(&mut terminal, "a=f,i=1,f=32,s=1,v=1,c=1", &of(&[GREEN]));
    run(&mut terminal, "a=f,i=1,f=32,s=1,v=1,x=1,c=2", &of(&[BLUE]));
    let before = terminal.kept_images().1;
    run(&mut terminal, "a=d,d=F,i=1,r=2", &[]);
    assert_eq!(terminal.kept_images().1, before, "still under the other");
    run(&mut terminal, "a=d,d=F,i=1,r=1", &[]);
    assert_eq!(frames(&terminal, 1), [[GREEN, BLUE]]);
    check(&terminal);
    // The last of all stays, but for the upper case, which takes the image.
    run(&mut terminal, "a=d,d=f,i=1", &[]);
    assert_eq!(shown(&mut terminal)[&1], [GREEN, BLUE]);
    run(&mut terminal, "a=d,d=F,i=1", &[]);
    assert_eq!(shown(&mut terminal), BTreeMap::new());
    assert_eq!(terminal.kept_images(), (vec![], 0));
    assert_eq!(terminal.images.charged, 0);
    // An image of no frames, and one that is not there.
    let mut terminal = red();
    run(&mut terminal, "a=d,d=f,i=1", &[]);
    assert_eq!(terminal.kept_images().0, [1]);
    let told = run(&mut terminal, "a=d,d=F,i=2", &[]);
    assert_eq!((told.as_str(), terminal.kept_images().0.len()), ("", 1));
    run(&mut terminal, "a=d,d=F,i=1", &[]);
    assert!(terminal.kept_images().0.is_empty());
}

#[test]
fn frames_count_the_pixels_that_they_change() {
    let mut terminal = roomy();
    let (width, height) = (100, 50);
    let image = [9, 9, 9].repeat(width * height);
    run(&mut terminal, "a=T,i=1,f=24,s=100,v=50", &image);
    assert_eq!(terminal.kept_images().1, image.len());
    run(&mut terminal, "a=f,i=1,f=24,s=1,v=1,c=1", &[1, 2, 3]);
    // The first, whole, one pixel, and the one that shows.
    let runs = size_of::<(u32, u32)>();
    let whole = width * height * 4;
    let one = image.len() + runs + LEAST_CHARGE + whole;
    assert_eq!(terminal.kept_images().1, one);
    // A whole frame of the first's pixels, but for a row.
    let mut next = image.clone();
    next[300..600].fill(7);
    run(&mut terminal, "a=f,i=1,f=24,s=100,v=50,c=1", &next);
    assert_eq!(terminal.kept_images().1, one + LEAST_CHARGE);
    next[300..3300].fill(5);
    run(&mut terminal, "a=f,i=1,f=24,s=100,v=50,c=1", &next);
    let ten = one + LEAST_CHARGE + 3000 + runs;
    assert_eq!(terminal.kept_images().1, ten);
    // Of alpha, four bytes a pixel.
    let clear = [5, 5, 5, 0].repeat(1000);
    let keys = "a=f,i=1,f=32,s=100,v=10,c=4,X=1,y=1";
    run(&mut terminal, keys, &clear);
    assert_eq!(terminal.kept_images().1, ten + 4000 + runs);
    check(&terminal);
    // Edited, the pixels that change over those that were there.
    run(&mut terminal, "a=f,i=1,f=24,s=100,v=50,r=5", &image);
    let edited = ten + 4000 + runs + 3000 + runs;
    assert_eq!(terminal.kept_images().1, edited);
    // Every pixel, in place of them.
    let other = [6, 6, 6].repeat(width * height);
    run(&mut terminal, "a=f,i=1,f=24,s=100,v=50,r=5", &other);
    assert_eq!(terminal.kept_images().1, ten + image.len() + runs);
    // Sent again, an image of one frame.
    run(&mut terminal, "a=t,i=1,f=24,s=100,v=50", &image);
    assert_eq!(terminal.kept_images().1, image.len());
    assert_eq!(terminal.images.animated, 0);
    check(&terminal);
}

#[test]
fn a_layer_s_runs_join_over_a_few_pixels_alike() {
    let changed = |pixels: &[usize]| {
        let mut row = [0; 12 * 4];
        for at in pixels {
            row[at * 4 + 3] = 1;
        }
        let mut painter = Painter::default();
        painter.add_row(12, &row, &[0; 12 * 4]);
        painter.runs
    };
    assert_eq!(changed(&[]), []);
    assert_eq!(changed(&[0]), [(12, 1)]);
    assert_eq!(changed(&[1, 2, 5, 11]), [(13, 5), (5, 1)]);
    assert_eq!(changed(&[1, 5, 8]), [(13, 1), (3, 4)]);
}

#[test]
fn a_frame_over_one_of_rgb_that_shows_is_whole() {
    let mut terminal = roomy();
    let image = [[1, 2, 3], [4, 5, 6]].concat();
    run(&mut terminal, "a=T,i=1,f=24,s=2,v=1", &image);
    run(&mut terminal, "a=f,i=1,f=32,s=1,v=1,x=1,c=1", &of(&[GREEN]));
    run(&mut terminal, "a=f,i=1,f=24,s=1,v=1,c=2", &[7, 8, 9]);
    let wanted = [
        [[1, 2, 3, 255], [4, 5, 6, 255]],
        [[1, 2, 3, 255], GREEN],
        [[7, 8, 9, 255], GREEN],
    ];
    for at in [1, 2, 3, 2, 3, 1, 3] {
        run(&mut terminal, &format!("a=a,i=1,c={at}"), &[]);
        assert_eq!(shown(&mut terminal)[&1], wanted[at - 1], "{at}");
    }
}

#[test]
fn a_frame_is_drawn_once_however_many_snapshots_show_it() {
    let mut terminal = colors([10, 20, 30]);
    let image = |terminal: &mut Terminal| {
        let mut snapshot = Snapshot::default();
        terminal.snapshot(&mut snapshot);
        Arc::clone(&snapshot.images()[0].image)
    };
    let one = image(&mut terminal);
    assert!(Arc::ptr_eq(&one, &image(&mut terminal)));
    run(&mut terminal, "a=a,i=1,c=2", &[]);
    let two = image(&mut terminal);
    assert!(!Arc::ptr_eq(&one, &two));
    // A frame that does not show changes nothing of it.
    run(&mut terminal, "a=c,i=1,r=2,c=3", &[]);
    assert!(Arc::ptr_eq(&two, &image(&mut terminal)));
    // Two placements show the same.
    assert_eq!(run(&mut terminal, "a=p,i=1,p=3", &[]), "i=1,p=3;OK");
    let mut snapshot = Snapshot::default();
    terminal.snapshot(&mut snapshot);
    let images = snapshot.images();
    assert_eq!(images.len(), 2);
    assert!(images.iter().all(|it| Arc::ptr_eq(&it.image, &two)));
}

#[test]
fn frames_make_room_of_other_images_and_never_of_their_own() {
    // Two images of 4000 bytes, of a memory of 12 KiB.
    let mut terminal = made(12 << 10);
    let image = [9; 4000];
    for id in [1, 2] {
        run(&mut terminal, &format!("a=T,i={id},f=32,s=20,v=50"), &image);
    }
    // The first's frames, whole, of 3 bytes a pixel: 3000 and the one that
    // shows, then the frame.
    let opaque = [8; 3000];
    let keys = "a=f,i=1,f=24,s=20,v=50";
    assert_eq!(run(&mut terminal, keys, &opaque), "i=1,r=2;OK");
    assert_eq!(terminal.kept_images().0, [1], "the other makes room");
    check(&terminal);
    // Past the memory, refused, and nothing changes.
    let before = (frames(&terminal, 1), terminal.kept_images());
    let told = run(&mut terminal, keys, &opaque);
    assert_eq!(told, format!("i=1,r=3;{NO_ROOM}"));
    assert_eq!((frames(&terminal, 1), terminal.kept_images()), before);
    // One of few pixels still fits, and another image takes no less than
    // the oldest's place.
    let small = "a=f,i=1,f=24,s=1,v=1,c=1";
    assert_eq!(run(&mut terminal, small, &[1; 3]), "i=1,r=3;OK");
    check(&terminal);
    run(&mut terminal, "a=t,i=2,f=32,s=20,v=50", &image);
    assert_eq!(terminal.kept_images().0, [2]);
    check(&terminal);
    // Frames alike take room too, and end.
    let mut terminal = made(20 << 10);
    run(&mut terminal, "a=T,i=1,f=24,s=1,v=1", &[1; 3]);
    let same = "a=f,i=1,f=24,s=1,v=1,c=1";
    let taken = (0..40)
        .take_while(|_| run(&mut terminal, same, &[1; 3]).ends_with(";OK"))
        .count();
    assert_eq!(taken, 18);
    check(&terminal);
    // An image that its frames alone would not fit has none, and none of
    // the others goes.
    let mut terminal = made(8 << 10);
    run(&mut terminal, "a=T,i=1,f=24,s=1,v=1", &[1; 3]);
    run(&mut terminal, "a=T,i=2,f=24,s=20,v=100", &[8; 6000]);
    for keys in ["a=f,i=2,f=24,s=1,v=1", "a=c,i=2,r=1,c=1,w=1,h=1,x=1"] {
        let told = run(&mut terminal, keys, &[1; 3]);
        assert!(told.ends_with(NO_ROOM), "{told}");
    }
    assert_eq!(terminal.kept_images().0, [1, 2]);
    check(&terminal);
    // Nor is it decoded again at each command, whose work would stop the
    // parser, as its first refusal's did.
    let image = |gray: u8| {
        let kind = (png::ColorType::Grayscale, png::BitDepth::Eight);
        let data = png_of((512, 512), kind, &vec![gray; 512 * 512], None);
        let data = crate::terminal::clipboard::tests_encode(&data);
        format!("\x1b_Ga=T,i=1,q=2,f=100;{data}\x1b\\").into_bytes()
    };
    let mut terminal = made(512 * 512 * 6);
    assert_eq!(stops(&mut terminal, &image(1)), []);
    let frame = b"\x1b_Ga=f,i=1,q=2,f=24,s=1,v=1;AAAA\x1b\\".repeat(20);
    assert_eq!(stops(&mut terminal, &frame), []);
    assert_eq!(terminal.kept_images().0, [1]);
    // Another in its place is looked at anew.
    let work = terminal.images.worked;
    assert_eq!(stops(&mut terminal, &image(2)), []);
    assert_eq!(stops(&mut terminal, &frame), []);
    assert_eq!(terminal.images.worked, work + 512 * 512);
}

#[test]
fn a_frame_s_layers_stay_few_however_many_edits() {
    let mut terminal = roomy();
    run(&mut terminal, "a=T,i=1,f=24,s=8,v=8", &[0; 192]);
    let mut wanted = vec![[0, 0, 0, 255]; 64];
    run(&mut terminal, "a=f,i=1,f=24,s=1,v=1,c=1", &[0; 3]);
    let mut most = 0;
    for at in 0..1000_u32 {
        let (x, y) = (at * 5 % 8, at * 3 % 8);
        let pixel = [at as u8, (at >> 8) as u8, 7];
        wanted[(y * 8 + x) as usize] = [pixel[0], pixel[1], 7, 255];
        let keys = format!("a=f,i=1,f=24,s=1,v=1,r=2,x={x},y={y}");
        assert_eq!(run(&mut terminal, &keys, &pixel), "i=1,r=2;OK");
        most = most.max(terminal.kept_images().1);
        check(&terminal);
    }
    assert_eq!(frames(&terminal, 1)[1], wanted);
    // As many layers as a chain has, and the one more that ends it.
    assert_eq!(most, (DEEPEST as usize + 2) * LEAST_CHARGE + 256);
    // Nor do edits of most of its pixels, all but one.
    for at in 0..100_u8 {
        let keys = "a=f,i=1,f=24,s=8,v=8,r=2,c=1";
        let mut pixels = vec![at; 192];
        pixels[..3].copy_from_slice(&[7, 7, 7]);
        assert_eq!(run(&mut terminal, keys, &pixels), "i=1,r=2;OK");
        check(&terminal);
    }
}

#[test]
fn a_frame_comes_in_chunks_or_of_a_file() {
    let mut terminal = red();
    // In chunks, of which the first alone has the keys, but its action.
    let pixels = of(&[GREEN, BLUE]);
    let told = run(&mut terminal, "a=f,i=1,f=32,s=2,v=1,z=9,m=1", &pixels[..3]);
    assert_eq!(told, "");
    assert_eq!(run(&mut terminal, "a=f,m=1", &pixels[3..6]), "");
    assert_eq!(run(&mut terminal, "a=f,m=0", &pixels[6..]), "i=1,r=2;OK");
    assert_eq!(frames(&terminal, 1)[1], [GREEN, BLUE]);
    assert_eq!(gaps(&terminal, 1).0, [0, 9]);
    // Compressed.
    let packed = miniz_oxide::deflate::compress_to_vec_zlib(&pixels, 6);
    let told = run(&mut terminal, "a=f,i=1,f=32,s=2,v=1,o=z", &packed);
    assert_eq!(told, "i=1,r=3;OK");
    assert_eq!(frames(&terminal, 1)[2], [GREEN, BLUE]);

    // Of a file, which the embedder reads, whose keys are looked at first.
    let options = Options {
        image_files: true,
        ..Options::default()
    };
    let mut terminal = Terminal::new(20, 6, options);
    let mut parser = Parser::new();
    let replied = |terminal: &mut Terminal| String::from_utf8(terminal.take_replies()).unwrap();
    parser.advance(&mut terminal, b"\x1b_Ga=t,i=1,f=24,s=1,v=1;AAAA\x1b\\");
    replied(&mut terminal);
    for (keys, told) in [
        ("i=2,s=1,v=1", "i=2;ENOENT:no such image"),
        ("i=1,s=2,v=1", "i=1,r=2;EINVAL:the frame is larger"),
        ("i=1,s=1,v=1,c=2", "i=1,r=2;EINVAL:no such frame"),
    ] {
        let command = format!("\x1b_Ga=f,f=32,t=t,{keys};L2E=\x1b\\");
        parser.advance(&mut terminal, command.as_bytes());
        assert_eq!(terminal.take_image_file(), None, "{keys}");
        let reply = replied(&mut terminal);
        assert!(reply.starts_with(&format!("\x1b_G{told}")), "{reply}");
    }
    let command = b"\x1b_Ga=f,f=32,t=s,i=1,s=1,v=1;L2E=\x1b\\";
    for (data, told) in [
        (Some(of(&[GREEN])), "i=1,r=2;OK"),
        (None, "i=1,r=3;EBADF:"),
        (Some(vec![1, 2]), "i=1,r=3;EBADF:"),
    ] {
        parser.advance(&mut terminal, command);
        let file = terminal.take_image_file().unwrap();
        assert_eq!((file.name.as_slice(), file.most), (&b"/a"[..], 4));
        terminal.give_image_file(data);
        let reply = replied(&mut terminal);
        assert!(reply.starts_with(&format!("\x1b_G{told}")), "{reply}");
    }
    assert_eq!(frames(&terminal, 1), [[[0, 0, 0, 255]], [GREEN]]);
}

#[test]
fn a_reset_and_a_deletion_take_the_frames() {
    for bytes in [&b"\x1bc"[..], b"\x1b_Ga=d,d=A\x1b\\"] {
        let mut terminal = colors([10, 20, 30]);
        run(&mut terminal, "a=a,i=1,s=3", &[]);
        shown(&mut terminal);
        terminal.feed(bytes);
        assert_eq!(shown(&mut terminal), BTreeMap::new());
        assert_eq!(terminal.play_images(Instant::now()), None);
        assert_eq!(terminal.kept_images(), (vec![], 0));
        assert_eq!(terminal.images.animated, 0);
    }
}

/// Where the parser stops in `bytes`, for no file.
fn stops(terminal: &mut Terminal, bytes: &[u8]) -> Vec<usize> {
    let mut parser = Parser::new();
    let mut stops = Vec::new();
    let mut from = 0;
    while let Some(stopped) = parser.advance_until(terminal, &bytes[from..], None) {
        let crate::parser::Stop::Held(taken) = stopped else {
            panic!("{stopped:?}")
        };
        assert_eq!(terminal.take_image_file(), None);
        from += taken;
        stops.push(from);
    }
    stops
}

/// The command that shows the image 1, white, of [`SIDE`] by `SIDE` pixels,
/// a quarter of the work that stops the parser.
fn large() -> Vec<u8> {
    let image = "////".repeat((SIDE * SIDE) as usize);
    format!("\x1b_Ga=T,i=1,q=2,f=24,s={SIDE},v={SIDE};{image}\x1b\\").into_bytes()
}

const SIDE: u32 = 512;

#[test]
fn the_parser_stops_after_much_work_on_frames() {
    let mut terminal = roomy();
    assert_eq!(stops(&mut terminal, &large()), []);
    // The first frame of the image's own, then small ones, no more.
    let small = b"\x1b_Ga=f,i=1,q=2,f=24,s=1,v=1,c=1;AAAA\x1b\\".repeat(1000);
    assert_eq!(stops(&mut terminal, &small), []);
    // Those that compose every pixel, then text, a stop after each fourth:
    // the first of them sooner, as the work before counts, of the string's
    // terminator the escape alone.
    let compose = b"\x1b_Ga=c,i=1,q=2,r=1,c=2\x1b\\";
    let mut bytes = compose.repeat(12);
    bytes.extend_from_slice(b"after");
    let seen = stops(&mut terminal, &bytes);
    assert_eq!(seen, [3, 7, 11].map(|count| count * compose.len() - 1));
    assert!(terminal.row_text(terminal.cursor().y).ends_with("after"));
    // The first command that is refused for an image's room works too, and
    // any other string after a stop goes on.
    let mut terminal = made(7 << 18);
    let mut refused = large();
    refused.extend_from_slice(b"\x1b_Ga=c,i=1,q=2,r=1,c=1,w=1,h=1,x=1\x1b\\");
    let mut bytes = refused.repeat(4);
    bytes.extend_from_slice(&b"\x1b_other\x1b\\".repeat(3));
    assert_eq!(stops(&mut terminal, &bytes), [4 * refused.len() - 1]);
    assert_eq!(frames(&terminal, 1).len(), 1);
}

#[test]
fn the_work_on_frames_is_that_of_all_that_they_read() {
    let quiet = |keys: &str, data: &[u8]| {
        let data = crate::terminal::clipboard::tests_encode(data);
        format!("\x1b_G{keys},i=1,q=2;{data}\x1b\\").into_bytes()
    };
    // A second frame of 65,536 runs, each a pixel of four.
    let pixels: Vec<_> = (0..SIDE * SIDE)
        .map(|at| if at % 4 == 0 { RED } else { WHITE })
        .collect();
    let whole = format!("f=32,s={SIDE},v={SIDE}");
    let second = quiet(&format!("a=f,{whole},c=1"), &of(&pixels));
    let runs = (SIDE * SIDE / 4) as usize;
    let mut terminal = roomy();
    stops(&mut terminal, &large());
    assert_eq!(stops(&mut terminal, &second), []);
    let layer = Arc::clone(
        terminal.images.kept[&1]
            .animation
            .as_ref()
            .unwrap()
            .layer(2)
            .unwrap(),
    );
    assert_eq!((layer.runs.len(), layer.walked), (runs, runs as u64 + 1));
    drop(layer);
    // Frames of a pixel over it, some 16 of which make a stop, then
    // compositions of a pixel of it onto another, which alone read it.
    let edits = quiet("a=f,f=24,s=1,v=1,c=2", &[1; 3]).repeat(40);
    let seen = stops(&mut terminal, &edits).len();
    assert!((2..=3).contains(&seen), "{seen}");
    let compose = quiet("a=c,r=2,c=1,w=1,h=1", &[]).repeat(40);
    let seen = stops(&mut terminal, &compose).len();
    assert!((2..=3).contains(&seen), "{seen}");
    // A chain of a pixel each is read whole where it ends, each 65 edits.
    let mut terminal = roomy();
    stops(&mut terminal, &large());
    stops(&mut terminal, &quiet("a=f,f=24,s=1,v=1,c=1", &[1; 3]));
    let edits: Vec<u8> = (0..600)
        .flat_map(|at: u32| quiet("a=f,f=24,s=1,v=1,r=2", &at.to_be_bytes()[1..]))
        .collect();
    let seen = stops(&mut terminal, &edits).len();
    assert!((2..=3).contains(&seen), "{seen}");
    // A PNG is decoded before it fails.
    let mut png = png_of(
        (SIDE, SIDE),
        (png::ColorType::Grayscale, png::BitDepth::Eight),
        &vec![7; (SIDE * SIDE) as usize],
        None,
    );
    png.truncate(png.len() - 20);
    let mut terminal = roomy();
    stops(&mut terminal, &large());
    let cut = quiet("a=f,f=100", &png).repeat(8);
    assert_eq!(stops(&mut terminal, &cut).len(), 2);
    assert!(terminal.images.kept[&1].animation.is_none());
}

/// `over` over `under` by the shares of their alphas, as real numbers.
fn mix(over: [u8; 4], under: [u8; 4]) -> [u8; 4] {
    let share = |part: u8| f64::from(part) / 255.0;
    let (above, below) = (share(over[3]), share(under[3]) * (1.0 - share(over[3])));
    let whole = above + below;
    if over[3] == 0 {
        return under;
    }
    let part = |at: usize| {
        let sum = f64::from(over[at]) * above + f64::from(under[at]) * below;
        (sum / whole).round() as u8
    };
    [part(0), part(1), part(2), (whole * 255.0).round() as u8]
}

/// A chain of numbers of xorshift, the same at each run.
struct Random(u64);

impl Random {
    fn below(&mut self, below: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % u64::from(below)) as u32
    }

    /// `count` pixels of few colors, so that many are alike.
    fn pixels(&mut self, count: u32) -> Vec<[u8; 4]> {
        let few = self.below(3) + 1;
        let color = |_| {
            let alpha = [255, 255, 128, 3, 0][self.below(5) as usize];
            [self.below(few) as u8 * 80, 9, 200, alpha]
        };
        (0..count).map(color).collect()
    }
}

#[test]
fn any_commands_leave_the_frames_of_whole_ones() {
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    // The image 1's frames, each every pixel, and the current one's place.
    let (mut width, mut height) = (0, 0);
    let mut model: Vec<Vec<[u8; 4]>> = Vec::new();
    let mut current = 0;
    let mut terminal = roomy();
    let (mut deepest, mut most, mut refused) = (0, 0, 0);
    for step in 0..6000 {
        let action = if model.is_empty() { 0 } else { step % 97 };
        if action == 0 {
            (width, height) = (step % 9 + 1, step % 7 + 1);
            let image = random.pixels(width * height);
            let keys = format!("a=T,i=1,f=32,s={width},v={height},C=1");
            assert_eq!(run(&mut terminal, &keys, &of(&image)), "i=1;OK");
            (model, current) = (vec![image], 0);
        }
        let count = model.len() as u32;
        match random.below(12) {
            0 => {
                let number = random.below(count + 2);
                run(&mut terminal, &format!("a=d,d=f,i=1,r={number}"), &[]);
                if count > 1 {
                    let at = number.clamp(1, count) as usize - 1;
                    model.remove(at);
                    if at < current || current == model.len() {
                        current -= 1;
                    }
                }
            }
            1 => {
                let number = random.below(count + 2);
                run(&mut terminal, &format!("a=a,i=1,c={number}"), &[]);
                if (1..=count).contains(&number) {
                    current = number as usize - 1;
                }
            }
            2..=4 => {
                let (from, onto) = (random.below(count + 1), random.below(count + 1));
                let (w, h) = (random.below(width) + 1, random.below(height) + 1);
                let mut place = || (random.below(width - w + 1), random.below(height - h + 1));
                let ((from_x, from_y), (x, y)) = (place(), place());
                let replaces = random.below(2);
                let keys = format!(
                    "a=c,i=1,r={from},c={onto},X={from_x},Y={from_y},x={x},y={y},w={w},h={h},C={replaces}"
                );
                let told = run(&mut terminal, &keys, &[]);
                let apart = x.abs_diff(from_x) >= w || y.abs_diff(from_y) >= h;
                if from == 0 || onto == 0 || (from == onto && !apart) {
                    assert_ne!(told, "i=1;OK", "{keys}");
                    refused += 1;
                } else {
                    assert_eq!(told, "i=1;OK", "{keys}");
                    for (down, right) in (0..h).flat_map(|y| (0..w).map(move |x| (y, x))) {
                        let at = |x: u32, y: u32| ((y + down) * width + x + right) as usize;
                        let over = model[from as usize - 1][at(from_x, from_y)];
                        let under = &mut model[onto as usize - 1][at(x, y)];
                        *under = if replaces == 1 {
                            over
                        } else {
                            mix(over, *under)
                        };
                    }
                }
            }
            _ => {
                let (w, h) = (random.below(width) + 1, random.below(height) + 1);
                let (x, y) = (random.below(width + 1), random.below(height + 1));
                // Another, or an edit, of one of the last more often.
                let number = if random.below(3) > 0 {
                    0
                } else {
                    random.below(count + 2)
                };
                let over = if random.below(2) == 0 {
                    count
                } else {
                    random.below(count + 1)
                };
                let replaces = random.below(2);
                let color = [0_u32, 0xff00_0080, 0x0102_03ff][random.below(3) as usize];
                let sent = random.pixels(w * h);
                let keys = format!(
                    "a=f,i=1,f=32,s={w},v={h},x={x},y={y},r={number},c={over},X={replaces},Y={color}"
                );
                let told = run(&mut terminal, &keys, &of(&sent));
                let at = match number {
                    1.. if number <= count => number as usize - 1,
                    _ => {
                        model.push(match over {
                            0 => vec![color.to_be_bytes(); (width * height) as usize],
                            _ => model[over as usize - 1].clone(),
                        });
                        count as usize
                    }
                };
                assert_eq!(told, format!("i=1,r={};OK", at + 1), "{keys}");
                for (down, right) in (0..h).flat_map(|y| (0..w).map(move |x| (y, x))) {
                    if x + right < width && y + down < height {
                        let over = sent[(down * w + right) as usize];
                        let under = &mut model[at][((y + down) * width + x + right) as usize];
                        *under = if replaces == 1 {
                            over
                        } else {
                            mix(over, *under)
                        };
                    }
                }
            }
        }
        assert_eq!(frames(&terminal, 1), model, "at {step}");
        assert_eq!(current_place(&terminal), current, "at {step}");
        // Not at each one, so that a frame changes more than once between.
        if random.below(3) == 0 {
            assert_eq!(shown(&mut terminal)[&1], model[current], "at {step}");
        }
        check(&terminal);
        most = most.max(model.len());
        if let Some(animation) = &terminal.images.kept[&1].animation {
            let layers = animation.frames.iter().filter_map(|it| it.layer.as_ref());
            deepest = deepest.max(layers.map(|layer| layer.deep).max().unwrap_or(0));
        }
    }
    assert!(deepest > 10 && most > 20 && refused > 50);
}

/// The place of the current frame of the image 1.
fn current_place(terminal: &Terminal) -> usize {
    let animation = &terminal.images.kept[&1].animation;
    animation.as_ref().map_or(0, |animation| animation.current)
}
