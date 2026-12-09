use super::*;

fn args(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

/// The config of the integration on, of `ignored` hosts.
fn terminal(on: bool, ignored: &[&str]) -> TerminalConfig {
    TerminalConfig {
        ssh_integration: on,
        ssh_hosts_ignored: ignored.iter().map(|&host| host.to_owned()).collect(),
        ..TerminalConfig::default()
    }
}

fn target(hostname: &str) -> Target {
    Target {
        hostname: hostname.to_owned(),
        user: "me".to_owned(),
        port: "22".to_owned(),
        jump: None,
        proxy: None,
        alias: None,
    }
}

#[test]
fn an_interactive_session_is_one_destination_of_no_command_nor_option_of_no_terminal() {
    for (line, destination) in [
        ("host", Some(0)),
        ("me@host", Some(0)),
        ("-p 2222 host", Some(2)),
        ("-p2222 host", Some(1)),
        ("-i ~/.ssh/key -o ServerAliveInterval=30 host", Some(4)),
        ("-4Av host", Some(1)),
        ("-t host", Some(1)),
        ("-J jump host", Some(2)),
        ("host -p 2222", Some(0)),
        ("-L 8080:localhost:80 host", Some(2)),
        ("-- host", Some(1)),
    ] {
        assert_eq!(session(&args(line)), destination, "{line}");
    }
    // A remote command, no terminal, a forward, the config, a query, a
    // control command, the background, no input, a subsystem, no
    // destination.
    for line in [
        "host ls",
        "host -- ls",
        "-- host -v",
        "-t host vim notes",
        "-T host",
        "-N -L 8080:localhost:80 host",
        "-W localhost:22 jump",
        "-G host",
        "-V",
        "-Q cipher",
        "-O exit host",
        "-f host",
        "-n host",
        "-s host sftp",
        "-s host",
        "-V host",
        "-Q cipher host",
        "-p 2222",
        "",
        "-vT host",
    ] {
        assert_eq!(session(&args(line)), None, "{line}");
    }
    // A destination of no name.
    assert_eq!(session(&[String::new()]), None);
    assert_eq!(
        session(&["-p".to_owned(), "22".to_owned(), String::new()]),
        None
    );
}

#[test]
fn a_remote_command_is_a_session_of_a_terminal_where_its_options_ask_for_one() {
    let words = |words: &[&str]| -> Vec<String> { words.iter().map(|&w| w.to_owned()).collect() };
    // Of no remote command: as an interactive session, whatever its
    // options say of the terminal but `-T`.
    for (line, destination) in [
        ("host", Some(0)),
        ("-t host", Some(1)),
        ("-p 2222 me@host", Some(2)),
        ("-o RequestTTY=no host", Some(2)),
        ("-T host", None),
        ("-T -t host", None),
        ("-N host", None),
        ("", None),
    ] {
        let line = args(line);
        assert_eq!(terminal_session(&line), destination, "{line:?}");
        assert_eq!(terminal_session(&line), session(&line), "{line:?}");
    }
    // A remote command that the options ask a terminal for: `-t`, once or
    // twice, alone or among others, before the destination or after it;
    // `RequestTTY` of `-o`, in a word or two, of `=` or a blank, whatever
    // its case, in quotes or not.
    for (line, destination) in [
        (args("-t host vim notes"), 1),
        (args("-tt host tmux attach"), 1),
        (args("-t -t host tmux attach"), 2),
        (args("-vt host vim"), 1),
        (args("-tp 2222 host vim"), 2),
        (args("host -t vim"), 0),
        (args("-t -- host vim -T"), 2),
        (args("-t host vim -T notes"), 1),
        (args("-o RequestTTY=force host vim"), 2),
        (args("-oRequestTTY=yes host vim"), 1),
        (args("-o requesttty=TRUE host vim"), 2),
        (words(&["-o", "RequestTTY force", "host", "vim"]), 2),
        (words(&["-o", " RequestTTY = \"yes\"", "host", "vim"]), 2),
        (args("-vo RequestTTY=force host vim"), 2),
        (args("host -o RequestTTY=force vim"), 0),
        // The last of `-t` and `-T`; a `RequestTTY` after either tells
        // nothing, and the first of two is the one that counts.
        (args("-T -t host vim"), 2),
        (args("-Tt host vim"), 1),
        (args("-o RequestTTY=no -t host vim"), 3),
        (args("-t -o RequestTTY=no host vim"), 3),
        (args("-to RequestTTY=no host vim"), 2),
        (args("-o RequestTTY=yes -o RequestTTY=no host ls"), 4),
        // Another option of `-o` before it leaves it to tell.
        (args("-o Compression=yes -o RequestTTY=yes host ls"), 4),
    ] {
        assert_eq!(terminal_session(&line), Some(destination), "{line:?}");
        assert_eq!(session(&line), None, "{line:?}");
    }
    // A remote command of no terminal asked: no option of it; one of the
    // command's own; `-T` last; a `RequestTTY` of no terminal, or of one
    // for no command alone, or after one that asks for none; another
    // keyword, another value, another option's argument, an option that
    // lacks its own; and, whatever asks for a terminal, an option of no
    // session.
    for line in [
        args("host ls"),
        args("host -- ls"),
        args("host vim -t"),
        args("-- host -t"),
        args("-- host -t vim"),
        args("-t -T host vim"),
        args("-tT host vim"),
        args("-o RequestTTY=force -T host vim"),
        args("-o RequestTTY=no host vim"),
        args("-o RequestTTY=false host vim"),
        args("-o RequestTTY=auto host vim"),
        args("-o RequestTTY=no -o RequestTTY=force host ls"),
        args("-o RequestTTY=auto -o RequestTTY=force host ls"),
        args("-o RequestTTY=false -o RequestTTY=force host ls"),
        args("-o RequestTTYs=force host vim"),
        args("-o TTY=force host vim"),
        args("-o RequestTTY=maybe host vim"),
        args("-o RequestTTY host vim"),
        args("-o ServerAliveInterval=30 host vim"),
        args("-i RequestTTY=force host vim"),
        args("-l RequestTTY=force host vim"),
        args("-t -N host vim"),
        args("-tn host vim"),
        args("-t -f host vim"),
        args("-t -W localhost:22 jump vim"),
        args("-o RequestTTY=force -G host vim"),
        words(&["-t", "", "vim"]),
    ] {
        assert_eq!(terminal_session(&line), None, "{line:?}");
        assert_eq!(session(&line), None, "{line:?}");
    }
}

#[test]
fn every_option_of_ssh_takes_its_argument_or_none() {
    // OpenSSH's options, as its `getopt` has them: those that take an
    // argument, apart or in their own word, and those that take none; but
    // those of no session, whatever follows them.
    for flag in "BbcDEeFIiJLlmOoPpQRSWw".chars() {
        let session_of = |line: String| session(&args(&line));
        if "OQW".contains(flag) {
            assert_eq!(session_of(format!("-{flag} value host")), None, "{flag}");
            continue;
        }
        assert_eq!(session_of(format!("-{flag} value host")), Some(2), "{flag}");
        assert_eq!(session_of(format!("-{flag}value host")), Some(1), "{flag}");
        assert_eq!(
            session_of(format!("-v{flag} value host")),
            Some(2),
            "{flag}"
        );
    }
    for flag in "46AaCgKkMqtvXxYy".chars() {
        assert_eq!(session(&args(&format!("-{flag} host"))), Some(1), "{flag}");
        assert_eq!(session(&args(&format!("-{flag} host ls"))), None, "{flag}");
    }
    // One that the line ends without its argument is ssh's error, no
    // session, after the destination as before it, apart or after other
    // options; a remote command's own words are never ssh's.
    for flag in "BbcDEeFIiJLlmOoPpQRSWw".chars() {
        for line in [
            format!("host -{flag}"),
            format!("-v{flag}"),
            format!("-p 22 host -A{flag}"),
            format!("-{flag}"),
        ] {
            assert_eq!(session(&args(&line)), None, "{line}");
            assert_eq!(terminal_session(&args(&line)), None, "{line}");
        }
        let commanded = format!("-t host vim -{flag}");
        assert_eq!(terminal_session(&args(&commanded)), Some(1), "{commanded}");
    }
}

#[test]
fn a_session_s_host_is_its_destination_as_typed_and_its_user_as_ssh_takes_it() {
    let of = |line: &str| destination(&args(line)).map(|found| (found.user, found.host));
    let host = |user: Option<&str>, host: &str| Some((user.map(str::to_owned), host.to_owned()));
    for (line, found) in [
        // An alias as typed, its case kept; a name; an address.
        ("Prod", host(None, "Prod")),
        ("build.example.com", host(None, "build.example.com")),
        ("192.0.2.7", host(None, "192.0.2.7")),
        // The user of the destination, of `-l` or `-o User`, apart.
        ("me@build", host(Some("me"), "build")),
        ("me@corp@build", host(Some("me@corp"), "build")),
        ("-l me build", host(Some("me"), "build")),
        ("-lme build", host(Some("me"), "build")),
        ("-o User=me build", host(Some("me"), "build")),
        ("-oUser=me build", host(Some("me"), "build")),
        // The first of them before the destination, else the
        // destination's, else the first after it.
        ("-l me you@build", host(Some("me"), "build")),
        ("-l me -l you build", host(Some("me"), "build")),
        ("you@build -l me", host(Some("you"), "build")),
        ("build -l me", host(Some("me"), "build")),
        ("-o User=me -l you build", host(Some("me"), "build")),
        // The options' values skipped: a port, a key, a jump, a forward,
        // a config file, another `-o`.
        ("-p 2222 me@build", host(Some("me"), "build")),
        ("-i ~/.ssh/key -J jump@bastion build", host(None, "build")),
        (
            "-L 8080:localhost:80 -F ./config build",
            host(None, "build"),
        ),
        ("-o Port=2222 build", host(None, "build")),
        ("-- build", host(None, "build")),
        // A URI, of its port and its brackets; an address in brackets.
        ("ssh://me@build:2222", host(Some("me"), "build")),
        ("ssh://build/", host(None, "build")),
        ("ssh://[2001:db8::1]:22", host(None, "2001:db8::1")),
        ("me@[2001:db8::1]", host(Some("me"), "2001:db8::1")),
        ("fe80::1", host(None, "fe80::1")),
        // A remote command after the host, or a terminal asked for it.
        ("build uptime", host(None, "build")),
        ("-t me@build vim notes", host(Some("me"), "build")),
        // A URI's user of nothing is none, taken first as ssh takes it.
        ("ssh://@build", host(None, "build")),
        ("ssh://@build -l me", host(None, "build")),
    ] {
        assert_eq!(of(line), found, "{line}");
    }
    // A config line of `-o` as one word, of a blank, an `=` among blanks
    // or quotes; a login of nothing, none.
    let words = |words: &[&str]| {
        destination(
            &words
                .iter()
                .map(|word| (*word).to_owned())
                .collect::<Vec<_>>(),
        )
        .map(|found| (found.user, found.host))
    };
    for line in [
        ["-o", "user\tme", "build"],
        ["-o", "User = me", "build"],
        ["-o", "USER=\"me\"", "build"],
    ] {
        assert_eq!(words(&line), host(Some("me"), "build"), "{line:?}");
    }
    assert_eq!(words(&["-l", "", "you@build"]), host(None, "build"));
    // No session, no destination, a host of nothing, of a control
    // character or too long: none.
    let long = format!("me@{}", "h".repeat(MOST_HOST + 1));
    for line in [
        "-N build",
        "-G build",
        "-p",
        "",
        "me@",
        "@build",
        "ssh://me@",
        "ssh://[2001:db8::1",
        "bu\u{7}ild",
        long.as_str(),
    ] {
        assert_eq!(of(line), None, "{line:?}");
    }
    assert_eq!(
        of(&format!("me@{}", "h".repeat(MOST_HOST))).map(|(_, host)| host.len()),
        Some(MOST_HOST)
    );
    // A user of a control character is none, the host kept.
    assert_eq!(of("-l m\u{1b}e build"), host(None, "build"));
}

#[test]
fn the_install_leaves_out_the_session_s_terminal_and_forwards_and_keeps_the_rest() {
    for (line, kept) in [
        ("host", "host"),
        ("-t host", "host"),
        ("-tt host", "host"),
        ("-A host", "host"),
        ("-X host", "host"),
        ("-Y host", "host"),
        ("-t -t -A -X -Y host", "host"),
        ("-ttAXY host", "host"),
        ("host -tt -A", "host"),
        // Each word's other options kept, in their order.
        ("-vtA -4 host", "-v -4 host"),
        ("-tvAqX host", "-vq host"),
        // An option's argument is its own, whatever its letters.
        ("-tp 22 host", "-p 22 host"),
        ("-Atp22 host", "-p22 host"),
        ("-p 22 host -A", "-p 22 host"),
        ("-p22 -A host", "-p22 host"),
        ("-l -tA host -X", "-l -tA host"),
        ("-l tAXY host", "-l tAXY host"),
        ("-ltAXY host", "-ltAXY host"),
        ("-i ~/.ssh/tAXY -t host", "-i ~/.ssh/tAXY host"),
        ("-o ForwardAgent=yes -A host", "-o ForwardAgent=yes host"),
        ("-L 8080:localhost:80 -X host", "-L 8080:localhost:80 host"),
        ("-J jump -Y host", "-J jump host"),
        // The options' end, and what follows it.
        ("-t -- host", "-- host"),
        ("-- -t", "-- -t"),
        // The others, whatever they are.
        ("-a -x -T -K -k -C host", "-a -x -T -K -k -C host"),
        ("-", "-"),
    ] {
        assert_eq!(for_install(&args(line)), args(kept), "{line}");
    }
    // What a remote command after the destination holds is its own.
    assert_eq!(
        for_install(&args("-t host vim -t -A")),
        args("host vim -t -A")
    );
    // An option of no argument, at the line's end: as it is.
    assert_eq!(for_install(&args("host -tp")), args("host -p"));
    // Words of no letter of an option, and of any character, as they are.
    let odd = vec![
        "-F".to_owned(),
        "my config".to_owned(),
        "-o".to_owned(),
        "ProxyCommand=sh -c 't'".to_owned(),
        "\u{202e}host".to_owned(),
    ];
    assert_eq!(for_install(&odd), odd);
    // Leaving them out leaves a session a session, of the same
    // destination's word.
    for line in [
        "-t host",
        "-tt -A -X -Y me@host",
        "-vtA -p 22 host",
        "host -A -X",
        "-- host",
    ] {
        let kept = for_install(&args(line));
        let destination = session(&args(line)).map(|at| args(line)[at].clone());
        assert_eq!(
            session(&kept).map(|at| kept[at].clone()),
            destination,
            "{line}"
        );
    }
}

#[test]
fn a_host_resolves_of_its_printed_config() {
    let output = "user me\nhostname build.example.com\nport 2222\nidentityfile ~/.ssh/id\n";
    let target = Target::of_config(output).unwrap();
    assert_eq!(target.key(), "me@build.example.com:2222");
    assert_eq!(
        (&target.jump, &target.proxy, &target.alias),
        (&None, &None, &None)
    );
    // What the config reaches it through, and the name of its key, where
    // ssh prints them: a line of no value is none.
    let output = "user me\nhostname 10.0.0.5\nport 22\nproxyusefdpass no\nproxyjump me@bastion:2200,inner\nhostkeyalias web-1\nproxycommand \n";
    let target = Target::of_config(output).unwrap();
    assert_eq!(
        (
            target.jump.as_deref(),
            target.proxy.as_deref(),
            target.alias.as_deref()
        ),
        (Some("me@bastion:2200,inner"), None, Some("web-1"))
    );
    let output = "user me\nhostname 10.0.0.5\nport 22\nproxycommand  nc -X 5 %h %p \n";
    let target = Target::of_config(output).unwrap();
    assert_eq!(
        (
            target.jump.as_deref(),
            target.proxy.as_deref(),
            target.alias.as_deref()
        ),
        (None, Some("nc -X 5 %h %p"), None)
    );
    // A config that lacks one of the three, or has it of no value.
    for output in [
        "user me\nport 22\n",
        "hostname build\nport 22\n",
        "user me\nhostname build\n",
        "user me\nhostname \nport 22\n",
        "user \nhostname build\nport 22\n",
        "user me\nhostname build\nport \n",
        "username me\nhostname build\nport 22\n",
    ] {
        assert_eq!(Target::of_config(output), None, "{output:?}");
    }
}

#[test]
fn two_hosts_of_one_address_are_told_apart_by_what_reaches_them() {
    const OWN: &str = "xterm-lokyr";
    let behind = |jump: Option<&str>, proxy: Option<&str>, alias: Option<&str>| Target {
        jump: jump.map(str::to_owned),
        proxy: proxy.map(str::to_owned),
        alias: alias.map(str::to_owned),
        ..target("10.0.0.5")
    };
    // A host that ssh reaches by itself: its key as it always was.
    assert_eq!(behind(None, None, None).key(), "me@10.0.0.5:22");
    // Behind a jump, under a key's alias: each in the key, after the
    // address, by ssh's keyword; a proxy command by its digest, the same
    // in every build, and never as it is.
    assert_eq!(
        behind(Some("bastion-a"), None, None).key(),
        "me@10.0.0.5:22 ProxyJump=bastion-a"
    );
    assert_eq!(
        behind(None, None, Some("web-1")).key(),
        "me@10.0.0.5:22 HostKeyAlias=web-1"
    );
    assert_eq!(
        behind(Some("me@bastion:2200,inner"), None, Some("web-1")).key(),
        "me@10.0.0.5:22 HostKeyAlias=web-1 ProxyJump=me@bastion:2200,inner"
    );
    assert_eq!(
        behind(None, Some("nc -X 5 -x proxy-a:1080 %h %p"), None).key(),
        "me@10.0.0.5:22 ProxyCommand=#6805331b466a7848"
    );
    assert_eq!(
        behind(None, Some("nc -X 5 -x proxy-b:1080 %h %p"), Some("web-1")).key(),
        "me@10.0.0.5:22 HostKeyAlias=web-1 ProxyCommand=#504abeba5c3753ff"
    );
    // Sixteen digits, whatever the digest.
    assert_eq!(
        behind(None, Some("nc -x proxy-4:1080 %h %p"), None).key(),
        "me@10.0.0.5:22 ProxyCommand=#0d5e6f52a36c0a5f"
    );
    let secret = behind(None, Some("sshpass -p hunter2 ssh -W %h:%p gate"), None).key();
    assert!(
        !secret.contains("hunter2") && !secret.contains("sshpass"),
        "{secret}"
    );
    // Two hosts of one address, behind two jumps, two proxy commands, two
    // aliases, and the one that ssh reaches by itself: no two alike.
    let hosts = [
        behind(None, None, None),
        behind(Some("bastion-a"), None, None),
        behind(Some("bastion-b"), None, None),
        behind(None, Some("nc -x proxy-a:1080 %h %p"), None),
        behind(None, Some("nc -x proxy-b:1080 %h %p"), None),
        behind(None, None, Some("web-1")),
        behind(None, None, Some("web-2")),
        behind(Some("bastion-a"), None, Some("web-1")),
        behind(Some("bastion-a"), Some("nc %h %p"), None),
        // A part that reads as another's: a jump named as an alias, an
        // alias that ends as a jump would, and a name as either.
        behind(None, None, Some("bastion-a")),
        behind(None, None, Some("x ProxyJump=y")),
        behind(Some("y"), None, Some("x")),
        behind(Some("y HostKeyAlias=x"), None, None),
        target("10.0.0.5:22 ProxyJump=bastion-a"),
        Target {
            port: "22 ProxyJump=bastion-a".to_owned(),
            ..target("10.0.0.5")
        },
    ];
    for (at, host) in hosts.iter().enumerate() {
        for other in &hosts[at + 1..] {
            assert_ne!(host.key(), other.key(), "{host:?} {other:?}");
        }
    }
    // The file keeps each on its own: what one host took tells nothing of
    // the other, which is told of in its turn; and the sessions of each
    // go by its own line.
    let folder = folder("behind");
    let file = folder.join("state").join(HOSTS_FILE);
    let on = terminal(true, &[]);
    let pairs = [
        (
            behind(Some("bastion-a"), None, None),
            behind(Some("bastion-b"), None, None),
        ),
        (
            behind(None, Some("nc -X 5 -x proxy-a:1080 %h %p"), None),
            behind(None, Some("nc -X 5 -x proxy-b:1080 %h %p"), None),
        ),
        (
            behind(None, None, Some("web-1")),
            behind(None, None, Some("web-2")),
        ),
    ];
    for (first, second) in &pairs {
        remember(&file, &first.key(), Kept::Installed(INTEGRATION)).unwrap();
        let of = |target: &Target| {
            let target = target.clone();
            let resolved = move |_: &[String]| Some(target);
            term_of(&args("web"), OWN, &on, Some(&file), resolved)
        };
        assert_eq!(of(first), (OWN.to_owned(), None));
        assert_eq!(of(second), (FALLBACK_TERM.to_owned(), Some(second.key())));
        // Its notice shown: kept as told.
        assert!(remember_told(&file, &second.key()));
        assert_eq!(of(second), (FALLBACK_TERM.to_owned(), None));
        assert_eq!(of(first), (OWN.to_owned(), None));
    }
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        format!(
            "installed {INTEGRATION} me@10.0.0.5:22 ProxyJump=bastion-a\n\
         told me@10.0.0.5:22 ProxyJump=bastion-b\n\
         installed {INTEGRATION} me@10.0.0.5:22 ProxyCommand=#6805331b466a7848\n\
         told me@10.0.0.5:22 ProxyCommand=#504abeba5c3753ff\n\
         installed {INTEGRATION} me@10.0.0.5:22 HostKeyAlias=web-1\n\
         told me@10.0.0.5:22 HostKeyAlias=web-2\n"
        )
    );
    // The host that ssh reaches by itself is none of them, nor they it: a
    // line of the address alone, as a host behind a jump was kept before,
    // tells nothing of a host behind one.
    assert_eq!(kept(&file, "me@10.0.0.5:22"), None);
    remember(&file, "me@10.0.0.5:22", Kept::Installed(INTEGRATION)).unwrap();
    let third = behind(Some("bastion-c"), None, None);
    let resolved = move |_: &[String]| Some(third);
    assert_eq!(
        term_of(&args("web"), OWN, &on, Some(&file), resolved),
        (
            FALLBACK_TERM.to_owned(),
            Some("me@10.0.0.5:22 ProxyJump=bastion-c".to_owned())
        )
    );
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_host_s_key_is_a_line_that_draws_nothing_but_itself() {
    use lokyr_vt_core::unicode::Tables;
    let of = |user: &str, hostname: &str, jump: Option<&str>| {
        Target {
            user: user.to_owned(),
            jump: jump.map(str::to_owned),
            alias: jump.map(str::to_owned),
            proxy: jump.map(str::to_owned),
            ..target(hostname)
        }
        .key()
    };
    // The marks that turn a line's direction, the characters of no width
    // and the control ones, as escapes; a backslash doubled, so that an
    // escape as typed is no escape; the quotes as they are.
    assert_eq!(
        of("me\u{202e}", "bu\u{200b}ild", None),
        "me\\u{202e}@bu\\u{200b}ild:22"
    );
    assert_eq!(
        of("me", "a\rb\nc\td\u{1b}", None),
        "me@a\\u{d}b\\u{a}c\\u{9}d\\u{1b}:22"
    );
    assert_eq!(of("me", "a\\u{202e}b", None), "me@a\\\\u{202e}b:22");
    assert_ne!(of("me", "a\\u{202e}b", None), of("me", "a\u{202e}b", None));
    assert_eq!(of("me", "it's\"so\"", None), "me@it's\"so\":22");
    // A blank, the space too, anywhere: no address reads as a host behind
    // something.
    assert_eq!(
        of("me", "a\u{a0}b\u{3000}c", None),
        "me@a\\u{a0}b\\u{3000}c:22"
    );
    assert_eq!(of("me", "h ProxyJump=x", None), "me@h\\u{20}ProxyJump=x:22");
    // In the jump and the alias as in the address.
    assert_eq!(
        of("me", "h", Some("a\u{2066} b")),
        "me@h:22 HostKeyAlias=a\\u{2066}\\u{20}b ProxyJump=a\\u{2066}\\u{20}b \
         ProxyCommand=#a83f4805cc01b457"
    );
    // A letter of any script, as it is.
    assert_eq!(of("josé", "bücher.example", None), "josé@bücher.example:22");
    // Each character of Unicode, in every part: what the key holds of it
    // takes a cell or two, by either of the widths' tables, is no filler,
    // no control character, and no blank but the three spaces between the
    // parts; and the file keeps the key, in a line.
    let fillers = [
        '\u{115f}',
        '\u{1160}',
        '\u{2800}',
        '\u{3164}',
        '\u{ffa0}',
        '\u{fffc}',
        '\u{1d159}',
    ];
    let tables = [Tables::Current, Tables::Unicode8].map(|tables| Widths {
        tables,
        ..Widths::default()
    });
    let all: Vec<char> = ('\0'..=char::MAX).collect();
    for block in all.chunks(512) {
        let word: String = block.iter().flat_map(|&c| ['a', c]).collect();
        let key = of(&word, &word, Some(&word));
        assert!(keeps(&key), "{:x}", u32::from(block[0]));
        let parts: Vec<&str> = key.split(' ').collect();
        assert_eq!(parts.len(), 4, "{:x}", u32::from(block[0]));
        assert!(parts[1].starts_with("HostKeyAlias=a"), "{}", parts[1]);
        assert!(parts[2].starts_with("ProxyJump=a"), "{}", parts[2]);
        assert!(parts[3].starts_with("ProxyCommand=#"), "{}", parts[3]);
        for c in key.chars() {
            assert!(
                tables.iter().all(|widths| widths.char_width(c) > 0),
                "{:x} of {:x}",
                u32::from(c),
                u32::from(block[0])
            );
            assert!(!fillers.contains(&c), "{:x}", u32::from(c));
            assert!(c == ' ' || !c.is_whitespace(), "{:x}", u32::from(c));
            assert!(!c.is_control(), "{:x}", u32::from(c));
        }
    }
    // A key of such characters is kept, and found again, as any other.
    let folder = folder("escaped");
    let file = folder.join(HOSTS_FILE);
    let odd = of("me\u{202e}", "a\rb", None);
    remember(&file, &odd, Kept::Told).unwrap();
    remember(&file, "me@other:22", Kept::Failed).unwrap();
    assert_eq!(kept(&file, &odd), Some(Kept::Told));
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "told me\\u{202e}@a\\u{d}b:22\nfailed me@other:22\n"
    );
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_host_s_pattern_matches_of_stars_and_question_marks_whatever_its_case() {
    assert!(matches("*.example.com", "Build.EXAMPLE.com"));
    assert!(matches("build-?", "build-3"));
    assert!(matches("*", "anything"));
    assert!(matches("pi*", "pi"));
    assert!(matches("a*b*c", "aXXbYYc"));
    // A star that takes one character more at each mismatch after it.
    assert!(matches("*ab", "aab"));
    assert!(matches("*-db", "a--db"));
    assert!(!matches("*.example.com", "example.com"));
    assert!(!matches("build-?", "build-10"));
    assert!(!matches("a*b*c", "aXXbYY"));
}

#[test]
fn the_plan_is_the_shell_s_term_toward_a_host_of_the_entry_alone() {
    const OWN: &str = "xterm-lokyr";
    const KEY: &str = "me@build.example.com:22";
    let none = |_: &str| None;
    let resolved = |_: &[String]| Some(target("build.example.com"));
    let on = terminal(true, &[]);
    // Of the terminal's own TERM, either of its names, a host that the
    // file has no line of: of the fallback's, and one to tell of, by its
    // key; and so, of nothing to tell, one that could not take the entry,
    // and one that was told of.
    assert_eq!(OWN_TERMS, ["xterm-lokyr", "lokyr"]);
    for term in OWN_TERMS {
        assert_eq!(
            plan(&args("build"), term, &on, none, resolved),
            Plan::Unknown(KEY.to_owned())
        );
    }
    for kept in [Kept::Failed, Kept::Told] {
        let of = |key: &str| (key == KEY).then_some(kept);
        assert_eq!(plan(&args("build"), OWN, &on, of, resolved), Plan::Fallback);
    }
    // A host that holds the entry, of this number or an older one: as it
    // is; another host's line tells nothing of it.
    for number in [INTEGRATION, 0] {
        let got = |key: &str| (key == KEY).then_some(Kept::Installed(number));
        assert_eq!(plan(&args("build"), OWN, &on, got, resolved), Plan::Plain);
    }
    let other = |key: &str| (key == "me@other:22").then_some(Kept::Installed(INTEGRATION));
    assert_eq!(
        plan(&args("build"), OWN, &on, other, resolved),
        Plan::Unknown(KEY.to_owned())
    );
    // Another TERM, a remote command, the integration off: as it is, of
    // no host resolved.
    let unasked = |_: &[String]| -> Option<Target> { panic!("no host is resolved") };
    assert_eq!(
        plan(&args("build"), "xterm-256color", &on, none, unasked),
        Plan::Plain
    );
    assert_eq!(
        plan(&args("build ls"), OWN, &on, none, unasked),
        Plan::Plain
    );
    let off = terminal(false, &[]);
    assert_eq!(plan(&args("build"), OWN, &off, none, unasked), Plan::Plain);
    assert_eq!(
        plan(&args("-t build vim notes"), OWN, &off, none, unasked),
        Plan::Plain
    );
    // A host that does not resolve, or that the config leaves out, by its
    // name or as typed, though it holds the entry: of the fallback's TERM;
    // and nothing to tell of one that the file has no line of.
    let got = |_: &str| Some(Kept::Installed(INTEGRATION));
    assert_eq!(
        plan(&args("build"), OWN, &on, got, |_: &[String]| None),
        Plan::Fallback
    );
    assert_eq!(
        plan(&args("build"), OWN, &on, none, |_: &[String]| None),
        Plan::Fallback
    );
    let ignored = terminal(true, &["*.example.com"]);
    let typed = terminal(true, &["build"]);
    for kept in [got, none] {
        assert_eq!(
            plan(&args("build"), OWN, &ignored, kept, resolved),
            Plan::Fallback
        );
        assert_eq!(
            plan(&args("me@build"), OWN, &typed, kept, resolved),
            Plan::Fallback
        );
    }
    // A remote command that asks for a terminal, whose programs read the
    // TERM on the host, is a session as any other: told of toward a host
    // that the file has no line of, of the fallback's toward one that
    // could not take the entry or that the config leaves out, as typed
    // too, though it holds the entry, and as it is toward one that holds
    // it.
    for line in [
        "-t build vim notes",
        "-tt build tmux attach",
        "-o RequestTTY=force build vim notes",
    ] {
        assert_eq!(
            plan(&args(line), OWN, &on, none, resolved),
            Plan::Unknown(KEY.to_owned()),
            "{line}"
        );
        let failed = |key: &str| (key == KEY).then_some(Kept::Failed);
        assert_eq!(
            plan(&args(line), OWN, &on, failed, resolved),
            Plan::Fallback,
            "{line}"
        );
        assert_eq!(
            plan(&args(line), OWN, &ignored, got, resolved),
            Plan::Fallback,
            "{line}"
        );
        assert_eq!(
            plan(&args(line), OWN, &typed, got, resolved),
            Plan::Fallback,
            "{line}"
        );
        assert_eq!(
            plan(&args(line), OWN, &on, got, resolved),
            Plan::Plain,
            "{line}"
        );
    }
}

#[test]
fn a_host_that_lacks_the_entry_is_told_until_its_notice_shows_then_once() {
    const OWN: &str = "xterm-lokyr";
    const KEY: &str = "me@build.example.com:22";
    let folder = folder("told");
    let file = folder.join("state").join(HOSTS_FILE);
    let on = terminal(true, &[]);
    let resolved = |_: &[String]| Some(target("build.example.com"));
    let fallback = || FALLBACK_TERM.to_owned();
    // A host that the file has no line of: the fallback's TERM, and the
    // host to tell of, of no line written, as the app has shown nothing.
    assert_eq!(
        term_of(&args("build"), OWN, &on, Some(&file), resolved),
        (fallback(), Some(KEY.to_owned()))
    );
    assert!(!file.exists());
    // A session that ended before the app found it, or a told file never
    // taken: the next session tells the host again.
    assert_eq!(
        term_of(&args("build"), OWN, &on, Some(&file), resolved),
        (fallback(), Some(KEY.to_owned()))
    );
    // The notice shown: the file keeps the host as told, once.
    assert!(remember_told(&file, KEY));
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        format!("told {KEY}\n")
    );
    assert!(!remember_told(&file, KEY));
    // The same again: nothing to tell, and the file as it is.
    assert_eq!(
        term_of(&args("build"), OWN, &on, Some(&file), resolved),
        (fallback(), None)
    );
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        format!("told {KEY}\n")
    );
    // Another host: told of in its turn, after the first.
    let other = |_: &[String]| Some(target("other"));
    assert_eq!(
        term_of(&args("other"), OWN, &on, Some(&file), other),
        (fallback(), Some("me@other:22".to_owned()))
    );
    assert!(remember_told(&file, "me@other:22"));
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        format!("told {KEY}\ntold me@other:22\n")
    );
    // A host that holds the entry: the shell's own TERM, nothing to tell,
    // and a notice of it, of an install that came first, shows not.
    remember(&file, KEY, Kept::Installed(INTEGRATION)).unwrap();
    assert_eq!(
        term_of(&args("build"), OWN, &on, Some(&file), resolved),
        (OWN.to_owned(), None)
    );
    assert!(!remember_told(&file, KEY));
    // No file of the hosts: the fallback's TERM, and nothing told, as
    // nothing would remember that it was; nor shown of one that cannot be
    // written, as a folder is none.
    let new = |_: &[String]| Some(target("new"));
    assert_eq!(
        term_of(&args("new"), OWN, &on, None, new),
        (fallback(), None)
    );
    assert!(!remember_told(&folder, "me@new:22"));
    // A host whose name holds a line's break: its key holds it as an
    // escape, a line as any other's, told of and kept.
    let odd = |_: &[String]| Some(target("a\rb\nc"));
    let before = std::fs::read_to_string(&file).unwrap();
    let odd_key = "me@a\\u{d}b\\u{a}c:22";
    assert_eq!(
        term_of(&args("odd"), OWN, &on, Some(&file), odd),
        (fallback(), Some(odd_key.to_owned()))
    );
    assert!(remember_told(&file, odd_key));
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        format!("{before}told me@a\\u{{d}}b\\u{{a}}c:22\n")
    );
    assert_eq!(
        term_of(&args("odd"), OWN, &on, Some(&file), odd),
        (fallback(), None)
    );
    // A key of a line's break, or of none, never kept.
    let before = std::fs::read_to_string(&file).unwrap();
    for key in ["a\nb", "a\rb", ""] {
        assert!(!remember_told(&file, key), "{key:?}");
    }
    assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
    // Nothing of a session that goes as it is, nor of a host that the
    // config leaves out, nor of one that does not resolve; nor of a remote
    // command's of a terminal, which gets the fallback's TERM, as the app
    // finds no session of it: the host's next interactive one tells it.
    let ignored = terminal(true, &["new"]);
    assert_eq!(
        term_of(&args("-t new vim notes"), OWN, &on, Some(&file), new),
        (fallback(), None)
    );
    for (line, term, terminal) in [
        ("-t new vim notes", OWN, &on),
        ("new ls", OWN, &on),
        ("new", "xterm-256color", &on),
        ("new", OWN, &terminal(false, &[])),
        ("new", OWN, &ignored),
    ] {
        let (_, told) = term_of(&args(line), term, terminal, Some(&file), new);
        assert_eq!(told, None, "{line} {term}");
    }
    let (_, told) = term_of(&args("new"), OWN, &on, Some(&file), |_: &[String]| None);
    assert_eq!(told, None);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_session_s_command_shows_in_a_line_that_draws_nothing_but_itself() {
    let shown_of = |program: &str, words: &[&str]| {
        let words: Vec<String> = words.iter().map(|&word| word.to_owned()).collect();
        shown(Path::new(program), &words)
    };
    // Plain words as they are: letters, digits, and the marks of a path, a
    // host and an option.
    assert_eq!(
        shown_of(
            "/usr/bin/ssh",
            &["-F", "config", "-p", "2222", "me@build-3.example"]
        ),
        "/usr/bin/ssh -F config -p 2222 me@build-3.example"
    );
    assert_eq!(
        shown_of("ssh", &["-o", "User=me,you", "-i", "~x/a_b+c%d:e"]),
        "ssh -o User=me,you -i \"~x/a_b+c%d:e\""
    );
    // Any other word in quotes, its own quotes and backslashes escaped: a
    // quote alone, a space, a command's marks, a word of nothing.
    assert_eq!(
        shown_of("ssh", &["it's", "a\"b", "c\\d", "~", "e f"]),
        "ssh \"it's\" \"a\\\"b\" \"c\\\\d\" \"~\" \"e f\""
    );
    assert_eq!(
        shown_of(
            "/opt/my ssh",
            &["-o", "ProxyCommand=sh -c 'a \"b\" \\'", "", "h;rm"]
        ),
        "\"/opt/my ssh\" -o \"ProxyCommand=sh -c 'a \\\"b\\\" \\\\'\" \"\" \"h;rm\""
    );
    // Control characters, a line's break among them, and the characters
    // that turn a line's direction or draw nothing, as escapes; a letter
    // of another script as it is.
    assert_eq!(
        shown_of(
            "ssh",
            &[
                "a\u{1b}[31mb",
                "c\nd\re",
                "f\u{202e}g\u{200b}h",
                "università"
            ]
        ),
        "ssh \"a\\u{1b}[31mb\" \"c\\nd\\re\" \"f\\u{202e}g\\u{200b}h\" \"università\""
    );
    // The characters that print and show nothing, as escapes too: the
    // braille pattern of no dot, the Hangul fillers, a vowel that joins the
    // consonant before it, a hyphen that shows at a line's break alone, a
    // space that is not the space, an emoji's selector, the object's
    // replacement and the note head of nothing.
    assert_eq!(
        shown_of(
            "ssh",
            &[
                "a\u{2800}b",
                "\u{3164}\u{115f}\u{1160}\u{ffa0}",
                "\u{1100}\u{1161}",
                "c\u{ad}d\u{a0}e\u{3000}f",
                "\u{2603}\u{fe0f}",
                "\u{fffc}\u{1d159}",
            ]
        ),
        "ssh \"a\\u{2800}b\" \"\\u{3164}\\u{115f}\\u{1160}\\u{ffa0}\" \"\u{1100}\\u{1161}\" \
         \"c\\u{ad}d\\u{a0}e\\u{3000}f\" \"\u{2603}\\u{fe0f}\" \"\\u{fffc}\\u{1d159}\""
    );
    // One of two cells that shows, a letter, a symbol and an emoji, as it
    // is.
    assert_eq!(
        shown_of("ssh", &["\u{6f22}\u{5b57}", "\u{1f600}", "\u{2603}"]),
        "ssh \"\u{6f22}\u{5b57}\" \"\u{1f600}\" \"\u{2603}\""
    );
}

#[test]
fn every_character_that_a_session_s_command_shows_takes_a_cell_and_draws() {
    use lokyr_vt_core::unicode::Tables;
    // Each character of Unicode, among letters: what shows of it is the
    // space, or a character of a cell or two, by either of the widths'
    // tables, that is no blank of the fillers'.
    let fillers = [
        '\u{115f}',
        '\u{1160}',
        '\u{2800}',
        '\u{3164}',
        '\u{ffa0}',
        '\u{fffc}',
        '\u{1d159}',
    ];
    let tables = [Tables::Current, Tables::Unicode8].map(|tables| Widths {
        tables,
        ..Widths::default()
    });
    let all: Vec<char> = ('\0'..=char::MAX).collect();
    for block in all.chunks(512) {
        let word: String = block.iter().flat_map(|&c| ['a', c]).collect();
        let shown = shown(Path::new("ssh"), &[word]);
        for c in shown.chars() {
            assert!(
                tables.iter().all(|widths| widths.char_width(c) > 0),
                "{:x} of {:x}",
                u32::from(c),
                u32::from(block[0])
            );
            assert!(!fillers.contains(&c), "{:x}", u32::from(c));
            assert!(c == ' ' || !c.is_whitespace(), "{:x}", u32::from(c));
        }
    }
}

#[test]
fn a_text_s_rows_are_counted_as_a_terminal_wraps_its_lines() {
    let widths = Widths::default();
    // A line of the columns' cells is a row, and a cell more a second;
    // nothing is a row, the cursor's.
    assert_eq!(rows("", 10, widths), 1);
    assert_eq!(rows("abcdefghij", 10, widths), 1);
    assert_eq!(rows("abcdefghijk", 10, widths), 2);
    assert_eq!(rows(&"a".repeat(30), 10, widths), 3);
    assert_eq!(rows(&"a".repeat(31), 10, widths), 4);
    // Each line's end begins a row, the cursor's own after the last.
    assert_eq!(rows("a\n", 10, widths), 2);
    assert_eq!(rows("abcdefghij\n", 10, widths), 2);
    assert_eq!(rows("a\n\nb\n", 10, widths), 4);
    assert_eq!(rows(&format!("{}\n\nb", "a".repeat(11)), 10, widths), 4);
    // A character of two cells: five of them fill ten columns, and one
    // that finds a cell left goes to the next row whole.
    let wide = |count: usize| "\u{6f22}".repeat(count);
    assert_eq!(rows(&wide(5), 10, widths), 1);
    assert_eq!(rows(&wide(6), 10, widths), 2);
    assert_eq!(rows(&format!("a{}b", wide(4)), 10, widths), 1);
    assert_eq!(rows(&format!("a{}", wide(5)), 10, widths), 2);
    // In nine columns each row holds four, a cell lost: nine take three
    // rows, where their eighteen cells alone would fill two.
    assert_eq!(rows(&wide(8), 9, widths), 2);
    assert_eq!(rows(&wide(9), 9, widths), 3);
    // A mark that joins the letter before it takes no cell; an emoji's
    // selector counts as the cell that it widens its character by.
    assert_eq!(rows(&"e\u{301}".repeat(5), 5, widths), 1);
    assert_eq!(rows(&"e\u{301}".repeat(6), 5, widths), 2);
    assert_eq!(
        rows("\u{2603}\u{fe0f}\u{2603}\u{fe0f}\u{2603}", 5, widths),
        1
    );
    assert_eq!(rows(&"\u{2603}\u{fe0f}".repeat(3), 5, widths), 2);
    // By the terminal's widths: a letter that is wide where the config
    // says so.
    let ambiguous = Widths {
        ambiguous_wide: true,
        ..widths
    };
    assert_eq!(rows(&"\u{e0}".repeat(10), 10, widths), 1);
    assert_eq!(rows(&"\u{e0}".repeat(10), 10, ambiguous), 2);
    // A terminal of no column counts as one of one.
    assert_eq!(rows("abc", 0, widths), 3);
}

#[test]
fn the_install_s_ssh_has_no_terminal_no_forwarding_nor_the_config_s_command_and_runs_sh() {
    // A session whatever its own options make of it first, then no
    // terminal, no forwarding nor the config's command, then the session's
    // own, of none of its letters that ask for a terminal or a forward.
    let first = [
        "-o",
        "StdinNull=no",
        "-o",
        "ForkAfterAuthentication=no",
        "-o",
        "SessionType=default",
        "-T",
        "-a",
        "-x",
        "-o",
        "RemoteCommand=none",
        "-o",
        "ClearAllForwardings=yes",
    ];
    let of = |own: &[&str]| {
        let mut all: Vec<String> = first.iter().map(|word| (*word).to_owned()).collect();
        all.extend(own.iter().map(|word| (*word).to_owned()));
        all.push(INSTALL_COMMAND.to_owned());
        all
    };
    assert_eq!(
        install_args(&args("-p 2222 -L 8080:localhost:80 build")),
        of(&["-p", "2222", "-L", "8080:localhost:80", "build"])
    );
    for line in [
        "-tt build",
        "-A build",
        "-X build",
        "-Y build",
        "-ttAXY build",
        "build -t -Y",
    ] {
        assert_eq!(install_args(&args(line)), of(&["build"]), "{line}");
    }
    assert_eq!(
        install_args(&args(
            "-o StdinNull=yes -o ForkAfterAuthentication=yes -o SessionType=none -vA build"
        )),
        of(&[
            "-o",
            "StdinNull=yes",
            "-o",
            "ForkAfterAuthentication=yes",
            "-o",
            "SessionType=none",
            "-v",
            "build"
        ])
    );
    // The user's shell on the host runs `sh`, which reads the install's
    // script.
    assert_eq!(INSTALL_COMMAND, "sh");
}

/// The lines of `text`.
fn lines_of(text: &str) -> Vec<&str> {
    text.lines().collect()
}

#[test]
fn the_install_s_script_carries_the_entry_and_each_shell_s_integration_whole() {
    let script = install_script();
    // Each carried whole, in a here-document of its own, which no line of
    // what any of them carries ends early.
    let carried = [
        TERMINFO_SOURCE.to_owned(),
        host_integration::zsh(),
        host_integration::bash(),
        host_integration::fish(),
    ];
    assert_eq!(CARRIED.len(), carried.len());
    for ((place, end), text) in CARRIED.iter().zip(&carried) {
        assert!(!script.contains(place), "{place}");
        assert_eq!(
            lines_of(&script).iter().filter(|line| *line == end).count(),
            1,
            "{end}"
        );
        assert!(script.contains(&format!("\n{text}{end}\n")), "{end}");
        for other in &carried {
            assert!(!lines_of(other).contains(end), "{end}");
        }
    }
    // The entry by its first name, and the lines that load the shells'
    // files, of the mark that an install looks for.
    assert!(script.contains("infocmp xterm-lokyr"));
    assert!(script.contains("lokyr_mark='# lokyr-shell-integration'"));
    // A script that every `sh` reads, of no command that reads its input.
    assert!(script.ends_with("\nlokyr_install </dev/null\n"));
    for shell in ["sh", "dash", "bash"] {
        let Ok(mut child) = Command::new(shell)
            .arg("-n")
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        else {
            eprintln!("no {shell} here");
            continue;
        };
        if let Some(mut input) = child.stdin.take() {
            input.write_all(script.as_bytes()).unwrap();
        }
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{shell}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

/// A startup file of `shell` at `file`, of `sourcing`.
fn startup(shell: Shell, file: &str, sourcing: Sourcing) -> Startup {
    Startup {
        shell,
        file: Some(file.to_owned()),
        sourcing,
    }
}

#[test]
fn an_install_s_end_is_what_its_script_tells_on_its_output() {
    // No connection, of ssh's own code or a signal, whatever the output.
    for status in [Some(CONNECTION_FAILED), None] {
        let end = Ended::of(
            status,
            "lokyr-install entry installed\nlokyr-install done\n",
        );
        assert_eq!(end.entry, Install::NoConnection);
        assert_eq!((end.kept(), end.status(), end.shells), (None, 255, None));
    }
    // A script that did not run to its end, as of a host of no `sh` or a
    // connection cut: a host that cannot take it, whatever it told so far.
    for output in [
        "",
        "sh: not found\n",
        "lokyr-install entry installed\nlokyr-install files written /h/x\n",
        "lokyr-install entry installed\nlokyr-install done now\n",
    ] {
        let end = Ended::of(Some(127), output);
        assert_eq!(end.entry, Install::Failed, "{output:?}");
        assert_eq!(end.shells, None, "{output:?}");
        assert_eq!((end.kept(), end.status()), (Some(Kept::Failed), 1));
    }
    // A whole install, among the lines of a startup file of the host's
    // that prints, of one that reads as a report past its first word: the
    // entry, the files and each startup file.
    let whole = "Welcome\nmotd: entry failed\nlokyr-install entry installed\n\
        lokyr-install files written /home/me/.local/share/lokyr/shell-integration\n\
        lokyr-install zsh added /home/me/.zshrc\nlokyr-install bash already /home/me/.bashrc\n\
        lokyr-install bash added /home/me/my profile\nlokyr-install done\n";
    let end = Ended::of(Some(0), whole);
    assert_eq!(end.entry, Install::Installed);
    assert_eq!(
        end.shells,
        Some(Shells {
            folder: Some("/home/me/.local/share/lokyr/shell-integration".to_owned()),
            written: true,
            startups: vec![
                startup(Shell::Zsh, "/home/me/.zshrc", Sourcing::Added),
                startup(Shell::Bash, "/home/me/.bashrc", Sourcing::Already),
                startup(Shell::Bash, "/home/me/my profile", Sourcing::Added),
            ],
            absent: Vec::new(),
        })
    );
    assert_eq!(
        (end.kept(), end.status()),
        (Some(Kept::Installed(INTEGRATION)), 0)
    );
    // A host of neither shell took it whole, as did one of an entry there
    // already; a shell told absent twice, once.
    let neither = "lokyr-install entry there\nlokyr-install files written /f\n\
        lokyr-install zsh absent\nlokyr-install bash absent\nlokyr-install zsh absent\n\
        lokyr-install done\n";
    let end = Ended::of(Some(0), neither);
    assert_eq!(end.entry, Install::ThereAlready);
    assert_eq!(
        end.shells.as_ref().map(|shells| shells.absent.clone()),
        Some(vec![Shell::Zsh, Shell::Bash])
    );
    assert_eq!(
        (end.kept(), end.status()),
        (Some(Kept::Installed(INTEGRATION)), 0)
    );
    // A startup file that could not be written, or files that could not:
    // a host of the entry alone, which the next install tries again, of a
    // status that tells it.
    for told in [
        "lokyr-install files written /f\nlokyr-install zsh added /z\nlokyr-install bash unwritable /b\n",
        "lokyr-install files written /f\nlokyr-install zsh unwritable\n",
        "lokyr-install files failed /f\n",
        "lokyr-install files failed\n",
        "",
    ] {
        let output = format!("lokyr-install entry installed\n{told}lokyr-install done\n");
        let end = Ended::of(Some(0), &output);
        assert_eq!(end.entry, Install::Installed, "{told:?}");
        assert!(!end.shells_whole(), "{told:?}");
        assert_eq!(
            (end.kept(), end.status()),
            (Some(Kept::Installed(ENTRY_ALONE)), 1),
            "{told:?}"
        );
    }
    // No entry: a host that cannot take it, whatever the shells took.
    let failed = "lokyr-install entry failed\nlokyr-install files written /f\n\
        lokyr-install bash added /b\nlokyr-install done\n";
    let end = Ended::of(Some(0), failed);
    assert_eq!(end.entry, Install::Failed);
    assert!(end.shells_whole());
    assert_eq!((end.kept(), end.status()), (Some(Kept::Failed), 1));
    // What it reads of the lines: the first entry and the first files told,
    // a shell's line after the files' alone, no shell that it does not
    // know, a path within its bound, and its startup files within theirs.
    let long = "x".repeat(MOST_PATH + 1);
    let mut odd = format!(
        "lokyr-install bash added /early\nlokyr-install entry there\nlokyr-install entry failed\n\
         lokyr-install files written /f\nlokyr-install files failed /g\nlokyr-install tcsh added /c\n\
         lokyr-install zsh added {long}\n"
    );
    for at in 0..MOST_STARTUPS {
        odd.push_str(&format!("lokyr-install bash added /{at}\n"));
    }
    odd.push_str("lokyr-install done\n");
    let end = Ended::of(Some(0), &odd);
    assert_eq!(end.entry, Install::ThereAlready);
    let shells = end.shells.unwrap();
    assert_eq!(shells.folder.as_deref(), Some("/f"));
    assert!(shells.written);
    assert_eq!(shells.startups.len(), MOST_STARTUPS);
    assert_eq!(
        shells.startups[0],
        Startup {
            shell: Shell::Zsh,
            file: None,
            sourcing: Sourcing::Added
        }
    );
    assert_eq!(
        shells.startups[1..],
        (0..MOST_STARTUPS - 1)
            .map(|at| startup(Shell::Bash, &format!("/{at}"), Sourcing::Added))
            .collect::<Vec<_>>()
    );
    // A host that the file keeps as up to date: nothing new, of no failure.
    assert_eq!(
        (Ended::UP_TO_DATE.kept(), Ended::UP_TO_DATE.status()),
        (None, 0)
    );
    assert!(Install::UpToDate.holds_entry() && Install::ThereAlready.holds_entry());
    assert!(!Install::Failed.holds_entry() && !Install::NoConnection.holds_entry());
}

fn unloaded(shell: Shell, file: &str, end: Unload) -> Unloaded {
    Unloaded {
        shell,
        file: Some(file.to_owned()),
        end,
    }
}

#[test]
fn a_removal_s_end_is_what_its_script_tells_on_its_output() {
    // No connection, of ssh's own code or a signal, whatever the output:
    // nothing new of the host.
    for status in [Some(CONNECTION_FAILED), None] {
        let end = Removed::of(
            status,
            "lokyr-remove entry removed\nlokyr-remove files absent /f\nlokyr-remove done\n",
        );
        assert_eq!(end, Removed::NoConnection);
        assert_eq!((end.kept(), end.status()), (None, 255));
    }
    // A script that did not run to its end, or that found no home, or
    // that told no entry or no files, as of another script's: not known,
    // and a host of none from now on, which an install puts back whole.
    for output in [
        "",
        "sh: not found\n",
        "lokyr-remove entry removed\nlokyr-remove files removed /f\n",
        "lokyr-remove entry removed\nlokyr-remove files removed /f\nlokyr-remove done now\n",
        "lokyr-remove home failed\nlokyr-remove done\n",
        "lokyr-remove entry removed\nlokyr-remove home failed\nlokyr-remove files absent /f\n\
         lokyr-remove done\n",
        "lokyr-remove entry removed\nlokyr-remove done\n",
        "lokyr-remove files removed /f\nlokyr-remove done\n",
        "lokyr-install entry installed\nlokyr-install files written /f\nlokyr-install done\n",
    ] {
        let end = Removed::of(Some(0), output);
        assert_eq!(end, Removed::Failed, "{output:?}");
        assert_eq!((end.kept(), end.status()), (Some(Kept::Told), 1));
    }
    // A whole removal, among the lines of a startup file of the host's
    // that prints: the entry, the files and each line, fish's file.
    let whole = "Welcome\nmotd: entry failed\nlokyr-remove entry removed\n\
        lokyr-remove zsh removed /home/me/.zshrc\nlokyr-remove bash removed /home/me/.bashrc\n\
        lokyr-remove bash removed /home/me/my profile\n\
        lokyr-remove files removed /home/me/.local/share/lokyr/shell-integration\n\
        lokyr-remove fish removed /home/me/.config/fish/conf.d/lokyr.fish\nlokyr-remove done\n";
    let end = Removed::of(Some(0), whole);
    let taken = Taken {
        entry: Removal::Removed,
        folder: Some("/home/me/.local/share/lokyr/shell-integration".to_owned()),
        files: Removal::Removed,
        startups: vec![
            unloaded(Shell::Zsh, "/home/me/.zshrc", Unload::Removed),
            unloaded(Shell::Bash, "/home/me/.bashrc", Unload::Removed),
            unloaded(Shell::Bash, "/home/me/my profile", Unload::Removed),
            unloaded(
                Shell::Fish,
                "/home/me/.config/fish/conf.d/lokyr.fish",
                Unload::Removed,
            ),
        ],
    };
    assert_eq!(end, Removed::Ran(taken.clone()));
    assert!(taken.whole() && !taken.nothing());
    assert_eq!((end.kept(), end.status()), (Some(Kept::Told), 0));
    // A host of nothing of it: whole, and nothing.
    let none = "lokyr-remove entry absent\nlokyr-remove files absent /f\nlokyr-remove done\n";
    let end = Removed::of(Some(0), none);
    let Removed::Ran(taken) = &end else {
        panic!("{end:?}");
    };
    assert!(taken.nothing() && taken.whole());
    assert_eq!((end.kept(), end.status()), (Some(Kept::Told), 0));
    // The lines alone, as of files that went by hand: whole, and not
    // nothing.
    let lines = "lokyr-remove entry absent\nlokyr-remove files absent /f\n\
        lokyr-remove bash removed /b\nlokyr-remove done\n";
    let Removed::Ran(taken) = Removed::of(Some(0), lines) else {
        panic!("{lines}");
    };
    assert!(taken.whole() && !taken.nothing());
    // A part of it left: a line or fish's file that could not go, or the
    // files; of a status that tells it, a host of none all the same.
    for told in [
        "lokyr-remove files removed /f\nlokyr-remove bash unwritable /b\n",
        "lokyr-remove files removed /f\nlokyr-remove zsh unwritable\n",
        "lokyr-remove files removed /f\nlokyr-remove zsh cut /z.12.part\n",
        "lokyr-remove files absent /f\nlokyr-remove fish failed /c\n",
        "lokyr-remove files failed /f\n",
        "lokyr-remove files failed\n",
    ] {
        let output = format!("lokyr-remove entry removed\n{told}lokyr-remove done\n");
        let end = Removed::of(Some(0), &output);
        let Removed::Ran(taken) = &end else {
            panic!("{told:?}: {end:?}");
        };
        assert!(!taken.whole() && !taken.nothing(), "{told:?}");
        assert_eq!((end.kept(), end.status()), (Some(Kept::Told), 1));
    }
    // What it tells of each startup file: gone, as it was, or cut, of the
    // file that holds its lines whole.
    let ends = "lokyr-remove entry removed\nlokyr-remove files removed /f\n\
        lokyr-remove bash removed /b\nlokyr-remove bash unwritable /p\n\
        lokyr-remove zsh cut /z.12.part\nlokyr-remove fish failed /c\nlokyr-remove done\n";
    let Removed::Ran(taken) = Removed::of(Some(0), ends) else {
        panic!("{ends}");
    };
    assert_eq!(
        taken.startups,
        [
            unloaded(Shell::Bash, "/b", Unload::Removed),
            unloaded(Shell::Bash, "/p", Unload::Kept),
            unloaded(Shell::Zsh, "/z.12.part", Unload::Cut),
            unloaded(Shell::Fish, "/c", Unload::Kept),
        ]
    );
    // The entry still there, as of the system's own: a host of the entry
    // alone, which the next install brings up to date.
    let kept_entry = "lokyr-remove entry kept\nlokyr-remove files removed /f\nlokyr-remove done\n";
    let end = Removed::of(Some(0), kept_entry);
    let Removed::Ran(taken) = &end else {
        panic!("{end:?}");
    };
    assert_eq!(taken.entry, Removal::Failed);
    assert!(!taken.whole() && !taken.nothing());
    assert_eq!(
        (end.kept(), end.status()),
        (Some(Kept::Installed(ENTRY_ALONE)), 1)
    );
    // What it reads of the lines: the first entry and the first files told,
    // no shell that it does not know, a path within its bound, and its
    // startup files within theirs.
    let long = "x".repeat(MOST_PATH + 1);
    let mut odd = format!(
        "lokyr-remove entry absent\nlokyr-remove entry kept\nlokyr-remove files absent /f\n\
         lokyr-remove files failed /g\nlokyr-remove tcsh removed /c\nlokyr-remove zsh removed {long}\n"
    );
    for at in 0..MOST_STARTUPS {
        odd.push_str(&format!("lokyr-remove bash removed /{at}\n"));
    }
    odd.push_str("lokyr-remove done\n");
    let Removed::Ran(taken) = Removed::of(Some(0), &odd) else {
        panic!("{odd}");
    };
    assert_eq!(
        (taken.entry, taken.files, taken.folder.as_deref()),
        (Removal::Absent, Removal::Absent, Some("/f"))
    );
    assert_eq!(taken.startups.len(), MOST_STARTUPS);
    assert_eq!(
        taken.startups[0],
        Unloaded {
            shell: Shell::Zsh,
            file: None,
            end: Unload::Removed
        }
    );
    assert_eq!(
        taken.startups[1..],
        (0..MOST_STARTUPS - 1)
            .map(|at| unloaded(Shell::Bash, &format!("/{at}"), Unload::Removed))
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_host_is_up_to_date_of_this_build_s_number_or_more() {
    assert!(Kept::Installed(INTEGRATION).up_to_date());
    assert!(Kept::Installed(INTEGRATION + 1).up_to_date());
    assert!(!Kept::Installed(INTEGRATION - 1).up_to_date());
    assert!(Kept::Installed(INTEGRATION - 1).holds_entry());
    for kept in [Kept::Failed, Kept::Told] {
        assert!(!kept.up_to_date() && !kept.holds_entry(), "{kept:?}");
    }
}

/// The digests of the entry and of zsh's, bash's and fish's integration on
/// a host that [`INTEGRATION`] numbers.
const DIGESTS: [u64; 4] = [
    0x38ba_6502_0f20_ec3c,
    0x40ae_f5f7_2a6d_8350,
    0xd253_03f9_f2e2_d480,
    0x56e2_2609_bcd3_b3c7,
];

/// FNV-1a of `bytes`, 64 bits.
fn digest(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[test]
fn the_integration_s_number_goes_with_what_an_install_puts_on_a_host() {
    // The entry and the shells' integration on a host, without their
    // comments, which change nothing that a host does. A change of one of
    // them is one for the hosts to take: raise `INTEGRATION`, then write
    // the new digests here.
    let without_comments = |text: &str| -> String {
        text.lines()
            .filter(|line| !line.trim_start().starts_with('#'))
            .flat_map(|line| [line, "\n"])
            .collect()
    };
    let digests = [
        TERMINFO_SOURCE.to_owned(),
        host_integration::zsh(),
        host_integration::bash(),
        host_integration::fish(),
    ]
    .map(|text| digest(without_comments(&text).as_bytes()));
    assert_eq!(
        (INTEGRATION, digests),
        (5, DIGESTS),
        "what an install puts on a host changed: raise INTEGRATION, and write its digests in \
         this test"
    );
}

#[test]
fn what_a_host_took_is_remembered_once_in_its_file() {
    let folder = std::env::temp_dir().join(format!("lokyr-ssh-hosts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let file = folder.join("state").join(HOSTS_FILE);
    assert!(hosts(&file).is_empty());
    remember(&file, "me@a:22", Kept::Failed).unwrap();
    remember(&file, "me@b:22", Kept::Installed(3)).unwrap();
    remember(&file, "me@c:22", Kept::Told).unwrap();
    remember(&file, "me@a:22", Kept::Installed(1)).unwrap();
    remember(&file, "bad\nkey", Kept::Installed(1)).unwrap();
    assert_eq!(
        hosts(&file),
        [
            (Kept::Installed(3), "me@b:22".to_owned()),
            (Kept::Told, "me@c:22".to_owned()),
            (Kept::Installed(1), "me@a:22".to_owned())
        ]
    );
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "installed 3 me@b:22\ntold me@c:22\ninstalled 1 me@a:22\n"
    );
    assert_eq!(kept(&file, "me@a:22"), Some(Kept::Installed(1)));
    assert_eq!(kept(&file, "me@c:22"), Some(Kept::Told));
    assert_eq!(kept(&file, "me@d:22"), None);
    // A line of another form is left out: another word, an install of no
    // number or of what is none, a line of no host.
    let lines = "failed me@a:22\nsomething else\ninstalled me@b:22\ninstalled two me@e:22\n\
                 installed -1 me@f:22\ninstalled 2 \ntold\n";
    std::fs::write(&file, lines).unwrap();
    assert_eq!(hosts(&file), [(Kept::Failed, "me@a:22".to_owned())]);
    // A key of no text is not kept, and the file stays as it is.
    remember(&file, "", Kept::Installed(1)).unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), lines);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn the_file_of_the_hosts_keeps_the_latest_of_its_most() {
    let folder = std::env::temp_dir().join(format!("lokyr-ssh-most-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join(HOSTS_FILE);
    let full: String = (0..MOST_HOSTS)
        .map(|host| format!("installed 1 me@host-{host}:22\n"))
        .collect();
    std::fs::write(&file, full).unwrap();
    remember(&file, "me@new:22", Kept::Failed).unwrap();
    let kept = hosts(&file);
    assert_eq!(kept.len(), MOST_HOSTS);
    assert_eq!(kept[0].1, "me@host-1:22");
    assert_eq!(kept[MOST_HOSTS - 1], (Kept::Failed, "me@new:22".to_owned()));
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_told_host_is_taken_once_of_its_terminal_while_fresh_and_of_its_name() {
    const KEY: &str = "me@build:22";
    let folder = folder("told-terminal");
    let told = folder.join(TOLD_FOLDER);
    let now = SystemTime::now;
    let key = || Some(KEY.to_owned());
    // Nothing kept: nothing told.
    assert_eq!(take_told(&told, 7, "build", now()), None);
    tell(&told, 7, "build", KEY).unwrap();
    assert_eq!(
        std::fs::read_to_string(told.join("7")).unwrap(),
        format!("build\n{KEY}\n")
    );
    // Another terminal's: nothing, and what the first keeps stays.
    assert_eq!(take_told(&told, 8, "build", now()), None);
    assert!(told.join("7").exists());
    // Its own, once, of the host's key.
    assert_eq!(take_told(&told, 7, "build", now()), key());
    assert!(!told.join("7").exists());
    assert_eq!(take_told(&told, 7, "build", now()), None);
    // Of another host, or of a name that starts as the host's, nothing,
    // and it goes all the same.
    for other in ["web", "build-3", "buil", ""] {
        tell(&told, 7, "build", KEY).unwrap();
        assert_eq!(take_told(&told, 7, other, now()), None, "{other}");
        assert!(!told.join("7").exists(), "{other}");
    }
    tell(&told, 7, "build-3", KEY).unwrap();
    assert_eq!(take_told(&told, 7, "build", now()), None);
    // A new one takes the place of the last of its terminal.
    tell(&told, 7, "web", "me@web:22").unwrap();
    tell(&told, 7, "build", KEY).unwrap();
    assert_eq!(take_told(&told, 7, "build", now()), key());
    // One older than it waits: nothing, and it goes.
    tell(&told, 7, "build", KEY).unwrap();
    let late = now() + TOLD_WAITS + Duration::from_secs(1);
    assert_eq!(take_told(&told, 7, "build", late), None);
    assert!(!told.join("7").exists());
    // A host or a key of a line's break, or of none: nothing kept.
    for (host, key) in [
        ("a\nb", KEY),
        ("a\rb", KEY),
        ("", KEY),
        ("build", "a\nb"),
        ("build", ""),
    ] {
        tell(&told, 9, host, key).unwrap();
        assert!(!told.join("9").exists(), "{host:?} {key:?}");
    }
    // A file not whole, as of a host's line alone, or of a key cut short
    // or of more lines: nothing, and it goes.
    std::fs::create_dir_all(&told).unwrap();
    for text in [
        "build\n",
        "build",
        "build\nme@bui",
        "build\n\n",
        "build\nme@build:22\nmore\n",
    ] {
        std::fs::write(told.join("7"), text).unwrap();
        assert_eq!(take_told(&told, 7, "build", now()), None, "{text:?}");
        assert!(!told.join("7").exists(), "{text:?}");
    }
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_session_of_the_shell_s_term_goes_as_it_is_without_asking_ssh() {
    // Another TERM, a remote command: the TERM as it is, of no ssh run.
    let on = terminal(true, &[]);
    assert_eq!(
        term(&args("build"), "xterm-256color", &on, None),
        ("xterm-256color".to_owned(), None)
    );
    assert_eq!(
        term(&args("build ls"), "xterm-lokyr", &on, None),
        ("xterm-lokyr".to_owned(), None)
    );
}

#[test]
fn the_ssh_in_a_foreground_is_seen_of_an_interactive_session_alone() {
    let seen_of = |program: &str, line: &str| seen(program, &args(line));
    assert_eq!(
        seen_of("ssh", "ssh -p 2222 me@build"),
        Some(args("-p 2222 me@build"))
    );
    // Its name as it was started, a path too: the program's own tells it.
    assert_eq!(seen_of("ssh", "/usr/bin/ssh build"), Some(args("build")));
    // A remote command, no destination, an option of no session, no
    // argument at all: none.
    assert_eq!(seen_of("ssh", "ssh build ls"), None);
    assert_eq!(seen_of("ssh", "ssh -p 2222"), None);
    assert_eq!(seen_of("ssh", "ssh -N build"), None);
    assert_eq!(seen_of("ssh", "ssh"), None);
    assert_eq!(seen("ssh", &[]), None);
    // Another program of those arguments: none.
    assert_eq!(seen_of("mosh", "ssh build"), None);
    assert_eq!(seen_of("zsh", "zsh build"), None);
    // The arguments of another program, read as the foreground changed
    // under the look that found ssh: none, a path that ends otherwise too.
    assert_eq!(seen_of("ssh", "vim build"), None);
    assert_eq!(seen_of("ssh", "/opt/ssh/vim build"), None);
    assert_eq!(seen_of("ssh", "-zsh"), None);
}

/// A folder of the test's own, empty.
fn folder(test: &str) -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!("lokyr-ssh-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn a_session_s_host_is_of_the_config_that_the_named_ssh_prints() {
    let folder = folder("target");
    let config = folder.join("config");
    std::fs::write(
        &config,
        "Host build\n  HostName build-3.example\n  User me\n  Port 2222\n",
    )
    .unwrap();
    let session = vec![
        "-F".to_owned(),
        config.display().to_string(),
        "build".to_owned(),
    ];
    // The system's ssh, by its name: the host by the config's name, user
    // and port.
    assert_eq!(
        super::target(Path::new(SSH), &session).map(|target| target.key()),
        Some("me@build-3.example:2222".to_owned())
    );
    // What the config reaches a host through, and the name of its key,
    // as that ssh prints them: two hosts of one address are two hosts; a
    // jump of the command line as one of the config.
    std::fs::write(
        &config,
        "Host web-a\n  ProxyJump bastion-a\n\
         Host web-b\n  ProxyJump me@bastion-b:2200\n\
         Host web-c\n  ProxyCommand nc -X 5 -x proxy:1080 %h %p\n\
         Host web-d\n  HostKeyAlias web-d.internal\n\
         Host web-e\n  ProxyJump none\n  ProxyCommand none\n\
         Host web-*\n  HostName 10.0.0.5\n  User me\n",
    )
    .unwrap();
    let key_of = |words: &[&str]| {
        let mut session = vec!["-F".to_owned(), config.display().to_string()];
        session.extend(words.iter().map(|&word| word.to_owned()));
        super::target(Path::new(SSH), &session).map(|target| target.key())
    };
    for (words, key) in [
        (&["web-a"][..], "me@10.0.0.5:22 ProxyJump=bastion-a"),
        (&["web-b"], "me@10.0.0.5:22 ProxyJump=me@bastion-b:2200"),
        (&["web-c"], "me@10.0.0.5:22 ProxyCommand=#e67197124c708c3a"),
        (&["web-d"], "me@10.0.0.5:22 HostKeyAlias=web-d.internal"),
        (&["web-e"], "me@10.0.0.5:22"),
        (&["web-f"], "me@10.0.0.5:22"),
        (
            &["-J", "bastion-a", "web-f"],
            "me@10.0.0.5:22 ProxyJump=bastion-a",
        ),
        (
            &[
                "-o",
                "HostKeyAlias=web-f.internal",
                "-J",
                "bastion-a",
                "web-f",
            ],
            "me@10.0.0.5:22 HostKeyAlias=web-f.internal ProxyJump=bastion-a",
        ),
    ] {
        assert_eq!(key_of(words).as_deref(), Some(key), "{words:?}");
    }
    // An ssh that is not there, and arguments that ssh refuses: none.
    assert_eq!(super::target(&folder.join("ssh"), &session), None);
    let mut refused = vec!["-o".to_owned(), "NoSuchOption=1".to_owned()];
    refused.extend(session);
    assert_eq!(super::target(Path::new(SSH), &refused), None);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn an_install_asks_nothing_of_a_host_that_the_file_keeps_as_up_to_date() {
    let folder = folder("up-to-date");
    let (hosts, ran) = (folder.join("hosts"), folder.join("ran"));
    // An ssh of the test's, which tells the arguments that it ran of and
    // that no connection came of it.
    let ssh = folder.join("ssh");
    let body = format!(
        "#!/bin/sh\n[ \"$1\" = ready ] && exit 0\nprintf '%s\\n' \"$*\" >> '{}'\nexit 255\n",
        ran.display()
    );
    std::fs::write(&ssh, body).unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&ssh, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    // A file just written is busy while another test's fork holds it open:
    // the test goes on once the system runs it.
    let start = std::time::Instant::now();
    while let Err(error) = Command::new(&ssh).arg("ready").status() {
        assert_eq!(error.kind(), std::io::ErrorKind::ExecutableFileBusy);
        assert!(start.elapsed() < std::time::Duration::from_secs(10));
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let runs = || std::fs::read_to_string(&ran).map_or(0, |told| told.lines().count());
    // A session that reaches no host, whichever ssh runs it.
    let session = args("-o ProxyCommand=false me@build");
    let key = "me@build:22";
    // A host of this build's integration, or of a later one: no ssh runs,
    // and the file stays as it is.
    for number in [INTEGRATION, INTEGRATION + 1] {
        remember(&hosts, key, Kept::Installed(number)).unwrap();
        assert_eq!(
            install(&ssh, &session, key, Some(&hosts)),
            Ended::UP_TO_DATE
        );
        assert_eq!(runs(), 0);
        assert_eq!(kept(&hosts, key), Some(Kept::Installed(number)));
    }
    // An older one, a host that failed, one that was told of, another
    // host's line, no file: the install's ssh runs, once each, which here
    // does not connect, and nothing changes of what the file kept.
    let mut ran_so_far = 0;
    for older in [Kept::Installed(INTEGRATION - 1), Kept::Failed, Kept::Told] {
        remember(&hosts, key, older).unwrap();
        assert_eq!(
            install(&ssh, &session, key, Some(&hosts)).entry,
            Install::NoConnection
        );
        ran_so_far += 1;
        assert_eq!(runs(), ran_so_far, "{older:?}");
        assert_eq!(kept(&hosts, key), Some(older));
    }
    assert_eq!(
        install(&ssh, &session, "me@other:22", Some(&hosts)).entry,
        Install::NoConnection
    );
    assert_eq!(
        install(&ssh, &session, key, None).entry,
        Install::NoConnection
    );
    assert_eq!(runs(), ran_so_far + 2);
    // Each of the install's own arguments around the session's, of no
    // terminal, no forwarding and no command of the config's.
    let told = std::fs::read_to_string(&ran).unwrap();
    assert!(
        told.lines()
            .all(|line| line == install_args(&session).join(" ")),
        "{told}"
    );
    // An ssh that is not there is no connection either.
    assert_eq!(
        install(&folder.join("none"), &session, "me@other:22", Some(&hosts)).entry,
        Install::NoConnection
    );
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_removal_asks_the_host_whatever_its_file_keeps_and_keeps_what_is_left() {
    let folder = folder("remove");
    let (hosts, ran, script, answer) = (
        folder.join("hosts"),
        folder.join("ran"),
        folder.join("script"),
        folder.join("answer"),
    );
    // An ssh of the test's, which keeps the arguments that it ran of and
    // the script that it read, then tells what the test's answer holds,
    // of the status of its first line.
    let ssh = folder.join("ssh");
    let body = format!(
        "#!/bin/sh\n[ \"$1\" = ready ] && exit 0\nprintf '%s\\n' \"$*\" >> '{ran}'\n\
         cat > '{script}'\n{{ read -r status; cat; }} < '{answer}'\nexit \"$status\"\n",
        ran = ran.display(),
        script = script.display(),
        answer = answer.display()
    );
    std::fs::write(&ssh, body).unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&ssh, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    // A file just written is busy while another test's fork holds it open:
    // the test goes on once the system runs it.
    let start = std::time::Instant::now();
    while let Err(error) = Command::new(&ssh).arg("ready").status() {
        assert_eq!(error.kind(), std::io::ErrorKind::ExecutableFileBusy);
        assert!(start.elapsed() < std::time::Duration::from_secs(10));
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let runs = || std::fs::read_to_string(&ran).map_or(0, |told| told.lines().count());
    let session = args("-p 2222 me@build");
    let key = "me@build:2222";
    let whole = "0\nlokyr-remove entry removed\nlokyr-remove files removed /f\nlokyr-remove done\n";
    // Whatever the file keeps of the host, up to date too, or nothing: the
    // host is asked, of the removal's script, and kept as one of none.
    let mut ran_so_far = 0;
    for before in [
        Some(Kept::Installed(INTEGRATION)),
        Some(Kept::Installed(ENTRY_ALONE)),
        Some(Kept::Failed),
        None,
    ] {
        std::fs::write(&hosts, "").unwrap();
        if let Some(before) = before {
            remember(&hosts, key, before).unwrap();
        }
        remember(&hosts, "me@other:22", Kept::Installed(INTEGRATION)).unwrap();
        std::fs::write(&answer, whole).unwrap();
        let end = remove(&ssh, &session, key, Some(&hosts));
        assert_eq!(end.status(), 0, "{before:?}");
        ran_so_far += 1;
        assert_eq!(runs(), ran_so_far, "{before:?}");
        assert_eq!(std::fs::read_to_string(&script).unwrap(), REMOVE_SCRIPT);
        assert_eq!(kept(&hosts, key), Some(Kept::Told), "{before:?}");
        // Another host's line as it was.
        assert_eq!(
            kept(&hosts, "me@other:22"),
            Some(Kept::Installed(INTEGRATION))
        );
    }
    // The entry still there: a host of the entry alone.
    std::fs::write(
        &answer,
        "0\nlokyr-remove entry kept\nlokyr-remove files removed /f\nlokyr-remove done\n",
    )
    .unwrap();
    assert_eq!(remove(&ssh, &session, key, Some(&hosts)).status(), 1);
    assert_eq!(kept(&hosts, key), Some(Kept::Installed(ENTRY_ALONE)));
    // No connection: the file as it was; no file, nothing written.
    std::fs::write(&answer, "255\n").unwrap();
    assert_eq!(
        remove(&ssh, &session, key, Some(&hosts)),
        Removed::NoConnection
    );
    assert_eq!(kept(&hosts, key), Some(Kept::Installed(ENTRY_ALONE)));
    std::fs::write(&answer, whole).unwrap();
    assert_eq!(remove(&ssh, &session, key, None).status(), 0);
    assert_eq!(kept(&hosts, key), Some(Kept::Installed(ENTRY_ALONE)));
    // Each of the install's own arguments around the session's.
    let told = std::fs::read_to_string(&ran).unwrap();
    assert_eq!(told.lines().count(), ran_so_far + 3);
    assert!(
        told.lines()
            .all(|line| line == install_args(&session).join(" ")),
        "{told}"
    );
    // An ssh that is not there is no connection either.
    assert_eq!(
        remove(&folder.join("none"), &session, key, Some(&hosts)),
        Removed::NoConnection
    );
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn an_install_ends_of_a_host_that_tells_more_than_its_report() {
    let folder = folder("noisy");
    let hosts = folder.join("hosts");
    // An ssh of the test's that takes the script, tells a whole install,
    // then text without end, as a startup file of the host's might print.
    let ssh = folder.join("ssh");
    let body = "#!/bin/sh\n[ \"$1\" = ready ] && exit 0\ncat > /dev/null\nprintf 'lokyr-install \
                entry installed\\nlokyr-install files written /h/lokyr\\nlokyr-install done\\n'\n\
                yes x\nexit 0\n";
    std::fs::write(&ssh, body).unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&ssh, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    // A file just written is busy while another test's fork holds it open:
    // the test goes on once the system runs it.
    let start = std::time::Instant::now();
    while let Err(error) = Command::new(&ssh).arg("ready").status() {
        assert_eq!(error.kind(), std::io::ErrorKind::ExecutableFileBusy);
        assert!(start.elapsed() < std::time::Duration::from_secs(10));
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    // The install ends, of the report that came first; an install that
    // read on, or waited for its ssh, which waits to write the rest, would
    // never end, told here after a deadline far past a run's.
    let (sender, ended) = std::sync::mpsc::channel();
    let (ran_ssh, ran_hosts) = (ssh.clone(), hosts.clone());
    std::thread::spawn(move || {
        let session = args("me@noisy");
        let _ = sender.send(install(&ran_ssh, &session, "me@noisy:22", Some(&ran_hosts)));
    });
    let end = ended
        .recv_timeout(std::time::Duration::from_secs(120))
        .expect("the install never ended");
    assert_eq!(end.entry, Install::Installed);
    assert!(end.shells_whole());
    assert_eq!(
        kept(&hosts, "me@noisy:22"),
        Some(Kept::Installed(INTEGRATION))
    );
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn the_sessions_after_an_install_get_what_the_config_tells_of_their_host() {
    let of = |term: &str, on: bool, ignored: &[&str], line: &str| {
        let terminal = TerminalConfig {
            term: term.to_owned().try_into().unwrap(),
            ..terminal(on, ignored)
        };
        next(&args(line), &terminal, &target("build-3.example.com"))
    };
    // The terminal's own names, whether the shells' ssh picks or leaves
    // the session's.
    for term in OWN_TERMS {
        assert_eq!(of(term, true, &[], "build"), Next::Own, "{term}");
        assert_eq!(of(term, false, &[], "build"), Next::Own, "{term}");
        assert_eq!(of(term, true, &["other"], "build"), Next::Own, "{term}");
        // A host that the config ignores, as typed or by its name, keeps
        // the fallback, while the shells' ssh picks.
        for (ignored, line) in [
            ("build", "me@build"),
            ("*.example.com", "-p 2222 build"),
            ("BUILD-?.example.com", "build"),
        ] {
            assert_eq!(of(term, true, &[ignored], line), Next::Ignored, "{line}");
            assert_eq!(of(term, false, &[ignored], line), Next::Own, "{line}");
        }
    }
    // Any other name is the sessions', whatever the host holds.
    for term in [FALLBACK_TERM, "xterm", "xterm-lokyr-2", "vt220"] {
        assert_eq!(of(term, true, &[], "build"), Next::OtherTerm, "{term}");
        assert_eq!(of(term, true, &["build"], "build"), Next::OtherTerm);
        assert_eq!(of(term, false, &[], "build"), Next::OtherTerm, "{term}");
    }
}
