//! What a shell tells, as it is read and as a line takes it, the asks that
//! wait for it, by the times that the tests tell, and the socket.

use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::net::UnixStream;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use proptest::prelude::*;

use super::super::{Ask, Asked, LATEST, PATIENCE, Server};
use super::*;
use crate::asked::asked;

/// A name as the shell's integration tells it: its fields but the call's
/// number, those that most have by default.
#[derive(Clone, Copy)]
struct Field<'a> {
    ordered: bool,
    kind: &'a str,
    ends: bool,
    lead: &'a str,
    rest: &'a str,
    /// Its name, where that is not `rest`.
    name: Option<&'a str>,
    display: &'a str,
}

/// A word `rest`, which a space ends.
fn word(rest: &str) -> Field<'_> {
    Field {
        ordered: false,
        kind: "w",
        ends: true,
        lead: "",
        rest,
        name: None,
        display: "",
    }
}

/// One of a description.
fn described<'a>(rest: &'a str, display: &'a str) -> Field<'a> {
    Field {
        display,
        ..word(rest)
    }
}

/// A folder of the path `lead`, its name typed as `rest` with its `/`.
fn dir<'a>(lead: &'a str, rest: &'a str) -> Field<'a> {
    Field {
        kind: "d",
        ends: false,
        lead,
        name: Some(rest.trim_end_matches('/')),
        ..word(rest)
    }
}

/// What the shell of `token` writes of `line`, whose last word is `word`:
/// the names of each call.
fn wrote(token: &str, line: &str, word: &str, all: bool, calls: &[&[Field<'_>]]) -> Vec<u8> {
    let flag = |on: bool| if on { "1" } else { "0" };
    let mut fields = vec![token.to_owned(), line.to_owned(), word.to_owned()];
    fields.push(flag(all).to_owned());
    for (at, call) in calls.iter().enumerate() {
        for name in *call {
            fields.push((at + 1).to_string());
            fields.extend(
                [
                    flag(name.ordered),
                    name.kind,
                    flag(name.ends),
                    name.lead,
                    name.rest,
                    name.name.unwrap_or(name.rest),
                    name.display,
                ]
                .map(str::to_owned),
            );
        }
    }
    fields.push(String::new());
    fields
        .iter()
        .flat_map(|field| [field.as_bytes(), b"\0"].concat())
        .collect()
}

/// That answer, read.
fn told(line: &str, word: &str, calls: &[&[Field<'_>]]) -> Told {
    Told::read(&wrote("t", line, word, true, calls)).unwrap()
}

/// A place whose line is `line`.
fn at(line: &str) -> Place {
    Place {
        line: line.to_owned(),
        completes: true,
        ..Place::default()
    }
}

/// The names that `told` gives of `line`, each with what it types, a `-`
/// for each character erased before it, and a `…` where the word goes on.
fn names(told: &Told, line: &str) -> Vec<(String, String)> {
    match told.found(&at(line), false, 100) {
        Tells::Names(found) => typed(&found),
        other => panic!("{line}: {other:?}"),
    }
}

/// The same of `found`.
fn typed(found: &Found) -> Vec<(String, String)> {
    found
        .completions
        .iter()
        .map(|found| {
            let goes_on = if found.goes_on { "…" } else { "" };
            let typed = "-".repeat(found.erase) + &found.insert + goes_on;
            (found.name.clone(), typed)
        })
        .collect()
}

/// `names`, as [`names`] gives them.
fn of<const N: usize>(names: [(&str, &str); N]) -> Vec<(String, String)> {
    names
        .iter()
        .map(|(name, typed)| ((*name).to_owned(), (*typed).to_owned()))
        .collect()
}

#[test]
fn an_answer_is_read_whole_or_not_at_all() {
    let calls: [&[Field<'_>]; 2] = [
        &[
            described("--all", "--all  -- every one of them"),
            word("-a"),
        ],
        &[Field {
            ordered: true,
            ..dir("src/", "a\\ b/")
        }],
    ];
    let whole = wrote("t", "ls src/", "src/", false, &calls);
    let read = Told::read(&whole).unwrap();
    assert_eq!(
        (
            read.token.as_str(),
            read.line.as_str(),
            read.word.as_str(),
            read.all
        ),
        ("t", "ls src/", "src/", false)
    );
    assert_eq!(
        read.names,
        [
            Name {
                call: 1,
                ends: true,
                word: "--all".to_owned(),
                name: "--all".to_owned(),
                description: Some("every one of them".to_owned()),
                ..Name::default()
            },
            Name {
                call: 1,
                ends: true,
                word: "-a".to_owned(),
                name: "-a".to_owned(),
                ..Name::default()
            },
            Name {
                call: 2,
                ordered: true,
                kind: Kind::Folder,
                ends: false,
                word: "src/a\\ b/".to_owned(),
                lead: 4,
                name: "a\\ b".to_owned(),
                description: None,
            },
        ]
    );
    // Cut short anywhere, as of a copy that ended while it wrote, after a
    // whole name too.
    for end in 0..whole.len() {
        assert_eq!(Told::read(&whole[..end]), None, "{end}");
    }
    // Of nothing found.
    let nothing = wrote("t", "ls x", "x", true, &[]);
    assert_eq!(Told::read(&nothing).unwrap().names, []);
}

#[test]
fn a_name_that_would_run_or_hide_as_it_is_typed_is_left_out() {
    let bad = |rest| [word(rest)];
    for rest in ["a\nrm -rf x", "a\x1b[31m", "a\u{202e}b", "a\u{200b}", "\r"] {
        let told = told("ls ", "", &[&bad(rest), &[word("good")]]);
        assert_eq!(names(&told, "ls "), of([("good", "good")]), "{rest:?}");
    }
    // One that shows them alone, by their codes; of no letters, not at all.
    let shows = Field {
        name: Some("a\u{202e}b"),
        ..described("ab", "the\x07 first\u{200b}")
    };
    let Tells::Names(found) = told("ls ", "", &[&[shows]]).found(&at("ls "), false, 9) else {
        panic!("no names");
    };
    let found = &found.completions[0];
    assert_eq!((found.name.as_str(), &*found.insert), ("a\\u{202e}b", "ab"));
    assert_eq!(
        found.description.as_deref(),
        Some("the\\u{7} first\\u{200b}")
    );
    // One that is no text is left out, and the others stay.
    let mut whole = wrote("t", "ls ", "", true, &[&[word("bad"), word("good")]]);
    let bad = whole.windows(3).position(|at| at == b"bad").unwrap();
    whole[bad] = 0xff;
    let told = Told::read(&whole).unwrap();
    assert_eq!(names(&told, "ls "), of([("good", "good")]));
}

#[test]
fn a_description_is_what_the_shell_shows_past_the_name() {
    let of = |name: &str, shown: &str| description(name, shown);
    let some = |text: &str| Some(text.to_owned());
    assert_eq!(of("--all", "--all  -- every one"), some("every one"));
    assert_eq!(of("add", "add   -- add a file"), some("add a file"));
    // The names of an option together, on a row of one text.
    assert_eq!(of("-a", "--all  -a  -- every one"), some("every one"));
    for none in ["", "add", "add  ", "  add ", "add  -- "] {
        assert_eq!(of("add", none), None, "{none:?}");
    }
    // Another name that starts alike.
    assert_eq!(of("add", "address"), some("address"));
    assert_eq!(of("a", &"é".repeat(300)), Some("é".repeat(200)));
}

#[test]
fn the_names_come_in_the_shell_s_order_of_what_matters() {
    // Each call's in its names' order, but one that keeps its own, those as
    // typed first.
    let last = Field {
        ordered: true,
        ..word("sz")
    };
    let first = Field {
        ordered: true,
        ..word("sa")
    };
    let told = told(
        "x s",
        "s",
        &[&[last, first], &[word("sc"), word("Sa"), word("sB")]],
    );
    assert_eq!(
        names(&told, "x s"),
        of([
            ("sz", "z"),
            ("sa", "a"),
            ("sB", "B"),
            ("sc", "c"),
            ("Sa", "-Sa")
        ])
    );
    // One word of two calls is one, of the description that either has.
    let told = self::told(
        "git a",
        "a",
        &[&[word("add")], &[described("add", "add -- a file")]],
    );
    let Tells::Names(found) = told.found(&at("git a"), false, 10) else {
        panic!("no names");
    };
    assert_eq!(typed(&found), of([("add", "dd")]));
    assert_eq!(found.completions[0].description.as_deref(), Some("a file"));
}

#[test]
fn a_name_s_kind_is_the_shell_s_or_its_look() {
    let calls: [&[Field<'_>]; 1] = [&[
        dir("", "a/"),
        Field {
            kind: "f",
            ..word("b")
        },
        word("--c"),
        word("d"),
    ]];
    let told = told("x ", "", &calls);
    let kinds = |command: bool| {
        let Tells::Names(found) = told.found(&at("x "), command, 10) else {
            panic!("no names");
        };
        assert_eq!(found.command, command);
        let mut kinds: Vec<_> = found
            .completions
            .into_iter()
            .map(|found| (found.name, found.kind))
            .collect();
        kinds.sort_by(|one, other| one.0.cmp(&other.0));
        kinds.into_iter().map(|(_, kind)| kind).collect::<Vec<_>>()
    };
    use CompletionKind::{Argument, Command, File, Folder, Option};
    assert_eq!(kinds(false), [Option, Folder, File, Argument]);
    assert_eq!(kinds(true), [Option, Folder, File, Command]);
}

#[test]
fn a_word_typed_on_narrows_what_was_told() {
    let told = told(
        "git -C x s",
        "s",
        &[&[word("status"), word("stash"), word("Switch"), word("show")]],
    );
    assert_eq!(
        names(&told, "git -C x st"),
        of([("stash", "ash"), ("status", "atus")])
    );
    // Small letters are of either case.
    assert_eq!(names(&told, "git -C x sw"), of([("Switch", "--Switch")]));
    for line in [
        // Of what the shell did not tell, as it may complete it otherwise
        // now.
        "git -C x sx",
        "git -C x S",
        // Of another word, or another line.
        "git -C x s ",
        "git -C x ",
        "git -C y s",
        "",
    ] {
        assert_eq!(told.found(&at(line), false, 9), Tells::Another, "{line}");
    }
    // What was cut may hold others.
    let cut = Told { all: false, ..told };
    assert_eq!(cut.found(&at("git -C x st"), false, 9), Tells::Another);
    let Tells::Names(found) = cut.found(&at("git -C x s"), false, 9) else {
        panic!("no names");
    };
    assert!(!found.complete && found.completions.len() == 4);
    // A word that nothing completes, and an answer of no sense, whose word
    // does not end its line.
    let none = self::told("git q", "q", &[]);
    assert_eq!(none.found(&at("git q"), false, 9), Tells::Nothing);
    assert_eq!(none.found(&at("git qu"), false, 9), Tells::Another);
    let odd = self::told("git q", "x", &[&[word("y")]]);
    assert_eq!(odd.found(&at("git q"), false, 9), Tells::Another);
}

#[test]
fn a_whole_word_tells_no_names_and_one_that_others_go_on_from_comes_first() {
    let alone = told("git add", "add", &[&[word("add")]]);
    assert_eq!(names(&alone, "git add"), []);
    let more = told("git add", "add", &[&[word("adder"), word("add")]]);
    assert_eq!(names(&more, "git add"), of([("add", ""), ("adder", "er")]));
    // A folder typed with its `/` goes on into what it holds, which another
    // ask tells.
    let folder = told("cd s", "s", &[&[dir("", "src/")]]);
    assert_eq!(names(&folder, "cd s"), of([("src", "rc/…")]));
    assert_eq!(folder.found(&at("cd src/"), false, 9), Tells::Another);
}

#[test]
fn the_name_starts_after_its_folders_and_erases_ascii_alone() {
    let found = |told: &Told, line: &str| match told.found(&at(line), false, 9) {
        Tells::Names(found) => (found.start, typed(&found)),
        other => panic!("{other:?}"),
    };
    let nested = told("cat é/s", "é/s", &[&[dir("é/", "src/"), dir("é/", "Sub/")]]);
    assert_eq!(
        found(&nested, "cat é/s"),
        (6, of([("src", "rc/…"), ("Sub", "-Sub/…")]))
    );
    // A lead that was typed otherwise is a part of the name.
    let home = told("cd ~/s", "~/s", &[&[dir("/Users/me/", "src/")]]);
    assert_eq!(
        found(&home, "cd ~/s"),
        (3, of([("src", "---/Users/me/src/…")]))
    );
    // What is past ASCII is not erased.
    let accent = told("cat è", "è", &[&[word("e"), word("èl")]]);
    assert_eq!(found(&accent, "cat è"), (4, of([("èl", "l")])));
}

#[test]
fn the_names_are_no_more_than_asked_for() {
    let told = told("x ", "", &[&[word("a"), word("b"), word("c")]]);
    let found = |limit| match told.found(&at("x "), false, limit) {
        Tells::Names(found) => (found.completions.len(), found.complete),
        other => panic!("{other:?}"),
    };
    assert_eq!((found(2), found(3)), ((2, false), (3, true)));
}

proptest! {
    /// Whatever a shell writes breaks nothing, and what is taken of it
    /// types no control character, and erases no more than the line.
    #[test]
    fn an_answer_of_any_bytes_types_nothing_that_runs(
        fields in prop::collection::vec("[ab/ è'\\\\\n\u{202e}\u{1b}01df-]{0,4}", 0..40),
        line in "[ab/ è'-]{0,6}",
        cut in any::<prop::sample::Index>(),
    ) {
        let mut bytes: Vec<u8> = fields
            .iter()
            .flat_map(|field| [field.as_bytes(), b"\0"].concat())
            .collect();
        bytes.push(0);
        for bytes in [&bytes[..], &bytes[..cut.index(bytes.len())]] {
            let Some(told) = Told::read(bytes) else { continue };
            for line in [&line, &told.line] {
                let Tells::Names(found) = told.found(&at(line), false, 10) else { continue };
                prop_assert!(found.start <= line.chars().count());
                for found in found.completions {
                    prop_assert!(found.erase <= line.chars().count());
                    let hides = |c: char| c.is_control() || is_hidden(c);
                    prop_assert!(!found.insert.chars().any(hides));
                    prop_assert!(!found.name.chars().any(hides));
                }
            }
        }
    }
}

/// The thread's state, its jobs given and its times told by a test, and the
/// asks that reached each shell.
struct Serving {
    server: Server,
    keys: mpsc::Sender<String>,
    pressed: mpsc::Receiver<String>,
}

impl Serving {
    fn new() -> Self {
        let (keys, pressed) = mpsc::channel();
        Self {
            server: Server::new(None),
            keys,
            pressed,
        }
    }

    /// Asks the shell `token` for `line`, whose files the look finds in the
    /// folder of `place`.
    fn ask_of(&mut self, token: &str, place: Place, anew: bool) -> Asked {
        self.asks(token, place, anew, false)
    }

    /// Asks the shell `t` for what it alone tells of `line`, whose files the
    /// look would find in the folder of `place`.
    fn alone(&mut self, place: Place) -> Asked {
        self.asks("t", place, true, true)
    }

    fn asks(&mut self, token: &str, place: Place, anew: bool, alone: bool) -> Asked {
        let (asked, answer) = asked();
        let keys = self.keys.clone();
        let key = token.to_owned();
        self.server.ask(Ask {
            place: Some(place),
            limit: 10,
            shell: Some(Shell {
                token: token.to_owned(),
                anew,
                alone,
                ask: Box::new(move || keys.send(key.clone()).unwrap()),
            }),
            answer,
        });
        asked
    }

    /// Asks the shell `t`, as the key does.
    fn key(&mut self, line: &str) -> Asked {
        self.ask_of("t", at(line), true)
    }

    /// Asks it as a word typed on does.
    fn goes_on(&mut self, line: &str) -> Asked {
        self.ask_of("t", at(line), false)
    }

    /// Has the shell `token` tell `names` of `line`, whose word is `word`.
    fn tells(&mut self, token: &str, line: &str, word: &str, names: &[Field<'_>]) {
        let told = wrote(token, line, word, true, &[names]);
        self.server.tell(Told::read(&told).unwrap());
    }

    /// Looks again `after` the shell asked last was; how long after it, it
    /// is to look again.
    fn settles(&mut self, after: Duration) -> Option<Duration> {
        let since = self.server.under.last().map(|under| under.since)?;
        self.server
            .settle(since + after)
            .map(|at| at.duration_since(since))
    }

    /// The shells asked since the last look.
    fn asked(&self) -> Vec<String> {
        self.pressed.try_iter().collect()
    }
}

/// The answer that came, its names and whether others will.
fn came(asked: &Asked) -> Option<(Vec<(String, String)>, bool)> {
    let found = asked.take()?;
    Some((typed(&found), found.pending))
}

/// A folder of the test's of the files `names`, taken away with it.
struct Folder(PathBuf);

impl Folder {
    fn of(test: &str, names: &[&str]) -> Self {
        let folder = std::env::temp_dir().join(format!("lokyr-told-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        for name in names {
            std::fs::write(folder.join(name), "").unwrap();
        }
        Self(folder)
    }

    /// A place in it whose line is `line`.
    fn at(&self, line: &str) -> Place {
        Place {
            folder: Some(self.0.clone()),
            ..at(line)
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const MOMENT: Duration = Duration::from_millis(1);

#[test]
fn a_shell_that_tells_at_once_answers_alone() {
    let folder = Folder::of("once", &["notes"]);
    let mut at = Serving::new();
    let asked = at.ask_of("t", folder.at("cat "), true);
    assert_eq!(at.asked(), ["t"]);
    assert_eq!(at.settles(PATIENCE - MOMENT), Some(PATIENCE));
    assert_eq!(came(&asked), None);
    at.tells("t", "cat ", "", &[word("other")]);
    assert_eq!(came(&asked), Some((of([("other", "other")]), false)));
    // Nobody waits any more, and nothing comes after.
    assert!(at.server.waiting.is_empty() && at.server.under.is_empty());
    assert_eq!(at.server.settle(Instant::now()), None);
}

#[test]
fn a_shell_that_takes_its_time_gives_its_names_in_the_place_of_the_look_s() {
    let folder = Folder::of("time", &["notes"]);
    let mut at = Serving::new();
    let asked = at.ask_of("t", folder.at("cat "), true);
    let own = || of([("notes", "notes")]);
    assert_eq!(at.settles(PATIENCE), Some(LATEST));
    assert_eq!(came(&asked), Some((own(), true)));
    // Once.
    assert_eq!(at.settles(PATIENCE + MOMENT), Some(LATEST));
    assert_eq!(came(&asked), None);
    at.tells("t", "cat ", "", &[word("other")]);
    assert_eq!(came(&asked), Some((of([("other", "other")]), false)));
    // One that never tells leaves the look's, for good.
    let asked = at.ask_of("t", folder.at("cat "), true);
    at.settles(PATIENCE);
    assert_eq!(came(&asked), Some((own(), true)));
    assert_eq!(at.settles(LATEST), None);
    assert_eq!(came(&asked), Some((own(), false)));
    // What it tells after that is of nobody's.
    at.server.told = None;
    at.tells("t", "cat ", "", &[word("late")]);
    assert!(at.server.told.is_none());
    // Where the look finds none, there is nothing to show meanwhile.
    let asked = at.ask_of("t", folder.at("cat x"), true);
    assert_eq!(at.settles(PATIENCE), Some(LATEST));
    assert_eq!(came(&asked), None);
    at.settles(LATEST);
    assert_eq!(came(&asked), Some((of([]), false)));
}

#[test]
fn a_shell_that_finds_nothing_leaves_the_look_s_names() {
    let folder = Folder::of("nothing", &["notes"]);
    let mut at = Serving::new();
    let asked = at.ask_of("t", folder.at("cat n"), true);
    at.tells("t", "cat n", "n", &[]);
    assert_eq!(came(&asked), Some((of([("notes", "otes")]), false)));
    // A word that is whole is told so, whatever the look finds.
    let asked = at.ask_of("t", folder.at("cat n"), true);
    at.tells("t", "cat n", "n", &[word("n")]);
    assert_eq!(came(&asked), Some((of([]), false)));
    // A line of nothing asks none: every command completes it.
    let asked = at.key("  ");
    assert!(came(&asked).is_some() && at.asked().len() == 2);
}

#[test]
fn what_the_shell_alone_tells_comes_once_and_is_nothing_of_the_look_s() {
    let folder = Folder::of("alone", &["notes"]);
    let mut at = Serving::new();
    // Late: nothing meanwhile.
    let asked = at.alone(folder.at("cat n"));
    assert_eq!(at.asked(), ["t"]);
    assert_eq!(at.settles(PATIENCE), Some(LATEST));
    assert_eq!(came(&asked), None);
    at.tells("t", "cat n", "n", &[word("nine")]);
    assert_eq!(came(&asked), Some((of([("nine", "ine")]), false)));
    // None, of its line all the same.
    let asked = at.alone(folder.at("cat n"));
    at.tells("t", "cat n", "n", &[]);
    let found = asked.take().unwrap();
    assert_eq!((typed(&found), found.pending), (of([]), false));
    assert_eq!((found.line.as_str(), found.complete), ("cat n", true));
    // One that never tells.
    let asked = at.alone(folder.at("cat n"));
    at.settles(LATEST);
    assert_eq!(came(&asked), Some((of([]), false)));
    // A line of nothing asks none.
    at.asked();
    let asked = at.alone(folder.at("  "));
    assert_eq!(came(&asked), Some((of([]), false)));
    assert_eq!(at.asked(), [""; 0]);
}

#[test]
fn a_word_typed_on_asks_the_shell_again_only_for_what_it_did_not_tell() {
    let mut at = Serving::new();
    let first = at.key("git s");
    assert_eq!(at.asked(), ["t"]);
    // Typed on before the answer, which is of that word still.
    let second = at.goes_on("git st");
    drop(first);
    assert_eq!(at.asked(), [""; 0]);
    at.tells("t", "git s", "s", &[word("status"), word("show")]);
    assert_eq!(came(&second), Some((of([("status", "atus")]), false)));
    // From what it told, at once.
    let third = at.goes_on("git sh");
    assert_eq!(came(&third), Some((of([("show", "ow")]), false)));
    assert_eq!(at.asked(), [""; 0]);
    // The next word.
    let next = at.goes_on("git show ");
    assert_eq!((came(&next), at.asked().len()), (None, 1));
    at.tells("t", "git show ", "", &[word("main")]);
    assert_eq!(came(&next), Some((of([("main", "main")]), false)));
    // The key asks anew for a line that was told: what completes it may
    // have changed.
    let anew = at.key("git show ");
    assert_eq!((came(&anew), at.asked().len()), (None, 1));
    // Another shell was told nothing.
    let other = at.ask_of("u", self::at("git show "), false);
    assert_eq!((came(&other), at.asked()), (None, vec!["u".to_owned()]));
}

#[test]
fn a_key_leaves_nothing_of_what_the_shell_told_before() {
    let mut at = Serving::new();
    drop(at.key("ls "));
    at.tells("t", "ls ", "", &[word("apple")]);
    // The same line, in another folder perhaps, and a letter typed before
    // the shell tells: what it tells now, narrowed.
    let again = at.key("ls ");
    let on = at.goes_on("ls a");
    drop(again);
    assert_eq!(came(&on), None);
    assert_eq!(at.asked(), ["t", "t"]);
    at.tells("t", "ls ", "", &[word("avocado"), word("banana")]);
    assert_eq!(came(&on), Some((of([("avocado", "vocado")]), false)));
}

#[test]
fn an_answer_of_another_line_has_the_shell_asked_once_more() {
    let mut at = Serving::new();
    // The shell took the key before the last ones, which it now holds.
    let asked = at.key("git show ma");
    at.tells("t", "git sh", "sh", &[word("show")]);
    assert_eq!((came(&asked), at.asked().len()), (None, 2));
    at.tells("t", "git show ma", "ma", &[word("main")]);
    assert_eq!(came(&asked), Some((of([("main", "in")]), false)));
    // No more than that.
    let asked = at.key("git show ma");
    for _ in 0..2 {
        assert_eq!(came(&asked), None);
        at.tells("t", "git sh", "sh", &[word("show")]);
    }
    assert_eq!(came(&asked), Some((of([]), false)));
    assert_eq!(at.asked().len(), 2);
}

#[test]
fn a_shell_ahead_of_its_terminal_is_waited_for() {
    let mut at = Serving::new();
    let asked = at.key("git s");
    at.tells("t", "git st", "st", &[word("status")]);
    assert_eq!((came(&asked), at.asked().len()), (None, 1));
    // The terminal shows the key now.
    let next = at.goes_on("git st");
    assert_eq!(came(&next), Some((of([("status", "atus")]), false)));
    assert_eq!(at.asked(), [""; 0]);
    // One that never does ends at its time.
    at.settles(LATEST);
    assert_eq!(came(&asked), Some((of([]), false)));
}

#[test]
fn each_shell_answers_its_own_asks_and_one_that_was_not_asked_none() {
    let mut at = Serving::new();
    let one = at.ask_of("one", self::at("x "), true);
    let other = at.ask_of("other", self::at("x "), true);
    at.tells("stranger", "x ", "", &[word("bad")]);
    assert!(at.server.told.is_none());
    at.tells("other", "x ", "", &[word("b")]);
    assert_eq!(came(&one), None);
    assert_eq!(came(&other), Some((of([("b", "b")]), false)));
    // It tells once an ask.
    at.tells("other", "x ", "", &[word("bad")]);
    let again = at.ask_of("other", self::at("x "), false);
    assert_eq!(came(&again), Some((of([("b", "b")]), false)));
    at.tells("one", "x ", "", &[word("a")]);
    assert_eq!(came(&one), Some((of([("a", "a")]), false)));
}

#[test]
fn an_ask_taken_back_waits_no_more() {
    let mut at = Serving::new();
    drop(at.key("x "));
    assert_eq!(at.server.settle(Instant::now()), None);
    assert!(at.server.waiting.is_empty());
    // What was asked for it is kept for the next.
    at.tells("t", "x ", "", &[word("a")]);
    let next = at.goes_on("x ");
    assert_eq!(came(&next), Some((of([("a", "a")]), false)));
}

/// A socket in a folder of the test's, and what it tells, by its lines.
fn socket(test: &str) -> (Socket, PathBuf, mpsc::Receiver<String>) {
    let folder = std::env::temp_dir().join(format!("lokyr-s-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let mut socket = Socket::of(folder.clone()).unwrap();
    let (sender, told) = mpsc::channel();
    // Nothing is made before the first ask.
    assert!(!folder.exists());
    assert!(socket.listen(move |told: Told| {
        let _ = sender.send(told.line);
    }));
    (socket, folder, told)
}

/// Writes the answer of `line` to the socket at `path`.
fn tell(path: &Path, line: &str) {
    let mut stream = UnixStream::connect(path).unwrap();
    stream
        .write_all(&wrote("t", line, "", true, &[&[word("a")]]))
        .unwrap();
}

const SOON: Duration = Duration::from_secs(20);

#[test]
fn the_socket_is_its_account_s_alone_and_goes_with_its_folder() {
    let (mut socket, folder, told) = socket("own");
    let mode = std::fs::metadata(&folder).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700);
    tell(socket.path(), "one ");
    assert_eq!(told.recv_timeout(SOON).unwrap(), "one ");
    // Listening already.
    assert!(socket.listen(|_| panic!("another thread")));
    // The system took the folder away: another is made at the next ask.
    std::fs::remove_dir_all(&folder).unwrap();
    let (sender, again) = mpsc::channel();
    assert!(socket.listen(move |told: Told| sender.send(told.line).unwrap()));
    tell(socket.path(), "two ");
    assert_eq!(again.recv_timeout(SOON).unwrap(), "two ");
    // What a shell left beside it goes too.
    std::fs::write(folder.join("zcompdump"), "").unwrap();
    drop(socket);
    assert!(!folder.exists());
    assert_eq!(
        again.recv_timeout(SOON),
        Err(mpsc::RecvTimeoutError::Disconnected)
    );
}

#[test]
fn an_answer_too_large_or_cut_short_tells_nothing_and_the_next_does() {
    let (socket, _, told) = socket("odd");
    // The other end lets go of it past its bound.
    let mut large = UnixStream::connect(socket.path()).unwrap();
    let part = vec![b'a'; 1024 * 1024];
    let wrote = (0..64).take_while(|_| large.write_all(&part).is_ok());
    assert!(wrote.count() < 64);
    drop(large);
    UnixStream::connect(socket.path())
        .unwrap()
        .write_all(b"t\0cut ")
        .unwrap();
    // One that says nothing holds the others a moment alone.
    let silent = UnixStream::connect(socket.path()).unwrap();
    tell(socket.path(), "whole ");
    assert_eq!(told.recv_timeout(SOON).unwrap(), "whole ");
    drop(silent);
}

#[test]
fn a_folder_that_is_there_or_a_path_too_long_has_no_socket() {
    let folder = Folder::of("there", &["file"]);
    let mut there = Socket::of(folder.0.clone()).unwrap();
    assert!(!there.listen(|_| {}));
    drop(there);
    assert!(folder.0.join("file").is_file());
    assert!(Socket::of(PathBuf::from("relative")).is_none());
    let long = |length: usize| Socket::of(PathBuf::from(format!("/{}", "a".repeat(length))));
    // Of `/`, the folder, `/zsh` and the NUL.
    assert!(long(98).is_some() && long(99).is_none());
}
