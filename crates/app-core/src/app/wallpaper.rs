//! The windows' background image, `background-image` of the config: its
//! file read and decoded on a thread of its own, at the size that the
//! largest window shows it, so that no window waits for it and a photo
//! holds the memory of what shows of it alone; one picture for every
//! window, which the frames draw over the windows' background; and its
//! file's watch, whose changes read it again.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use lokyr_kernel::commands::Code;
use lokyr_kernel::config::ImageFit;
use lokyr_kernel::diagnostics::{About, Diagnostic};
use lokyr_platform_core::{ImageSizer, Platform, SizedImage, TimerId, Waker, WindowId};
use lokyr_render_core::{PictureId, Renderer as _};
use lokyr_ui_core::wallpaper::{Fit, Wallpaper};
use memmap2::MmapMut;

use super::{App, SETTLE};
use crate::drawing::Backend;
use crate::watch::Watcher;

/// The most bytes of an image's file: past them, it is no picture to show
/// behind text.
const MOST_FILE: u64 = 256 << 20;

/// The most pixels of the picture, past which it is stretched to its place:
/// some 90 MB of the graphics' memory, for the windows of the largest
/// displays alone.
const MOST_PIXELS: f64 = 16_777_216.0;

/// The most pixels of the picture's longer side, as the graphics take.
const MOST_SIDE: f64 = 16_384.0;

/// The windows' sides, in pixels, count in steps of this many for the
/// picture's size, so that a window that grows a little keeps it.
const STEP: u32 = 512;

/// The room that the picture is made for: the largest window's sides, in
/// pixels, of any window so far, and the largest scale of a display.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Room {
    size: (u32, u32),
    scale: f64,
}

impl Room {
    /// The room that holds this one and a window of `size` on a display of
    /// `scale` too.
    fn with(self, size: (u32, u32), scale: f64) -> Self {
        let step = |side: u32| side.div_ceil(STEP).saturating_mul(STEP);
        Self {
            size: (self.size.0.max(step(size.0)), self.size.1.max(step(size.1))),
            scale: self.scale.max(scale),
        }
    }

    /// The size to decode an image of `own` pixels at, which fits the room
    /// as `fit` says: as it shows there, its own at most, and within
    /// [`MOST_PIXELS`] and [`MOST_SIDE`], of its own shape.
    fn size_of(self, own: (u32, u32), fit: Fit) -> (u32, u32) {
        let Some(copy) = fit.copy(own, self.size, self.scale) else {
            return own;
        };
        let (width, height) = (f64::from(own.0), f64::from(own.1));
        let share = (f64::from(copy.width) / width)
            .min(1.0)
            .min((MOST_PIXELS / (width * height)).sqrt())
            .min(MOST_SIDE / width.max(height));
        // Casts from floats saturate.
        let long = |pixels: u32| ((f64::from(pixels) * share).round() as u32).max(1);
        (long(own.0), long(own.1))
    }
}

/// The picture that the windows show, its image's own size and the size
/// that it was asked at, which the picture may miss by a pixel.
#[derive(Clone, Copy, Debug)]
struct Held {
    picture: PictureId,
    own: (u32, u32),
    asked: (u32, u32),
}

/// What a load found: its image and the size that it was asked at, or why
/// it shows none.
type Loaded = Result<(SizedImage, (u32, u32)), String>;

/// What the loads hand to the main thread: what the last one found; a load
/// that another took the place of hands nothing.
#[derive(Debug, Default)]
struct Loads {
    /// The number of the last load, which moves on under no lock: a load
    /// looks at it with `loaded` held, so that it never takes the place of
    /// what a later one found.
    last: AtomicU64,
    loaded: Mutex<Option<(u64, Loaded)>>,
}

/// The windows' background image.
#[derive(Debug, Default)]
pub(super) struct WindowsImage {
    /// The image's file, as the config names it.
    file: Option<PathBuf>,
    held: Option<Held>,
    /// Whether what it holds is of another file, or of the file before its
    /// last change, which shows until the new image is there.
    stale: bool,
    /// The room of the windows so far.
    room: Room,
    loads: Arc<Loads>,
    /// Whether a load is under way.
    loading: bool,
    /// Whether the file shows none, which is not read again until it or the
    /// config changes.
    failed: bool,
    /// Its file's watch, which threads of its own make and look at, as a
    /// file of a share that does not answer holds them.
    watch: Arc<Mutex<Option<Watcher>>>,
    /// Whether the file may have changed, which the watch's thread tells.
    changed: Arc<AtomicBool>,
    /// The timer of the reading, which waits for the changes that come
    /// together.
    reading: Option<TimerId>,
}

impl WindowsImage {
    /// Whether `timer` is of its file's reading, which it then forgets.
    pub(super) fn takes_timer(&mut self, timer: TimerId) -> bool {
        self.reading.take_if(|reading| *reading == timer).is_some()
    }

    /// Whether its file is being read.
    #[cfg(test)]
    pub(super) fn is_loading(&self) -> bool {
        self.loading
    }

    /// How many readings of its file are under way, the last one and those
    /// that it took the place of.
    #[cfg(test)]
    pub(super) fn readings(&self) -> usize {
        Arc::strong_count(&self.loads) - 1
    }

    /// Whether its file is watched.
    #[cfg(test)]
    pub(super) fn is_watching(&self) -> bool {
        lock(&self.watch).is_some()
    }

    /// Watches its file no more, for the tests that tell of its changes
    /// themselves: what the watch told already, as of a write right before
    /// it started, or tells yet as it ends, goes nowhere.
    #[cfg(test)]
    pub(super) fn stop_watch(&mut self) {
        self.watch = Arc::default();
        self.changed = Arc::default();
    }

    /// Reads its file at the next frame, whatever it holds: the load under
    /// way, if any, is of the file before.
    fn read_again(&mut self) {
        self.loads.last.fetch_add(1, Ordering::AcqRel);
        self.loading = false;
        self.failed = false;
        self.stale = true;
    }

    /// Whether what it holds is as large as it shows in its room, as `fit`
    /// says.
    fn is_enough(&self, fit: Fit) -> bool {
        !self.stale
            && self.held.is_some_and(|held| {
                let wanted = self.room.size_of(held.own, fit);
                held.asked.0 >= wanted.0 && held.asked.1 >= wanted.1
            })
    }

    /// Reads and decodes its file for its room, as `fit` says, on a thread
    /// of its own, which wakes the main thread of `waker` once done.
    fn load(&mut self, fit: Fit, sizer: ImageSizer, waker: Waker) {
        let Some(file) = self.file.clone() else {
            return;
        };
        let (loads, room) = (Arc::clone(&self.loads), self.room);
        let number = loads.last.fetch_add(1, Ordering::AcqRel) + 1;
        let started = std::thread::Builder::new()
            .name("lokyr-wallpaper".to_owned())
            .spawn(move || {
                let image = read(&file).and_then(|data| {
                    let image = sizer(data, &|own| room.size_of(own, fit))
                        .ok_or_else(|| "it is no image that the system opens".to_owned())?;
                    let asked = room.size_of(image.own, fit);
                    Ok((image, asked))
                });
                let mut loaded = lock(&loads.loaded);
                if loads.last.load(Ordering::Acquire) == number {
                    *loaded = Some((number, image));
                    drop(loaded);
                    waker.wake();
                }
            });
        self.loading = started.is_ok();
        self.failed = started.is_err();
    }

    /// What the last load found, once it is done.
    fn loaded(&mut self) -> Option<Loaded> {
        let mut loaded = lock(&self.loads.loaded);
        let (number, image) = loaded.take()?;
        drop(loaded);
        (number == self.loads.last.load(Ordering::Acquire)).then_some(image)
    }
}

/// The bytes of the image's file at `path`, in pages of their own, which go
/// back to the system once it is decoded; why it has none, of one that is
/// not there, that is no file, as a pipe that no one writes to, or that is
/// larger than [`MOST_FILE`]. Of a file that changes meanwhile, which is
/// read again, as many bytes as it held at first, zeros where it lost some.
fn read(path: &Path) -> Result<MmapMut, String> {
    let told = |error: std::io::Error| error.to_string();
    let found = std::fs::metadata(path).map_err(told)?;
    if !found.is_file() {
        return Err("it is no file".to_owned());
    }
    let mut file = std::fs::File::open(path).map_err(told)?;
    let size = file.metadata().map_err(told)?.len();
    if size > MOST_FILE {
        return Err(format!("it is larger than {} MiB", MOST_FILE >> 20));
    }
    // Casts between widths of integers, of a size within the bound.
    let mut data = MmapMut::map_anon(size as usize).map_err(told)?;
    let mut filled = 0;
    while filled < data.len() {
        match file.read(&mut data[filled..]) {
            Ok(0) => break,
            Ok(read) => filled += read,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => return Err(told(error)),
        }
    }
    Ok(data)
}

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The config's fit, as the interface's.
fn fit_of(fit: ImageFit) -> Fit {
    match fit {
        ImageFit::Cover => Fit::Cover,
        ImageFit::Contain => Fit::Contain,
        ImageFit::Tile => Fit::Tile,
        ImageFit::Center => Fit::Center,
    }
}

impl<B: Backend> App<B> {
    /// Takes the config's image, whose file the next frame reads where it
    /// is another, or where it showed none; none lets go of the one that
    /// shows.
    pub(super) fn settle_wallpaper(&mut self, platform: &mut dyn Platform) {
        let image = self.config.window.background_image.as_ref();
        let file = image.and_then(|image| image.file(std::env::home_dir().as_deref()));
        let other = file != self.wallpaper.file;
        if other {
            self.wallpaper.file = file;
            self.wallpaper.watch = Arc::default();
        }
        if other || self.wallpaper.failed {
            self.wallpaper.read_again();
        }
        if self.wallpaper.file.is_none() {
            self.drop_wallpaper();
            self.resolve(platform, &About::BackgroundImage);
        } else if !self.launching {
            self.watch_wallpaper(platform);
        }
    }

    /// Watches the image's file, if any, unless it does already, on a
    /// thread of its own: the file may be of a volume that does not answer.
    pub(super) fn watch_wallpaper(&mut self, platform: &dyn Platform) {
        let image = &self.wallpaper;
        let Some(file) = image.file.clone() else {
            return;
        };
        let (watch, changed) = (Arc::clone(&image.watch), Arc::clone(&image.changed));
        let waker = platform.waker();
        let started = std::thread::Builder::new()
            .name("lokyr-image-watch".to_owned())
            .spawn(move || {
                let mut watch = lock(&watch);
                if watch
                    .as_ref()
                    .is_some_and(|watcher| !watcher.is_stale(&file))
                {
                    return;
                }
                *watch = Watcher::new(&file, move || {
                    changed.store(true, Ordering::Release);
                    waker.wake();
                })
                .inspect_err(|error| eprintln!("lokyr: {error}"))
                .ok();
            });
        if let Err(error) = started {
            eprintln!("lokyr: the background image's file is not watched: {error}");
        }
    }

    /// Lets go of the picture that shows, if any.
    fn drop_wallpaper(&mut self) {
        if let Some(held) = self.wallpaper.held.take()
            && let Some(drawing) = &mut self.drawing
        {
            drawing.renderer.drop_picture(held.picture);
        }
    }

    /// The image that `window`, of `size` pixels on a display of `scale`,
    /// shows in its background, once its file is read, which it asks for
    /// where it is not, or not as large; none in a window of its own look,
    /// as a man page's.
    pub(super) fn wallpaper_of(
        &mut self,
        platform: &dyn Platform,
        window: WindowId,
        size: (u32, u32),
        scale: f64,
    ) -> Option<Wallpaper> {
        self.wallpaper.file.as_ref()?;
        if self.windows.get(&window)?.page.is_some() {
            return None;
        }
        let fit = fit_of(self.config.window.background_image_fit);
        self.wallpaper.room = self.wallpaper.room.with(size, scale);
        let image = &mut self.wallpaper;
        if !(image.loading || image.failed || image.is_enough(fit))
            && let Some(sizer) = platform.image_sizer()
        {
            image.load(fit, sizer, platform.waker());
        }
        let held = image.held?;
        Some(Wallpaper {
            picture: held.picture,
            copy: fit.copy(held.own, size, scale)?,
            repeats: fit == Fit::Tile,
            opacity: self.config.window.background_image_opacity.value(),
        })
    }

    /// Takes what the image's threads told as they woke the app: its file's
    /// change, whose reading waits for the changes to settle, and its
    /// pixels, which every window shows from its next frame, or why it
    /// shows none, which a notice tells.
    pub(super) fn take_wallpaper(&mut self, platform: &mut dyn Platform) {
        if self.wallpaper.changed.swap(false, Ordering::AcqRel) && self.wallpaper.file.is_some() {
            if let Some(timer) = self.wallpaper.reading.take() {
                platform.cancel_timer(timer);
            }
            self.wallpaper.reading = Some(platform.start_timer(Instant::now() + SETTLE));
        }
        let Some(image) = self.wallpaper.loaded() else {
            return;
        };
        self.wallpaper.loading = false;
        let held = image.and_then(|(image, asked)| {
            let picture = match &mut self.drawing {
                Some(drawing) => drawing
                    .renderer
                    .picture_of_pixels(&image.rgba, image.width, image.height)
                    .map_err(|error| error.to_string())?,
                None => None,
            };
            Ok(Held {
                picture: picture.ok_or("it makes no picture")?,
                own: image.own,
                asked,
            })
        });
        self.drop_wallpaper();
        self.wallpaper.stale = false;
        match held {
            Ok(held) => {
                self.wallpaper.held = Some(held);
                self.resolve(platform, &About::BackgroundImage);
            }
            Err(error) => {
                self.wallpaper.failed = true;
                let path = self.wallpaper.file.as_deref().unwrap_or(Path::new(""));
                let text = format!(
                    "`background-image` of `[window]` shows no image: {}: {error}",
                    path.display()
                );
                let diagnostic = Diagnostic::new(Code::InvalidConfig, text, About::BackgroundImage);
                self.report(platform, diagnostic);
            }
        }
        self.request_frames(platform);
    }

    /// Reads the image's file again, as its changes settled.
    pub(super) fn reload_wallpaper(&mut self, platform: &mut dyn Platform) {
        self.watch_wallpaper(platform);
        self.wallpaper.read_again();
        self.request_frames(platform);
    }
}
