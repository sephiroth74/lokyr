//! The folders that the sessions' switcher lists of the config's `[sessions]
//! folders`: each a path from `/` or `~`, a folder of its own, or of a last
//! part `*`, the folders in it, of one level, but those whose names start
//! with a dot, in their names' order; and, beside them, the recent ones,
//! each once and none that a session was opened in, as their real paths
//! tell, which a link or a shell's own path to a folder names otherwise.
//!
//! Listing them reads the disks, which a large folder or a network's volume
//! that answers late makes slow: [`Cache`] lists them on a thread of its
//! own, and an ask takes its last list at once.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use lokyr_pty::Volumes;

use crate::config::expanded;

/// The most folders that the switcher lists of the config's.
pub const MOST_FOLDERS: usize = 500;

/// The most entries that a listing reads of a folder of a pattern `*`,
/// files and hidden ones among them.
pub const MOST_READ: usize = 500;

/// How long a list holds before an ask of the same lists anew.
const FRESH: Duration = Duration::from_secs(2);

/// How long an ask waits for the listing that it starts, where the last
/// list is of other asks, before it takes that list.
const WAIT: Duration = Duration::from_millis(30);

/// The folders of `patterns`, of `home` for `~`, each once, in the
/// patterns' order, [`MOST_FOLDERS`] at most: a path that is no folder,
/// or of no `/` nor `~` at its start, lists nothing. A folder of a volume
/// that may not answer, as a network's, lists of its name alone, neither
/// looked at nor read, as a pattern `*` of it lists the folder itself.
pub fn listed(patterns: &[String], home: Option<&Path>) -> Vec<PathBuf> {
    let volumes = Volumes::now();
    let mut folders: Vec<PathBuf> = Vec::new();
    for pattern in patterns {
        if !(pattern.starts_with('/') || pattern == "~" || pattern.starts_with("~/")) {
            continue;
        }
        let (base, every) = match pattern.strip_suffix("/*") {
            Some(base) => (if base.is_empty() { "/" } else { base }, true),
            None => (pattern.as_str(), false),
        };
        let Some(base) = expanded(base, home) else {
            continue;
        };
        let found: Vec<PathBuf> = if volumes.may_wait(&base) {
            vec![base]
        } else if every {
            let Ok(entries) = std::fs::read_dir(&base) else {
                continue;
            };
            folders_in(entries, &volumes)
        } else if base.is_dir() {
            vec![base]
        } else {
            Vec::new()
        };
        for folder in found {
            if folders.len() == MOST_FOLDERS {
                return folders;
            }
            if !folders.contains(&folder) {
                folders.push(folder);
            }
        }
    }
    folders
}

/// The folders among `entries`, a folder's, of [`MOST_READ`] of them at
/// most, but those whose names start with a dot, in their names' order:
/// an entry is a folder as the folder's list tells, a link as its target
/// is, a target of `volumes` that may not answer taken for one, unlooked
/// at.
fn folders_in(
    entries: impl Iterator<Item = std::io::Result<std::fs::DirEntry>>,
    volumes: &Volumes,
) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = entries
        .take(MOST_READ)
        .flatten()
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
        .filter(|entry| match entry.file_type() {
            Ok(kind) if kind.is_symlink() => {
                let path = entry.path();
                // Its target as the link holds it, which a relative one
                // takes of the link's folder.
                let target = std::fs::read_link(&path)
                    .ok()
                    .and_then(|target| Some(path.parent()?.join(target)));
                target.is_some_and(|target| volumes.may_wait(&target)) || path.is_dir()
            }
            Ok(kind) => kind.is_dir(),
            Err(_) => false,
        })
        .map(|entry| entry.path())
        .collect();
    found.sort();
    found
}

pub use lokyr_plugin_sdk::host::without_sessions;

/// What the switcher's folders are listed of: the config's patterns, the
/// home folder, the recent folders and the folders that the sessions were
/// opened in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    /// The config's `[sessions] folders`.
    pub patterns: Vec<String>,
    /// The home folder, of `~`.
    pub home: Option<PathBuf>,
    /// The recent folders, the latest first.
    pub recent: Vec<String>,
    /// The sessions' folders.
    pub sessions: Vec<String>,
}

/// The folders that the switcher lists: the config's, and the recent ones
/// that are there still, none that a session was opened in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Folders {
    /// Of the config's patterns.
    pub configured: Vec<String>,
    /// Of the recent folders.
    pub recent: Vec<String>,
}

/// Lists the folders of `asked`, as the disks hold them now: a recent
/// folder of a volume that may not answer stays, unlooked at.
pub fn list(asked: &Asked) -> Folders {
    let volumes = Volumes::now();
    let configured = listed(&asked.patterns, asked.home.as_deref())
        .into_iter()
        .map(|folder| folder.to_string_lossy().into_owned())
        .collect();
    let recent = asked
        .recent
        .iter()
        .filter(|folder| {
            let path = Path::new(folder);
            volumes.may_wait(path) || path.is_dir()
        })
        .cloned()
        .collect();
    let sessions: Vec<&str> = asked.sessions.iter().map(String::as_str).collect();
    // A folder of a volume that may not answer is its own path, unresolved.
    let (configured, recent) =
        lokyr_plugin_sdk::host::without_sessions_of(configured, recent, &sessions, |folder| {
            let path = Path::new(folder);
            if volumes.may_wait(path) {
                return path.to_owned();
            }
            std::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned())
        });
    Folders { configured, recent }
}

/// The switcher's folders as a thread of their own lists them, which an
/// ask takes at once of the last list.
#[derive(Clone)]
pub struct Cache {
    shared: Arc<(Mutex<Listing>, Condvar)>,
    lister: Arc<dyn Fn(&Asked) -> Folders + Send + Sync>,
    /// How long a list holds, and how long an ask of other asks waits.
    fresh: Duration,
    wait: Duration,
}

/// The last list and its asks, as it ended, and whether a listing runs.
#[derive(Default)]
struct Listing {
    asked: Option<Asked>,
    folders: Folders,
    ended: Option<Instant>,
    running: bool,
}

impl Default for Cache {
    fn default() -> Self {
        Self::with_lister(list)
    }
}

impl fmt::Debug for Cache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cache").finish_non_exhaustive()
    }
}

impl Cache {
    /// A cache whose listings are `lister`'s, as [`list`] lists.
    pub fn with_lister(lister: impl Fn(&Asked) -> Folders + Send + Sync + 'static) -> Self {
        Self {
            shared: Arc::new((Mutex::new(Listing::default()), Condvar::new())),
            lister: Arc::new(lister),
            fresh: FRESH,
            wait: WAIT,
        }
    }

    /// The folders of `asked`, at once: the last list, less the folders of
    /// `asked`'s sessions by their names, which the list took by their real
    /// paths of the sessions that it knew. Where no listing runs, and the
    /// last is of other asks or older than two seconds, a listing of
    /// `asked` starts on a thread of its own, which the ask waits for, of
    /// other asks, 30 ms at most.
    pub fn folders(&self, asked: &Asked) -> Folders {
        let (lock, ended) = &*self.shared;
        let mut listing = lock.lock().unwrap_or_else(PoisonError::into_inner);
        let same = listing.asked.as_ref() == Some(asked);
        let fresh = same && listing.ended.is_some_and(|at| at.elapsed() < self.fresh);
        if !listing.running && !fresh {
            let shared = Arc::clone(&self.shared);
            let lister = Arc::clone(&self.lister);
            let asking = asked.clone();
            let started = std::thread::Builder::new()
                .name("lokyr-folders".to_owned())
                .spawn(move || {
                    let folders = lister(&asking);
                    let (lock, ended) = &*shared;
                    *lock.lock().unwrap_or_else(PoisonError::into_inner) = Listing {
                        asked: Some(asking),
                        folders,
                        ended: Some(Instant::now()),
                        running: false,
                    };
                    ended.notify_all();
                });
            listing.running = started.is_ok();
            let until = Instant::now() + self.wait;
            while !same && listing.running {
                let left = until.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    break;
                }
                listing = ended
                    .wait_timeout(listing, left)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0;
            }
        }
        let open = |folders: &[String]| -> Vec<String> {
            folders
                .iter()
                .filter(|folder| !asked.sessions.contains(folder))
                .cloned()
                .collect()
        };
        Folders {
            configured: open(&listing.folders.configured),
            recent: open(&listing.folders.recent),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;

    use super::*;

    #[test]
    fn a_pattern_lists_its_folder_or_the_folders_in_it_of_one_level() {
        let home =
            std::env::temp_dir().join(format!("lokyr-session-folders-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        for folder in [
            "src/api",
            "src/web",
            "src/.hidden",
            "src/web/deep",
            ".config",
        ] {
            fs::create_dir_all(home.join(folder)).unwrap();
        }
        fs::write(home.join("src/notes.txt"), "a file").unwrap();
        let patterns = [
            "~/src/*",
            "~/.config",
            "~/src/api",
            "~/missing/*",
            "~/missing",
            "relative/*",
            "~/src/notes.txt",
        ]
        .map(str::to_owned);
        let listed = listed(&patterns, Some(&home));
        assert_eq!(
            listed,
            [
                home.join("src/api"),
                home.join("src/web"),
                home.join(".config")
            ]
        );
        // Of no home, the patterns of `~` list nothing.
        assert!(super::listed(&patterns, None).is_empty());
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn a_folder_of_ten_thousand_entries_is_read_to_the_bound_alone() {
        let root = std::env::temp_dir().join(format!("lokyr-folders-many-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        for at in 0..10_000 {
            fs::create_dir(root.join(format!("{at:05}"))).unwrap();
        }
        let read = std::cell::Cell::new(0);
        let entries = fs::read_dir(&root)
            .unwrap()
            .inspect(|_| read.set(read.get() + 1));
        let found = folders_in(entries, &Volumes::default());
        assert_eq!(read.get(), MOST_READ);
        assert_eq!(found.len(), MOST_READ);
        assert!(found.is_sorted());
        // A pattern of it lists as many, whichever the folder gave first.
        let listed = listed(&[format!("{}/*", root.display())], None);
        assert_eq!(listed.len(), MOST_READ);
        assert!(
            listed
                .iter()
                .all(|folder| folder.parent() == Some(root.as_path()))
        );
        let _ = fs::remove_dir_all(&root);
    }

    /// A cache of a lister that names each list by its asks' first pattern
    /// and the listing's count, and waits for `gate` of the pattern `slow`,
    /// its lists holding `fresh`.
    fn counted(fresh: Duration) -> (Cache, Arc<AtomicUsize>, mpsc::Sender<()>) {
        let count = Arc::new(AtomicUsize::new(0));
        let (open, gate) = mpsc::channel::<()>();
        let gate = Mutex::new(gate);
        let counting = Arc::clone(&count);
        let mut cache = Cache::with_lister(move |asked: &Asked| {
            let n = counting.fetch_add(1, Ordering::SeqCst) + 1;
            let first = asked.patterns.first().cloned().unwrap_or_default();
            if first == "slow" {
                let _ = gate.lock().unwrap().recv();
            }
            Folders {
                configured: vec![format!("{first}#{n}"), "/session".to_owned()],
                recent: Vec::new(),
            }
        });
        cache.fresh = fresh;
        (cache, count, open)
    }

    fn asks(pattern: &str) -> Asked {
        Asked {
            patterns: vec![pattern.to_owned()],
            ..Asked::default()
        }
    }

    /// Asks `asked` until its list is `first`, as the cache's thread ends.
    fn until(cache: &Cache, asked: &Asked, first: &str) -> Folders {
        let start = Instant::now();
        loop {
            let folders = cache.folders(asked);
            if folders.configured.first().map(String::as_str) == Some(first) {
                return folders;
            }
            assert!(start.elapsed() < Duration::from_secs(10), "{folders:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Waits until `count` listings started, as the cache's thread runs.
    fn started(count: &AtomicUsize, listings: usize) {
        let start = Instant::now();
        while count.load(Ordering::SeqCst) < listings {
            assert!(start.elapsed() < Duration::from_secs(10), "{count:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn the_cache_answers_of_its_last_list_at_once_and_lists_anew_off_the_asking_thread() {
        let (cache, count, open) = counted(Duration::from_secs(1));
        // The first ask waits a little for its listing, which a loaded
        // machine may take longer than.
        let first = until(&cache, &asks("a"), "a#1");
        let listed_at = Instant::now();
        assert_eq!(first.configured, ["a#1", "/session"]);
        // Fresh, the same asks list nothing anew, of an ask within the
        // second that a stalled machine may let go by.
        assert_eq!(cache.folders(&asks("a")), first);
        if listed_at.elapsed() < Duration::from_millis(900) {
            assert_eq!(count.load(Ordering::SeqCst), 1);
        }
        // Stale, an ask takes the last list at once and lists anew.
        std::thread::sleep(Duration::from_millis(1100));
        assert_eq!(cache.folders(&asks("a")).configured[0], "a#1");
        until(&cache, &asks("a"), "a#2");
        // A listing that waits, as of a volume that answers late: the ask
        // takes the last list once its short wait is over, and so do the
        // asks while it lists, which start no other.
        let before = count.load(Ordering::SeqCst);
        let asked = Instant::now();
        assert_eq!(cache.folders(&asks("slow")).configured[0], "a#2");
        assert!(asked.elapsed() < Duration::from_secs(1));
        started(&count, before + 1);
        assert_eq!(cache.folders(&asks("slow")).configured[0], "a#2");
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(count.load(Ordering::SeqCst), before + 1);
        open.send(()).unwrap();
        until(&cache, &asks("slow"), "slow#3");
        // A session opened in a listed folder since: its folder goes, by
        // its name, of the last list.
        let with_session = Asked {
            sessions: vec!["/session".to_owned()],
            ..asks("slow")
        };
        assert_eq!(cache.folders(&with_session).configured, ["slow#3"]);
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_of_a_session_or_listed_already_goes_whatever_its_path() {
        let root = std::env::temp_dir().join(format!("lokyr-switcher-real-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for folder in ["src/api", "src/web", "notes"] {
            fs::create_dir_all(root.join(folder)).unwrap();
        }
        // A link to `src`, as `/tmp` is to `/private/tmp`.
        std::os::unix::fs::symlink(root.join("src"), root.join("link")).unwrap();
        let path = |folder: &str| root.join(folder).display().to_string();
        let (configured, recent) = without_sessions(
            vec![path("src/api"), path("src/web"), path("link/api")],
            vec![path("link/web"), path("notes"), path("notes"), path("gone")],
            &[&path("link/web")],
        );
        // `web` is the session's, by either path; `api` is listed once, and
        // a folder that is not there still lists of its name.
        assert_eq!(configured, [path("src/api")]);
        assert_eq!(recent, [path("notes"), path("gone")]);
        let _ = fs::remove_dir_all(&root);
    }
}
