//! A program that drags out of its terminal: told of the user's drag, its
//! offer taken, its data gathered, its files refused of another machine.

use std::sync::mpsc;
use std::thread;

use lokyr_pty::Program as Command;

use super::*;
use crate::drops::tests::{Program, SOON, names};
use crate::{Options, Session};

/// What the program asks of its drag, once there is something.
fn asks(session: &Session) -> Vec<DragAsk> {
    let start = Instant::now();
    while !session.has_drag_asks() {
        assert!(start.elapsed() < SOON, "it asks for nothing");
        thread::yield_now();
    }
    session.take_drag_asks()
}

/// The drag that the program asks to start, alone.
fn start(session: &Session) -> DragOut {
    let mut asks = asks(session);
    match asks.pop() {
        Some(DragAsk::Start(out)) if asks.is_empty() => *out,
        other => panic!("no drag alone: {asks:?} {other:?}"),
    }
}

/// A program of the test's that offers `types`, sent after them what
/// `ahead` holds, a message between bars, and asks for its drag to start.
fn asked(types: &str, ahead: &str) -> Program {
    let program = Program::that("t=o:x=1");
    assert!(program.session.pull_drag((3, 4), (30, 80)));
    assert_eq!(program.heard().0, "t=o:x=3:y=4:X=30:Y=80");
    program.say(&format!("t=o:o=3;{types}"));
    for fields in ahead.split('|').filter(|fields| !fields.is_empty()) {
        program.say(fields);
    }
    program.say("t=P:x=-1");
    program
}

/// What a thread that waits for `data` for as long as it takes has of it.
fn waits(data: &DragData) -> mpsc::Receiver<Option<Vec<u8>>> {
    let (had, has) = mpsc::channel();
    let data = data.clone();
    thread::spawn(move || had.send(data.read_within(Duration::from_secs(3600))));
    // It waits already, most times, as what comes is to wake it.
    thread::sleep(Duration::from_millis(5));
    has
}

/// The error's name that the program is told of its drag.
fn refused(program: &Program) -> String {
    let (keys, text) = program.heard();
    assert_eq!(keys, "t=E:y=0");
    text.split_once(':').unwrap().0.to_owned()
}

fn told(keys: &str, payload: &str) -> (String, String) {
    (keys.to_owned(), payload.to_owned())
}

/// An offer of `types`, each with what is sent of it ahead.
fn offer(types: &[(&str, Option<&str>)]) -> DragOffer {
    DragOffer {
        copies: true,
        types: types
            .iter()
            .map(|&(name, data)| (name.to_owned(), data.map(|data| data.as_bytes().to_vec())))
            .collect(),
        ..DragOffer::default()
    }
}

#[test]
fn a_program_that_offers_nothing_is_told_of_no_drag() {
    let program = Program::that("");
    assert!(!program.session.offers_drags());
    assert!(!program.session.pull_drag((0, 0), (0, 0)));
    program.say("t=o:x=1:i=6");
    assert!(program.session.offers_drags());
    assert!(program.session.pull_drag((1, 2), (10, 40)));
    assert_eq!(program.heard(), told("t=o:x=1:y=2:X=10:Y=40:i=6", ""));
    program.say("t=o:x=2");
    assert!(!program.session.offers_drags());
    assert!(!program.session.has_drag_asks());
}

#[test]
fn a_drag_starts_and_ends_as_the_program_is_told() {
    let program = asked("text/plain", "t=p:x=0;aGk=|t=p:x=0");
    let out = start(&program.session);
    assert!(out.copies && out.moves);
    assert_eq!(out.data.len(), 1);
    assert_eq!(out.data[0].0, "text/plain");
    assert_eq!(out.data[0].1.read(), Some(b"hi".to_vec()));
    assert!(program.session.start_drag());
    assert!(!program.session.start_drag());
    assert_eq!(program.heard(), told("t=E", "OK"));
    program.say("t=P:x=2");
    assert!(matches!(asks(&program.session)[..], [DragAsk::Show(2)]));
    program.session.end_drag(true, Some(DropAction::Copy));
    assert_eq!(program.heard(), told("t=e:x=3", ""));
    assert_eq!(program.heard(), told("t=e:x=4:y=0:o=1", ""));
    // Told once, and the data is still there for what was dropped.
    program.session.end_drag(true, None);
    assert_eq!(out.data[0].1.read(), Some(b"hi".to_vec()));
    // Another, that nothing takes.
    assert!(program.session.pull_drag((0, 0), (0, 0)));
    assert_eq!(program.heard().0, "t=o:x=0:y=0:X=0:Y=0");
    program.say("t=o:o=1;a/b");
    program.say("t=P:x=-1");
    start(&program.session);
    assert!(program.session.start_drag());
    assert_eq!(program.heard(), told("t=E", "OK"));
    assert_eq!(program.heard(), told("t=e:x=5:y=0", ""));
    program.session.end_drag(false, None);
    assert_eq!(program.heard(), told("t=e:x=4:y=1", ""));
}

#[test]
fn the_data_that_was_not_sent_ahead_is_asked_for_a_type_at_a_time() {
    let program = asked("a/b text/plain c/d e/f", "t=p:x=1;aGk=|t=p:x=1");
    let out = start(&program.session);
    let names: Vec<_> = out.data.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["a/b", "text/plain", "c/d", "e/f"]);
    assert!(program.session.start_drag());
    assert_eq!(program.heard(), told("t=E", "OK"));
    assert_eq!(program.heard(), told("t=e:x=5:y=0", ""));
    // One that waits for it has it as it comes whole.
    let first = waits(&out.data[0].1);
    program.say("t=e:y=0:m=1;YWJj");
    program.say("t=e:y=0:m=0;ZGVm");
    program.say("t=e:y=0");
    assert_eq!(first.recv_timeout(SOON), Ok(Some(b"abcdef".to_vec())));
    // One that the program has not is none, and the next is asked for.
    assert_eq!(program.heard(), told("t=e:x=5:y=2", ""));
    program.say("t=E:y=2;EIO");
    assert_eq!(program.heard(), told("t=e:x=5:y=3", ""));
    assert_eq!(waits(&out.data[2].1).recv_timeout(SOON), Ok(None));
    // What comes after the drag's end is of no use to it.
    let last = waits(&out.data[3].1);
    program.session.end_drag(true, None);
    assert_eq!(last.recv_timeout(SOON), Ok(None));
    assert_eq!(program.heard(), told("t=e:x=3", ""));
    assert_eq!(program.heard(), told("t=e:x=4:y=0", ""));
}

#[test]
fn a_program_that_sends_nothing_is_waited_for_once() {
    let program = asked("a/b c/d", "");
    let out = start(&program.session);
    assert!(program.session.start_drag());
    assert_eq!(out.data[0].1.read_within(Duration::from_millis(1)), None);
    // Of the others too, with no wait.
    assert_eq!(out.data[1].1.read_within(Duration::MAX / 4), None);
}

#[test]
fn a_program_gives_its_drag_up() {
    // Before the owner looked at it.
    let program = asked("a/b", "");
    program.say("t=E:y=-1");
    program.say("t=q");
    assert!(matches!(asks(&program.session)[..], [DragAsk::Cancel]));
    assert!(!program.session.start_drag());
    // As it goes on; its end is not told.
    let program = asked("a/b", "");
    let out = start(&program.session);
    assert!(program.session.start_drag());
    program.say("t=E:y=-1");
    assert!(matches!(asks(&program.session)[..], [DragAsk::Cancel]));
    assert_eq!(waits(&out.data[0].1).recv_timeout(SOON), Ok(None));
    program.session.end_drag(true, None);
    program.session.refuse_drag("EIO", "no");
    program.say("t=q");
    assert_eq!(program.heard(), told("t=E", "OK"));
    assert_eq!(program.heard(), told("t=e:x=5:y=0", ""));
    program.say("t=o:o=1;a/b");
    assert_eq!(refused(&program), "EPERM", "and nothing before it");
    // As it leaves the terminal's foreground.
    let program = asked("a/b", "");
    start(&program.session);
    assert!(program.session.start_drag());
    let woken = &program.session.shared.told_woken;
    woken.store(false, Ordering::Release);
    program.session.forget_drops();
    assert!(woken.load(Ordering::Acquire));
    assert!(matches!(
        program.session.take_drag_asks()[..],
        [DragAsk::Cancel]
    ));
    assert!(!program.session.offers_drags());
    // As its terminal closes.
    let program = asked("a/b", "");
    let out = start(&program.session);
    assert!(program.session.start_drag());
    let last = waits(&out.data[0].1);
    drop(program);
    assert_eq!(last.recv_timeout(SOON), Ok(None));
}

#[test]
fn a_program_shows_the_last_picture_that_it_asks_for() {
    let program = asked("a/b", "");
    start(&program.session);
    program.say("t=P:x=1");
    program.say("t=P:x=2");
    // Read by the terminal before it takes what it asks for.
    program.say("t=q");
    assert!(matches!(asks(&program.session)[..], [DragAsk::Show(2)]));
}

#[test]
fn a_drag_that_the_owner_does_not_start_is_refused() {
    let program = asked("a/b", "");
    let out = start(&program.session);
    program.session.refuse_drag("EPERM", "no");
    assert_eq!(program.heard(), told("t=E:y=0", "EPERM:no"));
    assert!(!program.session.start_drag());
    assert_eq!(waits(&out.data[0].1).recv_timeout(SOON), Ok(None));
    // One that the user let go of before.
    assert!(program.session.pull_drag((0, 0), (0, 0)));
    program.heard();
    program.session.let_drag_go();
    program.say("t=o:o=1;a/b");
    assert_eq!(refused(&program), "EPERM");
    assert!(!program.session.has_drag_asks());
}

#[test]
fn a_program_that_may_run_elsewhere_drags_no_files() {
    // A source's program is of no foreground here.
    let list = "t=p:x=0;ZmlsZTovLy9ldGMvaG9zdHMNCg==|t=p:x=0";
    let program = asked("text/uri-list text/plain", list);
    assert_eq!(refused(&program), "EPERM");
    assert!(!program.session.has_drag_asks());
    assert!(!program.session.start_drag());
    // Its links and its text go.
    let list = "t=p:x=0;aHR0cHM6Ly94Lnkv|t=p:x=0";
    let program = asked("text/uri-list text/plain", list);
    let out = start(&program.session);
    assert_eq!(out.links, ["https://x.y/"]);
    assert_eq!(out.data.len(), 1);
}

#[test]
fn a_list_of_files_tells_those_of_this_machine_and_the_pages() {
    let list = format!(
        "file:///a%20b\r\nfile://LOCALHOST/c\r\nfile://{}/d\r\n\
         HTTPS://x.y/z\r\nhttp://x.y/\r\njavascript:e\r\n",
        lokyr_pty::host_name().to_uppercase()
    );
    let of = offer(&[("Text/URI-List", Some(&list)), ("a/b", Some("c"))]);
    let (out, going) = taken(of, 3, || true).unwrap();
    assert_eq!(
        out.files,
        ["/a b", "/c", "/d"].map(PathBuf::from).to_vec(),
        "{list}"
    );
    assert_eq!(out.links, ["HTTPS://x.y/z", "http://x.y/"]);
    assert_eq!(out.data.len(), 1);
    assert_eq!((going.client, going.sent), (3, list.len() + 1));
    assert!(going.wanted.is_empty());
    assert!(out.copies && !out.moves);
}

#[test]
fn a_file_s_host_is_this_machine_of_its_name_with_its_domain_or_without() {
    for host in ["", "LocalHost", "Mac.local", "mac", "MAC.LOCAL"] {
        assert!(is_here(host, "mac.local"), "{host:?}");
    }
    for host in ["local", "mac.", "mac.lan", "elsewhere"] {
        assert!(!is_here(host, "mac.local"), "{host:?}");
    }
    // Of a system that tells no name.
    assert!(!is_here("mac", ""));
}

#[test]
fn an_offer_that_cannot_be_dragged_is_refused() {
    let error = |types: &[(&str, Option<&str>)], here: bool| {
        taken(offer(types), 0, || here).map(|_| ()).unwrap_err().0
    };
    // Of a list to ask for later, of nothing, of another machine.
    assert_eq!(error(&[(FILES, None)], true), "EINVAL");
    assert_eq!(error(&[("a/b", Some("c")), (FILES, None)], true), "EINVAL");
    assert_eq!(error(&[(FILES, Some("#\r\nmailto:a@b"))], true), "EINVAL");
    let other = Some("file://elsewhere.invalid/a");
    assert_eq!(error(&[(FILES, other)], true), "EPERM");
    assert_eq!(error(&[(FILES, Some("file:///a"))], false), "EPERM");
    // Of too many files, and of as many as there may be.
    let many = "file:///a\n".repeat(MOST_FILES + 1);
    assert_eq!(error(&[(FILES, Some(&many))], true), "EFBIG");
    let links = "http://a\n".repeat(MOST_FILES + 1);
    assert_eq!(error(&[(FILES, Some(&links))], true), "EFBIG");
    let most = "file:///a\n".repeat(MOST_FILES);
    let (out, _) = taken(offer(&[(FILES, Some(&most))]), 0, || true).unwrap();
    assert_eq!(out.files.len(), MOST_FILES);
}

#[test]
fn a_type_that_is_told_twice_is_dragged_once() {
    let of = offer(&[("a/b", None), ("A/B", None), ("c/d", None)]);
    let (out, going) = taken(of, 0, || true).unwrap();
    let kept: Vec<_> = out.data.iter().map(|(name, _)| name.clone()).collect();
    assert_eq!(kept, names(&["a/b", "c/d"]));
    // By its place among the program's.
    assert_eq!(going.wanted, [0, 2]);
}

/// A program of this machine that drags `list`, in base64, as the user
/// drags from its first cell: it tells `machine`, and takes the title
/// `answered` once the terminal answers its offer.
fn of_a_shell(machine: &str, list: &str) -> Session {
    let script = format!(
        "stty raw -echo; printf '\\033]72;t=o:x=1;{machine}\\033\\\\'; \
         dd bs=1 count=26 >/dev/null 2>&1; \
         printf '\\033]72;t=o:o=1;text/uri-list\\033\\\\\\033]72;t=p:x=0;{list}\\033\\\\'; \
         printf '\\033]72;t=P:x=-1\\033\\\\'; dd bs=1 count=1 >/dev/null 2>&1; \
         printf '\\033]2;answered\\007'; exec sleep 100"
    );
    let options = Options::new(lokyr_pty::Options::new(
        Command::command("/bin/sh", ["-c", &script]),
        "xterm-256color",
    ));
    let session = Session::spawn(&options, || {}).unwrap();
    let start = Instant::now();
    while !session.offers_drags() {
        assert!(start.elapsed() < SOON, "it offers nothing");
        thread::sleep(Duration::from_millis(1));
    }
    session
}

#[test]
fn a_program_of_this_machine_drags_its_files() {
    let hosts = "ZmlsZTovLy9ldGMvaG9zdHM=";
    let machine = this_machine().unwrap_or_default();
    let session = of_a_shell(machine, hosts);
    assert!(session.pull_drag((0, 0), (0, 0)));
    assert_eq!(start(&session).files, [PathBuf::from("/etc/hosts")]);
    // One that tells another machine's id drags none, though the terminal
    // finds nothing of it.
    let session = of_a_shell("1:elsewhere", hosts);
    assert!(session.pull_drag((0, 0), (0, 0)));
    let start = Instant::now();
    while session.lock().title() != "answered" {
        assert!(start.elapsed() < SOON, "it is not refused");
        thread::sleep(Duration::from_millis(1));
    }
    assert!(!session.has_drag_asks());
}
