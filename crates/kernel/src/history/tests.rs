use std::fs;
use std::io::Write as _;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use super::shell::{Lines, Shells, parse};
use super::store::Store;
use super::*;

/// A state's folder of its own, under the system's temporary one.
fn state(name: &str) -> PathBuf {
    let state = std::env::temp_dir().join(format!("lokyr-history-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&state);
    fs::create_dir_all(&state).unwrap();
    state
}

/// A command of `line` that started in `folder` of this machine, `at`
/// seconds after 1970, of the id `at` too.
fn started(line: &str, folder: &str, at: u64) -> Started {
    Started {
        run: Run {
            pane: 1,
            command: at,
        },
        line: line.to_owned(),
        folder: Some(folder.to_owned()),
        machine: None,
        time: UNIX_EPOCH + Duration::from_secs(at),
    }
}

/// Runs `line` in `folder` in `store`, as [`started`] tells it, to its end
/// of `status`.
fn run(store: &mut Store, line: &str, folder: &str, at: u64, status: i32) {
    let started = started(line, folder, at);
    let run = started.run;
    store.started(started);
    store.ended(run, Some(status)).unwrap();
}

/// The place of a shell of this machine in `folder`, whose own history is
/// `shell`.
fn place(folder: &str, shell: Option<ShellFile>) -> Place {
    Place {
        machine: None,
        folder: Some(folder.to_owned()),
        shell,
    }
}

/// The lines that `store` finds of `start` in `folder`, beside `shell`'s.
fn found(store: &Store, folder: &str, start: &str, shell: Option<&Lines>) -> Vec<String> {
    lines(store.find(&place(folder, None), start, 100, shell))
}

fn lines(commands: Vec<PastCommand>) -> Vec<String> {
    commands.into_iter().map(|past| past.line).collect()
}

/// What `asked` finds, once it does.
fn answer(asked: &Asked) -> Vec<PastCommand> {
    let begun = Instant::now();
    loop {
        if let Some(commands) = asked.take() {
            return commands;
        }
        assert!(begun.elapsed() < Duration::from_secs(60), "no answer came");
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn the_folder_s_commands_come_first_then_the_others_then_the_shell_s() {
    let mut store = Store::load(None);
    run(&mut store, "git status", "/a", 1, 0);
    run(&mut store, "git fetch", "/a", 2, 0);
    run(&mut store, "git push", "/b", 3, 0);
    run(&mut store, "git fetch", "/b", 4, 0);
    run(&mut store, "ls", "/a", 5, 0);
    let shell = parse(b"git blame\ngit log\ngit push\nmake\n", ShellKind::Zsh);
    let of_a = store.find(&place("/a", None), "git ", 100, Some(&shell));
    let told: Vec<_> = of_a
        .iter()
        .map(|past| (past.line.as_str(), past.here, past.time))
        .collect();
    assert_eq!(
        told,
        [
            // Its last run in the folder, whatever ran elsewhere since.
            ("git fetch", true, Some(2)),
            ("git status", true, Some(1)),
            ("git push", false, Some(3)),
            ("git log", false, None),
            ("git blame", false, None),
        ]
    );
    assert_eq!(
        found(&store, "/b", "git ", None),
        ["git fetch", "git push", "git status"]
    );
    // The most that was asked for, at each place.
    for limit in 0..5 {
        let few = store.find(&place("/a", None), "git ", limit, Some(&shell));
        assert_eq!(few, of_a[..limit]);
    }
    // Each goes on after what was typed, and all do of nothing typed.
    assert_eq!(found(&store, "/a", "git status", None), [""; 0]);
    assert_eq!(found(&store, "/a", "", None)[0], "ls");
    assert_eq!(found(&store, "/a", "", None).len(), 4);
}

#[test]
fn a_command_that_failed_is_not_found_but_one_that_a_signal_ended_is() {
    let mut store = Store::load(None);
    run(&mut store, "make tset", "/a", 1, 2);
    run(&mut store, "make watch", "/a", 2, 130);
    run(&mut store, "make test", "/a", 3, 0);
    run(&mut store, "make test", "/a", 4, 1);
    // One of no end yet, nor of a status that its shell told.
    store.started(started("make serve", "/a", 5));
    store.started(started("make bench", "/a", 6));
    let bench = started("make bench", "/a", 6).run;
    store.ended(bench, None).unwrap();
    // The shell's own keeps one that failed each time, which its statuses
    // tell, and does not bring it back.
    let shell = parse(b"make tset\nmake test\nmake lint\n", ShellKind::Bash);
    assert_eq!(
        found(&store, "/a", "make ", Some(&shell)),
        [
            "make bench",
            "make serve",
            "make test",
            "make watch",
            "make lint"
        ]
    );
    // A pager quit before the end, a `kill`, a terminal that went.
    for (at, status) in [141, 143, 129].into_iter().enumerate() {
        let line = format!("git log -{status}");
        run(&mut store, &line, "/a", 10 + at as u64, status);
        assert_eq!(found(&store, "/a", "git log -1", None)[0], line);
    }
    run(&mut store, "git log -128", "/a", 20, 128);
    let of_12 = found(&store, "/a", "git log -12", None);
    assert_eq!(of_12, ["git log -129"]);
}

#[test]
fn a_host_s_commands_are_its_own() {
    let mut store = Store::load(None);
    let away = |ssh: &str, host: &str| Machine {
        ssh: Some(ssh.to_owned()),
        host: Some(host.to_owned()),
    };
    run(&mut store, "systemctl status", "/", 1, 0);
    for (at, line, machine) in [
        (2, "systemctl restart web", away("box", "box.local")),
        (3, "systemctl stop web", away("other", "other.local")),
        // Through the first to another.
        (4, "systemctl reload web", away("box", "inner")),
    ] {
        let started = Started {
            machine: Some(machine),
            ..started(line, "/", at)
        };
        store.started(started);
    }
    let of = |machine: Option<Machine>| {
        let place = Place {
            machine,
            ..place("/", None)
        };
        lines(store.find(&place, "systemctl ", 100, None))
    };
    assert_eq!(of(None), ["systemctl status"]);
    assert_eq!(
        of(Some(away("box", "box.local"))),
        ["systemctl restart web"]
    );
    assert_eq!(of(Some(away("box", "inner"))), ["systemctl reload web"]);
    assert_eq!(of(Some(away("box", "unknown"))), [""; 0]);
}

#[test]
fn the_commands_come_back_from_their_file_which_their_owner_alone_reads() {
    let state = state("file");
    let file = state.join("within").join(FILE);
    let mut store = Store::load(Some(file.clone()));
    assert_eq!(store.len(), 0);
    run(&mut store, "echo \"è\" \\ ", "/a b", 1, 0);
    run(&mut store, "false", "/a b", 2, 1);
    // One that runs is written once it ended, as its pane closes.
    store.started(started("npm run dev", "/a b", 3));
    assert_eq!(Store::load(Some(file.clone())).len(), 2);
    store.pane_closed(2).unwrap();
    assert_eq!(Store::load(Some(file.clone())).len(), 2);
    store.pane_closed(1).unwrap();
    // On a host too.
    store.started(Started {
        machine: Some(Machine {
            ssh: Some("box".to_owned()),
            host: None,
        }),
        ..started("uptime", "/", 4)
    });
    store.finish().unwrap();
    let again = Store::load(Some(file.clone()));
    assert_eq!(again.len(), 4);
    let all = again.find(&place("/a b", None), "", 100, None);
    assert_eq!(all, store.find(&place("/a b", None), "", 100, None));
    assert_eq!(lines(all), ["npm run dev", "echo \"è\" \\ "]);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&file), 0o600);
        // Of rights that others gave it, put right as it is read.
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
        Store::load(Some(file.clone()));
        assert_eq!(mode(&file), 0o600);
    }
    fs::remove_dir_all(state).unwrap();
}

#[test]
fn a_line_of_the_file_that_does_not_read_is_left_aside_alone() {
    let state = state("broken");
    let file = state.join(FILE);
    let text = concat!(
        "{\"line\":\"one\",\"time\":1,\"later\":{\"of\":[2]}}\n",
        "nothing of JSON\n",
        "\n",
        // Lines that are none to keep, whoever wrote them.
        "{\"line\":\" secret\",\"time\":2}\n",
        "{\"line\":\"a\\nb\",\"time\":3}\n",
        "{\"line\":\"a\\u001b[31m\",\"time\":4}\n",
        "{\"folder\":\"/a\",\"time\":5}\n",
        // A write that was cut short.
        "{\"line\":\"tw",
    );
    fs::write(&file, text).unwrap();
    let mut store = Store::load(Some(file.clone()));
    assert_eq!(found(&store, "/a", "", None), ["one"]);
    // What comes after it has a line of its own.
    run(&mut store, "three", "/a", 9, 0);
    let again = Store::load(Some(file));
    assert_eq!(found(&again, "/a", "", None), ["three", "one"]);
    fs::remove_dir_all(state).unwrap();
}

#[test]
fn the_file_and_the_memory_keep_the_last_of_the_most_commands() {
    let state = state("most");
    let file = state.join(FILE);
    let mut store = Store::load(Some(file.clone()));
    let most = u64::try_from(MOST_COMMANDS).unwrap();
    // As the file would be after many runs, written at once.
    let mut text = Vec::new();
    for at in 0..most * 2 {
        writeln!(
            text,
            "{{\"line\":\"run {at}\",\"folder\":\"/a\",\"status\":0,\"time\":{at}}}"
        )
        .unwrap();
    }
    fs::write(&file, &text).unwrap();
    let mut read = Store::load(Some(file.clone()));
    assert_eq!(read.len(), MOST_COMMANDS);
    let last = read.find(&place("/a", None), "run ", 1, None);
    assert_eq!(last[0].line, format!("run {}", most * 2 - 1));
    assert_eq!(found(&read, "/a", &format!("run {most}"), None), [""; 0]);
    let first = format!("run {}", most - 1);
    assert_eq!(found(&read, "/a", &first[..first.len() - 1], None), [""; 0]);
    // In memory, the oldest goes as one comes; and a line run again and
    // again takes the place of its last, in the file too, which is written
    // anew now and then.
    for at in 0..1100 {
        run(&mut read, "again", "/a", most * 2 + at, 0);
    }
    assert_eq!(read.len(), MOST_COMMANDS - 1);
    let written = fs::read_to_string(&file).unwrap();
    assert!(written.lines().count() < MOST_COMMANDS * 2);
    assert!(written.contains("\"again\""));
    // Of long lines, their bytes bound them.
    let long = "x".repeat(MOST_LINE - 8);
    for at in 0..4500_u64 {
        store.started(started(&format!("{long}{at:08}"), "/a", at));
    }
    assert!(store.len() < 4500 && store.len() * MOST_LINE <= super::store::MOST_KEPT);
    fs::remove_dir_all(state).unwrap();
}

#[test]
fn a_command_that_is_forgotten_stays_out_until_it_is_run_again() {
    let state = state("forgotten");
    let file = state.join(FILE);
    let shell = parse(b"login --token abc\nls\n", ShellKind::Zsh);
    let mut store = Store::load(Some(file.clone()));
    run(&mut store, "login --token abc", "/a", 1, 0);
    run(&mut store, "login --token abc", "/b", 2, 0);
    run(&mut store, "login --user me", "/a", 3, 0);
    store.forget("login --token abc").unwrap();
    // Its text is nowhere in the file, which its digest leaves it out by.
    let written = fs::read_to_string(&file).unwrap();
    assert!(!written.contains("abc") && written.contains("--user me"));
    for store in [&store, &Store::load(Some(file.clone()))] {
        assert_eq!(
            found(store, "/a", "", Some(&shell)),
            ["login --user me", "ls"]
        );
    }
    // Forgotten of the shell's own alone, and while it runs.
    store.forget("ls").unwrap();
    store.started(started("ls -l", "/a", 4));
    store.forget("ls -l").unwrap();
    store.ended(started("ls -l", "/a", 4).run, Some(0)).unwrap();
    assert_eq!(found(&store, "/a", "l", Some(&shell)), ["login --user me"]);
    // Run again, on this machine.
    let mut away = started("ls", "/a", 5);
    away.machine = Some(Machine::default());
    store.started(away);
    store.finish().unwrap();
    assert_eq!(found(&store, "/a", "ls", Some(&shell)), [""; 0]);
    run(&mut store, "ls", "/a", 6, 0);
    for store in [&store, &Store::load(Some(file.clone()))] {
        assert_eq!(found(store, "/a", "l", None), ["ls", "login --user me"]);
    }
    fs::remove_dir_all(state).unwrap();
}

#[test]
fn the_history_is_cleared_whole_and_its_file_with_it() {
    let state = state("cleared");
    let file = state.join(FILE);
    let mut store = Store::load(Some(file.clone()));
    // None there yet.
    store.clear().unwrap();
    run(&mut store, "one", "/a", 1, 0);
    store.started(started("two", "/a", 2));
    store.clear().unwrap();
    assert!(!file.exists());
    store.ended(started("two", "/a", 2).run, Some(0)).unwrap();
    assert!(!file.exists());
    assert_eq!(store.len(), 0);
    // What was forgotten stays so.
    run(&mut store, "three", "/a", 3, 0);
    store.forget("ls").unwrap();
    store.clear().unwrap();
    let shell = parse(b"ls\nthree\n", ShellKind::Zsh);
    let again = Store::load(Some(file));
    assert_eq!(found(&again, "/a", "", Some(&shell)), ["three"]);
    fs::remove_dir_all(state).unwrap();
}

#[test]
fn a_file_written_anew_keeps_what_another_copy_of_the_app_added() {
    let state = state("two");
    let file = state.join(FILE);
    let mut one = Store::load(Some(file.clone()));
    let mut other = Store::load(Some(file.clone()));
    run(&mut one, "of one", "/a", 1, 0);
    run(&mut other, "of the other", "/a", 2, 0);
    one.started(started("still runs", "/a", 3));
    one.forget("something").unwrap();
    assert_eq!(
        found(&one, "/a", "", None),
        ["still runs", "of the other", "of one"]
    );
    one.finish().unwrap();
    assert_eq!(Store::load(Some(file)).len(), 3);
    fs::remove_dir_all(state).unwrap();
}

#[test]
fn zsh_s_history_is_read_of_its_times_and_of_its_own_bytes() {
    // As zsh writes them: `è` is 0xC3 0xA8 and `à` is 0xC3 0xA0, whose last
    // bytes zsh does not mark, but `’`, 0xE2 0x80 0x99, has 0x99 marked, and
    // so has 0x83 itself, of `フ`, 0xE3 0x83 0x95, with the 0x95 after it.
    let mut file = b": 1700000000:0;echo \xc3\xa8 \xc3\x83\x80\n".to_vec();
    file.extend(b": 1700000001:12;echo \xe2\x80\x83\xb9s\n");
    file.extend(b"plain one  \n");
    file.extend(b": 1700000002:0;for x in 1 2; do\\\necho $x\\\ndone\n");
    file.extend(b": 1700000003:0;echo a\\\\ \n");
    file.extend(b": not a time;true\n");
    // Of a history of no times, of a command that starts with `:`.
    file.extend(b"\\: > file\n");
    file.extend(b"\\ls\n");
    file.extend(b": 1700000004:0; a secret\n");
    file.extend(b": 1700000005:0;a\ttab\n");
    file.extend(b"\xff\xfe\n");
    file.extend(b": 1700000006:0;echo \xe3\x83\xa3\x83\xb5\n");
    let lines = parse(&file, ShellKind::Zsh);
    let mut read: Vec<&str> = lines.latest().collect();
    read.reverse();
    assert_eq!(
        read,
        [
            "echo è à",
            "echo ’s",
            "plain one",
            "echo a\\\\ ",
            ": not a time;true",
            ": > file",
            "\\ls",
            "echo フ",
        ]
    );
}

#[test]
fn bash_s_history_is_read_of_its_times_or_of_none() {
    let read = |file: &[u8]| {
        let lines = parse(file, ShellKind::Bash);
        let mut read: Vec<String> = lines.latest().map(str::to_owned).collect();
        read.reverse();
        read
    };
    assert_eq!(
        read(b"ls -l\n#a comment\n make secret\necho \xc3\xa8\n"),
        ["ls -l", "#a comment", "echo è"]
    );
    // One of several lines, of its time, is none.
    assert_eq!(
        read(b"before\n#1700000000\nls\n#1700000001\nfor x in 1; do\necho $x\ndone\n#17\npwd\n"),
        ["before", "ls", "pwd"]
    );
    assert_eq!(read(b""), [""; 0]);
}

#[test]
fn a_shell_s_file_is_read_again_as_it_changes_and_only_a_file_is() {
    let state = state("shells");
    let path = state.join("history");
    let file = ShellFile {
        path: path.clone(),
        kind: ShellKind::Zsh,
    };
    let mut shells = Shells::default();
    assert_eq!(shells.lines(&file), None);
    fs::write(&path, "one\n").unwrap();
    let read = |shells: &mut Shells, file: &ShellFile| {
        shells
            .lines(file)
            .map(|lines| lines.latest().map(str::to_owned).collect::<Vec<_>>())
    };
    assert_eq!(read(&mut shells, &file).unwrap(), ["one"]);
    fs::write(&path, "one\ntwo\n").unwrap();
    assert_eq!(read(&mut shells, &file).unwrap(), ["two", "one"]);
    // A folder, a path of none, and a pipe, which would wait for its other
    // end.
    for path in [state.clone(), PathBuf::from("history")] {
        let file = ShellFile {
            path,
            ..file.clone()
        };
        assert_eq!(read(&mut shells, &file), None);
    }
    #[cfg(unix)]
    {
        let pipe = state.join("pipe");
        let made = std::process::Command::new("mkfifo").arg(&pipe).status();
        assert!(made.unwrap().success());
        let pipe = ShellFile {
            path: pipe,
            ..file.clone()
        };
        assert_eq!(read(&mut shells, &pipe), None);
        // Through a link, and none that leads to itself.
        let link = state.join("link");
        std::os::unix::fs::symlink("history", &link).unwrap();
        let of = |path: PathBuf| ShellFile {
            path,
            ..file.clone()
        };
        assert_eq!(read(&mut shells, &of(link)).unwrap(), ["two", "one"]);
        let round = state.join("round");
        std::os::unix::fs::symlink("round", &round).unwrap();
        assert_eq!(read(&mut shells, &of(round)), None);
    }
    // The last of a long one, from its first whole line.
    let mut long = "x".repeat(100);
    long.push('\n');
    let most = usize::try_from(super::shell::MOST_READ).unwrap();
    let mut text = long.repeat(most / long.len() + 10);
    text.push_str("last\n");
    fs::write(&path, &text).unwrap();
    let all = read(&mut shells, &file).unwrap();
    assert_eq!(all[0], "last");
    assert!(all[1..].iter().all(|line| line.len() == 100));
    fs::remove_dir_all(state).unwrap();
}

#[test]
fn a_thread_of_its_own_answers_and_writes() {
    let state = state("thread");
    let shell = state.join("shell");
    fs::write(&shell, "echo of the shell\n").unwrap();
    let shell = Some(ShellFile {
        path: shell,
        kind: ShellKind::Bash,
    });
    let mut history = History::new(Some(&state));
    let woken = Arc::new(AtomicBool::new(false));
    let wakes = Arc::clone(&woken);
    history.set_wake(move || wakes.store(true, Ordering::Release));
    // None of its jobs starts it before the first command or ask.
    let first = started("echo one", "/a", 1);
    history.ended(first.run, Some(0));
    history.pane_closed(1);
    history.finish(Duration::from_secs(60));
    assert!(!history.runs());
    // A line that is none to keep neither.
    history.started(started(" echo secret", "/a", 1));
    assert!(!history.runs());
    let run = first.run;
    history.started(first);
    let asked = history.ask(Some(place("/a", shell.clone())), "echo ", 10);
    assert_eq!(lines(answer(&asked)), ["echo one", "echo of the shell"]);
    // The wake follows the answer.
    let begun = Instant::now();
    while !woken.load(Ordering::Acquire) {
        assert!(begun.elapsed() < Duration::from_secs(60), "no wake came");
        std::thread::sleep(Duration::from_millis(1));
    }
    history.ended(run, Some(0));
    history.started(started("echo two", "/a", 2));
    history.finish(Duration::from_secs(60));
    let again = History::new(Some(&state));
    let asked = again.ask(Some(place("/a", None)), "echo ", 10);
    assert_eq!(lines(answer(&asked)), ["echo two", "echo one"]);
    // A host's asks read no shell's file of this machine.
    let away = Place {
        machine: Some(Machine::default()),
        ..place("/a", shell)
    };
    assert_eq!(answer(&again.ask(Some(away), "", 10)), []);
    again.forget("echo two");
    let asked = again.ask(Some(place("/a", None)), "echo ", 10);
    assert_eq!(lines(answer(&asked)), ["echo one"]);
    again.clear();
    assert_eq!(answer(&again.ask(Some(place("/a", None)), "", 10)), []);
    assert_eq!(again.take_fault(), None);
    fs::remove_dir_all(state).unwrap();
}

#[test]
fn a_file_that_cannot_be_written_is_told_once_and_the_memory_goes_on() {
    let state = state("fault");
    // A folder in the file's place.
    fs::create_dir(state.join(FILE)).unwrap();
    let history = History::new(Some(&state));
    // Waits for every job before it.
    let settled = || history.finish(Duration::from_secs(60));
    let ran = |line: &str, at: u64| {
        let one = started(line, "/a", at);
        let run = one.run;
        history.started(one);
        history.ended(run, Some(0));
        settled();
    };
    ran("echo one", 1);
    let asked = history.ask(Some(place("/a", None)), "echo ", 10);
    assert_eq!(lines(answer(&asked)), ["echo one"]);
    assert!(history.take_fault().is_some());
    assert_eq!(history.take_fault(), None);
    // The next commands tell it no more, but for what the user forgets.
    ran("echo two", 2);
    assert_eq!(history.take_fault(), None);
    history.forget("echo one");
    settled();
    assert!(history.take_fault().is_some());
    history.clear();
    settled();
    assert!(history.take_fault().is_some());
    fs::remove_dir_all(state).unwrap();
}

#[test]
fn an_ask_that_is_taken_back_has_no_answer() {
    let history = History::new(None);
    history.started(started("echo one", "/a", 1));
    let asks: Vec<Asked> = (0..100)
        .map(|_| history.ask(Some(place("/a", None)), "echo ", 10))
        .collect();
    drop(asks);
    // Of no place, as of a pane that shows no prompt, no commands.
    assert_eq!(answer(&history.ask(None, "", 10)), []);
    let last = history.ask(Some(place("/a", None)), "echo ", 10);
    assert_eq!(lines(answer(&last)), ["echo one"]);
}

/// The times of a full history, of [`MOST_COMMANDS`] commands in 200
/// folders and a shell's file of as many lines: `just bench-history`.
#[test]
#[ignore = "a measure"]
fn the_history_of_10k_commands_reads_and_is_looked_through() {
    let state = state("bench");
    let file = state.join(FILE);
    let most = u32::try_from(MOST_COMMANDS).unwrap();
    let mut text = String::new();
    let mut zsh = String::new();
    for at in 0..most {
        let folder = format!("/Users/me/projects/service-{}/src", at % 200);
        let line = format!("cargo test --package crate-{at} --lib -- module::tests::case_{at}");
        text.push_str(&format!(
            "{{\"line\":\"{line}\",\"folder\":\"{folder}\",\"status\":0,\"time\":{at}}}\n"
        ));
        zsh.push_str(&format!(
            ": {at}:0;git commit -m 'change number {at} of the shell'\n"
        ));
    }
    fs::write(&file, text).unwrap();
    let shell = state.join("zsh_history");
    fs::write(&shell, zsh).unwrap();
    let shell = ShellFile {
        path: shell,
        kind: ShellKind::Zsh,
    };
    let median = |of: &mut dyn FnMut()| {
        let mut times: Vec<Duration> = (0..5)
            .map(|_| {
                let begun = Instant::now();
                of();
                begun.elapsed()
            })
            .collect();
        times.sort();
        times[2]
    };
    let own = median(&mut || assert_eq!(Store::load(Some(file.clone())).len(), MOST_COMMANDS));
    let read = median(&mut || {
        assert!(Shells::default().lines(&shell).is_some());
    });
    let store = Store::load(Some(file.clone()));
    let mut shells = Shells::default();
    shells.lines(&shell);
    let place = place("/Users/me/projects/service-7/src", None);
    let mut look = |start: &str, limit: usize, found: usize| {
        median(&mut || {
            let commands = store.find(&place, start, limit, shells.lines(&shell));
            assert_eq!(commands.len(), found);
        })
    };
    let first = look("cargo t", 1, 1);
    let list = look("cargo t", MOST_PAST_COMMANDS, MOST_PAST_COMMANDS);
    let none = look("nothing starts so", 1, 0);
    println!(
        "the history's file read in {own:?}, the shell's in {read:?}; a suggestion found in \
         {first:?}, a list of {MOST_PAST_COMMANDS} in {list:?}, and none in {none:?}"
    );
    fs::remove_dir_all(state).unwrap();
}
