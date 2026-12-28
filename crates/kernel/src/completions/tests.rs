use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::process::Command;
use std::sync::Barrier;

use super::word::at_end;
use super::*;

const HOME: &str = "/Users/me";

/// A folder of its own, under the system's temporary one, by its real path.
fn folder(name: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("lokyr-completions-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder.canonicalize().unwrap()
}

/// Makes the files `names` in `folder`, a folder of each that ends with a
/// `/`.
fn fill(folder: &Path, names: &[&str]) {
    for name in names {
        let path = folder.join(name);
        if name.ends_with('/') {
            fs::create_dir_all(path).unwrap();
        } else {
            fs::write(path, "").unwrap();
        }
    }
}

/// A place in `folder` of a zsh, whose line is `line`.
fn place(folder: &Path, line: &str) -> Place {
    Place {
        line: line.to_owned(),
        folder: Some(folder.to_owned()),
        shell: Some("zsh".to_owned()),
        ..Place::default()
    }
}

/// A look of no bound that a test meets.
fn look() -> Look<'static> {
    Look {
        volumes: Volumes::now(),
        home: Some(Path::new(HOME)),
        limit: 100,
        entries: MOST_ENTRIES,
        until: Instant::now() + Duration::from_secs(60),
        cancelled: &|| false,
        complete: true,
    }
}

/// What `look` finds for `line` in `folder`: the names, and what each types
/// after `-` for each character erased.
fn found(mut look: Look<'_>, folder: &Path, line: &str) -> Vec<(String, String)> {
    let found = look.at(place(folder, line), &mut Programs::default());
    assert_eq!(found.line, line);
    found
        .completions
        .into_iter()
        .map(|found| (found.name, "-".repeat(found.erase) + &found.insert))
        .collect()
}

/// What each name types for `line` in `folder`, alone.
fn typed(folder: &Path, line: &str) -> Vec<String> {
    let found = found(look(), folder, line);
    found.into_iter().map(|(_, typed)| typed).collect()
}

#[test]
fn the_word_at_the_end_is_read_as_a_shell_reads_it() {
    // Each line, whether its word is a command's name, whether folders
    // alone complete it, and the folders and the name of its path; none of
    // one that cannot be told.
    let command = |folder, name| (true, false, Some((folder, name)));
    let parameter = |folder, name| (false, false, Some((folder, name)));
    let folders = |folder, name| (false, true, Some((folder, name)));
    let unknown = (false, false, None);
    let lines = [
        ("", command("", "")),
        ("gi", command("", "gi")),
        ("  gi", command("", "gi")),
        ("./run", command("./", "run")),
        ("cat ", parameter("", "")),
        ("cat no", parameter("", "no")),
        ("cat a.txt src/no", parameter("src/", "no")),
        ("cat /etc/ho", parameter("/etc/", "ho")),
        ("cd ", folders("", "")),
        ("cd src/", folders("src/", "")),
        ("pushd ../a", folders("../", "a")),
        ("sudo -E cd a", folders("", "a")),
        // The home.
        ("cat ~/no", parameter("/Users/me/", "no")),
        ("cat $HOME/no", parameter("/Users/me/", "no")),
        ("cat \"$HOME/no", parameter("/Users/me/", "no")),
        ("cat \"~/no", parameter("~/", "no")),
        ("cat \\~/no", parameter("~/", "no")),
        ("cat a~/no", parameter("a~/", "no")),
        ("cat ~", unknown),
        ("cat ~root/no", unknown),
        ("cat $HOME", unknown),
        // Quotes and escapes, the space of each within the word.
        ("cat my\\ fi", parameter("", "my fi")),
        ("cat \"my fi", parameter("", "my fi")),
        ("cat 'my fi", parameter("", "my fi")),
        ("cat 'my 'fi\"x y\"/a", parameter("my fix y/", "a")),
        ("cat 'it'\\''s", parameter("", "it's")),
        ("cat \"a\\\"b\\$c\\d", parameter("", "a\"b$c\\d")),
        ("cat 'a\\", parameter("", "a\\")),
        ("cat 'a b' c", parameter("", "c")),
        ("cat a\\", unknown),
        ("cat \"a\\", unknown),
        ("cat \"a\\!b", unknown),
        ("cat a\\!b", parameter("", "a!b")),
        // What a look at the line cannot tell.
        ("cat $no", unknown),
        ("cat a$no/b", unknown),
        ("cat ${no", unknown),
        ("cat ${no}b", unknown),
        ("cat $", unknown),
        ("cat *.t", unknown),
        ("cat {a,b", unknown),
        ("cat $(ls)b", unknown),
        ("cat `ls`b", unknown),
        ("cat $'a\\'b", unknown),
        ("cat $'a\\'b'", unknown),
        // The next words are told still.
        ("cat $no/b $'a b' *.t c", parameter("", "c")),
        ("cat $(ls a) `ls b` c", parameter("", "c")),
        ("cat \"$(ls \"a b\")\" c", parameter("", "c")),
        // The commands of a list, and within another.
        ("make; gi", command("", "gi")),
        ("make &&gi", command("", "gi")),
        ("make | gi", command("", "gi")),
        ("make & gi", command("", "gi")),
        ("(gi", command("", "gi")),
        ("(cd a; ls) | gi", command("", "gi")),
        ("cat $(gi", command("", "gi")),
        ("cat \"$(gi", command("", "gi")),
        ("cat \"$(cat no", parameter("", "no")),
        ("cat `gi", command("", "gi")),
        ("cat <(gi", command("", "gi")),
        ("cat <(ls) no", parameter("", "no")),
        ("if ! gi", command("", "gi")),
        ("while true; do gi", command("", "gi")),
        ("{ gi", command("", "gi")),
        ("sudo gi", command("", "gi")),
        ("sudo -E gi", command("", "gi")),
        ("env A=b gi", command("", "gi")),
        ("A=b C='d e' gi", command("", "gi")),
        ("cd a; cat b", parameter("", "b")),
        // A quoted word is none of the shell's own.
        ("'if' gi", parameter("", "gi")),
        // Redirections, whose file is no command nor a folder.
        ("cat <no", parameter("", "no")),
        ("make >no", parameter("", "no")),
        ("make 2> no", parameter("", "no")),
        ("make &>no", parameter("", "no")),
        ("make >|no", parameter("", "no")),
        ("make 2>&1 no", parameter("", "no")),
        (">no gi", command("", "gi")),
        ("2>no gi", command("", "gi")),
        ("cd >no", parameter("", "no")),
        ("make >&2 | gi", command("", "gi")),
        // Values.
        ("A=no", parameter("", "no")),
        ("A=~/no", parameter("/Users/me/", "no")),
        ("export A=~/no", parameter("/Users/me/", "no")),
        ("cc --out=src/no", parameter("src/", "no")),
        ("a=(b c", parameter("", "c")),
        ("cc --out=~/no", unknown),
    ];
    for (line, (command, folders, path)) in lines {
        let word = at_end(line, Some(HOME));
        let read = word.text.as_ref().map(|text| {
            let typed = text.paths().next().unwrap();
            (typed.folder(), typed.name())
        });
        let path = path.map(|(folder, name): (&str, &str)| (folder.to_owned(), name.to_owned()));
        assert_eq!(read, path, "{line}");
        if word.text.is_some() {
            assert_eq!((word.command, word.folders), (command, folders), "{line}");
        }
    }
    // Of no home, `~` is of nothing known.
    assert_eq!(at_end("cat ~/no", None).text, None);
    // `=` in a parameter that is no option: the whole, then its value.
    let word = at_end("dd if=src/no", Some(HOME));
    let paths = word.text.unwrap();
    let paths: Vec<_> = paths.paths().map(|typed| typed.folder()).collect();
    assert_eq!(paths, ["if=src/", "src/"]);
    // A line of thousands within each other is of nothing known, and breaks
    // nothing.
    assert_eq!(at_end(&"$(".repeat(5000), None).text, None);
    assert_eq!(at_end(&"`(\"".repeat(5000), None).text, None);
}

#[test]
fn a_line_of_any_characters_is_read_without_a_fault() {
    use proptest::prelude::*;
    let characters = "[ab~/='\"\\\\$`(){}<>;&|!*?#è0-9 -]{0,40}";
    proptest!(|(line in characters)| {
        let word = at_end(&line, Some(HOME));
        for typed in word.text.iter().flat_map(super::word::Text::paths) {
            if let Some((erase, insert)) = typed.completed(&line, "Ab è'x", End::Name) {
                prop_assert!(erase <= line.chars().count());
                prop_assert!(!insert.chars().any(char::is_control));
            }
        }
    });
}

/// Names that a shell reads otherwise than they are, unless they are
/// quoted.
const HARD: [&str; 27] = [
    "plain",
    "a b",
    " two  spaces ",
    "it's",
    "a\"b",
    "a\\b",
    "a$HOME",
    "a`b`",
    "a&b;c|d",
    "a<b>c",
    "a(b)c",
    "a*b?c",
    "a[b]c",
    "a{b,c}d",
    "a!b!!",
    "#a#b",
    "a^b",
    "~",
    "~a~",
    "=ls=",
    "-rf",
    "a\nb\n\nc",
    "a\tb\u{1b}[31mc\r",
    "a\u{85}b\u{202e}c\u{200b}",
    "è à ü",
    "名前 👩\u{200d}💻",
    "'\"\n'",
];

/// The shells there are here, each of what runs a script of it: macOS's
/// own bash, 3.2, another, and zsh, of its patterns' most characters.
fn shells() -> Vec<Command> {
    let there = |program: &str| Command::new(program).arg("-c").arg(":").status().is_ok();
    let mut shells = Vec::new();
    for bash in ["/bin/bash", "bash"] {
        if there(bash) {
            shells.push(Command::new(bash));
        }
    }
    if there("zsh") {
        let mut zsh = Command::new("zsh");
        zsh.args(["-f", "-o", "extendedglob"]);
        shells.push(zsh);
    }
    shells
}

#[test]
fn a_name_is_typed_as_zsh_and_bash_read_it_whatever_the_quote_open() {
    // Each name after nothing typed, after its first character, and of the
    // quotes open, each a word of one script.
    let mut script = String::from("printf '%s\\0'");
    let mut names = Vec::new();
    for name in HARD {
        for open in ["", "'", "\"", "x/", "'x y/'", "\"x/"] {
            let line = format!("cat {open}");
            let word = at_end(&line, Some(HOME)).text.unwrap();
            let typed = word.paths().next().unwrap();
            let (erase, insert) = typed.completed(&line, name, End::Name).unwrap();
            assert_eq!(erase, 0);
            assert!(
                !insert.chars().any(|c| c.is_control() || is_hidden(c)),
                "{insert:?}"
            );
            script.push_str(&format!(" {open}{insert}"));
            let folder = typed.folder();
            let own = if folder.is_empty() && name.starts_with('-') {
                "./"
            } else {
                ""
            };
            names.push(format!("{folder}{own}{name}"));
        }
    }
    let shells = shells();
    assert!(!shells.is_empty(), "no shell");
    for mut shell in shells {
        let output = shell
            .args(["-c", &script])
            .env("LC_ALL", "en_US.UTF-8")
            .output()
            .unwrap();
        let read = String::from_utf8(output.stdout).unwrap();
        let read: Vec<&str> = read.split_terminator('\0').collect();
        assert_eq!(read, names, "{shell:?}");
    }
}

#[test]
fn a_word_goes_on_from_what_was_typed_and_one_of_another_case_is_typed_again() {
    let completed = |line: &str, name: &str| {
        let text = at_end(line, Some(HOME)).text.unwrap();
        let typed = text.paths().next().unwrap();
        typed
            .completed(line, name, End::Folder)
            .map(|(erase, insert)| "-".repeat(erase) + &insert)
    };
    let some = |typed: &str| Some(typed.to_owned());
    assert_eq!(completed("cd Do", "Documents"), some("cuments/"));
    assert_eq!(completed("cd my\\ f", "my folder"), some("older/"));
    assert_eq!(completed("cd \"my f", "my folder x"), some("older x/"));
    assert_eq!(completed("cd my", "my folder"), some("\\ folder/"));
    // Small letters are of either case, and the others of their own.
    assert_eq!(completed("cd do", "Documents"), some("--Documents/"));
    assert_eq!(completed("cd src/doc", "DOCS"), some("---DOCS/"));
    assert_eq!(completed("cd DO", "Documents"), None);
    // As far as the quotes and the escapes typed, and no farther than where
    // they differ.
    assert_eq!(completed("cd my\\ f", "my Folder"), some("-Folder/"));
    assert_eq!(
        completed("cd m\"y f", "My folder"),
        some("-----My\\ folder/")
    );
    assert_eq!(completed("cd \"my", "My folder"), some("--My folder/"));
    // A `!`, which searches the history of a shell at its prompt alone,
    // goes out of the double quotes.
    assert_eq!(completed("cd a", "a!b"), some("\\!b/"));
    assert_eq!(completed("cd 'a", "a!b"), some("!b/"));
    assert_eq!(completed("cd \"a", "a!b"), some("\"\\!\"b/"));
    // Past ASCII, a shell may erase otherwise.
    assert_eq!(completed("cd è", "è vero"), some("\\ vero/"));
    assert_eq!(completed("cd aè", "Aè vero"), None);
    assert_eq!(completed("cd xy", "x"), None);
    assert_eq!(completed("cd x", "x"), some("/"));
}

#[test]
fn a_path_is_completed_with_the_files_and_the_folders_that_it_names() {
    let root = folder("files");
    fill(
        &root,
        &[
            "notes.txt",
            "Notes old.txt",
            "src/main.rs/",
            "src/my file",
            "Sources/",
            ".hidden",
            ".config/",
            "a=b.txt",
        ],
    );
    symlink("src", root.join("sr-link")).unwrap();
    symlink("nowhere", root.join("snapped")).unwrap();
    // In their names' order whatever their case, those as typed first, of
    // no hidden one until a `.` is typed.
    assert_eq!(
        found(look(), &root, "cat "),
        [
            ("a=b.txt", "a=b.txt"),
            ("Notes old.txt", "Notes\\ old.txt"),
            ("notes.txt", "notes.txt"),
            ("snapped", "snapped"),
            ("Sources", "Sources/"),
            ("sr-link", "sr-link/"),
            ("src", "src/"),
        ]
        .map(|(name, typed)| (name.to_owned(), typed.to_owned()))
    );
    assert_eq!(
        typed(&root, "cat no"),
        ["tes.txt", "--Notes\\ old.txt"],
        "as typed first"
    );
    assert_eq!(typed(&root, "cat ."), ["config/", "hidden"]);
    assert_eq!(typed(&root, "cat src/m"), ["ain.rs/", "y\\ file"]);
    assert_eq!(typed(&root, "cat 'src/my f"), ["ile'"]);
    assert_eq!(
        typed(&root, "cat src/../no"),
        ["tes.txt", "--Notes\\ old.txt"]
    );
    let whole = format!("cat {}/not", root.display());
    assert_eq!(typed(&root, &whole), ["es.txt", "---Notes\\ old.txt"]);
    // Folders alone after `cd`, a link to one too.
    assert_eq!(typed(&root, "cd s"), ["r-link/", "rc/", "-Sources/"]);
    assert_eq!(typed(&root, "cd no"), [""; 0]);
    // A value's path, where the whole names none.
    assert_eq!(typed(&root, "dd if=src/my"), ["\\ file"]);
    assert_eq!(typed(&root, "cat a="), ["b.txt"]);
    // None of an option, of a folder that is not there, nor of a whole name.
    for none in ["ls -", "cat missing/", "cat notes.txt", "cat zz", "cat $x"] {
        assert_eq!(typed(&root, none), [""; 0], "{none}");
    }
    // Of the home.
    let home = Look {
        home: Some(&root),
        ..look()
    };
    let found = found(home, Path::new("/"), "cat ~/note");
    assert_eq!(
        found,
        [("notes.txt".to_owned(), "s.txt".to_owned())]
            .into_iter()
            .chain([("Notes old.txt".to_owned(), "----Notes\\ old.txt".to_owned())])
            .collect::<Vec<_>>()
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_name_that_hides_or_runs_something_shows_its_codes_and_types_them() {
    let root = folder("codes");
    fill(&root, &["a\nrm -rf x", "b\u{202e}txt.exe", "-rf"]);
    assert_eq!(
        found(look(), &root, "cat "),
        [
            ("-rf", "./-rf"),
            ("a\\nrm -rf x", "a$'\\n'rm\\ -rf\\ x"),
            ("b\\u{202e}txt.exe", "b$'\\342\\200\\256'txt.exe"),
        ]
        .map(|(name, typed)| (name.to_owned(), typed.to_owned()))
    );
    // A `-` typed is an option's, whatever file starts with one, but after
    // its folder.
    assert_eq!(typed(&root, "cat -r"), [""; 0]);
    assert_eq!(typed(&root, "cat ./-r"), ["f"]);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_shell_s_folder_is_the_system_s_and_its_parent_the_path_s_after_cd() {
    let root = folder("logical");
    fill(&root, &["real/inside/", "real/beside/", "links/other/"]);
    symlink("../real/inside", root.join("links/here")).unwrap();
    let told = root.join("links/here");
    let names = |line: &str, told: &Path, folder: Option<PathBuf>| {
        let place = Place {
            told: Some(told.to_owned()),
            folder,
            ..place(&root, line)
        };
        let found = look().at(place, &mut Programs::default());
        let names = found.completions.into_iter().map(|found| found.name);
        names.collect::<Vec<_>>()
    };
    let inside = Some(root.join("real/inside"));
    assert_eq!(names("cd ../", &told, inside.clone()), ["here", "other"]);
    assert_eq!(names("ls ../", &told, inside.clone()), ["beside", "inside"]);
    // One told that is another than the system's is not where the shell is;
    // of none of the system's, as of tmux's pane, it is.
    assert_eq!(
        names("ls ../", &root.join("links/other"), inside),
        ["beside", "inside"]
    );
    assert_eq!(
        names("ls ../", &root.join("links/other"), None),
        ["here", "other"]
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_look_ends_at_its_bounds_and_leaves_a_volume_that_waits_alone() {
    let root = folder("bounds");
    fill(&root, &["a1", "a2", "a3", "b/", "share/", "share/inside"]);
    symlink("share", root.join("link")).unwrap();
    let count = |mut look: Look<'_>, line: &str| {
        let found = look.at(place(&root, line), &mut Programs::default());
        (found.completions.len(), found.complete)
    };
    assert_eq!(count(look(), "cat a"), (3, true));
    let few = Look { limit: 2, ..look() };
    assert_eq!(count(few, "cat a"), (2, false));
    let exactly = Look { limit: 3, ..look() };
    assert_eq!(count(exactly, "cat a"), (3, true));
    let (read, complete) = count(
        Look {
            entries: 2,
            ..look()
        },
        "cat ",
    );
    assert!(read <= 2 && !complete);
    let late = Look {
        until: Instant::now(),
        ..look()
    };
    assert_eq!(count(late, "cat a"), (0, false));
    let unwanted = Look {
        cancelled: &|| true,
        ..look()
    };
    assert_eq!(count(unwanted, "cat a"), (0, false));
    // The volume's own name is its folder's, and what it holds is not
    // looked at, nor through a link.
    let waits = || Look {
        volumes: Volumes::now().and_waiting(root.join("share")),
        ..look()
    };
    assert_eq!(count(look(), "cat link/"), (1, true));
    for none in ["cat share/", "cat link/", "cat share/../a"] {
        assert_eq!(count(waits(), none).0, 0, "{none}");
    }
    let of = |line: &str| found(waits(), &root, line).pop().map(|(_, typed)| typed);
    assert_eq!(of("cat sh").as_deref(), Some("are/"));
    assert_eq!(of("cat li").as_deref(), Some("nk"));
    assert_eq!(of("cd li").as_deref(), Some("nk/"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_command_s_name_is_completed_with_the_programs_of_the_path_and_the_shell_s_own() {
    let root = folder("programs");
    fill(&root, &["one/", "two/", "here/gifts/", "here/gin"]);
    let program = |path: &str| {
        let path = root.join(path);
        fs::write(&path, "").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    };
    for path in ["one/git", "one/gist", "two/git", "two/Git-LFS", "here/give"] {
        program(path);
    }
    fill(&root, &["one/give", "one/gild/"]);
    let at = |line: &str, shell: &str| Place {
        path: Some(format!(
            "{0}/one:relative::{0}/two:{0}/missing",
            root.display()
        )),
        shell: Some(shell.to_owned()),
        ..place(&root.join("here"), line)
    };
    let mut programs = Programs::default();
    let mut names = |line: &str, shell: &str| {
        let found = look().at(at(line, shell), &mut programs);
        assert!(found.complete);
        let names = found.completions.into_iter();
        let names = names.map(|found| {
            let kind = found.kind;
            (kind, found.name)
        });
        (found.command, names.collect::<Vec<_>>())
    };
    let commands = |names: &[&str]| -> (bool, Vec<(CompletionKind, String)>) {
        let names = names
            .iter()
            .map(|name| (CompletionKind::Command, (*name).to_owned()));
        (true, names.collect())
    };
    // Those that run alone, each once.
    assert_eq!(names("gi", "zsh"), commands(&["gist", "git", "Git-LFS"]));
    assert_eq!(names("sudo gis", "zsh"), commands(&["gist"]));
    assert_eq!(names("", "zsh"), commands(&[]));
    // The shell's own.
    assert_eq!(names("seto", "zsh"), commands(&["setopt"]));
    assert_eq!(names("seto", "bash"), commands(&[]));
    assert_eq!(names("sho", "bash"), commands(&["shopt"]));
    assert_eq!(names("expo", "sh"), commands(&["export"]));
    // A path to one: the folders, and what runs.
    let here = names("./gi", "zsh");
    assert_eq!(
        here,
        (
            true,
            vec![
                (CompletionKind::Folder, "gifts".to_owned()),
                (CompletionKind::File, "give".to_owned())
            ]
        )
    );
    // One installed since is there, and one taken away is not.
    program("two/gizmo");
    fs::remove_file(root.join("one/gist")).unwrap();
    assert_eq!(names("gi", "zsh"), commands(&["git", "gizmo", "Git-LFS"]));
    // A folder that changed some time ago is read again as its time tells
    // another change alone.
    let changed = |ago: u64| {
        let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000 - ago);
        let folder = fs::File::open(root.join("two")).unwrap();
        folder.set_modified(time).unwrap();
    };
    let without = commands(&["git", "gizmo", "Git-LFS"]);
    changed(60);
    assert_eq!(names("gi", "zsh"), without);
    program("two/gin");
    changed(60);
    assert_eq!(names("gi", "zsh"), without);
    changed(30);
    let with = commands(&["gin", "git", "gizmo", "Git-LFS"]);
    assert_eq!(names("gi", "zsh"), with);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn an_ask_is_answered_off_the_thread_that_asks_and_one_taken_back_is_not() {
    let root = folder("thread");
    fill(&root, &["notes.txt"]);
    let mut completions = Completions::default();
    let (waker, woken) = mpsc::channel();
    // Its thread waits, once an answer woke, for the test to let it go on.
    let held = Arc::new(Barrier::new(2));
    let holds = Arc::clone(&held);
    completions.set_wake(move || {
        waker.send(()).unwrap();
        holds.wait();
    });
    let answer = |asked: &Asked| {
        woken.recv_timeout(Duration::from_secs(20)).unwrap();
        asked.take().unwrap()
    };
    let asked = completions.ask(Some(place(&root, "cat no")), 10, None);
    let found = answer(&asked);
    assert_eq!((found.line.as_str(), found.command), ("cat no", false));
    assert_eq!(found.completions[0].insert, "tes.txt");
    // One taken back before the thread comes to it wakes nobody: the next
    // answer is the next ask's.
    drop(completions.ask(Some(place(&root, "cat no")), 10, None));
    let asked = completions.ask(Some(place(&root, "cat note")), 10, None);
    held.wait();
    assert_eq!(answer(&asked).line, "cat note");
    held.wait();
    // Of no place, nothing.
    let none = answer(&completions.ask(None, 10, None));
    assert!(none.completions.is_empty() && none.complete);
    held.wait();
    fs::remove_dir_all(root).unwrap();
}

/// The times of the looks at a folder of [`MOST_ENTRIES`] files and at the
/// programs of this shell's own `PATH`, the first and those after, whose
/// folders are read once: `just bench-completions`.
#[test]
#[ignore = "a measure"]
fn the_completions_of_a_folder_of_10k_files_and_of_the_path_are_found() {
    let root = folder("bench");
    for at in 0..MOST_ENTRIES {
        fs::write(root.join(format!("module-{at:05} of tests.rs")), "").unwrap();
    }
    let median = |line: &str, programs: &mut dyn FnMut() -> Programs| {
        let place = Place {
            path: std::env::var("PATH").ok(),
            ..place(&root, line)
        };
        let mut count = 0;
        let mut times: Vec<Duration> = (0..5)
            .map(|_| {
                let mut programs = programs();
                let mut look = Look {
                    limit: MOST_COMPLETIONS,
                    ..look()
                };
                let begun = Instant::now();
                count = look.at(place.clone(), &mut programs).completions.len();
                begun.elapsed()
            })
            .collect();
        times.sort();
        (times[2], count)
    };
    let mut none = Programs::default;
    let (every, all) = median("cat ", &mut none);
    let (few, some) = median("cat module-000", &mut none);
    let (first, _) = median("g", &mut none);
    // Each look of folders read before.
    let mut read = || {
        let mut programs = Programs::default();
        let place = Place {
            path: std::env::var("PATH").ok(),
            ..place(&root, "g")
        };
        look().at(place, &mut programs);
        programs
    };
    let (after, commands) = median("g", &mut read);
    println!(
        "a folder of {MOST_ENTRIES} files: {every:.2?} of no name, {all} completions, and \
         {few:.2?} of a name's start, {some}; the PATH's programs: {first:.2?} at the first look \
         and {after:.2?} after, {commands} completions"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_name_starts_where_its_cells_do_before_the_cursor() {
    let cursor = |column: u16, row: i64| Cursor {
        cell: (column, row),
        columns: 10,
        widths: Widths::default(),
    };
    assert_eq!(cursor(5, 3).start_of(""), (5, 3));
    assert_eq!(cursor(5, 3).start_of("abc"), (2, 3));
    // Two cells of a character as wide as Chinese's, none of a mark.
    assert_eq!(cursor(5, 3).start_of("\u{6f22}a"), (2, 3));
    assert_eq!(cursor(5, 3).start_of("e\u{301}"), (4, 3));
    // In a row above, of a line that goes on to the next.
    assert_eq!(cursor(1, 3).start_of("abc"), (8, 2));
    assert_eq!(cursor(0, 3).start_of(&"a".repeat(25)), (5, 0));
    // Of the name alone, after its folders and its quote.
    let folder = folder("starts");
    fill(&folder, &["My Files/", "My Files/note"]);
    for (line, start, name) in [
        ("cat My", 4, "My Files"),
        ("cat \"My Files/no", 14, "note"),
        ("cat My\\ Files/", 14, "note"),
    ] {
        let place = Place {
            cursor: Some(Cursor {
                columns: 80,
                ..cursor(2 + u16::try_from(line.len()).unwrap(), 7)
            }),
            ..place(&folder, line)
        };
        let found = look().at(place, &mut Programs::default());
        assert_eq!(found.completions[0].name, name, "{line}");
        let column = u16::try_from(2 + start).unwrap();
        assert_eq!((found.start, found.cell), (start, Some((column, 7))));
    }
}
