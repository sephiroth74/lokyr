//! The drags over a pane whose program asked for them (OSC 72), and what is
//! dropped there: the program told of each, and given what it asks of the
//! drop, from a thread of the drop's own, as its files are read from the
//! disk and written no faster than the program reads them.
//!
//! What the user drops is the program's to read, wherever it runs: a
//! program of this machine is told the files' paths; one that may run
//! elsewhere, as its machine's id tells, or as the program in front may
//! pass on another machine's output, is told their names alone, and
//! asks for the bytes of each, of a folder's entries too. It reads what was
//! dropped and nothing else: a link is told as one, never followed.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use lokyr_vt_core::terminal::{
    DropAction, DropData, DropMessage, DropRequest, DropTarget, MOST_DROP_REQUESTS,
};
use sha2::{Digest as _, Sha256};

use crate::queue::Queue;
use crate::{Session, Shared, lock};

/// The type of a list of files, as their URLs.
pub const FILES: &str = "text/uri-list";

/// The most types that a drag offers a program.
const MOST_TYPES: usize = 64;

/// The bytes of a file that go at a time: chunks of the protocol's, whole,
/// two of these waiting to be written.
const BLOCK: usize = 45 * 1024;

/// The most bytes that the listed folders' names take together, past which
/// no other folder is listed until the program closes some.
const MOST_NAMES: usize = if cfg!(test) { 4 << 10 } else { 16 << 20 };

/// What a name takes beside its bytes.
const NAME: usize = size_of::<OsString>();

/// How long a program may leave what it asked for unread, past which the
/// drop ends.
const UNREAD: Duration = Duration::from_secs(90);

/// How long after its last request, or that request's answer, a drop is
/// still read, for a drag that comes over the pane not to end it: a program
/// asks for the next file once it wrote the one before, over ssh a round
/// trip later.
const STILL_READ: Duration = Duration::from_secs(10);

/// How long a program may ask for nothing, past which the drop ends, as one
/// that went without a word leaves it.
const UNASKED: Duration = Duration::from_secs(5 * 60);

/// The folder that the files are told in to a program of another machine,
/// whose own has none of the name, so that one that asks for no bytes finds
/// nothing there, rather than another file of the same name.
const ELSEWHERE: &str = "/lokyr-dropped";

/// The key of the hash of a machine's id, and the version of its form.
const MACHINE_KEY: &[u8] = b"tty-dnd-protocol-machine-id";
const MACHINE_VERSION: &str = "1:";

/// A drag over a pane, as [`Session::drag`] tells its program of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drag<'a> {
    /// The cell under it, by its column and row on the screen.
    pub cell: (u16, u16),
    /// Its place in pixels, from the screen's top left.
    pub pixel: (u32, u32),
    /// Whether its source lets it be copied.
    pub copies: bool,
    /// Whether its source lets it be moved.
    pub moves: bool,
    /// The types that it offers, [`FILES`] among them where it holds files
    /// or URLs.
    pub types: &'a [String],
    /// Whether it holds files.
    pub files: bool,
}

/// What was dropped on a pane, as [`Session::drop_on`] takes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dropped {
    /// The files, by their paths.
    pub files: Vec<PathBuf>,
    /// The data of the other types, of those that
    /// [`Session::drop_types`] told.
    pub data: Vec<(String, Vec<u8>)>,
}

/// What a session keeps of the drags over its terminal.
#[derive(Debug, Default)]
pub(crate) struct Drops(Mutex<State>);

#[derive(Debug, Default)]
struct State {
    /// The drag that is over the terminal, as its program was told.
    over: Option<Over>,
    /// The drop that the program reads.
    open: Option<Open>,
}

/// A drag over the terminal.
#[derive(Debug)]
struct Over {
    /// The drag's types, as it told them last.
    given: Vec<String>,
    /// Those that the program is told of.
    offered: Vec<String>,
    /// Whether the program may run elsewhere.
    elsewhere: bool,
    /// The place and the actions that the program was told last.
    told: Option<Told>,
}

/// What a program is told of a drag at each of its places: its cell, its
/// pixel, and whether it may be copied, and moved.
type Told = ((u16, u16), (u32, u32), bool, bool);

/// A drop under way.
#[derive(Debug)]
struct Open {
    /// Which program it is for, as [`DropTarget::before`] counts them.
    before: u64,
    /// The requests, to its thread; its thread ends as this goes.
    requests: mpsc::Sender<DropRequest>,
    progress: Arc<Progress>,
}

/// What a drop's thread shares with what gives it the requests.
#[derive(Debug)]
struct Progress {
    /// How many requests wait for their answer's end.
    waiting: AtomicUsize,
    /// When the program was last told of the drop, asked something of it or
    /// had an answer's end.
    last: Mutex<Instant>,
    /// Whether the drop ended, for its thread to stop where it is.
    ended: AtomicBool,
}

impl Progress {
    fn new() -> Self {
        Self {
            waiting: AtomicUsize::new(0),
            last: Mutex::new(Instant::now()),
            ended: AtomicBool::new(false),
        }
    }

    /// Counts a request that comes.
    fn asked(&self) {
        self.waiting.fetch_add(1, Ordering::AcqRel);
        *lock(&self.last) = Instant::now();
    }

    /// Counts a request that has its whole answer.
    fn answered(&self) {
        *lock(&self.last) = Instant::now();
        self.waiting.fetch_sub(1, Ordering::AcqRel);
    }
}

impl Open {
    /// Whether the program still reads it: it waits for an answer, or did a
    /// moment ago.
    fn is_read(&self) -> bool {
        self.progress.waiting.load(Ordering::Acquire) > 0
            || lock(&self.progress.last).elapsed() < STILL_READ
    }

    /// Whether its thread goes on.
    fn goes_on(&self) -> bool {
        !self.progress.ended.load(Ordering::Acquire)
    }

    /// Ends it, `queue` telling its thread.
    fn end(self, queue: &Queue) {
        self.progress.ended.store(true, Ordering::Release);
        queue.wake_drops();
    }
}

impl Drops {
    /// Takes what the program asked of its drop, `requests`, the program
    /// that asks for the drags now being `target`: each goes to the drop's
    /// thread, in their order, and is refused where there is no drop; the
    /// drop ends as the program tells, as it goes, or as it asks for too
    /// much at once.
    pub(crate) fn asked(&self, requests: Vec<DropRequest>, target: Option<(u64, u32)>, on: &Queue) {
        let mut state = lock(&self.0);
        if let Some(open) = state.open.take_if(|open| {
            !open.goes_on() || target.is_none_or(|(before, _)| before != open.before)
        }) {
            open.end(on);
        }
        let client = target.map_or(0, |(_, client)| client);
        for request in requests {
            let failed = |error, text| {
                let mut bytes = Vec::new();
                let message = DropMessage::Failed {
                    request,
                    error,
                    text,
                };
                message.encode(client, &mut bytes);
                on.push_replies(bytes);
            };
            if let DropRequest::End { .. } = request {
                if let Some(open) = state.open.take() {
                    open.end(on);
                }
                continue;
            }
            let Some(open) = &state.open else {
                failed("EPERM", "nothing was dropped");
                continue;
            };
            let many = matches!(request, DropRequest::TooMany { .. })
                || open.progress.waiting.load(Ordering::Acquire) >= MOST_DROP_REQUESTS;
            if many {
                failed("EMFILE", "too many requests at once");
                if let Some(open) = state.open.take() {
                    open.end(on);
                }
                continue;
            }
            open.progress.asked();
            // A thread that ended meanwhile takes none, as the next look
            // finds.
            let _ = open.requests.send(request);
        }
    }

    /// Ends what goes on, as the session does.
    pub(crate) fn close(&self, queue: &Queue) {
        let mut state = lock(&self.0);
        state.over = None;
        if let Some(open) = state.open.take() {
            open.end(queue);
        }
    }

    /// Whether a drop goes on.
    #[cfg(test)]
    pub(crate) fn goes_on(&self) -> bool {
        lock(&self.0).open.as_ref().is_some_and(Open::goes_on)
    }
}

impl Session {
    /// Whether the program asked for the drags over its terminal.
    pub fn takes_drops(&self) -> bool {
        self.lock().drop_target().is_some()
    }

    /// Tells the program, if it asked, of `drag`, as it comes over the
    /// terminal and at each of its places after: what it would do of a
    /// drop there, as it answered last, `Refuse` until it does, and while
    /// it still reads what was dropped before, which another drag does not
    /// cut. None where it asked for no drags.
    pub fn drag(&self, drag: &Drag<'_>) -> Option<DropAction> {
        let target = self.target()?;
        let mut state = lock(&self.shared.drops.0);
        let entered = state.over.is_none();
        if entered {
            if state
                .open
                .as_ref()
                .is_some_and(|open| open.goes_on() && open.is_read())
            {
                return Some(DropAction::Refuse);
            }
            if let Some(open) = state.open.take() {
                open.end(&self.shared.queue);
            }
            state.over = Some(Over {
                given: Vec::new(),
                offered: Vec::new(),
                elsewhere: self.elsewhere(&target),
                told: None,
            });
            // Its answer to the drag before is none to this one.
            self.lock().forget_drop_answer();
        }
        let over = state.over.as_mut()?;
        over.tell(drag, false, target.client, &self.shared.queue);
        let answer = target.answer.filter(|_| !entered);
        Some(match answer.map(|answer| answer.action) {
            Some(DropAction::Copy) if drag.copies => DropAction::Copy,
            Some(DropAction::Move) if drag.moves => DropAction::Move,
            _ => DropAction::Refuse,
        })
    }

    /// Forgets that the program asked for the drags, as it goes, ends what
    /// was dropped for it, and gives up what it drags.
    pub fn forget_drops(&self) {
        self.lock().forget_drops();
        self.shared.drops.close(&self.shared.queue);
        self.forget_drags();
    }

    /// Tells the program that the drag left its terminal, if one was over
    /// it.
    pub fn drag_left(&self) {
        let over = lock(&self.shared.drops.0).over.take();
        if over.is_some()
            && let Some(target) = self.target()
        {
            let mut bytes = Vec::new();
            DropMessage::Left.encode(target.client, &mut bytes);
            self.shared.queue.push_drag(bytes);
        }
    }

    /// The types that the program takes of the drag over its terminal,
    /// [`FILES`] among them, whose data [`Session::drop_on`] wants: none
    /// where it answered that it takes no drop.
    pub fn drop_types(&self) -> Option<Vec<String>> {
        let answer = self.target()?.answer?;
        if answer.action == DropAction::Refuse {
            return None;
        }
        let state = lock(&self.shared.drops.0);
        let mut types = state.over.as_ref()?.offered.clone();
        if let Some(wanted) = answer.types {
            types.retain(|name| wanted.contains(name));
        }
        Some(types)
    }

    /// Drops `dropped`, what `drag` held, on the terminal: the program is
    /// told, and given what it asks of it, from a thread of the drop's own,
    /// until it says that it is done. Whether it took it, as it does where
    /// it had answered the drag.
    pub fn drop_on(&self, drag: &Drag<'_>, dropped: Dropped) -> io::Result<bool> {
        let Some(target) = self.target() else {
            return Ok(false);
        };
        let mut state = lock(&self.shared.drops.0);
        let Some(mut over) = state.over.take() else {
            return Ok(false);
        };
        if let Some(open) = state.open.take() {
            open.end(&self.shared.queue);
        }
        let (requests, asked) = mpsc::channel();
        let progress = Arc::new(Progress::new());
        over.offer(drag);
        let server = Server {
            shared: Arc::clone(&self.shared),
            client: target.client,
            types: over.offered.clone(),
            elsewhere: over.elsewhere,
            dropped,
            listed: false,
            folders: HashMap::new(),
            last: 1,
            names: 0,
            progress: Arc::clone(&progress),
        };
        thread::Builder::new()
            .name("session-drop".into())
            .spawn(move || server.serve(&asked))?;
        state.open = Some(Open {
            before: target.before,
            requests,
            progress,
        });
        // The program asks once it is told, when the drop is there.
        over.tell(drag, true, target.client, &self.shared.queue);
        Ok(true)
    }

    /// What the program asked of the drags, as it is now.
    fn target(&self) -> Option<DropTarget> {
        self.lock().drop_target().cloned()
    }

    /// Whether the program that asked as `target` may run elsewhere: as
    /// the machine that it told is not this one; or, of one that told
    /// none, as the program in front may pass on another machine's output,
    /// or as the terminal's programs are not to be seen.
    fn elsewhere(&self, target: &DropTarget) -> bool {
        match (&target.machine, this_machine()) {
            (Some(told), Some(this)) => told != this,
            (Some(_), None) => true,
            (None, _) => self
                .pty()
                .and_then(|pty| pty.foreground().ok())
                .is_none_or(|foreground| foreground.foreground_may_relay()),
        }
    }
}

impl Over {
    /// Takes the types that `drag` offers, as they change: whether they
    /// did. A program elsewhere is offered the files alone of a drag of
    /// files, whose text may be their paths.
    fn offer(&mut self, drag: &Drag<'_>) -> bool {
        if self.told.is_some() && self.given == drag.types {
            return false;
        }
        self.given = drag.types.to_vec();
        let mut offered: Vec<String> = Vec::new();
        for name in drag.types {
            let reads = !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_graphic());
            let hidden = self.elsewhere && drag.files && name != FILES;
            if reads && !hidden && !offered.contains(name) && offered.len() < MOST_TYPES {
                offered.push(name.clone());
            }
        }
        self.offered = offered;
        true
    }

    /// Tells the program of `client` of `drag`, where it is at another
    /// place than the last that it was told, or as it was `dropped`.
    fn tell(&mut self, drag: &Drag<'_>, dropped: bool, client: u32, queue: &Queue) {
        let changed = self.offer(drag);
        let place = (drag.cell, drag.pixel, drag.copies, drag.moves);
        if !dropped && !changed && self.told == Some(place) {
            return;
        }
        let mut bytes = Vec::new();
        let message = DropMessage::Over {
            dropped,
            cell: drag.cell,
            pixel: drag.pixel,
            copies: drag.copies,
            moves: drag.moves,
            types: &self.offered,
        };
        message.encode(client, &mut bytes);
        // Its last place alone matters to a program that is slow to read,
        // but its types and its drop go whatever waits.
        if dropped || changed {
            queue.push_drag(bytes);
        } else if !queue.push_drag_place(bytes) {
            return;
        }
        self.told = Some(place);
    }
}

/// This machine, as the programs tell theirs: the hash of its id. None
/// where the system tells no id.
pub(crate) fn this_machine() -> Option<&'static str> {
    static MACHINE: OnceLock<Option<String>> = OnceLock::new();
    MACHINE
        .get_or_init(|| lokyr_pty::machine_id().map(|id| machine_of(&id)))
        .as_deref()
}

/// The machine of `id`, as the programs tell it: the version, and the
/// hash's digits, HMAC with SHA-256 of the protocol's key.
fn machine_of(id: &str) -> String {
    let mut inner = [0x36; 64];
    let mut outer = [0x5c; 64];
    for (at, byte) in MACHINE_KEY.iter().enumerate() {
        inner[at] ^= byte;
        outer[at] ^= byte;
    }
    let hash = Sha256::new()
        .chain_update(inner)
        .chain_update(id.as_bytes())
        .finalize();
    let hash = Sha256::new()
        .chain_update(outer)
        .chain_update(hash)
        .finalize();
    let mut text = String::from(MACHINE_VERSION);
    for byte in hash {
        let _ = write!(text, "{byte:02x}");
    }
    text
}

/// A folder that was listed: its path, and its entries' names in the
/// listing's order.
#[derive(Debug)]
struct Folder {
    path: PathBuf,
    names: Vec<OsString>,
}

impl Folder {
    /// What its names take of [`MOST_NAMES`].
    fn size(&self) -> usize {
        self.names.iter().map(|name| name.len() + NAME).sum()
    }
}

/// What answers the requests of a drop, on its thread.
struct Server {
    shared: Arc<Shared>,
    client: u32,
    /// The types, as the program was told them.
    types: Vec<String>,
    elsewhere: bool,
    dropped: Dropped,
    /// Whether the program asked for the list of files, before it asks for
    /// one of them.
    listed: bool,
    /// The folders listed, by their numbers, and the last number given.
    folders: HashMap<i64, Folder>,
    last: u32,
    /// The bytes of the folders' names.
    names: usize,
    progress: Arc<Progress>,
}

/// Why a request has no answer.
enum Failure {
    /// The program is told it, of its POSIX name and what it says of it.
    Told(&'static str, &'static str),
    /// The drop ended, or the program reads nothing.
    Ended,
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound | io::ErrorKind::NotADirectory => {
                Self::Told("ENOENT", "it is no longer there")
            }
            io::ErrorKind::PermissionDenied => Self::Told("EPERM", "it may not be read"),
            io::ErrorKind::InvalidInput => {
                Self::Told("EINVAL", "neither a file, a folder nor a link")
            }
            _ => Self::Told("EIO", "it could not be read"),
        }
    }
}

impl Server {
    /// Answers the requests that come, in their order, until the drop
    /// ends.
    fn serve(mut self, requests: &mpsc::Receiver<DropRequest>) {
        while let Ok(request) = requests.recv_timeout(UNASKED) {
            let failed = match self.answer(request) {
                Ok(()) => None,
                Err(Failure::Told(error, text)) => Some((error, text)),
                Err(Failure::Ended) => break,
            };
            if let Some((error, text)) = failed
                && self
                    .send(&DropMessage::Failed {
                        request,
                        error,
                        text,
                    })
                    .is_err()
            {
                break;
            }
            self.progress.answered();
        }
        self.progress.ended.store(true, Ordering::Release);
    }

    fn answer(&mut self, request: DropRequest) -> Result<(), Failure> {
        match request {
            DropRequest::Type { index } => {
                let name = at(&self.types, index).ok_or(Failure::Told("ENOENT", "no such type"))?;
                if name != FILES {
                    let data = self.dropped.data.iter().find(|(of, _)| of == name);
                    let (_, bytes) = data.ok_or(Failure::Told("EIO", "its data did not come"))?;
                    return self.send_all(request, DropData::Bytes, bytes);
                }
                self.listed = true;
                let data = if self.elsewhere {
                    DropData::RemoteFiles
                } else {
                    DropData::Bytes
                };
                self.send_all(request, data, &self.list())
            }
            DropRequest::File { index, file } => {
                if !self.listed || at(&self.types, index).is_none_or(|name| name != FILES) {
                    return Err(Failure::Told("EINVAL", "ask for the list of files first"));
                }
                if self.dropped.files.is_empty() {
                    return Err(Failure::Told("EUNKNOWN", "it is no file"));
                }
                let path =
                    at(&self.dropped.files, file).ok_or(Failure::Told("ENOENT", "no such file"))?;
                let path = path.clone();
                self.send_path(request, path)
            }
            DropRequest::Entry { folder, entry } => {
                let folder = self.folders.get(&folder).ok_or(NO_FOLDER)?;
                let name =
                    at(&folder.names, entry).ok_or(Failure::Told("ENOENT", "no such entry"))?;
                let path = folder.path.join(name);
                self.send_path(request, path)
            }
            DropRequest::Close { folder } => {
                let folder = self.folders.remove(&folder).ok_or(NO_FOLDER)?;
                self.names -= folder.size();
                Ok(())
            }
            // The session takes both before its thread.
            DropRequest::End { .. } | DropRequest::TooMany { .. } => Err(Failure::Ended),
        }
    }

    /// The list of files, or of the URLs that the drag held in place of
    /// any, a line each: their paths, or, to a program elsewhere, their
    /// names in a folder that it has none of.
    fn list(&self) -> Vec<u8> {
        if self.dropped.files.is_empty() {
            let data = &self.dropped.data;
            return data
                .iter()
                .find(|(of, _)| of == FILES)
                .map_or_else(Vec::new, |(_, bytes)| bytes.clone());
        }
        let mut list = String::new();
        for (at, path) in self.dropped.files.iter().enumerate() {
            list.push_str("file://");
            if self.elsewhere {
                let name = path.file_name().unwrap_or(OsStr::new("dropped"));
                let _ = write!(list, "{ELSEWHERE}/{}/", at + 1);
                percent_encoded(name.as_bytes(), &mut list);
            } else {
                percent_encoded(path.as_os_str().as_bytes(), &mut list);
            }
            list.push_str("\r\n");
        }
        list.into_bytes()
    }

    /// Sends what is at `path`: a file's bytes, a link's target as the link
    /// holds it, or the names of a folder's entries.
    fn send_path(&mut self, request: DropRequest, path: PathBuf) -> Result<(), Failure> {
        let kind = fs::symlink_metadata(&path)?.file_type();
        if kind.is_symlink() {
            let target = fs::read_link(&path)?;
            let folder = fs::metadata(&path).ok().map(|target| target.is_dir());
            let data = DropData::Link { folder };
            return self.send_all(request, data, target.as_os_str().as_bytes());
        }
        if kind.is_dir() {
            return self.send_folder(request, path);
        }
        self.send_file(request, &path)
    }

    /// Sends the bytes of the file at `path`, as many as it holds now.
    fn send_file(&self, request: DropRequest, path: &Path) -> Result<(), Failure> {
        let file = lokyr_pty::open_regular_file(path)?;
        let mut left = file.metadata()?.len();
        let mut block = Vec::with_capacity(BLOCK);
        let data = DropData::Bytes;
        while left > 0 {
            block.clear();
            let most = left.min(BLOCK as u64);
            // Whole blocks, as base64 pads a part of three bytes.
            let read = (&file).take(most).read_to_end(&mut block)?;
            if read == 0 {
                break;
            }
            left -= read as u64;
            self.send(&DropMessage::Data {
                request,
                data,
                bytes: &block,
            })?;
        }
        self.send(&DropMessage::End { request, data })
    }

    /// Sends the names of the entries of the folder at `path`, its files,
    /// folders and links, and keeps them for the requests of each.
    fn send_folder(&mut self, request: DropRequest, path: PathBuf) -> Result<(), Failure> {
        let mut folder = Folder {
            path,
            names: Vec::new(),
        };
        let mut size = 0;
        for entry in fs::read_dir(&folder.path)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if !(kind.is_file() || kind.is_dir() || kind.is_symlink()) {
                continue;
            }
            let name = entry.file_name();
            size += name.len() + NAME;
            if self.names + size > MOST_NAMES {
                return Err(Failure::Told("ENOMEM", "too many folders are open"));
            }
            folder.names.push(name);
        }
        folder.names.sort_unstable();
        let list = folder.names.join(OsStr::from_bytes(b"\0")).into_vec();
        self.names += size;
        // Past 1, which tells a link.
        self.last = self.last.wrapping_add(1).max(2);
        let number = self.last;
        self.folders.insert(i64::from(number), folder);
        self.send_all(request, DropData::Folder(number), &list)
    }

    /// Sends `bytes`, all that answers `request`, and their end.
    fn send_all(&self, request: DropRequest, data: DropData, bytes: &[u8]) -> Result<(), Failure> {
        for bytes in bytes.chunks(BLOCK) {
            self.send(&DropMessage::Data {
                request,
                data,
                bytes,
            })?;
        }
        self.send(&DropMessage::End { request, data })
    }

    /// Sends `message` once the program read enough of what was sent
    /// before.
    fn send(&self, message: &DropMessage<'_>) -> Result<(), Failure> {
        let mut bytes = Vec::new();
        message.encode(self.client, &mut bytes);
        let ended = || self.progress.ended.load(Ordering::Acquire);
        if self.shared.queue.push_dropped(bytes, UNREAD, ended) {
            Ok(())
        } else {
            Err(Failure::Ended)
        }
    }
}

const NO_FOLDER: Failure = Failure::Told("EINVAL", "no such folder is open");

/// The item of `items` at the place `index`, from 1.
fn at<T>(items: &[T], index: i64) -> Option<&T> {
    items.get(usize::try_from(index.checked_sub(1)?).ok()?)
}

/// Writes `bytes`, of a path, to `url`, as a URL's path has them: all but
/// the letters, the digits and `-._~/` percent-encoded.
fn percent_encoded(bytes: &[u8], url: &mut String) {
    for &byte in bytes {
        if byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte) {
            url.push(char::from(byte));
        } else {
            let _ = write!(url, "%{byte:02X}");
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
