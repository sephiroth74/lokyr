//! What OSC 72 offers to drag from the terminal: only while the user
//! drags, piece by piece, within its bounds, and how the drag goes on.

use super::*;
use crate::parser::Parser;
use crate::terminal::{DropMessage, Options};

/// A terminal whose embedder gives its programs the drags, whose program
/// has something to drag.
fn terminal() -> Terminal {
    let mut terminal = Terminal::new(40, 5, Options::default());
    terminal.set_takes_drops(true);
    say(&mut terminal, "t=o:x=1");
    terminal
}

/// One that the user drags from, too.
fn pulled() -> Terminal {
    let mut terminal = terminal();
    assert!(terminal.pull_drag());
    terminal
}

/// One whose program offers `types`, and asks for the drag to start.
fn asked(types: &str) -> Terminal {
    let mut terminal = pulled();
    say(&mut terminal, &format!("t=o:o=3;{types}"));
    say(&mut terminal, "t=P:x=-1");
    assert!(matches!(
        terminal.take_drag_requests()[..],
        [DragRequest::Start(_)]
    ));
    terminal
}

/// One whose drag of two types goes on, the first to ask for.
fn going() -> Terminal {
    let mut terminal = asked("text/a text/b");
    assert!(terminal.start_drag(&[0], 0));
    terminal
}

/// One whose program is still to be told that its offer was refused.
fn terminal_refused() -> Terminal {
    let mut terminal = terminal();
    say(&mut terminal, "t=o:o=1;a/b");
    assert_eq!(terminal.drags.requests.len(), 1);
    terminal
}

fn feed(terminal: &mut Terminal, bytes: &str) {
    Parser::new().advance(terminal, bytes.as_bytes());
}

/// `fields` of OSC 72, fed.
fn say(terminal: &mut Terminal, fields: &str) {
    feed(terminal, &format!("\x1b]72;{fields}\x1b\\"));
}

/// What the program is to be told of its refusals since the last call.
fn replies(terminal: &mut Terminal) -> String {
    assert_eq!(terminal.take_replies(), b"");
    let client = terminal.drags.source.as_ref().map_or(0, |of| of.client);
    let mut out = Vec::new();
    terminal.drags.requests.retain(|request| {
        if let &DragRequest::Refused { error, text } = request {
            DragMessage::Refused { error, text }.encode(client, &mut out);
        }
        !matches!(request, DragRequest::Refused { .. })
    });
    String::from_utf8(out).unwrap()
}

/// The error's name that the terminal answered alone since the last call.
fn error(terminal: &mut Terminal) -> String {
    let told = replies(terminal);
    let told = told
        .strip_prefix("\x1b]72;t=E:y=0;")
        .unwrap_or_else(|| panic!("no error in {told:?}"));
    let (error, text) = told.split_once(':').unwrap();
    assert_eq!(text.matches('\x1b').count(), 1, "one reply: {text:?}");
    error.to_owned()
}

/// The offer that the program asks to start.
fn offer(terminal: &mut Terminal) -> DragOffer {
    let mut requests = terminal.take_drag_requests();
    match requests.pop() {
        Some(DragRequest::Start(offer)) if requests.is_empty() => offer,
        other => panic!("no offer alone: {requests:?} {other:?}"),
    }
}

/// `bytes`, in base64.
fn text64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::new();
    for chunk in bytes.chunks(3) {
        let bits = chunk
            .iter()
            .chain([&0, &0])
            .take(3)
            .fold(0_u32, |bits, &byte| bits << 8 | u32::from(byte));
        for at in 0..4 {
            text.push(if at <= chunk.len() {
                char::from(ALPHABET[(bits >> (18 - 6 * at)) as usize & 63])
            } else {
                '='
            });
        }
    }
    text
}

#[test]
fn a_program_tells_that_it_has_something_to_drag_and_no_longer() {
    let mut terminal = Terminal::new(40, 5, Options::default());
    terminal.set_takes_drops(true);
    assert_eq!(terminal.drag_source(), None);
    assert!(!terminal.pull_drag());
    say(&mut terminal, "t=o:x=1:i=9;1:abc");
    assert_eq!(
        terminal.drag_source(),
        Some(&DragSource {
            client: 9,
            machine: Some("1:abc".to_owned()),
        })
    );
    say(&mut terminal, "t=o:x=1");
    assert_eq!(terminal.drag_source(), Some(&DragSource::default()));
    say(&mut terminal, "t=o:x=2");
    assert_eq!(terminal.drag_source(), None);
    assert_eq!(terminal.take_drag_requests(), []);
    assert_eq!(replies(&mut terminal), "");
}

#[test]
fn an_offer_of_no_drag_of_the_user_s_is_refused_once() {
    let mut terminal = terminal();
    say(&mut terminal, "t=o:o=1;text/plain");
    assert_eq!(error(&mut terminal), "EPERM");
    say(&mut terminal, &format!("t=p:x=0;{}", text64(b"no")));
    say(&mut terminal, "t=p:x=0");
    say(&mut terminal, "t=P:x=-1");
    assert_eq!(replies(&mut terminal), "", "told already");
    assert_eq!(terminal.take_drag_requests(), []);
    // The next one, once the user drags, is taken.
    assert!(terminal.pull_drag());
    say(&mut terminal, "t=o:o=1;text/plain");
    say(&mut terminal, "t=P:x=-1");
    assert_eq!(offer(&mut terminal).types.len(), 1);
    assert_eq!(replies(&mut terminal), "");
}

#[test]
fn a_program_of_nothing_to_drag_offers_nothing() {
    let mut terminal = Terminal::new(40, 5, Options::default());
    terminal.set_takes_drops(true);
    say(&mut terminal, "t=o:o=1;text/plain");
    say(&mut terminal, "t=P:x=-1");
    assert_eq!(replies(&mut terminal), "");
    assert_eq!(terminal.take_drag_requests(), []);
}

#[test]
fn an_offer_is_taken_of_its_types_its_data_and_its_pictures() {
    let mut terminal = pulled();
    say(&mut terminal, "t=o:o=3;text/uri-list text/plain a/b");
    // In chunks of any length, padded or not, of no whole group.
    let data = text64(b"file:///tmp/a\r\n");
    say(&mut terminal, &format!("t=p:x=0:m=1;{}", &data[..5]));
    say(&mut terminal, &format!("m=1;{}", &data[5..7]));
    say(&mut terminal, &format!("m=0;{}", &data[7..]));
    say(&mut terminal, "t=p:x=0");
    say(&mut terminal, "t=p:x=2;YQ");
    say(&mut terminal, "t=p:x=-1:y=0:X=6:Y=4:o=0;aGkJeW91");
    say(
        &mut terminal,
        &format!("t=p:x=-2:y=24:X=2:Y=1;{}", text64(&[1, 2, 3, 4, 5, 6])),
    );
    say(&mut terminal, "t=P:x=1");
    say(&mut terminal, "t=P:x=-1");
    assert_eq!(
        offer(&mut terminal),
        DragOffer {
            copies: true,
            moves: true,
            types: vec![
                (
                    "text/uri-list".to_owned(),
                    Some(b"file:///tmp/a\r\n".to_vec())
                ),
                ("text/plain".to_owned(), None),
                ("a/b".to_owned(), Some(b"a".to_vec())),
            ],
            pictures: vec![
                DragPicture::Text {
                    text: "hi you".to_owned(),
                    size: (6, 4),
                },
                DragPicture::Pixels {
                    width: 2,
                    height: 1,
                    rgba: vec![1, 2, 3, 255, 4, 5, 6, 255],
                },
            ],
            shown: 1,
        }
    );
    assert_eq!(replies(&mut terminal), "");
}

#[test]
fn an_offer_tells_whether_it_is_copied_or_moved() {
    for (actions, copies, moves) in [(1, true, false), (2, false, true), (3, true, true)] {
        let mut terminal = pulled();
        say(&mut terminal, &format!("t=o:o={actions};a/b"));
        say(&mut terminal, "t=P:x=-1");
        let offer = offer(&mut terminal);
        assert_eq!((offer.copies, offer.moves), (copies, moves));
    }
    for actions in [0, 4, -1] {
        let mut terminal = pulled();
        say(&mut terminal, &format!("t=o:o={actions};a/b"));
        assert_eq!(error(&mut terminal), "EINVAL");
    }
}

#[test]
fn an_offer_of_no_types_or_of_strange_ones_is_refused() {
    let many = "a/b ".repeat(MOST_TYPES + 1);
    for (list, told) in [
        ("", "EINVAL"),
        ("  ", "EINVAL"),
        ("a/b c/\u{e9}", "EINVAL"),
        (many.as_str(), "EFBIG"),
    ] {
        let mut terminal = pulled();
        say(&mut terminal, &format!("t=o:o=1;{list}"));
        assert_eq!(error(&mut terminal), told, "{list:?}");
        say(&mut terminal, "t=P:x=-1");
        assert_eq!(replies(&mut terminal), "");
        assert_eq!(terminal.take_drag_requests(), []);
    }
    // As many as there may be.
    let mut terminal = pulled();
    say(
        &mut terminal,
        &format!("t=o:o=1;{}", "a/b ".repeat(MOST_TYPES)),
    );
    assert_eq!(replies(&mut terminal), "");
    // A list past the most that one takes, in chunks.
    let mut terminal = pulled();
    let list = "a".repeat(4096);
    for _ in 0..=super::super::drops::MOST_LIST / 4096 {
        say(&mut terminal, &format!("t=o:o=1:m=1;{list}"));
    }
    say(&mut terminal, "m=0");
    assert_eq!(error(&mut terminal), "EFBIG");
}

#[test]
fn what_is_sent_ahead_is_bound_and_well_formed() {
    let most = text64(&[7; MOST_DRAG_DATA]);
    for (fields, told) in [
        ("t=p:x=0;a!b".to_owned(), "EINVAL"),
        ("t=p:x=2;YQ==".to_owned(), "EINVAL"),
        (format!("t=p:x=0;{most}YQ=="), "EFBIG"),
    ] {
        let mut terminal = pulled();
        say(&mut terminal, "t=o:o=1;a/b c/d");
        say(&mut terminal, &fields);
        assert_eq!(error(&mut terminal), told, "{fields}");
        // What is left of the offer is skipped.
        say(&mut terminal, "t=p:x=0;!");
        say(&mut terminal, "t=P:x=-1");
        assert_eq!(replies(&mut terminal), "");
        assert_eq!(terminal.take_drag_requests(), []);
    }
    // The bound is of all the types together, and just what fits is taken.
    let mut terminal = pulled();
    say(&mut terminal, "t=o:o=1;a/b c/d");
    say(&mut terminal, &format!("t=p:x=0;{most}"));
    assert_eq!(replies(&mut terminal), "");
    say(&mut terminal, "t=p:x=1;YWJjZA==");
    assert_eq!(error(&mut terminal), "EFBIG");
    // Each piece counts once, and one that was padded is followed by the
    // next.
    let mut terminal = pulled();
    say(&mut terminal, "t=o:o=1;a/b");
    for _ in 0..MOST_DRAG_DATA / 2 {
        say(&mut terminal, "t=p:x=0;YQ==Yg==");
    }
    assert_eq!(replies(&mut terminal), "");
    say(&mut terminal, "t=P:x=-1");
    assert_eq!(
        offer(&mut terminal).types,
        [(
            "a/b".to_owned(),
            Some(b"ab".repeat(MOST_DRAG_DATA / 2).clone())
        )]
    );
}

#[test]
fn a_picture_is_of_its_size_and_within_the_bounds() {
    let png = |width: u32, height: u32| {
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend(width.to_be_bytes());
        png.extend(height.to_be_bytes());
        png.extend([8, 6, 0, 0, 0]);
        text64(&png)
    };
    for (picture, told) in [
        // Too few pixels, too many, a size of none.
        (format!("y=32:X=2:Y=1;{}", text64(&[0; 4])), "EINVAL"),
        (format!("y=32:X=1:Y=1;{}", text64(&[0; 8])), "EINVAL"),
        (format!("y=24:X=1:Y=1;{}", text64(&[0; 4])), "EINVAL"),
        (format!("y=24:X=1:Y=1;{}", text64(&[0; 6])), "EINVAL"),
        ("y=32:X=0:Y=1;".to_owned(), "EINVAL"),
        ("y=32:X=-1:Y=1;AAAA".to_owned(), "EINVAL"),
        // Sides past the most.
        (
            format!("y=32:X={}:Y=1;AAAA", MOST_PICTURE_SIDE + 1),
            "EFBIG",
        ),
        (format!("y=100;{}", png(1, MOST_PICTURE_SIDE + 1)), "EFBIG"),
        (format!("y=100;{}", png(0, 1)), "EINVAL"),
        // No PNG, and no format.
        ("y=100;AAAA".to_owned(), "EINVAL"),
        ("y=99:X=1:Y=1;AAAA".to_owned(), "EINVAL"),
    ] {
        let mut terminal = pulled();
        say(&mut terminal, "t=o:o=1;a/b");
        say(&mut terminal, &format!("t=p:x=-1:{picture}"));
        assert_eq!(replies(&mut terminal), "", "{picture}");
        say(&mut terminal, "t=P:x=-1");
        assert_eq!(error(&mut terminal), told, "{picture}");
        assert_eq!(terminal.take_drag_requests(), []);
    }
    // One before it is missing, more than there may be, too many bytes.
    let large = text64(&[0; MOST_PICTURE_BYTES + 1]);
    for (picture, told) in [
        ("x=-2:y=0;YQ==".to_owned(), "EINVAL"),
        (format!("x={}:y=0;YQ==", -1 - MOST_PICTURES as i64), "EFBIG"),
        (format!("x=-1:y=32:X=9:Y=9;{large}"), "EFBIG"),
        ("x=-1:y=0;a!".to_owned(), "EINVAL"),
    ] {
        let mut terminal = pulled();
        say(&mut terminal, "t=o:o=1;a/b");
        say(&mut terminal, &format!("t=p:{picture}"));
        assert_eq!(error(&mut terminal), told, "{picture}");
    }
    // Each piece of one counts once, and its sides may be the most.
    let mut terminal = pulled();
    say(&mut terminal, "t=o:o=1;a/b");
    let half = text64(&[0; MOST_PICTURE_BYTES / 2 - 16]);
    let side = u32::try_from(MOST_PICTURE_BYTES / 4 - 8).unwrap();
    say(
        &mut terminal,
        &format!("t=p:x=-1:y=32:X={side}:Y=1:m=1;{half}"),
    );
    say(&mut terminal, &format!("m=0;{half}"));
    let most = png(MOST_PICTURE_SIDE, MOST_PICTURE_SIDE);
    say(&mut terminal, &format!("t=p:x=-2:y=100;{most}"));
    say(&mut terminal, "t=P:x=-1");
    assert_eq!(offer(&mut terminal).pictures.len(), 2);
    // Those that are fine, in chunks too, the first's keys theirs.
    let mut terminal = pulled();
    say(&mut terminal, "t=o:o=1;a/b");
    say(&mut terminal, "t=p:x=-1:y=32:X=1:Y=1:m=1;AQI");
    say(&mut terminal, "m=0;DBA");
    say(&mut terminal, &format!("t=p:x=-2:y=100;{}", png(3, 4)));
    say(
        &mut terminal,
        &format!("t=p:x=-3:y=0;{}", text64(&[b'a'; 900])),
    );
    say(&mut terminal, "t=P:x=-1");
    let pictures = offer(&mut terminal).pictures;
    assert_eq!(
        pictures[0],
        DragPicture::Pixels {
            width: 1,
            height: 1,
            rgba: vec![1, 2, 3, 4],
        }
    );
    assert!(matches!(pictures[1], DragPicture::Png(_)));
    assert_eq!(
        pictures[2],
        DragPicture::Text {
            text: "a".repeat(900),
            // A size of none is the terminal's own.
            size: (1, 1),
        }
    );
}

#[test]
fn a_text_s_picture_is_cut_at_its_most() {
    let coming = Coming {
        format: 0,
        size: (0, 0),
        text: Base64::default(),
        bytes: vec![b'a'; MOST_TEXT + 1],
    };
    assert!(matches!(
        coming.whole(),
        Ok(DragPicture::Text { text, .. }) if text.len() == MOST_TEXT
    ));
    // Of no control character, nor space around.
    let coming = Coming {
        format: 0,
        size: (6, 4),
        text: Base64::default(),
        bytes: b"\x1b a\tfile\r\n".to_vec(),
    };
    let text = DragPicture::Text {
        text: "a file".to_owned(),
        size: (6, 4),
    };
    assert_eq!(coming.whole(), Ok(text));
}

#[test]
fn a_start_of_no_offer_is_refused() {
    let mut terminal = terminal();
    say(&mut terminal, "t=P:x=-1");
    assert_eq!(error(&mut terminal), "EINVAL");
    assert!(terminal.pull_drag());
    say(&mut terminal, "t=P:x=-1");
    assert_eq!(error(&mut terminal), "EINVAL");
    // The user's drag goes on for an offer that comes.
    say(&mut terminal, "t=o:o=1;a/b");
    say(&mut terminal, "t=P:x=-1");
    offer(&mut terminal);
}

#[test]
fn a_drag_that_the_user_let_go_of_is_refused_as_it_would_start() {
    let mut terminal = pulled();
    terminal.let_drag_go();
    say(&mut terminal, "t=o:o=1;a/b");
    assert_eq!(error(&mut terminal), "EPERM");
    // Within the offer, at its start.
    assert!(terminal.pull_drag());
    say(&mut terminal, "t=o:o=1;a/b");
    terminal.let_drag_go();
    say(&mut terminal, "t=p:x=0;YQ==");
    assert_eq!(replies(&mut terminal), "");
    say(&mut terminal, "t=P:x=-1");
    assert_eq!(error(&mut terminal), "EPERM");
    assert_eq!(terminal.take_drag_requests(), []);
    // One that goes on is the embedder's to end.
    let mut terminal = going();
    terminal.let_drag_go();
    assert!(terminal.end_drag());
}

#[test]
fn the_replies_tell_the_multiplexer_s_client() {
    let mut terminal = terminal();
    say(&mut terminal, "t=o:o=1:i=4;a/b");
    assert_eq!(
        replies(&mut terminal),
        "\x1b]72;t=E:y=0:i=4;EPERM:nothing is being dragged\x1b\\"
    );
    assert_eq!(terminal.drag_source().unwrap().client, 4);
    // An offer that tells none is of the same.
    say(&mut terminal, "t=o:o=1;a/b");
    assert_eq!(terminal.drag_source().unwrap().client, 4);
}

#[test]
fn the_refusals_that_wait_are_bound() {
    let mut terminal = terminal();
    for _ in 0..=MOST_REFUSALS {
        say(&mut terminal, "t=o:o=1;a/b");
    }
    assert_eq!(terminal.take_drag_requests().len(), MOST_REFUSALS);
}

#[test]
fn a_drag_starts_once_and_another_waits_for_its_end() {
    let mut terminal = asked("a/b");
    assert!(!terminal.pull_drag(), "one is asked for");
    assert!(terminal.start_drag(&[], 0));
    assert!(!terminal.start_drag(&[], 0));
    assert!(!terminal.pull_drag(), "one goes on");
    say(&mut terminal, "t=o:o=1;a/b");
    assert_eq!(error(&mut terminal), "EPERM");
    say(&mut terminal, "t=P:x=-1");
    assert_eq!(terminal.take_drag_requests(), []);
    assert!(terminal.end_drag());
    assert!(!terminal.end_drag());
    assert!(!terminal.start_drag(&[], 0));
    assert!(terminal.pull_drag());
    // Refused as it was asked for.
    let mut terminal = asked("a/b");
    assert!(terminal.end_drag());
    assert!(!terminal.start_drag(&[], 0));
}

#[test]
fn another_picture_shows_the_last_asked_alone() {
    let mut terminal = asked("a/b");
    say(&mut terminal, "t=P:x=1");
    say(&mut terminal, "t=P:x=0");
    assert_eq!(terminal.take_drag_requests(), [DragRequest::Show(0)]);
    assert!(terminal.start_drag(&[], 0));
    say(&mut terminal, "t=P:x=2");
    say(&mut terminal, "t=P:x=-2");
    assert_eq!(
        terminal.take_drag_requests(),
        [DragRequest::Show(usize::MAX)]
    );
    assert!(terminal.end_drag());
    say(&mut terminal, "t=P:x=1");
    assert_eq!(terminal.take_drag_requests(), []);
}

#[test]
fn the_data_that_is_asked_for_comes_as_it_does() {
    let mut terminal = going();
    // A first piece of nothing, which is no end, and one of no whole byte.
    say(&mut terminal, "t=e:y=0:m=1;");
    say(&mut terminal, "m=1;a");
    assert_eq!(terminal.take_drag_requests(), []);
    say(&mut terminal, "m=1;GVs");
    say(&mut terminal, "t=e:y=0:m=1;bG");
    // Of a type that was sent ahead, or of none, it is skipped.
    say(&mut terminal, "m=0;8=");
    say(&mut terminal, "t=e:y=1;YQ==");
    say(&mut terminal, "t=e:y=7;YQ==");
    say(&mut terminal, "t=e:y=0");
    say(&mut terminal, "t=e:y=0;YQ==");
    say(&mut terminal, "t=e:y=0");
    let data = |bytes: &[u8]| DragRequest::Data {
        index: 0,
        bytes: bytes.to_vec(),
    };
    assert_eq!(
        terminal.take_drag_requests(),
        [
            data(b"hel"),
            data(b"l"),
            data(b"o"),
            DragRequest::End { index: 0 }
        ]
    );
    assert_eq!(replies(&mut terminal), "");
}

#[test]
fn data_past_the_most_or_ill_formed_gives_the_drag_up() {
    let mut terminal = going();
    say(&mut terminal, "t=e:y=0;!");
    assert_eq!(error(&mut terminal), "EINVAL");
    assert_eq!(terminal.take_drag_requests(), [DragRequest::Cancel]);
    assert!(!terminal.end_drag());
    // What was sent ahead counts.
    let mut terminal = asked("a/b c/d");
    assert!(terminal.start_drag(&[1], MOST_DRAG_DATA - 1));
    say(&mut terminal, "t=e:y=1;YQ==");
    assert_eq!(replies(&mut terminal), "");
    say(&mut terminal, "t=e:y=1;YQ==");
    assert_eq!(error(&mut terminal), "EFBIG");
    assert!(matches!(
        terminal.take_drag_requests()[..],
        [DragRequest::Data { .. }, DragRequest::Cancel]
    ));
}

#[test]
fn a_program_fails_of_a_type_or_gives_its_drag_up() {
    let mut terminal = going();
    say(&mut terminal, "t=E:y=0;EIO");
    say(&mut terminal, "t=E:y=0;EIO");
    say(&mut terminal, "t=E:y=1;EIO");
    assert_eq!(
        terminal.take_drag_requests(),
        [DragRequest::Failed { index: 0 }]
    );
    for all in ["t=E:y=-1", "t=E;EIO"] {
        let mut terminal = going();
        say(&mut terminal, all);
        assert_eq!(terminal.take_drag_requests(), [DragRequest::Cancel]);
        assert!(!terminal.end_drag(), "{all}");
        say(&mut terminal, all);
        assert_eq!(terminal.take_drag_requests(), [], "over already");
        // As it is asked for.
        let mut terminal = asked("a/b");
        say(&mut terminal, all);
        assert_eq!(terminal.take_drag_requests(), [DragRequest::Cancel]);
        // As it is offered: nothing starts of what is left.
        let mut terminal = pulled();
        say(&mut terminal, "t=o:o=1;a/b");
        say(&mut terminal, all);
        say(&mut terminal, "t=P:x=-1");
        assert_eq!(terminal.take_drag_requests(), []);
        assert_eq!(replies(&mut terminal), "");
    }
}

#[test]
fn data_before_the_drag_starts_gives_it_up_and_after_its_end_is_skipped() {
    let mut terminal = asked("a/b");
    say(&mut terminal, "t=e:y=0;YQ==");
    assert_eq!(error(&mut terminal), "EINVAL");
    assert_eq!(terminal.take_drag_requests(), [DragRequest::Cancel]);
    let mut terminal = pulled();
    say(&mut terminal, "t=o:o=1;a/b");
    say(&mut terminal, "t=e:y=0;YQ==");
    assert_eq!(error(&mut terminal), "EINVAL");
    assert_eq!(terminal.take_drag_requests(), []);
    let mut terminal = going();
    assert!(terminal.end_drag());
    say(&mut terminal, "t=e:y=0;YQ==");
    say(&mut terminal, "t=E:y=0;EIO");
    assert_eq!(replies(&mut terminal), "");
    assert_eq!(terminal.take_drag_requests(), []);
}

#[test]
fn the_drag_goes_with_the_program() {
    for gone in ["\x1b]133;D\x1b\\", "\x1bc", "\x1b]72;t=o:x=2\x1b\\"] {
        for mut terminal in [asked("a/b"), going()] {
            feed(&mut terminal, "\x1b]133;C\x1b\\");
            feed(&mut terminal, gone);
            assert_eq!(terminal.drag_source(), None, "{gone:?}");
            assert_eq!(terminal.take_drag_requests(), [DragRequest::Cancel]);
            assert!(!terminal.end_drag());
        }
    }
    // One not started yet goes of nothing to tell.
    let mut terminal = pulled();
    say(&mut terminal, "t=o:o=1;a/b");
    terminal.forget_drops();
    assert_eq!(terminal.take_drag_requests(), []);
    // Nor is it told of its refusal, which the shell would read.
    let mut terminal = terminal_refused();
    say(&mut terminal, "t=o:x=2");
    assert_eq!(terminal.take_drag_requests(), []);
    // The end of a program's ask for the drops leaves its drag.
    let mut terminal = going();
    say(&mut terminal, "t=a;a/b");
    say(&mut terminal, "t=A");
    assert!(terminal.drag_source().is_some());
    assert!(terminal.end_drag());
}

#[test]
fn a_message_tells_how_the_drag_goes() {
    let told = |message: DragMessage<'_>, client| {
        let mut out = Vec::new();
        message.encode(client, &mut out);
        String::from_utf8(out).unwrap()
    };
    let pulled = DragMessage::Pulled {
        cell: (3, 4),
        pixel: (33, 80),
    };
    let ended = |taken, action| DragMessage::Ended { taken, action };
    for (message, client, text) in [
        (pulled, 0, "t=o:x=3:y=4:X=33:Y=80"),
        (pulled, 5, "t=o:x=3:y=4:X=33:Y=80:i=5"),
        (DragMessage::Started, 0, "t=E;OK"),
        (DragMessage::Started, 5, "t=E:i=5;OK"),
        (
            DragMessage::Refused {
                error: "EPERM",
                text: "no",
            },
            5,
            "t=E:y=0:i=5;EPERM:no",
        ),
        (DragMessage::Dropped, 0, "t=e:x=3"),
        (ended(false, None), 0, "t=e:x=4:y=1"),
        (ended(false, Some(DropAction::Copy)), 0, "t=e:x=4:y=1"),
        (ended(true, None), 0, "t=e:x=4:y=0"),
        (ended(true, Some(DropAction::Copy)), 0, "t=e:x=4:y=0:o=1"),
        (ended(true, Some(DropAction::Move)), 0, "t=e:x=4:y=0:o=2"),
        (DragMessage::Wanted { index: 2 }, 0, "t=e:x=5:y=2"),
    ] {
        assert_eq!(told(message, client), format!("\x1b]72;{text}\x1b\\"));
    }
}

#[test]
fn a_list_of_urls_tells_its_files_and_its_links() {
    let file = |host: &str, path: &str| Listed::File {
        host: host.to_owned(),
        path: path.as_bytes().to_vec(),
    };
    let url = |url: &str| Listed::Url(url.to_owned());
    assert_eq!(
        uri_list(
            b"# a comment\r\nfile:///a%20b\r\n\r\nFILE://host/c\nfile:/d\r\n\
              file://none\r\nfile:e\r\nfile:///f%00g\r\n https://x.y/z?a#b \r\n\
              no url\r\n1a:b\r\nh\xc3\xa9:x\r\nmailto:a@b.c\r\nhttp://a b\r\n:x\r\n"
        ),
        [
            file("", "/a b"),
            file("host", "/c"),
            file("", "/d"),
            url("https://x.y/z?a#b"),
            url("mailto:a@b.c"),
        ]
    );
    assert_eq!(uri_list(b""), []);
}

#[test]
fn a_drop_and_a_drag_go_side_by_side() {
    let mut terminal = going();
    say(&mut terminal, "t=a;a/b");
    assert!(terminal.drop_target().is_some());
    say(&mut terminal, "t=e:y=0;YQ==");
    assert_eq!(terminal.take_drag_requests().len(), 1);
    let mut out = Vec::new();
    DropMessage::Left.encode(0, &mut out);
    assert!(out.starts_with(b"\x1b]72;t=m"));
}
