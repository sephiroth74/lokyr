//! The tools of the command line: the config written out whole, and the
//! check of a config file, as scripts run them.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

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
    let mut child = Command::new(env!("CARGO_BIN_EXE_lokyr"))
        .args(args)
        .env("XDG_CONFIG_HOME", config_home)
        .envs(variables.iter().copied())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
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
    fs::create_dir_all(home.join("lokyr")).unwrap();
    let file = home.join("lokyr/config.toml");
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
    fs::create_dir_all(home.join("lokyr")).unwrap();
    let file = home.join("lokyr/config.toml");
    let data = home.join("data");
    let term = |own: &str, ssh: &[&str]| {
        let mut args = vec!["+ssh-term", "--"];
        args.extend_from_slice(ssh);
        let variables = [("TERM", own), ("LOKYR_DATA_HOME", data.to_str().unwrap())];
        let told = lokyr_of(&home, &args, &variables);
        assert!(told.status.success(), "{}", text(&told.stderr));
        text(&told.stdout).to_owned()
    };
    // Another TERM than the terminal's own, and a remote command: the
    // shell's own TERM, of no host asked.
    assert_eq!(term("xterm-256color", &["build"]), "xterm-256color\n");
    assert_eq!(term("xterm-lokyr", &["build", "ls"]), "xterm-lokyr\n");
    // A host that nothing is known of gets a TERM that every host knows,
    // of no connection, which would run its proxy command: ssh prints its
    // config alone, of no file of the machine's.
    let reached = home.join("reached");
    let proxy = format!("ProxyCommand=touch {}", reached.display());
    let session = ["-F", "/dev/null", "-o", &proxy, "me@build-3"];
    assert_eq!(term("xterm-lokyr", &session), "xterm-256color\n");
    assert!(!reached.exists());
    // Nothing remembered of it.
    assert!(!data.join("state").exists());
    // A host that holds the entry, as the state's folder remembers: the
    // shell's own, of no connection either.
    fs::create_dir_all(data.join("state")).unwrap();
    let hosts = data.join("state/ssh-hosts");
    fs::write(&hosts, "installed 1 me@build-3:22\n").unwrap();
    assert_eq!(term("xterm-lokyr", &session), "xterm-lokyr\n");
    assert_eq!(term("lokyr", &session), "lokyr\n");
    assert!(!reached.exists());
    // One that could not take it: the TERM that every host knows.
    fs::write(&hosts, "failed me@build-3:22\n").unwrap();
    assert_eq!(term("xterm-lokyr", &session), "xterm-256color\n");
    // A host that the config leaves out, though it holds the entry: the
    // TERM that every host knows. With the integration off, the shell's
    // own.
    fs::write(&hosts, "installed 1 me@build-3:22\n").unwrap();
    let ignored = "[terminal]\nssh-hosts-ignored = [\"build*\"]\n";
    fs::write(&file, ignored).unwrap();
    assert_eq!(term("xterm-lokyr", &session), "xterm-256color\n");
    fs::write(&file, format!("{ignored}ssh-integration = false\n")).unwrap();
    assert_eq!(term("xterm-lokyr", &session), "xterm-lokyr\n");
    assert!(!reached.exists());
    // ssh's arguments come after `--`.
    let failed = lokyr(&home, &["+ssh-term", "build"]);
    assert_eq!(failed.status.code(), Some(1));
    assert!(text(&failed.stderr).starts_with("Usage: lokyr"));
    fs::remove_dir_all(home).unwrap();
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
    // first, by its user, its name and its port, then that ssh did not
    // connect, of ssh's own code, and nothing remembered.
    let unreached = install(&["-F", "/dev/null", "-o", "ProxyCommand=false", "me@build-3"]);
    assert_eq!(unreached.status.code(), Some(255));
    assert_eq!(
        text(&unreached.stdout),
        "Installing Lokyr's terminal entry on me@build-3:22\n"
    );
    assert!(
        text(&unreached.stderr).ends_with("Not installed: ssh did not connect to me@build-3:22.\n"),
        "{}",
        text(&unreached.stderr)
    );
    assert!(!data.join("state").exists());
    // An ssh of a remote command, or of no host, is no session to install
    // for: told, of a code of its own, and no ssh run.
    for ssh in [&["me@build-3", "ls"][..], &["-p", "22"], &[]] {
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
    fs::write(&hosts, format!("installed {number} me@build-3:22\n")).unwrap();
    let proxy = format!("ProxyCommand=touch {}", reached.display());
    let known = install(&["-F", "/dev/null", "-o", &proxy, "me@build-3"]);
    assert_eq!(known.status.code(), Some(0), "{}", text(&known.stderr));
    assert_eq!(
        text(&known.stdout),
        format!(
            "Installing Lokyr's terminal entry on me@build-3:22\nNothing to do: Lokyr remembers \
             that me@build-3:22 holds the entry.\nTo install it again, remove the host's line \
             from {}\n",
            hosts.display()
        )
    );
    assert!(!reached.exists());
    // An older integration there: the install connects, and the file keeps
    // its line of a connection that fails.
    let older = format!("installed {} me@build-3:22\n", number - 1);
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
        "Installing Lokyr's terminal entry on me@other:22\n"
    );
    assert_eq!(fs::read_to_string(&ran).unwrap(), "-G\n-T\n");
    // The install's end, of an ssh of the test's that prints the session's
    // config as the system's does and ends its install of the code that a
    // file holds: told, of its status, and remembered of what the host
    // took.
    let (ending, code) = (home.join("ending-ssh"), home.join("code"));
    script(
        &ending,
        &format!(
            "[ \"$1\" = -G ] && exec ssh \"$@\"\ncat > /dev/null\nexit \"$(cat '{}')\"\n",
            code.display()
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
    let installed = ended("me@new", "0");
    assert_eq!(installed.status.code(), Some(0));
    assert_eq!(
        text(&installed.stdout),
        "Installing Lokyr's terminal entry on me@new:22\nInstalled: me@new:22 holds the entry of \
         xterm-lokyr.\n"
    );
    let there = ended("me@there", "10");
    assert_eq!(there.status.code(), Some(0));
    assert_eq!(
        text(&there.stdout),
        "Installing Lokyr's terminal entry on me@there:22\nme@there:22 cannot compile the entry \
         and holds one already, kept as it is.\n"
    );
    let cannot = ended("me@old", "1");
    assert_eq!(cannot.status.code(), Some(1));
    assert_eq!(
        text(&cannot.stdout),
        "Installing Lokyr's terminal entry on me@old:22\n"
    );
    assert_eq!(
        text(&cannot.stderr),
        "Not installed: me@old:22 cannot take the entry, of no tic or no folder of yours to write \
         it in.\n"
    );
    {
        use lokyr_kernel::ssh::Kept;
        assert_eq!(
            lokyr_kernel::ssh::hosts(&hosts),
            [
                (Kept::Installed(number - 1), "me@build-3:22".to_owned()),
                (Kept::Installed(number), "me@new:22".to_owned()),
                (Kept::Installed(number), "me@there:22".to_owned()),
                (Kept::Failed, "me@old:22".to_owned()),
            ]
        );
    }
    // A host whose name holds control characters, as an ssh of the test's
    // prints it: shown without them, so that a name draws nothing.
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
        "Installing Lokyr's terminal entry on me@a[31mb:22\n"
    );
    assert_eq!(
        text(&shown.stderr),
        "Not installed: ssh did not connect to me@a[31mb:22.\n"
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

#[test]
fn a_wrong_command_line_tells_the_usage() {
    let home = directory("usage");
    for args in [
        &["+show-config", "--doc"][..],
        &["+validate-config", "a", "b"],
        &["+validate-config", "--help"],
        &["--version", "x"],
        &["+other"],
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
    fs::create_dir_all(home.join("lokyr")).unwrap();
    fs::write(
        home.join("lokyr/config.toml"),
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
