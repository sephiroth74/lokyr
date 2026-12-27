//! What the system's preview shows in the place of what it is asked to: a
//! file of the app's own, in a folder that the user alone reads, which goes
//! with it.

use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// How large a file can be for its text to be copied, in bytes: past it,
/// the preview shows what it does of the file itself.
pub const MOST_TEXT: usize = 10 * 1024 * 1024;

/// How long a file's name can be, in bytes, on the file systems that the
/// platforms make temporary folders on.
const LONGEST_NAME: usize = 255;

/// How the names of the files' folders start, before the process's id and
/// the folder's number in it.
const FOLDER: &str = "lokyr-quick-look-";

/// Removes from `folder`, the temporary folder that the files' own are in,
/// those that a process which ended before it could, as a crash's, left
/// there: the ones of the processes that `runs` says run no more.
pub fn sweep(folder: &Path, runs: impl Fn(u32) -> bool) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let left = entry
            .file_name()
            .to_str()
            .and_then(owner_of)
            .is_some_and(|owner| !runs(owner));
        // A link of such a name is none of theirs.
        if left && entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

/// The id of the process that made the folder of `name`, if it is one of
/// the files' own.
fn owner_of(name: &str) -> Option<u32> {
    let (owner, number) = name.strip_prefix(FOLDER)?.split_once('-')?;
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    (digits(owner) && digits(number)).then(|| owner.parse().ok())?
}

/// A file that the preview shows in the place of another, or of a page, in
/// a folder of its own, both of which go with it.
#[derive(Debug)]
pub struct PreviewFile {
    folder: PathBuf,
    path: PathBuf,
}

impl PreviewFile {
    /// A file of `name` that `write` makes at the path that it is given, in
    /// a new folder.
    pub fn new(name: &OsStr, write: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<Self> {
        /// The number of the next folder.
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let folder = std::env::temp_dir().join(format!(
            "{FOLDER}{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        private_folder(&folder)?;
        // From here the folder goes with it, a write that fails too.
        let made = Self {
            path: folder.join(name),
            folder,
        };
        write(&made.path)?;
        Ok(made)
    }

    /// The text of the file at `path`, as a file of text's extension, for
    /// where the system does not know by the file's own name that it holds
    /// text; none of what is no text in UTF-8, as [`is_text`] tells, of an
    /// empty file, of one past [`MOST_TEXT`], and of what cannot be read.
    /// Nobody writes to the copy, which is no place to edit.
    pub fn of_text(path: &Path) -> Option<Self> {
        // A pipe or a device would wait, or never end.
        if !fs::metadata(path).ok()?.is_file() {
            return None;
        }
        let mut text = Vec::new();
        let most = u64::try_from(MOST_TEXT).unwrap_or(u64::MAX);
        let mut file = File::open(path).ok()?.take(most.saturating_add(1));
        // A video or an archive tells at its start that it is no text.
        file.by_ref().take(START).read_to_end(&mut text).ok()?;
        if text.contains(&0) {
            return None;
        }
        file.read_to_end(&mut text).ok()?;
        if text.len() > MOST_TEXT || !is_text(&text) {
            return None;
        }
        Self::new(&text_name(path.file_name()?), |copy| {
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            read_only(&mut options);
            options.open(copy)?.write_all(&text)
        })
        .ok()
    }

    /// Where the file is, until this goes.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for PreviewFile {
    fn drop(&mut self) {
        // A folder that stays, as where the disk fails, is one that the
        // system empties of itself.
        let _ = fs::remove_file(&self.path);
        let _ = fs::remove_dir(&self.folder);
    }
}

/// The bytes at a file's start that are looked at before the rest is read.
const START: u64 = 8 * 1024;

/// Whether `bytes`, a whole file, are text: some, in UTF-8, without the
/// null byte that a program's files have and a text has not.
fn is_text(bytes: &[u8]) -> bool {
    !bytes.is_empty() && !bytes.contains(&0) && str::from_utf8(bytes).is_ok()
}

/// The name of the copy of the text of a file of `name`: its own, and
/// text's extension; without its own where both are too long for a name.
fn text_name(name: &OsStr) -> OsString {
    const TEXT: &str = ".txt";
    let mut whole = name.to_owned();
    whole.push(TEXT);
    if whole.len() > LONGEST_NAME {
        "text.txt".into()
    } else {
        whole
    }
}

/// Makes `folder`, which the user alone reads.
#[cfg(unix)]
fn private_folder(folder: &Path) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;

    fs::DirBuilder::new().mode(0o700).create(folder)
}

/// Makes `folder`, in the user's own temporary folder.
#[cfg(not(unix))]
fn private_folder(folder: &Path) -> io::Result<()> {
    fs::create_dir(folder)
}

/// Has the file that `options` make be one that its owner alone reads, and
/// nobody writes.
#[cfg(unix)]
fn read_only(options: &mut OpenOptions) {
    use std::os::unix::fs::OpenOptionsExt;

    options.mode(0o400);
}

#[cfg(not(unix))]
fn read_only(_: &mut OpenOptions) {}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file of `name` and `bytes`, in a folder of its own.
    fn file(name: &str, bytes: &[u8]) -> PreviewFile {
        PreviewFile::new(OsStr::new(name), |path| fs::write(path, bytes)).unwrap()
    }

    #[test]
    fn a_text_s_copy_is_named_as_text_and_goes_with_it() {
        let source = file("main.rs", "// così\nfn main() {}\n".as_bytes());
        let copy = PreviewFile::of_text(source.path()).unwrap();
        assert_eq!(copy.path().file_name().unwrap(), "main.rs.txt");
        assert_eq!(
            fs::read_to_string(copy.path()).unwrap(),
            "// così\nfn main() {}\n"
        );
        assert_ne!(copy.folder, source.folder);
        let (path, folder) = (copy.path().to_owned(), copy.folder.clone());
        drop(copy);
        assert!(!path.exists() && !folder.exists());
        assert!(source.path().exists());
    }

    #[cfg(unix)]
    #[test]
    fn the_user_alone_reads_a_copy_and_nobody_writes_it() {
        use std::os::unix::fs::PermissionsExt;

        let source = file("Dockerfile", b"FROM scratch\n");
        let copy = PreviewFile::of_text(source.path()).unwrap();
        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&copy.folder), 0o700);
        assert_eq!(mode(copy.path()), 0o400);
    }

    #[test]
    fn what_is_no_text_has_no_copy() {
        for (name, bytes) in [
            ("empty", &b""[..]),
            ("a program", b"\x7fELF\0\0"),
            ("another encoding", b"perch\xe9\n"),
            (
                "cut within a character",
                "così".as_bytes().split_last().unwrap().1,
            ),
        ] {
            let source = file(name, bytes);
            assert!(PreviewFile::of_text(source.path()).is_none(), "{name}");
        }
        assert!(PreviewFile::of_text(Path::new("/nowhere/at/all")).is_none());
        assert!(PreviewFile::of_text(&std::env::temp_dir()).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn a_device_that_never_ends_has_no_copy() {
        assert!(PreviewFile::of_text(Path::new("/dev/zero")).is_none());
    }

    #[test]
    fn a_text_past_the_most_has_no_copy() {
        let source = file("most.out", &vec![b'a'; MOST_TEXT]);
        let copy = PreviewFile::of_text(source.path()).unwrap();
        assert_eq!(
            fs::metadata(copy.path()).unwrap().len(),
            u64::try_from(MOST_TEXT).unwrap()
        );
        let source = file("more.out", &vec![b'a'; MOST_TEXT + 1]);
        assert!(PreviewFile::of_text(source.path()).is_none());
    }

    #[test]
    fn a_name_too_long_for_text_s_extension_gives_way() {
        for (long, kept) in [(251, true), (252, false), (255, false)] {
            let name = "n".repeat(long);
            let source = file(&name, b"text");
            let copy = PreviewFile::of_text(source.path()).unwrap();
            let expected = if kept {
                format!("{name}.txt")
            } else {
                "text.txt".to_owned()
            };
            assert_eq!(copy.path().file_name().unwrap(), expected.as_str());
        }
    }

    #[test]
    fn what_a_process_that_ended_left_goes_and_the_others_stay() {
        // The folder's own, of this process's name, is swept by no other
        // test's sweep.
        let inside = file("inside", b"");
        let place = inside.folder.join("swept");
        fs::create_dir(&place).unwrap();
        let names = [
            ("lokyr-quick-look-41-7", false),
            ("lokyr-quick-look-42-7", true),
            // None of the files' own.
            ("lokyr-quick-look-41-7-x", true),
            ("lokyr-quick-look--7", true),
            ("lokyr-quick-look-99999999999-1", true),
            ("lokyr-quick-look-text-41", true),
            ("another-41-7", true),
        ];
        for (name, _) in names {
            fs::create_dir(place.join(name)).unwrap();
            fs::write(place.join(name).join("a.rs.txt"), "text").unwrap();
        }
        fs::write(place.join("lokyr-quick-look-41-8"), "a file").unwrap();
        sweep(&place, |process| process == 42);
        for (name, stays) in names {
            assert_eq!(place.join(name).join("a.rs.txt").exists(), stays, "{name}");
        }
        assert!(place.join("lokyr-quick-look-41-8").exists());
        fs::remove_dir_all(place).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_sweep_follows_no_link() {
        let inside = file("inside", b"");
        let (place, kept) = (inside.folder.join("swept"), inside.folder.join("kept"));
        for folder in [&place, &kept] {
            fs::create_dir(folder).unwrap();
        }
        fs::write(kept.join("a"), "text").unwrap();
        std::os::unix::fs::symlink(&kept, place.join("lokyr-quick-look-41-7")).unwrap();
        sweep(&place, |_| false);
        assert!(kept.join("a").exists() && place.join("lokyr-quick-look-41-7").exists());
        for folder in [place, kept] {
            fs::remove_dir_all(folder).unwrap();
        }
    }

    #[test]
    fn a_write_that_fails_leaves_no_folder() {
        let mut folder = PathBuf::new();
        let failed = PreviewFile::new(OsStr::new("x"), |path| {
            folder = path.parent().unwrap().to_owned();
            assert!(folder.is_dir());
            fs::write(path, b"half")?;
            Err(io::Error::other("the disk is full"))
        });
        assert!(failed.is_err() && !folder.exists());
    }
}
