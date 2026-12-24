//! The images of files, as photos, decoded by ImageIO at the size that they
//! show at, upright, so that one of tens of megapixels takes the memory of
//! what shows of it alone.

use std::ffi::c_void;
use std::ptr::NonNull;

use lokyr_platform_core::{Pixels, SizedImage};
use memmap2::MmapMut;
use objc2_core_foundation::{
    CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType, CGPoint, CGRect, CGSize,
};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGColorSpace, CGContext, CGDataProvider, CGImage, CGImageAlphaInfo,
    CGImageByteOrderInfo, kCGColorSpaceSRGB,
};
use objc2_image_io::{
    CGImageSource, kCGImagePropertyOrientation, kCGImagePropertyPixelHeight,
    kCGImagePropertyPixelWidth, kCGImageSourceCreateThumbnailFromImageAlways,
    kCGImageSourceCreateThumbnailWithTransform, kCGImageSourceThumbnailMaxPixelSize,
};

/// The orientations of the images whose pixels lie on their side, as Exif
/// numbers them: their width is the upright image's height.
const ON_THEIR_SIDE: std::ops::RangeInclusive<u32> = 5..=8;

/// The first image that `data` holds, of any format that ImageIO opens,
/// upright, as its orientation says, at the size that `wanted` gives of
/// its own, or of its own where that is smaller; none of data that does
/// not decode.
///
/// Its pixels and the file's bytes lie in pages of their own: ImageIO keeps
/// the bitmap of an image that it decoded for a while, in memory that the
/// system takes back as it needs it, unless the allocator gives it a large
/// block that was freed, which it does not.
pub(crate) fn sized(
    data: MmapMut,
    wanted: &dyn Fn((u32, u32)) -> (u32, u32),
) -> Option<SizedImage> {
    let provider = provider_of(data)?;
    // SAFETY: no option is given.
    let source = unsafe { CGImageSource::with_data_provider(&provider, None) }?;
    let own = own_size(&source)?;
    let (width, height) = wanted(own);
    let side = i64::from(width.max(height).max(1));
    // SAFETY: ImageIO's names of its options, constants that it keeps.
    let (whole, upright, most) = unsafe {
        (
            kCGImageSourceCreateThumbnailFromImageAlways,
            kCGImageSourceCreateThumbnailWithTransform,
            kCGImageSourceThumbnailMaxPixelSize,
        )
    };
    let yes: &CFType = CFBoolean::new(true);
    let side = CFNumber::new_i64(side);
    let options =
        CFDictionary::<CFString, CFType>::from_slices(&[whole, upright, most], &[yes, yes, &side]);
    // SAFETY: a dictionary of the options' names and of the values of the
    // types that they take, two booleans and a number.
    let image = unsafe { source.thumbnail_at_index(0, Some(options.as_opaque())) }?;
    let (width, height) = size_of(&image);
    let mut rgba = MmapMut::map_anon(bytes_of(width, height)?).ok()?;
    draw(&image, &mut rgba)?;
    Some(SizedImage {
        own,
        width: u32::try_from(width).ok()?,
        height: u32::try_from(height).ok()?,
        rgba,
    })
}

/// A provider of `data` to ImageIO, which lets go of it once nothing reads
/// it, whenever that is, on any thread.
fn provider_of<T: AsRef<[u8]> + Send + 'static>(data: T) -> Option<CFRetained<CGDataProvider>> {
    /// Lets go of the bytes that `info` holds.
    unsafe extern "C-unwind" fn release<T>(info: *mut c_void, _: NonNull<c_void>, _: usize) {
        // SAFETY: the box that the provider was made with, which it gives
        // back once.
        drop(unsafe { Box::from_raw(info.cast::<T>()) });
    }
    let held = Box::into_raw(Box::new(data));
    // SAFETY: the box made above, which lives until `release` drops it.
    let bytes = unsafe { &*held }.as_ref();
    let (start, size) = (bytes.as_ptr().cast(), bytes.len());
    // SAFETY: the bytes stay where they are and as they are until `release`
    // drops the box that holds them, which no one else has.
    let provider =
        unsafe { CGDataProvider::with_data(held.cast(), start, size, Some(release::<T>)) };
    if provider.is_none() {
        // SAFETY: the box made above, which no provider took.
        drop(unsafe { Box::from_raw(held) });
    }
    provider
}

/// The size of `source`'s first image, in pixels, upright, read of its
/// header alone.
fn own_size(source: &CGImageSource) -> Option<(u32, u32)> {
    // SAFETY: no option is given; the properties of an image are a
    // dictionary of strings and of values of their types.
    let properties: CFRetained<CFDictionary<CFString, CFType>> =
        unsafe { CFRetained::cast_unchecked(source.properties_at_index(0, None)?) };
    let number = |name: &CFString| -> Option<u32> {
        let value = properties.get(name)?.downcast::<CFNumber>().ok()?;
        u32::try_from(value.as_i64()?).ok()
    };
    // SAFETY: ImageIO's names of its properties, constants that it keeps.
    let (across, down, turned) = unsafe {
        (
            kCGImagePropertyPixelWidth,
            kCGImagePropertyPixelHeight,
            kCGImagePropertyOrientation,
        )
    };
    let (width, height) = (number(across)?, number(down)?);
    if number(turned).is_some_and(|turned| ON_THEIR_SIDE.contains(&turned)) {
        Some((height, width))
    } else {
        Some((width, height))
    }
}

/// The width and the height of `image`, in pixels.
pub(crate) fn size_of(image: &CGImage) -> (usize, usize) {
    (CGImage::width(Some(image)), CGImage::height(Some(image)))
}

/// The pixels of `image`, drawn into a bitmap of sRGB of premultiplied
/// RGBA; none of an image of no size.
pub(crate) fn pixels_of(image: &CGImage) -> Option<Pixels> {
    let (width, height) = size_of(image);
    let mut rgba = vec![0_u8; bytes_of(width, height)?];
    draw(image, &mut rgba)?;
    Some(Pixels {
        width: u32::try_from(width).ok()?,
        height: u32::try_from(height).ok()?,
        rgba,
    })
}

/// The bytes that `width` by `height` pixels of RGBA take; none of no pixel.
fn bytes_of(width: usize, height: usize) -> Option<usize> {
    let bytes = width.checked_mul(height)?.checked_mul(4)?;
    (bytes > 0).then_some(bytes)
}

/// Draws `image` over `rgba`, of [`bytes_of`] its size, zeros, as a bitmap
/// of sRGB of premultiplied RGBA; none where the system makes none.
fn draw(image: &CGImage, rgba: &mut [u8]) -> Option<()> {
    let (width, height) = size_of(image);
    if bytes_of(width, height) != Some(rgba.len()) {
        return None;
    }
    // SAFETY: the framework's constant, a name that it keeps.
    let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
    let info = CGImageAlphaInfo::PremultipliedLast.0 | CGImageByteOrderInfo::Order32Big.0;
    // SAFETY: the buffer holds `height` rows of `width` pixels of four
    // bytes, which the context writes while it lives, within this function.
    let context = unsafe {
        CGBitmapContextCreate(
            rgba.as_mut_ptr().cast(),
            width,
            height,
            8,
            width * 4,
            Some(&space),
            info,
        )
    }?;
    let whole = CGRect::new(
        CGPoint::new(0.0, 0.0),
        CGSize::new(width as f64, height as f64),
    );
    CGContext::draw_image(Some(&context), whole, Some(image));
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A TIFF of `width` by `height` pixels, RGB, each of `color`, of the
    /// Exif orientation `turned`: the plainest format that has one.
    fn tiff(
        (width, height): (u32, u32),
        turned: u16,
        color: impl Fn(u32, u32) -> [u8; 3],
    ) -> Vec<u8> {
        let mut pixels = Vec::new();
        for y in 0..height {
            for x in 0..width {
                pixels.extend(color(x, y));
            }
        }
        // The header, the directory's count, its entries and its end, then
        // the bits of the three samples, and the pixels.
        let entries = 10_u16;
        let bits = 8 + 2 + 12 * u32::from(entries) + 4;
        let start = bits + 6;
        let mut file = b"II*\0".to_vec();
        file.extend(8_u32.to_le_bytes());
        file.extend(entries.to_le_bytes());
        let mut entry = |tag: u16, kind: u16, count: u32, value: u32| {
            file.extend(tag.to_le_bytes());
            file.extend(kind.to_le_bytes());
            file.extend(count.to_le_bytes());
            file.extend(value.to_le_bytes());
        };
        entry(256, 4, 1, width);
        entry(257, 4, 1, height);
        entry(258, 3, 3, bits);
        entry(259, 3, 1, 1);
        entry(262, 3, 1, 2);
        entry(273, 4, 1, start);
        entry(274, 3, 1, turned.into());
        entry(277, 3, 1, 3);
        entry(278, 4, 1, height);
        entry(279, 4, 1, u32::try_from(pixels.len()).unwrap());
        file.extend(0_u32.to_le_bytes());
        for _ in 0..3 {
            file.extend(8_u16.to_le_bytes());
        }
        file.extend(pixels);
        file
    }

    /// The image of the bytes of `file`, at the size that `wanted` gives.
    fn sized(file: &[u8], wanted: &dyn Fn((u32, u32)) -> (u32, u32)) -> Option<SizedImage> {
        let mut data = MmapMut::map_anon(file.len()).unwrap();
        data.copy_from_slice(file);
        super::sized(data, wanted)
    }

    /// The color of `image`'s pixel at `x` and `y`.
    fn at(image: &SizedImage, x: u32, y: u32) -> [u8; 4] {
        image.rgba.as_chunks::<4>().0[(y * image.width + x) as usize]
    }

    /// Whether `color` is `of`, within what a conversion of colors moves.
    fn near(color: [u8; 4], of: [u8; 3]) -> bool {
        color[3] == 255 && color.iter().zip(of).all(|(&a, b)| a.abs_diff(b) <= 40)
    }

    const RED: [u8; 3] = [255, 0, 0];
    const BLUE: [u8; 3] = [0, 0, 255];

    /// Red at the left, blue at the right.
    fn halves(width: u32) -> impl Fn(u32, u32) -> [u8; 3] {
        move |x, _| if x < width / 2 { RED } else { BLUE }
    }

    #[test]
    fn an_image_decodes_at_the_size_asked_and_never_larger_than_its_own() {
        let file = tiff((80, 40), 1, halves(80));
        let whole = sized(&file, &|own| own).unwrap();
        assert_eq!(whole.own, (80, 40));
        assert_eq!((whole.width, whole.height), (80, 40));
        assert_eq!(whole.rgba.len(), 80 * 40 * 4);
        assert!(near(at(&whole, 10, 20), RED) && near(at(&whole, 70, 20), BLUE));
        let half = sized(&file, &|(width, height)| (width / 2, height / 2)).unwrap();
        assert_eq!(half.own, (80, 40));
        assert_eq!((half.width, half.height), (40, 20));
        assert!(near(at(&half, 5, 10), RED) && near(at(&half, 35, 10), BLUE));
        let twice = sized(&file, &|(width, height)| (width * 2, height * 2)).unwrap();
        assert_eq!((twice.width, twice.height), (80, 40));
        // Of no size, the least that there is.
        let least = sized(&file, &|_| (0, 0)).unwrap();
        assert_eq!((least.width, least.height), (1, 1));
    }

    #[test]
    fn an_image_on_its_side_decodes_upright() {
        // Turned right by a quarter to show, as a phone held upright writes
        // its photos: its left half shows at the top.
        let file = tiff((80, 40), 6, halves(80));
        let asked = std::cell::Cell::new(None);
        let image = sized(&file, &|own| {
            asked.set(Some(own));
            own
        })
        .unwrap();
        assert_eq!((asked.get(), image.own), (Some((40, 80)), (40, 80)));
        assert_eq!((image.width, image.height), (40, 80));
        assert!(near(at(&image, 20, 10), RED) && near(at(&image, 20, 70), BLUE));
        // Upside down, its size is as it is.
        let file = tiff((80, 40), 3, halves(80));
        let image = sized(&file, &|own| own).unwrap();
        assert_eq!(image.own, (80, 40));
        assert!(near(at(&image, 10, 20), BLUE) && near(at(&image, 70, 20), RED));
    }

    #[test]
    fn what_is_no_image_decodes_to_none() {
        let own = |own| own;
        assert!(sized(b"", &own).is_none());
        assert!(sized(b"Not an image, but a text.", &own).is_none());
        let file = tiff((80, 40), 1, halves(80));
        assert!(sized(&file[..20], &own).is_none());
    }

    #[test]
    fn a_provider_gives_the_bytes_and_lets_go_of_them_once_nothing_reads_them() {
        struct Held(Vec<u8>, std::sync::mpsc::Sender<()>);
        impl AsRef<[u8]> for Held {
            fn as_ref(&self) -> &[u8] {
                &self.0
            }
        }
        impl Drop for Held {
            fn drop(&mut self) {
                self.1.send(()).unwrap();
            }
        }
        let (gone, goes) = std::sync::mpsc::channel();
        let file = tiff((80, 40), 1, halves(80));
        let provider = provider_of(Held(file.clone(), gone)).unwrap();
        // SAFETY: no option is given.
        let source = unsafe { CGImageSource::with_data_provider(&provider, None) }.unwrap();
        drop(provider);
        assert_eq!(own_size(&source), Some((80, 40)));
        assert!(goes.try_recv().is_err());
        drop(source);
        // Once alone, whichever thread lets go of them.
        goes.recv_timeout(std::time::Duration::from_secs(30))
            .unwrap();
        assert!(
            goes.recv_timeout(std::time::Duration::from_secs(30))
                .is_err()
        );
    }
}
