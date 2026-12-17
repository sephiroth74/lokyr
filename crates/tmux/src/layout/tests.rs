use super::*;

/// tmux 3.8a's layouts, of a session of its control mode.
const ONE_PANE: &str = "a87d,100x30,0,0,0";
const TWO_SIDE_BY_SIDE: &str = "eb8f,100x30,0,0{50x30,0,0,1,49x30,51,0,2}";
const NESTED: &str = "b8de,100x30,0,0{50x30,0,0,1,49x30,51,0[49x15,51,0,2,49x14,51,16,3]}";
const RESIZED: &str = "2f24,100x30,0,0{30x30,0,0,1,69x30,31,0[69x15,31,0,2,69x14,31,16,3]}";

fn pane(width: u32, height: u32, x: u32, y: u32, id: u32) -> Cell {
    Cell {
        width,
        height,
        x,
        y,
        kind: Kind::Pane(PaneId(id)),
    }
}

/// `body` of its checksum, as tmux would print it.
fn signed(body: &str) -> String {
    format!("{:04x},{body}", checksum(body.as_bytes()))
}

#[test]
fn the_checksums_are_tmux_s() {
    for text in [ONE_PANE, TWO_SIDE_BY_SIDE, NESTED, RESIZED] {
        let (given, body) = text.split_at(4);
        assert_eq!(
            format!("{:04x}", checksum(&body.as_bytes()[1..])),
            given,
            "{text}"
        );
    }
}

#[test]
fn a_window_of_one_pane() {
    assert_eq!(
        Layout::parse(ONE_PANE),
        Ok(Layout {
            root: pane(100, 30, 0, 0, 0)
        })
    );
}

#[test]
fn nested_splits_read_as_a_tree() {
    let layout = Layout::parse(NESTED).unwrap();
    assert_eq!(
        layout.root,
        Cell {
            width: 100,
            height: 30,
            x: 0,
            y: 0,
            kind: Kind::Row(vec![
                pane(50, 30, 0, 0, 1),
                Cell {
                    width: 49,
                    height: 30,
                    x: 51,
                    y: 0,
                    kind: Kind::Column(vec![pane(49, 15, 51, 0, 2), pane(49, 14, 51, 16, 3)]),
                },
            ]),
        }
    );
    assert_eq!(layout.panes(), [PaneId(1), PaneId(2), PaneId(3)]);
    assert_eq!(
        layout.sizes(),
        [
            (PaneId(1), 50, 30),
            (PaneId(2), 49, 15),
            (PaneId(3), 49, 14)
        ]
    );
}

#[test]
fn a_layout_prints_as_tmux_prints_it() {
    for text in [ONE_PANE, TWO_SIDE_BY_SIDE, NESTED, RESIZED] {
        assert_eq!(Layout::parse(text).unwrap().to_string(), text);
    }
}

#[test]
fn nested_splits_become_binary_ones_of_their_shares() {
    let Split::Parts {
        direction,
        share,
        first,
        second,
    } = Layout::parse(RESIZED).unwrap().splits()
    else {
        panic!("a split");
    };
    assert_eq!(direction, Direction::Horizontal);
    assert!((share - 30.0 / 99.0).abs() < 1e-9, "{share}");
    assert_eq!(*first, Split::Pane(PaneId(1)));
    let Split::Parts {
        direction,
        share,
        first,
        second,
    } = *second
    else {
        panic!("a split");
    };
    assert_eq!(direction, Direction::Vertical);
    assert!((share - 15.0 / 29.0).abs() < 1e-9, "{share}");
    assert_eq!(
        (*first, *second),
        (Split::Pane(PaneId(2)), Split::Pane(PaneId(3)))
    );
}

#[test]
fn a_row_of_three_is_its_first_and_a_split_of_the_others() {
    let layout =
        Layout::parse(&signed("80x24,0,0{26x24,0,0,1,26x24,27,0,2,26x24,54,0,3}")).unwrap();
    let Split::Parts { share, second, .. } = layout.splits() else {
        panic!("a split");
    };
    assert!((share - 1.0 / 3.0).abs() < 1e-9, "{share}");
    let Split::Parts {
        share,
        first,
        second,
        ..
    } = *second
    else {
        panic!("a split");
    };
    assert!((share - 0.5).abs() < 1e-9, "{share}");
    assert_eq!(
        (*first, *second),
        (Split::Pane(PaneId(2)), Split::Pane(PaneId(3)))
    );
}

#[test]
fn a_bad_checksum_is_refused() {
    assert_eq!(
        Layout::parse("a87e,100x30,0,0,0"),
        Err(LayoutError::Checksum {
            given: 0xa87e,
            found: 0xa87d
        })
    );
    // A size changed and the checksum kept.
    assert!(matches!(
        Layout::parse("eb8f,100x30,0,0{50x30,0,0,1,49x30,51,0,3}"),
        Err(LayoutError::Checksum { .. })
    ));
}

#[test]
fn text_that_is_no_layout_is_refused() {
    for body in [
        "",
        "100x30,0,0",
        "100x30,0,0,",
        "100x30,0,0,0,",
        "100x30,0,0,0 ",
        "100,30,0,0,0",
        "100x30,0,0{}",
        "100x30,0,0{50x30,0,0,1,49x30,51,0,2",
        "100x30,0,0{50x30,0,0,1,49x30,51,0,2]",
        "100x30,0,0{50x30,0,0,1;49x30,51,0,2}",
        "100x30,-1,0,0",
        "4294967296x30,0,0,0",
    ] {
        assert!(
            matches!(
                Layout::parse(&signed(body)),
                Err(LayoutError::Syntax { .. })
            ),
            "{body:?}: {:?}",
            Layout::parse(&signed(body))
        );
    }
    for text in [
        "",
        "a87d",
        "a87d100x30,0,0,0",
        "g87d,100x30,0,0,0",
        "+87d,1x1,0,0,0",
    ] {
        assert!(
            matches!(Layout::parse(text), Err(LayoutError::Syntax { .. })),
            "{text:?}"
        );
    }
}

#[test]
fn cells_that_do_not_fill_their_row_or_column_are_refused() {
    for body in [
        // The widths and the divider one short of the row's.
        "100x30,0,0{50x30,0,0,1,48x30,51,0,2}",
        // A cell of another height than its row's.
        "100x30,0,0{50x30,0,0,1,49x29,51,0,2}",
        // A column's heights past its own.
        "100x30,0,0[50x30,0,0,1,50x30,0,31,2]",
        "0x30,0,0,1",
        "100x0,0,0,1",
        "1x30,0,0{0x30,0,0,1,0x30,1,0,2}",
    ] {
        assert_eq!(
            Layout::parse(&signed(body)),
            Err(LayoutError::Sizes),
            "{body}"
        );
    }
}

#[test]
fn a_row_of_one_cell_is_that_cell() {
    let layout = Layout::parse(&signed("80x24,0,0{80x24,0,0,5}")).unwrap();
    assert_eq!(layout.splits(), Split::Pane(PaneId(5)));
}

#[test]
fn cells_nested_too_deep_are_refused() {
    let mut body = String::from("1x1,0,0,0");
    for _ in 0..Layout::DEEPEST {
        body = format!("1x1,0,0{{{body}}}");
    }
    assert_eq!(Layout::parse(&signed(&body)), Err(LayoutError::TooDeep));
}

#[test]
fn too_many_cells_are_refused() {
    let cells: Vec<String> = (0..Layout::MOST_CELLS)
        .map(|n| format!("1x1,{},0,{n}", 2 * n))
        .collect();
    let width = 2 * Layout::MOST_CELLS - 1;
    let body = format!("{width}x1,0,0{{{}}}", cells.join(","));
    assert_eq!(Layout::parse(&signed(&body)), Err(LayoutError::TooMany));
}

#[test]
fn a_cell_past_tmux_s_sizes_is_refused() {
    let most = crate::MOST_SIZE;
    assert!(Layout::parse(&signed(&format!("{most}x{most},0,0,1"))).is_ok());
    for body in [
        format!("{}x30,0,0,1", most + 1),
        "65535x65535,0,0,1".to_owned(),
        format!("10x10,{},0,1", most + 1),
        format!("10x{},0,0{{10x{},0,0,1}}", most + 1, most + 1),
    ] {
        assert_eq!(
            Layout::parse(&signed(&body)),
            Err(LayoutError::TooLarge),
            "{body}"
        );
    }
}

mod properties {
    use proptest::prelude::*;

    use super::*;

    /// A cell of `width` by `height`, split by the choices of `cuts` in
    /// order, each a row's or a column's and where it cuts, six deep at
    /// most; its panes numbered in the layout's order.
    fn layout_of(width: u32, height: u32, cuts: &[(bool, u8)]) -> Cell {
        fn build(
            width: u32,
            height: u32,
            x: u32,
            y: u32,
            cuts: &mut std::slice::Iter<'_, (bool, u8)>,
            next: &mut u32,
            depth: u32,
        ) -> Cell {
            let cut = cuts.next().copied();
            let leaf = |next: &mut u32| {
                *next += 1;
                pane(width, height, x, y, *next - 1)
            };
            let Some((row, at)) = cut else {
                return leaf(next);
            };
            let extent = if row { width } else { height };
            if depth >= 6 || extent < 3 {
                return leaf(next);
            }
            let first = 1 + u32::from(at) % (extent - 2);
            let second = extent - first - 1;
            let (a, b) = if row {
                (
                    build(first, height, x, y, cuts, next, depth + 1),
                    build(second, height, x + first + 1, y, cuts, next, depth + 1),
                )
            } else {
                (
                    build(width, first, x, y, cuts, next, depth + 1),
                    build(width, second, x, y + first + 1, cuts, next, depth + 1),
                )
            };
            Cell {
                width,
                height,
                x,
                y,
                kind: if row {
                    Kind::Row(vec![a, b])
                } else {
                    Kind::Column(vec![a, b])
                },
            }
        }
        let mut next = 0;
        build(width, height, 0, 0, &mut cuts.iter(), &mut next, 0)
    }

    fn shares_of(split: &Split, out: &mut Vec<f64>) {
        if let Split::Parts {
            share,
            first,
            second,
            ..
        } = split
        {
            out.push(*share);
            shares_of(first, out);
            shares_of(second, out);
        }
    }

    fn panes_of(split: &Split, out: &mut Vec<PaneId>) {
        match split {
            Split::Pane(pane) => out.push(*pane),
            Split::Parts { first, second, .. } => {
                panes_of(first, out);
                panes_of(second, out);
            }
        }
    }

    proptest! {
        #[test]
        fn a_layout_reads_back_as_it_prints(
            width in 1u32..400,
            height in 1u32..200,
            cuts in proptest::collection::vec((any::<bool>(), any::<u8>()), 0..24),
        ) {
            let layout = Layout { root: layout_of(width, height, &cuts) };
            let text = layout.to_string();
            prop_assert_eq!(Layout::parse(&text), Ok(layout.clone()));
            let splits = layout.splits();
            let mut shares = Vec::new();
            shares_of(&splits, &mut shares);
            prop_assert!(shares.iter().all(|share| *share > 0.0 && *share < 1.0), "{shares:?}");
            let mut panes = Vec::new();
            panes_of(&splits, &mut panes);
            prop_assert_eq!(panes, layout.panes());
        }
    }
}
