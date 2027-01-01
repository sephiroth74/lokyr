//! A program's output read ahead of its parse, as a terminal's parser takes
//! it.

use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use lokyr_pty::{Next, Options, Program, ReadAhead, Size, spawn};

/// The size of a batch, as a terminal's parser takes it.
const SIZE: usize = 64 * 1024;

fn sh(script: &str) -> Program {
    Program::command("/bin/sh", ["-c", script])
}

/// Runs `f` on a thread of its own, so that a test gives up rather than
/// hang.
fn within<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(f());
    });
    receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("it took more than ten seconds")
}

/// The batches until `needle` came, with deadlines that have passed, as a
/// parser that looks now and then takes them.
fn until(output: &mut ReadAhead, needle: &[u8]) -> Vec<u8> {
    let mut text = Vec::new();
    while !text.windows(needle.len()).any(|window| window == needle) {
        match output.next(Some(Instant::now())) {
            Next::Output(batch) => text.extend_from_slice(&batch),
            Next::TimedOut => std::thread::sleep(Duration::from_millis(5)),
            Next::End => panic!("the end, after {text:?}"),
        }
    }
    text
}

#[test]
fn what_is_read_ahead_comes_whole_and_in_order_in_large_batches() {
    // Through `cat`, which writes in blocks, where `seq` would write to a
    // terminal a line at a time.
    let pty = spawn(&Options::new(sh("seq 1 300000 | cat"), "xterm-256color")).unwrap();
    let mut output = pty.reader().unwrap().read_ahead(SIZE, || false).unwrap();
    let (bytes, batches) = within(move || {
        let (mut bytes, mut batches) = (Vec::new(), 0);
        loop {
            match output.next(None) {
                Next::Output(batch) => {
                    assert!(batch.len() <= SIZE);
                    bytes.extend_from_slice(&batch);
                    batches += 1;
                    // A parse, as the reader reads on.
                    std::thread::sleep(Duration::from_micros(200));
                }
                Next::End => return (bytes, batches),
                Next::TimedOut => unreachable!("no deadline"),
            }
        }
    });
    // macOS's terminal, whose queue fills between the carriage return that
    // it puts before a line feed and the line feed, puts the carriage
    // return again as it goes on, which a terminal shows alike.
    let text = String::from_utf8(bytes).unwrap().replace("\r\r\n", "\r\n");
    let expected: String = (1..=300_000).map(|n| format!("{n}\r\n")).collect();
    assert!(
        text == expected,
        "{} bytes, of {}",
        text.len(),
        expected.len()
    );
    // Each batch holds many reads of the terminal's queue, about a KiB
    // each on macOS.
    let average = text.len() / batches;
    assert!(average > 4096, "{batches} batches of {average} bytes");
}

#[test]
fn output_that_comes_a_little_at_a_time_comes_at_once() {
    let pty = spawn(&Options::new(
        sh("printf one; sleep 2; printf two; sleep 30"),
        "xterm-256color",
    ))
    .unwrap();
    let mut output = pty.reader().unwrap().read_ahead(SIZE, || false).unwrap();
    let first = within(move || match output.next(None) {
        Next::Output(batch) => batch.to_vec(),
        other => panic!("{other:?}"),
    });
    assert_eq!(first, b"one", "without waiting for what follows");
}

#[test]
fn a_wait_with_a_deadline_times_out() {
    let pty = spawn(&Options::new(sh("echo ready; sleep 30"), "xterm-256color")).unwrap();
    let mut output = pty.reader().unwrap().read_ahead(SIZE, || false).unwrap();
    within(move || {
        assert_eq!(until(&mut output, b"ready\r\n"), b"ready\r\n");
        let start = Instant::now();
        let next = output.next(Some(start + Duration::from_millis(200)));
        assert!(matches!(next, Next::TimedOut), "{next:?}");
        assert!(start.elapsed() >= Duration::from_millis(200));
    });
}

#[test]
fn dropping_the_terminal_ends_what_is_read_ahead() {
    // A program that ignores SIGHUP, and keeps the terminal open.
    let pty = spawn(&Options::new(
        sh("trap '' HUP; echo ready; sleep 30"),
        "xterm-256color",
    ))
    .unwrap();
    let mut output = pty.reader().unwrap().read_ahead(SIZE, || false).unwrap();
    until(&mut output, b"ready");
    let pid = pty.process_id();
    drop(pty);
    within(move || {
        loop {
            match output.next(None) {
                Next::Output(_) => {}
                Next::End => break,
                Next::TimedOut => unreachable!("no deadline"),
            }
        }
    });
    // SAFETY: ending a test's own child, which would outlive the test.
    unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
}

#[test]
fn a_waker_times_a_wait_out_once_of_no_output() {
    // A program that writes nothing until it is killed.
    let pty = spawn(&Options::new(sh("exec sleep 60"), "xterm-256color")).unwrap();
    let mut output = pty.reader().unwrap().read_ahead(SIZE, || false).unwrap();
    let waker = output.waker();
    let woken = within(move || {
        let (sender, receiver) = mpsc::channel::<()>();
        let waiting = std::thread::spawn(move || {
            // The wait that the waker cuts short, of no deadline.
            let timed_out = matches!(output.next(None), Next::TimedOut);
            let _ = sender.send(());
            // Once: the next wait, of a deadline that passed, finds
            // nothing either way, and tells no wake of its own.
            (timed_out, output)
        });
        // The wait may start after the wake, which it tells all the same.
        std::thread::sleep(Duration::from_millis(20));
        waker.wake();
        receiver.recv().unwrap();
        waiting.join().unwrap()
    });
    let (timed_out, mut output) = woken;
    assert!(timed_out);
    assert!(matches!(output.next(Some(Instant::now())), Next::TimedOut));
    drop(pty);
}

#[test]
fn what_is_pushed_comes_whole_and_in_order_then_its_end() {
    within(|| {
        let (mut output, pusher) = ReadAhead::pushed(16).unwrap();
        // Pushes join the batch that waits while it has room: 3 and 5
        // bytes in one, then 16 more across it and the next.
        assert!(pusher.push(b"abc"));
        assert!(pusher.push(b"defgh"));
        let mut text = Vec::new();
        let origin = output.origin();
        let Next::Output(batch) = output.next(None) else {
            panic!("no batch");
        };
        assert_eq!(&*batch, b"abcdefgh");
        // Whose program runs elsewhere.
        assert!(origin.may_be_elsewhere());
        drop(batch);
        let long: Vec<u8> = (0..40).map(|i| b'a' + i % 26).collect();
        assert!(pusher.push(&long));
        pusher.end();
        loop {
            match output.next(None) {
                Next::Output(batch) => {
                    assert!(batch.len() <= 16, "{}", batch.len());
                    text.extend_from_slice(&batch);
                }
                Next::End => break,
                Next::TimedOut => panic!("a wait of no deadline timed out"),
            }
        }
        assert_eq!(text, long);
        // Nothing goes once the output ended.
        assert!(!pusher.push(b"late"));
    });
}

#[test]
fn a_size_pushed_comes_between_the_bytes_before_and_after_it() {
    within(|| {
        let (mut output, pusher) = ReadAhead::pushed(16).unwrap();
        let size = |cols| Size {
            cols,
            rows: 24,
            width: 0,
            height: 0,
        };
        assert!(pusher.push(b"before"));
        // A size that no bytes followed gives way to the next.
        assert!(pusher.push_size(size(80)));
        assert!(pusher.push_size(size(90)));
        assert!(pusher.push(b"after"));
        assert!(pusher.push_size(size(100)));
        pusher.end();
        let mut batches = Vec::new();
        loop {
            match output.next(None) {
                Next::Output(batch) => batches.push((batch.size(), batch.to_vec())),
                Next::End => break,
                Next::TimedOut => panic!("a wait of no deadline timed out"),
            }
        }
        assert_eq!(
            batches,
            [
                (None, b"before".to_vec()),
                (Some(size(90)), b"after".to_vec()),
                (Some(size(100)), Vec::new()),
            ]
        );
        // Nothing goes once the output ended.
        assert!(!pusher.push_size(size(80)));
    });
}

#[test]
fn a_pusher_waits_for_the_parser_while_every_buffer_is_full() {
    within(|| {
        let (mut output, pusher) = ReadAhead::pushed(8).unwrap();
        // Far more than the buffers hold, from another thread, which waits
        // for the parser's batches to come back.
        let pushed: Vec<u8> = (0..1000_u32).map(|i| (i % 251) as u8).collect();
        let pushing = pushed.clone();
        let thread = std::thread::spawn(move || {
            for part in pushing.chunks(13) {
                assert!(pusher.push(part));
            }
        });
        let mut text = Vec::new();
        loop {
            match output.next(None) {
                Next::Output(batch) => text.extend_from_slice(&batch),
                Next::End => break,
                Next::TimedOut => panic!("a wait of no deadline timed out"),
            }
        }
        thread.join().unwrap();
        assert_eq!(text, pushed);
    });
}

#[test]
fn a_pusher_stops_once_the_parser_goes() {
    within(|| {
        let (output, pusher) = ReadAhead::pushed(4).unwrap();
        // The buffers full, the push waits, until the parser goes: a pause
        // lets it wait first, though it fails as well of a parser gone
        // before it.
        let thread = std::thread::spawn(move || pusher.push(&[0; 64]));
        std::thread::sleep(Duration::from_millis(20));
        drop(output);
        assert!(!thread.join().unwrap());
    });
}

/// A program that passes on what runs elsewhere, by turns, and how many
/// times the reader or the parser looked for it.
#[derive(Clone, Default)]
struct Relay {
    runs: Arc<AtomicBool>,
    looks: Arc<AtomicUsize>,
}

impl Relay {
    /// What looks for it.
    fn look(&self) -> impl Fn() -> bool + Send + Sync + 'static {
        let relay = self.clone();
        move || {
            let runs = relay.runs.load(Ordering::SeqCst);
            relay.looks.fetch_add(1, Ordering::SeqCst);
            runs
        }
    }

    fn set(&self, runs: bool) {
        self.runs.store(runs, Ordering::SeqCst);
    }

    /// Waits for `count` looks more, the last of which started after the
    /// call.
    fn wait_for_looks(&self, count: usize) {
        let from = self.looks.load(Ordering::SeqCst);
        while self.looks.load(Ordering::SeqCst) < from + count {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

/// Whether the output until `needle` may come from elsewhere, as its last
/// batch tells once it came.
fn elsewhere_at(output: &mut ReadAhead, needle: &[u8]) -> bool {
    let origin = output.origin();
    let mut text = Vec::new();
    loop {
        let Next::Output(batch) = output.next(None) else {
            panic!("no output, after {text:?}");
        };
        text.extend_from_slice(&batch);
        if text.windows(needle.len()).any(|window| window == needle) {
            return origin.may_be_elsewhere();
        }
    }
}

#[test]
fn what_a_relay_wrote_before_it_ended_is_told_of_it_until_it_is_all_read() {
    within(|| {
        let done = std::env::temp_dir().join(format!("lokyr-relay-{}", std::process::id()));
        let _ = std::fs::remove_file(&done);
        // A line typed has it write once more; the second tells when it is
        // written.
        let script = format!(
            "stty -echo; printf first; read line; printf last; : > '{}'; \
             while read line; do printf more; done",
            done.display()
        );
        let pty = spawn(&Options::new(sh(&script), "xterm-256color")).unwrap();
        let relay = Relay::default();
        relay.set(true);
        let mut output = pty
            .reader()
            .unwrap()
            .read_ahead(SIZE, relay.look())
            .unwrap();
        let mut typed = pty.writer().unwrap();
        // Of no batch, nothing tells.
        assert!(output.origin().may_be_elsewhere());
        assert!(elsewhere_at(&mut output, b"first"));
        typed.write_all(b"\n").unwrap();
        while !done.exists() {
            std::thread::sleep(Duration::from_millis(1));
        }
        // It ends right after it wrote, before any of it is parsed.
        relay.set(false);
        assert!(elsewhere_at(&mut output, b"last"));
        // What comes later is of the programs that are left, once the
        // terminal's queue was empty after a look that found it gone.
        loop {
            typed.write_all(b"\n").unwrap();
            if !elsewhere_at(&mut output, b"more") {
                break;
            }
        }
        std::fs::remove_file(done).unwrap();
    });
}

#[test]
fn a_relay_that_came_and_went_while_the_parser_was_behind_is_told() {
    within(|| {
        // Far more than the buffers hold, so that the reader waits for the
        // parser.
        let script = "head -c 3000000 /dev/zero | tr '\\0' a; printf end; sleep 30";
        let pty = spawn(&Options::new(sh(script), "xterm-256color")).unwrap();
        let relay = Relay::default();
        let mut output = pty
            .reader()
            .unwrap()
            .read_ahead(SIZE, relay.look())
            .unwrap();
        // The first batch is looked at before the relay comes.
        relay.wait_for_looks(1);
        relay.set(true);
        relay.wait_for_looks(2);
        relay.set(false);
        let origin = output.origin();
        let mut told = Vec::new();
        let mut text = Vec::new();
        while !text.ends_with(b"end") {
            let Next::Output(batch) = output.next(None) else {
                panic!("no output");
            };
            told.push(origin.may_be_elsewhere());
            text.extend_from_slice(&batch);
        }
        assert!(!told[0], "{told:?}");
        assert!(told.contains(&true), "{told:?}");
    });
}

#[test]
fn the_reader_looks_at_the_programs_once_output_comes_and_not_at_rest() {
    let pty = spawn(&Options::new(sh("echo ready; sleep 30"), "xterm-256color")).unwrap();
    let relay = Relay::default();
    // One that runs all along, as a session of `ssh` at rest.
    relay.set(true);
    let looks = Arc::clone(&relay.looks);
    let mut output = pty
        .reader()
        .unwrap()
        .read_ahead(SIZE, relay.look())
        .unwrap();
    within(move || until(&mut output, b"ready\r\n"));
    // Three after the line, and one more for each part that it came in
    // before its last.
    let counted = Arc::clone(&looks);
    within(move || {
        while counted.load(Ordering::SeqCst) < 3 {
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    std::thread::sleep(Duration::from_millis(400));
    let looks = looks.load(Ordering::SeqCst);
    assert!((3..=5).contains(&looks), "{looks} looks");
}

#[test]
fn a_relay_that_starts_after_the_output_is_found_before_it_writes() {
    within(|| {
        let script = "stty -echo; printf first; read line; printf named; sleep 30";
        let pty = spawn(&Options::new(sh(script), "xterm-256color")).unwrap();
        let relay = Relay::default();
        let looks = Arc::clone(&relay.looks);
        let (look, runs) = (relay.look(), Arc::clone(&relay.runs));
        // It starts as the first look, right after the output, found none.
        let mut output = pty
            .reader()
            .unwrap()
            .read_ahead(SIZE, move || {
                let found = look();
                if !found && looks.load(Ordering::SeqCst) == 1 {
                    runs.store(true, Ordering::SeqCst);
                }
                found
            })
            .unwrap();
        let mut typed = pty.writer().unwrap();
        while relay.looks.load(Ordering::SeqCst) < 3 {
            std::thread::sleep(Duration::from_millis(1));
        }
        // It writes and ends at once: no look finds it from there.
        relay.set(false);
        typed.write_all(b"\n").unwrap();
        assert!(elsewhere_at(&mut output, b"named"));
    });
}

#[test]
fn what_starts_in_a_relay_s_batch_is_the_relay_s_in_the_batch_that_ends_it() {
    within(|| {
        for goes_on in [true, false] {
            let script = "stty -echo; printf first; read line; printf last; sleep 30";
            let pty = spawn(&Options::new(sh(script), "xterm-256color")).unwrap();
            // The first look alone finds it.
            let looks = Arc::new(AtomicUsize::new(0));
            let looked = Arc::clone(&looks);
            let mut output = pty
                .reader()
                .unwrap()
                .read_ahead(SIZE, move || looked.fetch_add(1, Ordering::SeqCst) == 0)
                .unwrap();
            let mut typed = pty.writer().unwrap();
            let origin = output.origin();
            let Next::Output(batch) = output.next(None) else {
                panic!("no output");
            };
            assert_eq!(&*batch, b"first");
            // The second look starts once the first's find is noted.
            let looks_of = |count| {
                while looks.load(Ordering::SeqCst) < count {
                    std::thread::sleep(Duration::from_millis(1));
                }
            };
            looks_of(2);
            assert!(origin.may_be_elsewhere());
            if goes_on {
                batch.goes_on();
            } else {
                drop(batch);
            }
            // The third once the second, which found none, is.
            looks_of(3);
            typed.write_all(b"\n").unwrap();
            assert_eq!(elsewhere_at(&mut output, b"last"), goes_on);
        }
    });
}

#[test]
fn a_look_that_took_long_does_not_put_the_next_ones_off() {
    // A hundred times as long as the first look takes is more than the test
    // waits.
    within(|| {
        let pty = spawn(&Options::new(sh("echo ready; sleep 30"), "xterm-256color")).unwrap();
        let relay = Relay::default();
        let (look, looks) = (relay.look(), Arc::clone(&relay.looks));
        let _output = pty
            .reader()
            .unwrap()
            .read_ahead(SIZE, move || {
                if looks.load(Ordering::SeqCst) == 0 {
                    std::thread::sleep(Duration::from_millis(200));
                }
                look()
            })
            .unwrap();
        while relay.looks.load(Ordering::SeqCst) < 3 {
            std::thread::sleep(Duration::from_millis(1));
        }
    });
}
