use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

/// A node of `tailscale status --json`, of the fields that a look reads
/// and some that it does not.
fn node(name: &str, dns: &str, ips: &[&str], online: bool, seen: &str) -> serde_json::Value {
    serde_json::json!({
        "ID": "n1CNTRL",
        "PublicKey": "nodekey:0000",
        "HostName": name,
        "DNSName": dns,
        "OS": "linux",
        "UserID": 1,
        "TailscaleIPs": ips,
        "Relay": "fra",
        "Online": online,
        "LastSeen": seen,
        "ExitNode": false,
    })
}

/// A status of `state`, of this machine's node and the `peers`.
fn status(state: &str, peers: Vec<serde_json::Value>) -> Vec<u8> {
    let peers: serde_json::Map<String, serde_json::Value> = peers
        .into_iter()
        .enumerate()
        .map(|(at, peer)| (format!("nodekey:{at:04}"), peer))
        .collect();
    serde_json::to_vec(&serde_json::json!({
        "Version": "1.90.0",
        "TUN": false,
        "BackendState": state,
        "TailscaleIPs": ["100.64.0.1"],
        "Self": node("mac", "mac.tail0000.ts.net.", &["100.64.0.1"], true, "0001-01-01T00:00:00Z"),
        "MagicDNSSuffix": "tail0000.ts.net",
        "Peer": peers,
        "User": {"1": {"ID": 1, "LoginName": "someone@example.com"}},
    }))
    .unwrap()
}

#[test]
fn a_running_tailnet_lists_its_hosts_online_first_then_by_their_names() {
    let mut build = node(
        "build",
        "build.tail0000.ts.net.",
        &["100.64.0.2", "fd7a:115c:a1e0::2"],
        true,
        "2026-12-06T09:00:00Z",
    );
    build["Tags"] = serde_json::json!(["tag:server", "tag:ci"]);
    build["sshHostKeys"] = serde_json::json!(["ssh-ed25519 AAAA"]);
    let mut phone = node(
        "Phone",
        "phone.tail0000.ts.net.",
        &["100.64.0.3"],
        false,
        "2026-12-06T09:30:15.250Z",
    );
    phone["OS"] = serde_json::json!("iOS");
    let mut never = node("attic", "", &["100.64.0.4"], false, "0001-01-01T00:00:00Z");
    never["sshHostKeys"] = serde_json::json!([]);
    let tailnet = parse(&status("Running", vec![phone, never, build])).unwrap();
    assert_eq!(tailnet.state, TailnetState::Running);
    let this = tailnet.this.unwrap();
    assert_eq!(
        (this.name.as_str(), this.dns_name.as_deref()),
        ("mac", Some("mac.tail0000.ts.net"))
    );
    let names: Vec<&str> = tailnet
        .hosts
        .iter()
        .map(|host| host.name.as_str())
        .collect();
    assert_eq!(names, ["build", "attic", "Phone"]);
    assert_eq!(
        tailnet.hosts[0],
        TailnetHost {
            name: "build".to_owned(),
            dns_name: Some("build.tail0000.ts.net".to_owned()),
            addresses: vec!["100.64.0.2".to_owned(), "fd7a:115c:a1e0::2".to_owned()],
            os: Some("linux".to_owned()),
            online: true,
            // Of an online host, none.
            last_seen: None,
            ssh: true,
            tags: vec!["tag:server".to_owned(), "tag:ci".to_owned()],
        }
    );
    // A host never seen, of Go's zero time, of no MagicDNS name, and of
    // no SSH host key in its list.
    assert_eq!(
        (
            tailnet.hosts[1].last_seen,
            tailnet.hosts[1].dns_name.as_deref(),
            tailnet.hosts[1].ssh
        ),
        (None, None, false)
    );
    // An offline host's last time, to the millisecond.
    assert_eq!(tailnet.hosts[2].last_seen, Some(1_796_549_415_250));
    assert_eq!(tailnet.hosts[2].os.as_deref(), Some("iOS"));
    assert!(!tailnet.hosts[2].ssh && tailnet.hosts[2].tags.is_empty());
}

#[test]
fn a_tailnet_s_texts_are_cleaned_and_bounded_and_a_host_of_no_name_left_out() {
    let mut odd = node(
        "evil\u{202E}txt\u{7}",
        &format!("{}.ts.net.", "x".repeat(400)),
        &[],
        true,
        "",
    );
    odd["Tags"] = serde_json::json!((0..40).map(|n| format!("tag:{n}")).collect::<Vec<_>>());
    odd["TailscaleIPs"] = serde_json::Value::Null;
    let nameless = node("\u{200B} ", "", &["100.64.0.9"], true, "");
    let tailnet = parse(&status("Running", vec![odd, nameless])).unwrap();
    assert_eq!(tailnet.hosts.len(), 1);
    let host = &tailnet.hosts[0];
    assert_eq!(host.name, "eviltxt");
    assert_eq!(host.dns_name.as_ref().unwrap().chars().count(), MOST_TEXT);
    assert_eq!(host.tags.len(), MOST_EACH);
    assert!(host.addresses.is_empty());
    // A tailnet of more hosts than a look gives: the online ones first.
    let many: Vec<_> = (0..MOST_HOSTS + 5)
        .map(|n| node(&format!("h{n:05}"), "", &[], n % 2 == 0, ""))
        .collect();
    let tailnet = parse(&status("Running", many)).unwrap();
    assert_eq!(tailnet.hosts.len(), MOST_HOSTS);
    assert!(
        tailnet.hosts[..MOST_HOSTS.div_ceil(2)]
            .iter()
            .all(|host| host.online)
    );
}

#[test]
fn a_tailnet_that_does_not_run_tells_its_state_alone() {
    for (state, told) in [
        ("Stopped", TailnetState::Stopped),
        ("NeedsLogin", TailnetState::LoggedOut),
        ("NeedsMachineAuth", TailnetState::LoggedOut),
        ("NoState", TailnetState::Failed),
        ("Starting", TailnetState::Failed),
        ("Something", TailnetState::Failed),
    ] {
        let peer = node("build", "", &["100.64.0.2"], true, "");
        assert_eq!(
            parse(&status(state, vec![peer])),
            Some(Tailnet {
                state: told,
                ..Tailnet::default()
            }),
            "{state}"
        );
    }
    // A status of no peers, as a stopped daemon's may be.
    assert_eq!(
        parse(br#"{"BackendState": "Running", "Self": null, "Peer": null}"#),
        Some(Tailnet {
            state: TailnetState::Running,
            ..Tailnet::default()
        })
    );
    // Not a status.
    for output in [&b"Tailscale is stopped."[..], b"", b"{}", b"[1]"] {
        assert_eq!(parse(output), None, "{:?}", String::from_utf8_lossy(output));
    }
}

#[test]
fn the_statuses_that_tailscale_wrote_on_macos_read_as_their_states() {
    // Recorded of Tailscale 1.106 on macOS, its names, addresses and keys
    // made up.
    let running = parse(include_bytes!("running.json")).unwrap();
    assert_eq!(running.state, TailnetState::Running);
    assert_eq!(
        running.this,
        Some(TailnetHost {
            name: "this-mac".to_owned(),
            dns_name: Some("node-1.tailnet-0000.ts.net".to_owned()),
            addresses: vec!["100.64.0.1".to_owned(), "fd7a:115c:a1e0::1".to_owned()],
            os: Some("macOS".to_owned()),
            online: true,
            last_seen: None,
            ssh: false,
            tags: Vec::new(),
        })
    );
    assert_eq!(
        running.hosts,
        [TailnetHost {
            name: "linux-2".to_owned(),
            dns_name: Some("node-2.tailnet-0000.ts.net".to_owned()),
            addresses: vec!["100.64.0.4".to_owned(), "fd7a:115c:a1e0::2".to_owned()],
            os: Some("linux".to_owned()),
            online: true,
            last_seen: None,
            // Of Tailscale SSH, its host keys.
            ssh: true,
            tags: Vec::new(),
        }]
    );
    for name in [
        "linux-2",
        "node-2",
        "node-2.tailnet-0000.ts.net.",
        "100.64.0.4",
    ] {
        assert_eq!(
            peer_of(&running, name).map(|peer| peer.name.as_str()),
            Some("linux-2"),
            "{name}"
        );
    }
    assert_eq!(peer_of(&running, "this-mac"), None);
    // Stopped, it still lists its peers, which a look leaves out.
    let stopped = parse(include_bytes!("stopped.json")).unwrap();
    assert_eq!(
        stopped,
        Tailnet {
            state: TailnetState::Stopped,
            ..Tailnet::default()
        }
    );
    let logged_out = parse(include_bytes!("logged-out.json")).unwrap();
    assert_eq!(
        logged_out,
        Tailnet {
            state: TailnetState::LoggedOut,
            ..Tailnet::default()
        }
    );
}

#[test]
fn a_time_is_read_as_go_writes_it_and_none_before_1970() {
    for (time, millis) in [
        ("1970-01-01T00:00:00Z", Some(0)),
        ("2026-12-06T09:30:15Z", Some(1_796_549_415_000)),
        ("2026-12-06T09:30:15.250Z", Some(1_796_549_415_250)),
        ("2026-12-06T09:30:15.2Z", Some(1_796_549_415_200)),
        ("2026-12-06T09:30:15.123456789Z", Some(1_796_549_415_123)),
        ("2026-12-06T10:30:15+01:00", Some(1_796_549_415_000)),
        ("2026-12-06T04:00:15-05:30", Some(1_796_549_415_000)),
        ("2024-02-29T00:00:00Z", Some(1_709_164_800_000)),
        ("2016-12-31T23:59:60Z", Some(1_483_228_800_000)),
        ("0001-01-01T00:00:00Z", None),
        ("2026-12-06 09:30:15Z", None),
        ("2026-13-06T09:30:15Z", None),
        ("2026-12-06T09:30:15", None),
        ("2026-12-06T09:30:15.Z", None),
        ("2026-12-06T09:30:15+0100", None),
        ("2026-12-06T09:30:15+01:00x", None),
        ("2026-12-06T24:30:15Z", None),
        ("", None),
        ("é026-12-06T09:30:15Z", None),
    ] {
        assert_eq!(milliseconds(time), millis, "{time}");
    }
}

#[test]
fn a_pane_s_host_names_its_peer_by_its_name_its_magic_dns_name_or_an_address() {
    let host = |name: &str, dns: Option<&str>, addresses: &[&str]| TailnetHost {
        name: name.to_owned(),
        dns_name: dns.map(str::to_owned),
        addresses: addresses
            .iter()
            .map(|&address| address.to_owned())
            .collect(),
        ..TailnetHost::default()
    };
    let tailnet = Tailnet {
        state: TailnetState::Running,
        this: Some(host("mac", Some("mac.tail0000.ts.net"), &["100.64.0.1"])),
        hosts: vec![
            host(
                "build",
                Some("build-1.tail0000.ts.net"),
                &["100.64.0.2", "fd7a:115c:a1e0::2"],
            ),
            host("pi", None, &["100.64.0.3"]),
            // A MagicDNS name of an empty first label, as a malformed
            // status may give: no empty name finds it.
            host("odd", Some(".tail0000.ts.net"), &[]),
        ],
    };
    let found = |name: &str| peer_of(&tailnet, name).map(|peer| peer.name.as_str());
    for (name, peer) in [
        ("build", Some("build")),
        ("BUILD", Some("build")),
        ("build-1", Some("build")),
        ("build-1.tail0000.ts.net", Some("build")),
        ("Build-1.Tail0000.TS.net.", Some("build")),
        ("100.64.0.2", Some("build")),
        ("FD7A:115C:A1E0::2", Some("build")),
        ("[fd7a:115c:a1e0::2]", Some("build")),
        ("pi", Some("pi")),
        ("100.64.0.3", Some("pi")),
        // This Mac's own, a part of a name and nothing: none.
        ("mac", None),
        ("100.64.0.1", None),
        ("tail0000.ts.net", None),
        ("buil", None),
        ("", None),
        (".", None),
    ] {
        assert_eq!(found(name), peer, "{name:?}");
    }
}

#[test]
fn a_name_that_two_peers_answer_to_names_neither() {
    let host = |name: &str, dns: &str, address: &str| TailnetHost {
        name: name.to_owned(),
        dns_name: Some(dns.to_owned()),
        addresses: vec![address.to_owned()],
        ..TailnetHost::default()
    };
    let tailnet = Tailnet {
        state: TailnetState::Running,
        this: None,
        hosts: vec![
            // Two devices of one OS host name, which MagicDNS names apart,
            // `pi-1.` sorting before `pi.`.
            host("raspberrypi", "pi-1.tail0000.ts.net", "100.64.0.11"),
            host("raspberrypi", "pi.tail0000.ts.net", "100.64.0.10"),
            // A device renamed in the admin console, of its OS host name
            // still, and another whose MagicDNS name that name is.
            host("build", "ci-runner.tail0000.ts.net", "100.64.0.20"),
            host("builder", "build.tail0000.ts.net", "100.64.0.21"),
            // Two tailnets' shared devices of one label.
            host("box", "box.tail0000.ts.net", "100.64.0.30"),
            host("box-shared", "box.other1111.ts.net", "100.64.0.31"),
        ],
    };
    let found = |name: &str| peer_of(&tailnet, name).map(|peer| peer.addresses[0].as_str());
    for (name, peer) in [
        ("pi", Some("100.64.0.10")),
        ("pi-1", Some("100.64.0.11")),
        ("raspberrypi", None),
        ("build", Some("100.64.0.21")),
        ("ci-runner", Some("100.64.0.20")),
        ("box", None),
        ("box.tail0000.ts.net", Some("100.64.0.30")),
        ("box.other1111.ts.net", Some("100.64.0.31")),
        ("100.64.0.31", Some("100.64.0.31")),
        ("box-shared", Some("100.64.0.31")),
    ] {
        assert_eq!(found(name), peer, "{name:?}");
    }
    assert_eq!(shown_name(&tailnet.hosts[0]), "pi-1");
    assert_eq!(
        shown_name(&TailnetHost {
            name: "named".to_owned(),
            ..TailnetHost::default()
        }),
        "named"
    );
    // A MagicDNS name of no first label names the device by its system's.
    assert_eq!(
        shown_name(&TailnetHost {
            name: "named".to_owned(),
            dns_name: Some(".tail1234.ts.net".to_owned()),
            ..TailnetHost::default()
        }),
        "named"
    );
}

#[test]
fn a_pane_s_peer_is_the_one_that_its_names_agree_on() {
    use crate::ssh::Destination;
    use crate::workspace::RemoteHost;
    let host = |name: &str, address: &str| TailnetHost {
        name: name.to_owned(),
        dns_name: Some(format!("{name}.tail0000.ts.net")),
        addresses: vec![address.to_owned()],
        ..TailnetHost::default()
    };
    let tailnet = Tailnet {
        state: TailnetState::Running,
        this: None,
        hosts: vec![host("jump", "100.64.0.1"), host("inner", "100.64.0.2")],
    };
    let remote = |ssh: Option<&str>, told: Option<&str>| RemoteHost {
        told: told.map(str::to_owned),
        ssh: ssh.map(|host| Destination {
            user: None,
            host: host.to_owned(),
        }),
    };
    let found =
        |ssh, told| peer_of_remote(&tailnet, &remote(ssh, told)).map(|peer| peer.name.as_str());
    // Either name alone, or both of one device.
    assert_eq!(found(Some("jump"), None), Some("jump"));
    assert_eq!(found(None, Some("inner")), Some("inner"));
    assert_eq!(
        found(Some("jump"), Some("JUMP.tail0000.ts.net")),
        Some("jump")
    );
    // An alias of ssh's config, no device's name: the told one's.
    assert_eq!(found(Some("work"), Some("inner")), Some("inner"));
    // Nested sessions, or a told name of another device: none.
    assert_eq!(found(Some("jump"), Some("inner")), None);
    assert_eq!(found(Some("elsewhere"), Some("nowhere")), None);
    // A session within one to a device, to a host of no device's name,
    // which tells it: none, as the files would go to the first.
    assert_eq!(found(Some("jump"), Some("nas")), None);
    assert_eq!(found(None, Some("nas")), None);
    // A shell's whole name of its system, of which the device's keeps the
    // first label: the device, alone or as ssh's destination names it.
    assert_eq!(found(None, Some("Inner.local")), Some("inner"));
    assert_eq!(found(Some("inner"), Some("inner.local")), Some("inner"));
    assert_eq!(
        found(Some("100.64.0.1"), Some("jump.corp.example.com")),
        Some("jump")
    );
    // A nested host's whole name, of no device of its first label, or of
    // another device than ssh's: none still.
    assert_eq!(found(Some("jump"), Some("nas.corp.example.com")), None);
    assert_eq!(found(Some("jump"), Some("inner.corp.example.com")), None);
    // An address that finds no device is looked up of no label.
    let numbered = Tailnet {
        hosts: vec![host("100", "100.64.0.9")],
        ..tailnet.clone()
    };
    let told = remote(None, Some("100.64.0.3"));
    assert!(peer_of_remote(&numbered, &told).is_none());
    assert!(peer_of_remote(&numbered, &remote(None, Some("100.lan"))).is_some());
}

/// A folder of its own for a test's files, emptied first.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("lokyr-tailnet-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// A script at `place` of `body`, executable or not.
#[cfg(unix)]
fn script(place: &Path, body: &str, executable: bool) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(place, format!("#!/bin/sh\n{body}\n")).unwrap();
    let mode = if executable { 0o755 } else { 0o644 };
    std::fs::set_permissions(place, std::fs::Permissions::from_mode(mode)).unwrap();
}

#[cfg(unix)]
#[test]
fn the_command_line_is_found_on_the_path_then_at_its_places() {
    let root = folder("find");
    for name in ["empty", "plain", "runs", "place"] {
        std::fs::create_dir_all(root.join(name)).unwrap();
    }
    script(&root.join("plain").join(TAILSCALE), "", false);
    script(&root.join("runs").join(TAILSCALE), "", true);
    script(&root.join("place").join("Tailscale"), "", true);
    let path = |folders: &[&str]| {
        std::env::join_paths(folders.iter().map(|folder| {
            if folder.starts_with('/') {
                PathBuf::from(folder)
            } else {
                root.join(folder)
            }
        }))
        .unwrap()
    };
    let place = root.join("place").join("Tailscale");
    let place = place.to_str().unwrap();
    // The first that may run, a file of no mode to run skipped.
    assert_eq!(
        find(Some(&path(&["empty", "plain", "runs"])), &[place]),
        Some(root.join("runs").join(TAILSCALE))
    );
    // None on the `PATH`, a relative folder of it skipped: its places.
    assert_eq!(
        find(Some(&path(&["empty", "plain"])), &[place]),
        Some(PathBuf::from(place))
    );
    // A relative folder that names the one that has it, from whatever the
    // folder that the test runs in: skipped.
    let runs = root.join("runs");
    let relative = PathBuf::from("../".repeat(64)).join(runs.strip_prefix("/").unwrap());
    let relative = std::env::join_paths([relative]).unwrap();
    let missing = root.join("nowhere");
    assert_eq!(find(Some(&relative), &[missing.to_str().unwrap()]), None);
    assert_eq!(find(None, &[]), None);
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_look_runs_the_command_line_of_its_status_and_reads_it_whatever_its_exit() {
    let root = folder("look");
    let cli = root.join(TAILSCALE);
    let run = |body: &str| {
        script(&cli, body, true);
        look_with(Some(&cli), Duration::from_secs(10))
    };
    // None installed.
    assert_eq!(look_with(None, DEADLINE).state, TailnetState::Missing);
    // Its status, of its arguments; a stopped one's, of an exit of 1.
    let running =
        String::from_utf8(status("Running", vec![node("pi", "", &[], true, "")])).unwrap();
    std::fs::write(root.join("running.json"), &running).unwrap();
    let body = format!(
        r#"[ "$*" = "status --json" ] || exit 2; cat '{}'"#,
        root.join("running.json").display()
    );
    let tailnet = run(&body);
    assert_eq!(
        (tailnet.state, tailnet.hosts.len()),
        (TailnetState::Running, 1)
    );
    let stopped = r#"echo '{"BackendState": "Stopped"}'; exit 1"#;
    assert_eq!(run(stopped).state, TailnetState::Stopped);
    // A failure of no status, an error alone, or a text that is none.
    for body in [
        "echo 'failed to connect to local tailscaled' >&2; exit 1",
        "echo 'Tailscale is stopped.'",
        "exit 0",
    ] {
        assert_eq!(run(body).state, TailnetState::Failed, "{body}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_look_stops_a_command_line_past_its_deadline_or_its_bound() {
    let root = folder("stop");
    let cli = root.join(TAILSCALE);
    // One that never ends, a child of its own holding its output open
    // too: stopped at its deadline, the look failed.
    script(&cli, "sleep 30 & exec sleep 30", true);
    let start = Instant::now();
    let tailnet = look_with(Some(&cli), Duration::from_millis(200));
    assert_eq!(tailnet.state, TailnetState::Failed);
    assert!(
        start.elapsed() < Duration::from_secs(20),
        "{:?}",
        start.elapsed()
    );
    // One that tells a status, then hangs: stopped, its output not taken.
    script(
        &cli,
        r#"echo '{"BackendState": "Stopped"}'; exec sleep 30"#,
        true,
    );
    let tailnet = look_with(Some(&cli), Duration::from_millis(200));
    assert_eq!(tailnet.state, TailnetState::Failed);
    // One that writes without end: stopped past the bound.
    script(&cli, "exec yes '{\"BackendState\": \"Running\"}'", true);
    let tailnet = look_with(Some(&cli), Duration::from_secs(30));
    assert_eq!(tailnet.state, TailnetState::Failed);
    // A status as long as the bound is read whole.
    let pad = |length: usize| {
        format!(
            "{{\"BackendState\": \"Stopped\", \"Pad\": \"{}\"}}",
            "x".repeat(length)
        )
    };
    let padded = pad(MOST_OUTPUT - pad(0).len());
    assert_eq!(padded.len(), MOST_OUTPUT);
    std::fs::write(root.join("padded.json"), &padded).unwrap();
    script(
        &cli,
        &format!("cat '{}'", root.join("padded.json").display()),
        true,
    );
    assert_eq!(
        look_with(Some(&cli), Duration::from_secs(30)).state,
        TailnetState::Stopped
    );
    std::fs::write(root.join("padded.json"), format!("{padded} ")).unwrap();
    assert_eq!(
        look_with(Some(&cli), Duration::from_secs(30)).state,
        TailnetState::Failed
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// A cache of a reader that counts its looks, names its tailnet's one host
/// after the look's count, and waits for `gate` while `slow` holds, its
/// looks holding `fresh`.
fn counted(fresh: Duration) -> (Cache, Arc<AtomicUsize>, mpsc::Sender<()>, Arc<AtomicUsize>) {
    let count = Arc::new(AtomicUsize::new(0));
    let slow = Arc::new(AtomicUsize::new(0));
    let (open, gate) = mpsc::channel::<()>();
    let gate = Mutex::new(gate);
    let (counting, slowing) = (Arc::clone(&count), Arc::clone(&slow));
    let mut cache = Cache::with_reader(move || {
        let n = counting.fetch_add(1, Ordering::SeqCst) + 1;
        if slowing.load(Ordering::SeqCst) == 1 {
            let _ = gate.lock().unwrap().recv();
        }
        Tailnet {
            state: TailnetState::Running,
            this: None,
            hosts: vec![TailnetHost {
                name: format!("look#{n}"),
                ..TailnetHost::default()
            }],
        }
    });
    cache.fresh = fresh;
    (cache, count, open, slow)
}

/// The name of the one host of `cache`'s answer, none of a state
/// `unknown`.
fn named(tailnet: &Tailnet) -> Option<String> {
    tailnet.hosts.first().map(|host| host.name.clone())
}

/// Asks `cache` until its one host is `name`, as its thread ends.
fn until(cache: &Cache, name: &str) -> Tailnet {
    let start = Instant::now();
    loop {
        let tailnet = cache.hosts();
        if named(&tailnet).as_deref() == Some(name) {
            return tailnet;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{tailnet:?}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Waits until `count` looks started, as the cache's thread runs.
fn started(count: &AtomicUsize, looks: usize) {
    let start = Instant::now();
    while count.load(Ordering::SeqCst) < looks {
        assert!(start.elapsed() < Duration::from_secs(10), "{count:?}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn the_cache_looks_on_ask_alone_and_answers_of_its_last_look_at_once() {
    let (cache, count, open, slow) = counted(Duration::from_secs(1));
    // Nothing runs before an ask, whatever the time.
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(count.load(Ordering::SeqCst), 0);
    // The first ask waits not for its look: a state `unknown`, until it
    // ends.
    slow.store(1, Ordering::SeqCst);
    assert_eq!(cache.hosts(), Tailnet::default());
    started(&count, 1);
    assert_eq!(cache.hosts(), Tailnet::default());
    slow.store(0, Ordering::SeqCst);
    open.send(()).unwrap();
    until(&cache, "look#1");
    let looked_at = Instant::now();
    // Fresh, an ask looks not anew, of an ask within the second that a
    // stalled machine may let go by.
    assert_eq!(named(&cache.hosts()).as_deref(), Some("look#1"));
    if looked_at.elapsed() < Duration::from_millis(900) {
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }
    // Stale, an ask takes the last look at once and looks anew.
    std::thread::sleep(Duration::from_millis(1100));
    assert_eq!(named(&cache.hosts()).as_deref(), Some("look#1"));
    until(&cache, "look#2");
    // A look that waits, as of a daemon that answers late: the asks take
    // the last look at once, and start no other while it runs.
    slow.store(1, Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(1100));
    let asked = Instant::now();
    assert_eq!(named(&cache.hosts()).as_deref(), Some("look#2"));
    assert!(asked.elapsed() < Duration::from_secs(1));
    started(&count, 3);
    assert_eq!(named(&cache.hosts()).as_deref(), Some("look#2"));
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(count.load(Ordering::SeqCst), 3);
    slow.store(0, Ordering::SeqCst);
    open.send(()).unwrap();
    until(&cache, "look#3");
    // Left alone, it looks no more.
    std::thread::sleep(Duration::from_millis(1100));
    assert_eq!(count.load(Ordering::SeqCst), 3);
}
