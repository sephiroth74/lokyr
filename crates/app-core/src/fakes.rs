//! A drawing for the tests, which draws nothing and counts its frames: a
//! GPU, its renderer and surfaces, and fonts of one face, which has every
//! character of the Basic Multilingual Plane, `Mono` by default, `Menlo`
//! too.

use std::sync::atomic::{AtomicUsize, Ordering};

use lokyr_platform_core::WindowHandle;
use lokyr_render_core::{Color, DisplayList, Item, TextureUpdate};
use lokyr_text_core::{
    Bitmap, BitmapFormat, FaceId, FaceInfo, FaceMetrics, Features, FontBackend, GlyphId, Rendering,
    ShapedGlyph, Synthesis,
};

use crate::drawing::Backend;

/// The families that the fonts have.
const FAMILIES: [&str; 2] = ["Mono", "Menlo"];

/// The GPU of the tests.
#[derive(Debug)]
pub(crate) struct Gpu;

impl Backend for Gpu {
    type Fonts = Fonts;
    type Surface = Surface;
    type Renderer = Renderer;

    fn new() -> Result<Self, String> {
        Ok(Self)
    }

    fn fonts() -> Fonts {
        Fonts
    }

    fn renderer(&self, _coverage: u32, _color: u32) -> Result<Renderer, String> {
        Ok(Renderer::default())
    }

    fn surface(&self, _handle: WindowHandle<'_>) -> Result<Surface, String> {
        Ok(Surface::default())
    }
}

/// A renderer that draws nothing, and counts the frames that it draws.
#[derive(Debug, Default)]
pub(crate) struct Renderer {
    pub(crate) frames: usize,
    /// How many pictures it made.
    pub(crate) pictures: u64,
    /// The pictures that it made of lists, in order, each its size and
    /// its list.
    pub(crate) made: Vec<(lokyr_render_core::PictureId, (u32, u32), DisplayList)>,
    /// The pictures let go, in order.
    pub(crate) dropped: Vec<lokyr_render_core::PictureId>,
    /// How many pictures its lists drew after it let them go, which a
    /// renderer draws nothing of.
    pub(crate) stale: usize,
}

impl Renderer {
    /// How many of the pictures that `list` draws it let go already.
    fn stale_of(&self, list: &DisplayList) -> usize {
        let gone = |item: &&Item| {
            matches!(item, Item::Picture { picture, .. } | Item::Wallpaper { picture, .. }
                if self.dropped.contains(picture))
        };
        list.items.iter().filter(gone).count()
    }
}

impl lokyr_render_core::Renderer for Renderer {
    type Target = Surface;
    type Error = String;

    fn update_textures(&mut self, _updates: &[TextureUpdate]) -> Result<(), String> {
        Ok(())
    }

    fn draw(&mut self, target: &Surface, list: &DisplayList) -> Result<bool, String> {
        if target
            .refuses
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |left| {
                left.checked_sub(1)
            })
            .is_ok()
        {
            return Ok(false);
        }
        self.frames += 1;
        self.stale += self.stale_of(list);
        target.frames.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut last) = target.last.lock() {
            *last = Some(list.clone());
        }
        Ok(true)
    }

    fn drawing_from(&mut self) -> Option<u64> {
        None
    }

    /// A picture of none of the list's pixels, of a number of its own.
    fn make_picture(
        &mut self,
        list: &DisplayList,
        width: u32,
        height: u32,
    ) -> Result<Option<lokyr_render_core::PictureId>, String> {
        self.pictures += 1;
        self.stale += self.stale_of(list);
        let picture = lokyr_render_core::PictureId(self.pictures);
        self.made.push((picture, (width, height), list.clone()));
        Ok(Some(picture))
    }

    /// A picture of the pixels, of a number of its own, as many as they
    /// should be.
    fn picture_of_pixels(
        &mut self,
        pixels: &[u8],
        width: u32,
        height: u32,
    ) -> Result<Option<lokyr_render_core::PictureId>, String> {
        if pixels.len() != width as usize * height as usize * 4 {
            return Ok(None);
        }
        self.pictures += 1;
        Ok(Some(lokyr_render_core::PictureId(self.pictures)))
    }

    fn drop_picture(&mut self, picture: lokyr_render_core::PictureId) {
        self.dropped.push(picture);
    }

    /// The pixels of a list drawn offscreen: clear ones.
    fn read_back(
        &mut self,
        _list: &DisplayList,
        width: u32,
        height: u32,
    ) -> Result<Option<Vec<u8>>, String> {
        Ok(Some(vec![0; width as usize * height as usize * 4]))
    }
}

/// A surface that shows nothing, and counts the frames drawn into it, its
/// releases and its clears, and whether it takes colors past white.
#[derive(Debug, Default)]
pub(crate) struct Surface {
    pub(crate) frames: AtomicUsize,
    /// How many times it let its frames go, and was cleared.
    pub(crate) releases: AtomicUsize,
    pub(crate) clears: AtomicUsize,
    pub(crate) extended: std::sync::atomic::AtomicBool,
    /// How many draws into it give no drawable, as a layer whose every
    /// drawable is in use, the next first.
    pub(crate) refuses: AtomicUsize,
    /// The last frame drawn into it.
    pub(crate) last: std::sync::Mutex<Option<DisplayList>>,
}

impl lokyr_render_core::Surface for Surface {
    type Error = String;

    fn resize(&self, _width: u32, _height: u32, _scale: f64) {}

    fn set_presents_with_transaction(&self, _with: bool) {}

    fn release(&self) {
        self.releases.fetch_add(1, Ordering::Relaxed);
    }

    fn clear(&self, _color: Color) -> Result<bool, String> {
        self.clears.fetch_add(1, Ordering::Relaxed);
        Ok(true)
    }

    fn set_extended(&self, extended: bool) {
        self.extended.store(extended, Ordering::Relaxed);
    }
}

/// Fonts of one face, whose glyphs are their characters' codes, an advance
/// of 0.6 of the size each, drawn as squares of half the size.
#[derive(Debug)]
pub(crate) struct Fonts;

impl FontBackend for Fonts {
    fn default_family(&mut self) -> String {
        FAMILIES[0].to_owned()
    }

    fn families(&mut self) -> Vec<String> {
        FAMILIES.map(str::to_owned).to_vec()
    }

    fn monospaced(&mut self, _face: FaceId) -> bool {
        true
    }

    fn family(&mut self, name: &str) -> Option<Vec<FaceInfo>> {
        let face = |style: &str, weight: f32| FaceInfo {
            id: FaceId(0),
            style: style.to_owned(),
            weight,
            italic: false,
            oblique: false,
            width: 0.0,
            in_group: false,
            preferred: false,
        };
        // Menlo of a bold face too, the default family of a regular one.
        FAMILIES.contains(&name).then(|| {
            let mut faces = vec![face("Regular", 400.0)];
            if name == "Menlo" {
                faces.push(face("Bold", 700.0));
            }
            faces
        })
    }

    fn metrics(&mut self, _face: FaceId, size: f32) -> FaceMetrics {
        FaceMetrics {
            ascent: size * 0.8,
            descent: size * 0.2,
            advance: size * 0.6,
            ..FaceMetrics::default()
        }
    }

    fn glyph(&mut self, _face: FaceId, character: char) -> Option<GlyphId> {
        u16::try_from(u32::from(character)).ok().map(GlyphId)
    }

    fn fallback(&mut self, _face: FaceId, _cluster: &str) -> Option<FaceId> {
        None
    }

    fn shape(
        &mut self,
        face: FaceId,
        size: f32,
        text: &str,
        _features: Features,
        glyphs: &mut Vec<ShapedGlyph>,
    ) {
        let mut x = 0.0;
        for (at, character) in text.char_indices() {
            glyphs.push(ShapedGlyph {
                face,
                glyph: GlyphId(u16::try_from(u32::from(character)).unwrap_or(0)),
                cluster: u32::try_from(at).unwrap_or(u32::MAX),
                x,
                y: 0.0,
                right_to_left: false,
            });
            x += size * 0.6;
        }
    }

    fn rasterize(
        &mut self,
        _face: FaceId,
        _glyph: GlyphId,
        size: f32,
        _synthesis: Synthesis,
        _rendering: Rendering,
    ) -> Bitmap {
        let side = (size / 2.0) as u32;
        Bitmap {
            format: BitmapFormat::Gray,
            width: side,
            height: side,
            left: 0,
            top: i32::try_from(side).unwrap_or(0),
            data: vec![255; (side * side) as usize],
        }
    }
}
