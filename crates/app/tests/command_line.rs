//! The tools of the command line: the config written out whole, and the
//! check of a config file, as scripts run them.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use lokyr_pkg_model::identity::Identity;

/// The config's folder in `XDG_CONFIG_HOME`, of the build's identity, which
/// the app under test shares.
fn folder() -> &'static str {
    Identity::of_build().folder()
}

/// How long a run of the app may take, past which the test ends it and
/// fails, rather than hold CI's runner until its job's limit.
const DEADLINE: Duration = Duration::from_secs(120);

/// A directory of the test's own, empty, as `XDG_CONFIG_HOME`.
fn directory(test: &str) -> PathBuf {
    let directory =
        std::env::temp_dir().join(format!("lokyr-command-line-{test}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    directory
}

/// Runs the app with `args`, its config in `config_home`, for
/// [`DEADLINE`] at most.
fn lokyr(config_home: &Path, args: &[&str]) -> Output {
    lokyr_of(config_home, args, &[])
}

/// Runs the app as [`lokyr`] does, of the environment's `variables` too.
fn lokyr_of(config_home: &Path, args: &[&str], variables: &[(&str, &str)]) -> Output {
    lokyr_typed(config_home, args, variables, None)
}

/// The size of the terminal that [`lokyr_typed`] gives the app that reads
/// keys, its columns and its rows: one that shows whole all that the asked
/// install tells in these tests, its longest command too.
const ROOMY: (u16, u16) = (200, 60);

/// Runs the app as [`lokyr_of`] does: of the `keys` that its input holds,
/// then its end, in the folder `config_home`, in a terminal of [`ROOMY`],
/// as [`lokyr_sized`] does; or of the test's own input and folder, and of
/// no terminal, for none. Its texts are English's, of a locale that names
/// no language, unless `variables` name one.
fn lokyr_typed(
    config_home: &Path,
    args: &[&str],
    variables: &[(&str, &str)],
    keys: Option<&[u8]>,
) -> Output {
    match keys {
        Some(keys) => lokyr_sized(config_home, args, variables, keys, ROOMY),
        None => lokyr_piped(config_home, args, variables, None),
    }
}

/// Runs the app with `args`, its config in `config_home`, of the
/// environment's `variables` too, for [`DEADLINE`] at most, of no terminal:
/// its output and its errors are pipes, and its input the `keys`, then its
/// end, in the folder `config_home`, or the test's own input and folder for
/// none.
fn lokyr_piped(
    config_home: &Path,
    args: &[&str],
    variables: &[(&str, &str)],
    keys: Option<&[u8]>,
) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_lokyr"));
    command
        .args(args)
        .env("XDG_CONFIG_HOME", config_home)
        .env("LC_ALL", "C")
        .envs(variables.iter().copied())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if keys.is_some() {
        command.stdin(Stdio::piped()).current_dir(config_home);
    }
    let mut child = command.spawn().unwrap();
    if let (Some(keys), Some(mut input)) = (keys, child.stdin.take()) {
        // An app that ended before it read them all closed its input.
        let _ = input.write_all(keys);
    }
    let stdout = drain(child.stdout.take().unwrap());
    let stderr = drain(child.stderr.take().unwrap());
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if start.elapsed() > DEADLINE {
            let _ = child.kill();
            let _ = child.wait();
            panic!("lokyr {args:?} ran past {DEADLINE:?}");
        }
        thread::sleep(Duration::from_millis(20));
    };
    Output {
        status,
        stdout: stdout.join().unwrap(),
        stderr: stderr.join().unwrap(),
    }
}

/// Runs the app as [`lokyr_piped`] does, in the folder `config_home`, in a
/// terminal of `size`, its columns and its rows: its output is what the
/// terminal took, each line's end as the app wrote it; its input is the
/// `keys`, then its end, as a file gives them, so that the app reads them
/// as they are; and its errors are apart.
fn lokyr_sized(
    config_home: &Path,
    args: &[&str],
    variables: &[(&str, &str)],
    keys: &[u8],
    size: (u16, u16),
) -> Output {
    use std::os::unix::process::ExitStatusExt;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use lokyr_pty::{Options, Program, Size, spawn};
    static RUNS: AtomicUsize = AtomicUsize::new(0);
    let files = std::env::temp_dir().join(format!(
        "lokyr-command-line-typed-{}-{}",
        std::process::id(),
        RUNS.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&files);
    fs::create_dir_all(&files).unwrap();
    let (typed, errors) = (files.join("keys"), files.join("errors"));
    fs::write(&typed, keys).unwrap();
    // A shell gives the app its input and takes its errors, then tells how
    // it ended between two marks that no text of the app's holds.
    let mut words = vec![
        "-c",
        "keys=$0; errors=$1; shift; \"$@\" < \"$keys\" 2> \"$errors\"; printf '\\036%s\\037' \"$?\"",
        typed.to_str().unwrap(),
        errors.to_str().unwrap(),
        env!("CARGO_BIN_EXE_lokyr"),
    ];
    words.extend_from_slice(args);
    let mut options = Options::new(Program::command("/bin/sh", words), "xterm-256color");
    options.working_directory = Some(config_home.to_owned());
    options.size = Size {
        cols: size.0,
        rows: size.1,
        width: 0,
        height: 0,
    };
    options.env = vec![
        ("XDG_CONFIG_HOME".into(), config_home.into()),
        ("LC_ALL".into(), "C".into()),
    ];
    options.env.extend(
        variables
            .iter()
            .map(|&(name, value)| (name.into(), value.into())),
    );
    let mut pty = spawn(&options).unwrap();
    let mut screen = Screen::new(pty.reader().unwrap());
    let told = screen.until("\u{1f}").replace("\r\n", "\n");
    let (stdout, end) = told.split_once('\u{1e}').unwrap();
    let code: i32 = end.trim_end_matches('\u{1f}').parse().unwrap();
    let _ = ended(&mut pty);
    let stderr = fs::read(&errors).unwrap();
    fs::remove_dir_all(&files).unwrap();
    Output {
        status: std::process::ExitStatus::from_raw(code << 8),
        stdout: stdout.as_bytes().to_vec(),
        stderr,
    }
}

/// The bytes of `pipe`, read to its end on a thread of their own.
fn drain(mut pipe: impl Read + Send + 'static) -> JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        bytes
    })
}

/// Whether the app told that no frame showed, without a GPU, or with a
/// display that sleeps or that the machine lacks, as some CI's.
fn showed_no_frame(stderr: &str) -> bool {
    stderr.contains("without a GPU")
        || stderr.contains("no Metal device")
        || stderr.contains("no frame showed on the display")
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}

#[test]
fn the_written_defaults_check_as_valid() {
    let home = directory("defaults");
    for args in [
        &["+show-config", "--default"][..],
        &["+show-config", "--docs", "--default"],
    ] {
        let shown = lokyr(&home, args);
        assert!(shown.status.success(), "{}", text(&shown.stderr));
        let file = home.join("written.toml");
        fs::write(&file, &shown.stdout).unwrap();
        let checked = lokyr(&home, &["+validate-config", file.to_str().unwrap()]);
        assert!(checked.status.success(), "{}", text(&checked.stderr));
        assert_eq!(
            text(&checked.stdout),
            format!("{}: valid\n", file.display())
        );
    }
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn the_config_shows_with_the_file_s_values() {
    let home = directory("file");
    fs::create_dir_all(home.join(folder())).unwrap();
    let file = home.join(folder()).join("config.toml");
    fs::write(
        &file,
        "[font]\nsize = 22\n\n[window]\nbackground-opacity = 0.85\n",
    )
    .unwrap();
    let shown = lokyr(&home, &["+show-config"]);
    assert!(shown.status.success(), "{}", text(&shown.stderr));
    let shown = text(&shown.stdout);
    assert!(shown.contains("\nsize = 22\n"), "{shown}");
    assert!(shown.contains("\nbackground-opacity = 0.85\n"), "{shown}");
    assert!(shown.contains("\nline-height = 1\n"), "{shown}");
    let checked = lokyr(&home, &["+validate-config"]);
    assert!(checked.status.success(), "{}", text(&checked.stderr));
    // An invalid file fails both, at its place.
    fs::write(&file, "config_version = 1\n\n[font]\nsise = 14\n").unwrap();
    let error = format!(
        "lokyr: {}:4:1: unknown key `sise` in `[font]`; did you mean `size`?\n",
        file.display()
    );
    for args in [&["+show-config"][..], &["+validate-config"]] {
        let failed = lokyr(&home, args);
        assert_eq!(failed.status.code(), Some(1));
        assert_eq!(text(&failed.stderr), error);
        assert!(failed.stdout.is_empty());
    }
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn a_file_fails_its_check_with_its_place() {
    let home = directory("invalid");
    let file = home.join("other.toml");
    fs::write(&file, "[terminal]\nambiguous-width = 3\n").unwrap();
    let failed = lokyr(&home, &["+validate-config", file.to_str().unwrap()]);
    assert_eq!(failed.status.code(), Some(1));
    let error = text(&failed.stderr);
    assert!(
        error.starts_with(&format!("lokyr: {}:2:19: ", file.display())),
        "{error}"
    );
    // A font's style that the family lacks fails it, as the app refuses it.
    fs::write(&file, "[font]\nfamily = \"Menlo\"\nstyle = \"Nonesuch\"\n").unwrap();
    let failed = lokyr(&home, &["+validate-config", file.to_str().unwrap()]);
    assert_eq!(failed.status.code(), Some(1));
    assert!(text(&failed.stderr).contains("no style `Nonesuch`"));
    // A language that Lokyr lacks only warns, as the rest applies.
    fs::write(&file, "[app]\nlanguage = \"fr\"\n").unwrap();
    let warned = lokyr(&home, &["+validate-config", file.to_str().unwrap()]);
    assert!(warned.status.success());
    assert!(text(&warned.stderr).contains("the language `fr` is not one of Lokyr's"));
    // So does a value in a plugin's section's place, which its plugin
    // refuses alone, at its line.
    fs::write(&file, "[plugins]\ntabs = false\n").unwrap();
    let warned = lokyr(&home, &["+validate-config", file.to_str().unwrap()]);
    assert!(warned.status.success(), "{}", text(&warned.stderr));
    let told = text(&warned.stderr);
    assert!(
        told.contains(&format!(
            "{}:2:8: `tabs = false` is a value",
            file.display()
        )) && told.contains("`enabled = false` turns the plugin off"),
        "{told}"
    );
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn a_missing_file_fails_only_when_named() {
    let home = directory("missing");
    let named = lokyr(&home, &["+validate-config", "/nonexistent/config.toml"]);
    assert_eq!(named.status.code(), Some(1));
    assert_eq!(
        text(&named.stderr),
        "lokyr: /nonexistent/config.toml: there is no such file\n"
    );
    // The app's own path without a file gives the defaults.
    let own = lokyr(&home, &["+validate-config"]);
    assert!(own.status.success(), "{}", text(&own.stderr));
    assert!(text(&own.stdout).ends_with("no file, and so the defaults\n"));
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn an_ssh_session_s_term_is_told_of_the_config_and_of_the_hosts_that_hold_the_entry() {
    let home = directory("ssh-term");
    fs::create_dir_all(home.join(folder())).unwrap();
    let file = home.join(folder()).join("config.toml");
    let data = home.join("data");
    // The TERM that the command tells of a session, of no terminal: it
    // tells nothing on its error output, whatever the host.
    let term = |own: &str, ssh: &[&str]| {
        let mut args = vec!["+ssh-term", "--"];
        args.extend_from_slice(ssh);
        let all = [("TERM", own), ("LOKYR_DATA_HOME", data.to_str().unwrap())];
        let told = lokyr_of(&home, &args, &all);
        assert!(told.status.success(), "{}", text(&told.stderr));
        assert_eq!(text(&told.stderr), "", "{ssh:?}");
        text(&told.stdout).to_owned()
    };
    // Another TERM than the terminal's own, and a remote command: the
    // shell's own TERM, of no host asked.
    assert_eq!(term("xterm-256color", &["build"]), "xterm-256color\n");
    assert_eq!(term("xterm-lokyr", &["build", "ls"]), "xterm-lokyr\n");
    assert!(!data.join("state").exists());
    // A host that nothing is known of gets a TERM that every host knows,
    // of no connection, which would run its proxy command: ssh prints its
    // config alone, of no file of the machine's. Nothing is kept of it, as
    // the session's terminal is none here, and each session gets the same
    // until the app's notice of the host shows, as the file of the hosts
    // keeps it as told from then on. Its key names what ssh reaches it
    // through, the command by a digest, never as it is.
    let reached = home.join("reached");
    let touch = format!("touch {}", reached.display());
    let proxy = format!("ProxyCommand={touch}");
    let session = ["-F", "/dev/null", "-o", &proxy, "me@build-3"];
    let hosts = data.join("state/ssh-hosts");
    let key = format!("me@build-3:22{}", proxied(&touch));
    assert_eq!(term("xterm-lokyr", &session), "xterm-256color\n");
    assert!(!hosts.exists());
    assert!(!data.join("state/ssh-told").exists());
    assert_eq!(term("xterm-lokyr", &session), "xterm-256color\n");
    fs::create_dir_all(data.join("state")).unwrap();
    fs::write(&hosts, format!("told {key}\n")).unwrap();
    assert_eq!(term("xterm-lokyr", &session), "xterm-256color\n");
    assert_eq!(term("lokyr", &session), "xterm-256color\n");
    assert_eq!(fs::read_to_string(&hosts).unwrap(), format!("told {key}\n"));
    assert!(!reached.exists());
    // A remote command that asks for a terminal, where the host's
    // programs read the TERM, is a session as any other; one that asks
    // for none keeps the shell's own, of no host asked.
    let of_terminal = |asking: &[&'static str]| {
        let mut line = asking.to_vec();
        line.extend_from_slice(&session);
        line.extend_from_slice(&["vim", "notes"]);
        line
    };
    let asking: [&[&str]; 3] = [&["-t"], &["-tt"], &["-o", "RequestTTY=force"]];
    for asking in asking {
        assert_eq!(
            term("xterm-lokyr", &of_terminal(asking)),
            "xterm-256color\n",
            "{asking:?}"
        );
    }
    let asking: [&[&str]; 3] = [&[], &["-t", "-T"], &["-o", "RequestTTY=no"]];
    for asking in asking {
        assert_eq!(
            term("xterm-lokyr", &of_terminal(asking)),
            "xterm-lokyr\n",
            "{asking:?}"
        );
    }
    assert!(!reached.exists());
    // A host that holds the entry, as the state's folder remembers: the
    // shell's own, of no connection either.
    fs::write(&hosts, format!("installed 1 {key}\n")).unwrap();
    assert_eq!(term("xterm-lokyr", &session), "xterm-lokyr\n");
    assert_eq!(term("lokyr", &session), "lokyr\n");
    assert_eq!(term("xterm-lokyr", &of_terminal(&["-t"])), "xterm-lokyr\n");
    assert!(!reached.exists());
    // One that could not take it: the TERM that every host knows.
    fs::write(&hosts, format!("failed {key}\n")).unwrap();
    assert_eq!(term("xterm-lokyr", &session), "xterm-256color\n");
    // A host that the config leaves out, though it holds the entry: the
    // TERM that every host knows. With the integration off, the shell's
    // own.
    fs::write(&hosts, format!("installed 1 {key}\n")).unwrap();
    let ignored = "[terminal]\nssh-hosts-ignored = [\"build*\"]\n";
    fs::write(&file, ignored).unwrap();
    assert_eq!(term("xterm-lokyr", &session), "xterm-256color\n");
    for asking in [&["-t"][..], &["-tt"], &["-o", "RequestTTY=force"]] {
        assert_eq!(
            term("xterm-lokyr", &of_terminal(asking)),
            "xterm-256color\n",
            "{asking:?}"
        );
    }
    assert_eq!(term("xterm-lokyr", &of_terminal(&[])), "xterm-lokyr\n");
    fs::write(&file, format!("{ignored}ssh-integration = false\n")).unwrap();
    assert_eq!(term("xterm-lokyr", &session), "xterm-lokyr\n");
    assert_eq!(term("xterm-lokyr", &of_terminal(&["-t"])), "xterm-lokyr\n");
    assert!(!reached.exists());
    // ssh's arguments come after `--`.
    let failed = lokyr(&home, &["+ssh-term", "build"]);
    assert_eq!(failed.status.code(), Some(1));
    assert!(text(&failed.stderr).starts_with("Usage: lokyr"));
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn a_host_that_lacks_the_entry_is_kept_for_the_app_by_its_session_s_terminal() {
    use lokyr_pty::{Options, Program, spawn};
    let home = directory("ssh-told");
    let data = home.join("data");
    let told = data.join("state/ssh-told");
    // The command asked as the shells' `ssh` asks it: its output read, its
    // errors on the session's terminal. What the terminal shows of it, and
    // the number of the terminal's device.
    let ask = |ssh: &[&str]| {
        let mut words = vec![
            "-c",
            "\"$@\" > /dev/null; printf '\\036'",
            "sh",
            env!("CARGO_BIN_EXE_lokyr"),
            "+ssh-term",
            "--",
        ];
        words.extend_from_slice(ssh);
        let mut options = Options::new(Program::command("/bin/sh", words), "xterm-lokyr");
        options.working_directory = Some(home.clone());
        options.env = vec![
            ("XDG_CONFIG_HOME".into(), home.clone().into()),
            ("LOKYR_DATA_HOME".into(), data.clone().into()),
            ("LC_ALL".into(), "C".into()),
        ];
        let mut pty = spawn(&options).unwrap();
        let device = pty.terminal_device().unwrap();
        let shown = Screen::new(pty.reader().unwrap())
            .until("\u{1e}")
            .to_owned();
        let _ = ended(&mut pty);
        (shown, device)
    };
    // A host that nothing is known of: kept by the terminal's device for
    // the app, by its name as the session's arguments name it, which a
    // notice tells, and its key, which the file of the hosts keeps as the
    // notice shows; nothing on the terminal, nor in that file.
    let kept_of = |device: u64| fs::read_to_string(told.join(device.to_string())).ok();
    let (shown, device) = ask(&["-F", "/dev/null", "me@told-1"]);
    assert_eq!(shown, "\u{1e}");
    let first = "told-1\nme@told-1:22\n".to_owned();
    assert_eq!(kept_of(device), Some(first.clone()));
    let hosts = data.join("state/ssh-hosts");
    assert!(!hosts.exists());
    // Its notice never shown, as of a session that ended at once: its
    // next session keeps it again.
    fs::remove_file(told.join(device.to_string())).unwrap();
    let (shown, device) = ask(&["-F", "/dev/null", "me@told-1"]);
    assert_eq!(shown, "\u{1e}");
    assert_eq!(kept_of(device), Some(first));
    // Shown, as the file of the hosts keeps it as told: its next session
    // keeps nothing.
    fs::remove_file(told.join(device.to_string())).unwrap();
    fs::write(&hosts, "told me@told-1:22\n").unwrap();
    let (_, device) = ask(&["-F", "/dev/null", "me@told-1"]);
    assert_eq!(kept_of(device), None);
    // A remote command's session of a terminal keeps nothing, as the app
    // finds no session of it: the host's first interactive one does.
    let (_, device) = ask(&["-t", "-F", "/dev/null", "told-2", "vim"]);
    assert_eq!(kept_of(device), None);
    let (_, device) = ask(&["-F", "/dev/null", "ssh://me@told-2:2222"]);
    assert_eq!(kept_of(device).as_deref(), Some("told-2\nme@told-2:2222\n"));
    // Two hosts of one address behind two jumps are two hosts, each kept
    // of its own key; the one that ssh reaches by itself, a third.
    for (jump, key) in [
        (&["-J", "jump-a"][..], "me@10.0.0.5:22 ProxyJump=jump-a"),
        (
            &["-J", "me@jump-b:2200"],
            "me@10.0.0.5:22 ProxyJump=me@jump-b:2200",
        ),
        (&[], "me@10.0.0.5:22"),
        (
            &["-o", "HostKeyAlias=web-1"],
            "me@10.0.0.5:22 HostKeyAlias=web-1",
        ),
    ] {
        let mut line = jump.to_vec();
        line.extend_from_slice(&["-F", "/dev/null", "me@10.0.0.5"]);
        let (_, device) = ask(&line);
        assert_eq!(
            kept_of(device),
            Some(format!("10.0.0.5\n{key}\n")),
            "{jump:?}"
        );
    }
    fs::remove_dir_all(home).unwrap();
}

/// What a host's key holds of its proxy command, `command`: its digest, of
/// FNV-1a of 64 bits, the same in every build.
fn proxied(command: &str) -> String {
    let digest = command
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
        });
    format!(" ProxyCommand=#{digest:016x}")
}

/// Writes at `path` a script of `sh` that runs `body`, once the system
/// runs it: a file just written is busy while another test's fork holds it
/// open, so that it is started, of the argument `ready` that ends it at
/// once, until it starts.
fn script(path: &Path, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    fs::write(
        path,
        format!("#!/bin/sh\n[ \"$1\" = ready ] && exit 0\n{body}"),
    )
    .unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    let start = Instant::now();
    while let Err(error) = Command::new(path).arg("ready").status() {
        assert_eq!(error.kind(), std::io::ErrorKind::ExecutableFileBusy);
        assert!(start.elapsed() < Duration::from_secs(10));
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn the_install_on_a_host_tells_the_host_and_its_end_and_remembers_none_that_it_did_not_reach() {
    let home = directory("ssh-install");
    let data = home.join("data");
    let install = |ssh: &[&str]| {
        let mut args = vec!["+ssh-install", "--"];
        args.extend_from_slice(ssh);
        lokyr_of(&home, &args, &[("LOKYR_DATA_HOME", data.to_str().unwrap())])
    };
    // A connection that fails, as its proxy command does: the host told
    // first, by its user, its name, its port and the digest of that
    // command, then that ssh did not connect, of ssh's own code, and
    // nothing remembered.
    let build = format!("me@build-3:22{}", proxied("false"));
    assert_eq!(build, "me@build-3:22 ProxyCommand=#b5fae2c14238b978");
    let unreached = install(&["-F", "/dev/null", "-o", "ProxyCommand=false", "me@build-3"]);
    assert_eq!(unreached.status.code(), Some(255));
    assert_eq!(
        text(&unreached.stdout),
        format!("Installing Lokyr's integration on {build}\n")
    );
    assert!(
        text(&unreached.stderr)
            .ends_with(&format!("Not installed: ssh did not connect to {build}.\n")),
        "{}",
        text(&unreached.stderr)
    );
    assert!(!data.join("state").exists());
    // An ssh of a remote command, of no host, or of an option that lacks
    // its argument, is no session to install for: told, of a code of its
    // own, and no ssh run.
    for ssh in [
        &["me@build-3", "ls"][..],
        &["-p", "22"],
        &[],
        &["me@build-3", "-E"],
        &["-v", "me@build-3", "-o"],
    ] {
        let refused = install(ssh);
        assert_eq!(refused.status.code(), Some(2), "{ssh:?}");
        assert!(text(&refused.stdout).is_empty(), "{ssh:?}");
        assert!(text(&refused.stderr).starts_with("lokyr: these are not the arguments"));
    }
    // ssh's arguments come after `--`.
    let failed = lokyr(&home, &["+ssh-install", "build"]);
    assert_eq!(failed.status.code(), Some(1));
    assert!(text(&failed.stderr).starts_with("Usage: lokyr"));
    // A host that Lokyr remembers as up to date: told so, with the file to
    // edit, and no connection, which would run its proxy command.
    let (hosts, reached) = (data.join("state/ssh-hosts"), home.join("reached"));
    fs::create_dir_all(data.join("state")).unwrap();
    let number = lokyr_kernel::ssh::INTEGRATION;
    let touch = format!("touch {}", reached.display());
    let touched = format!("me@build-3:22{}", proxied(&touch));
    fs::write(&hosts, format!("installed {number} {touched}\n")).unwrap();
    let proxy = format!("ProxyCommand={touch}");
    let known = install(&["-F", "/dev/null", "-o", &proxy, "me@build-3"]);
    assert_eq!(known.status.code(), Some(0), "{}", text(&known.stderr));
    assert_eq!(
        text(&known.stdout),
        format!(
            "Installing Lokyr's integration on {touched}\nNothing to do: Lokyr remembers \
             that {touched} holds its integration.\nTo install it again, remove the host's line \
             from {}\n",
            hosts.display()
        )
    );
    assert!(!reached.exists());
    // An older integration there: the install connects, and the file keeps
    // its line of a connection that fails.
    let older = format!("installed {} {build}\n", number - 1);
    fs::write(&hosts, &older).unwrap();
    let again = install(&["-F", "/dev/null", "-o", "ProxyCommand=false", "me@build-3"]);
    assert_eq!(again.status.code(), Some(255));
    assert_eq!(fs::read_to_string(&hosts).unwrap(), older);
    // The ssh that `--ssh` names prints the session's config and runs the
    // install: one of the test's, which tells its arguments and runs the
    // system's.
    let (named, ran) = (home.join("ssh"), home.join("ran"));
    script(
        &named,
        &format!("echo \"$1\" >> '{}'\nexec ssh \"$@\"\n", ran.display()),
    );
    let by_name = lokyr_of(
        &home,
        &[
            "+ssh-install",
            "--ssh",
            named.to_str().unwrap(),
            "--",
            "-F",
            "/dev/null",
            "-o",
            "ProxyCommand=false",
            "me@other",
        ],
        &[("LOKYR_DATA_HOME", data.to_str().unwrap())],
    );
    assert_eq!(by_name.status.code(), Some(255));
    assert_eq!(
        text(&by_name.stdout),
        format!(
            "Installing Lokyr's integration on me@other:22{}\n",
            proxied("false")
        )
    );
    assert_eq!(fs::read_to_string(&ran).unwrap(), "-G\n-o\n");
    // The install's end, of an ssh of the test's that prints the session's
    // config as the system's does and tells its install of the end that a
    // file names, as the host's script does: told, of its status, and
    // remembered of what the host took.
    let (ending, code) = (home.join("ending-ssh"), home.join("code"));
    script(
        &ending,
        &format!(
            "[ \"$1\" = -G ] && exec ssh \"$@\"\ncat > /dev/null\n{}",
            reporting(&code)
        ),
    );
    let ended = |host: &str, status: &str| {
        fs::write(&code, status).unwrap();
        lokyr_of(
            &home,
            &[
                "+ssh-install",
                "--ssh",
                ending.to_str().unwrap(),
                "--",
                "-F",
                "/dev/null",
                host,
            ],
            &[("LOKYR_DATA_HOME", data.to_str().unwrap())],
        )
    };
    let installed = ended("me@new", "whole");
    assert_eq!(installed.status.code(), Some(0));
    assert_eq!(
        text(&installed.stdout),
        format!(
            "Installing Lokyr's integration on me@new:22\nInstalled: me@new:22 holds the entry \
             of xterm-lokyr.\n{LOADS}"
        )
    );
    let there = ended("me@there", "there");
    assert_eq!(there.status.code(), Some(0));
    assert_eq!(
        text(&there.stdout),
        "Installing Lokyr's integration on me@there:22\nme@there:22 cannot compile the entry \
         and holds one already, kept as it is.\nNone of zsh, bash and fish is on the host, so no \
         shell there loads Lokyr's shell integration.\n"
    );
    let cannot = ended("me@old", "failed");
    assert_eq!(cannot.status.code(), Some(1));
    assert_eq!(
        text(&cannot.stdout),
        "Installing Lokyr's integration on me@old:22\n"
    );
    assert_eq!(
        text(&cannot.stderr),
        "The terminfo entry is not installed: me@old:22 cannot take it, as it has no tic or no \
         folder of yours to write it in.\n"
    );
    // A startup file that cannot be written, by its name as a word that
    // draws nothing but itself, and files that cannot be: told on the
    // error output, the rest on the output, of a status that tells it.
    let partial = ended("me@partial", "partial");
    assert_eq!(partial.status.code(), Some(1));
    assert_eq!(
        text(&partial.stdout),
        "Installing Lokyr's integration on me@partial:22\nInstalled: me@partial:22 holds the \
         entry of xterm-lokyr.\nzsh loads Lokyr's shell integration: a line that loads it was \
         added to /h/.zshrc.\n"
    );
    assert_eq!(
        text(&partial.stderr),
        "\"/h/my rc\" can't be written, so bash doesn't load Lokyr's shell integration from it. \
         Make it writable, then install again.\n"
    );
    // Files that cannot be written, and fish's of its own folder all the
    // same.
    let no_files = ended("me@no-files", "no-files");
    assert_eq!(no_files.status.code(), Some(1));
    assert_eq!(
        text(&no_files.stdout),
        "Installing Lokyr's integration on me@no-files:22\nInstalled: me@no-files:22 holds the \
         entry of xterm-lokyr.\nfish loads Lokyr's shell integration from its own file, \
         /h/c/lokyr.fish.\n"
    );
    assert_eq!(
        text(&no_files.stderr),
        "Lokyr's shell integration of zsh and bash is not installed: /h/lokyr can't be written \
         on the host.\n"
    );
    // An install that did not run to its end: told so.
    let cut = ended("me@cut", "cut");
    assert_eq!(cut.status.code(), Some(1));
    assert_eq!(
        text(&cut.stderr),
        "Not installed: the install did not run to its end on me@cut:22.\n"
    );
    {
        use lokyr_kernel::ssh::{ENTRY_ALONE, Kept};
        assert_eq!(
            lokyr_kernel::ssh::hosts(&hosts),
            [
                (Kept::Installed(number - 1), build.clone()),
                (Kept::Installed(number), "me@new:22".to_owned()),
                (Kept::Installed(number), "me@there:22".to_owned()),
                (Kept::Failed, "me@old:22".to_owned()),
                (Kept::Installed(ENTRY_ALONE), "me@partial:22".to_owned()),
                (Kept::Installed(ENTRY_ALONE), "me@no-files:22".to_owned()),
                (Kept::Failed, "me@cut:22".to_owned()),
            ]
        );
    }
    // A host whose name holds control characters, as an ssh of the test's
    // prints it: shown of their escapes, so that a name draws nothing but
    // itself.
    let odd = home.join("odd-ssh");
    script(
        &odd,
        "[ \"$1\" = -G ] && printf 'user me\\nhostname a\\033[31mb\\nport 22\\n' && exit 0\nexit 255\n",
    );
    let shown = lokyr_of(
        &home,
        &["+ssh-install", "--ssh", odd.to_str().unwrap(), "--", "host"],
        &[("LOKYR_DATA_HOME", data.to_str().unwrap())],
    );
    assert_eq!(shown.status.code(), Some(255));
    assert_eq!(
        text(&shown.stdout),
        "Installing Lokyr's integration on me@a\\u{1b}[31mb:22\n"
    );
    assert_eq!(
        text(&shown.stderr),
        "Not installed: ssh did not connect to me@a\\u{1b}[31mb:22.\n"
    );
    // One that prints no config is no ssh to install with.
    let none = lokyr(
        &home,
        &["+ssh-install", "--ssh", "/usr/bin/false", "--", "me@other"],
    );
    assert_eq!(none.status.code(), Some(2));
    assert!(text(&none.stdout).is_empty());
    fs::remove_dir_all(home).unwrap();
}

/// The lines that the asked install shows before it runs anything, of the
/// `command` as it shows it, in `folder`, whose path is a plain word.
fn asked(command: &str, folder: &Path) -> String {
    asked_in(command, &folder.display().to_string())
}

/// The lines of [`asked`], of the `command` and the `folder` as they show.
fn asked_in(command: &str, folder: &str) -> String {
    format!(
        "Install Lokyr's integration on the host of this ssh session?\n\n  {command}\n  in \
         {folder}\n\nIt puts Lokyr's terminfo entry there, so that the programs on the host \
         know what the terminal does, and the shell integration of zsh, bash and fish, so that \
         your commands there get their marks: a line in the startup files of zsh and bash \
         loads it, and fish reads a file of its own. Lokyr runs this command: once for the host's name, then to connect and install, with \
         no terminal and nothing forwarded. ssh may ask what it asks at a login.\n\nNothing \
         runs until you press Return. Esc cancels.\n"
    )
}

/// What the asked install tells after a connection that failed.
const FROM_SHELL: &str = "If this session's ssh connects from its own shell, run lokyr \
                          +ssh-install -- there, with the arguments that you give ssh: it \
                          connects with that shell's environment, such as an agent that the \
                          shell's startup files set.\n";

/// What the asked install tells after one that left the entry on its host.
const NEXT: &str = "\nThe next sessions to this host get TERM=xterm-lokyr. In a session that is \
                    open, run:\n\n  export TERM=xterm-lokyr\n\nPress a key to close.\n";

/// What the asked install tells after one that left the entry and a line
/// of a shell's on its host.
fn next_and_shells() -> String {
    NEXT.replace("Press a key", &format!("{SHELLS_OPEN}Press a key"))
}

/// What the asked install tells of a session that is open, after an
/// install that left a line of a shell's on its host.
const SHELLS_OPEN: &str = "Commands in the next sessions to this host get their marks. In a \
                           session that is open, start its shell again:\n\n  exec \"$SHELL\" \
                           -l\n\n";

/// What an install tells of the line of [`WHOLE`].
const LOADS: &str =
    "bash loads Lokyr's shell integration: a line that loads it was added to /h/.bashrc.\n";

/// The lines that an ssh of the test's tells of a whole install, as the
/// host's script does: the entry, the files, and a line of bash's.
const WHOLE: &str = "printf 'lokyr-install entry installed\\nlokyr-install files written \
                     /h/lokyr\\nlokyr-install bash added /h/.bashrc\\nlokyr-install done\\n'\n";

/// What an ssh of the test's tells of its install, of the end that the
/// file `code` names: [`WHOLE`] of `whole`; a host of the entry already
/// and of none of the shells, `there`; one that cannot take the entry,
/// `failed`; a startup file that cannot be written, `partial`; files that
/// cannot be, fish's written, `no-files`; an install that did not run to
/// its end, `cut`.
fn reporting(code: &Path) -> String {
    format!(
        "case \"$(cat '{}')\" in\n\
         whole) {WHOLE};;\n\
         there) printf 'lokyr-install entry there\\nlokyr-install files written /h/lokyr\\n\
         lokyr-install zsh absent\\nlokyr-install bash absent\\nlokyr-install fish absent\\n\
         lokyr-install done\\n' ;;\n\
         failed) printf 'lokyr-install entry failed\\nlokyr-install files written /h/lokyr\\n\
         lokyr-install done\\n' ;;\n\
         partial) printf 'lokyr-install entry installed\\nlokyr-install files written /h/lokyr\\n\
         lokyr-install zsh added /h/.zshrc\\nlokyr-install bash unwritable /h/my rc\\n\
         lokyr-install done\\n' ;;\n\
         no-files) printf 'lokyr-install entry installed\\nlokyr-install files failed /h/lokyr\\n\
         lokyr-install fish added /h/c/lokyr.fish\\nlokyr-install done\\n' ;;\n\
         unwritable) printf 'lokyr-install entry installed\\nlokyr-install files written /h/lokyr\\n\
         lokyr-install zsh absent\\nlokyr-install bash unwritable /h/.bashrc\\n\
         lokyr-install bash unwritable /h/.profile\\nlokyr-install done\\n' ;;\n\
         cut) printf 'lokyr-install entry installed\\n' ;;\n\
         esac\n",
        code.display()
    )
}

#[test]
fn the_asked_install_shows_its_command_and_runs_nothing_before_return() {
    let home = fs::canonicalize(directory("ssh-ask")).unwrap();
    let data = home.join("data");
    let variables = [("LOKYR_DATA_HOME", data.to_str().unwrap())];
    // An ssh of the test's, which tells each run of it, by its first
    // argument, and then is the system's.
    let (named, ran) = (home.join("ssh"), home.join("ran"));
    script(
        &named,
        &format!("echo \"$1\" >> '{}'\nexec ssh \"$@\"\n", ran.display()),
    );
    let named = named.to_str().unwrap();
    let session = ["-F", "/dev/null", "-o", "ProxyCommand=false", "me@other"];
    let install = |ssh: &[&str], keys: &[u8]| {
        let mut args = vec!["+ssh-install", "--ask", "--ssh", named, "--"];
        args.extend_from_slice(ssh);
        lokyr_typed(&home, &args, &variables, Some(keys))
    };
    let shown = asked(
        &format!("{named} -F /dev/null -o ProxyCommand=false me@other"),
        &home,
    );
    // Escape, an interrupt, the input's end, as their keys give them, and
    // an input that ends, after other keys too: the command shown whole,
    // of its program's path and its folder, an end of 0, as an install
    // that was not asked for is no failure, and no ssh run, its config
    // unread.
    for keys in [&b"\x1b"[..], b"\x03", b"\x04", b"", b"yes ", b"y\x1b\n"] {
        let left = install(&session, keys);
        assert_eq!(left.status.code(), Some(0), "{keys:?}");
        assert_eq!(text(&left.stdout), shown, "{keys:?}");
        assert_eq!(text(&left.stderr), "", "{keys:?}");
        assert!(!ran.exists(), "{keys:?}");
    }
    // Return, as a terminal or a file gives it, after other keys too: the
    // session's ssh prints its config, then installs, of a connection that
    // fails here.
    for keys in [&b"\r"[..], b"\n", b"n q\r\x1b"] {
        let asked = install(&session, keys);
        assert_eq!(asked.status.code(), Some(255), "{keys:?}");
        assert_eq!(
            text(&asked.stdout),
            format!(
                "{shown}Installing Lokyr's integration on me@other:22{}\n",
                proxied("false")
            ),
            "{keys:?}"
        );
        assert!(
            text(&asked.stderr).ends_with(&format!(
                "Not installed: ssh did not connect to me@other:22{}.\n{FROM_SHELL}",
                proxied("false")
            )),
            "{}",
            text(&asked.stderr)
        );
        assert_eq!(fs::read_to_string(&ran).unwrap(), "-G\n-o\n", "{keys:?}");
        fs::remove_file(&ran).unwrap();
    }
    // A word that is more than a path's, a host's or an option's shows in
    // quotes, its control characters as escapes, so that it draws nothing.
    let odd = [
        "-F",
        "/dev/null",
        "-o",
        "ProxyCommand=sh -c 'exit 1'",
        "a\x1b[2Jb",
    ];
    let left = install(&odd, b"\x1b");
    assert_eq!(
        text(&left.stdout),
        asked(
            &format!("{named} -F /dev/null -o \"ProxyCommand=sh -c 'exit 1'\" \"a\\u{{1b}}[2Jb\""),
            &home
        )
    );
    assert!(!ran.exists());
    // The session's options that ask for a terminal or forward the agent
    // or the display are none of the install's, which shows what it runs.
    let forwarding = [
        "-ttAv",
        "-F",
        "/dev/null",
        "-X",
        "-o",
        "ProxyCommand=false",
        "-Yp",
        "22",
        "me@other",
    ];
    let left = install(&forwarding, b"\x1b");
    assert_eq!(
        text(&left.stdout),
        asked(
            &format!("{named} -v -F /dev/null -o ProxyCommand=false -p 22 me@other"),
            &home
        )
    );
    assert!(!ran.exists());
    // The folder shows as a word does: one whose name holds a space, in
    // quotes.
    let spaced = home.join("a b");
    fs::create_dir(&spaced).unwrap();
    let mut args = vec!["+ssh-install", "--ask", "--ssh", named, "--"];
    args.extend_from_slice(&session);
    let left = lokyr_typed(&spaced, &args, &variables, Some(b"\x1b"));
    assert_eq!(left.status.code(), Some(0));
    assert_eq!(
        text(&left.stdout),
        asked_in(
            &format!("{named} -F /dev/null -o ProxyCommand=false me@other"),
            &format!("\"{}\"", spaced.display())
        )
    );
    assert!(!ran.exists());
    // A command of the most characters that show whole is asked of; one
    // of a character more is told, of a code of its own, and nothing shown
    // nor run of it, whatever the keys.
    let most = lokyr_kernel::ssh::MOST_SHOWN;
    let host = |length: usize| "h".repeat(length - (named.len() + " -F /dev/null ".len()));
    let whole = install(&["-F", "/dev/null", &host(most)], b"\x1b");
    assert_eq!(whole.status.code(), Some(0));
    assert_eq!(
        text(&whole.stdout),
        asked(&format!("{named} -F /dev/null {}", host(most)), &home)
    );
    let long = install(&["-F", "/dev/null", &host(most + 1)], b"\r");
    assert_eq!(long.status.code(), Some(2));
    assert_eq!(text(&long.stdout), "");
    assert_eq!(
        text(&long.stderr),
        format!(
            "The command is {} characters long, too long to show whole here: nothing ran. From \
             a shell, lokyr +ssh-install -- with the arguments that you give ssh installs the \
             integration.\n",
            most + 1
        )
    );
    assert!(!ran.exists());
    // The length is of characters, as they show: a host's name of letters
    // of two bytes each, in its quotes, as long as the most, is asked of.
    let wide = "\u{e9}".repeat(host(most).len() - 2);
    let whole = install(&["-F", "/dev/null", &wide], b"\x1b");
    assert_eq!(whole.status.code(), Some(0));
    assert_eq!(
        text(&whole.stdout),
        asked(&format!("{named} -F /dev/null \"{wide}\""), &home)
    );
    assert!(!ran.exists());
    // What is no session of a host, and a program that is no file, are
    // told before anything is asked.
    let none = install(&["me@other", "ls"], b"\r");
    assert_eq!(none.status.code(), Some(2));
    assert_eq!(text(&none.stdout), "");
    assert!(text(&none.stderr).starts_with("lokyr: these are not the arguments"));
    for asks in [&["--ask"][..], &[]] {
        let mut args = vec!["+ssh-install"];
        args.extend_from_slice(asks);
        args.extend_from_slice(&["--ssh", "no/such\x07ssh", "--", "me@other"]);
        let gone = lokyr_typed(&home, &args, &variables, Some(b"\r"));
        assert_eq!(gone.status.code(), Some(2), "{asks:?}");
        assert_eq!(text(&gone.stdout), "", "{asks:?}");
        assert_eq!(
            text(&gone.stderr),
            "lokyr: no/suchssh is not a program's file\n",
            "{asks:?}"
        );
    }
    assert!(!ran.exists());
    // The ssh that the system finds, of no `--ssh`: shown by its name; and
    // the options in the other order.
    let plain = lokyr_typed(
        &home,
        &["+ssh-install", "--ask", "--", "me@other"],
        &variables,
        Some(b"\x1b"),
    );
    assert_eq!(text(&plain.stdout), asked("ssh me@other", &home));
    let turned = lokyr_typed(
        &home,
        &["+ssh-install", "--ssh", named, "--ask", "--", "me@other"],
        &variables,
        Some(b"\x1b"),
    );
    assert_eq!(
        text(&turned.stdout),
        asked(&format!("{named} me@other"), &home)
    );
    assert!(!ran.exists());
    assert!(!data.join("state").exists());
    fs::remove_dir_all(home).unwrap();
}

/// What the asked install tells of a command that its terminal, of
/// `columns` and `rows`, does not show whole.
fn no_room(columns: u16, rows: u16) -> String {
    format!(
        "The command does not fit in a window of {columns} columns and {rows} rows, so it cannot \
         show whole: nothing ran. Try a larger window. Or, from a shell, lokyr +ssh-install -- \
         with the arguments that you give ssh installs the integration.\n"
    )
}

/// The rows that the lines of `text` of letters of a cell each take in a
/// terminal of `columns`, each line wrapped as it fills them, the row
/// after its last line's end among them.
fn plain_rows(text: &str, columns: u16) -> u16 {
    let rows = text
        .split('\n')
        .filter(|line| line.is_ascii())
        .map(|line| line.len().div_ceil(columns.into()).max(1))
        .sum::<usize>();
    u16::try_from(rows).unwrap()
}

#[test]
fn the_asked_install_asks_of_what_its_terminal_shows_whole_and_tells_what_it_does_not() {
    let home = fs::canonicalize(directory("ssh-ask-fit")).unwrap();
    let data = home.join("data");
    let variables = [("LOKYR_DATA_HOME", data.to_str().unwrap())];
    // An ssh of the test's, which tells each run of it.
    let (named, ran) = (home.join("ssh"), home.join("ran"));
    script(
        &named,
        &format!("echo \"$1\" >> '{}'\nexec ssh \"$@\"\n", ran.display()),
    );
    let named = named.to_str().unwrap();
    let install = |folder: &Path, host: &str, keys: &[u8], size: (u16, u16)| {
        let args = [
            "+ssh-install",
            "--ask",
            "--ssh",
            named,
            "--",
            "-F",
            "/dev/null",
            host,
        ];
        lokyr_sized(folder, &args, &variables, keys, size)
    };
    // What is asked of shows whole, and nothing runs of an Escape; what is
    // told in its place is told alone, nothing shown nor run, of a Return
    // too.
    let asks = |asked: &Output, shown: &str| {
        assert_eq!(asked.status.code(), Some(0));
        assert_eq!(text(&asked.stdout), shown);
        assert_eq!(text(&asked.stderr), "");
        assert!(!ran.exists());
    };
    let tells = |told: &Output, why: &str| {
        assert_eq!(told.status.code(), Some(2));
        assert_eq!(text(&told.stdout), "");
        assert_eq!(text(&told.stderr), why);
        assert!(!ran.exists());
    };
    // A host's name that ends the command's line at a row's last cell, in
    // a terminal of as many rows as the question takes, the one that the
    // cursor is left on among them: asked.
    const COLUMNS: u16 = 60;
    let columns = usize::from(COLUMNS);
    let before = "  ".len() + named.len() + " -F /dev/null ".len();
    let host = "h".repeat(2 * columns - before % columns);
    let shown = asked(&format!("{named} -F /dev/null {host}"), &home);
    assert_eq!(shown.split('\n').nth(2).unwrap().len() % columns, 0);
    let rows = plain_rows(&shown, COLUMNS);
    asks(&install(&home, &host, b"\x1b", (COLUMNS, rows)), &shown);
    // A row less, and the question's first line would leave the view: told
    // before any key is read. A column less, and the command's line takes a
    // row more.
    let row_less = install(&home, &host, b"\r", (COLUMNS, rows - 1));
    tells(&row_less, &no_room(COLUMNS, rows - 1));
    let column_less = install(&home, &host, b"\r", (COLUMNS - 1, rows));
    tells(&column_less, &no_room(COLUMNS - 1, rows));
    // A letter more in the host's name takes a row more: told in that
    // terminal, and asked in one of a row more.
    let longer = format!("{host}h");
    tells(
        &install(&home, &longer, b"\r", (COLUMNS, rows)),
        &no_room(COLUMNS, rows),
    );
    let shown = asked(&format!("{named} -F /dev/null {longer}"), &home);
    asks(
        &install(&home, &longer, b"\x1b", (COLUMNS, rows + 1)),
        &shown,
    );
    // Characters of two cells each, from a row's start, in a terminal of an
    // odd number of columns: each row holds ten and loses a cell, so that
    // 220 of them take 22 rows, the quote that ends the word after the
    // last, where their cells alone would fill 21.
    const ODD: u16 = 21;
    let odd = usize::from(ODD);
    let before = "  ".len() + named.len() + " -F /dev/null \"".len();
    let pad = "h".repeat(odd - before % odd);
    let wide = format!("{pad}{}", "\u{6f22}".repeat(220));
    let shown = asked(&format!("{named} -F /dev/null \"{wide}\""), &home);
    let rows = plain_rows(&shown, ODD) + u16::try_from((before + pad.len()) / odd).unwrap() + 22;
    asks(&install(&home, &wide, b"\x1b", (ODD, rows)), &shown);
    tells(
        &install(&home, &wide, b"\r", (ODD, rows - 1)),
        &no_room(ODD, rows - 1),
    );
    // A long folder's line wraps as the command's does, and counts as it.
    let deep = home.join("d".repeat(200));
    fs::create_dir(&deep).unwrap();
    let shown = asked(&format!("{named} -F /dev/null me@other"), &deep);
    let rows = plain_rows(&shown, COLUMNS);
    asks(
        &install(&deep, "me@other", b"\x1b", (COLUMNS, rows)),
        &shown,
    );
    tells(
        &install(&deep, "me@other", b"\r", (COLUMNS, rows - 1)),
        &no_room(COLUMNS, rows - 1),
    );
    // The cells are the terminal's own, by its config: of letters that
    // take two cells there, sixty from a row's start fill two rows and
    // leave the quote that ends the word a third, where a cell each would
    // leave it the second.
    fs::create_dir_all(home.join(folder())).unwrap();
    fs::write(
        home.join(folder()).join("config.toml"),
        "[terminal]\nambiguous-width = 2\n",
    )
    .unwrap();
    let before = "  ".len() + named.len() + " -F /dev/null \"".len();
    let pad = "h".repeat(columns - before % columns);
    let ambiguous = format!("{pad}{}", "\u{e0}".repeat(columns));
    let shown = asked(&format!("{named} -F /dev/null \"{ambiguous}\""), &home);
    let rows =
        plain_rows(&shown, COLUMNS) + u16::try_from((before + pad.len()) / columns).unwrap() + 3;
    asks(
        &install(&home, &ambiguous, b"\x1b", (COLUMNS, rows)),
        &shown,
    );
    tells(
        &install(&home, &ambiguous, b"\r", (COLUMNS, rows - 1)),
        &no_room(COLUMNS, rows - 1),
    );
    fs::remove_file(home.join(folder()).join("config.toml")).unwrap();
    // A character that prints and shows blank, as an escape, which the
    // rows count as it shows.
    let blank = install(&home, "a\u{2800}b\u{3164}c", b"\x1b", ROOMY);
    asks(
        &blank,
        &asked(
            &format!("{named} -F /dev/null \"a\\u{{2800}}b\\u{{3164}}c\""),
            &home,
        ),
    );
    // An output that is no terminal, and a terminal that tells no size, of
    // no columns or of no rows: told, as nobody reads the question there.
    const NO_TERMINAL: &str = "lokyr: +ssh-install --ask asks in a terminal, and its output is \
                               none, or one that tells no size: nothing ran\n";
    let args = ["+ssh-install", "--ask", "--ssh", named, "--", "me@other"];
    tells(
        &lokyr_piped(&home, &args, &variables, Some(b"\r")),
        NO_TERMINAL,
    );
    for size in [(0, 0), (0, 24), (80, 0)] {
        tells(&install(&home, "me@other", b"\r", size), NO_TERMINAL);
    }
    assert!(!data.join("state").exists());
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn the_asked_install_shows_again_in_a_terminal_of_another_size_before_a_return_confirms() {
    use lokyr_pty::{Exit, Options, Program, Size, spawn};
    let home = fs::canonicalize(directory("ssh-ask-resized")).unwrap();
    let data = home.join("data");
    // An ssh of the test's that prints the session's config as the system's
    // does, tells each run, and tells a whole install.
    let (ending, ran) = (home.join("ending-ssh"), home.join("ran"));
    script(
        &ending,
        &format!(
            "echo \"$1\" >> '{}'\n[ \"$1\" = -G ] && exec ssh \"$@\"\ncat > /dev/null\n{WHOLE}",
            ran.display()
        ),
    );
    let args = [
        "+ssh-install",
        "--ask",
        "--ssh",
        ending.to_str().unwrap(),
        "--",
        "-F",
        "/dev/null",
        "me@resized",
    ];
    let size = |cols: u16, rows: u16| Size {
        cols,
        rows,
        width: 0,
        height: 0,
    };
    // The command, in a terminal of 100 columns and 30 rows, once it asked.
    let asked = || {
        let program = Program::command(env!("CARGO_BIN_EXE_lokyr"), args);
        let mut options = Options::new(program, "xterm-256color");
        options.working_directory = Some(home.clone());
        options.size = size(100, 30);
        options.env = vec![
            ("XDG_CONFIG_HOME".into(), home.clone().into()),
            ("LOKYR_DATA_HOME".into(), data.clone().into()),
            ("LC_ALL".into(), "C".into()),
        ];
        let pty = spawn(&options).unwrap();
        let mut screen = Screen::new(pty.reader().unwrap());
        screen.until(KEYS);
        (pty, screen)
    };
    const KEYS: &str = "Nothing runs until you press Return. Esc cancels.\r\n";
    const AGAIN: &str = "Esc cancels.\r\n\r\nInstall Lokyr's integration";
    const RUNS: &str = "Installing Lokyr's integration";
    // A Return in a terminal of other columns, or of other rows, than the
    // question showed in, as a pane that took its place since, confirms
    // nothing: what it showed may have left the view. The question shows
    // again, below, and waits again, of no ssh run.
    for other in [size(90, 30), size(100, 29), size(120, 40)] {
        let (mut pty, mut screen) = asked();
        pty.resize(other).unwrap();
        let mut writer = pty.writer().unwrap();
        writer.write_all(b"\r").unwrap();
        let told = screen.until_times(&[AGAIN, RUNS], 1).to_owned();
        assert!(!told.contains(RUNS), "{other:?}: {told:?}");
        screen.until_times(&[KEYS], 2);
        assert!(!ran.exists(), "{other:?}");
        // A Return in the terminal as it is now confirms.
        writer.write_all(b"\r").unwrap();
        screen.until("Press a key to close.\r\n");
        assert_eq!(fs::read_to_string(&ran).unwrap(), "-G\n-o\n", "{other:?}");
        writer.write_all(b"q").unwrap();
        assert_eq!(ended(&mut pty), Exit::Code(0), "{other:?}");
        // The next finds no host remembered.
        fs::remove_file(&ran).unwrap();
        fs::remove_dir_all(&data).unwrap();
    }
    // In a terminal too small for the question since, the Return is told
    // so, and nothing runs.
    let (mut pty, mut screen) = asked();
    pty.resize(size(100, 5)).unwrap();
    pty.writer().unwrap().write_all(b"\r").unwrap();
    assert_eq!(ended(&mut pty), Exit::Code(2));
    let told = screen.until("installs the integration.\r\n").to_owned();
    assert!(
        told.ends_with(&no_room(100, 5).replace('\n', "\r\n")),
        "{told:?}"
    );
    assert!(!ran.exists());
    // An Escape ends it of nothing run, whatever the size since.
    let (mut pty, _screen) = asked();
    pty.resize(size(90, 30)).unwrap();
    pty.writer().unwrap().write_all(b"\x1b").unwrap();
    assert_eq!(ended(&mut pty), Exit::Code(0));
    assert!(!ran.exists());
    drop(pty);
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn the_asked_install_tells_what_comes_next_and_waits_for_a_key_once_more() {
    let home = fs::canonicalize(directory("ssh-ask-end")).unwrap();
    let data = home.join("data");
    let variables = [("LOKYR_DATA_HOME", data.to_str().unwrap())];
    // A config of the terminal's own TERM, which the sessions to a host of
    // the entry get.
    let config = home.join(folder()).join("config.toml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "[terminal]\nterm = \"xterm-lokyr\"\n").unwrap();
    // An ssh of the test's that prints the session's config as the system's
    // does, tells each run, and tells its install of the end that a file
    // names.
    let (ending, code, ran) = (home.join("ending-ssh"), home.join("code"), home.join("ran"));
    script(
        &ending,
        &format!(
            "echo \"$1\" >> '{}'\n[ \"$1\" = -G ] && exec ssh \"$@\"\ncat > /dev/null\n{}",
            ran.display(),
            reporting(&code)
        ),
    );
    let ending = ending.to_str().unwrap();
    let install = |asks: bool, host: &str, status: &str, keys: &[u8]| {
        fs::write(&code, status).unwrap();
        let _ = fs::remove_file(&ran);
        let mut args = vec!["+ssh-install"];
        args.extend(asks.then_some("--ask"));
        args.extend_from_slice(&["--ssh", ending, "--", "-F", "/dev/null", host]);
        let ended = lokyr_typed(&home, &args, &variables, Some(keys));
        let runs = fs::read_to_string(&ran).unwrap_or_default();
        (ended, runs)
    };
    let shown = |host: &str| asked(&format!("{ending} -F /dev/null {host}"), &home);
    // An install that puts the entry there and a line of bash's, and one
    // of a host that holds the entry already and has neither shell: told,
    // then what comes next, of a session that is open too where a shell
    // loads the integration, and an end of 0 once a key comes, or the
    // input's end.
    for keys in [&b"\r"[..], b"\rq", b"\r\x1b"] {
        let (installed, runs) = install(true, "me@new", "whole", keys);
        assert_eq!(installed.status.code(), Some(0), "{keys:?}");
        assert_eq!(
            text(&installed.stdout),
            format!(
                "{}Installing Lokyr's integration on me@new:22\nInstalled: me@new:22 holds \
                 the entry of xterm-lokyr.\n{LOADS}{}",
                shown("me@new"),
                next_and_shells()
            ),
            "{keys:?}"
        );
        assert_eq!(text(&installed.stderr), "", "{keys:?}");
        assert_eq!(runs, "-G\n-o\n", "{keys:?}");
        fs::remove_file(data.join("state/ssh-hosts")).unwrap();
    }
    let (there, _) = install(true, "me@there", "there", b"\r");
    assert_eq!(there.status.code(), Some(0));
    assert_eq!(
        text(&there.stdout),
        format!(
            "{}Installing Lokyr's integration on me@there:22\nme@there:22 cannot compile the \
             entry and holds one already, kept as it is.\nNone of zsh, bash and fish is on the \
             host, so no shell there loads Lokyr's shell integration.\n{NEXT}",
            shown("me@there")
        )
    );
    // A host that Lokyr remembers as up to date: its name of the config
    // that ssh prints, once Return came, nothing asked of it, and what
    // comes next all the same.
    let hosts = data.join("state/ssh-hosts");
    let (known, runs) = install(true, "me@there", "whole", b"\r");
    assert_eq!(known.status.code(), Some(0));
    assert_eq!(
        text(&known.stdout),
        format!(
            "{}Installing Lokyr's integration on me@there:22\nNothing to do: Lokyr remembers \
             that me@there:22 holds its integration.\nTo install it again, remove the host's line \
             from {}\n{NEXT}",
            shown("me@there"),
            hosts.display()
        )
    );
    assert_eq!(runs, "-G\n");
    // A host that cannot take it: told, of its code, at once, as a pane
    // that keeps a failed command's screen holds it in view.
    let (cannot, _) = install(true, "me@old", "failed", b"\r");
    assert_eq!(cannot.status.code(), Some(1));
    assert_eq!(
        text(&cannot.stdout),
        format!(
            "{}Installing Lokyr's integration on me@old:22\n",
            shown("me@old")
        )
    );
    assert_eq!(
        text(&cannot.stderr),
        "The terminfo entry is not installed: me@old:22 cannot take it, as it has no tic or no \
         folder of yours to write it in.\n"
    );
    // A startup file that cannot be written: told, of its code, at once,
    // what comes next of the entry told all the same, and of a session that
    // is open where another shell loads the integration.
    let (partial, _) = install(true, "me@partial", "partial", b"\r");
    assert_eq!(partial.status.code(), Some(1));
    assert_eq!(
        text(&partial.stdout),
        format!(
            "{}Installing Lokyr's integration on me@partial:22\nInstalled: me@partial:22 holds \
             the entry of xterm-lokyr.\nzsh loads Lokyr's shell integration: a line that loads \
             it was added to /h/.zshrc.\n{}",
            shown("me@partial"),
            next_and_shells().replace("Press a key to close.\n", "")
        )
    );
    assert!(text(&partial.stderr).starts_with("\"/h/my rc\" can't be written"));
    // Startup files that none can be written: what comes next of the entry
    // alone, as no shell loads the integration.
    let (unwritable, _) = install(true, "me@unwritable", "unwritable", b"\r");
    assert_eq!(unwritable.status.code(), Some(1));
    assert_eq!(
        text(&unwritable.stdout),
        format!(
            "{}Installing Lokyr's integration on me@unwritable:22\nInstalled: me@unwritable:22 \
             holds the entry of xterm-lokyr.\n{}",
            shown("me@unwritable"),
            NEXT.replace("Press a key to close.\n", "")
        )
    );
    assert_eq!(
        text(&unwritable.stderr),
        "/h/.bashrc can't be written, so bash doesn't load Lokyr's shell integration from it. Make \
         it writable, then install again.\n/h/.profile can't be written, so bash doesn't load \
         Lokyr's shell integration from it. Make it writable, then install again.\n"
    );
    // An install that does not ask tells nothing of what comes next, and
    // waits for no key.
    let (plain, _) = install(false, "me@plain", "whole", b"");
    assert_eq!(plain.status.code(), Some(0));
    assert_eq!(
        text(&plain.stdout),
        format!(
            "Installing Lokyr's integration on me@plain:22\nInstalled: me@plain:22 holds the \
             entry of xterm-lokyr.\n{LOADS}"
        )
    );
    // What comes next is the config's: the terminal's other name, a host
    // that the config ignores, by its name as typed, and a TERM that is
    // none of the terminal's, as the default; the entry's name to take by
    // hand in each.
    let export = "\n\n  export TERM=xterm-lokyr\n\nPress a key to close.\n";
    for (terminal, next) in [
        (
            "term = \"lokyr\"\n",
            "The next sessions to this host get TERM=lokyr. In a session that is open, \
             run:\n\n  export TERM=lokyr\n\nPress a key to close.\n"
                .to_owned(),
        ),
        (
            "term = \"xterm-lokyr\"\nssh-hosts-ignored = [\"the?e\"]\n",
            format!(
                "ssh-hosts-ignored names this host, so its next sessions keep \
                 TERM=xterm-256color. To use the entry in a session, run there:{export}"
            ),
        ),
        (
            "term = \"xterm-lokyr\"\nssh-hosts-ignored = [\"other\"]\n",
            NEXT[1..].to_owned(),
        ),
        (
            "term = \"xterm-lokyr\"\nssh-integration = false\nssh-hosts-ignored = \
             [\"there\"]\n",
            NEXT[1..].to_owned(),
        ),
        (
            "",
            format!(
                "The next sessions to this host keep TERM=xterm-256color, as term under \
                 [terminal] is not \"xterm-lokyr\". To use the entry in a session, run \
                 there:{export}"
            ),
        ),
        (
            "term = \"vt220\"\n",
            format!(
                "The next sessions to this host keep TERM=vt220, as term under [terminal] is \
                 not \"xterm-lokyr\". To use the entry in a session, run there:{export}"
            ),
        ),
    ] {
        fs::write(&config, format!("[terminal]\n{terminal}")).unwrap();
        let (known, runs) = install(true, "me@there", "whole", b"\r");
        assert_eq!(known.status.code(), Some(0), "{terminal}");
        assert_eq!(
            text(&known.stdout),
            format!(
                "{}Installing Lokyr's integration on me@there:22\nNothing to do: Lokyr \
                 remembers that me@there:22 holds its integration.\nTo install it again, remove the \
                 host's line from {}\n\n{next}",
                shown("me@there"),
                hosts.display()
            ),
            "{terminal}"
        );
        assert_eq!(text(&known.stderr), "", "{terminal}");
        assert_eq!(runs, "-G\n", "{terminal}");
    }
    fs::write(&config, "[terminal]\nterm = \"xterm-lokyr\"\n").unwrap();
    // In Italian, of the locale.
    let italian = lokyr_typed(
        &home,
        &[
            "+ssh-install",
            "--ask",
            "--ssh",
            ending,
            "--",
            "-F",
            "/dev/null",
            "me@plain",
        ],
        &[
            ("LOKYR_DATA_HOME", data.to_str().unwrap()),
            ("LC_ALL", "it_IT.UTF-8"),
        ],
        Some(b"\r"),
    );
    assert_eq!(italian.status.code(), Some(0));
    assert_eq!(
        text(&italian.stdout),
        format!(
            "Installare l'integrazione di Lokyr sull'host di questa sessione ssh?\n\n  {ending} \
             -F /dev/null me@plain\n  in {}\n\nMette sull'host la voce terminfo di Lokyr, così i \
             programmi lì sanno cosa fa il terminale, e l'integrazione con la shell di zsh, \
             bash e fish, così i tuoi comandi lì hanno i loro segni: una riga nei file di avvio \
             di zsh e bash la carica, e fish legge un file suo. Lokyr esegue questo comando: una volta per il nome dell'host, \
             poi per collegarsi e installare, senza terminale e senza inoltrare nulla. ssh può \
             chiedere quello che chiede a un login.\n\nNon viene eseguito nulla finché non \
             premi Invio. Esc annulla.\nInstallazione dell'integrazione di Lokyr su \
             me@plain:22\nNiente da fare: Lokyr ricorda che me@plain:22 ha la sua \
             integrazione.\nPer installarla di nuovo, togli la riga dell'host da \
             {}\n\nLe prossime sessioni verso questo host avranno TERM=xterm-lokyr. In una \
             sessione già aperta, esegui:\n\n  export TERM=xterm-lokyr\n\nPremi un tasto per \
             chiudere.\n",
            home.display(),
            hosts.display()
        )
    );
    fs::remove_dir_all(home).unwrap();
}

/// What a program writes in its terminal, read on a thread of its own, so
/// that a test gives up rather than hang: as text, of the bytes of a
/// character that two reads split kept for the next.
struct Screen {
    chunks: std::sync::mpsc::Receiver<Vec<u8>>,
    text: String,
    pending: Vec<u8>,
}

impl Screen {
    fn new(mut reader: lokyr_pty::PtyReader) -> Self {
        let (sender, chunks) = std::sync::mpsc::channel();
        thread::spawn(move || {
            let mut buffer = [0; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buffer) {
                if sender.send(buffer[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        Self {
            chunks,
            text: String::new(),
            pending: Vec::new(),
        }
    }

    /// Everything written until `needle` came.
    fn until(&mut self, needle: &str) -> &str {
        self.until_times(&[needle], 1)
    }

    /// Everything written until those of `needles` came `times` in all.
    fn until_times(&mut self, needles: &[&str], times: usize) -> &str {
        let came = |text: &str| {
            let found = |needle: &&str| text.matches(*needle).count();
            needles.iter().map(found).sum::<usize>() >= times
        };
        while !came(&self.text) {
            match self.chunks.recv_timeout(DEADLINE) {
                Ok(chunk) => {
                    self.pending.extend_from_slice(&chunk);
                    // A character's bytes that the next read ends.
                    let whole = match std::str::from_utf8(&self.pending) {
                        Ok(_) => self.pending.len(),
                        Err(error) if error.error_len().is_none() => error.valid_up_to(),
                        Err(_) => self.pending.len(),
                    };
                    let rest = self.pending.split_off(whole);
                    self.text.push_str(&String::from_utf8_lossy(&self.pending));
                    self.pending = rest;
                }
                Err(_) => panic!("{needles:?} never came, after {:?}", self.text),
            }
        }
        &self.text
    }
}

/// How the program of `pty` ended, within [`DEADLINE`].
fn ended(pty: &mut lokyr_pty::Pty) -> lokyr_pty::Exit {
    let start = Instant::now();
    loop {
        if let Some(exit) = pty.try_wait().unwrap() {
            return exit;
        }
        assert!(
            start.elapsed() < DEADLINE,
            "the program ran past {DEADLINE:?}"
        );
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn the_asked_install_takes_its_keys_as_they_are_typed_in_a_terminal() {
    use lokyr_pty::{Exit, Options, Program, spawn};
    let home = fs::canonicalize(directory("ssh-ask-typed")).unwrap();
    let data = home.join("data");
    let (ending, ran, modes) = (
        home.join("ending-ssh"),
        home.join("ran"),
        home.join("modes"),
    );
    // An ssh of the test's that prints the session's config as the system's
    // does, tells each run, and tells a whole install, once it told the
    // terminal's settings as it found them.
    script(
        &ending,
        &format!(
            "echo \"$1\" >> '{}'\n[ \"$1\" = -G ] && exec ssh \"$@\"\ncat > /dev/null\nstty -a < \
             /dev/tty > '{}'\n{WHOLE}",
            ran.display(),
            modes.display()
        ),
    );
    // A config of the terminal's own TERM, which the sessions to a host of
    // the entry get.
    fs::create_dir_all(home.join(folder())).unwrap();
    fs::write(
        home.join(folder()).join("config.toml"),
        "[terminal]\nterm = \"xterm-lokyr\"\n",
    )
    .unwrap();
    let args = [
        "+ssh-install",
        "--ask",
        "--ssh",
        ending.to_str().unwrap(),
        "--",
        "-F",
        "/dev/null",
        "me@typed",
    ];
    let started = |program: Program| {
        let mut options = Options::new(program, "xterm-256color");
        options.working_directory = Some(home.clone());
        options.env = vec![
            ("XDG_CONFIG_HOME".into(), home.clone().into()),
            ("LOKYR_DATA_HOME".into(), data.clone().into()),
            ("LC_ALL".into(), "C".into()),
        ];
        let pty = spawn(&options).unwrap();
        let screen = Screen::new(pty.reader().unwrap());
        (pty, screen)
    };
    let asked = || started(Program::command(env!("CARGO_BIN_EXE_lokyr"), args));
    const KEYS: &str = "Nothing runs until you press Return. Esc cancels.\r\n";
    // Escape alone, of no line's end after it, ends it, of nothing run: a
    // key comes as it is typed.
    let (mut pty, mut screen) = asked();
    screen.until(KEYS);
    assert!(!ran.exists());
    pty.writer().unwrap().write_all(b"\x1b").unwrap();
    assert_eq!(ended(&mut pty), Exit::Code(0));
    assert!(!ran.exists());
    // An interrupt's key is a key as another, of no signal, and so is the
    // key of the input's end, which ends no input here.
    for key in [b"\x03", b"\x04"] {
        let (mut pty, mut screen) = asked();
        screen.until(KEYS);
        pty.writer().unwrap().write_all(key).unwrap();
        assert_eq!(ended(&mut pty), Exit::Code(0), "{key:?}");
        assert!(!ran.exists(), "{key:?}");
    }
    // A Return typed before the command takes its keys, as one held while
    // its pane opens, confirms nothing. The command starts here, of a
    // shell that waits for a file, once the terminal took the key, which
    // its echo tells.
    let go = home.join("go");
    let mut waiting = vec![
        "-c",
        "while [ ! -e \"$0\" ]; do sleep 0.01; done; exec \"$@\"",
        go.to_str().unwrap(),
        env!("CARGO_BIN_EXE_lokyr"),
    ];
    waiting.extend_from_slice(&args);
    let (mut pty, mut screen) = started(Program::command("/bin/sh", waiting));
    pty.writer().unwrap().write_all(b"\r").unwrap();
    screen.until("\n");
    assert!(!screen.text.contains(KEYS));
    fs::write(&go, "").unwrap();
    screen.until(KEYS);
    pty.writer().unwrap().write_all(b"\x1b").unwrap();
    assert_eq!(ended(&mut pty), Exit::Code(0));
    assert!(!ran.exists());
    // Other keys run nothing and show nothing, as the terminal echoes none;
    // Return, as a terminal gives it, installs, and the terminal is as it
    // was while ssh runs, so that it asks what it asks; then a key ends it,
    // of no line's end either.
    let (mut pty, mut screen) = asked();
    screen.until(KEYS);
    let mut writer = pty.writer().unwrap();
    writer.write_all(b"#").unwrap();
    assert!(!ran.exists());
    writer.write_all(b"\r").unwrap();
    let told = screen.until("Press a key to close.\r\n").to_owned();
    assert!(!told.contains('#'), "{told:?}");
    assert!(
        told.ends_with(
            &format!(
                "Installing Lokyr's integration on me@typed:22\nInstalled: me@typed:22 holds the \
                 entry of xterm-lokyr.\n{LOADS}{}",
                next_and_shells()
            )
            .replace('\n', "\r\n")
        ),
        "{told:?}"
    );
    assert_eq!(fs::read_to_string(&ran).unwrap(), "-G\n-o\n");
    // ssh found the terminal as a shell leaves it: lines, their echo, and
    // the keys of the signals.
    let modes = fs::read_to_string(&modes).unwrap();
    let set = |mode: &str| modes.split([' ', ';', '\n', '\t']).any(|word| word == mode);
    for mode in ["icanon", "echo", "isig"] {
        assert!(set(mode), "{mode}: {modes}");
    }
    assert_eq!(pty.try_wait().unwrap(), None);
    writer.write_all(b"q").unwrap();
    assert_eq!(ended(&mut pty), Exit::Code(0));
    drop(pty);
    fs::remove_dir_all(home).unwrap();
}

/// What an ssh of the test's tells of its removal, of the end that the
/// file `code` names, as the host's script does: a whole one, `whole`; a
/// host of nothing, `nothing`; the entry kept, a startup file that cannot
/// be written and fish's file that cannot go, `partial`; a removal that
/// did not run to its end, `cut`; no connection, of ssh's own code, `down`.
fn removing(code: &Path) -> String {
    format!(
        "case \"$(cat '{}')\" in\n\
         whole) printf 'lokyr-remove entry removed\\nlokyr-remove bash removed /h/.bashrc\\n\
         lokyr-remove files removed /h/lokyr\\nlokyr-remove fish removed /h/c/lokyr.fish\\n\
         lokyr-remove done\\n' ;;\n\
         nothing) printf 'lokyr-remove entry absent\\nlokyr-remove files absent /h/lokyr\\n\
         lokyr-remove done\\n' ;;\n\
         partial) printf 'lokyr-remove entry kept\\nlokyr-remove bash unwritable /h/my rc\\n\
         lokyr-remove zsh cut /h/.zshrc.12.part\\n\
         lokyr-remove files removed /h/lokyr\\nlokyr-remove fish failed /h/c/lokyr.fish\\n\
         lokyr-remove done\\n' ;;\n\
         cut) printf 'lokyr-remove entry removed\\n' ;;\n\
         down) exit 255 ;;\n\
         esac\n",
        code.display()
    )
}

/// What a removal tells of the host of [`removing`]'s `whole`.
const REMOVED: &str = "The terminfo entry of xterm-lokyr is gone from your folders on the \
                       host.\nThe files of Lokyr's shell integration are gone from /h/lokyr.\n\
                       /h/.bashrc no longer loads Lokyr's shell integration for bash: its line \
                       is gone.\nfish no longer loads Lokyr's shell integration: /h/c/lokyr.fish \
                       is gone.\n";

#[test]
fn the_removal_from_a_host_tells_what_it_took_and_keeps_the_host_as_one_of_none() {
    use lokyr_kernel::ssh::{ENTRY_ALONE, INTEGRATION, Kept};
    let home = directory("ssh-remove");
    let data = home.join("data");
    let variables = [("LOKYR_DATA_HOME", data.to_str().unwrap())];
    let hosts = data.join("state/ssh-hosts");
    // A connection that fails: the host told first, then that ssh did not
    // connect, of ssh's own code, and nothing remembered.
    let build = format!("me@build-3:22{}", proxied("false"));
    let unreached = lokyr_of(
        &home,
        &[
            "+ssh-install",
            "--remove",
            "--",
            "-F",
            "/dev/null",
            "-o",
            "ProxyCommand=false",
            "me@build-3",
        ],
        &variables,
    );
    assert_eq!(unreached.status.code(), Some(255));
    assert_eq!(
        text(&unreached.stdout),
        format!("Removing Lokyr's integration from {build}\n")
    );
    assert!(
        text(&unreached.stderr)
            .ends_with(&format!("Not removed: ssh did not connect to {build}.\n")),
        "{}",
        text(&unreached.stderr)
    );
    assert!(!data.join("state").exists());
    // What is no session of a host: told, of a code of its own.
    let refused = lokyr_of(
        &home,
        &["+ssh-install", "--remove", "--", "me@build-3", "ls"],
        &variables,
    );
    assert_eq!(refused.status.code(), Some(2));
    assert!(text(&refused.stderr).starts_with("lokyr: these are not the arguments"));
    // The removal's end, of an ssh of the test's that prints the session's
    // config as the system's does and tells its removal of the end that a
    // file names, of the options in either order: told, of its status, and
    // what the host holds remembered.
    let (ending, code) = (home.join("ending-ssh"), home.join("code"));
    script(
        &ending,
        &format!(
            "[ \"$1\" = -G ] && exec ssh \"$@\"\ncat > /dev/null\n{}",
            removing(&code)
        ),
    );
    let ending = ending.to_str().unwrap();
    let ended = |host: &str, status: &str, first: bool| {
        fs::write(&code, status).unwrap();
        let options: [&str; 3] = if first {
            ["--remove", "--ssh", ending]
        } else {
            ["--ssh", ending, "--remove"]
        };
        let mut args = vec!["+ssh-install"];
        args.extend_from_slice(&options);
        args.extend_from_slice(&["--", "-F", "/dev/null", host]);
        lokyr_of(&home, &args, &variables)
    };
    // A host that Lokyr remembers as up to date is asked all the same.
    fs::create_dir_all(data.join("state")).unwrap();
    fs::write(&hosts, format!("installed {INTEGRATION} me@new:22\n")).unwrap();
    let removed = ended("me@new", "whole", true);
    assert_eq!(removed.status.code(), Some(0), "{}", text(&removed.stderr));
    assert_eq!(
        text(&removed.stdout),
        format!(
            "Removing Lokyr's integration from me@new:22\nRemoved: nothing of Lokyr's \
             integration is left on me@new:22.\n{REMOVED}"
        )
    );
    assert_eq!(text(&removed.stderr), "");
    let nothing = ended("me@none", "nothing", false);
    assert_eq!(nothing.status.code(), Some(0));
    assert_eq!(
        text(&nothing.stdout),
        "Removing Lokyr's integration from me@none:22\nNothing to remove: me@none:22 holds \
         nothing of Lokyr's integration.\n"
    );
    // What stays, on the error output, by its name as a word that draws
    // nothing but itself; the rest on the output, of a status that tells it.
    let partial = ended("me@partial", "partial", true);
    assert_eq!(partial.status.code(), Some(1));
    assert_eq!(
        text(&partial.stdout),
        "Removing Lokyr's integration from me@partial:22\nThe files of Lokyr's shell \
         integration are gone from /h/lokyr.\n"
    );
    assert_eq!(
        text(&partial.stderr),
        "Part of Lokyr's integration stays on me@partial:22:\nThe host still holds an entry of \
         xterm-lokyr, in a folder that the removal can't change or doesn't touch, such as the \
         system's.\n\"/h/my rc\" can't be written, so its line that loads Lokyr's shell \
         integration for bash stays. Make it writable, then remove again.\nA write of a startup \
         file of zsh failed and may have cut it. Its lines, without the one that loads Lokyr's \
         shell integration, are whole in /h/.zshrc.12.part: give that file back the name before \
         its number.\n/h/c/lokyr.fish \
         can't be removed, so fish still loads Lokyr's shell integration.\n"
    );
    let cut = ended("me@cut", "cut", false);
    assert_eq!(cut.status.code(), Some(1));
    assert_eq!(
        text(&cut.stderr),
        "Not removed: the removal did not run to its end on me@cut:22, or found no home there. \
         Its next sessions get TERM=xterm-256color.\n"
    );
    assert_eq!(
        lokyr_kernel::ssh::hosts(&hosts),
        [
            (Kept::Told, "me@new:22".to_owned()),
            (Kept::Told, "me@none:22".to_owned()),
            (Kept::Installed(ENTRY_ALONE), "me@partial:22".to_owned()),
            (Kept::Told, "me@cut:22".to_owned()),
        ]
    );
    fs::remove_dir_all(home).unwrap();
}

/// The lines that the asked removal shows before it runs anything, of the
/// `command` as it shows it, in `folder`, whose path is a plain word.
fn asked_removal(command: &str, folder: &Path) -> String {
    format!(
        "Remove Lokyr's integration from the host of this ssh session?\n\n  {command}\n  in \
         {}\n\nIt takes away what an install put there: Lokyr's terminfo entry in your \
         folders, the files of the shell integration, fish's file, and the lines that load it \
         from the startup files of zsh and bash, your own lines as they were. Lokyr runs this \
         command: once for the host's name, then to connect and remove, with no terminal and \
         nothing forwarded. ssh may ask what it asks at a login.\n\nNothing runs until you \
         press Return. Esc cancels.\n",
        folder.display()
    )
}

#[test]
fn the_asked_removal_shows_its_command_and_tells_what_a_session_that_is_open_does() {
    let home = fs::canonicalize(directory("ssh-ask-remove")).unwrap();
    let data = home.join("data");
    let variables = [("LOKYR_DATA_HOME", data.to_str().unwrap())];
    let (ending, code, ran) = (home.join("ending-ssh"), home.join("code"), home.join("ran"));
    script(
        &ending,
        &format!(
            "echo \"$1\" >> '{}'\n[ \"$1\" = -G ] && exec ssh \"$@\"\ncat > /dev/null\n{}",
            ran.display(),
            removing(&code)
        ),
    );
    let ending = ending.to_str().unwrap();
    let remove = |ssh: &[&str], status: &str, keys: &[u8]| {
        fs::write(&code, status).unwrap();
        let _ = fs::remove_file(&ran);
        let mut args = vec!["+ssh-install", "--ask", "--remove", "--ssh", ending, "--"];
        args.extend_from_slice(ssh);
        let ended = lokyr_typed(&home, &args, &variables, Some(keys));
        let runs = fs::read_to_string(&ran).unwrap_or_default();
        (ended, runs)
    };
    let session = ["-F", "/dev/null", "me@new"];
    let shown = asked_removal(&format!("{ending} -F /dev/null me@new"), &home);
    // Escape, or the input's end: the command shown whole, an end of 0,
    // and no ssh run.
    for keys in [&b"\x1b"[..], b""] {
        let (left, runs) = remove(&session, "whole", keys);
        assert_eq!(left.status.code(), Some(0), "{keys:?}");
        assert_eq!(text(&left.stdout), shown, "{keys:?}");
        assert_eq!(text(&left.stderr), "", "{keys:?}");
        assert_eq!(runs, "", "{keys:?}");
    }
    // Return: removed, then what a session that is open does, of the entry
    // and of a line gone, and a key to close.
    let (removed, runs) = remove(&session, "whole", b"\r");
    assert_eq!(removed.status.code(), Some(0), "{}", text(&removed.stderr));
    assert_eq!(
        text(&removed.stdout),
        format!(
            "{shown}Removing Lokyr's integration from me@new:22\nRemoved: nothing of Lokyr's \
             integration is left on me@new:22.\n{REMOVED}\nThe next sessions to this host get \
             TERM=xterm-256color. In a session that is open, run:\n\n  export \
             TERM=xterm-256color\n\nA session that is open keeps the shell integration until \
             its shell starts again:\n\n  exec \"$SHELL\" -l\n\nPress a key to close.\n"
        )
    );
    assert_eq!(runs, "-G\n-o\n");
    // A host of nothing: nothing for a session to do; a key to close.
    let (nothing, _) = remove(&session, "nothing", b"\r");
    assert_eq!(nothing.status.code(), Some(0));
    assert_eq!(
        text(&nothing.stdout),
        format!(
            "{shown}Removing Lokyr's integration from me@new:22\nNothing to remove: me@new:22 \
             holds nothing of Lokyr's integration.\nPress a key to close.\n"
        )
    );
    // What stays: told at once, of its code, the entry still there, so
    // that a session keeps its TERM, and no line gone.
    let (partial, _) = remove(&session, "partial", b"\r");
    assert_eq!(partial.status.code(), Some(1));
    assert!(
        !text(&partial.stdout).contains("export TERM")
            && !text(&partial.stdout).contains("exec ")
            && !text(&partial.stdout).contains("Press a key"),
        "{}",
        text(&partial.stdout)
    );
    // A connection that fails: told, and the way of the session's own
    // shell.
    let (unreached, _) = remove(&session, "down", b"\r");
    assert_eq!(unreached.status.code(), Some(255));
    assert!(
        text(&unreached.stderr).ends_with(
            "If this session's ssh connects from its own shell, run lokyr +ssh-install --remove \
             -- there, with the arguments that you give ssh: it connects with that shell's \
             environment, such as an agent that the shell's startup files set.\n"
        ),
        "{}",
        text(&unreached.stderr)
    );
    // A command too long to show whole: told in the removal's words.
    let most = lokyr_kernel::ssh::MOST_SHOWN;
    let host = "h".repeat(most + 1 - (ending.len() + " -F /dev/null ".len()));
    let (long, runs) = remove(&["-F", "/dev/null", &host], "whole", b"\r");
    assert_eq!(long.status.code(), Some(2));
    assert_eq!(
        text(&long.stderr),
        format!(
            "The command is {} characters long, too long to show whole here: nothing ran. From \
             a shell, lokyr +ssh-install --remove -- with the arguments that you give ssh \
             removes the integration.\n",
            most + 1
        )
    );
    assert_eq!(runs, "");
    // One that does not fit its terminal: told in the removal's words.
    let mut args = vec!["+ssh-install", "--ask", "--remove", "--ssh", ending, "--"];
    args.extend_from_slice(&session);
    let small = lokyr_sized(&home, &args, &variables, b"\r", (40, 10));
    assert_eq!(small.status.code(), Some(2));
    assert_eq!(
        text(&small.stderr),
        "The command does not fit in a window of 40 columns and 10 rows, so it cannot show \
         whole: nothing ran. Try a larger window. Or, from a shell, lokyr +ssh-install --remove \
         -- with the arguments that you give ssh removes the integration.\n"
    );
    fs::remove_dir_all(home).unwrap();
}

/// Runs `lokyr +list-fonts` with `args`, its config in `home`, in a
/// terminal of 100 columns and `rows` that takes each of `typed` once the
/// app has shown the text before it, by a shell of `script`, which has the
/// app and its arguments as `"$@"`; and tells all that the terminal took:
/// what the app showed and its code, then the terminal's settings after it.
#[cfg(target_os = "macos")]
fn listed(
    home: &Path,
    args: &[&str],
    rows: u16,
    typed: &[(&str, &[u8])],
    script: &str,
) -> [String; 3] {
    use lokyr_pty::{Options, Program, Size, spawn};
    let script = format!("{script}; printf '\\036%s\\036' \"$?\"; stty -a; printf '\\037'");
    let mut words = vec![
        "-c",
        &script,
        "sh",
        env!("CARGO_BIN_EXE_lokyr"),
        "+list-fonts",
    ];
    words.extend_from_slice(args);
    let mut options = Options::new(Program::command("/bin/sh", words), "xterm-256color");
    options.size = Size {
        cols: 100,
        rows,
        width: 800,
        height: 16 * rows,
    };
    options.env = vec![
        ("XDG_CONFIG_HOME".into(), home.into()),
        ("LC_ALL".into(), "C".into()),
        // In no tmux, though the tests run in one.
        ("TMUX".into(), "".into()),
    ];
    let mut pty = spawn(&options).unwrap();
    let mut screen = Screen::new(pty.reader().unwrap());
    for (shown, keys) in typed {
        screen.until(shown);
        pty.writer().unwrap().write_all(keys).unwrap();
    }
    let told = screen.until("\u{1f}").replace("\r\n", "\n");
    let _ = ended(&mut pty);
    let mut parts = told.trim_end_matches('\u{1f}').split('\u{1e}');
    [(); 3].map(|()| parts.next().unwrap().to_owned())
}

/// What a terminal of cells of 8 by 16 pixels replies as the app asks it
/// about itself, up to the pictures that it shows.
#[cfg(target_os = "macos")]
const TOLD: &str = "\x1b]10;rgb:0000/0000/0000\x1b\\\x1b]11;rgb:ffff/ffff/ffff\x1b\\\
                    \x1b[6;16;8t";

/// Checks that `settings` are a terminal's as a shell leaves it: lines,
/// their echo and the keys of the signals.
#[cfg(target_os = "macos")]
fn check_settings(settings: &str) {
    for mode in ["icanon", "echo", "isig"] {
        let set = settings
            .split([' ', ';', '\n', '\t'])
            .any(|word| word == mode);
        assert!(set, "{mode}: {settings}");
    }
}

#[cfg(target_os = "macos")]
#[test]
fn a_list_of_fonts_longer_than_the_screen_waits_for_a_key_at_its_end() {
    let home = directory("list-fonts-pages");
    let reply = format!("{TOLD}\x1b_Gi=31;OK\x1b\\\x1b[?62;4c");
    let (home, reply) = (&home, reply.as_bytes());
    // Menlo's name and its four styles, of a row each, in a terminal of
    // `rows`: the styles shown, how many had shown at each pause, the
    // app's code.
    let list = |rows: u16, keys: &[(&str, &[u8])]| {
        let mut typed = vec![("\x1b[c", reply)];
        typed.extend_from_slice(keys);
        let args = ["--family", "Menlo"];
        let [shown, code, settings] = listed(home, &args, rows, &typed, "\"$@\"");
        check_settings(&settings);
        let pauses: Vec<String> = shown
            .split("\x1b[7m")
            .skip(1)
            .map(|line| line.split(" of ").next().unwrap().to_owned())
            .collect();
        assert_eq!(shown.matches("q: stop\x1b[m\r\x1b[K").count(), pauses.len());
        (shown.matches("\x1b_Ga=T").count(), pauses.join(" "), code)
    };
    let told =
        |styles: usize, pauses: &str, code: &str| (styles, pauses.to_owned(), code.to_owned());
    thread::scope(|scope| {
        // A list that leaves a row free for the shell shows whole.
        scope.spawn(|| assert_eq!(list(6, &[]), told(4, "", "0")));
        scope.spawn(|| assert_eq!(list(5, &[("3 of 4", b" ")]), told(4, "3", "0")));
        scope.spawn(|| assert_eq!(list(4, &[("2 of 4", b"a")]), told(4, "2", "0")));
        // The down arrow, of three bytes, is a key: one more style. Escape,
        // its first byte alone, ends the list.
        scope.spawn(|| {
            let keys: [(&str, &[u8]); 2] = [("2 of 4", b"\x1b[B"), ("3 of 4", b"\x1b")];
            assert_eq!(list(4, &keys), told(3, "2 3", "0"));
        });
        scope.spawn(|| assert_eq!(list(4, &[("2 of 4", b"\x03")]), told(2, "2", "130")));
    });
    fs::remove_dir_all(home).unwrap();
}

#[cfg(target_os = "macos")]
#[test]
fn the_list_of_fonts_draws_each_in_a_terminal_that_shows_pictures() {
    let home = directory("list-fonts");
    let plain = lokyr(&home, &["+list-fonts", "--family", "Menlo"]);
    let plain = text(&plain.stdout).to_owned();
    assert_eq!(
        plain,
        "Menlo  (monospaced)\n  Regular\n  Italic\n  Bold\n  Bold Italic\n"
    );
    // The question, and the cursor back at its start.
    const QUESTION: (&str, &str) = ("\x1b7\x1b]10;?", "\x1b[c\x1b8\x1b[K");
    let kitty = format!("{TOLD}\x1b_Gi=31;OK\x1b\\\x1b[?62;4c");
    let sixel = format!("{TOLD}\x1b[?62;4c");
    let neither = format!("{TOLD}\x1b[?62c");
    let small = "\x1b[?62;4c".to_owned();
    let (silence, interrupted) = (String::new(), "\x03".to_owned());
    let (home, plain) = (&home, &plain);
    let run = |args: &[&str], reply: Option<&str>, script: &str| {
        let typed: Vec<(&str, &[u8])> = reply
            .iter()
            .map(|reply| ("\x1b[c", reply.as_bytes()))
            .collect();
        let [shown, code, settings] = listed(home, args, 30, &typed, script);
        check_settings(&settings);
        // It echoed no reply.
        assert!(!shown.contains("^["), "{shown:?}");
        (shown, code)
    };
    let menlo = ["--family", "Menlo"];
    // Each run reads the system's fonts, which takes it a second or more.
    thread::scope(|scope| {
        for (reply, start, script) in [
            (&kitty, "\x1b_Ga=T,f=100,", "\"$@\""),
            (&sixel, "\x1bP0;1;0q", "TMUX=/tmp/tmux,1,0 \"$@\""),
        ] {
            scope.spawn(move || {
                let (shown, code) = run(&menlo, Some(reply), script);
                assert_eq!(code, "0");
                // tmux would take the question of kitty's for a title.
                assert_eq!(shown.contains("\x1b_G"), !script.contains("TMUX"));
                let list = shown
                    .strip_prefix(QUESTION.0)
                    .and_then(|shown| shown.split_once(QUESTION.1))
                    .unwrap()
                    .1;
                // The family's name, then each style's, and its picture.
                let mut parts = list.split(start);
                assert_eq!(
                    parts.next(),
                    Some("\x1b[1mMenlo  (monospaced)\x1b[m\n\n\x1b[1A  Regular      \x1b7")
                );
                for next in ["Italic     ", "Bold       ", "Bold Italic"] {
                    let part = parts.next().unwrap();
                    let end = format!("\x1b\\\x1b8\n\n\x1b[1A  {next}  \x1b7");
                    assert!(part.ends_with(&end), "{next}: {part:?}");
                }
                assert!(parts.next().unwrap().ends_with("\x1b\\\x1b8\n"));
                assert_eq!(parts.next(), None);
            });
        }
        // Text as in a pipe, in a terminal that shows no pictures, one that
        // tells too little of itself, and one that replies nothing.
        for reply in [&neither, &small, &silence] {
            scope.spawn(move || {
                let (shown, code) = run(&menlo, Some(reply), "\"$@\"");
                assert_eq!(code, "0");
                let (_, list) = shown.split_once(QUESTION.1).unwrap();
                assert_eq!(list, plain, "{reply:?}");
            });
        }
        // ⌃C ends it before it lists anything.
        scope.spawn(move || {
            let (shown, code) = run(&menlo, Some(&interrupted), "\"$@\"");
            assert_eq!(code, "130");
            assert!(shown.ends_with(QUESTION.1), "{shown:?}");
        });
        // It asks nothing for text alone, of an input or an output that is
        // no terminal, or in the background, where a job that changes its terminal's
        // settings stops; the shell tells of its jobs in its errors.
        for (args, script) in [
            (&["--family", "Menlo", "--text"][..], "\"$@\""),
            // Nor of a terminal of no type, or of one that shows a
            // sequence as text.
            (&menlo, "TERM=dumb \"$@\""),
            (&menlo, "unset TERM; \"$@\""),
            (&menlo, "\"$@\" < /dev/null"),
            (&menlo, "\"$@\" | cat"),
            (
                &menlo,
                "set -m; { \"$@\" < /dev/tty & wait $!; } 2> /dev/null",
            ),
        ] {
            scope.spawn(move || {
                let (shown, code) = run(args, None, script);
                assert_eq!(
                    (shown.as_str(), code.as_str()),
                    (plain.as_str(), "0"),
                    "{script}"
                );
            });
        }
    });
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn a_wrong_command_line_tells_the_usage() {
    let home = directory("usage");
    for args in [
        &["+show-config", "--doc"][..],
        &["+validate-config", "a", "b"],
        &["+validate-config", "--help"],
        &["--version", "x"],
        &["+other"],
        &["+list-fonts", "--draw"],
        &["+list-fonts", "--family"],
        // The install on a host: ssh's arguments past `--`, its own
        // options before it, each of its value.
        &["+ssh-install"],
        &["+ssh-install", "--ask"],
        &["+ssh-install", "--ask", "me@host"],
        &["+ssh-install", "--ssh"],
        &["+ssh-install", "--ssh", "--", "me@host"],
        &["+ssh-install", "--other", "--", "me@host"],
        &["+ssh-install", "me@host", "--"],
        &["+ssh-install", "--remove"],
        &["+ssh-install", "--remove", "me@host"],
        &["+ssh-install", "--remove", "--ssh", "--", "me@host"],
    ] {
        let failed = lokyr(&home, args);
        assert_eq!(failed.status.code(), Some(1), "{args:?}");
        assert!(text(&failed.stderr).starts_with("Usage: lokyr"), "{args:?}");
    }
    // The crate's version, with the date of the commit built, in UTC.
    let version = lokyr(&home, &["--version"]);
    let committed = Command::new("git")
        .args(["log", "-1", "--date=format-local:%Y%m%d", "--format=%cd"])
        .env("TZ", "UTC")
        .output()
        .unwrap();
    let date = text(&committed.stdout).trim().to_owned();
    assert_eq!(date.len(), 8, "{date}");
    assert_eq!(
        text(&version.stdout),
        format!("lokyr {}-{date}\n", env!("CARGO_PKG_VERSION"))
    );
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn the_startup_s_measure_tells_the_first_frame_and_quits() {
    let home = directory("startup");
    let measured = lokyr(&home, &["--bench", "startup"]);
    assert!(measured.status.success(), "{}", text(&measured.stderr));
    let line = text(&measured.stdout).trim();
    // Without a GPU, or a display that shows its frames, no frame shows,
    // which it tells instead.
    if line.is_empty() {
        assert!(showed_no_frame(text(&measured.stderr)));
        return;
    }
    let ms: f64 = line
        .split("\"first_frame_ms\":")
        .nth(1)
        .and_then(|rest| rest.trim_end_matches('}').parse().ok())
        .unwrap_or_else(|| panic!("no measure in {line}"));
    assert!(ms > 0.0 && ms < 30_000.0, "{line}");
    assert!(line.starts_with("{\"pid\":"), "{line}");
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn a_config_whose_font_fails_starts_with_the_defaults() {
    let home = directory("failing-font");
    fs::create_dir_all(home.join(folder())).unwrap();
    fs::write(
        home.join(folder()).join("config.toml"),
        "[font]\nstyle = \"No Such Style\"\n",
    )
    .unwrap();
    let measured = lokyr(&home, &["--bench", "startup"]);
    assert!(measured.status.success(), "{}", text(&measured.stderr));
    // Its first frame shows, of the defaults, as the log tells, unless no
    // GPU draws one or no display shows it.
    let stderr = text(&measured.stderr);
    if !showed_no_frame(stderr) {
        assert!(
            text(&measured.stdout).contains("first_frame_ms"),
            "{stderr}"
        );
        assert!(stderr.contains("the app takes the defaults"), "{stderr}");
    }
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn the_latency_s_bench_types_its_keys_and_tells_them() {
    let home = directory("latency");
    let measured = lokyr(&home, &["--bench", "latency", "--keys", "10"]);
    assert!(measured.status.success(), "{}", text(&measured.stderr));
    let line = text(&measured.stdout).trim();
    assert!(line.starts_with("{\"refresh_ms\":"), "{line}");
    assert!(line.contains("\"keys\":10,"), "{line}");
    // Without a GPU, or a display that shows its frames, no frame shows a
    // key.
    if !showed_no_frame(text(&measured.stderr)) {
        assert!(!line.contains("\"samples\":0,"), "{line}");
    }
    let wrong = lokyr(&home, &["--bench", "latency", "--keys", "many"]);
    assert!(!wrong.status.success());
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn the_output_s_bench_times_the_frames_of_a_program_s_output() {
    let home = directory("output");
    let measured = lokyr(
        &home,
        &[
            "--bench",
            "output",
            "--window",
            "640x400",
            "--",
            "/bin/sh",
            "-c",
            "seq 1 20000",
        ],
    );
    assert!(measured.status.success(), "{}", text(&measured.stderr));
    let line = text(&measured.stdout).trim();
    assert!(line.starts_with("{\"pixels\":["), "{line}");
    assert!(line.contains("\"total_ms\":{\"p50\":"), "{line}");
    // A program that cannot start ends the bench, failing.
    let missing = lokyr(
        &home,
        &[
            "--bench",
            "output",
            "--window",
            "640x400",
            "--",
            "/no/such/program",
        ],
    );
    assert_eq!(missing.status.code(), Some(1), "{}", text(&missing.stderr));
    assert!(
        text(&missing.stderr).contains("the output's program cannot start"),
        "{}",
        text(&missing.stderr)
    );
    for wrong in [
        &["--bench", "output"][..],
        &["--bench", "output", "--"][..],
        &["--bench", "output", "--window", "640", "--", "/bin/echo"][..],
    ] {
        assert!(!lokyr(&home, wrong).status.success(), "{wrong:?}");
    }
    fs::remove_dir_all(home).unwrap();
}
