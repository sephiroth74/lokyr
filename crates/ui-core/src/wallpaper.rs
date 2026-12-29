//! The image in a window's background: where it goes in the window, as it
//! covers it, shows whole within it, repeats across it or stands once in
//! its middle, and the parts of it that the panes' backgrounds show.

use lokyr_render_core::{Item, PictureId, Rect};

/// How an image fits a window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fit {
    /// As small as it covers the whole window, cut alike at both ends.
    #[default]
    Cover,
    /// As large as it shows whole, in the middle.
    Contain,
    /// Of its own size, again and again from the top left corner.
    Tile,
    /// Of its own size, once, in the middle.
    Center,
}

impl Fit {
    /// Where an image of `own` pixels goes in a window of `window` pixels,
    /// on a display of `scale`: a copy of it, of the ones that repeat the
    /// first. Of its own size, a pixel of it takes a point, so that it is
    /// as large on every display. `None` of no size.
    pub fn copy(self, own: (u32, u32), window: (u32, u32), scale: f64) -> Option<Rect> {
        if own.0 == 0 || own.1 == 0 || window.0 == 0 || window.1 == 0 {
            return None;
        }
        let share = (
            f64::from(window.0) / f64::from(own.0),
            f64::from(window.1) / f64::from(own.1),
        );
        let times = match self {
            Self::Cover => share.0.max(share.1),
            Self::Contain => share.0.min(share.1),
            Self::Tile | Self::Center => scale,
        };
        // Casts from floats saturate.
        let long = |pixels: u32| ((f64::from(pixels) * times).round() as u32).max(1);
        let (width, height) = (long(own.0), long(own.1));
        let middle = |room: u32, long: u32| {
            i32::try_from((i64::from(room) - i64::from(long)).div_euclid(2)).unwrap_or(i32::MIN)
        };
        let (x, y) = match self {
            Self::Tile => (0, 0),
            _ => (middle(window.0, width), middle(window.1, height)),
        };
        Some(Rect {
            x,
            y,
            width,
            height,
        })
    }
}

/// The image in a window's background, in its place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wallpaper {
    /// Its picture, of the renderer's.
    pub picture: PictureId,
    /// Where a copy of it goes, in the window's pixels.
    pub copy: Rect,
    /// Whether it repeats across the window.
    pub repeats: bool,
    /// How much of it shows over the background, from 0 to 1.
    pub opacity: f32,
}

impl Wallpaper {
    /// The part of it that shows in `rect`, over the background there;
    /// `None` where it shows nothing.
    pub fn over(&self, rect: Rect) -> Option<Item> {
        let rect = if self.repeats {
            rect
        } else {
            within(rect, self.copy)?
        };
        (rect.width > 0 && rect.height > 0 && self.opacity > 0.0).then_some(Item::Wallpaper {
            rect,
            picture: self.picture,
            copy: self.copy,
            repeats: self.repeats,
            opacity: self.opacity,
        })
    }

    /// The same image, as a picture of the window from its place at
    /// `corner` on shows it.
    #[must_use]
    pub fn from_corner(mut self, corner: (i32, i32)) -> Self {
        self.copy.x = self.copy.x.saturating_sub(corner.0);
        self.copy.y = self.copy.y.saturating_sub(corner.1);
        self
    }
}

/// The part of `rect` within `room`, if any.
fn within(rect: Rect, room: Rect) -> Option<Rect> {
    let end = |at: i32, long: u32| i64::from(at) + i64::from(long);
    let (x, y) = (rect.x.max(room.x), rect.y.max(room.y));
    let right = end(rect.x, rect.width).min(end(room.x, room.width));
    let bottom = end(rect.y, rect.height).min(end(room.y, room.height));
    let long = |from: i32, to: i64| u32::try_from(to - i64::from(from)).ok().filter(|&n| n > 0);
    Some(Rect {
        x,
        y,
        width: long(x, right)?,
        height: long(y, bottom)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: i32, y: i32, width: u32, height: u32) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn an_image_covers_a_window_or_shows_whole_in_its_middle() {
        let window = (1000, 600);
        // Wider than the window's shape: its height the window's, its sides
        // cut alike; taller: its width the window's.
        let copy = |fit: Fit, own| fit.copy(own, window, 2.0);
        assert_eq!(copy(Fit::Cover, (400, 100)), Some(rect(-700, 0, 2400, 600)));
        assert_eq!(
            copy(Fit::Cover, (100, 100)),
            Some(rect(0, -200, 1000, 1000))
        );
        assert_eq!(copy(Fit::Cover, (500, 300)), Some(rect(0, 0, 1000, 600)));
        // Whole: as wide, or as tall, as the window.
        assert_eq!(
            copy(Fit::Contain, (400, 100)),
            Some(rect(0, 175, 1000, 250))
        );
        assert_eq!(copy(Fit::Contain, (100, 100)), Some(rect(200, 0, 600, 600)));
        // Of a sliver of an image, a pixel at least.
        assert_eq!(copy(Fit::Contain, (9000, 1)), Some(rect(0, 299, 1000, 1)));
        // The default covers.
        assert_eq!(Fit::default(), Fit::Cover);
    }

    #[test]
    fn an_image_of_its_own_size_takes_a_point_a_pixel() {
        let window = (1000, 600);
        for (scale, tile, center) in [
            (1.0, rect(0, 0, 100, 50), rect(450, 275, 100, 50)),
            (2.0, rect(0, 0, 200, 100), rect(400, 250, 200, 100)),
            (1.5, rect(0, 0, 150, 75), rect(425, 262, 150, 75)),
        ] {
            assert_eq!(Fit::Tile.copy((100, 50), window, scale), Some(tile));
            assert_eq!(Fit::Center.copy((100, 50), window, scale), Some(center));
        }
        // One larger than the window goes past it on both sides alike.
        let large = Fit::Center.copy((1000, 600), window, 2.0);
        assert_eq!(large, Some(rect(-500, -300, 2000, 1200)));
    }

    #[test]
    fn nothing_of_no_size_shows() {
        for (own, window) in [
            ((0, 5), (10, 10)),
            ((5, 0), (10, 10)),
            ((5, 5), (0, 10)),
            ((5, 5), (10, 0)),
        ] {
            for fit in [Fit::Cover, Fit::Contain, Fit::Tile, Fit::Center] {
                assert_eq!(fit.copy(own, window, 2.0), None);
            }
        }
    }

    #[test]
    fn a_rectangle_shows_the_part_of_the_image_that_it_holds() {
        let copy = rect(100, 100, 200, 100);
        let wallpaper = |repeats, opacity| Wallpaper {
            picture: PictureId(7),
            copy,
            repeats,
            opacity,
        };
        let shows = |wallpaper: Wallpaper, over| match wallpaper.over(over) {
            Some(Item::Wallpaper {
                rect,
                picture: PictureId(7),
                copy: place,
                repeats,
                opacity: 0.5,
            }) => {
                assert_eq!((place, repeats), (wallpaper.copy, wallpaper.repeats));
                Some(rect)
            }
            None => None,
            other => panic!("{other:?}"),
        };
        let one = wallpaper(false, 0.5);
        assert_eq!(shows(one, rect(0, 0, 1000, 600)), Some(copy));
        assert_eq!(
            shows(one, rect(150, 50, 40, 100)),
            Some(rect(150, 100, 40, 50))
        );
        assert_eq!(
            shows(one, rect(250, 150, 400, 300)),
            Some(rect(250, 150, 50, 50))
        );
        // Beside it, along its edge, or of no size: nothing.
        for beside in [
            rect(0, 0, 100, 600),
            rect(300, 100, 50, 50),
            rect(100, 200, 50, 50),
            rect(100, 0, 50, 100),
            rect(120, 120, 0, 5),
            rect(120, 120, 5, 0),
        ] {
            assert_eq!(shows(one, beside), None, "{beside:?}");
        }
        // Side by side, the whole rectangle.
        let many = wallpaper(true, 0.5);
        let whole = rect(0, 0, 1000, 600);
        assert_eq!(shows(many, whole), Some(whole));
        assert_eq!(shows(many, rect(0, 0, 0, 600)), None);
        assert_eq!(wallpaper(true, 0.0).over(whole), None);
    }

    #[test]
    fn a_picture_of_a_part_of_the_window_shows_the_image_from_there() {
        let wallpaper = Wallpaper {
            picture: PictureId(7),
            copy: rect(-50, 0, 200, 100),
            repeats: true,
            opacity: 1.0,
        };
        let moved = wallpaper.from_corner((8, 60));
        assert_eq!(moved.copy, rect(-58, -60, 200, 100));
        assert_eq!((moved.picture, moved.repeats), (PictureId(7), true));
    }
}
