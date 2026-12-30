//! The inline images that the panes' programs show, drawn: each image's
//! pixels, decoded by the platform on a thread of its own, or a program's
//! own pixels, cut to the rectangle that shows and made as small as they
//! draw, uploaded as a picture of the renderer's. A picture lives while its
//! image does, the cache holding a weak reference to it, which no other
//! image's place can take; an image that no snapshot shows lets it go
//! [`KEPT_FOR`] after the last frame that drew it; and the pictures' pixels
//! stay within [`MOST_HELD`], the least recently drawn going first, but
//! those that show, which stay past it, within [`MOST_SHOWN`]. A
//! placement draws over its cells, within its pane, as kitty's protocol
//! orders them: under the cells' backgrounds of a z below
//! [`UNDER_BACKGROUNDS`], over them and under the text of a negative one,
//! over the text otherwise. One of a part of a larger rectangle, as text
//! shows the cells of an image, draws the image of the whole rectangle, of
//! one picture for all its parts, cut to its own cells. A program's own pixels
//! are made and drawn in the frame that first shows them, up to
//! [`MOST_AT_ONCE`], so that an animation's next image, or an image that
//! text cuts, leaves no frame without it; another image draws nothing until
//! its picture is made, the decoder's thread waking the app for a frame
//! then, but one that takes the place of another of its size and its
//! number, or, of images of no number, as a sixel video's, its cells, which
//! shows the picture of the one before meanwhile, the last that was made.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant};

use lokyr_platform_core::{ImageDecoder, Platform, Waker};
use lokyr_render_core::{Item, PictureId, Rect, Renderer};
use lokyr_vt_core::terminal::{Image, ImageFormat, Placed, Source};

/// The z under which a placement draws under the cells' backgrounds, as
/// kitty's protocol tells, rather than over them.
const UNDER_BACKGROUNDS: i32 = -(1 << 30);

/// The items that draw a pane's placements: those under its cells'
/// backgrounds, those over them and under its text, and those over its
/// text, each a list within its grid, empty of no placement.
#[derive(Debug, Default)]
pub struct Layers {
    /// Under the cells' backgrounds.
    pub below: Vec<Item>,
    /// Over the cells' backgrounds, under their text.
    pub under: Vec<Item>,
    /// Over the text.
    pub over: Vec<Item>,
}

/// How long a picture stays after the last frame that drew it, once no
/// snapshot shows its image.
const KEPT_FOR: Duration = Duration::from_secs(30);

/// The most pixels of a picture's side: a larger image is made smaller,
/// as no pane shows more.
const MOST_SIDE: u32 = 4096;

/// The most pixels of the pictures held, past which the least recently
/// drawn go, but those that show: some 170 MB of the graphics' memory, of
/// their mipmaps.
const MOST_HELD: u64 = 32_000_000;

/// The most pixels of the pictures that show, in every window: those of
/// more than four displays of 6K, each covered whole, some 510 MB of the
/// graphics' memory. A picture past it is not made, as of a program that
/// places image over image, until another goes.
const MOST_SHOWN: u64 = 96_000_000;

/// The most pixels of a program's own that a frame makes pictures of
/// itself, some 3 ms of the main thread's; the decoder's thread makes the
/// others.
const MOST_AT_ONCE: u64 = 2_500_000;

/// A picture's image, by the place of its `Arc`, which the cache's weak
/// reference keeps from another image, and the rectangle of its pixels
/// that shows.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
struct Key {
    image: usize,
    source: Option<(u32, u32, u32, u32)>,
}

/// What the images that take one another's place, as the frames of an
/// animated image, have alike: their pane, their size, the rectangle of
/// their pixels that shows, and their number, or, of images that their
/// program did not number, where they draw.
#[derive(Clone, Copy, Debug)]
struct Place {
    pane: u64,
    image: u32,
    size: (u32, u32),
    source: Option<(u32, u32, u32, u32)>,
    /// The rectangle that one of no number draws over.
    at: Option<Rect>,
}

impl Place {
    /// Whether an image of `other` takes the place of one of this.
    fn is(&self, other: &Self) -> bool {
        let alike = (self.pane, self.size, self.source) == (other.pane, other.size, other.source);
        alike && (self.image == other.image || (self.at.is_some() && self.at == other.at))
    }
}

/// A picture that the renderer holds, of its size, its pixels made for a
/// size of the placement's in a frame, as the decoder makes it.
#[derive(Debug)]
struct Kept {
    image: Weak<Image>,
    place: Place,
    /// The picture and its size.
    shown: Option<(PictureId, (u32, u32))>,
    /// Whether the picture is of another image of its place, one before,
    /// which shows until its own is made; one of a place's at most, as the
    /// picture goes from each to the next.
    before: bool,
    /// A size asked of the decoder, under way.
    asked: Option<(u32, u32)>,
    /// Whether the image does not decode, which is not tried again.
    failed: bool,
    /// Whether its picture had no room beside those that show, which is
    /// tried again once there is.
    crowded: bool,
    /// When a frame last drew it.
    used: Instant,
}

impl Kept {
    /// Whether it shows the picture of one before, or nothing, until its
    /// own is made.
    fn waits(&self) -> bool {
        let shows_none = self.shown.is_none() && !self.failed;
        self.image.strong_count() > 0 && (self.before || shows_none)
    }

    /// Whether one of `panes`, those that show, holds its image in its
    /// view, as more than the terminal holds it.
    fn shows(&self, panes: &[u64]) -> bool {
        self.image.strong_count() > 1 && panes.contains(&self.place.pane)
    }
}

/// Pixels, premultiplied RGBA, of their width and height.
type Rgba = (Vec<u8>, u32, u32);

/// A picture's pixels, to upload: made for it, or its image's own, which
/// show as they are.
#[derive(Debug)]
enum Shown {
    Made(Rgba),
    Own(Arc<Image>),
}

impl Shown {
    /// The pixels, premultiplied RGBA, their width and their height.
    fn rgba(&self) -> (&[u8], u32, u32) {
        match self {
            Self::Made((rgba, width, height)) => (rgba, *width, *height),
            Self::Own(image) => (&image.data, image.width, image.height),
        }
    }
}

/// Where a placement draws: its pane, its rectangle, in pixels, and all
/// that its pane shows.
#[derive(Clone, Copy)]
struct Drawn<'a> {
    pane: u64,
    rect: Rect,
    placed: &'a [Placed],
}

/// What the decoder makes: a picture's key and place, the size asked, and
/// its pixels, or none of an image that does not decode.
#[derive(Debug)]
struct Made {
    key: Key,
    place: Place,
    size: (u32, u32),
    pixels: Option<Shown>,
}

/// A picture asked of the decoder: its key and its place, its image, which
/// the job does not keep, the rectangle of its pixels, and the size that it
/// draws at.
struct Job {
    key: Key,
    place: Place,
    image: Weak<Image>,
    source: Option<Source>,
    size: (u32, u32),
}

/// The decoder's thread: its jobs, and what it made, which it wakes the
/// main thread for.
struct Worker {
    jobs: Sender<Job>,
    made: Arc<Mutex<Vec<Made>>>,
}

impl std::fmt::Debug for Worker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Worker").finish_non_exhaustive()
    }
}

impl Worker {
    /// A thread that decodes of `decode` and wakes the main thread of
    /// `waker` for each picture made.
    fn start(decode: ImageDecoder, waker: Waker) -> Self {
        let (jobs, received) = mpsc::channel::<Job>();
        let made = Arc::new(Mutex::new(Vec::new()));
        let told = Arc::clone(&made);
        std::thread::Builder::new()
            .name("lokyr-images".to_owned())
            .spawn(move || decoding(&received, &*decode, &told, &waker))
            .ok();
        Self { jobs, made }
    }
}

/// The decoder's loop: each job's pixels, the last compressed image's
/// decoded pixels kept for the next jobs of its other rectangles, a
/// program's own pixels read of its image at each job; a job whose image
/// went is skipped. It holds an image while it reads it alone, so that one
/// that went meanwhile is gone as its picture is told.
fn decoding(
    jobs: &Receiver<Job>,
    decode: &dyn Fn(&[u8]) -> Option<lokyr_platform_core::Pixels>,
    made: &Mutex<Vec<Made>>,
    waker: &Waker,
) {
    let mut last: Option<(Weak<Image>, Option<Rgba>)> = None;
    while let Ok(job) = jobs.recv() {
        let Some(image) = job.image.upgrade() else {
            continue;
        };
        let pixels = if is_raw(&image) {
            raw_shown(&image, job.source, job.size)
        } else {
            if !last
                .as_ref()
                .is_some_and(|(last, _)| last.ptr_eq(&job.image))
            {
                // The last image's pixels go before the next one's decode.
                drop(last.take());
                let whole = decoded_pixels(&image, |data| decode(data));
                last = Some((Weak::clone(&job.image), whole));
            }
            last.as_ref()
                .and_then(|(_, whole)| whole.as_ref())
                .and_then(|whole| shown_pixels(whole, job.source, job.size))
                .map(Shown::Made)
        };
        drop(image);
        made.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(Made {
                key: job.key,
                place: job.place,
                size: job.size,
                pixels,
            });
        waker.wake();
    }
}

/// The pictures of the inline images that the frames draw.
#[derive(Debug)]
pub struct InlineImages {
    kept: HashMap<Key, Kept>,
    /// The pixels of the pictures held, and the most that they may be.
    held: u64,
    budget: u64,
    /// The most pixels that those that show may be, past the budget.
    most: u64,
    /// The panes that show, in every window, by their numbers, as the app
    /// tells before a frame of images.
    showing: Vec<u64>,
    /// The pixels of a program's own that the frame under way made
    /// pictures of itself.
    at_once: u64,
    /// What the decoder made of images that went meanwhile, for those that
    /// the frame under way shows in their place first.
    late: Vec<Made>,
    /// The decoder's thread, made as the first image needs it, of a
    /// platform that decodes off the main thread.
    worker: Option<Worker>,
}

impl Default for InlineImages {
    fn default() -> Self {
        Self {
            kept: HashMap::new(),
            held: 0,
            budget: MOST_HELD,
            most: MOST_SHOWN,
            showing: Vec::new(),
            at_once: 0,
            late: Vec::new(),
            worker: None,
        }
    }
}

/// Where a pane's grid is and what it holds: its pane, its top left corner,
/// in pixels, how many pixels up of their place its rows draw, as its view
/// is scrolled a share of a row, its cells' size, and its columns and rows.
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    /// Its pane, by its number.
    pub pane: u64,
    /// Its top left corner, in pixels.
    pub corner: (i32, i32),
    /// How many pixels up of their place its rows draw.
    pub up: i32,
    /// Its cells' width and height, in pixels.
    pub cell: (u32, u32),
    /// Its columns and its rows.
    pub size: (u16, u16),
}

impl InlineImages {
    /// The items that draw `placed`, a pane's placements as its view shows
    /// them, over `grid`, in their layers; nothing of no placement, nor of
    /// a picture still being made.
    pub fn items<R: Renderer<Error: std::fmt::Display>>(
        &mut self,
        renderer: &mut R,
        platform: &dyn Platform,
        placed: &[Placed],
        grid: Grid,
        now: Instant,
    ) -> Layers {
        self.take_made(renderer, now);
        let mut layers = Layers::default();
        for placement in placed {
            let rect = rect(placement, grid);
            // Cells of the margin of an image that is fit to its rectangle
            // show nothing of it.
            let Some(cut) = cut(placement, rect, grid) else {
                continue;
            };
            let drawn = Drawn {
                pane: grid.pane,
                rect,
                placed,
            };
            let Some(picture) = self.picture(renderer, platform, placement, drawn, now) else {
                continue;
            };
            let layer = match placement.z {
                z if z < UNDER_BACKGROUNDS => &mut layers.below,
                z if z < 0 => &mut layers.under,
                _ => &mut layers.over,
            };
            let item = Item::Picture { rect, picture };
            match cut {
                Cut::Whole => layer.push(item),
                Cut::To(cells) => layer.extend([Item::PushClip(cells), item, Item::PopClip]),
            }
        }
        let clip = Rect {
            x: grid.corner.0,
            y: grid.corner.1,
            width: grid.cell.0 * u32::from(grid.size.0),
            height: grid.cell.1 * u32::from(grid.size.1),
        };
        let clipped = |items: Vec<Item>| {
            if items.is_empty() {
                return items;
            }
            std::iter::once(Item::PushClip(clip))
                .chain(items)
                .chain(std::iter::once(Item::PopClip))
                .collect()
        };
        Layers {
            below: clipped(layers.below),
            under: clipped(layers.under),
            over: clipped(layers.over),
        }
    }

    /// Whether it holds no picture, nor waits for one.
    pub(crate) fn is_empty(&self) -> bool {
        self.kept.is_empty()
    }

    /// Takes the panes that show, in every window, by their numbers: the
    /// pictures of the images that their views hold stay as they show,
    /// whatever the others need.
    pub(crate) fn show_in(&mut self, panes: Vec<u64>) {
        self.showing = panes;
    }

    /// Whether the decoder made pictures that the next frame takes.
    pub(crate) fn has_made(&self) -> bool {
        self.worker.as_ref().is_some_and(|worker| {
            !worker
                .made
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .is_empty()
        })
    }

    /// Lets go of the pictures whose images went, of those that no frame
    /// drew for [`KEPT_FOR`] whose images no snapshot shows, as the
    /// terminal alone holds them, and of those past the budget that do not
    /// show; the end of a frame.
    pub(crate) fn let_go<R: Renderer>(&mut self, renderer: &mut R, now: Instant) {
        self.at_once = 0;
        self.late.clear();
        let mut freed = 0;
        self.kept.retain(|_, kept| {
            let holders = kept.image.strong_count();
            let stale = now.saturating_duration_since(kept.used) >= KEPT_FOR;
            let keep = holders > 1 || (holders == 1 && !stale);
            if !keep && let Some((picture, size)) = kept.shown {
                renderer.drop_picture(picture);
                freed += pixels_of(size);
            }
            keep
        });
        self.held -= freed;
        self.within_budget(renderer, None, 0);
    }

    /// How many of its pictures are of images that no terminal holds any
    /// more, which the next frame lets go.
    #[cfg(test)]
    pub(crate) fn orphans(&self) -> usize {
        self.kept
            .values()
            .filter(|kept| kept.shown.is_some() && kept.image.strong_count() == 0)
            .count()
    }

    /// Has its pictures' pixels stay within `budget`, but those that show.
    #[cfg(test)]
    pub(crate) fn set_budget(&mut self, budget: u64) {
        self.budget = budget;
    }

    /// How many pictures it holds.
    #[cfg(test)]
    pub(crate) fn held(&self) -> usize {
        self.kept
            .values()
            .filter(|kept| kept.shown.is_some())
            .count()
    }

    /// The picture of `placement`'s image and rectangle, drawn as `drawn`
    /// tells, if it is made: asked of the decoder, or made at once of a
    /// program's own pixels, within [`MOST_AT_ONCE`] a frame, and of a
    /// platform that decodes on the main thread alone, the first time, and
    /// again where it draws larger than it was made; while it is asked of
    /// the decoder, that of the image whose place it takes, if one showed.
    fn picture<R: Renderer<Error: std::fmt::Display>>(
        &mut self,
        renderer: &mut R,
        platform: &dyn Platform,
        placement: &Placed,
        drawn: Drawn<'_>,
        now: Instant,
    ) -> Option<PictureId> {
        let rect = drawn.rect;
        let key = Key {
            image: Arc::as_ptr(&placement.image) as usize,
            source: placement
                .source
                .map(|source| (source.x, source.y, source.width, source.height)),
        };
        let place = Place {
            pane: drawn.pane,
            image: placement.image.id,
            size: (placement.image.width, placement.image.height),
            source: key.source,
            at: placement.image.is_anonymous().then_some(rect),
        };
        let (own_width, own_height) = placement
            .source
            .map_or((placement.image.width, placement.image.height), |source| {
                (source.width, source.height)
            });
        let size = (
            rect.width.clamp(1, own_width.clamp(1, MOST_SIDE)),
            rect.height.clamp(1, own_height.clamp(1, MOST_SIDE)),
        );
        let kept = self.kept.entry(key).or_insert_with(|| Kept {
            image: Arc::downgrade(&placement.image),
            place,
            shown: None,
            before: false,
            asked: None,
            failed: false,
            crowded: false,
            used: now,
        });
        kept.used = now;
        kept.place = place;
        if kept.failed {
            return None;
        }
        let smaller = kept.before
            || kept
                .shown
                .is_none_or(|(_, made)| made.0 < size.0 || made.1 < size.1);
        let asked_enough = kept
            .asked
            .is_some_and(|asked| asked.0 >= size.0 && asked.1 >= size.1);
        let shown = kept.shown.map(|(picture, _)| picture);
        // One that had no room is not made anew at each frame.
        let own = kept.shown.map_or(0, |(_, size)| pixels_of(size));
        kept.crowded &= self.held - own + pixels_of(size) > self.most;
        if smaller && !asked_enough && !kept.crowded {
            kept.asked = Some(size);
            let pixels = u64::from(own_width) * u64::from(own_height);
            let at_once = is_raw(&placement.image) && self.at_once + pixels <= MOST_AT_ONCE;
            if at_once {
                self.at_once += pixels;
            } else if self.worker.is_none()
                && let Some(decode) = platform.image_decoder()
            {
                self.worker = Some(Worker::start(decode, platform.waker()));
            }
            match &self.worker {
                Some(worker) if !at_once => {
                    let job = Job {
                        key,
                        place,
                        image: Arc::downgrade(&placement.image),
                        source: placement.source,
                        size,
                    };
                    if worker.jobs.send(job).is_err() {
                        self.worker = None;
                    }
                    if shown.is_none() {
                        return self.take_before(renderer, key, place, drawn.placed, now);
                    }
                }
                _ => {
                    let pixels = if is_raw(&placement.image) {
                        raw_shown(&placement.image, placement.source, size)
                    } else {
                        decoded_pixels(&placement.image, |data| platform.decode_image(data))
                            .and_then(|whole| shown_pixels(&whole, placement.source, size))
                            .map(Shown::Made)
                    };
                    let made = Made {
                        key,
                        place,
                        size,
                        pixels,
                    };
                    self.take(renderer, made, now);
                    return self.kept.get(&key)?.shown.map(|(picture, _)| picture);
                }
            }
        }
        shown
    }

    /// Has `key`'s image, new in `place`, show the picture of the one that
    /// was there, until its own is made: that picture. It is the last that
    /// the decoder made of one that went before it showed, or that of one
    /// that showed, unless it is of the frame's placements, `placed`, or,
    /// where it draws over the same cells alone, still there, as one that
    /// scrolled away.
    fn take_before<R: Renderer<Error: std::fmt::Display>>(
        &mut self,
        renderer: &mut R,
        key: Key,
        place: Place,
        placed: &[Placed],
        now: Instant,
    ) -> Option<PictureId> {
        if let Some(late) = self.late.iter().rposition(|made| place.is(&made.place)) {
            let made = self.late.swap_remove(late);
            self.take(renderer, made, now);
            return self.kept.get(&key)?.shown.map(|(picture, _)| picture);
        }
        let shows = |image| {
            placed
                .iter()
                .any(|placed| Arc::as_ptr(&placed.image) as usize == image)
        };
        // The decoder holds one that went as it reads it.
        let went = |kept: &Kept| kept.image.strong_count() == 0 || kept.asked.is_some();
        let (_, one_before) = self.kept.iter_mut().find(|(of, kept)| {
            let takes = place.is(&kept.place) && (place.image == kept.place.image || went(kept));
            takes && kept.shown.is_some() && !shows(of.image)
        })?;
        one_before.before = false;
        let shown = one_before.shown.take()?;
        let kept = self.kept.get_mut(&key)?;
        kept.shown = Some(shown);
        kept.before = true;
        Some(shown.0)
    }

    /// Uploads the pictures that the decoder made.
    fn take_made<R: Renderer<Error: std::fmt::Display>>(&mut self, renderer: &mut R, now: Instant) {
        let Some(worker) = &self.worker else {
            return;
        };
        let made = std::mem::take(&mut *worker.made.lock().unwrap_or_else(PoisonError::into_inner));
        for made in made {
            self.take(renderer, made, now);
        }
    }

    /// Takes a picture made: uploaded in place of the one shown, of the
    /// placement that still asks for it; of an image that went meanwhile,
    /// as an animation's faster than the decoder, for the one in its place
    /// that waits for its own, or, of none, for one that comes in the
    /// frame; the least recently drawn let go past [`MOST_HELD`], and none
    /// taken where those that show leave it no room.
    fn take<R: Renderer<Error: std::fmt::Display>>(
        &mut self,
        renderer: &mut R,
        made: Made,
        now: Instant,
    ) {
        let Made {
            key,
            place,
            size,
            pixels,
        } = made;
        let own = usize::from(matches!(pixels, Some(Shown::Own(_))));
        let is_there = self
            .kept
            .get(&key)
            .is_some_and(|kept| kept.image.strong_count() > own);
        let key = if is_there {
            key
        } else {
            let mut waits = self.kept.iter();
            // Not itself, whose pixels may be the image's last holder.
            match waits.find(|&(&of, kept)| of != key && place.is(&kept.place) && kept.waits()) {
                Some((&next, _)) => next,
                None => {
                    if pixels.is_some() {
                        self.late.push(Made {
                            key,
                            place,
                            size,
                            pixels,
                        });
                    }
                    return;
                }
            }
        };
        let Some(kept) = self.kept.get_mut(&key) else {
            return;
        };
        if is_there && kept.asked == Some(size) {
            kept.asked = None;
        }
        let Some(pixels) = pixels else {
            // One that does not decode shows nothing, nor the one before.
            if is_there && (kept.shown.is_none() || kept.before) {
                kept.failed = true;
                kept.before = false;
                if let Some((picture, size)) = kept.shown.take() {
                    renderer.drop_picture(picture);
                    self.held -= pixels_of(size);
                }
            }
            return;
        };
        let (rgba, width, height) = pixels.rgba();
        let own = kept.shown.map_or(0, |(_, size)| pixels_of(size));
        let more = pixels_of((width, height)).saturating_sub(own);
        if !self.within_budget(renderer, Some(key), more) {
            if let Some(kept) = self.kept.get_mut(&key) {
                kept.crowded = true;
            }
            return;
        }
        let Some(kept) = self.kept.get_mut(&key) else {
            return;
        };
        let picture = match renderer.picture_of_pixels(rgba, width, height) {
            Ok(Some(picture)) => picture,
            Ok(None) => return,
            Err(error) => {
                eprintln!("lokyr: an inline image does not draw: {error}");
                return;
            }
        };
        if let Some((old, size)) = kept.shown.replace((picture, (width, height))) {
            renderer.drop_picture(old);
            self.held -= pixels_of(size);
        }
        self.held += pixels_of((width, height));
        kept.before = !is_there;
        kept.used = now;
    }

    /// Lets go of the least recently drawn pictures, but `keep`'s and those
    /// that show, as long as their pixels and `more` pass the budget;
    /// whether `more` fits beside those left, which show, past the budget
    /// too.
    fn within_budget<R: Renderer>(
        &mut self,
        renderer: &mut R,
        keep: Option<Key>,
        more: u64,
    ) -> bool {
        while self.held + more > self.budget {
            let oldest = self
                .kept
                .iter()
                .filter(|&(&key, kept)| {
                    Some(key) != keep && kept.shown.is_some() && !kept.shows(&self.showing)
                })
                .min_by_key(|(_, kept)| kept.used)
                .map(|(&key, _)| key);
            let Some(key) = oldest else {
                return self.held + more <= self.most;
            };
            if let Some(Kept {
                shown: Some((picture, size)),
                ..
            }) = self.kept.remove(&key)
            {
                renderer.drop_picture(picture);
                self.held -= pixels_of(size);
            }
        }
        true
    }
}

/// How many pixels a picture of `size` has, its width and its height.
fn pixels_of((width, height): (u32, u32)) -> u64 {
    u64::from(width) * u64::from(height)
}

/// The rectangle of `size` cells, its columns and its rows, whose top left
/// is `right` cells and `down` cells from the top left of `grid`.
fn cells((right, down): (i32, i32), size: (u16, u16), grid: Grid) -> Rect {
    let (cell_width, cell_height) = grid.cell;
    Rect {
        x: grid.corner.0 + right * cell_width as i32,
        y: grid.corner.1 - grid.up + down * cell_height as i32,
        width: u32::from(size.0) * cell_width,
        height: u32::from(size.1) * cell_height,
    }
}

/// What shows of the rectangle that a placement's image draws over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cut {
    /// All of it.
    Whole,
    /// What a rectangle of cells holds of it.
    To(Rect),
}

/// What shows of `placement`'s image, which draws over `rect`: its cells'
/// alone where they are a part of a larger rectangle; none where they hold
/// nothing of it.
fn cut(placement: &Placed, rect: Rect, grid: Grid) -> Option<Cut> {
    let size = (placement.columns, placement.rows);
    let own = cells((i32::from(placement.column), placement.row), size, grid);
    let ends = |rect: Rect| (rect.x + rect.width as i32, rect.y + rect.height as i32);
    let ((right, bottom), (own_right, own_bottom)) = (ends(rect), ends(own));
    if own.x >= right || own.y >= bottom || own_right <= rect.x || own_bottom <= rect.y {
        return None;
    }
    let whole = own.x <= rect.x && own.y <= rect.y && own_right >= right && own_bottom >= bottom;
    Some(if whole { Cut::Whole } else { Cut::To(own) })
}

/// The rectangle of `placement`'s image over `grid`: its cells', or, of an
/// image that keeps its proportions, the largest of them within its cells,
/// from their top left; of a part of a larger rectangle, the whole
/// rectangle's, in its middle.
fn rect(placement: &Placed, grid: Grid) -> Rect {
    let (right, down) = (i32::from(placement.column), placement.row);
    let whole = match placement.part {
        Some(part) => cells(
            (right - i32::from(part.column), down - i32::from(part.row)),
            (part.columns, part.rows),
            grid,
        ),
        None => cells((right, down), (placement.columns, placement.rows), grid),
    };
    if !placement.fit {
        return whole;
    }
    let (width, height) = (whole.width, whole.height);
    let (own_width, own_height) = placement
        .source
        .map_or((placement.image.width, placement.image.height), |source| {
            (source.width, source.height)
        });
    let (own_width, own_height) = (f64::from(own_width.max(1)), f64::from(own_height.max(1)));
    let scale = (f64::from(width) / own_width).min(f64::from(height) / own_height);
    let fitted = Rect {
        width: ((own_width * scale).round() as u32).clamp(1, width.max(1)),
        height: ((own_height * scale).round() as u32).clamp(1, height.max(1)),
        ..whole
    };
    if placement.part.is_none() {
        return fitted;
    }
    Rect {
        x: whole.x + ((width - fitted.width) / 2) as i32,
        y: whole.y + ((height - fitted.height) / 2) as i32,
        ..fitted
    }
}

/// Whether `image` holds a program's own pixels, RGBA or RGB, which need
/// no decoding.
fn is_raw(image: &Image) -> bool {
    matches!(image.format, ImageFormat::Rgba | ImageFormat::Rgb)
}

/// The pixels of a compressed `image`, premultiplied RGBA, its width and
/// its height, as `decode` makes them; none of an image that does not
/// decode, or of pixels that its size does not take.
fn decoded_pixels(
    image: &Image,
    decode: impl FnOnce(&[u8]) -> Option<lokyr_platform_core::Pixels>,
) -> Option<Rgba> {
    let decoded = decode(&image.data)?;
    let (width, height) = (decoded.width, decoded.height);
    (decoded.rgba.len() == width as usize * height as usize * 4).then_some((
        decoded.rgba,
        width,
        height,
    ))
}

/// What a placement shows of `image`, a program's own pixels: the image's
/// themselves where they show as they are, with no copy, which the
/// allocator would keep once freed, else those of [`raw_pixels`].
fn raw_shown(image: &Arc<Image>, source: Option<Source>, size: (u32, u32)) -> Option<Shown> {
    if shows_as_it_is(image, source, size) {
        return Some(Shown::Own(Arc::clone(image)));
    }
    raw_pixels(image, source, size).map(Shown::Made)
}

/// Whether the pixels of `image` show as they are: RGBA, of its size, whole
/// under `source`, no larger than `size` on either side, and each opaque or
/// empty, as premultiplying leaves them.
fn shows_as_it_is(image: &Image, source: Option<Source>, size: (u32, u32)) -> bool {
    let (width, height) = (image.width, image.height);
    image.format == ImageFormat::Rgba
        && image.data.len() == width as usize * height as usize * 4
        && within((width, height), source) == Some((0, 0, width, height))
        && width <= size.0
        && height <= size.1
        && image
            .data
            .as_chunks::<4>()
            .0
            .iter()
            .all(|pixel| pixel[3] == 255 || *pixel == [0; 4])
}

/// The pixels of `image`, a program's own, RGBA or RGB, that a placement
/// shows: those of `source` alone, premultiplied RGBA as they are read,
/// made no larger than `size` on either side; their width and height too;
/// none of pixels that the image's size does not take, or of a rectangle
/// outside them.
fn raw_pixels(image: &Image, source: Option<Source>, size: (u32, u32)) -> Option<Rgba> {
    let channels = match image.format {
        ImageFormat::Rgba => 4,
        ImageFormat::Rgb => 3,
        _ => return None,
    };
    let (width, height) = (image.width, image.height);
    if image.data.len() != width as usize * height as usize * channels {
        return None;
    }
    let (x, y, cut_width, cut_height) = within((width, height), source)?;
    let mut out = Vec::with_capacity(cut_width as usize * cut_height as usize * 4);
    for row in y..y + cut_height {
        let start = (row as usize * width as usize + x as usize) * channels;
        let line = &image.data[start..start + cut_width as usize * channels];
        if channels == 4 {
            for &[red, green, blue, alpha] in line.as_chunks::<4>().0 {
                let times =
                    |channel: u8| ((u16::from(channel) * u16::from(alpha) + 127) / 255) as u8;
                out.extend([times(red), times(green), times(blue), alpha]);
            }
        } else {
            for &[red, green, blue] in line.as_chunks::<3>().0 {
                out.extend([red, green, blue, 255]);
            }
        }
    }
    Some(fitted(out, (cut_width, cut_height), size))
}

/// The pixels of `whole`, of its width and height, that a placement shows:
/// cut to `source`, made no larger than `size` on either side; their width
/// and height too; none of a rectangle outside them.
fn shown_pixels(
    (rgba, width, height): &Rgba,
    source: Option<Source>,
    size: (u32, u32),
) -> Option<Rgba> {
    let (x, y, cut_width, cut_height) = within((*width, *height), source)?;
    if (cut_width, cut_height) == (*width, *height) {
        return Some(
            smaller(rgba, (*width, *height), size)
                .unwrap_or_else(|| (rgba.clone(), *width, *height)),
        );
    }
    let mut out = Vec::with_capacity(cut_width as usize * cut_height as usize * 4);
    for row in y..y + cut_height {
        let start = (row as usize * *width as usize + x as usize) * 4;
        out.extend_from_slice(&rgba[start..start + cut_width as usize * 4]);
    }
    Some(fitted(out, (cut_width, cut_height), size))
}

/// The rectangle of `source` within an image of `width` by `height`, or
/// the whole image of none: its left, its top, its width and its height;
/// none of a rectangle outside it.
fn within((width, height): (u32, u32), source: Option<Source>) -> Option<(u32, u32, u32, u32)> {
    let source = source.unwrap_or(Source {
        x: 0,
        y: 0,
        width,
        height,
    });
    let x = source.x.min(width);
    let y = source.y.min(height);
    let cut_width = source.width.min(width - x);
    let cut_height = source.height.min(height - y);
    (cut_width > 0 && cut_height > 0).then_some((x, y, cut_width, cut_height))
}

/// `rgba`, of `width` by `height`, as it is where it fits within `most`,
/// else made no larger than it on either side.
fn fitted(rgba: Vec<u8>, (width, height): (u32, u32), most: (u32, u32)) -> Rgba {
    smaller(&rgba, (width, height), most).unwrap_or((rgba, width, height))
}

/// `rgba`, of `width` by `height`, made no larger than `most` on either
/// side, each pixel the mean of those whose place it takes, of a side at a
/// time; none where it fits.
fn smaller(rgba: &[u8], (width, height): (u32, u32), most: (u32, u32)) -> Option<Rgba> {
    let (new_width, new_height) = (width.min(most.0.max(1)), height.min(most.1.max(1)));
    if (new_width, new_height) == (width, height) {
        return None;
    }
    // The pixels of the old side that each of the new takes: from
    // `start` to `end`, one at least.
    let spans = |old: u32, new: u32| -> Vec<(usize, usize)> {
        (0..u64::from(new))
            .map(|at| {
                let start = (at * u64::from(old) / u64::from(new)) as usize;
                let end = ((at + 1) * u64::from(old)).div_ceil(u64::from(new)) as usize;
                (start, end.max(start + 1).min(old as usize))
            })
            .collect()
    };
    let (columns, rows) = (spans(width, new_width), spans(height, new_height));
    let mut out = Vec::with_capacity(new_width as usize * new_height as usize * 4);
    for &(top, bottom) in &rows {
        for &(left, right) in &columns {
            let mut sum = [0_u32; 4];
            for row in top..bottom {
                let line =
                    &rgba[(row * width as usize + left) * 4..(row * width as usize + right) * 4];
                for pixel in line.as_chunks::<4>().0 {
                    for (total, &value) in sum.iter_mut().zip(pixel) {
                        *total += u32::from(value);
                    }
                }
            }
            let count = ((bottom - top) * (right - left)) as u32;
            out.extend(sum.map(|total| ((total + count / 2) / count) as u8));
        }
    }
    Some((out, new_width, new_height))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use lokyr_vt_core::terminal::Part;

    use super::*;
    use crate::fakes::Renderer as FakeRenderer;

    /// An image of `format`, `width` by `height`, of `data`.
    fn image(format: ImageFormat, (width, height): (u32, u32), data: Vec<u8>) -> Arc<Image> {
        Arc::new(Image {
            id: 1,
            format,
            width,
            height,
            data: Arc::from(data),
        })
    }

    /// A placement of `image` over 10 by 10 cells at the top left, of
    /// `source`.
    fn placed(image: &Arc<Image>, source: Option<Source>) -> Placed {
        Placed {
            image: Arc::clone(image),
            column: 0,
            row: 0,
            columns: 10,
            rows: 10,
            z: -1,
            fit: false,
            source,
            part: None,
        }
    }

    /// A grid of 80 by 24 cells of `cell` pixels.
    fn grid(cell: (u32, u32)) -> Grid {
        Grid {
            pane: 1,
            corner: (0, 0),
            up: 0,
            cell,
            size: (80, 24),
        }
    }

    /// The pictures that a frame of `placed` draws.
    fn drawn(
        images: &mut InlineImages,
        renderer: &mut FakeRenderer,
        placed: &[Placed],
        now: Instant,
    ) -> Vec<PictureId> {
        let platform = lokyr_platform_core::fake::Fake::default();
        let layers = images.items(renderer, &platform, placed, grid((10, 20)), now);
        layers
            .below
            .into_iter()
            .chain(layers.under)
            .chain(layers.over)
            .filter_map(|item| match item {
                Item::Picture { picture, .. } => Some(picture),
                _ => None,
            })
            .collect()
    }

    /// Waits up to 5 seconds for the decoder's pictures.
    fn wait_for_made(images: &InlineImages) {
        let started = Instant::now();
        while !images.has_made() {
            assert!(started.elapsed() < Duration::from_secs(5), "nothing made");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_program_s_pixels_are_premultiplied_and_cut_and_large_ones_made_smaller() {
        // RGBA of half an opacity, premultiplied; RGB made opaque.
        let rgba = image(ImageFormat::Rgba, (1, 1), vec![200, 100, 0, 128]);
        assert!(is_raw(&rgba));
        assert_eq!(
            raw_pixels(&rgba, None, (10, 10)),
            Some((vec![100, 50, 0, 128], 1, 1))
        );
        let rgb = image(ImageFormat::Rgb, (2, 1), vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(
            raw_pixels(&rgb, None, (10, 10)),
            Some((vec![1, 2, 3, 255, 4, 5, 6, 255], 2, 1))
        );
        // The right column of two, read alone, of a program's own pixels
        // and of decoded ones.
        let cut = Source {
            x: 1,
            y: 0,
            width: 1,
            height: 1,
        };
        assert_eq!(
            raw_pixels(&rgb, Some(cut), (10, 10)),
            Some((vec![4, 5, 6, 255], 1, 1))
        );
        let rows = image(
            ImageFormat::Rgba,
            (2, 2),
            vec![
                1, 2, 3, 255, 4, 5, 6, 255, //
                7, 8, 9, 0, 10, 20, 30, 51,
            ],
        );
        let bottom_right = Source {
            x: 1,
            y: 1,
            width: 5,
            height: 5,
        };
        assert_eq!(
            raw_pixels(&rows, Some(bottom_right), (10, 10)),
            Some((vec![2, 4, 6, 51], 1, 1))
        );
        let whole = (vec![1, 2, 3, 255, 4, 5, 6, 255], 2, 1);
        assert_eq!(
            shown_pixels(&whole, Some(cut), (10, 10)),
            Some((vec![4, 5, 6, 255], 1, 1))
        );
        assert_eq!(shown_pixels(&whole, None, (10, 10)), Some(whole.clone()));
        // A rectangle outside the image, none.
        let outside = Source {
            x: 2,
            y: 0,
            width: 1,
            height: 1,
        };
        assert_eq!(raw_pixels(&rgb, Some(outside), (10, 10)), None);
        assert_eq!(shown_pixels(&whole, Some(outside), (10, 10)), None);
        // An image of more pixels than its size, none; a PNG, the
        // platform's decoding.
        let wrong = image(ImageFormat::Rgb, (2, 2), vec![0; 3]);
        assert_eq!(raw_pixels(&wrong, None, (10, 10)), None);
        let platform = lokyr_platform_core::fake::Fake::default();
        let png = image(ImageFormat::Png, (2, 2), vec![1]);
        assert!(!is_raw(&png));
        assert_eq!(
            decoded_pixels(&png, |data| platform.decode_image(data)).map(|(_, w, h)| (w, h)),
            Some((2, 2))
        );
        // Made as small as it draws, of the means of the pixels that each
        // takes the place of, the edges' fewer too, as they are where they
        // fit.
        let (small, width, height) =
            smaller(&[0, 0, 0, 0, 200, 100, 50, 255, 0, 0, 0, 0], (3, 1), (2, 1)).unwrap();
        assert_eq!((width, height), (2, 1));
        assert_eq!(small, vec![100, 50, 25, 128, 100, 50, 25, 128]);
        assert_eq!(smaller(&[7; 16], (2, 2), (4, 4)), None);
        assert_eq!(fitted(vec![7; 16], (2, 2), (4, 4)), (vec![7; 16], 2, 2));
        let wide = image(
            ImageFormat::Rgb,
            (3, 1),
            vec![0, 0, 0, 200, 100, 50, 0, 0, 0],
        );
        assert_eq!(
            raw_pixels(&wide, None, (2, 1)).map(|(_, w, h)| (w, h)),
            Some((2, 1))
        );
    }

    #[test]
    fn a_program_s_pixels_that_show_as_they_are_upload_with_no_copy() {
        // As sixel's: each pixel opaque or empty.
        let own = image(
            ImageFormat::Rgba,
            (2, 1),
            vec![200, 100, 0, 255, 0, 0, 0, 0],
        );
        let whole = Source {
            x: 0,
            y: 0,
            width: 2,
            height: 1,
        };
        for source in [None, Some(whole)] {
            let shown = raw_shown(&own, source, (2, 1)).unwrap();
            assert!(matches!(&shown, Shown::Own(kept) if Arc::ptr_eq(kept, &own)));
            assert_eq!(shown.rgba(), (&own.data[..], 2, 1));
        }
        // Cut, made smaller, or of a pixel to premultiply: pixels made for
        // the picture.
        let left = Source { width: 1, ..whole };
        let faint = image(ImageFormat::Rgba, (1, 1), vec![200, 100, 0, 128]);
        let hidden = image(ImageFormat::Rgba, (1, 1), vec![200, 100, 0, 0]);
        for (shown, pixels) in [
            (raw_shown(&own, Some(left), (2, 1)), vec![200, 100, 0, 255]),
            (raw_shown(&own, None, (1, 1)), vec![100, 50, 0, 128]),
            (raw_shown(&faint, None, (2, 1)), vec![100, 50, 0, 128]),
            (raw_shown(&hidden, None, (2, 1)), vec![0, 0, 0, 0]),
        ] {
            let shown = shown.unwrap();
            assert!(matches!(shown, Shown::Made(_)));
            assert_eq!(shown.rgba(), (&pixels[..], 1, 1));
        }
        // RGB is never uploaded as it is, nor pixels that the image's size
        // does not take.
        let rgb = image(ImageFormat::Rgb, (1, 1), vec![1, 2, 3]);
        assert!(matches!(
            raw_shown(&rgb, None, (2, 1)),
            Some(Shown::Made(_))
        ));
        let short = image(ImageFormat::Rgba, (2, 2), vec![255; 4]);
        assert!(raw_shown(&short, None, (2, 2)).is_none());
    }

    #[test]
    fn a_picture_lives_as_its_image_does_and_another_image_takes_its_own() {
        let mut images = InlineImages::default();
        let mut renderer = FakeRenderer::default();
        let now = Instant::now();
        let first = image(ImageFormat::Rgb, (1, 1), vec![1, 2, 3]);
        assert_eq!(
            drawn(&mut images, &mut renderer, &[placed(&first, None)], now),
            [PictureId(1)]
        );
        // The image replaced by another of its size: the other's picture,
        // the first's let go as it went.
        drop(first);
        let second = image(ImageFormat::Rgb, (1, 1), vec![4, 5, 6]);
        assert_eq!(
            drawn(&mut images, &mut renderer, &[placed(&second, None)], now),
            [PictureId(2)]
        );
        images.let_go(&mut renderer, now);
        assert_eq!(renderer.dropped, [PictureId(1)]);
        assert_eq!(images.held(), 1);
        // An image that the terminal alone holds stays a while after its
        // last frame; one that a snapshot shows stays as long as it does.
        let shown = placed(&second, None);
        images.let_go(&mut renderer, now + KEPT_FOR * 2);
        assert_eq!(images.held(), 1);
        drop(shown);
        images.let_go(&mut renderer, now + KEPT_FOR / 2);
        assert_eq!(images.held(), 1);
        images.let_go(&mut renderer, now + KEPT_FOR);
        assert_eq!(images.held(), 0);
        assert_eq!(renderer.dropped, [PictureId(1), PictureId(2)]);
    }

    #[test]
    fn a_picture_is_made_as_small_as_it_draws_and_again_as_it_draws_larger() {
        let platform = lokyr_platform_core::fake::Fake::default();
        let mut images = InlineImages::default();
        let mut renderer = FakeRenderer::default();
        let now = Instant::now();
        let large = image(ImageFormat::Rgb, (400, 400), vec![9; 400 * 400 * 3]);
        let placements = [placed(&large, None)];
        // 10 by 10 cells of 10 by 20 pixels: 100 by 200.
        images.items(&mut renderer, &platform, &placements, grid((10, 20)), now);
        assert_eq!(images.held, 100 * 200);
        // Of larger cells, made again, the first let go.
        images.items(&mut renderer, &platform, &placements, grid((20, 40)), now);
        assert_eq!(images.held, 200 * 400);
        assert_eq!(renderer.dropped, [PictureId(1)]);
        // Of smaller ones, the larger kept.
        images.items(&mut renderer, &platform, &placements, grid((10, 20)), now);
        assert_eq!(renderer.pictures, 2);
    }

    #[test]
    fn the_pictures_stay_within_their_budget_the_least_recently_drawn_going() {
        let mut images = InlineImages {
            budget: 250,
            ..InlineImages::default()
        };
        let mut renderer = FakeRenderer::default();
        let now = Instant::now();
        let all: Vec<Arc<Image>> = (0..3)
            .map(|_| image(ImageFormat::Rgb, (10, 10), vec![0; 300]))
            .collect();
        for (at, image) in all.iter().enumerate() {
            let later = now + Duration::from_secs(at as u64);
            drawn(&mut images, &mut renderer, &[placed(image, None)], later);
        }
        assert_eq!(images.held(), 2);
        assert_eq!(images.held, 200);
        assert_eq!(renderer.dropped, [PictureId(1)]);
    }

    /// An image of 10 by 10 pixels of a program's own.
    fn small() -> Arc<Image> {
        image(ImageFormat::Rgb, (10, 10), vec![0; 300])
    }

    #[test]
    fn the_pictures_that_show_stay_past_their_budget_and_the_others_go() {
        let mut images = InlineImages {
            budget: 250,
            ..InlineImages::default()
        };
        images.show_in(vec![1]);
        let mut renderer = FakeRenderer::default();
        let now = Instant::now();
        let all = [small(), small(), small(), small()];
        let shown: Vec<Placed> = all.iter().map(|image| placed(image, None)).collect();
        // Each its picture, the same ones frame after frame.
        for _ in 0..3 {
            assert_eq!(drawn(&mut images, &mut renderer, &shown, now).len(), 4);
            images.let_go(&mut renderer, now);
        }
        assert_eq!((renderer.pictures, images.held), (4, 400));
        assert!(renderer.dropped.is_empty());
        // Two scrolled out of the view: back within the budget, of no new
        // picture asked for.
        let rest = shown[2..].to_vec();
        drop(shown);
        assert_eq!(drawn(&mut images, &mut renderer, &rest, now).len(), 2);
        images.let_go(&mut renderer, now);
        assert_eq!((images.held(), images.held), (2, 200));
        // Of a pane that no longer shows, as its tab went behind another,
        // the first to go.
        images.show_in(vec![2]);
        let other = [small(), small()];
        let others: Vec<Placed> = other.iter().map(|image| placed(image, None)).collect();
        let later = now + Duration::from_secs(1);
        drawn(&mut images, &mut renderer, &others, later);
        images.let_go(&mut renderer, later);
        assert_eq!((images.held(), images.held), (2, 200));
        assert_eq!(renderer.dropped.len(), 4);
    }

    #[test]
    fn a_picture_past_what_may_show_waits_for_room_without_being_made_anew() {
        let mut images = InlineImages {
            budget: 100,
            most: 250,
            ..InlineImages::default()
        };
        images.show_in(vec![1]);
        let mut renderer = FakeRenderer::default();
        let now = Instant::now();
        let all = [small(), small(), small()];
        let shown: Vec<Placed> = all.iter().map(|image| placed(image, None)).collect();
        for _ in 0..3 {
            assert_eq!(drawn(&mut images, &mut renderer, &shown, now).len(), 2);
            images.let_go(&mut renderer, now);
        }
        // Two uploaded, and the third tried once.
        assert_eq!((renderer.pictures, images.held), (2, 200));
        let crowded = |images: &InlineImages| images.kept.values().any(|kept| kept.crowded);
        assert!(crowded(&images));
        // Room for it as another goes out of the view.
        let rest = shown[1..].to_vec();
        drop(shown);
        images.let_go(&mut renderer, now);
        assert_eq!(drawn(&mut images, &mut renderer, &rest, now).len(), 2);
        assert_eq!((renderer.pictures, images.held), (3, 200));
        assert!(!crowded(&images));
    }

    #[test]
    fn the_thread_decodes_an_image_once_for_its_rectangles_then_wakes_the_app() {
        let decodes = Arc::new(AtomicUsize::new(0));
        let wakes = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&decodes);
        let decode: ImageDecoder = Arc::new(move |_: &[u8]| {
            counted.fetch_add(1, Ordering::Relaxed);
            Some(lokyr_platform_core::Pixels {
                width: 100,
                height: 100,
                rgba: vec![255; 100 * 100 * 4],
            })
        });
        let woken = Arc::clone(&wakes);
        let mut images = InlineImages {
            worker: Some(Worker::start(
                decode,
                Waker::new(move || {
                    woken.fetch_add(1, Ordering::Relaxed);
                }),
            )),
            ..InlineImages::default()
        };
        let mut renderer = FakeRenderer::default();
        let now = Instant::now();
        let png = image(ImageFormat::Png, (100, 100), vec![1]);
        // Fifty slices of the image, as a program tiles it.
        let slices: Vec<Placed> = (0..50)
            .map(|at| {
                placed(
                    &png,
                    Some(Source {
                        x: at * 2,
                        y: 0,
                        width: 2,
                        height: 100,
                    }),
                )
            })
            .collect();
        // Nothing until the thread made them.
        assert!(drawn(&mut images, &mut renderer, &slices, now).is_empty());
        let started = Instant::now();
        while wakes.load(Ordering::Relaxed) < 50 {
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "not every slice made"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        wait_for_made(&images);
        assert_eq!(drawn(&mut images, &mut renderer, &slices, now).len(), 50);
        assert_eq!(decodes.load(Ordering::Relaxed), 1);
        assert!(!images.has_made());
    }

    /// Pictures of a thread that decodes nothing.
    fn threaded() -> InlineImages {
        InlineImages {
            worker: Some(Worker::start(Arc::new(|_: &[u8]| None), Waker::new(|| ()))),
            ..InlineImages::default()
        }
    }

    #[test]
    fn a_program_s_own_pixels_draw_in_the_frame_that_first_shows_them() {
        let mut images = threaded();
        let mut renderer = FakeRenderer::default();
        let now = Instant::now();
        // An animation's images, each in place of the last, and one that
        // text cuts.
        for shade in 0..3 {
            let next = image(ImageFormat::Rgba, (10, 10), [shade, 0, 0, 255].repeat(100));
            assert_eq!(
                drawn(&mut images, &mut renderer, &[placed(&next, None)], now).len(),
                1
            );
            let cut = Source {
                x: 0,
                y: 5,
                width: 10,
                height: 5,
            };
            assert_eq!(
                drawn(&mut images, &mut renderer, &[placed(&next, Some(cut))], now).len(),
                1
            );
            images.let_go(&mut renderer, now);
        }
        // A frame's pixels past the most are the thread's, the next frame's
        // its own again.
        let most = image(
            ImageFormat::Rgba,
            (2500, 1000),
            vec![255; MOST_AT_ONCE as usize * 4],
        );
        let more = Arc::new(Image {
            id: 2,
            format: ImageFormat::Rgba,
            width: 10,
            height: 10,
            data: Arc::from(vec![255; 400]),
        });
        let both = [placed(&most, None), placed(&more, None)];
        assert_eq!(drawn(&mut images, &mut renderer, &both, now).len(), 1);
        wait_for_made(&images);
        assert_eq!(drawn(&mut images, &mut renderer, &both, now).len(), 2);
        images.let_go(&mut renderer, now);
        let after = image(ImageFormat::Rgba, (10, 10), vec![255; 400]);
        assert_eq!(
            drawn(&mut images, &mut renderer, &[placed(&after, None)], now).len(),
            1
        );
    }

    #[test]
    fn a_picture_whose_image_went_as_it_was_made_is_not_uploaded() {
        let mut images = threaded();
        let mut renderer = FakeRenderer::default();
        let now = Instant::now();
        for source in [
            None,
            // Of pixels made for the picture, rather than the image's own.
            Some(Source {
                x: 0,
                y: 0,
                width: 5,
                height: 10,
            }),
        ] {
            // The frame made as many as it may: the thread's.
            images.at_once = MOST_AT_ONCE;
            let gone = image(ImageFormat::Rgba, (10, 10), vec![255; 400]);
            assert!(drawn(&mut images, &mut renderer, &[placed(&gone, source)], now).is_empty());
            wait_for_made(&images);
            drop(gone);
            assert!(drawn(&mut images, &mut renderer, &[], now).is_empty());
            assert_eq!(renderer.pictures, 0);
            images.let_go(&mut renderer, now);
            assert!(images.kept.is_empty());
        }
    }

    /// Pictures of a thread that decodes each image of one byte of data,
    /// of that shade, and none of no data, once the test sends for it; and
    /// what tells that it started on one.
    fn held() -> (InlineImages, Sender<()>, Receiver<()>) {
        let (go, wait) = mpsc::channel::<()>();
        let (start, started) = mpsc::channel::<()>();
        let wait = Mutex::new(wait);
        let decode: ImageDecoder = Arc::new(move |data: &[u8]| {
            start.send(()).ok()?;
            wait.lock().unwrap().recv().ok()?;
            Some(lokyr_platform_core::Pixels {
                width: 10,
                height: 10,
                rgba: data.first()?.to_be_bytes().repeat(400),
            })
        });
        let images = InlineImages {
            worker: Some(Worker::start(decode, Waker::new(|| ()))),
            ..InlineImages::default()
        };
        (images, go, started)
    }

    #[test]
    fn an_image_in_the_place_of_another_shows_the_one_before_until_its_own_is_made() {
        let (mut images, go, started) = held();
        let mut renderer = FakeRenderer::default();
        let now = Instant::now();
        let frame = |shade: u8| image(ImageFormat::Png, (10, 10), vec![shade]);
        let first = frame(1);
        assert!(drawn(&mut images, &mut renderer, &[placed(&first, None)], now).is_empty());
        go.send(()).unwrap();
        wait_for_made(&images);
        let one = drawn(&mut images, &mut renderer, &[placed(&first, None)], now);
        assert_eq!(one, [PictureId(1)]);
        images.let_go(&mut renderer, now);
        // The next in its place, of its picture until its own is made, in
        // as many frames as it takes, however many images come meanwhile.
        drop(first);
        let second = frame(2);
        for _ in 0..2 {
            let shown = drawn(&mut images, &mut renderer, &[placed(&second, None)], now);
            assert_eq!(shown, [PictureId(1)]);
            images.let_go(&mut renderer, now);
        }
        for _ in 0..2 {
            started.recv().unwrap();
        }
        drop(second);
        let third = frame(3);
        for _ in 0..2 {
            let shown = drawn(&mut images, &mut renderer, &[placed(&third, None)], now);
            assert_eq!(shown, [PictureId(1)]);
            images.let_go(&mut renderer, now);
        }
        assert_eq!((images.held(), images.held), (1, 100));
        assert!(renderer.dropped.is_empty());
        // That of the second, which went as it was made, shows for the
        // third, which waits for its own still, then shows it.
        go.send(()).unwrap();
        wait_for_made(&images);
        let shown = drawn(&mut images, &mut renderer, &[placed(&third, None)], now);
        assert_eq!(shown, [PictureId(2)]);
        images.let_go(&mut renderer, now);
        assert_eq!(renderer.dropped, [PictureId(1)]);
        go.send(()).unwrap();
        wait_for_made(&images);
        for _ in 0..2 {
            let shown = drawn(&mut images, &mut renderer, &[placed(&third, None)], now);
            assert_eq!(shown, [PictureId(3)]);
            images.let_go(&mut renderer, now);
        }
        assert_eq!(renderer.dropped, [PictureId(1), PictureId(2)]);
        assert_eq!((images.held(), images.held), (1, 100));
        assert!(!images.has_made());
        // One that does not decode shows nothing, nor the one before, nor
        // one that was made meanwhile.
        drop(third);
        let fourth = frame(4);
        let shown = drawn(&mut images, &mut renderer, &[placed(&fourth, None)], now);
        assert_eq!(shown, [PictureId(3)]);
        for _ in 0..2 {
            started.recv().unwrap();
        }
        drop(fourth);
        let fifth = image(ImageFormat::Png, (10, 10), Vec::new());
        let shown = drawn(&mut images, &mut renderer, &[placed(&fifth, None)], now);
        assert_eq!(shown, [PictureId(3)]);
        go.send(()).unwrap();
        wait_for_made(&images);
        let shown = drawn(&mut images, &mut renderer, &[placed(&fifth, None)], now);
        assert_eq!(shown, [PictureId(4)]);
        go.send(()).unwrap();
        wait_for_made(&images);
        for _ in 0..2 {
            assert!(drawn(&mut images, &mut renderer, &[placed(&fifth, None)], now).is_empty());
            images.let_go(&mut renderer, now);
        }
        assert_eq!((images.held(), images.held), (0, 0));
        assert_eq!(renderer.dropped.len(), 4);
    }

    #[test]
    fn an_image_takes_the_place_of_one_of_its_pane_number_size_and_rectangle_alone() {
        let platform = lokyr_platform_core::fake::Fake::default();
        let source = |x| Source {
            x,
            y: 0,
            width: 5,
            height: 10,
        };
        let new = |id, height, source| {
            let image = Image {
                id,
                format: ImageFormat::Rgba,
                width: 10,
                height,
                data: Arc::from(vec![255; 40 * height as usize]),
            };
            placed(&Arc::new(image), source)
        };
        let of = |pane| Grid {
            pane,
            ..grid((10, 20))
        };
        for (pane, next, shows) in [
            (1, new(1, 10, Some(source(0))), true),
            (2, new(1, 10, Some(source(0))), false),
            (1, new(2, 10, Some(source(0))), false),
            (1, new(1, 11, Some(source(0))), false),
            (1, new(1, 10, Some(source(5))), false),
            (1, new(1, 10, None), false),
        ] {
            let (mut images, ..) = held();
            let mut renderer = FakeRenderer::default();
            let now = Instant::now();
            let first = [new(1, 10, Some(source(0)))];
            images.items(&mut renderer, &platform, &first, of(1), now);
            assert_eq!(images.held(), 1);
            drop(first);
            // The frame made as many as it may: the thread's.
            images.at_once = MOST_AT_ONCE;
            let layers = images.items(&mut renderer, &platform, &[next], of(pane), now);
            assert_eq!(!layers.under.is_empty(), shows, "{pane}");
        }
    }

    #[test]
    fn what_the_thread_makes_of_an_image_that_went_changes_none_but_a_stand_in() {
        let (mut images, go, started) = held();
        let mut renderer = FakeRenderer::default();
        let now = Instant::now();
        let frame = |shade: &[u8]| image(ImageFormat::Png, (10, 10), shade.to_vec());
        let raw = |shade| image(ImageFormat::Rgba, (10, 10), vec![shade; 400]);
        // One of its pixels in place of one under way: its own at once.
        let mut shown = frame(&[1]);
        assert!(drawn(&mut images, &mut renderer, &[placed(&shown, None)], now).is_empty());
        started.recv().unwrap();
        shown = raw(2);
        let own = drawn(&mut images, &mut renderer, &[placed(&shown, None)], now);
        assert_eq!(own, [PictureId(1)]);
        go.send(()).unwrap();
        wait_for_made(&images);
        let still = drawn(&mut images, &mut renderer, &[placed(&shown, None)], now);
        assert_eq!((still, renderer.pictures), (own.clone(), 1));
        // One that did not decode, in place of which another waits, which
        // shows the one before, then its own, though one that went while
        // it waited was before it.
        images.let_go(&mut renderer, now);
        shown = frame(&[]);
        let waits = drawn(&mut images, &mut renderer, &[placed(&shown, None)], now);
        assert_eq!(waits, own);
        started.recv().unwrap();
        for shade in [3, 4] {
            shown = frame(&[shade]);
            let waits = drawn(&mut images, &mut renderer, &[placed(&shown, None)], now);
            assert_eq!(waits, own);
        }
        go.send(()).unwrap();
        wait_for_made(&images);
        let waits = drawn(&mut images, &mut renderer, &[placed(&shown, None)], now);
        assert_eq!(waits, own);
        go.send(()).unwrap();
        wait_for_made(&images);
        let made = drawn(&mut images, &mut renderer, &[placed(&shown, None)], now);
        assert_eq!((made, renderer.pictures), (vec![PictureId(2)], 2));
        images.let_go(&mut renderer, now);
        assert_eq!((images.held(), images.kept.len()), (1, 1));
        assert_eq!(renderer.dropped, own);
    }

    /// An image of the id `id`, of 10 by 10 pixels.
    fn of_id(id: u32) -> Arc<Image> {
        Arc::new(Image {
            id,
            format: ImageFormat::Rgba,
            width: 10,
            height: 10,
            data: Arc::from(vec![255; 400]),
        })
    }

    /// The `nth` image of no number.
    fn anonymous(nth: u32) -> Arc<Image> {
        of_id((1 << 31) + nth)
    }

    #[test]
    fn an_image_of_no_number_takes_the_place_of_one_that_went_from_its_cells_alone() {
        let now = Instant::now();
        let at = |image: &Arc<Image>, row| Placed {
            row,
            ..placed(image, None)
        };
        // A video's, each over the cells of the one before: no frame shows
        // none, though none has its own picture yet.
        let mut images = threaded();
        let mut renderer = FakeRenderer::default();
        for nth in 0..6 {
            images.at_once = if nth == 0 { 0 } else { MOST_AT_ONCE };
            let next = anonymous(nth);
            let shown = drawn(&mut images, &mut renderer, &[at(&next, 0)], now);
            assert_eq!(shown.len(), 1, "{nth}");
            images.let_go(&mut renderer, now);
        }
        // One of other cells, and one of the cells of one that stays,
        // whether it shows elsewhere or scrolled away.
        for (stays, row) in [(false, 1), (true, 0)] {
            let mut images = threaded();
            let mut renderer = FakeRenderer::default();
            let first = anonymous(0);
            let one = drawn(&mut images, &mut renderer, &[at(&first, 0)], now);
            assert_eq!(one, [PictureId(1)]);
            let kept = stays.then(|| Arc::clone(&first));
            let elsewhere = at(&first, 5);
            drop(first);
            images.at_once = MOST_AT_ONCE;
            let next = anonymous(1);
            if stays {
                let shown = [elsewhere, at(&next, row)];
                assert_eq!(drawn(&mut images, &mut renderer, &shown, now), one);
                images.let_go(&mut renderer, now);
                images.at_once = MOST_AT_ONCE;
            } else {
                drop(elsewhere);
            }
            let last = anonymous(2);
            let shown = drawn(&mut images, &mut renderer, &[at(&last, row)], now);
            assert!(shown.is_empty(), "{stays}");
            drop(kept);
        }
    }

    #[test]
    fn an_image_of_no_number_leaves_one_that_is_still_there_its_picture() {
        let (mut images, go, _started) = held();
        let mut renderer = FakeRenderer::default();
        let now = Instant::now();
        let of = |nth: u32| {
            let image = Image {
                id: (1 << 31) + nth,
                format: ImageFormat::Png,
                width: 10,
                height: 10,
                data: Arc::from([1]),
            };
            placed(&Arc::new(image), None)
        };
        let first = [of(0)];
        assert!(drawn(&mut images, &mut renderer, &first, now).is_empty());
        go.send(()).unwrap();
        wait_for_made(&images);
        assert_eq!(drawn(&mut images, &mut renderer, &first, now).len(), 1);
        drop(first);
        // The next shows the first's while its own is made, and one that
        // comes over the same cells shows none, not that.
        let next = of(1);
        let one = drawn(&mut images, &mut renderer, std::slice::from_ref(&next), now);
        assert_eq!(one, [PictureId(1)]);
        let both = [next, of(2)];
        assert_eq!(drawn(&mut images, &mut renderer, &both, now), one);
        for _ in 0..2 {
            go.send(()).unwrap();
            wait_for_made(&images);
            drawn(&mut images, &mut renderer, &both, now);
        }
        assert_eq!(drawn(&mut images, &mut renderer, &both, now).len(), 2);
        // Nor does one shown while they are not, as on the other screen.
        assert!(drawn(&mut images, &mut renderer, &[of(3)], now).is_empty());
        assert_eq!(drawn(&mut images, &mut renderer, &both, now).len(), 2);
    }

    #[test]
    fn images_that_go_before_their_pictures_are_made_show_those_of_the_ones_before() {
        // Of a number, and of none: each frame shows another image, whose
        // picture is made before the next one, but after its own.
        for numbered in [true, false] {
            let mut images = threaded();
            let mut renderer = FakeRenderer::default();
            let now = Instant::now();
            for nth in 0..6 {
                images.at_once = MOST_AT_ONCE;
                let next = if numbered { of_id(1) } else { anonymous(nth) };
                let shown = drawn(&mut images, &mut renderer, &[placed(&next, None)], now);
                assert_eq!(shown.len(), usize::from(nth > 0), "{numbered} {nth}");
                images.let_go(&mut renderer, now);
                wait_for_made(&images);
            }
            // A picture a frame, the ones before let go.
            assert_eq!(renderer.pictures, 5);
            assert_eq!((renderer.dropped.len(), images.held()), (4, 1));
        }
    }

    #[test]
    fn a_picture_of_an_image_that_went_shows_in_its_place_alone() {
        // Two places that wait, of which either may be looked at first.
        for _ in 0..16 {
            let (mut images, go, started) = held();
            let mut renderer = FakeRenderer::default();
            let now = Instant::now();
            let of = |id, shade| {
                let image = Image {
                    id,
                    format: ImageFormat::Png,
                    width: 10,
                    height: 10,
                    data: Arc::from([shade]),
                };
                placed(&Arc::new(image), None)
            };
            let first = [of(1, 1), of(2, 1)];
            assert!(drawn(&mut images, &mut renderer, &first, now).is_empty());
            for _ in 0..2 {
                started.recv().unwrap();
                go.send(()).unwrap();
                wait_for_made(&images);
                drawn(&mut images, &mut renderer, &first, now);
            }
            let shown = drawn(&mut images, &mut renderer, &first, now);
            assert_eq!(shown, [PictureId(1), PictureId(2)]);
            // The first's next goes as it is made, another in its place,
            // while the second's next waits.
            drop(first);
            let mut next = [of(1, 2), of(2, 2)];
            drawn(&mut images, &mut renderer, &next, now);
            started.recv().unwrap();
            next[0] = of(1, 3);
            let shown = drawn(&mut images, &mut renderer, &next, now);
            assert_eq!(shown, [PictureId(1), PictureId(2)]);
            go.send(()).unwrap();
            wait_for_made(&images);
            let shown = drawn(&mut images, &mut renderer, &next, now);
            assert_eq!(shown, [PictureId(3), PictureId(2)]);
        }
    }

    #[test]
    fn a_picture_that_draws_larger_stays_where_it_does_not_decode_again() {
        let platform = lokyr_platform_core::fake::Fake::default();
        let (mut images, go, _started) = held();
        let mut renderer = FakeRenderer::default();
        let now = Instant::now();
        let mut shown = |images: &mut InlineImages, placed: &Placed, cell| {
            let placed = std::slice::from_ref(placed);
            let layers = images.items(&mut renderer, &platform, placed, grid(cell), now);
            let pictures = layers.under.into_iter().filter_map(|item| match item {
                Item::Picture { picture, .. } => Some(picture),
                _ => None,
            });
            pictures.collect::<Vec<_>>()
        };
        // Half as large as its pixels, then another image, so that the
        // thread keeps the first's no more.
        let one = placed(&image(ImageFormat::Png, (20, 20), vec![1]), None);
        let other = placed(&image(ImageFormat::Png, (20, 10), vec![2]), None);
        for placed in [&one, &other] {
            assert_eq!(shown(&mut images, placed, (1, 1)), []);
            go.send(()).unwrap();
            wait_for_made(&images);
            assert_eq!(shown(&mut images, placed, (1, 1)).len(), 1);
        }
        assert_eq!(shown(&mut images, &one, (10, 20)), [PictureId(1)]);
        drop(go);
        wait_for_made(&images);
        for _ in 0..2 {
            assert_eq!(shown(&mut images, &one, (10, 20)), [PictureId(1)]);
        }
    }

    #[test]
    fn a_placement_s_z_tells_its_layer_as_kitty_s_protocol_does() {
        let platform = lokyr_platform_core::fake::Fake::default();
        let mut images = InlineImages::default();
        let mut renderer = FakeRenderer::default();
        let image = image(ImageFormat::Rgb, (1, 1), vec![0; 3]);
        let at = |z: i32| Placed {
            z,
            ..placed(&image, None)
        };
        let layers = images.items(
            &mut renderer,
            &platform,
            &[
                at(UNDER_BACKGROUNDS - 1),
                at(UNDER_BACKGROUNDS),
                at(-1),
                at(0),
            ],
            grid((10, 20)),
            Instant::now(),
        );
        // Each layer within its pane's clip.
        assert_eq!(
            (layers.below.len(), layers.under.len(), layers.over.len()),
            (3, 4, 3)
        );
    }

    #[test]
    fn a_placement_s_rectangle_keeps_its_image_s_proportions_from_its_top_left() {
        let grid = Grid {
            pane: 1,
            corner: (100, 50),
            up: 0,
            cell: (10, 20),
            size: (80, 24),
        };
        let placed = Placed {
            image: image(ImageFormat::Png, (200, 100), Vec::new()),
            column: 2,
            row: -1,
            columns: 10,
            rows: 10,
            z: -1,
            fit: true,
            source: None,
            part: None,
        };
        // A box of 100 by 200 pixels: the image's 100 by 50, at the top.
        assert_eq!(
            rect(&placed, grid),
            Rect {
                x: 120,
                y: 30,
                width: 100,
                height: 50
            }
        );
        let stretched = Placed {
            fit: false,
            ..placed
        };
        assert_eq!(rect(&stretched, grid).height, 200);
    }

    /// The cells of `image` that a text shows from `at` of the grid, `size`
    /// of them, from `from` of a rectangle of 7 columns by 4 rows, each a
    /// column and a row.
    fn shown(image: &Arc<Image>, at: (u16, i32), size: (u16, u16), from: (u16, u16)) -> Placed {
        Placed {
            column: at.0,
            row: at.1,
            columns: size.0,
            rows: size.1,
            fit: true,
            part: Some(Part {
                column: from.0,
                row: from.1,
                columns: 7,
                rows: 4,
            }),
            ..placed(image, None)
        }
    }

    #[test]
    fn a_part_of_an_image_is_cut_of_the_whole_fit_in_the_middle_of_its_rectangle() {
        let grid = Grid {
            pane: 1,
            corner: (100, 50),
            up: 5,
            cell: (10, 20),
            size: (80, 24),
        };
        let square = image(ImageFormat::Rgb, (1, 1), vec![0; 3]);
        let area = |x, y, width, height| Rect {
            x,
            y,
            width,
            height,
        };
        // 7 by 4 cells, 70 by 80 pixels: an image of 70 by 70, 5 pixels
        // down of the rectangle's top, wherever its cells are.
        let whole = shown(&square, (3, 2), (7, 4), (0, 0));
        assert_eq!(rect(&whole, grid), area(130, 90, 70, 70));
        assert_eq!(
            cut(&whole, rect(&whole, grid), grid),
            Some(Cut::Whole),
            "every cell"
        );
        let part = shown(&square, (3, -1), (2, 1), (5, 3));
        assert_eq!(rect(&part, grid), area(80, -30, 70, 70));
        assert_eq!(
            cut(&part, rect(&part, grid), grid),
            Some(Cut::To(area(130, 25, 20, 20)))
        );
        // Its middle columns and every row of it: cut at both sides.
        let middle = shown(&square, (0, 0), (5, 4), (1, 0));
        assert_eq!(rect(&middle, grid), area(90, 50, 70, 70));
        assert_eq!(
            cut(&middle, rect(&middle, grid), grid),
            Some(Cut::To(area(100, 45, 50, 80)))
        );
        // An image of 20 by 80 in the middle, 25 pixels of a margin each
        // side: the cells of the margins show nothing, the one that an edge
        // crosses its share, and those that hold it all, uncut.
        let tall = image(ImageFormat::Png, (1, 4), Vec::new());
        for (from, columns, shows) in [
            (0, 2, None),
            (2, 1, Some(Cut::To(area(100, 45, 10, 80)))),
            (2, 3, Some(Cut::Whole)),
            (4, 1, Some(Cut::To(area(100, 45, 10, 80)))),
            (5, 2, None),
        ] {
            let part = shown(&tall, (0, 0), (columns, 4), (from, 0));
            let rect = rect(&part, grid);
            assert_eq!(rect, area(125 - 10 * i32::from(from), 45, 20, 80));
            assert_eq!(cut(&part, rect, grid), shows, "{from}");
        }
        // Margins of a cell each, which end at its edge.
        let narrow = image(ImageFormat::Png, (5, 8), Vec::new());
        for (from, shows) in [(0, false), (1, true), (5, true), (6, false)] {
            let part = shown(&narrow, (0, 0), (1, 4), (from, 0));
            let cut = cut(&part, rect(&part, grid), grid);
            assert_eq!(cut.is_some(), shows, "column {from}");
        }
        let low = image(ImageFormat::Png, (7, 4), Vec::new());
        for (from, shows) in [(0, false), (1, true), (2, true), (3, false)] {
            let part = shown(&low, (0, 0), (7, 1), (0, from));
            let cut = cut(&part, rect(&part, grid), grid);
            assert_eq!(cut.is_some(), shows, "row {from}");
        }
        // An image of its rectangle's proportions, whose edges are its own.
        let full = image(ImageFormat::Png, (7, 8), Vec::new());
        let all = shown(&full, (0, 0), (7, 4), (0, 0));
        assert_eq!(cut(&all, rect(&all, grid), grid), Some(Cut::Whole));
        // And of one that leaves a margin above and below.
        let wide = image(ImageFormat::Png, (7, 1), Vec::new());
        for (from, shows) in [
            (0, None),
            (1, Some(Cut::To(area(100, 45, 70, 20)))),
            (2, Some(Cut::To(area(100, 45, 70, 20)))),
            (3, None),
        ] {
            let part = shown(&wide, (0, 0), (7, 1), (0, from));
            let rect = rect(&part, grid);
            assert_eq!(rect, area(100, 45 + 35 - 20 * i32::from(from), 70, 10));
            assert_eq!(cut(&part, rect, grid), shows, "{from}");
        }
        // A placement of its own is cut to nothing, though its image takes
        // a part of its cells.
        let own = Placed {
            part: None,
            ..shown(&tall, (0, 0), (7, 4), (0, 0))
        };
        assert_eq!(cut(&own, rect(&own, grid), grid), Some(Cut::Whole));
    }

    #[test]
    fn the_parts_of_an_image_draw_of_one_picture_each_in_its_own_cells() {
        let platform = lokyr_platform_core::fake::Fake::default();
        let mut images = InlineImages::default();
        let mut renderer = FakeRenderer::default();
        let tall = image(ImageFormat::Rgb, (1, 4), vec![0; 12]);
        // Two of its parts, its margin's cells, and a whole one.
        let placed = [
            shown(&tall, (0, 0), (3, 1), (0, 0)),
            shown(&tall, (9, 0), (2, 4), (0, 0)),
            shown(&tall, (3, 1), (4, 1), (3, 1)),
            shown(&tall, (20, 0), (7, 4), (0, 0)),
        ];
        let layers = images.items(
            &mut renderer,
            &platform,
            &placed,
            grid((10, 20)),
            Instant::now(),
        );
        assert!(layers.below.is_empty() && layers.over.is_empty());
        let told: Vec<_> = layers
            .under
            .iter()
            .map(|item| match item {
                Item::PushClip(rect) => format!("clip {},{}", rect.x, rect.y),
                Item::PopClip => "end".to_owned(),
                Item::Picture { rect, picture } => format!("{} {},{}", picture.0, rect.x, rect.y),
                _ => "other".to_owned(),
            })
            .collect();
        assert_eq!(
            told,
            [
                // The pane's own.
                "clip 0,0", //
                "clip 0,0",
                "1 25,0",
                "end", //
                "clip 30,20",
                "1 25,0",
                "end",     //
                "1 225,0", //
                "end",
            ]
        );
        assert_eq!(images.held(), 1);
        // The margin alone asks for no picture.
        let mut images = InlineImages::default();
        images.items(
            &mut renderer,
            &platform,
            &placed[1..2],
            grid((10, 20)),
            Instant::now(),
        );
        assert!(images.kept.is_empty());
    }
}
