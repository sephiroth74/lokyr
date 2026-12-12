use super::*;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A home of its own for a test, emptied first, and its ssh folder.
fn home(name: &str) -> (PathBuf, PathBuf) {
    let home = std::env::temp_dir().join(format!("lokyr-ssh-config-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let ssh = home.join(".ssh");
    std::fs::create_dir_all(ssh.join("conf.d")).unwrap();
    (home, ssh)
}

#[test]
fn a_config_s_hosts_are_its_host_lines_names_but_patterns_of_its_includes_too() {
    let (home, ssh) = home("hosts");
    let long = "h".repeat(MOST_NAME + 1);
    let longest = "l".repeat(MOST_NAME);
    let config = format!(
        "# Hosts of the tests.\n\
         Host build build-2 *.example.com !bad ?rm\n\
         \x20   HostName 10.0.0.2\n\
         Host=pi\n\
         Host \"with space\" 'quoted' back\\ slash\n\
         host Lower\n\
         \tHOST BUILD\n\
         Host comment # trailing words\n\
         Host bell\x07\n\
         Host {long} {longest} \"\"\n\
         Match host x exec \"touch {}\"\n\
         HostName matched\n\
         include conf.d/*\n\
         INCLUDE ~/.ssh/extra\n\
         Include {}\n\
         Include ../outside conf.d/../extra\n\
         Include {}\n\
         Include missing\n\
         Host last\n",
        home.join("touched").display(),
        ssh.join("absolute").display(),
        home.join("outside").display(),
    );
    std::fs::write(ssh.join("config"), config).unwrap();
    std::fs::write(ssh.join("conf.d/a.conf"), "Host alpha\n").unwrap();
    // A cycle of includes, which stops at its depth.
    std::fs::write(
        ssh.join("conf.d/b.conf"),
        "Host beta\nInclude conf.d/b.conf\n",
    )
    .unwrap();
    std::fs::write(ssh.join("conf.d/.hidden"), "Host hidden\n").unwrap();
    std::fs::write(ssh.join("extra"), "Host extra\n").unwrap();
    std::fs::write(ssh.join("absolute"), "Host absolute\n").unwrap();
    std::fs::write(home.join("outside"), "Host outside\n").unwrap();
    assert_eq!(
        hosts(&ssh),
        [
            "build",
            "build-2",
            "pi",
            "with space",
            "quoted",
            "back slash",
            "Lower",
            "comment",
            longest.as_str(),
            "alpha",
            "beta",
            "extra",
            "absolute",
            "last",
        ]
    );
    // No line of the config ran.
    assert!(!home.join("touched").exists());
    // No config: none.
    std::fs::remove_file(ssh.join("config")).unwrap();
    assert!(hosts(&ssh).is_empty());
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn a_config_s_read_is_bounded_in_its_files_their_sizes_and_its_hosts() {
    let (home, ssh) = home("bounds");
    // A file past its bound is read none of, its read stopping there; one
    // at it whole.
    let filler = |length: usize, host: &str| {
        let line = format!("Host {host}\n");
        format!("{line}{}", "#".repeat(length - line.len()))
    };
    let most = usize::try_from(MOST_BYTES).unwrap();
    std::fs::write(ssh.join("whole"), filler(most, "whole")).unwrap();
    std::fs::write(ssh.join("past"), filler(most + 1, "past")).unwrap();
    std::fs::write(ssh.join("config"), "Include whole past\n").unwrap();
    assert_eq!(hosts(&ssh), ["whole"]);
    // Of more hosts than a read gives: the first ones.
    let many: String = (0..MOST_HOSTS + 10)
        .map(|n| format!("Host h{n}\n"))
        .collect();
    std::fs::write(ssh.join("config"), many).unwrap();
    let found = hosts(&ssh);
    assert_eq!(found.len(), MOST_HOSTS);
    assert_eq!(found.last().unwrap(), &format!("h{}", MOST_HOSTS - 1));
    // Of more files than a read takes: the first ones.
    let includes: String = (0..MOST_FILES + 10)
        .map(|n| {
            std::fs::write(ssh.join(format!("conf.d/{n:03}")), format!("Host f{n}\n")).unwrap();
            format!("Include conf.d/{n:03}\n")
        })
        .collect();
    std::fs::write(ssh.join("config"), includes).unwrap();
    let found = hosts(&ssh);
    assert_eq!(found.len(), MOST_FILES - 1);
    assert_eq!(found.last().unwrap(), &format!("f{}", MOST_FILES - 2));
    // A folder named as a file: none.
    std::fs::write(ssh.join("config"), "Include conf.d\nHost after\n").unwrap();
    assert_eq!(hosts(&ssh), ["after"]);
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn a_line_splits_as_ssh_splits_it() {
    let line = line_of;
    let owned = |keyword: &str, arguments: &[&str]| {
        Some((
            keyword.to_owned(),
            arguments.iter().map(|&a| a.to_owned()).collect::<Vec<_>>(),
        ))
    };
    assert_eq!(line("Host a b"), owned("Host", &["a", "b"]));
    assert_eq!(line("  Host=a"), owned("Host", &["a"]));
    assert_eq!(line("Host = a"), owned("Host", &["a"]));
    assert_eq!(line("Host\t\"a b\"  c"), owned("Host", &["a b", "c"]));
    assert_eq!(
        line("Host 'a \\b' \"c \\\"d\""),
        owned("Host", &["a \\b", "c \"d"])
    );
    assert_eq!(line("Host a#b #c"), owned("Host", &["a#b"]));
    assert_eq!(line("Host"), owned("Host", &[]));
    assert_eq!(line("# Host a"), None);
    assert_eq!(line("   "), None);
}

#[test]
fn a_glob_s_wildcards_match_as_ssh_s_glob() {
    for (pattern, name, matches) in [
        ("*", "", true),
        ("*", "a.conf", true),
        ("*.conf", "a.conf", true),
        ("*.conf", "a.conf.bak", false),
        ("a?c", "abc", true),
        ("a?c", "ac", false),
        ("a*b*c", "a-b-b-c", true),
        ("a*b*c", "a-b-b-d", false),
        ("a**", "a", true),
        ("abc", "abc", true),
        ("abc", "abd", false),
        ("", "", true),
        ("", "a", false),
    ] {
        assert_eq!(wildcard(pattern, name), matches, "{pattern} {name}");
    }
}

#[test]
fn a_config_s_include_of_no_plain_file_is_left_unread() {
    let (home, ssh) = home("fifo");
    // A pipe that no one writes, whose read would wait for ever.
    let fifo = ssh.join("conf.d/pipe");
    let made = std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap();
    assert!(made.success());
    std::fs::write(ssh.join("config"), "Include conf.d/pipe\nHost after\n").unwrap();
    let (sent, read) = std::sync::mpsc::channel();
    let folder = ssh.clone();
    std::thread::spawn(move || sent.send(hosts(&folder)));
    assert_eq!(
        read.recv_timeout(std::time::Duration::from_secs(30)),
        Ok(vec!["after".to_owned()])
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// A cache of a reader that names each read by its folder and the reads'
/// count, and waits for `gate` of the folder `/slow`, its reads holding
/// `fresh`.
fn counted(
    fresh: Duration,
) -> (
    Cache,
    Arc<std::sync::atomic::AtomicUsize>,
    std::sync::mpsc::Sender<()>,
) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let count = Arc::new(AtomicUsize::new(0));
    let (open, gate) = std::sync::mpsc::channel::<()>();
    let gate = Mutex::new(gate);
    let counting = Arc::clone(&count);
    let mut cache = Cache::with_reader(move |folder: &Path| {
        let n = counting.fetch_add(1, Ordering::SeqCst) + 1;
        if folder == Path::new("/slow") {
            let _ = gate.lock().unwrap().recv();
        }
        vec![format!("{}#{n}", folder.display())]
    });
    cache.fresh = fresh;
    (cache, count, open)
}

/// Asks the hosts of `folder` until they are `first`, as the cache's
/// thread ends.
fn until(cache: &Cache, folder: &str, first: &str) -> Vec<String> {
    let start = Instant::now();
    loop {
        let hosts = cache.hosts(Path::new(folder));
        if hosts.first().map(String::as_str) == Some(first) {
            return hosts;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{hosts:?}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Waits until `count` reads started, as the cache's thread runs.
fn started(count: &std::sync::atomic::AtomicUsize, reads: usize) {
    let start = Instant::now();
    while count.load(std::sync::atomic::Ordering::SeqCst) < reads {
        assert!(start.elapsed() < Duration::from_secs(10), "{count:?}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn the_cache_answers_of_its_last_read_at_once_and_reads_anew_off_the_asking_thread() {
    use std::sync::atomic::Ordering;
    let (cache, count, open) = counted(Duration::from_secs(1));
    // A first read that waits, as of a config not on the Mac yet: the ask
    // takes no hosts once its short wait is over, and so do the asks while
    // it reads, which start no other.
    let asked = Instant::now();
    assert!(cache.hosts(Path::new("/slow")).is_empty());
    assert!(asked.elapsed() < Duration::from_secs(1));
    started(&count, 1);
    assert!(cache.hosts(Path::new("/slow")).is_empty());
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(count.load(Ordering::SeqCst), 1);
    // The read ends: the next asks take its hosts.
    open.send(()).unwrap();
    let read_at = Instant::now();
    assert_eq!(until(&cache, "/slow", "/slow#1"), ["/slow#1"]);
    // Fresh, an ask reads nothing anew, of an ask within the second that a
    // stalled machine may let go by.
    assert_eq!(cache.hosts(Path::new("/slow")), ["/slow#1"]);
    if read_at.elapsed() < Duration::from_millis(900) {
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }
    // Stale, an ask takes the last read at once, however long the next
    // takes, and reads anew.
    std::thread::sleep(Duration::from_millis(1100));
    let asked = Instant::now();
    assert_eq!(cache.hosts(Path::new("/slow")), ["/slow#1"]);
    assert!(asked.elapsed() < Duration::from_secs(1));
    started(&count, 2);
    open.send(()).unwrap();
    until(&cache, "/slow", "/slow#2");
    // Another folder: none of the last read's hosts, its own once read.
    assert_eq!(until(&cache, "/other", "/other#3"), ["/other#3"]);
}

#[test]
fn an_ask_past_the_last_read_s_freshness_waits_for_its_read_anew() {
    // Each read stale at once, and waited for whatever the load: each ask
    // of a config that reads quickly answers as it is now, as the hosts'
    // picker opened again after the config changed.
    let (mut cache, count, _open) = counted(Duration::ZERO);
    cache.wait = Duration::from_secs(10);
    assert_eq!(cache.hosts(Path::new("/quick")), ["/quick#1"]);
    assert_eq!(cache.hosts(Path::new("/quick")), ["/quick#2"]);
    assert_eq!(count.load(std::sync::atomic::Ordering::SeqCst), 2);
}
