//! Watching the config file: its directory rather than the file, as editors
//! save by writing another file and renaming it over the config; the file
//! that a symbolic link of it points to, as dotfiles managers make, while it
//! exists and after it goes, as a checkout of the dotfiles removes it and
//! writes it again; and the directory's parent, which tells when the
//! directory goes, and, while it does not exist, when it comes. FSEvents
//! watches a directory with all that it holds, so that the home directory,
//! whose `Library` never rests, is never watched on macOS but while a file
//! that a link points to there is not there: that file alone is, by its
//! path; nor are the disk's root, the folder of the home directories and a
//! volume's.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};

use lokyr_kernel::config::Error;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher as _};

/// A watch of the config file, which calls back, from a thread of its own,
/// when the file may have changed.
pub struct Watcher {
    _watcher: RecommendedWatcher,
    /// What the watch looks at.
    targets: Targets,
    /// The home folder that it never takes whole.
    home: Option<PathBuf>,
}

impl std::fmt::Debug for Watcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Watcher")
            .field("targets", &self.targets)
            .finish_non_exhaustive()
    }
}

/// The directories that a watch of the config looks at, and the entries in
/// them that count, each by its directory's path and its name: the path as
/// watched, which inotify tells, and, where a link stands for it, its real
/// one, which FSEvents tells.
#[derive(Debug, PartialEq, Eq)]
struct Targets {
    watched: Vec<PathBuf>,
    entries: Vec<(PathBuf, OsString)>,
}

impl Watcher {
    /// Watches the config file at `path`, and calls `changed`, from the
    /// watch's thread, when the file, its link's target or its directory
    /// changes: an entry of a watched directory, by its directory and its
    /// name, as watched or by its real path, or a watched directory that
    /// goes; the changes deeper in the directories that it watches count
    /// for nothing.
    pub fn new(path: &Path, changed: impl Fn() + Send + 'static) -> Result<Self, Error> {
        Self::of_home(path, std::env::home_dir(), move |_| changed())
    }

    /// Watches the config file at `path`, as [`Watcher::new`] does, of the
    /// home folder `home`, and calls `changed` with the paths that each
    /// change names.
    fn of_home(
        path: &Path,
        home: Option<PathBuf>,
        changed: impl Fn(&[PathBuf]) + Send + 'static,
    ) -> Result<Self, Error> {
        let targets = targets(path, home.as_deref());
        Self::of_targets(path, home, targets, changed)
    }

    /// Watches the config file at `path` of `targets`, which a look at the
    /// files found, of the home folder `home`: a file watched by its path
    /// that went since, as a checkout of the dotfiles removes it and
    /// writes it again, by its directory, as while the file is not there,
    /// whose entry tells it come back.
    fn of_targets(
        path: &Path,
        home: Option<PathBuf>,
        mut targets: Targets,
        changed: impl Fn(&[PathBuf]) + Send + 'static,
    ) -> Result<Self, Error> {
        let error = |message: String| Error {
            path: path.to_owned(),
            position: None,
            message,
        };
        let entries = targets.entries.clone();
        if targets.watched.is_empty() {
            return Err(error(
                "it cannot be watched, as nothing of it, its directory and that one's parent is \
                 there to watch"
                    .to_owned(),
            ));
        }
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                let Ok(event) = event else {
                    return;
                };
                let removed = matches!(event.kind, EventKind::Remove(_));
                let named = event.paths.iter().any(|path| {
                    entries.iter().any(|(directory, name)| {
                        (path.parent() == Some(directory.as_path())
                            && path.file_name() == Some(name.as_os_str()))
                            || (removed && path == directory)
                    })
                });
                if named && !matches!(event.kind, EventKind::Access(_)) {
                    changed(&event.paths);
                }
            })
            .map_err(|e| error(format!("it cannot be watched: {e}")))?;
        for watched in &mut targets.watched {
            let Err(failed) = watcher.watch(watched, RecursiveMode::NonRecursive) else {
                continue;
            };
            // A file, as no entry is of its directory, that is not there.
            let file = !targets
                .entries
                .iter()
                .any(|(directory, _)| directory == watched);
            let directory = watched
                .parent()
                .filter(|directory| file && !watched.exists() && directory.is_dir())
                .map(Path::to_owned);
            match directory {
                Some(directory)
                    if watcher
                        .watch(&directory, RecursiveMode::NonRecursive)
                        .is_ok() =>
                {
                    *watched = directory;
                }
                _ => return Err(error(format!("it cannot be watched: {failed}"))),
            }
        }
        Ok(Self {
            _watcher: watcher,
            targets,
            home,
        })
    }

    /// Whether the config at `path` needs another watch than this one: its
    /// directory came into being or went, or its link, or a link of its
    /// directory, points elsewhere, even to another file of the same
    /// directory. One of the file's own path alone tells it come back too,
    /// as nothing else would.
    pub fn is_stale(&self, path: &Path) -> bool {
        let now = targets(path, self.home.as_deref());
        let gone = now.watched.is_empty() && self.targets.watched == [path];
        now != self.targets && !gone
    }
}

/// A watch of a folder and of all that it holds, as the store of the
/// installed plugins or a plugin's folder that `sleip dev` links, which
/// calls back, from a thread of its own, at each change in it.
pub struct FolderWatch {
    _watcher: RecommendedWatcher,
}

impl std::fmt::Debug for FolderWatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FolderWatch").finish_non_exhaustive()
    }
}

impl FolderWatch {
    /// Watches `folder`, and calls `changed`, from the watch's thread, as a
    /// file or a folder in it changes, comes or goes, its reads aside; the
    /// error of a folder that cannot be watched, as one that is not there.
    pub fn new(folder: &Path, changed: impl Fn() + Send + 'static) -> Result<Self, String> {
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                if event.is_ok_and(|event| !matches!(event.kind, EventKind::Access(_))) {
                    changed();
                }
            })
            .map_err(|error| format!("{} cannot be watched: {error}", folder.display()))?;
        watcher
            .watch(folder, RecursiveMode::Recursive)
            .map_err(|error| format!("{} cannot be watched: {error}", folder.display()))?;
        Ok(Self { _watcher: watcher })
    }
}

/// Makes the directory of the config at `path`, empty, when it does not
/// exist, so that a config written there later applies at once, as its
/// directory's watch tells it.
pub(crate) fn make_directory(path: &Path) -> std::io::Result<()> {
    match path.parent() {
        Some(directory) if !directory.exists() => fs::create_dir_all(directory),
        _ => Ok(()),
    }
}

/// The paths to watch for the config at `path`, and the entries of the
/// directories that count: the file's directory and its name, with its
/// link's target's, or the parent of the target's directory and its name
/// while that does not exist; and the directory's parent and its name; or,
/// while that directory does not exist, its parent alone. The home folder
/// `home` is never one of them on macOS while the file that a link points
/// to there is there: that file alone is, as an FSEvents stream of a file's
/// path tells that file's changes alone; the home folder is while that file
/// is not there, to see it come, as nothing else of the home folder would.
/// Elsewhere, the home folder is, as inotify watches a directory's own
/// entries alone and a file by its inode, which a save by renaming
/// replaces. A file right in the home folder, or in another that
/// [`is_wide`], is watched as such a link's target is, but where it is not
/// there, which nothing then tells come.
fn targets(path: &Path, home: Option<&Path>) -> Targets {
    let (Some(directory), Some(name)) = (path.parent(), path.file_name()) else {
        return Targets {
            watched: Vec::new(),
            entries: Vec::new(),
        };
    };
    let home = home.map(|home| fs::canonicalize(home).unwrap_or_else(|_| home.to_owned()));
    let wide = |directory: &Path| {
        let real = fs::canonicalize(directory).unwrap_or_else(|_| directory.to_owned());
        let homes = home.as_deref().is_some_and(|home| {
            home == real || (cfg!(target_os = "macos") && home.starts_with(&real))
        });
        homes || is_wide(&real)
    };
    let watchable = |directory: &Path| directory.is_dir() && !wide(directory);
    let is_file = |path: &Path| fs::symlink_metadata(path).is_ok_and(|found| found.is_file());
    let parent = match (directory.parent(), directory.file_name()) {
        (Some(parent), Some(name)) if watchable(parent) => Some((parent, name)),
        _ => None,
    };
    // Each path watched, with the directory and the name of the entry that
    // counts in it.
    let mut watched: Vec<(PathBuf, PathBuf, OsString)> = Vec::new();
    let mut watch = |path: &Path, directory: &Path, name: &OsStr| {
        watched.push((path.to_owned(), directory.to_owned(), name.to_owned()));
    };
    if directory.is_dir() {
        if !cfg!(target_os = "macos") || !wide(directory) {
            watch(directory, directory, name);
        } else if is_file(path) {
            watch(path, directory, name);
        }
        if let Some(target) = link_target(path)
            && let (Some(directory), Some(name)) = (target.parent(), target.file_name())
        {
            if watchable(directory) {
                watch(directory, directory, name);
            } else if directory.is_dir() {
                let there = cfg!(target_os = "macos") && is_file(&target);
                watch(if there { &target } else { directory }, directory, name);
            } else if let (Some(parent), Some(name)) = (directory.parent(), directory.file_name())
                && watchable(parent)
            {
                watch(parent, parent, name);
            }
        }
    }
    if let Some((parent, name)) = parent {
        watch(parent, parent, name);
    }
    // A directory that a link stands for, as GNU Stow folds one, by its
    // target too.
    let mut entries = Vec::new();
    for (_, directory, name) in &watched {
        let real = fs::canonicalize(directory).unwrap_or_else(|_| directory.clone());
        if real != *directory {
            entries.push((directory.clone(), name.clone()));
        }
        entries.push((real, name.clone()));
    }
    Targets {
        watched: watched.into_iter().map(|(path, ..)| path).collect(),
        entries,
    }
}

/// Whether `directory`, a real path, holds so much that a stream of
/// FSEvents over it never rests, as one that holds the home folder does:
/// the disk, the home folders, or a volume.
fn is_wide(directory: &Path) -> bool {
    let volumes = Path::new("/Volumes");
    let wide = ["/", "/Users", "/Volumes"].map(Path::new);
    cfg!(target_os = "macos") && (wide.contains(&directory) || directory.parent() == Some(volumes))
}

/// The file that the link at `path` points to, if `path` is a link, whether
/// the file exists or not: by its real path, or by its directory's and its
/// name when it went.
fn link_target(path: &Path) -> Option<PathBuf> {
    if !fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_symlink()) {
        return None;
    }
    if let Ok(target) = fs::canonicalize(path) {
        return Some(target);
    }
    // Where the link points, from its own directory.
    let target = path.parent()?.join(fs::read_link(path).ok()?);
    let (directory, name) = (target.parent()?, target.file_name()?);
    Some(fs::canonicalize(directory).map_or_else(|_| target.clone(), |real| real.join(name)))
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{self, Receiver};
    use std::time::Duration;

    use super::*;

    /// How long a change may take to come, on a busy machine.
    const COMES: Duration = Duration::from_secs(5);

    /// A directory of its own for `test`, empty.
    fn scratch(test: &str) -> PathBuf {
        let directory =
            std::env::temp_dir().join(format!("lokyr-watch-{test}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        // FSEvents tells the real paths, without the links of `/var`.
        fs::canonicalize(directory).unwrap()
    }

    /// The changes that a watch tells, of the paths that each one names.
    type Told = Receiver<Vec<PathBuf>>;

    /// A watch of `path`, and the changes that it tells.
    fn watch(path: &Path) -> (Watcher, Told) {
        watch_of(path, std::env::home_dir())
    }

    /// A watch of `path`, as [`watch`]'s, of the home folder `home`.
    fn watch_of_home(path: &Path, home: &Path) -> (Watcher, Told) {
        watch_of(path, Some(home.to_owned()))
    }

    fn watch_of(path: &Path, home: Option<PathBuf>) -> (Watcher, Told) {
        let (sender, receiver) = mpsc::channel();
        let watcher = Watcher::of_home(path, home, move |paths| {
            let _ = sender.send(paths.to_vec());
        })
        .unwrap();
        (watcher, receiver)
    }

    /// Checks that no change told names one of `others`, until none comes
    /// for a while. One that names the watched file may still come of a
    /// write made before, even before the watch started, as FSEvents tells
    /// them late on a busy machine.
    #[track_caller]
    fn tells_none_of(receiver: &Told, others: &[&Path]) {
        while let Ok(paths) = receiver.recv_timeout(Duration::from_millis(500)) {
            let named = paths.iter().any(|path| others.contains(&path.as_path()));
            assert!(!named, "{paths:?}");
        }
    }

    /// Waits for a change, then for those that come with it.
    fn changed(receiver: &Told) -> bool {
        let came = receiver.recv_timeout(COMES).is_ok();
        while receiver.recv_timeout(Duration::from_millis(300)).is_ok() {}
        came
    }

    #[test]
    fn a_save_by_renaming_and_a_write_call_back() {
        let directory = scratch("save");
        let path = directory.join("config.toml");
        fs::write(&path, "[font]\n").unwrap();
        let (watcher, receiver) = watch(&path);
        assert!(!watcher.is_stale(&path));
        // As vim saves: another file, renamed over the config.
        let swap = directory.join(".config.toml.swp");
        fs::write(&swap, "[font]\nsize = 15\n").unwrap();
        fs::rename(&swap, &path).unwrap();
        assert!(changed(&receiver));
        fs::write(&path, "[font]\nsize = 16\n").unwrap();
        assert!(changed(&receiver));
        // Another file of the directory does not count.
        let other = directory.join("other.toml");
        fs::write(&other, "").unwrap();
        tells_none_of(&receiver, &[&other]);
        drop(watcher);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn a_directory_that_comes_into_being_calls_back() {
        let parent = scratch("directory");
        let path = parent.join("lokyr").join("config.toml");
        let (watcher, receiver) = watch(&path);
        fs::create_dir(parent.join("lokyr")).unwrap();
        assert!(changed(&receiver));
        // The new watch is the directory's.
        assert!(watcher.is_stale(&path));
        let (watcher, receiver) = watch(&path);
        assert!(!watcher.is_stale(&path));
        fs::write(&path, "").unwrap();
        assert!(changed(&receiver));
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn a_link_s_target_is_watched_too() {
        let home = scratch("link");
        let dotfiles = home.join("dotfiles");
        let config = home.join("config");
        fs::create_dir_all(&dotfiles).unwrap();
        fs::create_dir_all(&config).unwrap();
        let target = dotfiles.join("lokyr.toml");
        fs::write(&target, "").unwrap();
        let path = config.join("config.toml");
        std::os::unix::fs::symlink(&target, &path).unwrap();
        let (_watcher, receiver) = watch(&path);
        fs::write(&target, "[cursor]\nshape = \"bar\"\n").unwrap();
        assert!(changed(&receiver));
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_link_to_a_file_of_the_home_folder_is_watched_of_that_file_alone() {
        // On macOS, FSEvents would tell every change of what a watched
        // folder holds: the file alone while it is there.
        const FSEVENTS: bool = cfg!(target_os = "macos");
        let home = scratch("home");
        let config = home.join(".config").join("lokyr");
        fs::create_dir_all(&config).unwrap();
        fs::create_dir_all(home.join("Library").join("Caches")).unwrap();
        let target = home.join("lokyr.toml");
        fs::write(&target, "").unwrap();
        let path = config.join("config.toml");
        std::os::unix::fs::symlink(&target, &path).unwrap();
        let holds_home = |watcher: &Watcher| {
            watcher
                .targets
                .watched
                .iter()
                .any(|watched| home.starts_with(watched))
        };
        let (watcher, receiver) = watch_of_home(&path, &home);
        assert_eq!(holds_home(&watcher), !FSEVENTS, "{watcher:?}");
        // The home folder's other entries, and what they hold, count for
        // nothing.
        let others = [".zsh_history", "lokyr.toml.bak", "Library/Caches/x"];
        let others = others.map(|name| home.join(name));
        for other in &others {
            fs::write(other, "ls\n").unwrap();
        }
        tells_none_of(&receiver, &others.each_ref().map(PathBuf::as_path));
        // A save in place, and one by renaming, as editors save.
        fs::write(&target, "[cursor]\nshape = \"bar\"\n").unwrap();
        assert!(changed(&receiver));
        let swap = home.join(".lokyr.toml.swp");
        fs::write(&swap, "[cursor]\nshape = \"block\"\n").unwrap();
        fs::rename(&swap, &target).unwrap();
        assert!(changed(&receiver));
        assert!(!watcher.is_stale(&path));
        // As a checkout removes the file and writes it again: on macOS, the
        // home folder while it is not there, to see it come.
        fs::remove_file(&target).unwrap();
        assert!(changed(&receiver));
        assert_eq!(watcher.is_stale(&path), FSEVENTS);
        drop(watcher);
        let (watcher, receiver) = watch_of_home(&path, &home);
        assert!(holds_home(&watcher), "{watcher:?}");
        fs::write(&target, "").unwrap();
        assert!(changed(&receiver));
        assert_eq!(watcher.is_stale(&path), FSEVENTS);
        drop(watcher);
        let (watcher, receiver) = watch_of_home(&path, &home);
        assert_eq!(holds_home(&watcher), !FSEVENTS, "{watcher:?}");
        fs::write(&target, "[cursor]\nshape = \"bar\"\n").unwrap();
        assert!(changed(&receiver));
        drop(watcher);
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_file_right_in_the_home_folder_is_watched_alone_and_tells_it_come_back() {
        const FSEVENTS: bool = cfg!(target_os = "macos");
        let users = scratch("in-home");
        let home = users.join("me");
        fs::create_dir_all(home.join("Library")).unwrap();
        let path = home.join("photo.jpg");
        // Not there yet: on macOS, nothing is watched for it.
        let missing = targets(&path, Some(&home)).watched;
        assert_eq!(missing.is_empty(), FSEVENTS, "{missing:?}");
        fs::write(&path, "one").unwrap();
        let (watcher, receiver) = watch_of_home(&path, &home);
        // By its own path there, and elsewhere by its folder and that one's
        // parent, none of whose folders inotify watches.
        let expected: &[&Path] = if FSEVENTS { &[&path] } else { &[&home, &users] };
        assert_eq!(watcher.targets.watched, expected);
        let others = [home.join("Library").join("x"), users.join("photo.jpg")];
        for other in &others {
            fs::write(other, "").unwrap();
        }
        tells_none_of(&receiver, &others.each_ref().map(PathBuf::as_path));
        // Written in place, replaced, and taken away then written again.
        fs::write(&path, "two").unwrap();
        assert!(changed(&receiver));
        let new = home.join("new.jpg");
        fs::write(&new, "three").unwrap();
        fs::rename(&new, &path).unwrap();
        assert!(changed(&receiver));
        assert!(!watcher.is_stale(&path));
        fs::remove_file(&path).unwrap();
        assert!(changed(&receiver));
        assert!(!watcher.is_stale(&path));
        fs::write(&path, "four").unwrap();
        assert!(changed(&receiver));
        assert!(!watcher.is_stale(&path));
        drop(watcher);
        fs::remove_dir_all(users).unwrap();
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn no_disk_nor_volume_nor_the_home_folders_are_watched_whole() {
        let home = Path::new("/Users/me");
        let watched = |path: &str| targets(Path::new(path), Some(home)).watched;
        for (path, folder) in [
            ("/tmp/none.png", Some("/tmp")),
            ("/Users/Shared/none.png", Some("/Users/Shared")),
            ("/none.png", None),
            ("/Users/none.png", None),
            ("/Volumes/none.png", None),
        ] {
            let folder: Vec<PathBuf> = folder.into_iter().map(PathBuf::from).collect();
            assert_eq!(watched(path), folder, "{path}");
        }
        for folder in ["/", "/Users", "/Volumes", "/Volumes/Disk"] {
            assert!(is_wide(Path::new(folder)), "{folder}");
        }
        assert!(!is_wide(Path::new("/Volumes/Disk/Pictures")));
    }

    #[test]
    fn a_file_of_the_home_folder_gone_before_its_watch_is_watched_of_that_folder() {
        let home = scratch("home-gone");
        let config = home.join(".config").join("lokyr");
        fs::create_dir_all(&config).unwrap();
        let target = home.join("lokyr.toml");
        fs::write(&target, "").unwrap();
        let path = config.join("config.toml");
        std::os::unix::fs::symlink(&target, &path).unwrap();
        // The look finds the file, which a checkout removes before the
        // watch: the home folder then, as while the file is not there.
        let found = targets(&path, Some(&home));
        fs::remove_file(&target).unwrap();
        let (sender, receiver) = mpsc::channel();
        let watcher = Watcher::of_targets(&path, Some(home.clone()), found, move |paths| {
            let _ = sender.send(paths.to_vec());
        })
        .unwrap();
        assert!(watcher.targets.watched.contains(&home), "{watcher:?}");
        assert!(!watcher.is_stale(&path));
        // The removal's own changes go first.
        tells_none_of(&receiver, &[]);
        // The file written again: told, and, on macOS, watched alone anew.
        fs::write(&target, "[font]\n").unwrap();
        assert!(changed(&receiver));
        assert_eq!(watcher.is_stale(&path), cfg!(target_os = "macos"));
        drop(watcher);
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_link_s_target_that_goes_and_comes_back_is_watched_still() {
        let home = scratch("checkout");
        let dotfiles = home.join("dotfiles");
        let config = home.join("config");
        fs::create_dir_all(&dotfiles).unwrap();
        fs::create_dir_all(&config).unwrap();
        let target = dotfiles.join("lokyr.toml");
        fs::write(&target, "").unwrap();
        let path = config.join("config.toml");
        // A link relative to its directory, as GNU Stow makes them.
        std::os::unix::fs::symlink("../dotfiles/lokyr.toml", &path).unwrap();
        let (watcher, receiver) = watch(&path);
        // As a checkout removes the file and writes it again.
        fs::remove_file(&target).unwrap();
        assert!(changed(&receiver));
        assert!(
            !watcher.is_stale(&path),
            "the target's directory stays watched"
        );
        fs::write(&target, "[cursor]\nshape = \"bar\"\n").unwrap();
        assert!(changed(&receiver));
        // Its directory too: its parent tells when it comes back.
        fs::remove_dir_all(&dotfiles).unwrap();
        assert!(changed(&receiver));
        assert!(watcher.is_stale(&path));
        drop(watcher);
        let (watcher, receiver) = watch(&path);
        fs::create_dir_all(&dotfiles).unwrap();
        assert!(changed(&receiver));
        assert!(watcher.is_stale(&path));
        drop(watcher);
        let (_watcher, receiver) = watch(&path);
        fs::write(&target, "").unwrap();
        assert!(changed(&receiver));
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_link_pointed_elsewhere_is_watched_at_its_new_target() {
        let home = scratch("repointed");
        let dotfiles = home.join("dotfiles");
        let config = home.join("config");
        fs::create_dir_all(&dotfiles).unwrap();
        fs::create_dir_all(&config).unwrap();
        let (first, second) = (dotfiles.join("first.toml"), dotfiles.join("second.toml"));
        fs::write(&first, "").unwrap();
        fs::write(&second, "").unwrap();
        let path = config.join("config.toml");
        std::os::unix::fs::symlink(&first, &path).unwrap();
        let (watcher, receiver) = watch(&path);
        // As `ln -sf` points it to another file of the same directory.
        fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink(&second, &path).unwrap();
        assert!(changed(&receiver));
        assert!(watcher.is_stale(&path));
        drop(watcher);
        let (watcher, receiver) = watch(&path);
        assert!(!watcher.is_stale(&path));
        fs::write(&second, "[cursor]\nshape = \"bar\"\n").unwrap();
        assert!(changed(&receiver));
        drop(watcher);
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_directory_link_pointed_elsewhere_is_watched_at_its_new_target() {
        // GNU Stow's packages, of which the config's directory is a link to
        // one.
        let home = scratch("folded");
        let packages = [
            home.join("one").join("lokyr"),
            home.join("two").join("lokyr"),
        ];
        for package in &packages {
            fs::create_dir_all(package).unwrap();
            fs::write(package.join("config.toml"), "").unwrap();
        }
        let config = home.join("config");
        fs::create_dir_all(&config).unwrap();
        let directory = config.join("lokyr");
        std::os::unix::fs::symlink(&packages[0], &directory).unwrap();
        let path = directory.join("config.toml");
        let (watcher, receiver) = watch(&path);
        fs::write(packages[0].join("config.toml"), "[font]\n").unwrap();
        assert!(changed(&receiver));
        assert!(!watcher.is_stale(&path));
        fs::remove_file(&directory).unwrap();
        std::os::unix::fs::symlink(&packages[1], &directory).unwrap();
        assert!(changed(&receiver));
        assert!(watcher.is_stale(&path));
        drop(watcher);
        let (watcher, receiver) = watch(&path);
        fs::write(packages[1].join("config.toml"), "[font]\n").unwrap();
        assert!(changed(&receiver));
        drop(watcher);
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_directory_link_s_entries_count_by_its_path_and_its_target_s() {
        // inotify tells an event by the path watched, FSEvents by the real
        // one.
        let home = scratch("entries");
        let package = home.join("one").join("lokyr");
        fs::create_dir_all(&package).unwrap();
        fs::create_dir_all(home.join("config")).unwrap();
        let directory = home.join("config").join("lokyr");
        std::os::unix::fs::symlink(&package, &directory).unwrap();
        let entries = targets(&directory.join("config.toml"), None).entries;
        let name = OsString::from("config.toml");
        assert!(
            entries.contains(&(directory.clone(), name.clone())),
            "{entries:?}"
        );
        let real = fs::canonicalize(&package).unwrap();
        assert!(entries.contains(&(real, name)), "{entries:?}");
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn an_entry_of_the_same_name_elsewhere_counts_for_nothing() {
        // `config.toml` of another program, in the directory above the
        // config's, which the watch looks at for the config's directory.
        let parent = scratch("elsewhere");
        let path = parent.join("lokyr").join("config.toml");
        make_directory(&path).unwrap();
        fs::write(&path, "").unwrap();
        let (_watcher, receiver) = watch(&path);
        let other = parent.join("config.toml");
        fs::write(&other, "").unwrap();
        tells_none_of(&receiver, &[&other]);
        fs::write(&path, "[font]\n").unwrap();
        assert!(changed(&receiver));
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn a_directory_that_goes_calls_back() {
        let parent = scratch("gone");
        let path = parent.join("lokyr").join("config.toml");
        make_directory(&path).unwrap();
        fs::write(&path, "").unwrap();
        let (watcher, receiver) = watch(&path);
        fs::remove_dir_all(parent.join("lokyr")).unwrap();
        assert!(changed(&receiver));
        // The new watch is the parent's alone.
        assert!(watcher.is_stale(&path));
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn the_directory_is_made_when_it_does_not_exist() {
        let parent = scratch("made");
        let path = parent.join("a").join("lokyr").join("config.toml");
        make_directory(&path).unwrap();
        assert!(path.parent().unwrap().is_dir());
        assert!(!path.exists());
        // An existing one is left as it is.
        make_directory(&path).unwrap();
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn a_config_without_a_parent_cannot_be_watched() {
        let missing = scratch("missing").join("a").join("b").join("config.toml");
        let error = Watcher::new(&missing, || {}).unwrap_err();
        assert!(error.message.starts_with("it cannot be watched"), "{error}");
    }
}
