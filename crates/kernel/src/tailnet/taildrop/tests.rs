use std::path::PathBuf;
use std::time::{Duration, Instant};

use super::*;

fn peer(name: &str, dns: Option<&str>, addresses: &[&str]) -> TailnetHost {
    TailnetHost {
        name: name.to_owned(),
        dns_name: dns.map(str::to_owned),
        addresses: addresses
            .iter()
            .map(|&address| address.to_owned())
            .collect(),
        ..TailnetHost::default()
    }
}

#[test]
fn a_peer_is_sent_to_of_its_first_ipv4_address_else_of_its_names() {
    let v4 = peer(
        "box",
        Some("box.tail.ts.net"),
        &["fd7a:115c::2", "100.64.0.2"],
    );
    assert_eq!(target(&v4).as_deref(), Some("100.64.0.2"));
    let v6 = peer("box", Some("box.tail.ts.net"), &["fd7a:115c::2"]);
    assert_eq!(target(&v6).as_deref(), Some("[fd7a:115c::2]"));
    let named = peer("box", Some("box.tail.ts.net"), &[]);
    assert_eq!(target(&named).as_deref(), Some("box.tail.ts.net"));
    assert_eq!(target(&peer("box", None, &[])).as_deref(), Some("box"));
    // What the command would read as another argument, or another host,
    // is never sent to.
    let odd = peer("-o x", Some("a b"), &["100.64.0.2 -x", "[::1]"]);
    assert_eq!(target(&odd), None);
    assert_eq!(target(&peer("", None, &[])), None);
    assert_eq!(target(&peer("a:b", None, &[])), None);
}

#[test]
fn a_send_s_hundredths_are_of_its_bytes_and_its_end() {
    let sent = |bytes, total, end| Sent { bytes, total, end };
    assert_eq!(sent(0, 0, None).percent(), 0);
    assert_eq!(sent(0, 0, Some(End::Sent)).percent(), 100);
    assert_eq!(sent(1, 3, None).percent(), 33);
    assert_eq!(sent(4, 3, None).percent(), 100);
    assert_eq!(sent(9, 3, None).percent(), 100);
    assert_eq!(sent(u64::MAX, u64::MAX, None).percent(), 100);
}

/// A folder of its own for a test's files, emptied first.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("lokyr-taildrop-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// A command line at `root` of `body`, which `$0`'s folder holds, once
/// the system runs it.
#[cfg(unix)]
fn command_line(root: &Path, body: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let place = root.join("tailscale");
    std::fs::write(
        &place,
        format!("#!/bin/sh\n[ \"$1\" = ready ] && exit 0\ncd \"$(dirname \"$0\")\"\n{body}\n"),
    )
    .unwrap();
    std::fs::set_permissions(&place, std::fs::Permissions::from_mode(0o755)).unwrap();
    // A file just written is busy while another test's fork holds it open:
    // the test goes on once the system runs it.
    let start = Instant::now();
    while let Err(error) = std::process::Command::new(&place).arg("ready").status() {
        assert_eq!(error.kind(), std::io::ErrorKind::ExecutableFileBusy);
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(5));
    }
    place
}

/// How `sending` ended, as its thread ends it.
fn ended(sending: &Sending) -> Sent {
    let start = Instant::now();
    loop {
        let sent = sending.sent();
        if sent.end.is_some() {
            return sent;
        }
        assert!(start.elapsed() < Duration::from_secs(20), "{sent:?}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[cfg(unix)]
#[test]
fn files_go_one_after_the_other_through_the_command_s_input_each_by_its_name() {
    let root = folder("send");
    // Each call's arguments, a line, and its input whole, in a file of
    // its own.
    let cli = command_line(
        &root,
        r#"echo "$*" >> calls; n=$(wc -l < calls | tr -d ' '); cat > "got-$n""#,
    );
    let files = root.join("files");
    std::fs::create_dir_all(&files).unwrap();
    let big: Vec<u8> = (0..300_000u32).map(|n| (n % 251) as u8).collect();
    std::fs::write(files.join("notes.txt"), "hello\n").unwrap();
    std::fs::write(files.join("big file.bin"), &big).unwrap();
    std::fs::write(files.join("empty"), "").unwrap();
    let sent = ended(&send(
        &cli,
        "100.64.0.2",
        &[
            files.join("notes.txt"),
            files.join("big file.bin"),
            files.join("empty"),
        ],
    ));
    assert_eq!(
        sent,
        Sent {
            bytes: 300_006,
            total: 300_006,
            end: Some(End::Sent),
        }
    );
    assert_eq!(sent.percent(), 100);
    assert_eq!(
        std::fs::read_to_string(root.join("calls")).unwrap(),
        "file cp --name=notes.txt - 100.64.0.2:\n\
         file cp --name=big file.bin - 100.64.0.2:\n\
         file cp --name=empty - 100.64.0.2:\n"
    );
    assert_eq!(std::fs::read(root.join("got-1")).unwrap(), b"hello\n");
    assert_eq!(std::fs::read(root.join("got-2")).unwrap(), big);
    assert_eq!(std::fs::read(root.join("got-3")).unwrap(), b"");
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_file_that_does_not_go_ends_the_send_of_the_command_s_last_line() {
    let root = folder("fail");
    // The second file fails, of the command's last line, coloured.
    let cli = command_line(
        &root,
        r#"cat > /dev/null; echo "$*" >> calls
case "$*" in *b.txt*) printf 'trying\n\033[31mcan'"'"'t send to 100.64.0.9: no such peer\033[0m\n\n' >&2; exit 1;; esac"#,
    );
    let files = root.join("files");
    std::fs::create_dir_all(&files).unwrap();
    for name in ["a.txt", "b.txt", "c.txt"] {
        std::fs::write(files.join(name), name).unwrap();
    }
    let paths: Vec<PathBuf> = ["a.txt", "b.txt", "c.txt"]
        .iter()
        .map(|name| files.join(name))
        .collect();
    let sent = ended(&send(&cli, "100.64.0.9", &paths));
    assert_eq!(
        sent.end,
        Some(End::Failed(
            "can't send to 100.64.0.9: no such peer".to_owned()
        ))
    );
    assert_eq!(
        std::fs::read_to_string(root.join("calls"))
            .unwrap()
            .lines()
            .count(),
        2
    );
    // A command that ends of no word tells its status.
    let quiet = command_line(&root, "cat > /dev/null; exit 3");
    let sent = ended(&send(&quiet, "100.64.0.9", &paths[..1]));
    let Some(End::Failed(why)) = sent.end else {
        panic!("{sent:?}");
    };
    assert!(why.starts_with("a.txt: ") && why.contains('3'), "{why}");
    // A long word is cut.
    let long = command_line(&root, "cat > /dev/null; printf '%0999d\\n' 0 >&2; exit 1");
    let sent = ended(&send(&long, "100.64.0.9", &paths[..1]));
    let Some(End::Failed(why)) = sent.end else {
        panic!("{sent:?}");
    };
    assert_eq!(why.chars().count(), MOST_REASON + 1, "{why}");
    assert!(why.ends_with('…'), "{why}");
    // A file that is not there fails before any command runs.
    let _ = std::fs::remove_file(root.join("calls"));
    let sent = send(
        &cli,
        "100.64.0.9",
        &[files.join("a.txt"), files.join("gone")],
    )
    .sent();
    let Some(End::Failed(why)) = sent.end else {
        panic!("{sent:?}");
    };
    assert!(why.starts_with("gone: "), "{why}");
    assert!(!root.join("calls").exists());
    // No command at all.
    let sent = ended(&send(&root.join("none"), "100.64.0.9", &paths[..1]));
    assert!(matches!(sent.end, Some(End::Failed(_))), "{sent:?}");
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_stop_ends_the_command_before_its_file_s_end_and_the_files_after_it() {
    let root = folder("stop");
    // A command that takes its input slowly and tells that it ended it.
    let cli = command_line(
        &root,
        r#"echo "$*" >> calls; sleep 30 & wait; cat > /dev/null; echo whole >> ended"#,
    );
    let files = root.join("files");
    std::fs::create_dir_all(&files).unwrap();
    std::fs::write(files.join("big"), vec![7; 4 << 20]).unwrap();
    std::fs::write(files.join("next"), "next").unwrap();
    let sending = send(&cli, "box", &[files.join("big"), files.join("next")]);
    // The shell makes `calls` as it opens it, before it writes its line,
    // which a stop in between would leave out: the line whole first.
    let start = Instant::now();
    while !std::fs::read_to_string(root.join("calls")).is_ok_and(|calls| calls.ends_with('\n')) {
        assert!(start.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(5));
    }
    sending.stop();
    let sent = ended(&sending);
    assert_eq!(sent.end, Some(End::Stopped));
    assert!(sent.bytes < sent.total, "{sent:?}");
    assert!(sent.percent() < 100);
    assert_eq!(
        std::fs::read_to_string(root.join("calls")).unwrap(),
        "file cp --name=big - box:\n"
    );
    assert!(!root.join("ended").exists());
    // A stop before the command starts runs none.
    let sending = send(&cli, "box", &[files.join("next")]);
    sending.stop();
    assert_eq!(ended(&sending).end, Some(End::Stopped));
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_file_that_fails_as_it_is_read_never_goes_cut_short() {
    let root = folder("unread");
    // A folder opens and fails as it is read: the command, stopped first,
    // never takes an end of its input as the file's.
    let cli = command_line(&root, r#"cat > /dev/null; echo whole >> ended"#);
    let sent = ended(&send(&cli, "box", &[root.join(".")]));
    let Some(End::Failed(why)) = sent.end else {
        panic!("{sent:?}");
    };
    assert!(why.to_lowercase().contains("directory"), "{why}");
    assert!(!root.join("ended").exists());
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_stop_right_after_a_file_s_end_starts_no_command_after_it() {
    let root = folder("between");
    let cli = command_line(
        &root,
        r#"echo "$*" >> calls; cat > "got-$(wc -l < calls | tr -d ' ')""#,
    );
    let files = root.join("files");
    std::fs::create_dir_all(&files).unwrap();
    std::fs::write(files.join("first"), "first").unwrap();
    std::fs::write(files.join("next"), "next").unwrap();
    // Stopped as the first file's command ended, before the next starts.
    let sending = Sending::default();
    sending.lock().between = Some(Sending::stop);
    let sending = start(
        sending,
        &cli,
        "box",
        &[files.join("first"), files.join("next")],
    );
    let sent = ended(&sending);
    assert_eq!(sent.end, Some(End::Stopped));
    assert_eq!(sent.bytes, 5);
    assert_eq!(sending.lock().commands, 1);
    assert_eq!(
        std::fs::read_to_string(root.join("calls")).unwrap(),
        "file cp --name=first - box:\n"
    );
    assert_eq!(std::fs::read(root.join("got-1")).unwrap(), b"first");
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_send_ends_with_its_command_whatever_holds_its_errors_open() {
    let root = folder("held");
    // A process that the command leaves behind holds its error output
    // open, as one that the app started meanwhile may: the send ends of
    // the command's own end, of what it told.
    let cli = command_line(
        &root,
        r#"cat > got; sleep 30 & echo $! >> lingering
case "$*" in *bad*) echo "can't send: no such peer" >&2; exit 1;; esac"#,
    );
    let files = root.join("files");
    std::fs::create_dir_all(&files).unwrap();
    std::fs::write(files.join("good"), "good").unwrap();
    std::fs::write(files.join("bad"), "bad").unwrap();
    let sent = ended(&send(&cli, "box", &[files.join("good")]));
    assert_eq!(sent.end, Some(End::Sent));
    let sent = ended(&send(&cli, "box", &[files.join("bad")]));
    assert_eq!(
        sent.end,
        Some(End::Failed("can't send: no such peer".to_owned()))
    );
    let lingering = std::fs::read_to_string(root.join("lingering")).unwrap();
    for pid in lingering.split_whitespace() {
        let _ = std::process::Command::new("kill").arg(pid).status();
    }
    let _ = std::fs::remove_dir_all(&root);
}
