//! The band across a pane whose program runs tmux's control mode, its
//! gateway to tmux: a line of its title, as `tmux: work attached`, over a
//! line of the keys that act there, each a key cap and its action, as
//! `esc Detach`, of a panel's background and border, across the pane's
//! grid at its middle.

use lokyr_plugin_sdk::view::TextSize;
use lokyr_render_core::{Color, Item, Rect, Shape};
use lokyr_text_core::FontBackend;

use crate::font::Font;
use crate::layout::Measure;
use crate::tree::Typeset;

/// The room above the title and below the keys, and between them, in
/// points.
const PADDING: f64 = 10.0;

/// The gap between the title's line and the keys', in points.
const GAP: f64 = 6.0;

/// The room around a key cap's text, across and down, in points.
const CAP_PADDING: (f64, f64) = (5.0, 1.0);

/// The radius of a key cap's corners, in points.
const CAP_RADIUS: f64 = 4.0;

/// The gap between a key cap and its action, and between two keys, in
/// points.
const CAP_GAP: (f64, f64) = (6.0, 18.0);

/// The colors of a gateway's band.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// Its background.
    pub fill: Color,
    /// The lines along its top and its bottom.
    pub border: Color,
    /// Its title.
    pub title: Color,
    /// The keys' actions.
    pub action: Color,
    /// A key cap's background.
    pub cap_fill: Color,
    /// A key cap's text.
    pub cap_text: Color,
}

/// What a gateway's band tells: its title, and each key's cap and action.
#[derive(Clone, Copy, Debug)]
pub struct Band<'a> {
    /// The title.
    pub title: &'a str,
    /// The keys, each its cap's text and its action.
    pub keys: &'a [(&'a str, &'a str)],
}

/// The room of the band of `title_line` and `keys_line` points high across
/// `grid`, at its middle, in pixels at `scale`, within the grid: its whole
/// width, of whole pixels; none of a grid too low to hold it.
#[must_use]
pub fn room(grid: Rect, (title_line, keys_line): (f32, f32), scale: f64) -> Option<Rect> {
    let points = 2.0 * PADDING + f64::from(title_line) + GAP + f64::from(keys_line);
    // Casts from floats saturate.
    let height = (points * scale).round().max(1.0) as u32;
    if grid.height < height || grid.width == 0 {
        return None;
    }
    Some(Rect {
        x: grid.x,
        y: grid.y + i32::try_from((grid.height - height) / 2).ok()?,
        width: grid.width,
        height,
    })
}

/// The band of `band` across `grid`, in pixels at `scale`, its text of
/// thin strokes where `dark`: its background and borders, its title of
/// the interface's size and its keys of the small one, each line in the
/// band's middle across; nothing of a grid too low to hold it.
pub fn band<B: FontBackend>(
    grid: Rect,
    band: &Band<'_>,
    look: Look,
    font: &mut Font<B>,
    (scale, dark): (f64, bool),
) -> Vec<Item> {
    font.set_typeset(Typeset::default());
    let (title_width, title_line) = font.text(band.title);
    let title_ascent = font.interface().ascent();
    font.set_text_size(TextSize::Small);
    let keys_line = font.text("X").1;
    let keys_ascent = font.interface().ascent();
    let items = (|| {
        let rect = room(grid, (title_line, keys_line), scale)?;
        let px = |points: f64| (points * scale) as f32;
        let mut shapes = vec![Shape::filled(rect, look.fill)];
        // A hairline along the top and the bottom.
        let hairline = scale.round().max(1.0) as u32;
        for y in [rect.y, rect.y + rect.height as i32 - hairline as i32] {
            shapes.push(Shape::filled(
                Rect {
                    y,
                    height: hairline,
                    ..rect
                },
                look.border,
            ));
        }
        let middle = |width: f32| (rect.x as f32 + (rect.width as f32 - width) / 2.0).round();
        let top = rect.y as f32 + px(PADDING);
        let mut glyphs = Vec::new();
        // The title, of the interface's size.
        font.set_typeset(Typeset::default());
        let (title, _) = font.interface_text(
            band.title,
            (
                middle(title_width * scale as f32),
                top + title_ascent * scale as f32,
            ),
            look.title,
            dark,
        );
        glyphs.extend(title);
        // The keys, of the small size: each cap's text in its rounded box,
        // then its action.
        font.set_text_size(TextSize::Small);
        let widths: Vec<(f32, f32)> = band
            .keys
            .iter()
            .map(|(cap, action)| (font.text(cap).0, font.text(action).0))
            .collect();
        let (across, down) = (px(CAP_PADDING.0), px(CAP_PADDING.1));
        let (inner, between) = (px(CAP_GAP.0), px(CAP_GAP.1));
        let scaled = scale as f32;
        let total: f32 = widths
            .iter()
            .map(|(cap, action)| cap * scaled + 2.0 * across + inner + action * scaled)
            .sum::<f32>()
            + between * widths.len().saturating_sub(1) as f32;
        let line_top = top + title_line * scaled + px(GAP);
        let baseline = (line_top + keys_ascent * scaled).round();
        let mut pen = middle(total);
        for ((cap, action), (cap_width, action_width)) in band.keys.iter().zip(&widths) {
            let cap_box = Rect {
                x: pen.round() as i32,
                y: (line_top - down).round() as i32,
                width: (cap_width * scaled + 2.0 * across).round() as u32,
                height: (keys_line * scaled + 2.0 * down).round() as u32,
            };
            shapes.push(Shape {
                radius: px(CAP_RADIUS),
                ..Shape::filled(cap_box, look.cap_fill)
            });
            let (cap_glyphs, _) =
                font.interface_text(cap, (pen + across, baseline), look.cap_text, dark);
            glyphs.extend(cap_glyphs);
            pen += cap_width * scaled + 2.0 * across + inner;
            let (action_glyphs, _) =
                font.interface_text(action, (pen, baseline), look.action, dark);
            glyphs.extend(action_glyphs);
            pen += action_width * scaled + between;
        }
        Some(vec![Item::Shapes(shapes), Item::Glyphs(glyphs)])
    })();
    // The interface's own size for what draws next.
    font.set_typeset(Typeset::default());
    items.unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(height: u32) -> Rect {
        Rect {
            x: 10,
            y: 20,
            width: 800,
            height,
        }
    }

    #[test]
    fn the_band_lies_across_its_grid_at_its_middle() {
        // Lines of 16 and 14 points: 10 + 16 + 6 + 14 + 10 = 56 points.
        let room = room(grid(600), (16.0, 14.0), 2.0).unwrap();
        assert_eq!((room.x, room.width), (10, 800));
        assert_eq!(room.height, 112);
        assert_eq!(room.y, 20 + (600 - 112) / 2);
        let room = super::room(grid(600), (16.0, 14.0), 1.0).unwrap();
        assert_eq!(room.height, 56);
    }

    #[test]
    fn a_grid_too_low_holds_no_band() {
        assert_eq!(room(grid(111), (16.0, 14.0), 2.0), None);
        assert!(room(grid(112), (16.0, 14.0), 2.0).is_some());
    }
}
