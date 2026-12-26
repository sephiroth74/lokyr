//! The drags that a pane's program starts (OSC 72): the program told that
//! the user drags from its terminal, what it offers then given to the
//! owner, which starts the drag, and the data that it did not send ahead
//! asked for, a type after the other, and kept until the owner reads it.
//!
//! What a program drags leaves the terminal as the user drops it, on any
//! application: its files are of this machine's paths, so that a program
//! that may run elsewhere, or that passes on another machine's output,
//! drags none, or it could have the user drop a file of theirs for one of
//! its own. Its text and its other data go, as they are the program's.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::fmt;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use lokyr_vt_core::terminal::{
    DragMessage, DragOffer, DragPicture, DragRequest, DragSource, DropAction, Listed, uri_list,
};

use crate::drops::{FILES, this_machine};
use crate::queue::Queue;
use crate::{Session, Shared, lock};

/// The most files that a drag holds, and the most links.
const MOST_FILES: usize = 1000;

/// The most that a read of the data waits for the program to send it, as
/// what the user drops it on waits too.
const SENT_WITHIN: Duration = Duration::from_secs(5);

/// What a program drags out of its terminal.
#[derive(Clone, Debug)]
pub struct DragOut {
    /// Whether it lets it be copied.
    pub copies: bool,
    /// Whether it lets it be moved.
    pub moves: bool,
    /// Its files, by their absolute paths, of this machine.
    pub files: Vec<PathBuf>,
    /// Its links, of `http` and `https`.
    pub links: Vec<String>,
    /// The data of its other types, each once, in the program's order.
    pub data: Vec<(String, DragData)>,
    /// Its pictures, from the first.
    pub pictures: Vec<DragPicture>,
    /// The picture that shows, by its place; none past the last.
    pub shown: usize,
}

/// What a program asks of its drag, as [`Session::take_drag_asks`] tells.
#[derive(Clone, Debug)]
pub enum DragAsk {
    /// To start it, which [`Session::start_drag`] or
    /// [`Session::refuse_drag`] answers.
    Start(Box<DragOut>),
    /// To show another of its pictures, by its place; none past the last.
    Show(usize),
    /// To give it up.
    Cancel,
}

/// The data of a type that a program drags, which it may still be sending.
#[derive(Clone)]
pub struct DragData {
    gathered: Arc<Gathered>,
    index: usize,
}

impl DragData {
    /// The data, whole, waited for up to 5 seconds where the program sends
    /// it still; none where it has none, or as the drag ends before all of
    /// it came. It calls nothing of the session's owner, so that the main
    /// thread may wait there.
    pub fn read(&self) -> Option<Vec<u8>> {
        self.read_within(SENT_WITHIN)
    }

    fn read_within(&self, most: Duration) -> Option<Vec<u8>> {
        let until = Instant::now() + most;
        let mut entries = lock(&self.gathered.entries);
        loop {
            match &entries[self.index] {
                Data::Whole(bytes) => return Some(bytes.clone()),
                Data::Failed => return None,
                Data::Coming(_) => {}
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                // A program that sends nothing holds each of its types up
                // no longer.
                Gathered::fail(&mut entries);
                self.gathered.came.notify_all();
                return None;
            }
            entries = self
                .gathered
                .came
                .wait_timeout(entries, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }
}

impl fmt::Debug for DragData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DragData({})", self.index)
    }
}

/// The data of a drag's types, as it comes.
#[derive(Debug)]
struct Gathered {
    entries: Mutex<Vec<Data>>,
    /// Told as a type's data is whole, or will not be.
    came: Condvar,
}

/// The data of a type.
#[derive(Debug)]
enum Data {
    /// What came of it so far.
    Coming(Vec<u8>),
    Whole(Vec<u8>),
    /// The program has none, or its drag ended before it came.
    Failed,
}

impl Gathered {
    /// Ends the data of the type `index`, whole or not.
    fn end(&self, index: usize, whole: bool) {
        let mut entries = lock(&self.entries);
        if let Some(entry @ Data::Coming(_)) = entries.get_mut(index) {
            let Data::Coming(bytes) = std::mem::replace(entry, Data::Failed) else {
                return;
            };
            if whole {
                *entry = Data::Whole(bytes);
            }
            self.came.notify_all();
        }
    }

    /// Ends all the data that did not come whole.
    fn close(&self) {
        Self::fail(&mut lock(&self.entries));
        self.came.notify_all();
    }

    fn fail(entries: &mut [Data]) {
        for entry in entries {
            if matches!(entry, Data::Coming(_)) {
                *entry = Data::Failed;
            }
        }
    }
}

/// What a session keeps of the drags that its program starts.
#[derive(Debug, Default)]
pub(crate) struct Drags {
    state: Mutex<State>,
    /// Whether there is something in [`State::asks`], which the main thread
    /// looks at whenever the session told something.
    asked: AtomicBool,
}

#[derive(Debug, Default)]
struct State {
    /// What waits for the owner.
    asks: Vec<DragAsk>,
    /// The drag, from the program's ask to its end.
    going: Option<Going>,
}

/// A drag that the program asked for.
#[derive(Debug)]
struct Going {
    client: u32,
    gathered: Arc<Gathered>,
    /// The types whose data the program is still to be asked for.
    wanted: VecDeque<usize>,
    /// The bytes of the data that it sent ahead.
    sent: usize,
}

impl Going {
    /// Asks the program for the data of the next type that it did not send
    /// ahead, one at a time, as each is a message in chunks of its own.
    fn ask_next(&mut self, queue: &Queue) {
        if let Some(index) = self.wanted.pop_front() {
            tell(DragMessage::Wanted { index }, self.client, queue);
        }
    }
}

/// Tells the program of `client` of `message`.
fn tell(message: DragMessage<'_>, client: u32, queue: &Queue) {
    let mut bytes = Vec::new();
    message.encode(client, &mut bytes);
    queue.push_drag(bytes);
}

/// Why a drag does not start, as its error's POSIX name and what it says.
type Refusal = (&'static str, &'static str);

/// `offer`, as the owner drags it, and what is still to ask for: the files
/// those of a program that runs `here` alone.
fn taken(
    offer: DragOffer,
    client: u32,
    here: impl FnOnce() -> bool,
) -> Result<(DragOut, Going), Refusal> {
    let mut out = DragOut {
        copies: offer.copies,
        moves: offer.moves,
        files: Vec::new(),
        links: Vec::new(),
        data: Vec::new(),
        pictures: offer.pictures,
        shown: offer.shown,
    };
    let mut entries = Vec::new();
    let mut wanted = VecDeque::new();
    let mut sent = 0;
    let gathered = Arc::new(Gathered {
        entries: Mutex::default(),
        came: Condvar::new(),
    });
    for (index, (name, data)) in offer.types.into_iter().enumerate() {
        sent += data.as_ref().map_or(0, Vec::len);
        let is_list = name.eq_ignore_ascii_case(FILES);
        let again = |(other, _): &(String, DragData)| other.eq_ignore_ascii_case(&name);
        if is_list {
            let Some(list) = &data else {
                return Err(("EINVAL", "a list of files is sent ahead of its drag"));
            };
            for listed in uri_list(list) {
                match listed {
                    Listed::File { host, path } => {
                        if !is_here(&host, &lokyr_pty::host_name()) {
                            return Err(ELSEWHERE);
                        }
                        out.files.push(PathBuf::from(OsString::from_vec(path)));
                    }
                    Listed::Url(url) if is_web(&url) => out.links.push(url),
                    Listed::Url(_) => {}
                }
            }
        } else if !out.data.iter().any(again) {
            out.data.push((
                name,
                DragData {
                    gathered: Arc::clone(&gathered),
                    index,
                },
            ));
            if data.is_none() {
                wanted.push_back(index);
            }
        }
        entries.push(data.map_or_else(|| Data::Coming(Vec::new()), Data::Whole));
    }
    *lock(&gathered.entries) = entries;
    if out.files.is_empty() && out.links.is_empty() && out.data.is_empty() {
        return Err(("EINVAL", "there is nothing to drag"));
    }
    if out.files.len() > MOST_FILES || out.links.len() > MOST_FILES {
        return Err(("EFBIG", "too many files"));
    }
    if !out.files.is_empty() && !here() {
        return Err(ELSEWHERE);
    }
    let going = Going {
        client,
        gathered,
        wanted,
        sent,
    };
    Ok((out, going))
}

const ELSEWHERE: Refusal = ("EPERM", "the files of another machine are not dragged");

/// Whether `host`, a `file` URL's, is this machine, of `name`: none,
/// `localhost`, or its name, with its domain or without.
fn is_here(host: &str, name: &str) -> bool {
    let short = name.split('.').next().unwrap_or_default();
    ["", "localhost", name, short]
        .iter()
        .any(|here| host.eq_ignore_ascii_case(here))
}

/// Whether `url` is a page's, of `http` or `https`.
fn is_web(url: &str) -> bool {
    url.split_once(':').is_some_and(|(scheme, _)| {
        ["http", "https"]
            .iter()
            .any(|web| scheme.eq_ignore_ascii_case(web))
    })
}

impl Drags {
    /// Takes what the program, `source`, asked of its drag, `requests`,
    /// whose files are dragged of one that runs `here`, as no program of
    /// the terminal, an `ssh` in the background too, may pass on another
    /// machine's output: whether the owner has something to look at.
    pub(crate) fn asked(
        &self,
        requests: Vec<DragRequest>,
        source: &DragSource,
        here: impl Fn() -> bool,
        shared: &Shared,
    ) -> bool {
        let mut told = false;
        for request in requests {
            match request {
                DragRequest::Start(offer) => {
                    let here = || {
                        let machine = source.machine.as_deref();
                        machine.is_none_or(|told| Some(told) == this_machine()) && here()
                    };
                    match taken(offer, source.client, here) {
                        Ok((out, going)) => {
                            let mut state = lock(&self.state);
                            state.going = Some(going);
                            state.asks.push(DragAsk::Start(Box::new(out)));
                            told = true;
                        }
                        Err(refusal) => self.refuse(refusal, source.client, shared),
                    }
                }
                DragRequest::Show(shown) => {
                    let mut state = lock(&self.state);
                    state.asks.retain(|ask| !matches!(ask, DragAsk::Show(_)));
                    state.asks.push(DragAsk::Show(shown));
                    told = true;
                }
                DragRequest::Data { index, bytes } => {
                    if let Some(going) = &lock(&self.state).going
                        && let Some(Data::Coming(data)) =
                            lock(&going.gathered.entries).get_mut(index)
                    {
                        data.extend_from_slice(&bytes);
                    }
                }
                DragRequest::End { index } | DragRequest::Failed { index } => {
                    let whole = matches!(request, DragRequest::End { .. });
                    if let Some(going) = &mut lock(&self.state).going {
                        going.gathered.end(index, whole);
                        going.ask_next(&shared.queue);
                    }
                }
                DragRequest::Cancel => {
                    let mut state = lock(&self.state);
                    state.leave();
                    // One that did not start yet does not.
                    state.asks.clear();
                    state.asks.push(DragAsk::Cancel);
                    told = true;
                }
                // As the terminal's replies, past whose bound the next are
                // dropped.
                DragRequest::Refused { error, text } => {
                    let mut bytes = Vec::new();
                    DragMessage::Refused { error, text }.encode(source.client, &mut bytes);
                    shared.queue.push_replies(bytes);
                }
            }
        }
        if told {
            self.asked.store(true, Ordering::Release);
        }
        told
    }

    /// Refuses the drag that the program of `client` asked for, unless it
    /// gave it up meanwhile.
    fn refuse(&self, (error, text): Refusal, client: u32, shared: &Shared) {
        lock(&self.state).leave();
        if shared.terminal.lock_in_turn().end_drag() {
            tell(DragMessage::Refused { error, text }, client, &shared.queue);
        }
    }

    /// Ends what goes on, as the session does, or its program.
    pub(crate) fn close(&self) {
        lock(&self.state).leave();
    }
}

impl State {
    /// Leaves the drag, whose data comes no more.
    fn leave(&mut self) {
        if let Some(going) = self.going.take() {
            going.gathered.close();
        }
    }
}

impl Session {
    /// Whether the program has something to drag from its terminal, as it
    /// told.
    pub fn offers_drags(&self) -> bool {
        self.lock().drag_source().is_some()
    }

    /// Tells the program that the user drags from its terminal, from the
    /// cell `cell`, by its column and row, and from `pixel`, from the
    /// screen's top left: whether it has something to drag, which it
    /// offers next, as [`Session::take_drag_asks`] tells.
    pub fn pull_drag(&self, cell: (u16, u16), pixel: (u32, u32)) -> bool {
        let mut terminal = self.lock();
        let Some(client) = terminal.drag_source().map(|source| source.client) else {
            return false;
        };
        if !terminal.pull_drag() {
            return false;
        }
        drop(terminal);
        tell(
            DragMessage::Pulled { cell, pixel },
            client,
            &self.shared.queue,
        );
        true
    }

    /// The user let go before the program asked for its drag to start,
    /// which then does not.
    pub fn let_drag_go(&self) {
        self.lock().let_drag_go();
    }

    /// Takes what the program asked of its drag since the last call.
    pub fn take_drag_asks(&self) -> Vec<DragAsk> {
        if !self.has_drag_asks() {
            return Vec::new();
        }
        self.shared.drags.asked.store(false, Ordering::Release);
        std::mem::take(&mut lock(&self.shared.drags.state).asks)
    }

    /// Whether [`Session::take_drag_asks`] has something.
    pub fn has_drag_asks(&self) -> bool {
        self.shared.drags.asked.load(Ordering::Acquire)
    }

    /// Tells the program that the drag that it asked for starts, and asks
    /// it for the data that it did not send ahead: whether it asks for it
    /// still.
    pub fn start_drag(&self) -> bool {
        let mut state = lock(&self.shared.drags.state);
        let Some(going) = &mut state.going else {
            return false;
        };
        let wanted: Vec<usize> = going.wanted.iter().copied().collect();
        if !self.lock().start_drag(&wanted, going.sent) {
            return false;
        }
        tell(DragMessage::Started, going.client, &self.shared.queue);
        going.ask_next(&self.shared.queue);
        true
    }

    /// Tells the program that the drag that it asked for does not start,
    /// or goes on no more, of `error`, a POSIX name, and `text`, unless it
    /// gave it up.
    pub fn refuse_drag(&self, error: &'static str, text: &'static str) {
        let client = self.lock().drag_source().map_or(0, |source| source.client);
        self.shared
            .drags
            .refuse((error, text), client, &self.shared);
    }

    /// Tells the program that its drag ended, unless it gave it up: `taken`
    /// where it was dropped on something that took it, which did `action`
    /// with it, where the system tells.
    pub fn end_drag(&self, taken: bool, action: Option<DropAction>) {
        let mut terminal = self.lock();
        let client = terminal.drag_source().map_or(0, |source| source.client);
        let there = terminal.end_drag();
        drop(terminal);
        self.shared.drags.close();
        if !there {
            return;
        }
        if taken {
            tell(DragMessage::Dropped, client, &self.shared.queue);
        }
        let ended = DragMessage::Ended { taken, action };
        tell(ended, client, &self.shared.queue);
    }

    /// Has the drag of a program that goes given up, as the owner learns.
    pub(crate) fn forget_drags(&self) {
        let requests = self.lock().take_drag_requests();
        let drags = &self.shared.drags;
        if drags.asked(requests, &DragSource::default(), || false, &self.shared) {
            self.shared.told();
        }
    }
}

#[cfg(test)]
mod tests;
