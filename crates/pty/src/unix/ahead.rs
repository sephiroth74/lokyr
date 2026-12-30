//! Reading ahead of the parse: a thread that only reads the program's
//! output, into a few buffers, which the parser takes in turn, so that the
//! program does not wait for the parse.
//!
//! A terminal on macOS queues about a KiB of output: a program that writes
//! more waits, each KiB, for a read to take it. A thread that read and
//! parsed in turn would keep the program waiting through each parse, and
//! wait itself through each refill of the queue, a KiB for a wakeup of
//! each. This thread reads as long as output comes, and bridges the
//! refills of a stream that fills the queue, which take the program a few
//! microseconds, with reads that do not wait, then with short waits while
//! the parser has something to parse, so that a batch holds many refills;
//! output that comes a little at a time, as a shell's echo, goes to the
//! parser at once.
//!
//! The parser is behind the program by what waits, so that a program may
//! have ended as its output is parsed. This thread looks at the terminal's
//! programs as it reads, and notes with each batch whether one that passes
//! on what runs elsewhere, as `ssh`, may have written of it, which
//! [`Origin`] tells.

use std::collections::VecDeque;
use std::io;
use std::ops::Deref;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use super::io::{PtyReader, Ready, poll, pollfd, wait};
use super::wake::Wake;
use crate::{ReadOutcome, Size};

/// How many buffers the reader and the parser pass between them: the
/// reader reads that many batches ahead at most, past which the program
/// waits, as the terminal's queue fills.
const BUFFERS: usize = 4;

/// What a read takes at most on macOS, whose terminals queue about a KiB:
/// a batch that holds as much comes of a program that fills the queue, and
/// is worth a short wait for more; less is output that comes a little at a
/// time, which goes at once.
const FULL: usize = 1024;

/// How many reads that find the queue empty a batch of a full stream tries
/// again at once, before it waits: the program fills the queue again
/// within a few microseconds, where a wait and its wakeup take several
/// more.
const SPINS: usize = 16;

/// How long a batch waits for the program's next refill, once those reads
/// found nothing: output that stops this long has ended its burst.
const REFILL: Duration = Duration::from_millis(1);

/// How long a batch waits for refills, in all, before it goes to the
/// parser regardless, give or take a wait for a refill: well under a
/// frame.
const BUDGET: Duration = Duration::from_millis(3);

/// How often the reader looks at the terminal's programs at most, while
/// output comes: less than a program that connects to another machine lives.
const LOOK_EVERY: Duration = Duration::from_millis(20);

/// How many times as long as a look took the next one waits, so that the
/// looks of a terminal of many programs take a hundredth of the reader's
/// time, up to [`LOOKS_APART`].
const LOOKS_SHARE: u32 = 100;

/// How far apart two looks are at most, while output comes: a look that the
/// system held for long, as on a busy machine, puts the next one off no more
/// than this, as a program that connects to another machine starts, writes
/// and ends within less than a hundred times that. The last look after
/// output waits as long.
const LOOKS_APART: Duration = Duration::from_millis(100);

/// How many looks follow a batch of output: one at once, one
/// [`LOOK_EVERY`] later, and one [`LOOKS_APART`] later. A command that
/// connects to another machine starts right after the shell's own output,
/// its line's end, and prints nothing while it connects: the looks after the
/// first find it then, before it writes, so that what it writes is known for
/// its own however soon it ends.
const LOOKS_OWED: u8 = 3;

/// Tells whether a program of the terminal may pass on what runs elsewhere,
/// now, as [`Foreground::may_relay`] does.
///
/// [`Foreground::may_relay`]: super::Foreground::may_relay
type Relays = Arc<dyn Fn() -> bool + Send + Sync>;

/// The program's output, read ahead of its parse on a thread of its own,
/// as [`PtyReader::read_ahead`] starts it. Dropping it stops the reads at
/// the next output, or as the PTY drops.
#[derive(Debug)]
pub struct ReadAhead {
    shared: Arc<Shared>,
    origin: Origin,
}

/// What [`ReadAhead::next`] gave.
#[derive(Debug)]
pub enum Next<'a> {
    /// Bytes of output.
    Output(Batch<'a>),
    /// Nothing, by the deadline, or of a [`Waker`]'s wake.
    TimedOut,
    /// The end, as [`ReadOutcome::End`] has it, or a read that failed: the
    /// batches before it have all been taken.
    End,
}

/// A batch of output, whose buffer goes back to the reader as it drops.
pub struct Batch<'a> {
    shared: &'a Shared,
    buffer: Vec<u8>,
    len: usize,
    size: Option<Size>,
    goes_on: bool,
}

/// What the reader and the parser share.
#[derive(Debug)]
struct Shared {
    state: Mutex<State>,
    /// Signalled when a batch comes, and when the output ends.
    ready: Condvar,
    /// Signalled when a buffer comes back, and when the parser goes.
    room: Condvar,
    /// Given when the parser has done with its last batch while the reader
    /// waits for a refill, so that the reader hands over what it has at
    /// once.
    hurry: Wake,
}

#[derive(Debug, Default)]
struct State {
    /// The batches read, in order.
    full: VecDeque<Full>,
    /// The buffers that the reader can read into.
    empty: Vec<Vec<u8>>,
    /// What was noted of the batch that the parser has, if it has one, and
    /// of those before it that hold the start of what it goes on with.
    parsing: Option<Note>,
    /// What was noted of the batches that hold the start of what the next
    /// one goes on with, as [`Batch::goes_on`] told.
    carried: Option<Note>,
    /// How many batches the reader has read.
    read: u64,
    /// Whether what the reader reads next may be the output of a program
    /// that passes on what runs elsewhere: from a look that found one, to
    /// the first time that the terminal's queue was empty after a look that
    /// found none.
    relaying: bool,
    /// How many looks found one.
    sightings: u64,
    /// Whether the reader waits for a refill, which `hurry` cuts short.
    bridging: bool,
    /// Whether the reads have ended.
    ended: bool,
    /// Whether the parser has gone.
    gone: bool,
    /// Whether a [`Waker`] woke the parser's wait, which its next wait
    /// tells, once.
    woken: bool,
}

/// A batch read, with its length, the size that the terminal takes before
/// it, as a [`Pusher`] gives one, and what the reader noted of it.
#[derive(Debug)]
struct Full {
    buffer: Vec<u8>,
    len: usize,
    size: Option<Size>,
    note: Note,
}

/// What is noted of a batch of a program's output.
#[derive(Clone, Copy, Debug, Default)]
struct Note {
    /// Its number, from 1, in the order of the reads.
    number: u64,
    /// Whether a look at the terminal's programs came after its read.
    looked: bool,
    /// Whether a program that passes on what runs elsewhere may have
    /// written of it.
    relayed: bool,
}

impl Note {
    /// What is noted of this batch and of `later`, which goes on with what
    /// started in it.
    fn with(self, later: Note) -> Note {
        Note {
            number: later.number,
            looked: self.looked && later.looked,
            relayed: self.relayed || later.relayed,
        }
    }
}

impl State {
    /// Queues the batch of `buffer`'s first `len` bytes, which the reader
    /// read.
    fn read(&mut self, buffer: Vec<u8>, len: usize) {
        self.read += 1;
        self.full.push_back(Full {
            buffer,
            len,
            size: None,
            note: Note {
                number: self.read,
                looked: false,
                relayed: self.relaying,
            },
        });
    }

    /// Notes a look at the terminal's programs, which started once the
    /// batch `read` had been read and found whether one passes on what runs
    /// elsewhere: it may have written what was read since the look before.
    fn looked(&mut self, read: u64, relays: bool) {
        let queued = self.full.iter_mut().map(|batch| &mut batch.note);
        let parsed = self.parsing.iter_mut().chain(self.carried.as_mut());
        for note in queued.chain(parsed) {
            note.relayed |= relays && !note.looked;
            note.looked |= note.number <= read;
        }
        if relays {
            self.relaying = true;
            self.sightings += 1;
        }
    }
}

/// Tells whether what the parser parses may come from elsewhere than this
/// machine, as [`ReadAhead::origin`] gives it.
#[derive(Clone)]
pub struct Origin {
    shared: Arc<Shared>,
    relays: Option<Relays>,
}

impl Origin {
    /// Whether the batch that the parser has, as [`ReadAhead::next`] gave
    /// it, or one before it that holds the start of what it goes on with,
    /// may hold the output of a program that passes on what runs elsewhere,
    /// however long ago it was written and whether or not the program still
    /// runs: of the looks at the terminal's programs since
    /// before its read, of one now where none came after it. The reader
    /// looks as output comes, and for a tenth of a second after it: a
    /// program that starts later than that, in a silence of the terminal's,
    /// and ends within microseconds of what it writes is not found. Of no
    /// batch, and of output that is no PTY's, it may.
    pub fn may_be_elsewhere(&self) -> bool {
        let Some(relays) = &self.relays else {
            return true;
        };
        let read = {
            let state = lock(&self.shared.state);
            match state.parsing {
                None => return true,
                Some(note) if note.looked || note.relayed => return note.relayed,
                Some(_) => state.read,
            }
        };
        let relays = relays();
        let mut state = lock(&self.shared.state);
        state.looked(read, relays);
        state.parsing.is_none_or(|note| note.relayed)
    }
}

impl std::fmt::Debug for Origin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Origin").finish_non_exhaustive()
    }
}

/// Wakes the parser's wait for output, as [`ReadAhead::waker`] gives it,
/// from any thread: its next [`ReadAhead::next`], or the one that waits,
/// times out at once, as a thread that asks the parser for something
/// other than output, which none may come of, does.
#[derive(Clone, Debug)]
pub struct Waker {
    shared: Arc<Shared>,
}

impl Waker {
    /// Times the parser's wait out, now or at its next.
    pub fn wake(&self) {
        lock(&self.shared.state).woken = true;
        self.shared.ready.notify_all();
    }
}

impl PtyReader {
    /// Reads the program's output on a thread of its own, into a few
    /// buffers of `size` bytes, ahead of the parse, which takes each in
    /// turn through [`ReadAhead::next`]: the reads stop once the output
    /// ends or the PTY drops, or, after the [`ReadAhead`] drops, at the
    /// next output. `relays` tells whether a program of the terminal may
    /// pass on what runs elsewhere, as [`Foreground::may_relay`] does, for
    /// [`ReadAhead::origin`]: the reader asks it after each batch that it
    /// hands over, every 20 milliseconds at most, twice more within a tenth
    /// of a second or so once the output stops, and never at rest.
    ///
    /// [`Foreground::may_relay`]: super::Foreground::may_relay
    pub fn read_ahead(
        self,
        size: usize,
        relays: impl Fn() -> bool + Send + Sync + 'static,
    ) -> io::Result<ReadAhead> {
        let relays: Relays = Arc::new(relays);
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                empty: (0..BUFFERS).map(|_| vec![0; size.max(1)]).collect(),
                ..State::default()
            }),
            ready: Condvar::new(),
            room: Condvar::new(),
            hurry: Wake::new()?,
        });
        {
            let shared = Arc::clone(&shared);
            let looks = Looks::new(Arc::clone(&relays));
            thread::Builder::new()
                .name("pty-read".into())
                .spawn(move || read(self, &shared, looks))?;
        }
        let origin = Origin {
            shared: Arc::clone(&shared),
            relays: Some(relays),
        };
        Ok(ReadAhead { shared, origin })
    }
}

impl ReadAhead {
    /// The next batch of output, waiting for it until `deadline` at most,
    /// or for as long as it takes without one: a deadline that has passed
    /// takes a batch that is there, without waiting, so that output that
    /// never stops never times this out.
    pub fn next(&mut self, deadline: Option<Instant>) -> Next<'_> {
        let shared = &*self.shared;
        let mut state = lock(&shared.state);
        loop {
            if std::mem::take(&mut state.woken) {
                return Next::TimedOut;
            }
            if let Some(batch) = state.full.pop_front() {
                let Full {
                    buffer,
                    len,
                    size,
                    note,
                } = batch;
                let carried = state.carried.take();
                state.parsing = Some(carried.map_or(note, |carried| carried.with(note)));
                return Next::Output(Batch {
                    shared,
                    buffer,
                    len,
                    size,
                    goes_on: false,
                });
            }
            if state.ended {
                return Next::End;
            }
            state = match deadline {
                None => recover(shared.ready.wait(state)),
                Some(deadline) => {
                    let left = deadline.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        return Next::TimedOut;
                    }
                    recover(shared.ready.wait_timeout(state, left)).0
                }
            };
        }
    }
}

impl ReadAhead {
    /// What wakes this parser's wait for output from another thread.
    pub fn waker(&self) -> Waker {
        Waker {
            shared: Arc::clone(&self.shared),
        }
    }

    /// What tells whether the batch that this parser has may come from
    /// elsewhere than this machine.
    pub fn origin(&self) -> Origin {
        self.origin.clone()
    }

    /// Output that the [`Pusher`] gives, rather than a PTY's reads, as a
    /// terminal whose program runs elsewhere has it: into a few buffers of
    /// `size` bytes, which the parser takes in turn through
    /// [`ReadAhead::next`], as it takes a PTY's, the pusher's own thread
    /// filling them.
    pub fn pushed(size: usize) -> io::Result<(ReadAhead, Pusher)> {
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                empty: (0..BUFFERS).map(|_| vec![0; size.max(1)]).collect(),
                ..State::default()
            }),
            ready: Condvar::new(),
            room: Condvar::new(),
            hurry: Wake::new()?,
        });
        let pusher = Pusher {
            shared: Arc::clone(&shared),
        };
        let origin = Origin {
            shared: Arc::clone(&shared),
            relays: None,
        };
        Ok((ReadAhead { shared, origin }, pusher))
    }
}

/// What gives the output of a [`ReadAhead::pushed`], from any thread, in
/// place of a PTY's reads. Dropping it ends the output, after the batches
/// that it gave.
#[derive(Debug)]
pub struct Pusher {
    shared: Arc<Shared>,
}

impl Pusher {
    /// Gives the parser `bytes`, after those given before: onto the last
    /// batch that waits for it while that has room, else into a buffer of
    /// its own, waiting for one while every buffer waits for the parser,
    /// as a program waits while a terminal's queue is full. Whether the
    /// parser takes them: none once it has gone, or once the output ended.
    pub fn push(&self, mut bytes: &[u8]) -> bool {
        let shared = &*self.shared;
        while !bytes.is_empty() {
            let mut state = lock(&shared.state);
            loop {
                if state.gone || state.ended {
                    return false;
                }
                if let Some(Full { buffer, len, .. }) = state.full.back_mut()
                    && *len < buffer.len()
                {
                    let n = (buffer.len() - *len).min(bytes.len());
                    buffer[*len..*len + n].copy_from_slice(&bytes[..n]);
                    *len += n;
                    bytes = &bytes[n..];
                    break;
                }
                if let Some(mut buffer) = state.empty.pop() {
                    let n = buffer.len().min(bytes.len());
                    buffer[..n].copy_from_slice(&bytes[..n]);
                    state.full.push_back(Full {
                        buffer,
                        len: n,
                        size: None,
                        note: Note::default(),
                    });
                    bytes = &bytes[n..];
                    break;
                }
                state = recover(shared.room.wait(state));
            }
            drop(state);
            shared.ready.notify_one();
        }
        true
    }

    /// Gives the terminal `size`, after the bytes given before, which it
    /// takes before the bytes given after, as a program's own terminal is
    /// resized between its writes: the batch that the next bytes go onto
    /// tells it, a size that no bytes followed yet giving way to the next,
    /// waiting for a buffer as [`Pusher::push`] does. Whether the parser
    /// takes it.
    pub fn push_size(&self, size: Size) -> bool {
        let shared = &*self.shared;
        let mut state = lock(&shared.state);
        loop {
            if state.gone || state.ended {
                return false;
            }
            if let Some(Full {
                len: 0,
                size: told @ Some(_),
                ..
            }) = state.full.back_mut()
            {
                *told = Some(size);
                return true;
            }
            if let Some(buffer) = state.empty.pop() {
                state.full.push_back(Full {
                    buffer,
                    len: 0,
                    size: Some(size),
                    note: Note::default(),
                });
                break;
            }
            state = recover(shared.room.wait(state));
        }
        drop(state);
        shared.ready.notify_one();
        true
    }

    /// Ends the output: the parser's [`ReadAhead::next`] tells the end once
    /// it has taken the batches before it.
    pub fn end(&self) {
        lock(&self.shared.state).ended = true;
        self.shared.ready.notify_all();
    }
}

impl Drop for Pusher {
    fn drop(&mut self) {
        self.end();
    }
}

impl Drop for ReadAhead {
    fn drop(&mut self) {
        lock(&self.shared.state).gone = true;
        self.shared.room.notify_all();
        self.shared.hurry.give();
    }
}

impl std::fmt::Debug for Batch<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Batch").field(&&**self).finish()
    }
}

impl Batch<'_> {
    /// The size that the terminal takes before the batch's bytes, as
    /// [`Pusher::push_size`] gave it.
    pub fn size(&self) -> Option<Size> {
        self.size
    }

    /// Gives its buffer back to the reader where its bytes end within an
    /// escape sequence or a control string, which the next batch goes on
    /// with: [`Origin::may_be_elsewhere`] tells of both then, as neither
    /// alone tells who wrote it.
    pub fn goes_on(mut self) {
        self.goes_on = true;
    }
}

impl Deref for Batch<'_> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.buffer[..self.len]
    }
}

impl Drop for Batch<'_> {
    fn drop(&mut self) {
        let buffer = std::mem::take(&mut self.buffer);
        let hurry = {
            let mut state = lock(&self.shared.state);
            state.empty.push(buffer);
            state.carried = state.parsing.take().filter(|_| self.goes_on);
            state.full.is_empty() && state.bridging
        };
        self.shared.room.notify_one();
        if hurry {
            self.shared.hurry.give();
        }
    }
}

/// The reader's thread: reads batch after batch, until the output ends,
/// the PTY drops, or the parser goes.
fn read(mut reader: PtyReader, shared: &Shared, mut looks: Looks) {
    let _ended = Ended(shared);
    loop {
        let Some(mut buffer) = claim(shared, &mut looks) else {
            return;
        };
        let Filled { len, end, emptied } = fill(&mut reader, &mut buffer, shared);
        let full = len == buffer.len();
        {
            let mut state = lock(&shared.state);
            if len > 0 {
                state.read(buffer, len);
            } else {
                state.empty.push(buffer);
            }
            // What the program that passed on another machine's output left
            // in the queue is read, this batch being the last to hold it.
            if emptied {
                looks.emptied(&mut state);
            }
        }
        if len > 0 {
            shared.ready.notify_one();
            looks.owed = LOOKS_OWED;
        }
        if end {
            return;
        }
        // Behind the batch handed over, so that it waits for no look.
        if looks.due().is_some_and(|due| due <= Instant::now()) {
            looks.look(shared);
        }
        // The output goes on, with no wait for it.
        if full {
            continue;
        }
        loop {
            // The programs are looked at a few times after the last batch,
            // and then no more until output comes.
            let deadline = if looks.found_none {
                Some(Instant::now())
            } else {
                looks.due()
            };
            match wait(&reader.master, &reader.closed, libc::POLLIN, deadline) {
                Ok(Ready::Closed) | Err(_) => return,
                Ok(Ready::TimedOut) if looks.found_none => {
                    looks.emptied(&mut lock(&shared.state));
                }
                Ok(Ready::TimedOut) => looks.look(shared),
                // Output, or the end, which the next read tells.
                Ok(_) => break,
            }
        }
    }
}

/// The reader's looks at the terminal's programs.
struct Looks {
    relays: Relays,
    /// When the last one ended, and how long it took.
    last: Option<Instant>,
    took: Duration,
    /// How many more follow the last output.
    owed: u8,
    /// Whether the last one found no program that passes on what runs
    /// elsewhere, after one that did, whose output may still wait in the
    /// terminal's queue, which was not found empty since.
    found_none: bool,
    /// How many looks had found one as it ended, the parser's included.
    sightings: u64,
}

impl Looks {
    fn new(relays: Relays) -> Self {
        Self {
            relays,
            last: None,
            took: Duration::ZERO,
            owed: 0,
            found_none: false,
            sightings: 0,
        }
    }

    /// When the next look comes, of output that comes meanwhile.
    fn next(&self) -> Instant {
        let every = self.took.saturating_mul(LOOKS_SHARE);
        self.after(every.clamp(LOOK_EVERY, LOOKS_APART))
    }

    /// When the next look that the last output is owed comes, if it is owed
    /// one.
    fn due(&self) -> Option<Instant> {
        match self.owed {
            0 => None,
            1 => Some(self.after(LOOKS_APART)),
            _ => Some(self.next()),
        }
    }

    /// `wait` after the last look, or now before the first.
    fn after(&self, wait: Duration) -> Instant {
        self.last.map_or_else(Instant::now, |last| last + wait)
    }

    /// Looks at the terminal's programs, and notes what it finds with the
    /// batches read since the last look.
    fn look(&mut self, shared: &Shared) {
        let (read, sightings) = {
            let state = lock(&shared.state);
            (state.read, state.sightings)
        };
        let started = Instant::now();
        let relays = (self.relays)();
        let ended = Instant::now();
        self.took = ended.duration_since(started);
        self.last = Some(ended);
        self.owed = self.owed.saturating_sub(1);
        let mut state = lock(&shared.state);
        state.looked(read, relays);
        self.found_none = state.relaying && state.sightings == sightings;
        self.sightings = state.sightings;
    }

    /// Notes that the terminal's queue was found empty: what is read next is
    /// of the programs that run since the last look, if it found none that
    /// passes on what runs elsewhere, nor the parser's one since.
    fn emptied(&mut self, state: &mut State) {
        if std::mem::take(&mut self.found_none) && state.sightings == self.sightings {
            state.relaying = false;
        }
    }
}

/// An empty buffer, once one has come back; none once the parser has gone.
/// Meanwhile the reader reads nothing that would tell it of a program that
/// starts and ends, so that it looks at the programs all along.
fn claim(shared: &Shared, looks: &mut Looks) -> Option<Vec<u8>> {
    let mut state = lock(&shared.state);
    loop {
        if state.gone {
            return None;
        }
        if let Some(buffer) = state.empty.pop() {
            return Some(buffer);
        }
        let left = looks.next().saturating_duration_since(Instant::now());
        state = if left.is_zero() {
            drop(state);
            looks.look(shared);
            lock(&shared.state)
        } else {
            recover(shared.room.wait_timeout(state, left)).0
        };
    }
}

/// What [`fill`] read.
struct Filled {
    /// How many bytes.
    len: usize,
    /// Whether the output has ended or the PTY has dropped.
    end: bool,
    /// Whether a read found the terminal's queue empty.
    emptied: bool,
}

/// Reads into `buffer` as long as output comes, bridging the refills of a
/// stream that fills the terminal's queue.
fn fill(reader: &mut PtyReader, buffer: &mut [u8], shared: &Shared) -> Filled {
    let mut len = 0;
    let mut end = false;
    let mut emptied = false;
    let mut spins = 0;
    let mut bridged: Option<Instant> = None;
    while len < buffer.len() {
        match reader.read_now(&mut buffer[len..]) {
            Ok(ReadOutcome::Read(n)) => {
                len += n;
                spins = 0;
            }
            Ok(ReadOutcome::End) | Err(_) => {
                end = true;
                break;
            }
            Ok(ReadOutcome::TimedOut) => {
                emptied = true;
                if len < FULL {
                    break;
                }
                if spins < SPINS {
                    spins += 1;
                    continue;
                }
                let now = Instant::now();
                if now.duration_since(*bridged.get_or_insert(now)) >= BUDGET {
                    break;
                }
                // A wait costs nothing while the parser has something to
                // parse; once it has nothing, the wait would hold the batch
                // from it, and a program that waits for the answer to a
                // query in the batch would wait in vain.
                {
                    let mut state = lock(&shared.state);
                    if state.full.is_empty() && state.parsing.is_none() {
                        break;
                    }
                    state.bridging = true;
                }
                let refill = refill(reader, shared, now + REFILL);
                lock(&shared.state).bridging = false;
                match refill {
                    Refill::Output => {}
                    Refill::Closed => {
                        end = true;
                        break;
                    }
                    Refill::Quiet => break,
                }
            }
        }
    }
    Filled { len, end, emptied }
}

/// What a wait for a refill found.
enum Refill {
    /// More output.
    Output,
    /// Nothing by the deadline, the end, or a parser that has nothing left.
    Quiet,
    /// The PTY has dropped.
    Closed,
}

/// Waits for more output until `deadline`, or for the parser to hurry the
/// reader, or for the PTY's drop.
fn refill(reader: &PtyReader, shared: &Shared, deadline: Instant) -> Refill {
    let mut fds = [
        pollfd(&reader.master, libc::POLLIN),
        pollfd(&reader.closed, libc::POLLIN),
        pollfd(shared.hurry.fd(), libc::POLLIN),
    ];
    if poll(&mut fds, Some(deadline)).is_err() {
        return Refill::Quiet;
    }
    if fds[1].revents != 0 {
        Refill::Closed
    } else if fds[2].revents != 0 {
        shared.hurry.take();
        Refill::Quiet
    } else if fds[0].revents & libc::POLLIN != 0 {
        Refill::Output
    } else {
        // Timed out, or hung up with nothing left to read.
        Refill::Quiet
    }
}

/// Tells the parser that the reads have ended, as the reader's thread
/// ends, by a panic too.
struct Ended<'a>(&'a Shared);

impl Drop for Ended<'_> {
    fn drop(&mut self) {
        lock(&self.0.state).ended = true;
        self.0.ready.notify_all();
    }
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    recover(state.lock())
}

/// A lock that a thread which panicked left: the state stays as it was.
fn recover<G>(result: Result<G, PoisonError<G>>) -> G {
    result.unwrap_or_else(PoisonError::into_inner)
}
