//! A file read, then removed, from the folder that it was found in.

use std::ffi::{CStr, CString};
use std::fs::File;
use std::io::{Error, ErrorKind, Result};
use std::mem::MaybeUninit;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path};

/// How a folder is opened to find what is in it, no more.
#[cfg(target_vendor = "apple")]
const FIND: libc::c_int = libc::O_SEARCH;
#[cfg(not(target_vendor = "apple"))]
const FIND: libc::c_int = libc::O_PATH | libc::O_DIRECTORY;

/// A regular file opened by its real path, with the folder that holds it,
/// so that what is removed after a read is the file that was read: its path
/// alone may lead elsewhere by then, where a folder on it was replaced by a
/// link.
#[derive(Debug)]
pub struct HeldFile {
    file: File,
    folder: OwnedFd,
    name: CString,
}

impl HeldFile {
    /// Opens the regular file at `path`, a real one: from the root, each
    /// folder in the one before it, following no link. None of anything
    /// else, which is not opened, as [`open_regular`](super::open_regular)
    /// opens none.
    pub fn open(path: &Path) -> Option<Self> {
        Self::opened(path).ok()
    }

    fn opened(path: &Path) -> Result<Self> {
        let refused = || Error::from(ErrorKind::InvalidInput);
        let mut names = Vec::new();
        for component in path.components() {
            match component {
                Component::RootDir if names.is_empty() => {}
                Component::Normal(name) => names.push(CString::new(name.as_bytes())?),
                _ => return Err(refused()),
            }
        }
        let name = names.pop().filter(|_| path.is_absolute());
        let name = name.ok_or_else(refused)?;
        let mut folder = open_in(libc::AT_FDCWD, c"/", FIND)?;
        for within in &names {
            folder = open_in(folder.as_raw_fd(), within, FIND)?;
        }
        let found = found_in(&folder, &name)?;
        if found.st_mode & libc::S_IFMT != libc::S_IFREG {
            return Err(refused());
        }
        let flags = libc::O_RDONLY | libc::O_NONBLOCK | libc::O_NOCTTY;
        let file = File::from(open_in(folder.as_raw_fd(), &name, flags)?);
        if !file.metadata()?.is_file() {
            return Err(refused());
        }
        Ok(Self { file, folder, name })
    }

    /// The file, to read it.
    pub fn file(&self) -> &File {
        &self.file
    }

    /// Removes the file from its folder, where its name is still this
    /// file's: whether it was.
    pub fn remove(self) -> bool {
        let (Ok(read), Ok(found)) = (self.file.metadata(), found_in(&self.folder, &self.name))
        else {
            return false;
        };
        #[allow(
            clippy::unnecessary_cast,
            reason = "a device's number is of another type on each system"
        )]
        let same = (read.dev(), read.ino()) == (found.st_dev as u64, found.st_ino as u64);
        // SAFETY: the folder is open, and the name ends with a nul.
        same && unsafe { libc::unlinkat(self.folder.as_raw_fd(), self.name.as_ptr(), 0) } == 0
    }
}

/// Opens `name` in `folder`, a link not followed, closed on exec.
fn open_in(folder: libc::c_int, name: &CStr, flags: libc::c_int) -> Result<OwnedFd> {
    let flags = flags | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    // SAFETY: the name ends with a nul, and nothing is made, as the flags
    // ask for no mode.
    let descriptor = unsafe { libc::openat(folder, name.as_ptr(), flags) };
    if descriptor < 0 {
        return Err(Error::last_os_error());
    }
    // SAFETY: `openat` just gave the descriptor, which nothing else owns.
    Ok(unsafe { OwnedFd::from_raw_fd(descriptor) })
}

/// What `name` is in `folder`, a link as one.
fn found_in(folder: &OwnedFd, name: &CStr) -> Result<libc::stat> {
    let mut found = MaybeUninit::<libc::stat>::uninit();
    // SAFETY: the name ends with a nul, and the call writes the whole
    // structure where it succeeds.
    let status = unsafe {
        libc::fstatat(
            folder.as_raw_fd(),
            name.as_ptr(),
            found.as_mut_ptr(),
            libc::AT_SYMLINK_NOFOLLOW,
        )
    };
    if status != 0 {
        return Err(Error::last_os_error());
    }
    // SAFETY: as above, the call succeeded.
    Ok(unsafe { found.assume_init() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Read;
    use std::os::unix::fs::symlink;
    use std::path::PathBuf;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("lokyr-held-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("within")).unwrap();
        fs::canonicalize(folder).unwrap()
    }

    #[test]
    fn a_regular_file_alone_opens_by_its_real_path() {
        let folder = folder("opens");
        let path = folder.join("within/file");
        fs::write(&path, b"held").unwrap();
        symlink(&path, folder.join("link")).unwrap();
        symlink(folder.join("within"), folder.join("through")).unwrap();
        let made = std::process::Command::new("mkfifo")
            .arg(folder.join("pipe"))
            .status();
        assert!(made.unwrap().success());
        let held = HeldFile::open(&path).unwrap();
        let mut read = String::new();
        held.file().read_to_string(&mut read).unwrap();
        assert_eq!(read, "held");
        for other in [
            "link",
            "through/file",
            "pipe",
            "within",
            "none",
            "within/..",
        ] {
            assert!(HeldFile::open(&folder.join(other)).is_none(), "{other}");
        }
        for other in ["/", "", "/dev/null"] {
            assert!(HeldFile::open(Path::new(other)).is_none(), "{other}");
        }
        // Of no root, though it names the file from there.
        assert!(HeldFile::open(path.strip_prefix("/").unwrap()).is_none());
        assert!(held.remove());
        assert!(!path.exists());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn what_took_a_file_s_place_or_its_folder_s_is_not_removed() {
        let folder = folder("place");
        let (within, elsewhere) = (folder.join("within"), folder.join("elsewhere"));
        let path = within.join("file");
        fs::create_dir(&elsewhere).unwrap();
        fs::write(&path, b"held").unwrap();
        fs::write(elsewhere.join("file"), b"another").unwrap();
        // A link to another folder, in its folder's place: the file goes
        // from where it was found.
        let held = HeldFile::open(&path).unwrap();
        fs::rename(&within, folder.join("moved")).unwrap();
        symlink(&elsewhere, &within).unwrap();
        assert!(held.remove());
        assert!(!folder.join("moved/file").exists());
        assert!(path.exists() && elsewhere.join("file").exists());
        // Another file of its name, which stays.
        let path = elsewhere.join("file");
        let held = HeldFile::open(&path).unwrap();
        fs::write(folder.join("new"), b"new").unwrap();
        fs::rename(folder.join("new"), &path).unwrap();
        assert!(!held.remove());
        assert_eq!(fs::read(&path).unwrap(), b"new");
        fs::remove_dir_all(folder).unwrap();
    }
}
