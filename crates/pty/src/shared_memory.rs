//! POSIX shared memory of another program's, read once: a program that
//! leaves a picture there for its terminal, rather than write it.

use std::ffi::CString;
use std::fs::File;
use std::os::fd::FromRawFd;

/// What a read of shared memory gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedBytes {
    /// The bytes read.
    pub bytes: Vec<u8>,
    /// Whether they are the object's last, but for the rest of the page
    /// that the system gives it, rather than a part of a larger one.
    pub to_end: bool,
}

/// The bytes of the shared memory object `name`, of this process's user,
/// from `offset`: `size` of them, or those to its end, `most` at most. None
/// of a name that is not one, of an object that is not there, of another
/// user's, or that ends before them.
pub fn read_shared_memory(
    name: &[u8],
    offset: u64,
    size: Option<u64>,
    most: usize,
) -> Option<SharedBytes> {
    let name = CString::new(name).ok()?;
    // SAFETY: a name that ends with a nul; the object is opened to be read
    // alone, and never made. The third argument is unused then.
    let descriptor = unsafe { libc::shm_open(name.as_ptr(), libc::O_RDONLY, 0) };
    if descriptor < 0 {
        return None;
    }
    // SAFETY: `shm_open` just gave the descriptor, closed on exec, which
    // nothing else owns.
    let object = unsafe { File::from_raw_fd(descriptor) };
    let metadata = object.metadata().ok()?;
    // SAFETY: `geteuid` reads the process's own user, and cannot fail.
    if std::os::unix::fs::MetadataExt::uid(&metadata) != unsafe { libc::geteuid() } {
        return None;
    }
    let length = metadata.len();
    let there = length.checked_sub(offset)?;
    let count = size.unwrap_or(there).min(most as u64);
    if count == 0 || count > there {
        return None;
    }
    let bytes = copied(&object, offset, usize::try_from(count).ok()?)?;
    let to_end = (offset + count).next_multiple_of(granule()) >= length;
    Some(SharedBytes { bytes, to_end })
}

/// Unlinks the shared memory object `name`, whose memory goes with the last
/// program that holds it: whether it was there, and this user's to unlink.
pub fn unlink_shared_memory(name: &[u8]) -> bool {
    // SAFETY: a name that ends with a nul.
    CString::new(name).is_ok_and(|name| unsafe { libc::shm_unlink(name.as_ptr()) } == 0)
}

/// What the length of an object is a multiple of: macOS tells it in whole
/// pages, whatever its program asked for.
#[cfg(target_os = "macos")]
fn granule() -> u64 {
    // SAFETY: `sysconf` only reads the system's configuration.
    let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    u64::try_from(page).unwrap_or(1).max(1)
}

/// What the length of an object is a multiple of: a byte, as a file's.
#[cfg(not(target_os = "macos"))]
fn granule() -> u64 {
    1
}

/// The `count` bytes of `object` from `offset`, which it holds, through a
/// mapping, as macOS reads shared memory of no other: an object there keeps
/// the length that it was first given, so that no program cuts it under the
/// mapping.
#[cfg(target_os = "macos")]
fn copied(object: &File, offset: u64, count: usize) -> Option<Vec<u8>> {
    use std::os::fd::AsRawFd;

    let start = usize::try_from(offset).ok()?;
    let length = start.checked_add(count)?;
    // SAFETY: a new mapping, to be read alone, of a descriptor that
    // `object` holds open.
    let mapped = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            length,
            libc::PROT_READ,
            libc::MAP_SHARED,
            object.as_raw_fd(),
            0,
        )
    };
    if mapped == libc::MAP_FAILED {
        return None;
    }
    let mut bytes = Vec::with_capacity(count);
    // SAFETY: the mapping holds `length` bytes, `count` of them from
    // `start`, all within the object, whose length the caller read and no
    // program changes; the vector has room for them, and lies elsewhere.
    // The other program may write them meanwhile: they are copied as bytes,
    // through no reference to them.
    unsafe {
        std::ptr::copy_nonoverlapping(mapped.cast::<u8>().add(start), bytes.as_mut_ptr(), count);
        bytes.set_len(count);
        libc::munmap(mapped, length);
    }
    Some(bytes)
}

/// The `count` bytes of `object` from `offset`, as a file's, which another
/// program may cut meanwhile: none of one that ends before them.
#[cfg(not(target_os = "macos"))]
fn copied(object: &File, offset: u64, count: usize) -> Option<Vec<u8>> {
    let mut bytes = vec![0; count];
    std::os::unix::fs::FileExt::read_exact_at(object, &mut bytes, offset).ok()?;
    Some(bytes)
}

/// Makes shared memory of `bytes`, as a program does for its terminal, in
/// place of any of its name, which `name` and this process's id make: its
/// name, for a test to read and to unlink.
///
/// # Panics
///
/// Where the system makes none.
#[cfg(any(test, feature = "testing"))]
pub fn make_shared_memory(name: &str, bytes: &[u8]) -> Vec<u8> {
    use std::os::fd::AsRawFd;

    let name = format!("/lokyr-{name}-{}", std::process::id());
    unlink_shared_memory(name.as_bytes());
    let text = CString::new(name.clone()).expect("a name of no nul");
    let mode: libc::c_uint = 0o600;
    // SAFETY: a new object of a name that ends with a nul, whose descriptor
    // the file owns; a mapping of the length that it was given, written
    // within it and let go.
    unsafe {
        let descriptor = libc::shm_open(text.as_ptr(), libc::O_CREAT | libc::O_RDWR, mode);
        assert!(descriptor >= 0, "{}", std::io::Error::last_os_error());
        let object = File::from_raw_fd(descriptor);
        let length = bytes.len() as libc::off_t;
        assert_eq!(libc::ftruncate(object.as_raw_fd(), length), 0);
        let mapped = libc::mmap(
            std::ptr::null_mut(),
            bytes.len(),
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_SHARED,
            object.as_raw_fd(),
            0,
        );
        assert!(mapped != libc::MAP_FAILED);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), mapped.cast(), bytes.len());
        libc::munmap(mapped, bytes.len());
    }
    name.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_s_shared_memory_is_read_within_its_bounds() {
        let bytes: Vec<u8> = (0..70_000).map(|at| (at % 251) as u8).collect();
        let name = make_shared_memory("read", &bytes);
        let whole = read_shared_memory(&name, 0, Some(70_000), usize::MAX).unwrap();
        assert!(whole.bytes == bytes && whole.to_end);
        // A part of it, and the most that the reader takes.
        let part = read_shared_memory(&name, 300, Some(10), usize::MAX).unwrap();
        assert_eq!(part.bytes, bytes[300..310]);
        assert!(!part.to_end);
        let most = read_shared_memory(&name, 0, None, 16).unwrap();
        assert_eq!((most.bytes, most.to_end), (bytes[..16].to_vec(), false));
        // To its end, of whole pages on macOS.
        let rest = read_shared_memory(&name, 69_990, None, usize::MAX).unwrap();
        assert!(rest.to_end && rest.bytes.starts_with(&bytes[69_990..]));
        assert!(rest.bytes[10..].iter().all(|&byte| byte == 0));
        // Past its end, and of no byte.
        for (offset, size) in [(0, Some(1 << 30)), (1 << 30, None), (0, Some(0))] {
            assert_eq!(read_shared_memory(&name, offset, size, usize::MAX), None);
        }
        // Unlinked, it is there no more.
        assert!(unlink_shared_memory(&name));
        assert!(!unlink_shared_memory(&name));
        assert_eq!(read_shared_memory(&name, 0, None, usize::MAX), None);
        assert_eq!(read_shared_memory(b"/a\0b", 0, None, usize::MAX), None);
    }
}
