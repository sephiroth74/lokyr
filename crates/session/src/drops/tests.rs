//! A program that asks for the drags told of them and given what is
//! dropped, of a session whose program is the test itself.

use std::collections::BTreeMap;
use std::io::Write;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::sync::{Condvar, Mutex as StdMutex};
use std::time::Instant;

use lokyr_pty::Program as Command;
use lokyr_vt_core::terminal::DropAction;

use super::*;
use crate::{Options, Source};

/// How long a test waits for what comes at once.
pub(crate) const SOON: Duration = Duration::from_secs(20);

/// What the terminal wrote to its program, and whether the program reads
/// it.
#[derive(Default)]
struct Inbox {
    state: StdMutex<(Vec<u8>, bool)>,
    changed: Condvar,
}

/// The program's side of the terminal's writes, which wait while it reads
/// nothing.
struct Input(Arc<Inbox>);

impl Write for Input {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut state = self.0.state.lock().unwrap();
        while state.1 {
            state = self.0.changed.wait(state).unwrap();
        }
        state.0.extend_from_slice(bytes);
        self.0.changed.notify_all();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A message to the program: its keys, but `m`, whether more of it
/// follows, and its payload.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Message {
    keys: String,
    more: bool,
    payload: String,
}

/// A program of the test's, in a terminal of its own.
pub(crate) struct Program {
    pub(crate) session: Session,
    source: Source,
    inbox: Arc<Inbox>,
}

impl Program {
    /// One that asked for the drags as `ask` tells.
    pub(crate) fn that(ask: &str) -> Self {
        let inbox = Arc::new(Inbox::default());
        let options = Options::new(lokyr_pty::Options::new(
            Command::command("none", [""; 0]),
            "xterm-256color",
        ));
        let input = Input(Arc::clone(&inbox));
        let (session, source) = Session::of_source(&options, input, |_| {}, || {}).unwrap();
        let program = Self {
            session,
            source,
            inbox,
        };
        for fields in ask.split('|').filter(|fields| !fields.is_empty()) {
            program.say(fields);
        }
        program
    }

    /// One of this machine, as its id tells.
    fn of_here() -> Self {
        let machine = this_machine().map_or_else(
            // A Linux machine of no id, as a container: none that tells
            // one is this one.
            || "none".to_owned(),
            str::to_owned,
        );
        let program = Self::that(&format!("t=a|t=a:x=1;{machine}"));
        if this_machine().is_none() {
            program.session.drag(&drag(&names(&[FILES])));
            let over = &mut lock(&program.session.shared.drops.0).over;
            over.as_mut().unwrap().elsewhere = false;
        }
        program
    }

    /// Writes `fields` of OSC 72 to the terminal, which reads them before
    /// this returns.
    pub(crate) fn say(&self, fields: &str) {
        let slices = self.session.slices();
        assert!(
            self.source
                .push(format!("\x1b]72;{fields}\x1b\\").as_bytes())
        );
        let start = Instant::now();
        // The requests go to the drop's thread after the slice is counted,
        // under the drags' lock.
        while self.session.slices() == slices {
            assert!(start.elapsed() < SOON, "{fields} is never read");
            thread::yield_now();
        }
    }

    /// Stops reading what the terminal writes, or reads it again.
    fn stops_reading(&self, stops: bool) {
        self.inbox.state.lock().unwrap().1 = stops;
        self.inbox.changed.notify_all();
    }

    /// The next message, once it comes.
    fn hears(&self) -> Message {
        let start = Instant::now();
        let mut state = self.inbox.state.lock().unwrap();
        loop {
            let end = state.0.windows(2).position(|two| two == b"\x1b\\");
            if let Some(end) = end {
                let message: Vec<u8> = state.0.drain(..end + 2).collect();
                let message = String::from_utf8(message[..end].to_vec()).unwrap();
                let message = message.strip_prefix("\x1b]72;").expect("OSC 72 alone");
                let (keys, payload) = message.split_once(';').unwrap_or((message, ""));
                assert!(payload.len() <= 4096, "a chunk of {}", payload.len());
                return Message {
                    more: keys.ends_with(":m=1"),
                    keys: keys
                        .trim_end_matches(":m=1")
                        .trim_end_matches(":m=0")
                        .to_owned(),
                    payload: payload.to_owned(),
                };
            }
            let left = SOON.checked_sub(start.elapsed()).expect("no message comes");
            state = self.inbox.changed.wait_timeout(state, left).unwrap().0;
        }
    }

    /// The keys and the payload of the next message, whole.
    pub(crate) fn heard(&self) -> (String, String) {
        let Message {
            keys,
            more,
            payload,
        } = self.hears();
        assert!(!more, "{keys}");
        (keys, payload)
    }

    /// The keys of the answer that comes, and all its data.
    fn answer(&self) -> (String, Vec<u8>) {
        let first = self.hears();
        assert!(first.keys.starts_with("t=r:"), "{first:?}");
        let mut data = decoded(&first.payload);
        if first.payload.is_empty() {
            return (first.keys, data);
        }
        loop {
            let next = self.hears();
            assert_eq!(next.keys, first.keys);
            if next.payload.is_empty() {
                assert!(!next.more);
                return (next.keys, data);
            }
            data.extend(decoded(&next.payload));
        }
    }

    /// What comes of asking `fields`.
    fn asks(&self, fields: &str) -> (String, Vec<u8>) {
        self.say(fields);
        self.answer()
    }

    /// The error that comes of asking `fields`: its keys, but the kind, and
    /// its name.
    fn fails(&self, fields: &str) -> (String, String) {
        self.say(fields);
        let (keys, payload) = self.heard();
        let keys = keys.strip_prefix("t=R").expect("an error");
        let (name, text) = payload.split_once(':').unwrap();
        assert!(!text.is_empty());
        (keys.to_owned(), name.to_owned())
    }

    /// Drops `dropped` on it, which it takes as a copy, of `types`, and
    /// reads what it is told of it.
    fn takes(&self, types: &[&str], dropped: Dropped) {
        let types = names(types);
        let drag = Drag {
            files: !dropped.files.is_empty(),
            ..drag(&types)
        };
        assert_eq!(self.session.drag(&drag), Some(DropAction::Refuse));
        let mut heard = self.heard();
        assert!(heard.0.starts_with("t=m:x=3:y=4"), "{heard:?}");
        self.say("t=m:o=1");
        assert_eq!(self.session.drag(&drag), Some(DropAction::Copy));
        assert!(self.session.drop_on(&drag, dropped).unwrap());
        heard = self.heard();
        assert!(heard.0.starts_with("t=M:x=3:y=4"), "{heard:?}");
    }

    /// Whether the drop still goes on, looked at as the terminal reads
    /// something else.
    fn drop_goes_on(&self) -> bool {
        self.say("t=o:x=2");
        self.session.shared.drops.goes_on()
    }
}

pub(crate) fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

/// A drag of `types`, over the cell 3, 4.
fn drag(types: &[String]) -> Drag<'_> {
    Drag {
        cell: (3, 4),
        pixel: (30, 80),
        copies: true,
        moves: true,
        types,
        files: false,
    }
}

/// The bytes of base64, padded.
fn decoded(text: &str) -> Vec<u8> {
    const DIGITS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let (mut bits, mut count, mut data) = (0_u32, 0, Vec::new());
    for digit in text.trim_end_matches('=').bytes() {
        let value = DIGITS.iter().position(|&of| of == digit).expect("base64");
        bits = bits << 6 | value as u32;
        count += 6;
        if count >= 8 {
            count -= 8;
            data.push((bits >> count) as u8);
        }
    }
    data
}

/// A folder of the test's own.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("lokyr-drop-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    fs::canonicalize(folder).unwrap()
}

fn files(paths: &[&Path]) -> Dropped {
    Dropped {
        files: paths.iter().map(|path| path.to_path_buf()).collect(),
        data: Vec::new(),
    }
}

#[test]
fn a_drag_is_told_to_a_program_that_asked_as_it_comes_and_as_it_moves() {
    let program = Program::that("");
    let types = names(&["text/plain", "a b", "", "text/plain", "image/png"]);
    let mut over = drag(&types);
    assert!(!program.session.takes_drops());
    assert_eq!(program.session.drag(&over), None);
    program.say("t=a:i=4");
    assert!(program.session.takes_drops());
    // The types, those that read as types once each, at each of its places,
    // each told once.
    assert_eq!(program.session.drag(&over), Some(DropAction::Refuse));
    let told = |keys: &str, payload: &str| (keys.to_owned(), payload.to_owned());
    assert_eq!(
        program.heard(),
        told("t=m:x=3:y=4:X=30:Y=80:o=3:i=4", "text/plain image/png")
    );
    program.session.drag(&over);
    over.pixel = (31, 80);
    program.session.drag(&over);
    assert_eq!(
        program.heard(),
        told("t=m:x=3:y=4:X=31:Y=80:o=3:i=4", "text/plain image/png")
    );
    over.moves = false;
    program.session.drag(&over);
    assert_eq!(
        program.heard(),
        told("t=m:x=3:y=4:X=31:Y=80:o=1:i=4", "text/plain image/png")
    );
    // Other types.
    let html = names(&["text/html"]);
    over.types = &html;
    program.session.drag(&over);
    assert_eq!(
        program.heard(),
        told("t=m:x=3:y=4:X=31:Y=80:o=1:i=4", "text/html")
    );
    program.session.drag_left();
    assert_eq!(program.heard(), told("t=m:x=-1:y=-1:i=4", ""));
    // It left already; another comes anew.
    program.session.drag_left();
    program.session.drag(&over);
    assert_eq!(
        program.heard(),
        told("t=m:x=3:y=4:X=31:Y=80:o=1:i=4", "text/html")
    );
}

#[test]
fn a_program_that_reads_slowly_is_told_the_last_place_alone() {
    let program = Program::that("t=a");
    let types = names(&["text/plain"]);
    let mut over = drag(&types);
    program.session.drag(&over);
    program.heard();
    program.stops_reading(true);
    // The writer takes the first, and the second waits behind it.
    over.cell.0 = 10;
    program.session.drag(&over);
    let start = Instant::now();
    while !program.session.shared.queue.is_empty() {
        assert!(start.elapsed() < SOON);
        thread::yield_now();
    }
    for column in 11..20 {
        over.cell.0 = column;
        program.session.drag(&over);
    }
    program.stops_reading(false);
    assert!(program.heard().0.starts_with("t=m:x=10:"));
    assert!(program.heard().0.starts_with("t=m:x=11:"));
    // Its next look tells where it is.
    program.session.drag(&over);
    assert!(program.heard().0.starts_with("t=m:x=19:"));
    // Other types and a drop go behind what waits all the same.
    program.stops_reading(true);
    over.cell.0 = 20;
    program.session.drag(&over);
    let html = names(&["text/html"]);
    over.types = &html;
    over.cell.0 = 21;
    program.session.drag(&over);
    program.say("t=m:o=1");
    assert!(program.session.drop_on(&over, Dropped::default()).unwrap());
    program.stops_reading(false);
    assert!(program.heard().0.starts_with("t=m:x=20:"));
    let (keys, types) = program.heard();
    assert!(keys.starts_with("t=m:x=21:"), "{keys}");
    assert_eq!(types, "text/html");
    assert!(program.heard().0.starts_with("t=M:x=21:"));
}

#[test]
fn a_program_is_told_of_the_first_types_alone() {
    let program = Program::that("t=a");
    let types: Vec<String> = (0..MOST_TYPES + 6).map(|at| format!("a/{at}")).collect();
    program.session.drag(&drag(&types));
    assert_eq!(program.heard().1, types[..MOST_TYPES].join(" "));
}

#[test]
fn a_program_that_tells_no_machine_is_elsewhere_behind_one_that_passes_output_on() {
    let folder = folder("relay");
    // A shell of ssh's name: a copy signed anew, as macOS names a process
    // of its file, or a link, as Linux names it of what started it.
    let ssh = folder.join("ssh");
    if cfg!(target_os = "macos") {
        fs::copy("/bin/dash", &ssh).unwrap();
        let mut codesign = std::process::Command::new("/usr/bin/codesign");
        let signed = codesign.args(["-f", "-s", "-"]).arg(&ssh).output().unwrap();
        assert!(signed.status.success(), "{signed:?}");
    } else {
        symlink("/bin/dash", &ssh).unwrap();
    }
    let ask = "printf '\\033]72;t=a\\033\\\\'; read line";
    for (shell, elsewhere) in [(Path::new("/bin/dash"), false), (&ssh, true)] {
        let command = Command::command(shell, ["-c", ask]);
        let options = Options::new(lokyr_pty::Options::new(command, "xterm-256color"));
        let session = Session::spawn(&options, || {}).unwrap();
        let start = Instant::now();
        while !session.takes_drops() {
            assert!(start.elapsed() < SOON, "{shell:?} never asks");
            thread::sleep(Duration::from_millis(1));
        }
        let types = names(&[FILES]);
        session.drag(&drag(&types));
        let state = lock(&session.shared.drops.0);
        let over = state.over.as_ref().unwrap();
        assert_eq!(over.elsewhere, elsewhere, "{shell:?}");
    }
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_drag_is_refused_until_the_program_takes_it_as_its_source_lets_it() {
    let program = Program::that("t=a");
    let types = names(&["text/plain", "text/html"]);
    let mut over = drag(&types);
    let session = &program.session;
    assert_eq!(session.drag(&over), Some(DropAction::Refuse));
    assert_eq!(session.drop_types(), None);
    program.say("t=m:o=1;text/html image/png");
    assert_eq!(session.drag(&over), Some(DropAction::Copy));
    assert_eq!(session.drop_types(), Some(names(&["text/html"])));
    program.say("t=m:o=2");
    assert_eq!(session.drag(&over), Some(DropAction::Move));
    assert_eq!(session.drop_types(), Some(types.clone()));
    over.moves = false;
    assert_eq!(session.drag(&over), Some(DropAction::Refuse));
    program.say("t=m:o=1");
    assert_eq!(session.drag(&over), Some(DropAction::Copy));
    over.copies = false;
    assert_eq!(session.drag(&over), Some(DropAction::Refuse));
    program.say("t=m:o=0");
    assert_eq!(session.drop_types(), None);
    // Its answer to this drag is none to the next.
    program.say("t=m:o=1");
    session.drag_left();
    assert_eq!(session.drop_types(), None);
    over.copies = true;
    assert_eq!(session.drag(&over), Some(DropAction::Refuse));
    assert_eq!(session.drag(&over), Some(DropAction::Refuse));
}

#[test]
fn a_program_of_this_machine_is_given_the_paths_and_the_other_types() {
    let folder = folder("here");
    let odd = folder.join("a ~file?#%\u{e8}");
    fs::write(&odd, b"hello").unwrap();
    let program = Program::of_here();
    if this_machine().is_none() {
        program.heard();
        program.session.drag_left();
        program.heard();
        fs::remove_dir_all(folder).unwrap();
        return;
    }
    program.takes(
        &[FILES, "text/plain", "image/png"],
        Dropped {
            files: vec![odd.clone(), folder.clone()],
            data: vec![("text/plain".to_owned(), b"some text".to_vec())],
        },
    );
    let (keys, list) = program.asks("t=r:x=1");
    assert_eq!(keys, "t=r:x=1");
    let base = folder.to_str().unwrap();
    assert_eq!(
        String::from_utf8(list).unwrap(),
        format!("file://{base}/a%20~file%3F%23%25%C3%A8\r\nfile://{base}\r\n")
    );
    assert_eq!(
        program.asks("t=r:x=2"),
        ("t=r:x=2".to_owned(), b"some text".to_vec())
    );
    // One whose data did not come, and one that was not offered.
    let failed = |keys: &str, error: &str| (keys.to_owned(), error.to_owned());
    assert_eq!(program.fails("t=r:x=3"), failed(":x=3", "EIO"));
    assert_eq!(program.fails("t=r:x=4"), failed(":x=4", "ENOENT"));
    assert_eq!(program.fails("t=r:x=-1"), failed(":x=-1", "ENOENT"));
    // It may ask for the files' bytes all the same.
    assert_eq!(
        program.asks("t=r:x=1:y=1"),
        ("t=r:x=1:y=1".to_owned(), b"hello".to_vec())
    );
    // The end is told nothing, and nothing is given after it.
    program.say("t=r:o=1");
    assert_eq!(program.fails("t=r:x=1"), failed(":x=1", "EPERM"));
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_program_elsewhere_is_given_the_files_and_no_path() {
    let folder = folder("elsewhere");
    let top = folder.join("top");
    fs::create_dir_all(top.join("under")).unwrap();
    fs::write(top.join("b"), b"in b").unwrap();
    fs::write(top.join("under/c"), b"").unwrap();
    symlink("b", top.join("link")).unwrap();
    symlink("under", top.join("to a folder")).unwrap();
    symlink("nowhere", top.join("astray")).unwrap();
    // A named pipe is none of the entries.
    let pipe = top.join("pipe");
    let made = std::process::Command::new("mkfifo").arg(&pipe).status();
    assert!(made.unwrap().success());
    let alone = folder.join("alone \u{e8}");
    fs::write(&alone, b"alone").unwrap();
    // Its machine is none of ours; and one that tells none, as the test's
    // own, whose processes are not to be seen.
    for ask in ["t=a|t=a:x=1;1:00ff", "t=a|t=a:x=1;9:what", "t=a:i=6"] {
        let program = Program::that(ask);
        let told = names(&["text/plain", FILES, "image/png"]);
        let over = Drag {
            files: true,
            ..drag(&told)
        };
        program.session.drag(&over);
        let (_, offered) = program.heard();
        assert_eq!(offered, FILES, "the text may be their paths");
        program.say("t=m:o=1;text/uri-list text/plain");
        assert_eq!(program.session.drop_types(), Some(names(&[FILES])));
        let dropped = files(&[&alone, &top, &pipe, &folder.join("missing")]);
        assert!(program.session.drop_on(&over, dropped).unwrap());
        let (keys, offered) = program.heard();
        assert!(keys.starts_with("t=M:"), "{keys}");
        assert_eq!(offered, FILES);
        let client = if ask.contains("i=6") { ":i=6" } else { "" };
        let failed = |keys: &str, error: &str| (format!("{keys}{client}"), error.to_owned());
        // The list first.
        assert_eq!(program.fails("t=r:x=1:y=1"), failed(":x=1:y=1", "EINVAL"));
        let (keys, list) = program.asks("t=r:x=1");
        assert_eq!(keys, format!("t=r:x=1:X=1{client}"));
        let list = String::from_utf8(list).unwrap();
        assert_eq!(
            list,
            "file:///lokyr-dropped/1/alone%20%C3%A8\r\nfile:///lokyr-dropped/2/top\r\n\
             file:///lokyr-dropped/3/pipe\r\nfile:///lokyr-dropped/4/missing\r\n"
        );
        assert_eq!(
            program.asks("t=r:x=1:y=1"),
            (format!("t=r:x=1:y=1{client}"), b"alone".to_vec())
        );
        for (request, error) in [
            ("t=r:x=1:y=3", "EINVAL"),
            ("t=r:x=1:y=4", "ENOENT"),
            ("t=r:x=1:y=5", "ENOENT"),
            ("t=r:x=1:y=-1", "ENOENT"),
            ("t=r:x=2:y=1", "EINVAL"),
        ] {
            let keys = request.strip_prefix("t=r").unwrap();
            assert_eq!(program.fails(request), failed(keys, error), "{request}");
        }
        // The folder's entries, by their names' order, each asked of its
        // number, told where the keys of a request end.
        let (keys, list) = program.asks("t=r:x=1:y=2");
        assert_eq!(keys, format!("t=r:x=1:y=2:X=2{client}"));
        assert_eq!(list, b"astray\0b\0link\0to a folder\0under");
        for (entry, more, data) in [
            (1, ":X=1", &b"nowhere"[..]),
            (2, "", b"in b"),
            (3, ":X=1:T=1", b"b"),
            (4, ":X=1:T=2", b"under"),
            (5, ":X=3", b"c"),
        ] {
            assert_eq!(
                program.asks(&format!("t=r:Y=2:x={entry}")),
                (format!("t=r:x={entry}:Y=2{more}{client}"), data.to_vec()),
                "{entry}"
            );
        }
        // An empty file, of its end alone, in the folder under it.
        assert_eq!(
            program.asks("t=r:Y=3:x=1"),
            (format!("t=r:x=1:Y=3{client}"), Vec::new())
        );
        assert_eq!(program.fails("t=r:Y=2:x=6"), failed(":x=6:Y=2", "ENOENT"));
        assert_eq!(program.fails("t=r:Y=4:x=1"), failed(":x=1:Y=4", "EINVAL"));
        // Once it is closed, of no answer, it is no more, and the one under
        // it still is.
        program.say("t=r:Y=2");
        assert_eq!(program.fails("t=r:Y=2:x=1"), failed(":x=1:Y=2", "EINVAL"));
        assert_eq!(program.fails("t=r:Y=2"), failed(":Y=2", "EINVAL"));
        assert_eq!(program.asks("t=r:Y=3:x=1").1, b"");
    }
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_file_that_may_not_be_read_is_told_so() {
    let folder = folder("denied");
    let (file, closed) = (folder.join("file"), folder.join("closed"));
    fs::write(&file, b"secret").unwrap();
    fs::create_dir(&closed).unwrap();
    for path in [&file, &closed] {
        fs::set_permissions(path, fs::Permissions::from_mode(0o0)).unwrap();
    }
    // Root reads it all the same, as in a container.
    if fs::read(&file).is_err() {
        let program = Program::that("t=a|t=a:x=1;1:00ff");
        program.takes(&[FILES], files(&[&file, &closed, &file.join("under")]));
        program.asks("t=r:x=1");
        for (file, error) in [(1, "EPERM"), (2, "EPERM"), (3, "ENOENT")] {
            assert_eq!(
                program.fails(&format!("t=r:x=1:y={file}")),
                (format!(":x=1:y={file}"), error.to_owned())
            );
        }
    }
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o700)).unwrap();
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn urls_of_no_file_are_listed_as_they_came() {
    let program = Program::that("t=a|t=a:x=1;1:00ff");
    let url = b"https://lokyr.dev/\r\n".to_vec();
    program.takes(
        &[FILES, "text/plain"],
        Dropped {
            files: Vec::new(),
            data: vec![
                (FILES.to_owned(), url.clone()),
                ("text/plain".to_owned(), b"Lokyr".to_vec()),
            ],
        },
    );
    assert_eq!(program.asks("t=r:x=1"), ("t=r:x=1:X=1".to_owned(), url));
    assert_eq!(program.asks("t=r:x=2").1, b"Lokyr");
    assert_eq!(program.fails("t=r:x=1:y=1").1, "EUNKNOWN");
}

#[test]
fn a_large_file_comes_whole_and_the_requests_are_answered_in_their_order() {
    let folder = folder("large");
    let large = folder.join("large");
    let bytes: Vec<u8> = (0..BLOCK * 7 + 1).map(|at| (at / 251 + at) as u8).collect();
    fs::write(&large, &bytes).unwrap();
    let small = folder.join("small");
    fs::write(&small, b"small").unwrap();
    let program = Program::that("t=a|t=a:x=1;1:00ff");
    program.takes(&[FILES], files(&[&large, &small]));
    program.say("t=r:x=1");
    program.say("t=r:x=1:y=1");
    program.say("t=r:x=1:y=2");
    assert_eq!(program.answer().0, "t=r:x=1:X=1");
    let (keys, data) = program.answer();
    assert_eq!(keys, "t=r:x=1:y=1");
    assert!(data == bytes, "{} bytes", data.len());
    assert_eq!(
        program.answer(),
        ("t=r:x=1:y=2".to_owned(), b"small".to_vec())
    );
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_file_that_grows_as_it_is_read_comes_as_long_as_it_was() {
    let folder = folder("grows");
    let path = folder.join("log");
    let bytes = vec![7; BLOCK * 8 + 1];
    fs::write(&path, &bytes).unwrap();
    let program = Program::that("t=a|t=a:x=1;1:00ff");
    program.takes(&[FILES], files(&[&path]));
    program.asks("t=r:x=1");
    program.stops_reading(true);
    program.say("t=r:x=1:y=1");
    // Once its first bytes wait, its length is known, and its last are yet
    // to be read.
    let start = Instant::now();
    while program.session.shared.queue.is_empty() {
        assert!(start.elapsed() < SOON);
        thread::yield_now();
    }
    let mut log = fs::OpenOptions::new().append(true).open(&path).unwrap();
    log.write_all(&[8; BLOCK]).unwrap();
    program.stops_reading(false);
    let (_, data) = program.answer();
    assert!(data == bytes, "{} bytes", data.len());
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_folder_past_the_names_bound_is_refused_until_others_are_closed() {
    let folder = folder("names");
    let mut paths = Vec::new();
    for name in ["one", "two"] {
        let path = folder.join(name);
        fs::create_dir(&path).unwrap();
        // More than half the bound each.
        let entries = MOST_NAMES / (NAME + 100) / 2 + 1;
        for entry in 0..entries {
            fs::write(path.join(format!("{entry:0100}")), b"").unwrap();
        }
        paths.push(path);
    }
    let program = Program::that("t=a|t=a:x=1;1:00ff");
    program.takes(&[FILES], files(&[&paths[0], &paths[1]]));
    program.asks("t=r:x=1");
    assert_eq!(program.asks("t=r:x=1:y=1").0, "t=r:x=1:y=1:X=2");
    assert_eq!(program.fails("t=r:x=1:y=2").1, "ENOMEM");
    program.say("t=r:Y=2");
    assert_eq!(program.asks("t=r:x=1:y=2").0, "t=r:x=1:y=2:X=3");
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn nothing_is_given_before_a_drop_nor_past_the_most_requests() {
    let folder = folder("bounds");
    let large = folder.join("large");
    fs::write(&large, vec![7; BLOCK * 8]).unwrap();
    let program = Program::that("t=a|t=a:x=1;1:00ff");
    let failed = |keys: &str, error: &str| (keys.to_owned(), error.to_owned());
    assert_eq!(program.fails("t=r:x=1"), failed(":x=1", "EPERM"));
    let types = names(&[FILES]);
    program.session.drag(&drag(&types));
    program.heard();
    assert_eq!(program.fails("t=r:x=1"), failed(":x=1", "EPERM"));
    program.session.drag_left();
    program.heard();
    program.takes(&[FILES], files(&[&large]));
    program.asks("t=r:x=1");
    // The first waits for the program to read; the most wait with it.
    program.stops_reading(true);
    for _ in 0..MOST_DROP_REQUESTS {
        program.say("t=r:x=1:y=1");
    }
    assert!(program.drop_goes_on());
    program.say("t=r:x=1:y=1");
    assert!(!program.drop_goes_on());
    program.stops_reading(false);
    // What waited of the file, then the refusal, and no more of either.
    let refused = loop {
        let message = program.hears();
        if message.keys.starts_with("t=R") {
            break message;
        }
    };
    assert_eq!(refused.keys, "t=R:x=1:y=1");
    assert!(refused.payload.starts_with("EMFILE:"));
    assert_eq!(program.fails("t=r:x=1").1, "EPERM");
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn requests_that_come_at_once_past_the_most_end_the_drop() {
    let program = Program::that("t=a|t=a:x=1;1:00ff");
    program.takes(&[FILES], Dropped::default());
    let many = "\x1b]72;t=r:Y=9\x1b\\".repeat(MOST_DROP_REQUESTS * 2);
    assert!(program.source.push(many.as_bytes()));
    let mut errors: BTreeMap<String, usize> = BTreeMap::new();
    while !errors.contains_key("EMFILE") {
        let (_, payload) = program.heard();
        let name = payload.split(':').next().unwrap().to_owned();
        *errors.entry(name).or_default() += 1;
    }
    assert!(!program.drop_goes_on());
}

#[test]
fn a_drop_ends_as_its_program_goes_and_as_the_session_ends() {
    let folder = folder("ends");
    let large = folder.join("large");
    fs::write(&large, vec![7; BLOCK * 8]).unwrap();
    type End = fn(&Program);
    let ends: [(&str, End); 6] = [
        ("its end", |program| program.say("t=r:o=1")),
        ("no more drags", |program| program.say("t=A")),
        ("another program's ask", |program| {
            let ask = b"\x1b]72;t=A\x1b\\\x1b]72;t=a\x1b\\";
            assert!(program.source.push(ask));
            program.say("t=o:x=2");
        }),
        ("its command's end", |program| {
            assert!(program.source.push(b"\x1b]133;D\x07"));
            program.say("t=o:x=2");
        }),
        ("a reset", |program| {
            assert!(program.source.push(b"\x1bc"));
            program.say("t=o:x=2");
        }),
        ("its leave", |program| {
            program.session.forget_drops();
            // At once, before it writes anything more.
            assert!(!program.session.shared.drops.goes_on());
        }),
    ];
    for (name, end) in ends {
        let program = Program::that("t=a|t=a:x=1;1:00ff");
        assert!(program.source.push(b"\x1b]133;C\x07"));
        program.say("t=a");
        program.takes(&[FILES], files(&[&large]));
        program.asks("t=r:x=1");
        program.stops_reading(true);
        program.say("t=r:x=1:y=1");
        assert!(program.drop_goes_on(), "{name}");
        // Its thread, which waits for the program to read, holds the
        // session's state until it ends.
        let shared = Arc::downgrade(&program.session.shared);
        end(&program);
        assert!(!program.drop_goes_on(), "{name}");
        program.stops_reading(false);
        drop(program);
        let start = Instant::now();
        while shared.strong_count() > 0 {
            assert!(start.elapsed() < SOON, "{name}: a thread goes on");
            thread::sleep(Duration::from_millis(1));
        }
    }
    // The session's own end, of a thread that waits for a request.
    let program = Program::that("t=a|t=a:x=1;1:00ff");
    program.takes(&[FILES], files(&[&large]));
    let shared = Arc::downgrade(&program.session.shared);
    drop(program);
    let start = Instant::now();
    while shared.strong_count() > 0 {
        assert!(start.elapsed() < SOON, "a thread goes on");
        thread::sleep(Duration::from_millis(1));
    }
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn another_drag_cuts_no_drop_that_is_read_and_ends_one_left() {
    let folder = folder("another");
    let large = folder.join("large");
    let bytes = vec![7; BLOCK * 8];
    fs::write(&large, &bytes).unwrap();
    let program = Program::that("t=a|t=a:x=1;1:00ff");
    program.takes(&[FILES], files(&[&large]));
    program.asks("t=r:x=1");
    program.stops_reading(true);
    program.say("t=r:x=1:y=1");
    let types = names(&["text/plain"]);
    let over = drag(&types);
    let progress = {
        let state = lock(&program.session.shared.drops.0);
        Arc::clone(&state.open.as_ref().unwrap().progress)
    };
    let asked = *lock(&progress.last);
    // Refused, and the program is told nothing of it.
    assert_eq!(program.session.drag(&over), Some(DropAction::Refuse));
    assert_eq!(program.session.drop_types(), None);
    assert!(!program.session.drop_on(&over, Dropped::default()).unwrap());
    program.session.drag_left();
    program.stops_reading(false);
    assert!(program.answer().1 == bytes);
    // All is answered, once its thread counts it.
    let answered = || {
        let start = Instant::now();
        while progress.waiting.load(Ordering::Acquire) > 0 {
            assert!(start.elapsed() < SOON);
            thread::yield_now();
        }
    };
    answered();
    assert!(*lock(&progress.last) > asked);
    // Between two requests the program still reads it, however long this
    // test waits for its turn, and asks on.
    *lock(&progress.last) = Instant::now() + SOON * 100;
    assert_eq!(program.session.drag(&over), Some(DropAction::Refuse));
    program.session.drag_left();
    assert!(program.asks("t=r:x=1:y=1").1 == bytes);
    // Long after, it left the drop without its end.
    answered();
    *lock(&progress.last) = Instant::now().checked_sub(STILL_READ).unwrap();
    assert_eq!(program.session.drag(&over), Some(DropAction::Refuse));
    assert_eq!(program.heard().1, "text/plain");
    assert_eq!(program.fails("t=r:x=1:y=1").1, "EPERM");
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_drag_after_a_drop_that_ended_is_told_at_once() {
    let folder = folder("after");
    let file = folder.join("file");
    fs::write(&file, b"dropped").unwrap();
    let program = Program::that("t=a|t=a:x=1;1:00ff");
    program.takes(&[FILES], files(&[&file]));
    let types = names(&["text/plain"]);
    // Before the program asks for anything, another drag waits.
    program.session.drag(&drag(&types));
    assert!(program.drop_goes_on());
    program.asks("t=r:x=1");
    program.say("t=r:o=1");
    program.session.drag(&drag(&types));
    assert_eq!(program.heard().1, "text/plain");
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_program_that_asked_for_no_drags_is_given_no_drop() {
    let program = Program::that("");
    let types = names(&["text/plain"]);
    let over = drag(&types);
    assert!(!program.session.drop_on(&over, Dropped::default()).unwrap());
    program.say("t=a");
    // Nor one that no drag came before.
    assert!(!program.session.drop_on(&over, Dropped::default()).unwrap());
    program.session.drag_left();
    program.say("t=q");
    assert!(program.session.shared.queue.is_empty());
}

#[test]
fn a_program_in_front_is_of_this_machine_unless_it_reaches_another() {
    let line = r"printf '\033]72;t=a\033\\asked'; exec sleep 30";
    let options = Options::new(lokyr_pty::Options::new(
        Command::command("/bin/sh", ["-c", line]),
        "xterm-256color",
    ));
    let session = Session::spawn(&options, || {}).unwrap();
    let start = Instant::now();
    while !session.takes_drops() {
        assert!(start.elapsed() < SOON);
        thread::sleep(Duration::from_millis(5));
    }
    let mut target = session.target().unwrap();
    assert!(!session.elsewhere(&target));
    // What it tells of itself holds over what is seen.
    target.machine = Some("1:00ff".to_owned());
    assert!(session.elsewhere(&target));
    target.machine = this_machine().map(str::to_owned);
    assert!(!session.elsewhere(&target));
}

#[test]
fn a_machine_is_told_as_the_protocol_hashes_it() {
    assert_eq!(
        machine_of("00000000-1111-2222-3333-444444444444"),
        "1:b365d01e85de942ca9379c3f167fc7de63b9651fab674933cd68fc1a3fd9b993"
    );
}
