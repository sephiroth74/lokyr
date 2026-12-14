//! A program's output read ahead of its parse, as a terminal's parser takes
//! it.

use std::sync::mpsc;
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
    let mut output = pty.reader().unwrap().read_ahead(SIZE).unwrap();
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
    let mut output = pty.reader().unwrap().read_ahead(SIZE).unwrap();
    let first = within(move || match output.next(None) {
        Next::Output(batch) => batch.to_vec(),
        other => panic!("{other:?}"),
    });
    assert_eq!(first, b"one", "without waiting for what follows");
}

#[test]
fn a_wait_with_a_deadline_times_out() {
    let pty = spawn(&Options::new(sh("echo ready; sleep 30"), "xterm-256color")).unwrap();
    let mut output = pty.reader().unwrap().read_ahead(SIZE).unwrap();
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
    let mut output = pty.reader().unwrap().read_ahead(SIZE).unwrap();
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
    let mut output = pty.reader().unwrap().read_ahead(SIZE).unwrap();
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
        let Next::Output(batch) = output.next(None) else {
            panic!("no batch");
        };
        assert_eq!(&*batch, b"abcdefgh");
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
