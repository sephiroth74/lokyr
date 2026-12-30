use std::sync::atomic::AtomicUsize;
use std::sync::mpsc;

use lokyr_pty::Program;
use lokyr_vt_core::input::{Key, KeyAction, ModifierKey, Mods};

use super::*;
use crate::queue::REPLY_BYTES;

fn options(program: &str, args: &[&str]) -> Options {
    Options::new(lokyr_pty::Options::new(
        Program::command(program, args.iter().copied()),
        "xterm-256color",
    ))
}

fn sh(script: &str) -> Options {
    options("/bin/sh", &["-c", script])
}

/// Waits, ten seconds at most, until `done` holds of the terminal.
fn wait_for(session: &Session, what: &str, done: impl Fn(&Terminal) -> bool) {
    let start = Instant::now();
    while !done(&session.lock()) {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "{what} never came"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

/// Whether the screen shows `text` in one of its rows.
fn shows(terminal: &Terminal, text: &str) -> bool {
    (0..terminal.rows()).any(|y| terminal.row_text(y).contains(text))
}

/// The rows that a snapshot of now copied, or none while it is held.
fn copied(session: &Session, snapshot: &mut Snapshot) -> Option<usize> {
    session
        .snapshot(snapshot, Instant::now())
        .map(|copied| copied.rows)
}

#[test]
fn under_a_flood_another_thread_takes_the_lock_between_slices() {
    let session = Session::spawn(&options("yes", &[]), || {}).unwrap();
    wait_for(&session, "the flood", |terminal| shows(terminal, "y"));
    let start = session.slices();
    let mut most = 0;
    for _ in 0..500 {
        // Counted from the moment this thread has its place.
        let mut before = 0;
        let terminal = session
            .shared
            .terminal
            .lock_after(|| before = session.slices());
        let after = session.slices();
        drop(terminal);
        most = most.max(after - before);
        // As a renderer would, now and then.
        thread::sleep(Duration::from_micros(200));
    }
    // At most the slice under way went first.
    assert!(most <= 1, "waited {most} slices");
    assert!(session.slices() - start > 10, "the flood went on");
}

#[test]
fn the_program_gets_the_reply_to_its_query() {
    // In raw mode, the reply comes without a newline; ESC shows as E.
    let script = r#"stty raw -echo; printf '\033[c'; reply=$(dd bs=1 count=11 2>/dev/null); stty sane; printf 'reply:%s\n' "$reply" | tr '\033' E"#;
    let session = Session::spawn(&sh(script), || {}).unwrap();
    wait_for(&session, "the reply", |terminal| {
        shows(terminal, "reply:E[?62;4;22c")
    });
}

/// A PNG of `width` by `height` pixels, as far as its header tells.
fn png(width: u32, height: u32) -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    png.extend(width.to_be_bytes());
    png.extend(height.to_be_bytes());
    png.extend([8, 6, 0, 0, 0, 0, 0, 0, 0]);
    png
}

/// A script that shows the image of the file `$1`, transmitted by it as
/// `keys` tell, then the text `after`, and prints the terminal's reply on
/// the row below, ESC as E.
fn shows_a_file(keys: &str) -> String {
    format!(
        r#"stty -icanon -echo min 1 time 2
name=$(printf %s "$1" | base64 | tr -d '\n')
printf '\033_Ga=T,i=1,{keys};%s\033\\after' "$name"
reply=$(dd bs=200 count=1 2>/dev/null | tr '\033' E)
printf '\r\n%s\r\n' "$reply""#
    )
}

#[test]
fn a_program_s_image_is_read_from_the_file_that_it_names_before_what_follows() {
    let folder = std::env::temp_dir().join(format!("lokyr-image-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let image = folder.join("image.png");
    let pixels = folder.join("tty-graphics-protocol-pixels");
    std::fs::write(&image, png(16, 16)).unwrap();
    std::fs::write(&pixels, [9; 8 * 16 * 3]).unwrap();
    for (keys, path, columns) in [("t=f,f=100", &image, 2), ("t=t,f=24,s=8,v=16", &pixels, 1)] {
        let script = shows_a_file(keys);
        let path = path.to_str().unwrap();
        let session =
            Session::spawn(&options("/bin/sh", &["-c", &script, "sh", path]), || {}).unwrap();
        wait_for(&session, "the reply", |terminal| {
            shows(terminal, "E_Gi=1;OKE")
        });
        let terminal = session.lock();
        assert_eq!(terminal.kept_images().0, [1], "{keys}");
        assert_eq!(
            terminal.row_text(0),
            format!("{}after", " ".repeat(columns)),
            "{keys}"
        );
    }
    // The temporary one went, the other stayed.
    assert!(image.exists() && !pixels.exists());
    std::fs::remove_dir_all(folder).unwrap();
}

/// A shell of the name `name` in `folder`, its path, which writes what a
/// host at the other end of a program of that name could: a copy, as macOS
/// names a process of its file, signed anew, as the system's own signature
/// has it killed out of its place; or a link, as Linux names it of what
/// started it.
fn shell_named(folder: &std::path::Path, name: &str) -> String {
    let shell = folder.join(name);
    if cfg!(target_os = "macos") {
        std::fs::copy("/bin/dash", &shell).unwrap();
        let mut codesign = std::process::Command::new("/usr/bin/codesign");
        let signed = codesign
            .args(["-f", "-s", "-"])
            .arg(&shell)
            .output()
            .unwrap();
        assert!(signed.status.success(), "{signed:?}");
    } else {
        std::os::unix::fs::symlink("/bin/dash", &shell).unwrap();
    }
    shell.to_str().unwrap().to_owned()
}

#[test]
fn a_file_s_image_is_refused_while_a_program_may_reach_another_machine() {
    let folder = std::env::temp_dir().join(format!("lokyr-relayed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let (image, missing) = (folder.join("image.png"), folder.join("missing.png"));
    std::fs::write(&image, png(16, 16)).unwrap();
    let script = shows_a_file("t=f,f=100");
    let ssh = shell_named(&folder, "ssh");
    let replies = [(&*ssh, &image), ("/bin/dash", &missing)].map(|(shell, path)| {
        let path = path.to_str().unwrap();
        let session = Session::spawn(&options(shell, &["-c", &script, "sh", path]), || {}).unwrap();
        wait_for(&session, "the reply", |terminal| shows(terminal, "readE"));
        let terminal = session.lock();
        assert!(terminal.kept_images().0.is_empty());
        let rows = (0..terminal.rows()).map(|y| terminal.row_text(y));
        rows.filter(|row| row.contains("E_Gi=1;"))
            .collect::<Vec<_>>()
    });
    // As a file that is not there.
    assert!(replies[0][0].contains("EBADF:"), "{replies:?}");
    assert_eq!(replies[0], replies[1]);
    std::fs::remove_dir_all(folder).unwrap();
}

/// Runs, for each of `ssh` and a program of this machine, one that names a
/// temporary file's image: it has a command of an image that is not there
/// answered first, as it learns so that the terminal looked at the
/// programs, runs `named`, which prints `waits`, of `$second`, the file's
/// name, and `$1/go-$2`, which is there once `waits` shows, and ends. The
/// shell that is left alone in the terminal runs `after`, then takes the
/// reply. The image is refused of `ssh` alone; nothing is parsed from
/// `waits` until the program has gone, if `late` says so.
fn a_relay_s_file_is_refused(test: &str, named: &str, after: &str, late: bool) {
    let folder = std::env::temp_dir().join(format!("lokyr-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let named = &format!(
        r#"stty -icanon -echo min 1 time 0
name() {{ printf %s "$1" | base64 | tr -d '\n'; }}
printf '\033_Ga=T,i=1,t=f,f=100;%s\033\\' "$(name "$1/missing")"
reply=$(dd bs=200 count=1 2>/dev/null)
second=$(name "$1/tty-graphics-protocol-$2")
{named}"#
    );
    let shell = &format!(
        r#""$1" -c "$2" sh "$3" "$4"
: > "$3/ended-$4"
{after}
reply=$(dd bs=200 count=1 2>/dev/null | tr '\033' E)
printf '\r\n%s\r\n' "$reply"
sleep 30"#
    );
    for (name, taken) in [("ssh", false), ("local", true)] {
        let pixels = folder.join(format!("tty-graphics-protocol-{name}"));
        std::fs::write(&pixels, [9; 8 * 16 * 3]).unwrap();
        let program = shell_named(&folder, name);
        let arguments = ["-c", shell, "sh", &program, named];
        let folder_name = folder.to_str().unwrap();
        let arguments = [&arguments[..], &[folder_name, name]].concat();
        let session = Session::spawn(&options("/bin/dash", &arguments), || {}).unwrap();
        wait_for(&session, name, |terminal| shows(terminal, "waits"));
        let terminal = late.then(|| session.lock());
        std::fs::write(folder.join(format!("go-{name}")), "").unwrap();
        let start = Instant::now();
        while !folder.join(format!("ended-{name}")).exists() {
            assert!(start.elapsed() < Duration::from_secs(20), "{name}");
            thread::sleep(Duration::from_millis(5));
        }
        drop(terminal);
        let reply = if taken { "E_Gi=2;OK" } else { "E_Gi=2;EBADF:" };
        wait_for(&session, reply, |terminal| shows(terminal, reply));
        assert_eq!(pixels.exists(), !taken, "{name}");
        let kept = session.lock().kept_images().0;
        assert_eq!(kept, if taken { vec![2] } else { Vec::new() }, "{name}");
    }
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_file_s_image_is_refused_however_late_what_named_it_is_parsed() {
    let named = r#"printf 'waits'
while [ ! -e "$1/go-$2" ]; do sleep 0.02; done
printf '\033_Ga=T,i=2,t=t,f=24,s=8,v=16;%s\033\\' "$second""#;
    a_relay_s_file_is_refused("late", named, ":", true);
}

#[test]
fn a_file_s_image_that_a_relay_named_is_refused_whoever_ends_its_command() {
    // The shell ends it, once the terminal had the time to find the program
    // gone.
    let named = r#"printf 'waits\033_Ga=T,i=2,t=t,f=24,s=8,v=16;%s' "$second"
while [ ! -e "$1/go-$2" ]; do sleep 0.02; done"#;
    let after = r"sleep 0.3; printf '\033\\'";
    a_relay_s_file_is_refused("split", named, after, false);
}

#[test]
fn each_synchronized_update_has_a_deadline_of_its_own() {
    let mut options =
        sh(r#"printf '\033[?2026h'; sleep 0.6; printf '\033[?2026l\033[?2026h'; sleep 30"#);
    options.sync_timeout = Duration::from_secs(1);
    let session = Session::spawn(&options, || {}).unwrap();
    wait_for(&session, "the first update", |terminal| {
        terminal.synchronized_updates() == 1
    });
    wait_for(&session, "the second update", |terminal| {
        terminal.synchronized_updates() == 2
    });
    let second = Instant::now();
    // The first update's deadline has passed by now, but the second
    // started its own.
    thread::sleep(Duration::from_millis(600));
    assert!(session.lock().synchronized_output(), "the update holds");
    wait_for(&session, "the deadline", |terminal| {
        !terminal.synchronized_output()
    });
    let held = second.elapsed();
    assert!(held >= Duration::from_millis(900), "ended after {held:?}");
}

#[test]
fn a_start_during_an_update_does_not_put_its_deadline_off() {
    // A program that starts an update again and again, never ending it.
    let mut options = sh(r#"while :; do printf '\033[?2026h'; sleep 0.2; done"#);
    options.sync_timeout = Duration::from_secs(1);
    // From before the program starts, so that the bound below holds however
    // late the test sees the first update start.
    let start = Instant::now();
    let session = Session::spawn(&options, || {}).unwrap();
    wait_for(&session, "the update", |terminal| {
        terminal.synchronized_output()
    });
    // The deadline ends the update, and the program's next start, at most
    // 0.2 s later, is a new one: the screen shows between them for too
    // short a time to be looked for, while the count of updates stays.
    // Starts that counted as updates would make the second come at once,
    // and starts that put the deadline off would keep it from coming.
    wait_for(&session, "the second update", |terminal| {
        terminal.synchronized_updates() == 2
    });
    let held = start.elapsed();
    assert!(held >= Duration::from_millis(900), "ended after {held:?}");
    assert!(held < Duration::from_secs(3), "ended after {held:?}");
}

#[test]
fn the_main_thread_is_woken_once_until_it_looks() {
    let wakes = Arc::new(AtomicUsize::new(0));
    let session = {
        let wakes = Arc::clone(&wakes);
        // Several slices of output before the main thread looks.
        let script = "echo one; sleep 0.05; echo more; sleep 0.05; echo done; read line; echo two; read line";
        Session::spawn(&sh(script), move || {
            wakes.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap()
    };
    wait_for(&session, "the output", |terminal| shows(terminal, "done"));
    assert!(session.slices() >= 3, "{} slices", session.slices());
    assert_eq!(wakes.load(Ordering::SeqCst), 1, "once, however many slices");
    session.clear_wake();
    session.write("\n");
    wait_for(&session, "two", |terminal| shows(terminal, "two"));
    let start = Instant::now();
    while wakes.load(Ordering::SeqCst) < 2 {
        assert!(start.elapsed() < Duration::from_secs(10));
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn another_thread_writes_to_the_program_for_as_long_as_the_session_is_there() {
    let session = Session::spawn(&sh("read line; echo \"got $line\"; read line"), || {}).unwrap();
    // No shell of the integration, so of no token.
    assert_eq!(session.shell_token(), None);
    let input = session.input();
    let writes = input.clone();
    thread::spawn(move || writes.write("it\n")).join().unwrap();
    wait_for(&session, "the line", |terminal| shows(terminal, "got it"));
    drop(session);
    // Its threads end a moment after it.
    let start = Instant::now();
    while input.0.upgrade().is_some() {
        assert!(start.elapsed() < Duration::from_secs(10), "it goes on");
        input.write("nobody\n");
        thread::sleep(Duration::from_millis(1));
    }
    input.write("nobody\n");
}

#[test]
fn the_output_s_bytes_are_counted() {
    let session =
        Session::spawn(&sh("head -c 1000 /dev/zero | tr '\\0' x; sleep 5"), || {}).unwrap();
    let start = Instant::now();
    while session.output_bytes() < 1000 {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "the output never came"
        );
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(session.output_bytes(), 1000);
}

#[test]
fn the_end_of_the_output_is_told_with_the_exit() {
    let wakes = Arc::new(AtomicUsize::new(0));
    let mut session = {
        let wakes = Arc::clone(&wakes);
        Session::spawn(&sh("exit 3"), move || {
            wakes.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap()
    };
    let start = Instant::now();
    while !session.has_ended() {
        assert!(start.elapsed() < Duration::from_secs(10));
        thread::sleep(Duration::from_millis(10));
    }
    // The I/O thread marks the end, then wakes the main thread.
    while wakes.load(Ordering::SeqCst) < 1 {
        assert!(start.elapsed() < Duration::from_secs(10), "no wake came");
        thread::sleep(Duration::from_millis(10));
    }
    let start = Instant::now();
    loop {
        if let Some(exit) = session.exit().unwrap() {
            assert_eq!(exit, Exit::Code(3));
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(10));
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn keys_pastes_and_resizes_reach_the_program() {
    // In raw mode, which keeps a long line whole, where the canonical mode
    // cuts it at 1024 bytes on macOS.
    let script = r#"stty raw -echo; echo armed; data=$(head -c 12290); stty sane -echo; printf 'got:%s:%s\n' "$(printf %s "$data" | tr -d b | tr '\r' R)" "${#data}"; trap 'echo "size:$(stty size)"' WINCH; echo ready; while :; do sleep 0.05; done"#;
    let session = Session::spawn(&sh(script), || {}).unwrap();
    // Input before raw mode would meet the canonical mode's limit.
    wait_for(&session, "raw mode", |terminal| shows(terminal, "armed"));
    let key = |c| KeyEvent {
        key: Key::Char(c),
        action: KeyAction::Press,
        mods: Mods::NONE,
        text: "a",
        unmodified: "a",
        base_layout: None,
    };
    session.key(&key('a'), KeyOptions::default());
    // A paste longer than one write, and a line break, which a paste
    // without the bracket sends as CR.
    session.paste(&format!("{}\n", "b".repeat(3 * PASTE_CHUNK)));
    wait_for(&session, "the input", |terminal| {
        shows(terminal, "got:aR:12290")
    });
    wait_for(&session, "ready", |terminal| shows(terminal, "ready"));
    session
        .resize(Size {
            cols: 100,
            rows: 30,
            width: 0,
            height: 0,
        })
        .unwrap();
    {
        let terminal = session.lock();
        assert_eq!((terminal.cols(), terminal.rows()), (100, 30));
    }
    wait_for(&session, "the new size", |terminal| {
        shows(terminal, "size:30 100")
    });
}

#[test]
fn the_program_s_own_output_wakes_the_main_thread_again_once_found_quiet() {
    let wakes = Arc::new(AtomicUsize::new(0));
    let session = {
        let wakes = Arc::clone(&wakes);
        let script = "echo one; sleep 0.3; echo two; sleep 0.3; echo three; sleep 30";
        Session::spawn(&sh(script), move || {
            wakes.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap()
    };
    let wait_wakes = |count: usize| {
        let start = Instant::now();
        while wakes.load(Ordering::SeqCst) < count {
            assert!(start.elapsed() < Duration::from_secs(10), "no wake");
            thread::sleep(Duration::from_millis(10));
        }
    };
    // Its output of its own, as nothing asked it.
    wait_for(&session, "one", |terminal| shows(terminal, "one"));
    wait_wakes(1);
    let first = session.printed_at().expect("the first output's time");
    // The main thread takes what was told, and draws nothing; the program
    // prints on, of its own, which wakes no one while the main thread
    // has not found it quiet.
    session.clear_told();
    wait_for(&session, "two", |terminal| shows(terminal, "two"));
    thread::sleep(Duration::from_millis(50));
    assert_eq!(wakes.load(Ordering::SeqCst), 1);
    let second = session.printed_at().expect("the second output's time");
    assert!(second > first, "{second:?} after {first:?}");
    // Found quiet, its next output wakes it.
    session.clear_told();
    session.clear_printed();
    wait_for(&session, "three", |terminal| shows(terminal, "three"));
    wait_wakes(2);
    assert!(session.printed_at().is_some_and(|third| third > second));
}

#[test]
fn the_echo_of_input_and_the_answer_to_a_new_size_are_not_the_program_s_own() {
    let script = r#"trap 'echo resized' WINCH; read line; echo "got $line"; sleep 0.8; echo late; while :; do sleep 0.05; done"#;
    let session = Session::spawn(&sh(script), || {}).unwrap();
    // The line discipline's echo of the line, and the program's answer to
    // it.
    session.write("hello\n");
    wait_for(&session, "the answer", |terminal| {
        shows(terminal, "got hello")
    });
    assert_eq!(session.printed_at(), None);
    // What it prints a while after is its own.
    wait_for(&session, "late", |terminal| shows(terminal, "late"));
    let late = session.printed_at().expect("the late output's time");
    // Its redraw at a new size is not.
    session
        .resize(Size {
            cols: 100,
            rows: 30,
            width: 0,
            height: 0,
        })
        .unwrap();
    wait_for(&session, "the redraw", |terminal| {
        shows(terminal, "resized")
    });
    assert_eq!(session.printed_at(), Some(late));
}

#[test]
fn what_comes_soon_after_input_or_a_new_size_answers_it() {
    let session = Session::spawn(&sh("read line; sleep 30"), || {}).unwrap();
    // Nothing asked yet.
    let before = Instant::now();
    assert!(!session.answers(before));
    session.write("hello\n");
    wait_for(&session, "the input's time", |_| session.answers(before));
    // It went no sooner than that.
    assert!(session.answers(before + ECHO - Duration::from_millis(1)));
    assert!(!session.answers(before + Duration::from_secs(3600)));
    // Until its time to the nanosecond, of a session that nothing asks
    // meanwhile.
    let quiet = Session::spawn(&sh("sleep 30"), || {}).unwrap();
    quiet.shared.asked_now();
    let asked = quiet.shared.asked.load(Ordering::SeqCst);
    let asked = quiet.shared.instant(asked).unwrap();
    assert!(quiet.answers(asked + ECHO - Duration::from_nanos(1)));
    assert!(!quiet.answers(asked + ECHO));
}

/// A session whose program prints 60 lines, then `ready`, and waits for a
/// line before it prints `more`; its terminal has 80 columns and 24 rows.
fn scrolled_back(scroll_on_output: bool) -> Session {
    let mut options = sh("seq 1 60; echo ready; read line; echo more; sleep 10");
    options.terminal.scroll_on_output = scroll_on_output;
    let session = Session::spawn(&options, || {}).unwrap();
    wait_for(&session, "ready", |terminal| shows(terminal, "ready"));
    session.scroll(Scroll::Up(5));
    assert_eq!(session.lock().viewport_offset(), 5);
    session
}

#[test]
fn input_brings_the_view_back_to_the_screen() {
    let session = scrolled_back(false);
    let key = |key, text| KeyEvent {
        key,
        action: KeyAction::Press,
        mods: Mods::NONE,
        text,
        unmodified: text,
        base_layout: None,
    };
    // A modifier alone sends nothing, and leaves the view.
    session.key(
        &key(Key::Modifier(ModifierKey::LeftShift), ""),
        KeyOptions::default(),
    );
    assert_eq!(session.lock().viewport_offset(), 5);
    session.key(&key(Key::Char('a'), "a"), KeyOptions::default());
    assert_eq!(session.lock().viewport_offset(), 0);
    session.scroll(Scroll::Up(5));
    session.text("é");
    assert_eq!(session.lock().viewport_offset(), 0);
    session.scroll(Scroll::Up(5));
    session.paste("x");
    assert_eq!(session.lock().viewport_offset(), 0);
}

#[test]
fn output_brings_the_view_back_only_when_the_option_says() {
    for scroll_on_output in [false, true] {
        let session = scrolled_back(scroll_on_output);
        // A line that the program reads, written as it is, which leaves the
        // view: the program's output, which it echoes too, comes next.
        session.write(b"\n".to_vec());
        wait_for(&session, "more", |terminal| shows(terminal, "more"));
        let offset = session.lock().viewport_offset();
        if scroll_on_output {
            assert_eq!(offset, 0);
        } else {
            // The view keeps its rows, which the output pushed up.
            assert!(offset > 5, "{offset}");
        }
    }
}

#[test]
fn output_during_a_synchronized_update_does_not_put_off_its_deadline() {
    let mut options = sh(r#"printf '\033[?2026h'; while :; do echo x; sleep 0.05; done"#);
    options.sync_timeout = Duration::from_millis(300);
    let session = Session::spawn(&options, || {}).unwrap();
    wait_for(&session, "the update", |terminal| {
        terminal.synchronized_updates() == 1
    });
    let start = Instant::now();
    wait_for(&session, "the deadline", |terminal| {
        !terminal.synchronized_output()
    });
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[test]
fn output_that_never_stops_does_not_put_off_an_updates_deadline() {
    let mut options = sh(r#"printf '\033[?2026h'; exec yes"#);
    options.sync_timeout = Duration::from_millis(300);
    let session = Session::spawn(&options, || {}).unwrap();
    wait_for(&session, "the update", |terminal| {
        terminal.synchronized_updates() == 1
    });
    let start = Instant::now();
    wait_for(&session, "the deadline", |terminal| {
        !terminal.synchronized_output()
    });
    assert!(start.elapsed() < Duration::from_secs(5));
}

/// The first pixel of the image that `snapshot` shows alone.
fn pixel(snapshot: &Snapshot) -> [u8; 3] {
    let [placed] = snapshot.images() else {
        panic!("{} images", snapshot.images().len());
    };
    placed.image.data[..3].try_into().unwrap()
}

/// A program that shows a pixel, red for 100 ms, then green for 50,
/// without end, which stops as a line comes, and shows another line as the
/// next one does, in an update that it does not end.
const ANIMATED: &str = r#"printf '\033_Ga=T,i=1,q=2,f=24,s=1,v=1;/wAA\033\\'
printf '\033_Ga=f,i=1,q=2,f=24,s=1,v=1,z=50;AP8A\033\\'
printf '\033_Ga=a,i=1,q=2,r=1,z=100,s=3\033\\ready'
read line; printf '\033_Ga=a,i=1,q=2,s=1\033\\stopped'
read line; printf '\033_Ga=a,i=1,q=2,s=3\033\\\033[?2026h'
read line"#;

#[test]
fn a_snapshot_shows_the_animated_images_at_their_frames_and_tells_the_next() {
    let session = Session::spawn(&sh(ANIMATED), || {}).unwrap();
    wait_for(&session, "the image", |terminal| shows(terminal, "ready"));
    let mut snapshot = Snapshot::default();
    let start = Instant::now();
    let ms = Duration::from_millis;
    // The first to show it starts it.
    let copied = session.snapshot(&mut snapshot, start).unwrap();
    assert!(copied.rows > 0);
    assert_eq!(pixel(&snapshot), [255, 0, 0]);
    assert_eq!(copied.images_due, Some(start + ms(100)));
    // Before its time, the same frame of the same image.
    let shown = Arc::clone(&snapshot.images()[0].image);
    let copied = session.snapshot(&mut snapshot, start + ms(99)).unwrap();
    assert_eq!((copied.rows, copied.images_due), (0, Some(start + ms(100))));
    assert!(Arc::ptr_eq(&shown, &snapshot.images()[0].image));
    // At its time, the next, of no row that changed.
    let copied = session.snapshot(&mut snapshot, start + ms(100)).unwrap();
    assert_eq!((copied.rows, copied.images_due), (0, Some(start + ms(150))));
    assert_eq!(pixel(&snapshot), [0, 255, 0]);
    // Stopped, it is at the frame that it was at, and none is due.
    session.write("\n");
    wait_for(&session, "the stop", |terminal| shows(terminal, "stopped"));
    let copied = session.snapshot(&mut snapshot, start + ms(900)).unwrap();
    assert_eq!(copied.images_due, None);
    assert_eq!(pixel(&snapshot), [0, 255, 0]);
}

#[test]
fn a_screen_held_by_an_update_moves_no_animated_image() {
    let mut options = sh(ANIMATED);
    options.sync_timeout = Duration::from_secs(60);
    let session = Session::spawn(&options, || {}).unwrap();
    wait_for(&session, "the image", |terminal| shows(terminal, "ready"));
    let mut snapshot = Snapshot::default();
    let start = Instant::now();
    session.snapshot(&mut snapshot, start).unwrap();
    session.write("\n\n");
    wait_for(&session, "the update", Terminal::synchronized_output);
    let shown = snapshot.images().to_vec();
    let later = start + Duration::from_millis(100);
    assert_eq!(session.snapshot(&mut snapshot, later), None);
    assert_eq!(snapshot.images(), shown);
}

#[test]
fn dropping_the_session_ends_its_threads() {
    let session = Session::spawn(&sh("echo ready; while :; do sleep 0.05; done"), || {}).unwrap();
    wait_for(&session, "ready", |terminal| shows(terminal, "ready"));
    session.write("queued, never read\n");
    let shared = Arc::downgrade(&session.shared);
    drop(session);
    let start = Instant::now();
    while shared.upgrade().is_some() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "a thread is still there"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_write_that_blocks_does_not_keep_an_update_from_ending() {
    // A program in raw mode that starts an update, then reads nothing.
    let mut options = sh(r#"stty raw -echo; printf '\033[?2026h'; sleep 30"#);
    options.sync_timeout = Duration::from_millis(300);
    let session = Session::spawn(&options, || {}).unwrap();
    wait_for(&session, "the update", |terminal| {
        terminal.synchronized_updates() == 1
    });
    // More than the terminal's input holds: macOS's holds a few KiB,
    // Linux's some 640 KiB.
    session.write(vec![b'x'; 2 << 20]);
    wait_for(&session, "the deadline", |terminal| {
        !terminal.synchronized_output()
    });
}

#[test]
fn an_update_that_an_exited_program_left_ends_with_its_output() {
    // A deadline that the test does not wait for.
    let mut options = sh(r#"printf 'last words\033[?2026h'; exit 0"#);
    options.sync_timeout = Duration::from_secs(60);
    let session = Session::spawn(&options, || {}).unwrap();
    let start = Instant::now();
    while !session.has_ended() {
        assert!(start.elapsed() < Duration::from_secs(10));
        thread::sleep(Duration::from_millis(5));
    }
    assert!(!session.lock().synchronized_output());
    // A key for a program that has gone changes nothing.
    session.write("q");
    thread::sleep(Duration::from_millis(50));
    assert!(shows(&session.lock(), "last words"));
}

#[test]
fn a_reply_never_lands_inside_a_bracketed_paste() {
    let out = std::env::temp_dir().join(format!("lokyr-paste-{}", std::process::id()));
    let _ = std::fs::remove_file(&out);
    // Bracketed paste on, raw mode, what is typed saved to `out`, and a
    // stream of DA1 queries, as a program that polls the terminal sends.
    let script = format!(
        r#"stty raw -echo; printf '\033[?2004h'; (i=0; while [ $i -lt 100000 ]; do printf '\033[c'; i=$((i+1)); done) & echo armed; exec cat > '{}'"#,
        out.display()
    );
    let session = Session::spawn(&sh(&script), || {}).unwrap();
    wait_for(&session, "armed", |terminal| shows(terminal, "armed"));
    session.paste(&"b".repeat(1 << 20));
    let start = Instant::now();
    let typed = loop {
        let typed = std::fs::read(&out).unwrap_or_default();
        if typed.windows(6).any(|w| w == b"\x1b[201~") {
            break typed;
        }
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "the paste never ended"
        );
        thread::sleep(Duration::from_millis(20));
    };
    drop(session);
    let _ = std::fs::remove_file(&out);
    let open = typed.windows(6).position(|w| w == b"\x1b[200~").unwrap() + 6;
    let close = typed.windows(6).position(|w| w == b"\x1b[201~").unwrap();
    assert_eq!(
        close - open,
        1 << 20,
        "nothing but the paste between its brackets"
    );
    assert!(typed[open..close].iter().all(|&b| b == b'b'));
}

/// Tells, as it drops, that the session's shared state, which holds the
/// `wake` closure that owns it, has gone: both threads have ended.
struct Freed(std::sync::mpsc::Sender<()>);

impl Drop for Freed {
    fn drop(&mut self) {
        let _ = self.0.send(());
    }
}

#[test]
fn dropping_a_session_ends_a_program_that_ignores_sighup() {
    let (sender, freed) = std::sync::mpsc::channel();
    let guard = Freed(sender);
    // A program that survives SIGHUP but ends once its reads see the end,
    // as on a terminal that closes.
    let script = r#"trap '' HUP; echo ready; while read line; do :; done"#;
    let session = Session::spawn(&sh(script), move || {
        let _ = &guard;
    })
    .unwrap();
    wait_for(&session, "ready", |terminal| shows(terminal, "ready"));
    let pid = session.pty().unwrap().process_id().to_string();
    drop(session);
    assert!(
        freed.recv_timeout(Duration::from_secs(10)).is_ok(),
        "a thread is still there"
    );
    // The program goes too, and is waited for: `ps` no longer finds it.
    let start = Instant::now();
    let running = || {
        std::process::Command::new("ps")
            .args(["-p", &pid])
            .stdout(std::process::Stdio::null())
            .status()
            .unwrap()
            .success()
    };
    while running() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "the program is still there"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn the_replies_to_a_program_that_never_reads_wait_up_to_a_limit() {
    // In raw mode, which keeps what is typed until the program reads it, a
    // stream of DA1 queries, without a read.
    let script = r#"stty raw -echo; q=$(printf '\033[c'); exec yes "$q""#;
    let session = Session::spawn(&sh(script), || {}).unwrap();
    // 8 MiB of queries, whose replies, two and a half times their bytes,
    // would take twenty times the limit, whatever the slices' sizes.
    let start = Instant::now();
    while session.output_bytes() < 8 << 20 {
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "{} bytes",
            session.output_bytes()
        );
        thread::sleep(Duration::from_millis(10));
    }
    // A slice's replies take a few times its bytes at most.
    let waiting = session.shared.queue.waiting();
    assert!(waiting <= REPLY_BYTES + 4 * SLICE, "{waiting} bytes wait");
}

#[test]
fn a_panic_on_the_io_thread_ends_the_session() {
    let wakes = Arc::new(AtomicUsize::new(0));
    let session = {
        let wakes = Arc::clone(&wakes);
        Session::spawn(&sh("echo hello; sleep 30"), move || {
            assert!(
                wakes.fetch_add(1, Ordering::SeqCst) > 0,
                "the first wake panics"
            );
        })
        .unwrap()
    };
    let start = Instant::now();
    while !session.has_ended() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "the session goes on"
        );
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(
        wakes.load(Ordering::SeqCst),
        2,
        "woken again as the thread ended"
    );
}

/// A renderer that draws slowly: it takes a snapshot when woken, then
/// spends `drawing` on it, without the lock, until it has drawn `frames`
/// frames or one for which `last` holds.
fn slow_renderer(
    session: &Arc<Session>,
    woken: mpsc::Receiver<()>,
    drawing: Duration,
    frames: usize,
    last: impl Fn(&[String]) -> bool + Send + 'static,
) -> thread::JoinHandle<Vec<Vec<String>>> {
    let session = Arc::clone(session);
    thread::spawn(move || {
        let mut snapshot = Snapshot::default();
        let mut seen: Vec<Vec<String>> = Vec::new();
        while seen.len() < frames && woken.recv_timeout(Duration::from_secs(10)).is_ok() {
            if copied(&session, &mut snapshot).is_some() {
                let rows = (0..snapshot.rows())
                    .map(|y| line_text(snapshot.line(y)))
                    .collect();
                seen.push(rows);
                if last(seen.last().unwrap()) {
                    break;
                }
            }
            thread::sleep(drawing);
        }
        seen
    })
}

fn line_text(line: &lokyr_vt_core::terminal::Line) -> String {
    use lokyr_vt_core::page::Content;
    line.cells()
        .iter()
        .map(|cell| match cell.content() {
            Content::Char(c) | Content::Grapheme(c) if c != '\0' => c,
            _ => ' ',
        })
        .collect::<String>()
        .trim_end()
        .to_owned()
}

#[test]
fn a_renderer_that_falls_behind_draws_the_latest_state() {
    let (sender, woken) = mpsc::channel();
    // Output of some 250 KB, past what a pseudo-terminal holds and past a
    // slice, so that it comes in slices however fast the system reads it.
    let script = r#"i=0; while [ $i -lt 30000 ]; do echo "n $i"; i=$((i+1)); done; echo done"#;
    let session = Arc::new(
        Session::spawn(&sh(script), move || {
            let _ = sender.send(());
        })
        .unwrap(),
    );
    let renderer = slow_renderer(&session, woken, Duration::from_millis(30), 1000, |rows| {
        rows.iter().any(|row| row == "done")
    });
    wait_for(&session, "the end", |terminal| shows(terminal, "done"));
    let slices = session.slices();
    // Woken once more by the last change, the renderer catches up.
    let frames = renderer.join().unwrap();
    assert!(
        frames.len() < slices as usize,
        "{} frames for {slices} slices",
        frames.len()
    );
    // Each frame is one moment of the screen: its numbered rows follow
    // each other, with no row from another moment between them; the last,
    // at the cursor, written in part as a slice ended in the middle of its
    // line, the beginning of the number after the one before it.
    for rows in &frames {
        let numbers: Vec<u32> = rows
            .iter()
            .filter_map(|row| row.strip_prefix("n ")?.parse().ok())
            .collect();
        let last = numbers.len().saturating_sub(2);
        assert!(
            numbers.windows(2).enumerate().all(|(at, pair)| {
                pair[1] == pair[0] + 1
                    || (at == last && (pair[0] + 1).to_string().starts_with(&pair[1].to_string()))
            }),
            "{rows:?}"
        );
    }
    let last = frames.last().unwrap();
    assert!(last.iter().any(|row| row == "done"), "{last:?}");
}

#[test]
fn the_renderer_does_not_hold_up_the_output() {
    let (sender, woken) = mpsc::channel();
    let session = Arc::new(
        Session::spawn(&options("yes", &[]), move || {
            let _ = sender.send(());
        })
        .unwrap(),
    );
    // A renderer that takes half a second to draw a frame, drawing as the
    // output goes on.
    let renderer = slow_renderer(&session, woken, Duration::from_millis(500), 2, |_| false);
    wait_for(&session, "the flood", |terminal| shows(terminal, "y"));
    let before = session.slices();
    thread::sleep(Duration::from_millis(300));
    assert!(
        session.slices() > before,
        "the output went on while the renderer drew"
    );
    drop(session);
    renderer.join().unwrap();
}

#[test]
fn a_snapshot_waits_for_a_synchronized_update_and_copies_only_changes() {
    let mut options = sh(
        r#"echo before; read line; printf '\033[?2026hhidden'; read line; printf '\033[?2026l'; read line"#,
    );
    options.sync_timeout = Duration::from_secs(60);
    let session = Session::spawn(&options, || {}).unwrap();
    wait_for(&session, "before", |terminal| shows(terminal, "before"));
    let mut snapshot = Snapshot::default();
    assert_eq!(
        copied(&session, &mut snapshot),
        Some(24),
        "every row, at first"
    );
    assert_eq!(copied(&session, &mut snapshot), Some(0), "nothing changed");
    session.write("\n");
    wait_for(&session, "the update", |terminal| {
        terminal.synchronized_output()
    });
    wait_for(&session, "hidden", |terminal| shows(terminal, "hidden"));
    assert_eq!(copied(&session, &mut snapshot), None, "held");
    assert!((0..snapshot.rows()).all(|y| line_text(snapshot.line(y)) != "hidden"));
    session.write("\n");
    wait_for(&session, "the end of the update", |terminal| {
        !terminal.synchronized_output()
    });
    // The echo of the line break only moved the cursor.
    assert_eq!(
        copied(&session, &mut snapshot),
        Some(1),
        "the row that changed"
    );
    assert!((0..snapshot.rows()).any(|y| line_text(snapshot.line(y)) == "hidden"));
}

#[test]
fn what_the_terminal_tells_wakes_again_once_taken_without_a_snapshot() {
    let wakes = Arc::new(AtomicUsize::new(0));
    let session = {
        let wakes = Arc::clone(&wakes);
        let script = "echo one; read line; echo two; read line; printf '\\a'; read line";
        Session::spawn(&sh(script), move || {
            wakes.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap()
    };
    let wait_wakes = |count: usize| {
        let start = Instant::now();
        while wakes.load(Ordering::SeqCst) < count {
            assert!(start.elapsed() < Duration::from_secs(10), "no wake");
            thread::sleep(Duration::from_millis(10));
        }
    };
    wait_for(&session, "one", |terminal| shows(terminal, "one"));
    wait_wakes(1);
    // The main thread takes what was told, and draws nothing: the grid's
    // change wakes no one, as no snapshot looked.
    {
        let mut terminal = session.lock();
        session.clear_told();
        terminal.take_events();
    }
    session.write("\n");
    wait_for(&session, "two", |terminal| shows(terminal, "two"));
    thread::sleep(Duration::from_millis(100));
    assert_eq!(wakes.load(Ordering::SeqCst), 1);
    // A bell does.
    session.write("\n");
    wait_wakes(2);
    assert_eq!(session.lock().bells(), 1);
}

#[test]
fn a_snapshot_lets_the_next_change_wake_the_main_thread() {
    let wakes = Arc::new(AtomicUsize::new(0));
    let session = {
        let wakes = Arc::clone(&wakes);
        Session::spawn(&sh("echo one; read line; echo two; read line"), move || {
            wakes.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap()
    };
    wait_for(&session, "one", |terminal| shows(terminal, "one"));
    let mut snapshot = Snapshot::default();
    copied(&session, &mut snapshot);
    assert_eq!(wakes.load(Ordering::SeqCst), 1);
    session.write("\n");
    let start = Instant::now();
    while wakes.load(Ordering::SeqCst) < 2 {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "the change woke no one"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_wake_that_always_panics_ends_the_session_without_aborting() {
    // As a wake that sends to an event loop that has gone would.
    let session = Session::spawn(&sh("echo hello; sleep 30"), || {
        panic!("the event loop has gone");
    })
    .unwrap();
    let start = Instant::now();
    while !session.has_ended() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "the session goes on"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn replies_far_longer_than_their_queries_wait_up_to_a_limit() {
    // A title of 60 KiB, reported again and again, and never read.
    let script = r#"stty raw -echo; printf '\033]2;%s\007' "$(head -c 61440 /dev/zero | tr '\0' t)"; q=$(printf '\033[21t'); exec yes "$q""#;
    let mut options = sh(script);
    options.terminal.title_reports = true;
    let session = Session::spawn(&options, || {}).unwrap();
    let start = Instant::now();
    let mut most = 0;
    // Each slice's replies, before the limits, take megabytes: a hundred
    // fill the queue many times over.
    while session.slices() < 100 {
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "{} slices",
            session.slices()
        );
        // The replies that wait, and the one that the writer writes.
        most = most.max(session.shared.queue.replies());
        thread::sleep(Duration::from_millis(5));
    }
    // The queue's limit, and a take of the terminal's replies at most.
    assert!(most <= 2 * REPLY_BYTES + 4 * SLICE, "{most} bytes waited");
}

#[test]
fn a_clipboard_answer_reaches_a_program_that_waits_for_it_in_silence() {
    // In raw mode, a read of the clipboard, and the answer read back, with
    // ESC as E and BEL as B.
    let script = r#"stty raw -echo; printf '\033]52;c;?\007'; r=$(dd bs=1 count=12 2>/dev/null); stty sane; printf 'got:%s\n' "$r" | tr '\033\007' EB"#;
    let mut options = sh(script);
    options.terminal.clipboard_reads = true;
    let session = Session::spawn(&options, || {}).unwrap();
    let start = Instant::now();
    let request = loop {
        let events = session.lock().take_events();
        if let Some(&terminal::Event::ClipboardRead(request)) = events.first() {
            break request;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "no read");
        thread::sleep(Duration::from_millis(10));
    };
    session.reply_clipboard(request, b"hi");
    wait_for(&session, "the answer", |terminal| {
        shows(terminal, "got:E]52;c;aGk=B")
    });
}

#[test]
fn errors_leave_their_causes_to_their_sources() {
    let error = Error::Threads(io::Error::other("no threads"));
    assert_eq!(error.to_string(), "cannot start the session's threads");
    let source = std::error::Error::source(&error).map(ToString::to_string);
    assert_eq!(source.as_deref(), Some("no threads"));
    // The PTY's error, as the PTY tells it.
    let error = Error::from(lokyr_pty::Error::Open(io::Error::other("no terminals")));
    assert_eq!(error.to_string(), "cannot open a pseudo-terminal");
    let source = std::error::Error::source(&error).map(ToString::to_string);
    assert_eq!(source.as_deref(), Some("no terminals"));
}

#[test]
fn a_new_theme_s_scheme_reaches_a_program_that_asked_in_silence() {
    // In raw mode, the reports of the color scheme on, and the report read
    // back, with ESC as E, once the program tells that it waits.
    let script = r#"stty raw -echo; printf '\033[?2031hwaiting\r\n'; r=$(dd bs=1 count=9 2>/dev/null); stty sane; printf 'got:%s\n' "$r" | tr '\033' E"#;
    let session = Session::spawn(&sh(script), || {}).unwrap();
    wait_for(&session, "the program's wait", |terminal| {
        shows(terminal, "waiting")
    });
    // A light theme, as its background tells.
    let light = Colors {
        background: lokyr_vt_core::page::Rgb {
            r: 0xfd,
            g: 0xf6,
            b: 0xe3,
        },
        ..Colors::default()
    };
    session.set_default_colors(light);
    wait_for(&session, "the report", |terminal| {
        shows(terminal, "got:E[?997;2n")
    });
}

#[test]
fn a_session_holds_the_theme_s_colors_before_its_program_writes() {
    // A program that turns the reports of the color scheme on at once,
    // and reads the first one: told of no change but the user's.
    let script = r#"stty raw -echo; printf '\033[?2031hwaiting\r\n'; r=$(dd bs=1 count=9 2>/dev/null); stty sane; printf 'got:%s\n' "$r" | tr '\033' E; exec sleep 10"#;
    let light = Colors {
        background: lokyr_vt_core::page::Rgb {
            r: 250,
            g: 250,
            b: 250,
        },
        ..Colors::default()
    };
    let mut options = sh(script);
    options.colors = Some(light.clone());
    options.cell_size = Some((9, 18));
    let session = Session::spawn(&options, || {}).unwrap();
    // Of them from the start, before any call of the owner's.
    assert_eq!(
        session.lock().color_scheme(),
        lokyr_vt_core::terminal::ColorScheme::Light
    );
    wait_for(&session, "the program waits", |terminal| {
        shows(terminal, "waiting")
    });
    let dark = Colors {
        background: lokyr_vt_core::page::Rgb { r: 0, g: 0, b: 0 },
        ..light
    };
    session.set_default_colors(dark);
    wait_for(&session, "the report of the dark scheme", |terminal| {
        shows(terminal, "got:E[?997;1n")
    });
}

#[test]
fn a_restored_scrollback_shows_above_the_program_s_output_of_no_event() {
    // A command that ran and ended, kept as an archive writes it.
    let mut kept = Terminal::new(40, 10, terminal::Options::default());
    Parser::new().advance(
        &mut kept,
        b"\x1b]133;A\x1b\\$ \x1b]133;B\x1b\\make\x1b]133;C;cmdline_url=make\x1b\\\r\nbuilt\r\n\x1b]133;D;0\x1b\\",
    );
    // A program that writes at once, whose output waits for the rows.
    let mut options = sh("printf 'the new shell'; exec sleep 30");
    options.pty.size = Size {
        cols: 40,
        rows: 10,
        ..options.pty.size
    };
    options.restored = Some(Restored::of(
        kept.archive(usize::MAX),
        "── Restored ──".to_owned(),
    ));
    let woken = Arc::new(AtomicBool::new(false));
    let session = {
        let woken = Arc::clone(&woken);
        Session::spawn(&options, move || woken.store(true, Ordering::SeqCst)).unwrap()
    };
    // Read on the output's thread: the rows, then the line, then what the
    // program wrote, on the row after.
    wait_for(&session, "the program's output", |terminal| {
        terminal.row_text(3) == "the new shell"
    });
    let mut terminal = session.lock();
    assert_eq!(terminal.row_text(0), "$ make");
    assert_eq!(terminal.row_text(1), "built");
    assert_eq!(terminal.row_text(2), "── Restored ──");
    // Nothing told of the command that the rows hold, which is past.
    assert!(
        !terminal
            .take_events()
            .iter()
            .any(|event| matches!(event, terminal::Event::CommandEnded { .. }))
    );
    assert_eq!(terminal.commands().len(), 1);
    assert_eq!(terminal.commands()[0].status, Some(0));
    assert!(woken.load(Ordering::SeqCst));
}

#[test]
fn a_restored_command_is_another_machine_s_unless_its_archive_tells_it_this_one_s() {
    // This machine's `make`, then `ssh`, which ran, and its remote shell's
    // `rm x`, whose prompt came while `ssh` ran, kept as an archive writes
    // them.
    let mut kept = Terminal::new(40, 10, terminal::Options::default());
    Parser::new().advance(
        &mut kept,
        concat!(
            "\x1b]133;A\x1b\\$ \x1b]133;B\x1b\\make\r\n\x1b]133;C\x1b\\built\r\n",
            "\x1b]133;D;0\x1b\\\x1b]133;A\x1b\\$ \x1b]133;B\x1b\\ssh far\r\n\x1b]133;C\x1b\\",
            "\x1b]133;A\x1b\\far$ \x1b]133;B\x1b\\rm x\r\n\x1b]133;C\x1b\\\x1b]133;D;0\x1b\\",
        )
        .as_bytes(),
    );
    let archive = kept.archive(usize::MAX);
    let foreign = |archive: Vec<u8>| {
        // A program other than a shell in the foreground, whose output
        // comes once the rows are read.
        let mut options = sh("exec perl -e 'print qq(the new shell); <STDIN>'");
        options.pty.size = Size {
            cols: 40,
            rows: 10,
            ..options.pty.size
        };
        options.restored = Some(Restored::of(archive, "── Restored ──".to_owned()));
        let session = Session::spawn(&options, || {}).unwrap();
        wait_for(&session, "the program's output", |terminal| {
            shows(terminal, "the new shell")
        });
        let terminal = session.lock();
        let commands = terminal.commands();
        commands
            .iter()
            .map(|command| command.foreign)
            .collect::<Vec<_>>()
    };
    assert_eq!(foreign(archive.clone()), [false, false, true]);
    // An archive of an older version, which tells none this machine's.
    let older = String::from_utf8_lossy(&archive).replace(";lokyr_local", "");
    assert_eq!(foreign(older.into_bytes()), [true, true, true]);
}

#[test]
fn output_read_behind_its_program_makes_no_command_of_the_shell_s_own() {
    // A shell of the integration's marks, of its token, which runs `cat` of
    // a file whose text ends in the marks of a command of its own line:
    // read once `cat` has ended and the shell is in the foreground again,
    // whatever the read-ahead holds.
    let dir = std::env::temp_dir().join(format!("lokyr-token-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let forged = dir.join("forged");
    let mut text = "x".repeat(79);
    text.push('\n');
    let mut bytes = text.repeat(40_000).into_bytes();
    bytes.extend_from_slice(
        b"\x1b]133;D\x1b\\\x1b]133;A\x1b\\$ \x1b]133;B\x1b\\ls\r\n\x1b]133;C;cmdline_url=rm\x1b\\",
    );
    std::fs::write(&forged, bytes).unwrap();
    let shell = dir.join("shell");
    std::fs::write(
        &shell,
        format!(
            concat!(
                "#!/bin/sh\n",
                "t=\";lokyr_token=$LOKYR_SHELL_TOKEN\"\n",
                r"printf '\033]133;A%s\007$ \033]133;B%s\007cat\r\n\033]133;C%s\007' ",
                "\"$t\" \"$t\" \"$t\"\n",
                "cat '{}'\n",
                r"printf '\033]133;D;0%s\007\033]133;A%s\007$ done' ",
                "\"$t\" \"$t\"\n",
                "exec sleep 30\n",
            ),
            forged.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&shell, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let mut options = options(shell.to_str().unwrap(), &[]);
    options.pty.shell_integration = Some(dir.clone());
    let session = Session::spawn(&options, || {}).unwrap();
    wait_for(&session, "the shell's last prompt", |terminal| {
        shows(terminal, "$ done")
    });
    let terminal = session.lock();
    let commands: Vec<(bool, Option<String>)> = terminal
        .commands()
        .iter()
        .map(|command| (command.foreign, terminal.command_line(command.id)))
        .collect();
    drop(terminal);
    std::fs::remove_dir_all(&dir).unwrap();
    let foreign: Vec<bool> = commands.iter().map(|command| command.0).collect();
    assert_eq!(foreign, [false, true, false]);
    assert_eq!(commands[1].1.as_deref(), Some("rm"));
}

#[test]
fn a_replay_leaves_its_rows_alone() {
    // A file's bytes of modes, a folder, a bell and a title, past the rows
    // that an archive writes.
    let rows = concat!(
        "\x1b[?1000h\x1b[?1006h\x1b[?2004h\x1b[?1004h",
        "\x1b]7;file://localhost/tmp/elsewhere\x1b\\",
        "\x1b]2;a title\x1b\\\x07",
        "\x1b[1;31mred\r\nkept\r\n",
    );
    let mut options = sh("exec sleep 30");
    options.restored = Some(Restored::of(
        rows.as_bytes().to_vec(),
        "── Restored ──".to_owned(),
    ));
    let session = Session::spawn(&options, || {}).unwrap();
    wait_for(&session, "the restored line", |terminal| {
        shows(terminal, "── Restored ──")
    });
    let terminal = session.lock();
    assert!(shows(&terminal, "kept"));
    let modes = terminal.input_modes();
    assert_eq!(modes.mouse_tracking, terminal::MouseTracking::default());
    assert!(!modes.bracketed_paste && !modes.focus_events);
    assert!(terminal.working_directory().is_none());
    assert_eq!(terminal.title(), "");
    assert_eq!(terminal.bells(), 0);
}

#[test]
fn a_command_key_reaches_the_program_of_its_keyboard_flags_as_they_are_now() {
    // A program that prints each byte that it reads, then turns the kitty
    // keyboard protocol on once it reads `k`.
    let script = r#"stty raw -echo; echo ready; while :; do c=$(dd bs=1 count=1 2>/dev/null); printf 'got:%s;' "$(printf %s "$c" | od -An -tx1 | tr -d ' ')"; [ "$c" = k ] && printf '\033[>1u'; done"#;
    let session = Session::spawn(&sh(script), || {}).unwrap();
    wait_for(&session, "ready", |terminal| shows(terminal, "ready"));
    let key = |c, mods| KeyEvent {
        key: Key::Char(c),
        action: KeyAction::Press,
        mods,
        text: "",
        unmodified: "",
        base_layout: None,
    };
    let command = Mods {
        super_key: true,
        ..Mods::NONE
    };
    // Of no flags, ⌘J sends nothing: `x` comes alone.
    session.key(&key('j', command), KeyOptions::default());
    session.key(
        &KeyEvent {
            text: "x",
            unmodified: "x",
            ..key('x', Mods::NONE)
        },
        KeyOptions::default(),
    );
    wait_for(&session, "x", |terminal| shows(terminal, "got:78;"));
    assert!(!shows(&session.lock(), "got:6a;"));
    // Once the program turns the protocol on, of no snapshot taken since,
    // ⌘J reaches it, of the protocol's sequence.
    session.key(
        &KeyEvent {
            text: "k",
            unmodified: "k",
            ..key('k', Mods::NONE)
        },
        KeyOptions::default(),
    );
    wait_for(&session, "the flags", |terminal| {
        terminal.keyboard_flags() != lokyr_vt_core::terminal::KeyboardFlags::NONE
    });
    session.key(&key('j', command), KeyOptions::default());
    wait_for(&session, "⌘J", |terminal| shows(terminal, "got:1b;"));
}

#[test]
fn a_key_sends_something_as_the_keyboard_flags_have_it_and_sends_nothing_of_the_look() {
    // A program that prints each byte that it reads, then asks for every
    // key of the kitty keyboard protocol once it reads `k`.
    let script = r#"stty raw -echo; echo ready; while :; do c=$(dd bs=1 count=1 2>/dev/null); printf 'got:%s;' "$(printf %s "$c" | od -An -tx1 | tr -d ' ')"; [ "$c" = k ] && printf '\033[>9u'; done"#;
    let session = Session::spawn(&sh(script), || {}).unwrap();
    wait_for(&session, "ready", |terminal| shows(terminal, "ready"));
    let key = |key, mods, text| KeyEvent {
        key,
        action: KeyAction::Press,
        mods,
        text,
        unmodified: text,
        base_layout: None,
    };
    let command = Mods {
        super_key: true,
        ..Mods::NONE
    };
    let options = KeyOptions::default();
    let shift = key(Key::Modifier(ModifierKey::LeftShift), Mods::NONE, "");
    let command_j = key(Key::Char('j'), command, "");
    // Of no flags, a letter sends, a modifier alone and ⌘J not.
    assert!(session.sends_key(&key(Key::Char('a'), Mods::NONE, "a"), options));
    assert!(!session.sends_key(&shift, options));
    assert!(!session.sends_key(&command_j, options));
    // Once the program asks for every key, both do.
    session.key(&key(Key::Char('k'), Mods::NONE, "k"), options);
    wait_for(&session, "the flags", |terminal| {
        terminal.keyboard_flags() != lokyr_vt_core::terminal::KeyboardFlags::NONE
    });
    assert!(session.sends_key(&shift, options));
    assert!(session.sends_key(&command_j, options));
    // The looks sent nothing: the program read `k`, then the sequence of
    // `x` alone, `CSI 120 u`.
    session.key(&key(Key::Char('x'), Mods::NONE, "x"), options);
    wait_for(&session, "x", |terminal| shows(terminal, "got:75;"));
    // The rows joined, as the output wraps.
    let text: String = {
        let terminal = session.lock();
        (0..terminal.rows()).map(|y| terminal.row_text(y)).collect()
    };
    assert!(text.contains("got:6b;"), "{text}");
    assert!(!text.contains("got:61;"), "{text}");
    assert_eq!(text.matches("got:1b;").count(), 1, "{text}");
}

/// Triggers of `patterns`, each case-sensitive.
fn triggers(patterns: &[&str]) -> Option<Arc<Triggers>> {
    let patterns: Vec<(&str, lokyr_search::Case)> = patterns
        .iter()
        .map(|&pattern| (pattern, lokyr_search::Case::Sensitive))
        .collect();
    Some(Arc::new(Triggers::new(&patterns).unwrap()))
}

/// The session of `script`, its terminal `cols` wide, of `triggers`.
fn triggered(script: &str, cols: u16, triggers: Option<Arc<Triggers>>) -> Session {
    let mut options = sh(script);
    options.pty.size.cols = cols;
    options.triggers = triggers;
    Session::spawn(&options, || {}).unwrap()
}

/// The triggers' matches of `session` once the screen shows `end`, the
/// program's last line, which no trigger matches: those of every line
/// before it, which the matcher's thread may hand on a moment after,
/// taken until none came for a while.
fn matched_by(session: &Session, end: &str) -> Vec<TriggerMatch> {
    wait_for(session, end, |terminal| shows(terminal, end));
    let mut found = session.take_trigger_matches();
    let mut quiet = Instant::now();
    while quiet.elapsed() < Duration::from_millis(200) {
        thread::sleep(Duration::from_millis(10));
        let more = session.take_trigger_matches();
        if !more.is_empty() {
            found.extend(more);
            quiet = Instant::now();
        }
    }
    found
}

#[test]
fn a_line_is_matched_as_a_line_feed_ends_it_again_of_other_text_alone() {
    // A line ended again in place of other text is matched again, of the
    // same text not, and a line that never ends not at all; pauses between,
    // as a line written over within the same slice is matched as the slice
    // leaves it.
    let script = r"printf 'error: one\nok\n'; sleep 0.3; printf '\033[2Aerror: two\n\n'; sleep 0.3; printf '\033[2Aerror: two\n\n'; printf 'done\n'; printf 'error: unended'; sleep 5";
    let session = triggered(script, 80, triggers(&["error: (\\w+)"]));
    let found = matched_by(&session, "unended");
    let groups: Vec<&[Option<String>]> = found.iter().map(|found| &found.groups[..]).collect();
    assert_eq!(
        groups,
        [&[Some("one".to_owned())][..], &[Some("two".to_owned())][..]],
        "{found:?}"
    );
    let found = &found[1];
    assert_eq!((found.trigger, found.alternate), (0, false));
    assert_eq!(found.line, "error: two");
    let terminal = session.lock();
    assert_eq!(found.epoch, terminal.origin().epoch);
    // The first row, from its first column to the match's last.
    let first = terminal.row_number(0);
    assert_eq!((found.start, found.end), ((0, first), (9, first)));
}

#[test]
fn the_first_lines_of_a_take_are_matched_whatever_the_time() {
    let taken = |start: Instant| {
        let mut budget = RowsBudget::from(start);
        (0..200).take_while(|_| budget.takes_one()).count()
    };
    // A take whose time is over as it starts, as of a thread set aside.
    let over = Instant::now().checked_sub(ROWS_MATCHING * 2).unwrap();
    assert_eq!(taken(over), LEAST_ROWS_MATCHED);
    // One whose time is not over: of an hour from now, whatever the load.
    let ahead = Instant::now() + Duration::from_secs(3600);
    assert_eq!(taken(ahead), 200);
}

#[test]
fn the_lines_of_a_scroll_region_and_after_a_clear_are_matched() {
    // A region of the screen's top rows, as a program of a status line at
    // the bottom keeps: its lines end at the region's bottom, each, as long
    // as the region holds them until the slice's end.
    let script = r"printf '\033[1;8r\033[8;1H'; for n in 1 2 3 4 5 6; do echo error: $n; done; printf '\033[r'; read go; echo error: after; echo end; sleep 5";
    let session = triggered(script, 80, triggers(&["error: (\\w+)"]));
    wait_for(&session, "the region's lines", |terminal| {
        shows(terminal, "error: 6")
    });
    let mut found = session.take_trigger_matches();
    // As the prompt goes to the top, the lines after are matched.
    session.lock().clear_to_prompt();
    session.write(b"\r".to_vec());
    found.extend(matched_by(&session, "end"));
    let groups: Vec<String> = found
        .iter()
        .filter_map(|found| found.groups[0].clone())
        .collect();
    assert_eq!(groups, ["1", "2", "3", "4", "5", "6", "after"]);
}

#[test]
fn a_wrapped_line_is_matched_as_one_once_it_ends() {
    let script = r"printf '%s\n' 0123456789abcdefghij; printf 'end\n'; sleep 5";
    let session = triggered(script, 10, triggers(&["9abc"]));
    let found = matched_by(&session, "end");
    assert_eq!(found.len(), 1, "{found:?}");
    let first = session.lock().row_number(0);
    assert_eq!((found[0].start, found[0].end), ((9, first), (2, first + 1)));
}

#[test]
fn a_long_line_is_matched_of_its_first_characters_alone() {
    let script = format!(
        "printf 'START{}END\\n'; printf 'end\\n'; sleep 5",
        "x".repeat(lokyr_search::MOST_CHARS)
    );
    let session = triggered(&script, 200, triggers(&["START", "END"]));
    let found = matched_by(&session, "end");
    let triggered: Vec<usize> = found.iter().map(|found| found.trigger).collect();
    assert_eq!(triggered, [0]);
}

#[test]
fn line_feeds_through_a_line_wrapped_over_the_scrollback_hold_the_terminal_no_longer() {
    // A line of 2 MB of other characters than ASCII's, read of its cells,
    // wrapped over the whole scrollback, a trigger's text at its start;
    // then the cursor back at the top and line feeds down through it,
    // thousands of times: the line's rows end no line, and the frames'
    // lock is never held long.
    let script = r#"awk 'BEGIN { s = "error é "; for (i = 0; i < 18; i++) s = s s; printf "%s", s; for (i = 0; i < 2000; i++) printf "\033[H\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n"; printf "\033[24;1Hend\n" }'; sleep 5"#;
    let session = triggered(script, 80, triggers(&["error"]));
    let start = Instant::now();
    let _ = matched_by(&session, "end");
    assert!(
        start.elapsed() < Duration::from_secs(10),
        "{:?}",
        start.elapsed()
    );
}

#[test]
fn the_triggers_queue_of_a_matcher_that_lags_stays_bounded() {
    // The matcher's thread held, as a slow one, under a flood of lines in
    // many slices, which goes on until some go unmatched: past the queue's
    // batches, the others are counted, the session going on; let go, it
    // matches what it holds.
    let stop = std::env::temp_dir().join(format!("lokyr-session-flood-{}", std::process::id()));
    let _ = std::fs::remove_file(&stop);
    let script = format!(
        r"read go; i=0; until [ -e '{}' ]; do printf 'error: %04d\n' $i; i=$((i+1)); done; printf 'lines:%d end\n' $i; sleep 5",
        stop.display()
    );
    let session = triggered(&script, 80, triggers(&["error"]));
    session.shared.matcher_held.store(true, Ordering::Release);
    session.write(b"\r".to_vec());
    wait_for(&session, "a batch unmatched", |_| {
        session.unmatched_batches() > 0
    });
    std::fs::write(&stop, "").unwrap();
    wait_for(&session, "end", |terminal| shows(terminal, " end"));
    session.shared.matcher_held.store(false, Ordering::Release);
    let found = matched_by(&session, " end");
    let _ = std::fs::remove_file(&stop);
    let terminal = session.lock();
    let lines: usize = (0..terminal.rows())
        .find_map(|y| {
            let row = terminal.row_text(y);
            row.strip_prefix("lines:")?
                .strip_suffix(" end")?
                .parse()
                .ok()
        })
        .unwrap();
    assert!(
        !found.is_empty() && found.len() < lines,
        "{} of {lines}",
        found.len()
    );
}

#[test]
fn a_trigger_s_flood_leaves_room_for_another_s_match() {
    // Thousands of lines that one trigger matches in a burst, and one of
    // the other's among them: the other's match comes, each trigger kept
    // to its share of the room.
    let script = r#"awk 'BEGIN { for (i = 0; i < 3000; i++) { printf "info %d\n", i; if (i == 2500) printf "error here\n" } }'; printf 'end\n'; sleep 5"#;
    let session = triggered(script, 80, triggers(&["info", "error"]));
    // The room bounds the matches that wait at once, each take of them: a
    // matcher that lags behind the output fills it again after a take.
    wait_for(&session, "end", |terminal| shows(terminal, "end"));
    let mut found = Vec::new();
    let mut quiet = Instant::now();
    while quiet.elapsed() < Duration::from_millis(200) {
        let taken = session.take_trigger_matches();
        assert!(
            taken.len() <= crate::MOST_TRIGGER_MATCHES,
            "{}",
            taken.len()
        );
        if taken.is_empty() {
            thread::sleep(Duration::from_millis(10));
        } else {
            found.extend(taken);
            quiet = Instant::now();
        }
    }
    let errors = found.iter().filter(|found| found.trigger == 1).count();
    // Unless the matcher lagged, as under a load of other tests, and its
    // queue left a batch unmatched, which may be the one of the error.
    if session.unmatched_batches() == 0 {
        assert_eq!(errors, 1, "{} matches", found.len());
    }
}

#[test]
fn each_trigger_keeps_its_share_of_the_room() {
    let triggers = triggers(&["info", "error", "warning"]).unwrap();
    let waiting = |trigger: usize| TriggerMatch {
        trigger,
        epoch: 0,
        alternate: false,
        start: (0, 0),
        end: (0, 0),
        groups: Vec::new(),
        line: String::new(),
        text: String::new(),
    };
    // Of three triggers, 341 each; the first's 340 waiting, one more.
    let pending: Vec<TriggerMatch> = (0..340).map(|_| waiting(0)).collect();
    let mut shares = crate::Shares::of(&triggers, &pending);
    assert!(shares.keep(0));
    assert!(!shares.keep(0));
    // The others' whole.
    assert!((0..341).all(|_| shares.keep(1)));
    assert!(!shares.keep(1));
    assert!(shares.keep(2));
    // Of no such trigger: none.
    assert!(!shares.keep(3));
}

#[test]
fn lines_of_no_match_and_a_session_of_no_trigger_match_nothing() {
    let script = r"printf 'nothing\nhere\n'; printf 'end\n'; sleep 5";
    let session = triggered(script, 80, triggers(&["error"]));
    assert!(matched_by(&session, "end").is_empty());
    let script = r"printf 'error\n'; printf 'end\n'; sleep 5";
    let session = triggered(script, 80, None);
    assert!(matched_by(&session, "end").is_empty());
}

#[test]
fn triggers_set_later_match_the_lines_that_complete_from_then() {
    let script = r"printf 'error: old\n'; read go; printf 'error: new\n'; printf 'end\n'; sleep 5";
    let session = triggered(script, 80, None);
    wait_for(&session, "the first line", |terminal| {
        shows(terminal, "error: old")
    });
    session.set_triggers(triggers(&["error: (\\w+)"]));
    session.write(b"\r".to_vec());
    let found = matched_by(&session, "end");
    let groups: Vec<&[Option<String>]> = found.iter().map(|found| &found.groups[..]).collect();
    assert_eq!(groups, [&[Some("new".to_owned())]]);
    // None matches no more.
    session.set_triggers(None);
    assert!(session.take_trigger_matches().is_empty());
}

#[test]
fn the_alternate_screen_s_lines_are_not_matched() {
    // A full-screen program's page, of the alternate screen: the primary
    // screen's line alone.
    let script = r"printf 'error: primary\n'; printf '\033[?1049herror: alternate\nmore\n'; printf 'end\n'; sleep 5";
    let session = triggered(script, 80, triggers(&["error: (\\w+)"]));
    let found = matched_by(&session, "end");
    let seen: Vec<(bool, Option<String>)> = found
        .into_iter()
        .map(|found| (found.alternate, found.groups[0].clone()))
        .collect();
    assert_eq!(seen, [(false, Some("primary".to_owned()))]);
}

#[test]
fn the_lines_that_stream_at_the_bottom_are_matched_of_their_texts_at_their_rows() {
    // A screen of 5 rows, full: the lines after scroll it, each on a row
    // that the scroll left blank, of colors and a line that wraps.
    let script = r"for n in 1 2 3 4 5 6 7 8; do echo $n; done; printf '\033[31merror\033[0m: fast\n'; printf '%s error: wrapped\n' 0123456789012345678; echo end; sleep 5";
    let mut options = sh(script);
    options.pty.size.cols = 20;
    options.pty.size.rows = 5;
    options.triggers = triggers(&["error: (\\w+)"]);
    let session = Session::spawn(&options, || {}).unwrap();
    let found = matched_by(&session, "end");
    let groups: Vec<Option<String>> = found.iter().map(|found| found.groups[0].clone()).collect();
    assert_eq!(
        groups,
        [Some("fast".to_owned()), Some("wrapped".to_owned())]
    );
    // Each match at its row and columns, as the cells read now.
    let terminal = session.lock();
    for found in &found {
        let rows = usize::try_from(found.end.1 - found.start.1 + 1).unwrap();
        let read: String = terminal
            .read_rows(found.start.1, rows)
            .iter()
            .map(|row| row.text.clone())
            .collect();
        let start = usize::from(found.start.0);
        let end = (rows - 1) * 20 + usize::from(found.end.0);
        assert!(read[start..=end].starts_with("error: "), "{read:?}");
    }
}

/// The recorded session of tmux's control mode `n`, as `tmux -CC` wrote
/// it, from its start to its end.
fn control_recording(n: u32) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../tmux/tests/data/control-mode-{n}.bin"))
}

/// The control mode's events, taken as they come, ten seconds at most,
/// until `done` holds of those taken.
fn control_events_until(
    session: &Session,
    what: &str,
    done: impl Fn(&[ControlEvent]) -> bool,
) -> Vec<ControlEvent> {
    let start = Instant::now();
    let mut events = Vec::new();
    loop {
        events.extend(session.take_control_events());
        if done(&events) {
            return events;
        }
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "{what} never came, of {events:?}"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

fn ended(events: &[ControlEvent]) -> bool {
    events.last() == Some(&ControlEvent::Ended)
}

#[test]
fn a_recorded_control_mode_reaches_its_client_and_none_of_it_the_grid() {
    let path = control_recording(1);
    let script = format!(
        r#"printf 'before\r\n'; cat '{}'; printf 'after\r\n\033[1mbold\033[0m\r\n'; exec sleep 60"#,
        path.display()
    );
    let session = Session::spawn(&sh(&script), || {}).unwrap();
    let events = control_events_until(&session, "the control mode's end", ended);
    wait_for(&session, "the output after it", |terminal| {
        shows(terminal, "bold")
    });
    // Its events are the client's of the same bytes, none of them asked,
    // between its start and its end, but the panes' output, which goes to
    // their own terminals, and the lines that tell the owner nothing.
    let bytes = std::fs::read(&path).unwrap();
    let tmux = &bytes[b"\x1bP1000p".len()..];
    let mut client = lokyr_tmux::Client::<u64>::new();
    let mut expected = vec![ControlEvent::Started];
    client.feed(tmux, |event| {
        if !matches!(
            event,
            lokyr_tmux::Event::Notification(
                lokyr_tmux::Notification::Output { .. }
                    | lokyr_tmux::Notification::ExtendedOutput { .. }
            ) | lokyr_tmux::Event::Unasked(_)
                | lokyr_tmux::Event::Malformed { .. }
                | lokyr_tmux::Event::Stray(_)
        ) {
            expected.push(ControlEvent::Told(event));
        }
    });
    expected.push(ControlEvent::Ended);
    assert_eq!(events, expected);
    assert!(matches!(
        &events[events.len() - 2],
        ControlEvent::Told(lokyr_tmux::Event::Notification(
            lokyr_tmux::Notification::Exit { .. }
        ))
    ));
    // The grid shows the output around it, the string terminator taken.
    let terminal = session.lock();
    assert!(shows(&terminal, "before"));
    assert!(shows(&terminal, "after"));
    assert!(
        (0..terminal.rows()).all(|y| !terminal.row_text(y).contains('%')),
        "a line of tmux's reached the grid"
    );
    assert!(!session.in_control_mode());
}

#[test]
fn a_control_mode_takes_tmux_s_commands_alone() {
    // A tmux of one command: it echoes the line it reads as its reply,
    // then exits, and the shell reads input again.
    let script = r#"stty -echo; printf '\033P1000p%%begin 1 1 0\r\n%%end 1 1 0\r\n'; IFS= read -r line; printf '%%begin 2 2 1\r\n%s\r\n%%end 2 2 1\r\n%%exit\r\n\033\\' "$line"; stty echo; exec cat"#;
    let session = Session::spawn(&sh(script), || {}).unwrap();
    control_events_until(&session, "the control mode's start", |events| {
        events.contains(&ControlEvent::Started)
    });
    assert!(session.in_control_mode());
    // The keys, a paste and the terminal's replies never reach tmux.
    session.send("typed\n");
    session.paste("pasted\n");
    session.focus(true);
    let tag = session
        .send_tmux(&lokyr_tmux::Command::detach_client())
        .unwrap();
    let events = control_events_until(&session, "the control mode's end", ended);
    let reply = events.iter().find_map(|event| match event {
        ControlEvent::Told(lokyr_tmux::Event::Reply { tag: of, reply }) if *of == tag => {
            Some(reply)
        }
        _ => None,
    });
    assert_eq!(
        reply.map(|reply| reply.lines.clone()),
        Some(vec![b"detach-client".to_vec()])
    );
    assert!(!session.in_control_mode());
    assert_eq!(
        session.send_tmux(&lokyr_tmux::Command::detach_client()),
        None
    );
    // The shell's program takes the keys again.
    session.send("again\n");
    wait_for(&session, "the keys after the control mode", |terminal| {
        shows(terminal, "again")
    });
    assert!(!shows(&session.lock(), "typed"));
}

#[test]
fn a_program_that_prints_tmux_s_start_alone_is_written_no_command() {
    // As `cat` of a file of it: the start, then the end once a file is
    // there, of no first block; then a line read, which the keys give.
    let go = std::env::temp_dir().join(format!("lokyr-start-alone-{}", std::process::id()));
    let _ = std::fs::remove_file(&go);
    let script = format!(
        r#"stty -echo; printf '\033P1000p'; while [ ! -e '{}' ]; do sleep 0.05; done; printf '%%exit\r\n\033\\'; IFS= read -r line; printf 'got:%s\n' "$line"; exec sleep 60"#,
        go.display()
    );
    let session = Session::spawn(&sh(&script), || {}).unwrap();
    control_events_until(&session, "the control mode's start", |events| {
        events.contains(&ControlEvent::Started)
    });
    assert!(session.send_tmux(&lokyr_tmux::Command::version()).is_some());
    std::fs::write(&go, b"").unwrap();
    control_events_until(&session, "the control mode's end", ended);
    session.send("after\n");
    wait_for(&session, "the line read", |terminal| {
        shows(terminal, "got:")
    });
    assert!(shows(&session.lock(), "got:after"));
    let _ = std::fs::remove_file(&go);
}

#[test]
fn a_control_mode_whose_start_ends_a_read_starts_all_the_same() {
    // A tmux that writes the start alone, then its first block once a
    // file is there, which the test makes as the start came: the read
    // ends with the start.
    let go = std::env::temp_dir().join(format!("lokyr-start-read-{}", std::process::id()));
    let _ = std::fs::remove_file(&go);
    let script = format!(
        r#"stty -echo; printf '\033P1000p'; while [ ! -e '{}' ]; do sleep 0.05; done; printf '%%begin 1 0 0\r\n%%end 1 0 0\r\n'; IFS= read -r line; printf '%%session-changed $1 work\r\n%%exit\r\n\033\\'; stty echo; exec cat"#,
        go.display()
    );
    let session = Session::spawn(&sh(&script), || {}).unwrap();
    control_events_until(&session, "the control mode's start", |events| {
        events.contains(&ControlEvent::Started)
    });
    session
        .send_tmux(&lokyr_tmux::Command::detach_client())
        .unwrap();
    std::fs::write(&go, b"").unwrap();
    let events = control_events_until(&session, "the control mode's end", ended);
    assert!(
        events.iter().any(|event| matches!(
            event,
            ControlEvent::Told(lokyr_tmux::Event::Notification(
                lokyr_tmux::Notification::SessionChanged { name, .. }
            )) if name == "work"
        )),
        "{events:?}"
    );
    session.send("after\n");
    wait_for(&session, "the keys after the control mode", |terminal| {
        shows(terminal, "after")
    });
    assert!(!shows(&session.lock(), "%"));
    let _ = std::fs::remove_file(&go);
}

#[test]
fn an_end_of_lokyr_s_side_gives_the_terminal_the_line_s_start() {
    // A control mode whose client was killed: the shell's prompt comes of
    // no line's end, and tmux never writes `%exit`.
    let script = r#"printf '\033P1000p%%output %%1 a\r\nbash$ '; exec sleep 60"#;
    let session = Session::spawn(&sh(script), || {}).unwrap();
    control_events_until(&session, "the control mode's start", |events| {
        events.contains(&ControlEvent::Started)
    });
    // The pane's output read, and the prompt after it with it.
    let (pane, source, _, _) = of_source(&sh(""));
    session.route_tmux_pane(lokyr_tmux::PaneId(1), source);
    wait_for(&pane, "the pane's output", |terminal| shows(terminal, "a"));
    assert!(session.end_control_mode());
    control_events_until(&session, "the control mode's end", ended);
    wait_for(&session, "the prompt", |terminal| shows(terminal, "bash$"));
    assert!(!session.end_control_mode(), "none under way");
    // The terminal's echo of the keys, which reach the program again.
    session.send("x");
    wait_for(&session, "the echo", |terminal| shows(terminal, "bash$ x"));
}

#[test]
fn the_output_s_end_ends_the_control_mode() {
    let session =
        Session::spawn(&sh(r#"printf '\033P1000p%%sessions-changed\r\n'"#), || {}).unwrap();
    let events = control_events_until(&session, "the control mode's end", ended);
    assert_eq!(
        events,
        [
            ControlEvent::Started,
            ControlEvent::Told(lokyr_tmux::Event::Notification(
                lokyr_tmux::Notification::SessionsChanged
            )),
            ControlEvent::Ended,
        ]
    );
    wait_for(&session, "the end", |_| session.has_ended());
}

#[test]
fn a_tmux_pane_s_output_reaches_its_own_terminal_and_its_keys_go_back_as_send_keys() {
    // A tmux of one pane, which prints in it each command that it reads.
    let script = r#"stty -echo; printf '\033P1000p%%begin 1 0 0\r\n%%end 1 0 0\r\n%%output %%1 held\\015\\012\r\n'; while IFS= read -r line; do printf '%%output %%1 %s\\015\\012\r\n' "$line"; done"#;
    let gateway = Session::spawn(&sh(script), || {}).unwrap();
    control_events_until(&gateway, "the control mode's start", |events| {
        events.contains(&ControlEvent::Started)
    });
    let pane = lokyr_tmux::PaneId(1);
    let input = gateway.tmux_input(pane).unwrap();
    let (session, source) = Session::of_source(&sh(""), input, |_| {}, || {}).unwrap();
    gateway.route_tmux_pane(pane, source);
    wait_for(&session, "the output held for it", |terminal| {
        shows(terminal, "held")
    });
    // What is written before a flush goes in one command.
    let mut writes = gateway.tmux_input(pane).unwrap();
    writes.write_all(b"a").unwrap();
    writes.write_all(b"b").unwrap();
    writes.flush().unwrap();
    wait_for(&session, "the writes as one command", |terminal| {
        shows(terminal, "send-keys -H -t %1 61 62")
    });
    // The pane's keys, as its terminal sends them.
    session.send("hi");
    wait_for(&session, "its keys as tmux read them", |terminal| {
        shows(terminal, "send-keys -H -t %1 68 69")
    });
    assert!(!shows(&gateway.lock(), "held"));
    // The control mode's end ends the pane's output, and its input.
    assert!(gateway.end_control_mode());
    wait_for(&session, "the pane's end", |_| session.has_ended());
    assert!(gateway.tmux_input(pane).is_none());
    writes.write_all(b"c").unwrap_err();
}

#[test]
fn a_tmux_pane_takes_its_new_size_between_its_output_before_and_after() {
    // A tmux of one pane, its prompt marked, whose window a new layout
    // narrows, then whose shell draws its prompt again of it, once the
    // pane is routed, as a command tells.
    let layout = lokyr_tmux::Layout {
        root: lokyr_tmux::Cell {
            width: 60,
            height: 10,
            x: 0,
            y: 0,
            kind: lokyr_tmux::Kind::Pane(lokyr_tmux::PaneId(1)),
        },
    };
    let script = format!(
        r#"stty -echo; printf '\033P1000p%%begin 1 0 0\r\n%%end 1 0 0\r\n'; IFS= read -r line; printf '%%output %%1 \\033]133;A\\007one$ \\033]133;B\\007\r\n%%layout-change @0 {layout} {layout} *\r\n%%output %%1 \\033]133;A\\007two$ \\033]133;B\\007\r\n'; exec sleep 60"#
    );
    let gateway = Session::spawn(&sh(&script), || {}).unwrap();
    control_events_until(&gateway, "the control mode's start", |events| {
        events.contains(&ControlEvent::Started)
    });
    let (pane, source, _, _) = of_source(&sh(""));
    assert_ne!(pane.lock().cols(), 60);
    gateway.route_tmux_pane(lokyr_tmux::PaneId(1), source);
    gateway
        .send_tmux(&lokyr_tmux::Command::list_windows())
        .unwrap();
    wait_for(&pane, "the prompt drawn again", |terminal| {
        shows(terminal, "two$")
    });
    // The prompt before the size was cleared as of a PTY's resize, and the
    // one drawn after it kept.
    let terminal = pane.lock();
    assert_eq!((terminal.cols(), terminal.rows()), (60, 10));
    assert!(!shows(&terminal, "one$"));
}

#[test]
fn a_captured_tmux_pane_shows_its_history_and_screen_before_its_output_after() {
    // A tmux of a pane of 20 columns and 3 rows, of two rows of history,
    // whose program printed `lost` as the capture's commands came, which
    // the capture holds, and `after` once it was taken, at its cursor.
    let script = r#"stty -echo; printf '\033P1000p%%begin 1 0 0\r\n%%end 1 0 0\r\n'; IFS= read -r a; IFS= read -r b; IFS= read -r c; IFS= read -r d; printf '%%output %%1 lost\r\n%%begin 1 1 1\r\n20 3 2 0 4294967295 4294967295 4 2 0 2 1 default 0 0 0 0 0 0 0 0 0 0 0 1\r\n%%end 1 1 1\r\n%%begin 1 2 1\r\nold one\r\nold two\r\n%%end 1 2 1\r\n%%begin 1 3 1\r\n\r\n%%end 1 3 1\r\n%%begin 1 4 1\r\ntop\r\n\033[1mmid\033[0m\r\nend\r\n%%end 1 4 1\r\n%%output %%1 after\r\n'; exec sleep 60"#;
    let gateway = Session::spawn(&sh(script), || {}).unwrap();
    control_events_until(&gateway, "the control mode's start", |events| {
        events.contains(&ControlEvent::Started)
    });
    let mut options = sh("");
    options.pty.size = Size {
        cols: 20,
        rows: 3,
        ..options.pty.size
    };
    // Captured before it is routed, as the attach's listing has it.
    let (pane, source, _, _) = of_source(&options);
    assert!(gateway.capture_tmux_pane(lokyr_tmux::PaneId(1), 20));
    gateway.route_tmux_pane(lokyr_tmux::PaneId(1), source);
    wait_for(&pane, "the output after the capture", |terminal| {
        shows(terminal, "after")
    });
    let terminal = pane.lock();
    let rows: Vec<String> = (0..3).map(|y| terminal.row_text(y)).collect();
    assert_eq!(rows, ["top", "mid", "end after"]);
    assert_eq!((terminal.cursor().x, terminal.cursor().y), (9, 2));
    // The history above the screen, of the pane's own scrollback.
    let mut kept = Terminal::new(20, 10, terminal::Options::default());
    Parser::new().advance(&mut kept, &terminal.archive(usize::MAX));
    let kept: Vec<String> = (0..5).map(|y| kept.row_text(y)).collect();
    assert_eq!(kept, ["old one", "old two", "top", "mid", "end after"]);
    drop(terminal);
    // None of the capture's replies told.
    let events = gateway.take_control_events();
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, ControlEvent::Told(lokyr_tmux::Event::Reply { .. }))),
        "{events:?}"
    );
}

#[test]
fn a_tmux_pane_s_keys_wait_for_room_in_a_full_queue() {
    // A tmux that reads none of its input until a file is there.
    let go = std::env::temp_dir().join(format!("lokyr-full-{}", std::process::id()));
    let _ = std::fs::remove_file(&go);
    let script = format!(
        r#"stty raw -echo; printf '\033P1000p%%begin 1 0 0\r\n%%end 1 0 0\r\n'; while [ ! -e '{}' ]; do sleep 0.05; done; exec cat > /dev/null"#,
        go.display()
    );
    let gateway = Session::spawn(&sh(&script), || {}).unwrap();
    control_events_until(&gateway, "the control mode's start", |events| {
        events.contains(&ControlEvent::Started)
    });
    // The writer held on the first, the second fills the queue.
    let queue = &gateway.shared.queue;
    queue.push_command(vec![b'x'; 1 << 20]);
    queue.push_command(vec![b'x'; crate::queue::COMMAND_BYTES]);
    assert!(!queue.has_room(64));
    let mut writes = gateway.tmux_input(lokyr_tmux::PaneId(1)).unwrap();
    let typed = thread::spawn(move || {
        writes.write_all(b"a")?;
        writes.flush()
    });
    // Read, the queue has room again, and the keys go.
    std::fs::write(&go, b"").unwrap();
    typed.join().unwrap().unwrap();
    let _ = std::fs::remove_file(&go);
}

#[test]
fn a_paused_tmux_pane_goes_on_and_shows_its_screens_as_tmux_has_them() {
    // A tmux of a pane of 20 columns and 3 rows, which it paused after
    // four lines, and which, once it goes on, printed `dropped` as the
    // capture's commands came, then `after` once it was taken; it tells
    // the pane's size that its route asks, and writes the commands that
    // it read after to a file.
    let read = std::env::temp_dir().join(format!("lokyr-paused-{}", std::process::id()));
    let _ = std::fs::remove_file(&read);
    let script = format!(
        r#"stty -echo; printf '\033P1000p%%begin 1 0 0\r\n%%end 1 0 0\r\n%%output %%1 one\\015\\012two\\015\\012three\\015\\012four\r\n%%pause %%1\r\n'; IFS= read -r line; printf '%%begin 1 1 1\r\n%%1 20 3\r\n%%end 1 1 1\r\n'; for i in 1 2 3 4 5; do IFS= read -r line; printf '%s\n' "$line" >> '{}'; done; printf '%%begin 1 1 1\r\n%%end 1 1 1\r\n%%continue %%1\r\n%%output %%1 dropped\r\n%%begin 1 2 1\r\n20 3 50 0 4294967295 4294967295 4 1 0 2 1 default 0 0 0 0 0 0 0 0 0 0 0 1\r\n%%end 1 2 1\r\n%%begin 1 3 1\r\nhistory\r\n%%end 1 3 1\r\n%%begin 1 4 1\r\n\r\n%%end 1 4 1\r\n%%begin 1 5 1\r\nnow\r\nhere\r\n%%end 1 5 1\r\n%%output %%1 after\r\n'; exec sleep 60"#,
        read.display()
    );
    let gateway = Session::spawn(&sh(&script), || {}).unwrap();
    control_events_until(&gateway, "the pause", |events| {
        events.contains(&ControlEvent::Told(lokyr_tmux::Event::Notification(
            lokyr_tmux::Notification::Pause {
                pane: lokyr_tmux::PaneId(1),
            },
        )))
    });
    let mut options = sh("");
    options.pty.size = Size {
        cols: 20,
        rows: 3,
        ..options.pty.size
    };
    let (pane, source, _, _) = of_source(&options);
    gateway.route_tmux_pane(lokyr_tmux::PaneId(1), source);
    wait_for(&pane, "the output before the pause", |terminal| {
        shows(terminal, "four")
    });
    assert!(gateway.continue_tmux_pane(lokyr_tmux::PaneId(1), 20));
    wait_for(&pane, "the output after the capture", |terminal| {
        shows(terminal, "after")
    });
    let terminal = pane.lock();
    let rows: Vec<String> = (0..3).map(|y| terminal.row_text(y)).collect();
    assert_eq!(rows, ["now", "hereafter", ""]);
    // What the terminal showed before is its history still, the screen
    // that the pause left above tmux's; tmux's history is not drawn again.
    let mut kept = Terminal::new(20, 10, terminal::Options::default());
    Parser::new().advance(&mut kept, &terminal.archive(usize::MAX));
    let kept: Vec<String> = (0..10).map(|y| kept.row_text(y)).collect();
    let kept = kept.join("|");
    assert!(kept.starts_with("one|two|three|four|"), "{kept}");
    assert!(kept.contains("now|hereafter"), "{kept}");
    assert!(
        !kept.contains("dropped") && !kept.contains("history"),
        "{kept}"
    );
    drop(terminal);
    let commands = std::fs::read_to_string(&read).unwrap();
    let _ = std::fs::remove_file(&read);
    let commands: Vec<&str> = commands.lines().collect();
    assert_eq!(commands[0], "refresh-client -A '%1:continue'");
    assert_eq!(commands[2], "capture-pane -p -e -C -J -t %1 -S -1 -E -1");
}

#[test]
fn the_control_mode_s_end_shows_its_owner_s_line_before_the_prompt() {
    // A tmux that exits as it reads a command, of a reason, after which
    // the shell's prompt comes.
    let script = r#"stty -echo; printf '\033P1000p%%begin 1 0 0\r\n%%end 1 0 0\r\n%%session-changed $1 work\r\n'; IFS= read -r line; printf '%%begin 1 1 1\r\n%%end 1 1 1\r\n%%exit server exited\r\n\033\\'; printf 'bash$ '; exec sleep 60"#;
    let session = Session::spawn(&sh(script), || {}).unwrap();
    control_events_until(&session, "the control mode's start", |events| {
        events.contains(&ControlEvent::Started)
    });
    // Given before what ends it.
    session.set_control_end_line(Some("tmux: work ended".to_owned()));
    session
        .send_tmux(&lokyr_tmux::Command::detach_client())
        .unwrap();
    control_events_until(&session, "the control mode's end", ended);
    wait_for(&session, "the prompt", |terminal| shows(terminal, "bash$"));
    let terminal = session.lock();
    assert_eq!(terminal.row_text(0), "[tmux: work ended (server exited)]");
    assert_eq!(terminal.row_text(1), "bash$");
}

/// The captures of tmux 3.8a's recording 5, by its commands' tags: the
/// terminal that each pane's capture draws, of 80 columns and 24 rows.
fn captured_of_recording_5() -> [Terminal; 2] {
    let bytes = std::fs::read(control_recording(5)).unwrap();
    let bytes = &bytes[b"\x1bP1000p".len()..bytes.len() - b"\x1b\\".len()];
    let mut client = lokyr_tmux::Client::new();
    // Its thirteen commands, of the recording's own lines.
    for tag in 0..13_u64 {
        client.send(&lokyr_tmux::Command::list_windows(), tag);
    }
    let mut replies = std::collections::BTreeMap::new();
    client.feed(bytes, |event| {
        if let lokyr_tmux::Event::Reply { tag, reply } = event {
            replies.insert(tag, reply);
        }
    });
    [5, 9].map(|first: u64| {
        let replies: Vec<_> = (first..first + 4)
            .map(|tag| replies[&tag].clone())
            .collect();
        let mut terminal = Terminal::new(80, 24, terminal::Options::default());
        terminal.feed(&lokyr_tmux::drawn(&replies).unwrap());
        terminal
    })
}

#[test]
fn a_capture_gives_a_terminal_tmux_s_history_screens_cursor_and_modes() {
    let [shell, program] = captured_of_recording_5();
    // A shell's pane: nine rows of history above its screen, its prompt
    // at the bottom, the cursor after it.
    assert_eq!(shell.scrollback_rows(), 9);
    assert!(!shell.is_alternate_screen());
    assert_eq!(shell.row_text(23), "$");
    assert_eq!((shell.cursor().x, shell.cursor().y), (2, 23));
    assert_eq!(shell.cursor_style(), None);
    assert_eq!(shell.input_modes(), terminal::InputModes::default());
    // A program's alternate screen, over the shell's screen that it saved.
    assert!(program.is_alternate_screen());
    assert_eq!(program.row_text(0), "vim-like");
    assert_eq!((program.cursor().x, program.cursor().y), (8, 6));
    assert_eq!(program.scroll_region(), (1, 19));
    assert_eq!(
        program.cursor_style(),
        Some(terminal::CursorStyle {
            shape: terminal::CursorShape::Bar,
            blinking: true,
        })
    );
    let modes = program.input_modes();
    assert!(modes.cursor_keys_application && modes.keypad_application);
    assert!(modes.bracketed_paste);
    assert_eq!(modes.mouse_tracking, terminal::MouseTracking::ButtonEvent);
    assert_eq!(modes.mouse_encoding, terminal::MouseEncoding::Sgr);
    let mut normal = program;
    normal.feed(b"\x1b[?1049l");
    assert!(!normal.is_alternate_screen());
    assert!(normal.row_text(0).starts_with("$ printf"));
    assert_eq!((normal.cursor().x, normal.cursor().y), (0, 2));
}

/// What a source's session writes, the input of its program, as its sink
/// takes it.
struct Sink(mpsc::Sender<Vec<u8>>);

impl Write for Sink {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .send(bytes.to_vec())
            .map_err(|_| io::Error::from(io::ErrorKind::BrokenPipe))?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A session of a source, of `options`' size, whose input comes out of
/// the receiver, and its new sizes out of the other.
fn of_source(
    options: &Options,
) -> (
    Session,
    Source,
    mpsc::Receiver<Vec<u8>>,
    mpsc::Receiver<Size>,
) {
    let (input, written) = mpsc::channel();
    let (sizes, told) = mpsc::channel();
    let sizes = Mutex::new(sizes);
    let (session, source) = Session::of_source(
        options,
        Sink(input),
        move |size| {
            let _ = lock(&sizes).send(size);
        },
        || {},
    )
    .unwrap();
    (session, source, written, told)
}

/// Takes what `written` gives, ten seconds at most, until it holds
/// `wanted`: what it took.
fn written_until(written: &mpsc::Receiver<Vec<u8>>, wanted: &[u8]) -> Vec<u8> {
    let start = Instant::now();
    let mut taken = Vec::new();
    while !taken.windows(wanted.len()).any(|window| window == wanted) {
        let left = Duration::from_secs(10).saturating_sub(start.elapsed());
        match written.recv_timeout(left) {
            Ok(bytes) => taken.extend(bytes),
            Err(_) => panic!(
                "{:?} never came, of {:?}",
                String::from_utf8_lossy(wanted),
                String::from_utf8_lossy(&taken)
            ),
        }
    }
    taken
}

#[test]
fn long_work_on_an_animation_hands_the_lock_over_within_a_slice() {
    let (session, source, _written, _told) = of_source(&sh(""));
    // An image of 128 by 128 pixels, and a second frame of it.
    let pixels = "////".repeat(128 * 128);
    let image = format!("\x1b_Ga=T,i=1,q=2,f=24,s=128,v=128,C=1;{pixels}\x1b\\");
    assert!(source.push(image.as_bytes()));
    assert!(source.push(b"\x1b_Ga=f,i=1,q=2,f=24,s=1,v=1,c=1;AAAA\x1b\\ready"));
    wait_for(&session, "the image", |terminal| shows(terminal, "ready"));
    // Each command goes over every pixel, and the lock is let go after 64
    // of them at most, however few bytes they are.
    let before = session.slices();
    let mut output = b"\x1b_Ga=c,i=1,q=2,r=1,c=2\x1b\\".repeat(70);
    output.extend_from_slice(b"done");
    assert!(output.len() < SLICE);
    assert!(source.push(&output));
    wait_for(&session, "the text after", |terminal| {
        shows(terminal, "readydone")
    });
    assert!(session.slices() - before >= 2);
}

#[test]
fn a_source_s_output_reaches_the_grid_and_its_end_tells_its_status() {
    let wakes = Arc::new(AtomicUsize::new(0));
    let (input, _written) = mpsc::channel();
    let (mut session, source) = {
        let wakes = Arc::clone(&wakes);
        Session::of_source(
            &sh(""),
            Sink(input),
            |_| {},
            move || {
                wakes.fetch_add(1, Ordering::SeqCst);
            },
        )
        .unwrap()
    };
    assert!(!session.has_pty());
    let first = b"one\r\n\x1b[1mtwo";
    assert!(source.push(first));
    // More than a slice, in several pushes, which come whole and in order.
    let line = format!("{}\r\n", "x".repeat(79));
    for _ in 0..1000 {
        assert!(source.push(line.as_bytes()));
    }
    assert!(source.push(b"three"));
    wait_for(&session, "the output", |terminal| shows(terminal, "three"));
    assert_eq!(
        session.output_bytes(),
        (first.len() + 1000 * line.len() + "three".len()) as u64
    );
    assert!(wakes.load(Ordering::SeqCst) >= 1, "the output woke");
    // A terminal of no process tells none.
    assert_eq!(session.foreground_program(), None);
    assert_eq!(session.programs(), Vec::<String>::new());
    assert_eq!(session.foreground_group(), None);
    assert_eq!(session.terminal_device(), None);
    assert!(session.foreground_names().is_empty());
    assert_eq!(session.foreground_executable(), None);
    assert!(session.foreground_arguments().is_empty());
    assert!(session.foreground_process_names().is_empty());
    assert_eq!(session.foreground_directory(), None);
    assert_eq!(session.session_directory(), None);
    assert!(!session.hides_input());
    assert!(!session.has_ended());
    assert_eq!(session.exit().unwrap(), None);
    source.end(Some(Exit::Code(2)));
    let start = Instant::now();
    while !session.has_ended() {
        assert!(start.elapsed() < Duration::from_secs(10), "no end came");
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(session.exit().unwrap(), Some(Exit::Code(2)));
}

#[test]
fn a_dropped_source_ends_the_output_of_no_status() {
    let (mut session, source, _written, _told) = of_source(&sh(""));
    assert!(source.push(b"last words"));
    drop(source);
    let start = Instant::now();
    while !session.has_ended() {
        assert!(start.elapsed() < Duration::from_secs(10), "no end came");
        thread::sleep(Duration::from_millis(10));
    }
    // What came before the end is there.
    assert!(shows(&session.lock(), "last words"));
    assert_eq!(session.exit().unwrap(), None);
}

#[test]
fn a_source_s_keys_pastes_and_focus_reach_its_sink_and_its_terminal_answers_nothing() {
    let (session, source, written, _told) = of_source(&sh(""));
    let key = KeyEvent {
        key: Key::Char('a'),
        action: KeyAction::Press,
        mods: Mods::NONE,
        text: "a",
        unmodified: "a",
        base_layout: None,
    };
    session.key(&key, KeyOptions::default());
    written_until(&written, b"a");
    // A paste longer than one write, of no bracket.
    let paste = "b".repeat(3 * PASTE_CHUNK);
    session.paste(&paste);
    written_until(&written, paste.as_bytes());
    // A query of the program's, which the terminal that it runs under
    // answers, not this one; then bracketed paste, which the program
    // turned on.
    assert!(source.push(b"\x1b[c\x1b[6n\x1b]11;?\x07\x1b[?2004$p"));
    assert!(source.push(b"\x1b[?2004h\x1b[?1004h"));
    wait_for(&session, "bracketed paste", |terminal| {
        terminal.input_modes().bracketed_paste
    });
    session.paste("c");
    let taken = written_until(&written, b"\x1b[200~c\x1b[201~");
    assert_eq!(
        taken,
        b"\x1b[200~c\x1b[201~",
        "{:?}",
        String::from_utf8_lossy(&taken)
    );
    session.focus(true);
    written_until(&written, b"\x1b[I");
    session.send("text");
    written_until(&written, b"text");
}

#[test]
fn a_source_is_told_its_new_sizes() {
    let (session, _source, _written, told) = of_source(&sh(""));
    let size = |cols, rows| Size {
        cols,
        rows,
        width: 7,
        height: 15,
    };
    let next = || told.recv_timeout(Duration::from_secs(10)).unwrap();
    session.resize(size(100, 30)).unwrap();
    {
        let terminal = session.lock();
        assert_eq!((terminal.cols(), terminal.rows()), (100, 30));
    }
    assert_eq!(next(), size(100, 30));
    // The size alone, the grid resized first, as a live resize does.
    session.resize_pty(size(90, 20)).unwrap();
    assert_eq!(next(), size(90, 20));
    assert_eq!(session.lock().cols(), 100, "the grid stays");
    // Told again, as of the size told last.
    session.signal_resize().unwrap();
    assert_eq!(next(), size(90, 20));
}

#[test]
fn dropping_a_source_s_session_ends_its_threads() {
    let (session, source, written, _told) = of_source(&sh(""));
    assert!(source.push(b"ready"));
    wait_for(&session, "ready", |terminal| shows(terminal, "ready"));
    let shared = Arc::downgrade(&session.shared);
    drop(session);
    let start = Instant::now();
    while shared.upgrade().is_some() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "a thread is still there"
        );
        thread::sleep(Duration::from_millis(10));
    }
    // The source learns that no one reads it, and the writer has let its
    // sink go.
    assert!(!source.push(b"to no one"));
    assert!(matches!(
        written.recv_timeout(Duration::from_secs(10)),
        Err(mpsc::RecvTimeoutError::Disconnected)
    ));
}
