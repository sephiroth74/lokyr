//! Placements relative to another's: where they show, what moves them and
//! what takes them away.

use super::*;
use crate::terminal::{MOST_PLACEMENTS, Options, Snapshot};

/// A terminal of 20 by 6 cells of 10 by 20 pixels that keeps the images 1
/// to 9, of 2 columns and 1 row each.
fn made() -> Terminal {
    let mut terminal = Terminal::new(20, 6, Options::default());
    terminal.set_cell_size(10, 20);
    for id in 1..=9 {
        keep(&mut terminal, id);
    }
    terminal
}

/// Keeps the image `id`, of 20 by 20 pixels.
fn keep(terminal: &mut Terminal, id: u32) {
    let pixels = "AAAA".repeat(20 * 20);
    assert_eq!(
        run(terminal, &format!("a=t,f=24,s=20,v=20,i={id};{pixels}")),
        "OK"
    );
}

/// What the terminal replies to the graphics command `command`, past its
/// keys; a command that names no image has no reply.
fn run(terminal: &mut Terminal, command: &str) -> String {
    terminal.feed(format!("\x1b_G{command}\x1b\\").as_bytes());
    let reply = String::from_utf8(terminal.take_replies()).unwrap();
    let reply = reply.split_once(';').map_or("", |(_, told)| told);
    reply.trim_end_matches("\x1b\\").to_owned()
}

/// The placements that the view shows, by their images' ids: each one's
/// column and row.
fn shown(terminal: &mut Terminal) -> Vec<(u32, u16, i32)> {
    let mut snapshot = Snapshot::default();
    terminal.snapshot(&mut snapshot);
    let mut shown: Vec<_> = snapshot
        .images()
        .iter()
        .map(|placed| (placed.image.id, placed.column, placed.row))
        .collect();
    shown.sort_unstable();
    shown
}

#[test]
fn a_placement_is_cells_from_its_parent_and_moves_with_it() {
    let mut terminal = made();
    terminal.feed(b"\x1b[3;5H");
    assert_eq!(run(&mut terminal, "a=p,i=1,p=7,C=1"), "OK");
    // Of the parent's number, and of none its image's first; relative to
    // one that is relative. The cursor stays, whatever `C` tells.
    assert_eq!(run(&mut terminal, "a=p,i=2,P=1,Q=7,H=3,V=2"), "OK");
    assert_eq!(run(&mut terminal, "a=p,i=3,P=2,H=-4,V=-3"), "OK");
    let placed = [(1, 4, 2), (2, 7, 4), (3, 3, 1)];
    assert_eq!(shown(&mut terminal), placed);
    assert_eq!((terminal.cursor().x, terminal.cursor().y), (4, 2));
    // One transmitted and displayed at once.
    let pixel = "a=T,f=24,s=1,v=1,i=20,P=3,H=1;AAAA";
    assert_eq!(run(&mut terminal, pixel), "OK");
    assert_eq!(shown(&mut terminal)[3], (20, 4, 1));
    // Two rows up, into the scrollback: each with its parent, above the
    // view too.
    terminal.feed(b"\x1b[6;1H\n\n");
    let moved = [(1, 4, 0), (2, 7, 2)];
    assert_eq!(shown(&mut terminal), moved);
    terminal.scroll_viewport(crate::terminal::Scroll::Up(2));
    assert_eq!(shown(&mut terminal)[..3], placed);
}

#[test]
fn a_placement_left_of_the_screen_shows_the_part_that_is_on_it() {
    let mut terminal = made();
    assert_eq!(run(&mut terminal, "a=p,i=1,C=1"), "OK");
    let images = |terminal: &mut Terminal| {
        let mut snapshot = Snapshot::default();
        terminal.snapshot(&mut snapshot);
        let images = snapshot.images().iter().filter(|it| it.image.id == 2);
        images
            .map(|it| (it.column, it.columns, it.source.map(|s| (s.x, s.width))))
            .collect::<Vec<_>>()
    };
    // Its second column, of pixels 10 to 20.
    assert_eq!(run(&mut terminal, "a=p,i=2,p=1,P=1,H=-1"), "OK");
    assert_eq!(images(&mut terminal), [(0, 1, Some((10, 10)))]);
    // Of 4 columns by its own size, and a part of its pixels.
    assert_eq!(
        run(
            &mut terminal,
            "a=p,i=2,p=1,P=1,H=-3,c=4,r=1,x=4,y=0,w=16,h=20"
        ),
        "OK"
    );
    assert_eq!(images(&mut terminal), [(0, 1, Some((16, 4)))]);
    // The last column shows it, past either side nothing does, however
    // far: it goes with its parent all the same.
    for (right, shows) in [(19, true), (20, false), (-2, false), (i32::MIN, false)] {
        assert_eq!(
            run(&mut terminal, &format!("a=p,i=2,p=1,P=1,H={right},V=0")),
            "OK"
        );
        assert_eq!(!images(&mut terminal).is_empty(), shows, "{right}");
    }
    for down in [i32::MIN, -1, 6, i32::MAX] {
        assert_eq!(
            run(&mut terminal, &format!("a=p,i=2,p=1,P=1,V={down}")),
            "OK"
        );
        assert_eq!(images(&mut terminal), [], "{down}");
    }
    assert_eq!(terminal.images.relative, 1);
}

#[test]
fn the_part_of_a_placement_on_the_screen_keeps_its_scale() {
    let source = |x, width| Source {
        x,
        y: 3,
        width,
        height: 40,
    };
    // Stretched over 8 columns of 10 pixels: 2 of the image's a column.
    assert_eq!(
        cut_left(3, (8, 2), (source(5, 16), false), (10, 20)),
        Some((5, source(11, 10)))
    );
    // Its proportions kept, as tall as its 2 rows of 20 pixels, so of 16
    // of its 80 pixels' width: gone past 16.
    assert_eq!(
        cut_left(1, (8, 2), (source(5, 16), true), (10, 20)),
        Some((7, source(15, 6)))
    );
    assert_eq!(cut_left(2, (8, 2), (source(5, 16), true), (10, 20)), None);
    assert_eq!(cut_left(8, (8, 2), (source(5, 16), false), (10, 20)), None);
    // None of its pixels left at the cut.
    assert_eq!(cut_left(2, (8, 2), (source(5, 20), true), (10, 20)), None);
}

#[test]
fn a_parent_that_is_not_there_is_refused() {
    const NONE: &str = "ENOPARENT:no such parent placement";
    let mut terminal = made();
    assert_eq!(run(&mut terminal, "a=p,i=1,p=7,C=1"), "OK");
    // No image, an image of no placement, and a number that none has.
    for parent in ["P=50", "P=3", "P=1,Q=8"] {
        assert_eq!(run(&mut terminal, &format!("a=p,i=2,{parent}")), NONE);
    }
    // The other screen's.
    terminal.feed(b"\x1b[?1049h");
    assert_eq!(run(&mut terminal, "a=p,i=2,P=1"), NONE);
    terminal.feed(b"\x1b[?1049l");
    assert_eq!(run(&mut terminal, "a=p,i=2,P=1"), "OK");
    // An image that is not kept, and a part of no pixels.
    assert_eq!(run(&mut terminal, "a=p,i=50,P=1"), "ENOENT:no such image");
    assert_eq!(
        run(&mut terminal, "a=p,i=3,P=1,x=20"),
        "EINVAL:the image does not place there"
    );
    // A sixel image, which text cuts into others.
    terminal.feed(b"\x1b[1;1H\x1bPq~~~~\x1b\\");
    let sixel = *terminal.kept_images().0.last().unwrap();
    assert_eq!(shown(&mut terminal).last().unwrap().0, sixel);
    assert_eq!(run(&mut terminal, &format!("a=p,i=3,P={sixel}")), NONE);
    assert_eq!(terminal.images.relative, 1);
}

#[test]
fn a_chain_turns_round_nowhere_and_is_of_eight_parents_at_most() {
    const ROUND: &str = "ECYCLE:the placement would be relative to itself";
    const DEEP: &str = "ETOODEEP:too many parents";
    let mut terminal = made();
    assert_eq!(run(&mut terminal, "a=p,i=1,p=1,C=1"), "OK");
    assert_eq!(run(&mut terminal, "a=p,i=1,p=1,P=1,Q=1"), ROUND);
    for id in 2..=9 {
        let parent = id - 1;
        let child = format!("a=p,i={id},p=1,P={parent},Q=1,H=1");
        assert_eq!(run(&mut terminal, &child), "OK", "{id}");
    }
    assert_eq!(run(&mut terminal, "a=p,i=1,p=2,P=9,H=1"), DEEP);
    assert_eq!(run(&mut terminal, "a=p,i=1,p=1,P=9"), ROUND);
    assert_eq!(run(&mut terminal, "a=p,i=3,p=1,P=5"), ROUND);
    let chain: Vec<_> = (1..=9).map(|id| (id, id as u16 - 1, 0)).collect();
    assert_eq!(shown(&mut terminal), chain);
    // A chain of three under another's parents: those below it count.
    let mut terminal = made();
    assert_eq!(run(&mut terminal, "a=p,i=1,p=1,C=1"), "OK");
    for id in 2..=6 {
        let parent = id - 1;
        run(&mut terminal, &format!("a=p,i={id},p=1,P={parent},V=1"));
    }
    assert_eq!(run(&mut terminal, "a=p,i=7,p=1,C=1"), "OK");
    assert_eq!(run(&mut terminal, "a=p,i=8,p=1,P=7,H=2"), "OK");
    assert_eq!(run(&mut terminal, "a=p,i=9,p=1,P=8,H=2"), "OK");
    let before = shown(&mut terminal);
    // Of 5, 1 and 2 more; of 6, one too many, which changes nothing.
    assert_eq!(run(&mut terminal, "a=p,i=1,p=9,P=6"), "OK");
    run(&mut terminal, "a=d,d=i,i=1,p=9");
    assert_eq!(run(&mut terminal, "a=p,i=7,p=1,P=6"), "OK");
    assert_eq!(run(&mut terminal, "a=p,i=7,p=1,C=1"), "OK");
    assert_eq!(shown(&mut terminal), before);
    assert_eq!(run(&mut terminal, "a=p,i=1,p=9,P=9,H=2"), "OK");
    assert_eq!(run(&mut terminal, "a=p,i=7,p=1,P=6"), DEEP);
    assert_eq!(run(&mut terminal, "a=p,i=7,p=1,P=5"), "OK");
}

#[test]
fn a_placement_goes_with_its_parent_and_its_image_with_its_last() {
    let group = |terminal: &mut Terminal| {
        assert_eq!(run(terminal, "a=p,i=1,p=1,C=1"), "OK");
        assert_eq!(run(terminal, "a=p,i=2,P=1,V=1"), "OK");
        assert_eq!(run(terminal, "a=p,i=3,P=2,V=1"), "OK");
        // Another of the last one's, relative to none.
        assert_eq!(run(terminal, "a=p,i=4,C=1"), "OK");
        assert_eq!(run(terminal, "a=p,i=4,P=1,V=3"), "OK");
    };
    // A deletion of the parent that keeps its image: the images that went
    // with it have no other placement, but the fourth.
    let mut terminal = made();
    group(&mut terminal);
    run(&mut terminal, "a=d,d=i,i=1");
    assert_eq!(shown(&mut terminal), [(4, 0, 0)]);
    assert_eq!(terminal.kept_images().0, [1, 4, 5, 6, 7, 8, 9]);
    // The parent's image transmitted again.
    let mut terminal = made();
    group(&mut terminal);
    keep(&mut terminal, 1);
    assert_eq!(shown(&mut terminal), [(4, 0, 0)]);
    assert_eq!(terminal.kept_images().0, [1, 4, 5, 6, 7, 8, 9]);
    // One of the middle: its parent stays.
    let mut terminal = made();
    group(&mut terminal);
    run(&mut terminal, "a=d,d=i,i=2");
    assert_eq!(shown(&mut terminal), [(1, 0, 0), (4, 0, 0), (4, 0, 3)]);
    // Every one that shows, named itself: their images stay.
    let mut terminal = made();
    group(&mut terminal);
    run(&mut terminal, "a=d");
    assert_eq!(shown(&mut terminal), []);
    assert_eq!(terminal.kept_images().0.len(), 9);
    assert_eq!(terminal.images.relative, 0);
}

#[test]
fn a_placement_goes_as_its_parent_s_text_leaves() {
    const LOST: &str = "ENOPARENT:no such parent placement";
    // A clearing of the scrollback that holds the parent takes its child,
    // though it shows on the screen, and is no one's parent at once.
    let mut terminal = made();
    assert_eq!(run(&mut terminal, "a=p,i=1,C=1"), "OK");
    assert_eq!(run(&mut terminal, "a=p,i=2,P=1,V=5"), "OK");
    terminal.feed(b"\x1b[6;1H\n\n");
    assert_eq!(shown(&mut terminal), [(2, 0, 3)]);
    terminal.feed(b"\x1b[3J");
    assert_eq!(run(&mut terminal, "a=p,i=3,P=1"), LOST);
    assert_eq!(shown(&mut terminal), []);
    assert_eq!(terminal.kept_images().0, [1, 3, 4, 5, 6, 7, 8, 9]);
    // The alternate screen's go as it is left, the primary's stay.
    let mut terminal = made();
    assert_eq!(run(&mut terminal, "a=p,i=1,C=1"), "OK");
    assert_eq!(run(&mut terminal, "a=p,i=2,P=1,V=2"), "OK");
    terminal.feed(b"\x1b[?1049h\x1b[H");
    assert_eq!(run(&mut terminal, "a=p,i=3,C=1"), "OK");
    assert_eq!(run(&mut terminal, "a=p,i=4,P=3,V=1"), "OK");
    assert_eq!(shown(&mut terminal), [(3, 0, 0), (4, 0, 1)]);
    terminal.feed(b"\x1b[?1049l");
    assert_eq!(shown(&mut terminal), [(1, 0, 0), (2, 0, 2)]);
    assert_eq!(terminal.images.relative, 1);
    // An erase of the screen takes the rows under a child too into the
    // scrollback.
    terminal.feed(b"\x1b[2J");
    assert_eq!(shown(&mut terminal), []);
    terminal.scroll_viewport(crate::terminal::Scroll::Up(3));
    assert_eq!(shown(&mut terminal), [(1, 0, 0), (2, 0, 2)]);
}

#[test]
fn a_parent_placed_again_of_its_number_keeps_its_children() {
    let mut terminal = made();
    assert_eq!(run(&mut terminal, "a=p,i=1,p=1,C=1"), "OK");
    assert_eq!(run(&mut terminal, "a=p,i=2,p=1,P=1,H=2"), "OK");
    assert_eq!(run(&mut terminal, "a=p,i=3,P=2,H=2"), "OK");
    terminal.feed(b"\x1b[3;2H");
    assert_eq!(run(&mut terminal, "a=p,i=1,p=1,C=1"), "OK");
    assert_eq!(shown(&mut terminal), [(1, 1, 2), (2, 3, 2), (3, 5, 2)]);
    // A child of its number too, elsewhere, then relative to none.
    assert_eq!(run(&mut terminal, "a=p,i=2,p=1,P=1,V=1"), "OK");
    assert_eq!(shown(&mut terminal), [(1, 1, 2), (2, 1, 3), (3, 3, 3)]);
    assert_eq!(run(&mut terminal, "a=p,i=2,p=1,C=1"), "OK");
    run(&mut terminal, "a=d,d=i,i=1");
    assert_eq!(shown(&mut terminal), [(2, 1, 2), (3, 3, 2)]);
    assert_eq!(terminal.images.relative, 1);
}

#[test]
fn a_deletion_at_a_cell_takes_the_placements_that_show_there() {
    let mut terminal = made();
    terminal.feed(b"\x1b[2;1H");
    assert_eq!(run(&mut terminal, "a=p,i=1,C=1"), "OK");
    assert_eq!(run(&mut terminal, "a=p,i=2,P=1,H=5,V=2"), "OK");
    // Its second column alone, the first of the screen.
    assert_eq!(run(&mut terminal, "a=p,i=3,P=1,H=-1,V=1"), "OK");
    // The cursor's cell is neither's, though they came there.
    run(&mut terminal, "a=d,d=p,x=1,y=4");
    assert_eq!(shown(&mut terminal).len(), 3);
    run(&mut terminal, "a=d,d=p,x=7,y=4");
    assert_eq!(shown(&mut terminal), [(1, 0, 1), (3, 0, 2)]);
    run(&mut terminal, "a=d,d=y,y=3");
    assert_eq!(shown(&mut terminal), [(1, 0, 1)]);
}

#[test]
fn the_oldest_placement_goes_with_its_children_and_never_leaves_one() {
    let mut terminal = made();
    assert_eq!(run(&mut terminal, "a=p,i=1,p=1,C=1"), "OK");
    assert_eq!(run(&mut terminal, "a=p,i=2,P=1,V=1"), "OK");
    for _ in 2..MOST_PLACEMENTS {
        run(&mut terminal, "a=p,i=3,C=1");
    }
    assert_eq!(terminal.images_placed(), MOST_PLACEMENTS);
    // The room for its child would take the parent.
    assert_eq!(
        run(&mut terminal, "a=p,i=4,P=1"),
        "ENOPARENT:no such parent placement"
    );
    assert_eq!(terminal.images_placed(), MOST_PLACEMENTS - 2);
    assert_eq!(terminal.images.relative, 0);
    assert_eq!(terminal.kept_images().0, [1, 3, 4, 5, 6, 7, 8, 9]);
    // Or the image to place, as its last placement goes with the oldest.
    let mut terminal = made();
    assert_eq!(run(&mut terminal, "a=p,i=1,C=1"), "OK");
    assert_eq!(run(&mut terminal, "a=p,i=2,P=1"), "OK");
    for _ in 2..MOST_PLACEMENTS {
        run(&mut terminal, "a=p,i=3,C=1");
    }
    assert_eq!(run(&mut terminal, "a=p,i=2,P=3"), "ENOENT:no such image");
    assert_eq!(terminal.images_placed(), MOST_PLACEMENTS - 2);
}

#[test]
fn a_fold_that_takes_a_parent_s_row_hides_its_children() {
    let mut terminal = made();
    terminal.feed(b"\x1b]133;A\x07$ \x1b]133;B\x07one\r\n\x1b]133;C\x07\r\n");
    assert_eq!(run(&mut terminal, "a=p,i=1,C=1"), "OK");
    assert_eq!(run(&mut terminal, "a=p,i=2,P=1,V=3"), "OK");
    terminal.feed(b"\r\n\x1b]133;D;0\x07\x1b]133;A\x07$ \x1b]133;B\x07two\r\n");
    terminal.feed(b"\x1b]133;C\x07\r\n\x1b]133;D;0\x07\x1b]133;A\x07$ ");
    let placed = shown(&mut terminal);
    assert_eq!(placed.len(), 2);
    let first = terminal.commands()[0].id;
    assert!(terminal.fold(first, false));
    assert_eq!(shown(&mut terminal), []);
    assert!(terminal.unfold(first));
    assert_eq!(shown(&mut terminal), placed);
}

#[test]
fn no_commands_leave_a_placement_without_its_parent() {
    // A chain of numbers of xorshift, the same at each run.
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut random = move |below: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % below
    };
    let mut terminal = made();
    let (mut deepest, mut led, mut last, mut virtuals) = (0, 0, (1, 0), 0);
    for _ in 0..6000 {
        let (id, number) = (random(5) + 1, random(4));
        let relative = terminal.images.relative;
        match random(80) {
            0 => terminal.feed(b"\x1b[?1049h"),
            1 => terminal.feed(b"\x1b[?1049l"),
            2 => terminal.feed(b"\x1b[3J"),
            3 => terminal.feed(b"\x1b[2J"),
            4 | 5 => terminal.feed(b"\r\n\n"),
            6 => terminal.resize(15 + random(10) as u16, 4 + random(4) as u16),
            7 => keep(&mut terminal, id as u32),
            8 => _ = run(&mut terminal, &format!("a=d,d=i,i={id},p={number}")),
            9 => _ = run(&mut terminal, &format!("a=d,d=I,i={id},p={number}")),
            10 => {
                let (x, y) = (random(20) + 1, random(6) + 1);
                _ = run(&mut terminal, &format!("a=d,d=p,x={x},y={y}"));
            }
            11..=12 => {
                _ = run(&mut terminal, &format!("a=p,U=1,i={id},p={number},c=2,r=1"));
                terminal.feed(format!("\x1b[38;5;{id}m\u{10EEEE}\u{10EEEE}\x1b[39m").as_bytes());
            }
            13..=15 => {
                let (x, y) = (random(20) + 1, random(6) + 1);
                terminal.feed(format!("\x1b[{y};{x}H").as_bytes());
                _ = run(&mut terminal, &format!("a=p,i={id},p={number}"));
            }
            _ => {
                // The last one's child, half the time, for longer chains.
                let any = (random(5) + 1, random(4));
                let (parent, of) = if random(2) == 0 { last } else { any };
                let (right, down) = (random(9) as i64 - 4, random(9) as i64 - 4);
                let place = format!("a=p,i={id},p={number},P={parent},Q={of},H={right},V={down}");
                if run(&mut terminal, &place) == "OK" {
                    last = (id, number);
                }
            }
        }
        _ = shown(&mut terminal);
        let images = &terminal.images;
        led += usize::from(images.relative + 1 < relative);
        let parents = |placement: &Placement| placement.parent();
        assert_eq!(
            images.relative,
            images.placements.iter().filter_map(parents).count()
        );
        let is_virtual = |placement: &&Placement| matches!(placement.anchor, Anchor::Virtual);
        let kept = images.placements.iter().filter(is_virtual).count();
        assert_eq!(images.virtuals, kept);
        virtuals = virtuals.max(kept);
        let places = Places::of(&images.placements, images.relative);
        let screens = |placement: &Placement| {
            [false, true].map(|screen| places.is_on(&images.placements, placement, screen))
        };
        for placement in &images.placements {
            let mut depth = 0;
            let mut at = placement;
            while let Some(parent) = at.parent() {
                let mut found = images.placements.iter();
                let found = found.find(|placement| placement.id == parent.placement);
                at = found.expect("a parent");
                assert_eq!(screens(at), screens(placement));
                depth += 1;
                assert!(depth <= MOST_ANCESTORS);
            }
            deepest = deepest.max(depth);
        }
        for (id, kept) in &images.kept {
            let placed = images.placements.iter().filter(|it| it.image == *id);
            assert_eq!(kept.placed, placed.count());
        }
    }
    // The chains are as long as they can be, and some went whole.
    assert_eq!(deepest, MOST_ANCESTORS);
    assert!(led > 10, "{led}");
    assert!(virtuals > 3, "{virtuals}");
}
