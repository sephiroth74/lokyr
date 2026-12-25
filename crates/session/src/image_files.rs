//! The images that a pane's program names by a file, a temporary file or
//! shared memory, rather than write them: which the session reads, and how.
//!
//! What names them is whatever writes to the terminal, which may not be a
//! program of this machine: a host at the other end of `ssh` could learn
//! which files are here of what reads and what does not, or have one
//! removed. So a terminal whose programs may pass on another machine's
//! output reads none; a file that is not a temporary one of the protocol's
//! is a PNG alone, and never removed; and all that fails fails alike, as
//! the terminal replies.

use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use lokyr_pty::{Foreground, HeldFile};
use lokyr_vt_core::terminal::{ImageFile, ImageFormat, ImageMedium};

/// The most that the output waits for a read, as of a file on a volume
/// that does not answer, or that asks the user first.
const READ_WITHIN: Duration = Duration::from_secs(5);

/// How long a look at the terminal's programs counts for the images that
/// come after it, of the same program: a video's come at each frame.
const LOOKED_FOR: Duration = Duration::from_secs(1);

/// What the path of a temporary file holds that a program makes for its
/// terminal to read, and to remove.
const TEMPORARY: &[u8] = b"tty-graphics-protocol";

/// The first bytes of a PNG.
const PNG: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

/// The folders whose files are the system's own to tell of devices and
/// processes, which no image is in, but Linux's of shared memory.
const SYSTEMS: [&str; 4] = ["/dev", "/proc", "/sys", "/run"];

/// Linux's folder of shared memory, which programs keep temporary files in.
const SHARED: &str = "/dev/shm";

/// What the I/O thread keeps to read the images' files.
#[derive(Default)]
pub(crate) struct ImageFiles {
    /// The last look at the terminal's programs: its foreground's group,
    /// when, and whether one may pass on what runs elsewhere.
    looked: Option<(Option<u32>, Instant, bool)>,
    /// A read that outlasted its wait, while it still goes on.
    late: Option<JoinHandle<()>>,
}

impl ImageFiles {
    /// The bytes of `file`, as the program in the terminal of `foreground`
    /// named it, read on a thread of its own, waited for
    /// [`READ_WITHIN`] at most: none of a terminal whose programs may run
    /// elsewhere, nor while an earlier read still goes on.
    pub(crate) fn read(
        &mut self,
        file: ImageFile,
        foreground: Option<&Foreground>,
    ) -> Option<Vec<u8>> {
        if self.may_relay(foreground?) || self.late.as_ref().is_some_and(|late| !late.is_finished())
        {
            return None;
        }
        self.late = None;
        self.waited(READ_WITHIN, move || read(&file, &temporary_folders()))
    }

    /// What `read` gives, on a thread of its own, within `most`; a read
    /// that takes longer is left to end by itself, for none.
    fn waited(
        &mut self,
        most: Duration,
        read: impl FnOnce() -> Option<Vec<u8>> + Send + 'static,
    ) -> Option<Vec<u8>> {
        let (give, given) = mpsc::sync_channel(1);
        let reader = thread::Builder::new()
            .name("session-image".into())
            .spawn(move || {
                let _ = give.send(read());
            })
            .ok()?;
        match given.recv_timeout(most) {
            Ok(bytes) => bytes,
            Err(_) => {
                self.late = Some(reader);
                None
            }
        }
    }

    /// Whether a program of `foreground`'s terminal may pass on what runs
    /// elsewhere, of a look a second at most while the same program is in
    /// front.
    fn may_relay(&mut self, foreground: &Foreground) -> bool {
        let group = foreground.group();
        if let Some((of, at, relays)) = self.looked
            && of == group
            && at.elapsed() < LOOKED_FOR
        {
            return relays;
        }
        let relays = foreground.may_relay();
        self.looked = Some((group, Instant::now(), relays));
        relays
    }
}

/// The folders of temporary files, by their real paths: the system's, and
/// this process's own, which the programs that it starts take from it.
fn temporary_folders() -> Vec<PathBuf> {
    [PathBuf::from("/tmp"), std::env::temp_dir(), SHARED.into()]
        .into_iter()
        .filter_map(|folder| fs::canonicalize(folder).ok())
        .collect()
}

/// The bytes of `file`, read; a temporary file in one of the folders
/// `temporary` is then removed, and shared memory unlinked. None of
/// anything but a regular file, or shared memory, that holds them.
fn read(file: &ImageFile, temporary: &[PathBuf]) -> Option<Vec<u8>> {
    if file.medium == ImageMedium::SharedMemory {
        return read_shared(file);
    }
    let path = Path::new(OsStr::from_bytes(&file.name));
    if !path.is_absolute() {
        return None;
    }
    let path = fs::canonicalize(path).ok()?;
    if is_the_system_s(&path) {
        return None;
    }
    if file.medium == ImageMedium::Temporary && is_temporary(&path, temporary) {
        let opened = HeldFile::open(&path)?;
        let bytes = part(opened.file(), file);
        opened.remove();
        return bytes;
    }
    // Of another file, a PNG alone, so that nothing tells that it is there.
    if file.format != ImageFormat::Png {
        return None;
    }
    part(&lokyr_pty::open_regular(&path)?, file)
}

/// Whether `path` is in one of [`SYSTEMS`], but in [`SHARED`].
fn is_the_system_s(path: &Path) -> bool {
    SYSTEMS.iter().any(|system| path.starts_with(system)) && !path.starts_with(SHARED)
}

/// Whether the file at `path`, its real one, is a temporary one that a
/// program made for its terminal: in one of the folders `temporary`, of a
/// path that holds [`TEMPORARY`] under it.
fn is_temporary(path: &Path, temporary: &[PathBuf]) -> bool {
    temporary.iter().any(|folder| {
        path.strip_prefix(folder).is_ok_and(|under| {
            under
                .as_os_str()
                .as_bytes()
                .windows(TEMPORARY.len())
                .any(|window| window == TEMPORARY)
        })
    })
}

/// The part of `opened`, a regular file, that `file` tells: none of one
/// that ends before it, or of a PNG that starts as none.
fn part(mut opened: &File, file: &ImageFile) -> Option<Vec<u8>> {
    let there = opened.metadata().ok()?.len().checked_sub(file.offset)?;
    let count = file.size.unwrap_or(there).min(file.most as u64);
    opened.seek(SeekFrom::Start(file.offset)).ok()?;
    let mut bytes = Vec::new();
    if file.format == ImageFormat::Png && !file.compressed {
        let mut first = [0; PNG.len()];
        opened.read_exact(&mut first).ok()?;
        if count < PNG.len() as u64 || first != *PNG {
            return None;
        }
        bytes.extend_from_slice(&first);
    }
    bytes.reserve_exact(usize::try_from(count).ok()?.saturating_sub(bytes.len()));
    let rest = count - bytes.len() as u64;
    opened.take(rest).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 == count).then_some(bytes)
}

/// The bytes of the shared memory that `file` names, which is unlinked once
/// read, where it is the image's own: read to its end, and of a PNG, where
/// it is one, rather than another program's memory of that name.
fn read_shared(file: &ImageFile) -> Option<Vec<u8>> {
    let read = lokyr_pty::read_shared_memory(&file.name, file.offset, file.size, file.most)?;
    let image = file.format != ImageFormat::Png || file.compressed || read.bytes.starts_with(PNG);
    if !image {
        return None;
    }
    if read.to_end {
        lokyr_pty::unlink_shared_memory(&file.name);
    }
    Some(read.bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    /// A folder of the test's own, by its real path, and one in it that
    /// stands for the system's folder of temporary files.
    fn folders(name: &str) -> (PathBuf, Vec<PathBuf>) {
        let folder = std::env::temp_dir().join(format!("lokyr-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("temporary")).unwrap();
        let folder = fs::canonicalize(folder).unwrap();
        let temporary = vec![folder.join("temporary")];
        (folder, temporary)
    }

    /// The file that a program names by `path`, of `medium` and `format`.
    fn named(path: impl AsRef<OsStr>, medium: ImageMedium, format: ImageFormat) -> ImageFile {
        ImageFile {
            medium,
            name: path.as_ref().as_bytes().to_vec(),
            format,
            compressed: false,
            offset: 0,
            size: None,
            most: 1000,
        }
    }

    /// The bytes of a PNG as far as its first ones tell.
    fn png() -> Vec<u8> {
        [&PNG[..], b"the rest"].concat()
    }

    #[test]
    fn a_file_is_read_where_it_is_a_png_and_stays() {
        let (folder, temporary) = folders("image-file");
        let image = folder.join("image.png");
        fs::write(&image, png()).unwrap();
        let of = |path: &Path| {
            read(
                &named(path, ImageMedium::File, ImageFormat::Png),
                &temporary,
            )
        };
        assert_eq!(of(&image), Some(png()));
        // A link to it, and the folder's own of its parent.
        let link = folder.join("link");
        symlink(&image, &link).unwrap();
        assert_eq!(of(&link), Some(png()));
        assert_eq!(of(&folder.join("temporary/../image.png")), Some(png()));
        // A file that is no PNG, a shorter one, and an empty one, as one
        // that is not there, a folder and a link round itself.
        let (text, short, empty) = (
            folder.join("text"),
            folder.join("short"),
            folder.join("none"),
        );
        fs::write(&text, b"root:*:0:0:System Administrator").unwrap();
        fs::write(&short, &PNG[..4]).unwrap();
        fs::write(&empty, b"").unwrap();
        let round = folder.join("round");
        symlink(&round, &round).unwrap();
        for path in [
            &text,
            &short,
            &empty,
            &folder.join("missing"),
            &folder,
            &round,
        ] {
            assert_eq!(of(path), None, "{}", path.display());
        }
        // A path of no root, which leads to the image from here, and the
        // system's folders.
        let up = std::env::current_dir().unwrap().components().count() - 1;
        let from_here = PathBuf::from("../".repeat(up)).join(image.strip_prefix("/").unwrap());
        assert!(from_here.exists());
        assert_eq!(of(&from_here), None);
        for path in ["", "/dev/null", "/dev/zero", "/dev/fd/0"] {
            assert_eq!(of(Path::new(path)), None, "{path}");
        }
        for (path, system) in [
            ("/dev/disk0", true),
            ("/proc/1/environ", true),
            ("/dev/shm/image.png", false),
            ("/devices/image.png", false),
        ] {
            assert_eq!(is_the_system_s(Path::new(path)), system, "{path}");
        }
        assert!(image.exists() && text.exists());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_named_pipe_is_refused_without_a_wait() {
        let (folder, temporary) = folders("image-pipe");
        let pipe = folder.join("temporary/tty-graphics-protocol-pipe");
        let made = std::process::Command::new("mkfifo").arg(&pipe).status();
        assert!(made.unwrap().success());
        for medium in [ImageMedium::File, ImageMedium::Temporary] {
            assert_eq!(
                read(&named(&pipe, medium, ImageFormat::Png), &temporary),
                None
            );
        }
        assert!(pipe.exists());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_temporary_file_of_the_protocol_s_is_removed_once_read_and_no_other() {
        let (folder, temporary) = folders("image-temporary");
        let of =
            |path: &Path, format| read(&named(path, ImageMedium::Temporary, format), &temporary);
        // Of plain pixels too, by its name or its folder's, and one whose
        // bytes are no image.
        let own = folder.join("temporary/tty-graphics-protocol-1");
        fs::write(&own, [1, 2, 3]).unwrap();
        assert_eq!(of(&own, ImageFormat::Rgb), Some(vec![1, 2, 3]));
        assert!(!own.exists());
        let within = folder.join("temporary/tty-graphics-protocol/2.png");
        fs::create_dir(within.parent().unwrap()).unwrap();
        fs::write(&within, png()).unwrap();
        assert_eq!(of(&within, ImageFormat::Png), Some(png()));
        assert!(!within.exists());
        fs::write(&own, b"no image").unwrap();
        assert_eq!(of(&own, ImageFormat::Png), None);
        assert!(!own.exists());
        // Another name, or another folder: read as any file is, and left.
        for path in ["temporary/other", "tty-graphics-protocol-outside"] {
            let path = folder.join(path);
            fs::write(&path, png()).unwrap();
            assert_eq!(
                of(&path, ImageFormat::Png),
                Some(png()),
                "{}",
                path.display()
            );
            assert_eq!(of(&path, ImageFormat::Rgb), None, "{}", path.display());
            assert!(path.exists());
        }
        // A link of the protocol's name to a file elsewhere takes nothing
        // away, nor reads another file than a PNG.
        let text = folder.join("text");
        fs::write(&text, [1, 2, 3]).unwrap();
        symlink(&text, &own).unwrap();
        assert_eq!(of(&own, ImageFormat::Rgb), None);
        assert!(text.exists() && own.exists());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_temporary_file_goes_from_where_it_was_read_alone() {
        let (folder, temporary) = folders("image-swapped");
        let own = folder.join("temporary/tty-graphics-protocol");
        let path = own.join("image");
        fs::create_dir(&own).unwrap();
        fs::create_dir(folder.join("elsewhere")).unwrap();
        fs::write(&path, [1, 2, 3]).unwrap();
        fs::write(folder.join("elsewhere/image"), b"another").unwrap();
        // A link in the place of its folder, as one took it once the path
        // was looked at: neither read nor removed.
        fs::rename(&own, folder.join("aside")).unwrap();
        symlink(folder.join("elsewhere"), &own).unwrap();
        assert!(HeldFile::open(&path).is_none());
        let file = named(&path, ImageMedium::Temporary, ImageFormat::Rgb);
        assert_eq!(read(&file, &temporary), None);
        assert!(path.exists() && folder.join("aside/image").exists());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_part_of_a_file_is_read_within_it() {
        let (folder, temporary) = folders("image-part");
        let path = folder.join("temporary/tty-graphics-protocol");
        let part = |offset, size, most| {
            fs::write(&path, b"0123456789").unwrap();
            let file = ImageFile {
                offset,
                size,
                most,
                ..named(&path, ImageMedium::Temporary, ImageFormat::Rgb)
            };
            read(&file, &temporary)
        };
        assert_eq!(part(2, Some(3), 1000), Some(b"234".to_vec()));
        assert_eq!(part(8, None, 1000), Some(b"89".to_vec()));
        // The most counts over a size that the program got wrong.
        assert_eq!(part(0, Some(500), 3), Some(b"012".to_vec()));
        assert_eq!(part(0, None, 4), Some(b"0123".to_vec()));
        for (offset, size) in [(8, Some(3)), (11, None), (u64::MAX, None), (0, Some(11))] {
            assert_eq!(part(offset, size, 1000), None, "{offset} {size:?}");
        }
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn shared_memory_is_unlinked_once_read_where_it_is_the_image() {
        let of = |name: &[u8], format, size| {
            let file = ImageFile {
                size,
                ..named(OsStr::from_bytes(name), ImageMedium::SharedMemory, format)
            };
            read(&file, &[])
        };
        let there = |name: &[u8]| lokyr_pty::read_shared_memory(name, 0, Some(1), 1).is_some();
        let pixels = lokyr_pty::make_shared_memory("image-pixels", &[1, 2, 3]);
        assert_eq!(of(&pixels, ImageFormat::Rgb, Some(3)), Some(vec![1, 2, 3]));
        assert!(!there(&pixels));
        // Its size told, as the system may tell a longer one.
        let image = lokyr_pty::make_shared_memory("image-png", &png());
        let size = Some(png().len() as u64);
        assert_eq!(of(&image, ImageFormat::Png, size), Some(png()));
        assert!(!there(&image));
        // Another program's memory is no image, or larger than the one
        // named: left as it is.
        let other = lokyr_pty::make_shared_memory("image-other", &[7; 100_000]);
        assert_eq!(of(&other, ImageFormat::Png, None), None);
        assert_eq!(of(&other, ImageFormat::Rgb, Some(3)), Some(vec![7; 3]));
        assert!(there(&other));
        assert!(lokyr_pty::unlink_shared_memory(&other));
        assert_eq!(of(&other, ImageFormat::Rgb, Some(3)), None);
    }

    #[test]
    fn a_pane_of_no_terminal_of_this_machine_s_reads_no_file() {
        let (folder, _) = folders("image-nowhere");
        let image = folder.join("image.png");
        fs::write(&image, png()).unwrap();
        let file = named(&image, ImageMedium::File, ImageFormat::Png);
        assert_eq!(read(&file, &[]), Some(png()));
        assert_eq!(ImageFiles::default().read(file, None), None);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_read_that_does_not_end_is_left_and_the_next_waits_for_none() {
        let mut files = ImageFiles::default();
        let (go, wait) = mpsc::channel::<()>();
        let held = files.waited(Duration::from_millis(1), move || {
            let _ = wait.recv();
            Some(vec![1])
        });
        assert_eq!(held, None);
        assert!(files.late.as_ref().is_some_and(|late| !late.is_finished()));
        drop(go);
        files.late.take().unwrap().join().unwrap();
        assert_eq!(files.waited(READ_WITHIN, || Some(vec![2])), Some(vec![2]));
        assert!(files.late.is_none());
    }
}
