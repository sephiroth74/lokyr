//! What OSC 72 asks of the drags read and kept, its query answered, and the
//! messages to the program written.

use super::*;
use crate::parser::Parser;
use crate::terminal::Options;

/// A terminal whose embedder gives its programs the drags.
fn terminal() -> Terminal {
    let mut terminal = Terminal::new(40, 5, Options::default());
    terminal.set_takes_drops(true);
    terminal
}

fn feed(terminal: &mut Terminal, bytes: &str) {
    Parser::new().advance(terminal, bytes.as_bytes());
}

/// `fields` of OSC 72, fed.
fn say(terminal: &mut Terminal, fields: &str) {
    feed(terminal, &format!("\x1b]72;{fields}\x1b\\"));
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

/// What `message` writes for the program of `client`.
fn told(message: DropMessage<'_>, client: u32) -> String {
    let mut out = Vec::new();
    message.encode(client, &mut out);
    String::from_utf8(out).unwrap()
}

#[test]
fn a_program_asks_for_the_drags_and_no_longer() {
    let mut terminal = terminal();
    assert_eq!(terminal.drop_target(), None);
    say(&mut terminal, "t=a;text/uri-list text/plain");
    assert_eq!(
        terminal.drop_target(),
        Some(&DropTarget {
            types: names(&["text/uri-list", "text/plain"]),
            ..DropTarget::default()
        })
    );
    // Its machine, told after, and the number of a multiplexer's.
    say(&mut terminal, "t=a:x=1;1:abc");
    let target = terminal.drop_target().unwrap();
    assert_eq!(target.machine.as_deref(), Some("1:abc"));
    say(&mut terminal, "t=A");
    assert_eq!(terminal.drop_target(), None);
    // The kind is `a` where none is told; another program's machine is not
    // this one's.
    say(&mut terminal, "i=7");
    let target = terminal.drop_target().unwrap();
    assert_eq!((target.client, target.before), (7, 1));
    assert_eq!((&target.types, &target.machine), (&Vec::new(), &None));
}

#[test]
fn a_machine_alone_asks_for_nothing_and_a_strange_one_is_no_machine_s() {
    let mut terminal = terminal();
    say(&mut terminal, "t=a:x=1;1:abc");
    assert_eq!(terminal.drop_target(), None);
    say(&mut terminal, "t=a");
    for (id, reads) in [
        ("", None),
        ("2:abc", Some("2:abc")),
        ("1:a b", Some("")),
        (&"1".repeat(MOST_MACHINE), Some(&*"1".repeat(MOST_MACHINE))),
        (&"1".repeat(MOST_MACHINE + 1), Some("")),
    ] {
        say(&mut terminal, &format!("t=a:x=1;{id}"));
        let target = terminal.drop_target().unwrap();
        assert_eq!(target.machine.as_deref(), reads, "{id}");
    }
}

#[test]
fn an_answer_tells_the_action_and_the_types() {
    let mut terminal = terminal();
    say(&mut terminal, "t=a");
    assert_eq!(terminal.drop_target().unwrap().answer, None);
    for (fields, action, types) in [
        (
            "t=m:o=1;text/plain text/html",
            DropAction::Copy,
            Some(names(&["text/plain", "text/html"])),
        ),
        ("t=m:o=2", DropAction::Move, None),
        ("t=m:o=2;", DropAction::Move, None),
        ("t=m:o=0", DropAction::Refuse, None),
        ("t=m", DropAction::Refuse, None),
        ("t=m:o=3", DropAction::Refuse, None),
    ] {
        say(&mut terminal, fields);
        let answer = terminal.drop_target().unwrap().answer.clone();
        assert_eq!(answer, Some(DropAnswer { action, types }), "{fields}");
    }
    terminal.forget_drop_answer();
    assert_eq!(terminal.drop_target().unwrap().answer, None);
}

#[test]
fn requests_are_told_apart_by_their_keys() {
    let mut terminal = terminal();
    for fields in [
        "t=r:x=2",
        "t=r:x=1:y=3",
        "t=r:x=4:Y=9",
        "t=r:Y=9",
        "t=r:x=-1",
        "t=r:o=1",
        "t=r:o=2",
        "t=r",
    ] {
        say(&mut terminal, fields);
    }
    let end = |action| DropRequest::End { action };
    assert_eq!(
        terminal.take_drop_requests(),
        [
            DropRequest::Type { index: 2 },
            DropRequest::File { index: 1, file: 3 },
            DropRequest::Entry {
                folder: 9,
                entry: 4
            },
            DropRequest::Close { folder: 9 },
            DropRequest::Type { index: -1 },
            end(DropAction::Copy),
            end(DropAction::Move),
            end(DropAction::Refuse),
        ]
    );
    assert_eq!(terminal.take_drop_requests(), []);
}

#[test]
fn requests_past_the_most_are_told_once() {
    let mut terminal = terminal();
    for index in 1..=MOST_DROP_REQUESTS + 5 {
        say(&mut terminal, &format!("t=r:x={index}:y=1"));
    }
    let requests = terminal.take_drop_requests();
    assert_eq!(requests.len(), MOST_DROP_REQUESTS + 1);
    let first_let_go = MOST_DROP_REQUESTS as i64 + 1;
    assert_eq!(
        requests.last(),
        Some(&DropRequest::TooMany {
            keys: [first_let_go, 1, 0]
        })
    );
}

#[test]
fn a_message_in_chunks_is_read_whole() {
    let mut terminal = terminal();
    say(&mut terminal, "t=a:i=3:m=1;text/pl");
    assert_eq!(terminal.drop_target(), None, "not before its last chunk");
    // A chunk of its keys alone, a query between them, and one that tells
    // its kind again; the first's keys hold.
    say(&mut terminal, "m=1;ain te");
    say(&mut terminal, "t=q:i=5");
    say(&mut terminal, "t=a:i=8:m=0;xt/html");
    let target = terminal.drop_target().unwrap();
    assert_eq!(target.types, names(&["text/plain", "text/html"]));
    assert_eq!(target.client, 3);
    assert_eq!(terminal.take_replies(), b"\x1b]72;t=q:i=5;T=1\x1b\\");
}

#[test]
fn a_message_of_another_kind_ends_one_left_in_chunks() {
    let mut terminal = terminal();
    say(&mut terminal, "t=a");
    say(&mut terminal, "t=m:o=1:m=1;text/plain");
    say(&mut terminal, "t=r:x=1");
    assert_eq!(terminal.drop_target().unwrap().answer, None);
    assert_eq!(
        terminal.take_drop_requests(),
        [DropRequest::Type { index: 1 }]
    );
    // The chunk after it starts a message of its own.
    say(&mut terminal, "t=m:o=2;text/html");
    let answer = terminal.drop_target().unwrap().answer.clone().unwrap();
    assert_eq!(answer.types, Some(names(&["text/html"])));
}

#[test]
fn what_a_program_drags_itself_is_read_and_ignored() {
    let mut terminal = terminal();
    // Chunks of no kind are of the kind of the first, not of `a`.
    say(&mut terminal, "t=p:x=1:m=1;AAAA");
    say(&mut terminal, "m=1;AAAA");
    say(&mut terminal, "m=0;AAAA");
    say(&mut terminal, "t=o:x=1;");
    say(&mut terminal, "t=P:x=-1");
    assert_eq!(terminal.drop_target(), None);
    assert_eq!(terminal.take_drop_requests(), []);
    assert_eq!(terminal.take_replies(), b"");
}

#[test]
fn a_list_past_its_bound_is_ignored_whole() {
    let mut terminal = terminal();
    let part = "a".repeat(CHUNK - 1) + " ";
    say(&mut terminal, &format!("t=a:m=1;{part}"));
    for _ in 1..MOST_LIST / CHUNK {
        say(&mut terminal, &format!("m=1;{part}"));
    }
    say(&mut terminal, "m=0;");
    let target = terminal.drop_target().unwrap();
    assert_eq!(target.types.len(), MOST_LIST / CHUNK);
    say(&mut terminal, "t=A");
    say(&mut terminal, &format!("t=a:m=1;{part}"));
    for _ in 1..MOST_LIST / CHUNK {
        say(&mut terminal, &format!("m=1;{part}"));
    }
    // A byte past it, and the chunks after are none of a new list.
    say(&mut terminal, "m=1;b");
    say(&mut terminal, "m=0;text/plain");
    assert_eq!(terminal.drop_target(), None);
}

#[test]
fn unknown_keys_are_skipped_and_wrong_values_ignore_the_message() {
    let mut terminal = terminal();
    say(&mut terminal, "t=a:z=what:Q:long=1::i=2;text/plain");
    assert_eq!(terminal.drop_target().unwrap().client, 2);
    say(&mut terminal, "t=A");
    for fields in [
        "t=a:i=x",
        "t=a:i=-1",
        "t=a:i=4294967296",
        "t=a:x=1.5",
        "t=a:m=",
        "t=aa",
        "t=",
        "t=a:o=99999999999",
    ] {
        say(&mut terminal, fields);
        assert_eq!(terminal.drop_target(), None, "{fields}");
    }
}

#[test]
fn a_type_of_no_type_s_characters_is_skipped() {
    let mut terminal = terminal();
    say(
        &mut terminal,
        "t=a;  text/plain te\u{e8}/x  a\u{7f}b image/png ",
    );
    let target = terminal.drop_target().unwrap();
    assert_eq!(target.types, names(&["text/plain", "image/png"]));
}

#[test]
fn an_embedder_that_gives_no_drags_ignores_the_protocol() {
    let mut terminal = Terminal::new(40, 5, Options::default());
    say(&mut terminal, "t=a;text/plain");
    say(&mut terminal, "t=q");
    say(&mut terminal, "t=r:x=1");
    assert_eq!(terminal.drop_target(), None);
    assert_eq!(terminal.take_replies(), b"");
    assert_eq!(terminal.take_drop_requests(), []);
}

#[test]
fn a_query_is_answered_as_it_ended() {
    let mut terminal = terminal();
    say(&mut terminal, "t=q");
    assert_eq!(terminal.take_replies(), b"\x1b]72;t=q;T=1\x1b\\");
    feed(&mut terminal, "\x1b]72;t=q:i=9\x07");
    assert_eq!(terminal.take_replies(), b"\x1b]72;t=q:i=9;T=1\x07");
}

#[test]
fn the_ask_goes_with_the_command_and_at_a_reset() {
    let mut terminal = terminal();
    // The shell's own ask stays at its prompt.
    say(&mut terminal, "t=a");
    feed(&mut terminal, "\x1b]133;A\x07$ \x1b]133;B\x07");
    assert!(terminal.drop_target().is_some());
    for end in ["\x1b]133;D;1\x07", "\x1b]133;A\x07", "\x1bc"] {
        feed(&mut terminal, "\x1b]133;C\x07");
        say(&mut terminal, "t=a");
        say(&mut terminal, "t=r:x=1");
        assert!(terminal.drop_target().is_some(), "{end:?}");
        feed(&mut terminal, end);
        assert_eq!(terminal.drop_target(), None, "{end:?}");
        assert_eq!(terminal.take_drop_requests(), [], "{end:?}");
    }
    // The embedder gives the drags after a reset too, and what was dropped
    // for a program that went is not the next one's.
    say(&mut terminal, "t=a");
    assert_eq!(terminal.drop_target().unwrap().before, 3);
    assert!(terminal.forget_drops());
    assert!(!terminal.forget_drops());
    say(&mut terminal, "t=a");
    assert_eq!(terminal.drop_target().unwrap().before, 4);
}

#[test]
fn an_archive_asks_for_nothing() {
    let mut terminal = terminal();
    terminal.set_reading_archive(true);
    say(&mut terminal, "t=a");
    assert_eq!(terminal.drop_target(), None);
}

#[test]
fn a_drag_s_places_are_told() {
    let types = names(&["text/uri-list", "text/plain"]);
    let over = |dropped, copies, moves, types| DropMessage::Over {
        dropped,
        cell: (3, 4),
        pixel: (35, 90),
        copies,
        moves,
        types,
    };
    assert_eq!(
        told(over(false, true, false, &types), 0),
        "\x1b]72;t=m:x=3:y=4:X=35:Y=90:o=1:m=0;text/uri-list text/plain\x1b\\"
    );
    assert_eq!(
        told(over(false, false, true, &[]), 6),
        "\x1b]72;t=m:x=3:y=4:X=35:Y=90:o=2:i=6\x1b\\"
    );
    assert_eq!(
        told(over(true, true, true, &types), 6),
        "\x1b]72;t=M:x=3:y=4:X=35:Y=90:o=3:i=6:m=0;text/uri-list text/plain\x1b\\"
    );
    assert_eq!(told(DropMessage::Left, 0), "\x1b]72;t=m:x=-1:y=-1\x1b\\");
}

#[test]
fn an_answer_names_its_request_and_what_its_data_is() {
    let file = DropRequest::File { index: 1, file: 2 };
    let entry = DropRequest::Entry {
        folder: 5,
        entry: 7,
    };
    for (request, data, keys) in [
        (DropRequest::Type { index: 2 }, DropData::Bytes, "x=2"),
        (
            DropRequest::Type { index: 1 },
            DropData::RemoteFiles,
            "x=1:X=1",
        ),
        (file, DropData::Bytes, "x=1:y=2"),
        (file, DropData::Folder(4), "x=1:y=2:X=4"),
        (file, DropData::Link { folder: None }, "x=1:y=2:X=1"),
        (
            entry,
            DropData::Link {
                folder: Some(false),
            },
            "x=7:Y=5:X=1:T=1",
        ),
        (
            entry,
            DropData::Link { folder: Some(true) },
            "x=7:Y=5:X=1:T=2",
        ),
    ] {
        let bytes = b"hello";
        assert_eq!(
            told(
                DropMessage::Data {
                    request,
                    data,
                    bytes
                },
                0
            ),
            format!("\x1b]72;t=r:{keys}:m=0;aGVsbG8=\x1b\\")
        );
        assert_eq!(
            told(DropMessage::End { request, data }, 0),
            format!("\x1b]72;t=r:{keys}\x1b\\")
        );
    }
    assert_eq!(
        told(
            DropMessage::Failed {
                request: entry,
                error: "ENOENT",
                text: "it is gone"
            },
            2
        ),
        "\x1b]72;t=R:x=7:Y=5:i=2:m=0;ENOENT:it is gone\x1b\\"
    );
    let too_many = DropRequest::TooMany { keys: [1, 2, 3] };
    assert_eq!(
        told(
            DropMessage::Failed {
                request: too_many,
                error: "EMFILE",
                text: "too many"
            },
            0
        ),
        "\x1b]72;t=R:x=1:y=2:Y=3:m=0;EMFILE:too many\x1b\\"
    );
}

#[test]
fn a_payload_goes_in_chunks_of_the_protocol_s_size() {
    let bytes: Vec<u8> = (0..CHUNK_OF_DATA + 1).map(|at| at as u8).collect();
    let out = told(
        DropMessage::Data {
            request: DropRequest::Type { index: 1 },
            data: DropData::Bytes,
            bytes: &bytes,
        },
        0,
    );
    let parts: Vec<&str> = out.split_terminator("\x1b\\").collect();
    let [first, last] = parts[..] else {
        panic!("{} chunks", parts.len());
    };
    let first = first.strip_prefix("\x1b]72;t=r:x=1:m=1;").unwrap();
    let last = last.strip_prefix("\x1b]72;t=r:x=1:m=0;").unwrap();
    assert_eq!(first.len(), CHUNK);
    let read = [first, last].map(|part| clipboard::decode(part.as_bytes()).unwrap());
    assert_eq!(read.concat(), bytes);
    // A list of more than a chunk is cut wherever the chunk ends.
    let types = vec!["a".repeat(CHUNK); 2];
    let out = told(
        DropMessage::Over {
            dropped: true,
            cell: (0, 0),
            pixel: (0, 0),
            copies: true,
            moves: false,
            types: &types,
        },
        0,
    );
    let parts: Vec<&str> = out
        .split_terminator("\x1b\\")
        .map(|part| part.split_once(";t=M:x=0:y=0:X=0:Y=0:o=1:").unwrap().1)
        .collect();
    assert_eq!(parts.len(), 3);
    assert!(parts[0].starts_with("m=1;") && parts[1].starts_with("m=1;"));
    assert_eq!(parts[2], "m=0;a");
    let list: String = parts.iter().map(|part| &part[4..]).collect();
    assert_eq!(list, types.join(" "));
}
