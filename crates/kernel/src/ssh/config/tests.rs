use super::*;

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
    // A file past its bound is read none of; one at it whole.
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
