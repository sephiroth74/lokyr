//! tmux's layout of a window's panes, as `%layout-change` and the format
//! `#{window_layout}` print it: a checksum of four hexadecimal digits, then
//! the window's cell, `<width>x<height>,<x>,<y>` and its pane's number, or
//! its cells side by side in braces (`{…}`) or one over the other in
//! brackets (`[…]`), each of its size and place, a column's or a row's
//! divider of one cell between two.
//!
//! `5e05,159x48,0,0{79x48,0,0,0,79x48,80,0[79x24,80,0,1,79x23,80,25,2]}`

use std::fmt::{self, Write as _};

use crate::id::{PaneId, number};

/// A window's layout, as tmux gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    /// The window's cell, the whole window.
    pub root: Cell,
}

/// A part of a window, of its size and place in cells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    /// Its columns.
    pub width: u32,
    /// Its rows.
    pub height: u32,
    /// Its first column within the window.
    pub x: u32,
    /// Its first row within the window.
    pub y: u32,
    /// What it holds.
    pub kind: Kind,
}

/// What a cell holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A pane.
    Pane(PaneId),
    /// Cells side by side, left to right, each of the row's height.
    Row(Vec<Cell>),
    /// Cells one over the other, top to bottom, each of the column's width.
    Column(Vec<Cell>),
}

/// How a split lays its two parts out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Side by side: the first part on the left, the second on the right.
    Horizontal,
    /// One over the other: the first part above, the second below.
    Vertical,
}

/// A layout as a binary tree of splits, each of the share of its room that
/// its first part takes.
#[derive(Clone, Debug, PartialEq)]
pub enum Split {
    /// A pane, which takes the whole of its part.
    Pane(PaneId),
    /// Two parts that share the room, of no divider's cell.
    Parts {
        /// How the parts lie.
        direction: Direction,
        /// The share of the room, from 0 to 1, that the first part takes.
        share: f64,
        /// The left or top part.
        first: Box<Split>,
        /// The right or bottom part.
        second: Box<Split>,
    },
}

/// Why a layout's text is not one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayoutError {
    /// Its checksum is not its text's.
    Checksum {
        /// The checksum that the text gives.
        given: u16,
        /// The checksum of the text after it.
        found: u16,
    },
    /// Its text is not of a layout's form, from its byte at `at`.
    Syntax {
        /// The byte at which the text stopped being a layout's.
        at: usize,
    },
    /// A row's or a column's cells do not fill it, or a cell is empty.
    Sizes,
    /// Its cells nest deeper than [`Layout::DEEPEST`].
    TooDeep,
    /// It holds more cells than [`Layout::MOST_CELLS`].
    TooMany,
    /// A cell's size or place is past [`MOST_SIZE`](crate::MOST_SIZE).
    TooLarge,
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Checksum { given, found } => {
                write!(f, "its checksum is {given:04x}, and its text's {found:04x}")
            }
            Self::Syntax { at } => write!(f, "it is not a layout from its byte {at}"),
            Self::Sizes => f.write_str("its cells do not fill their row or column"),
            Self::TooDeep => write!(f, "its cells nest deeper than {}", Layout::DEEPEST),
            Self::TooMany => write!(f, "it holds more than {} cells", Layout::MOST_CELLS),
            Self::TooLarge => write!(f, "a cell is past {} cells across", crate::MOST_SIZE),
        }
    }
}

impl std::error::Error for LayoutError {}

impl Layout {
    /// The deepest that cells nest.
    pub const DEEPEST: usize = 64;
    /// The most cells of a layout.
    pub const MOST_CELLS: usize = 2048;

    /// The layout of `text`, its checksum first.
    pub fn parse(text: &str) -> Result<Self, LayoutError> {
        let bytes = text.as_bytes();
        let given = bytes
            .get(..4)
            .filter(|digits| digits.iter().all(u8::is_ascii_hexdigit))
            .and_then(|digits| u16::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok())
            .ok_or(LayoutError::Syntax { at: 0 })?;
        if bytes.get(4) != Some(&b',') {
            return Err(LayoutError::Syntax { at: 4 });
        }
        let body = &bytes[5..];
        let found = checksum(body);
        if found != given {
            return Err(LayoutError::Checksum { given, found });
        }
        let mut reader = Reader {
            bytes: body,
            at: 0,
            cells: 0,
        };
        let root = reader.cell(0).map_err(|error| match error {
            LayoutError::Syntax { at } => LayoutError::Syntax { at: at + 5 },
            error => error,
        })?;
        if reader.at != body.len() {
            return Err(LayoutError::Syntax { at: reader.at + 5 });
        }
        if !root.fills() {
            return Err(LayoutError::Sizes);
        }
        Ok(Self { root })
    }

    /// The panes of the layout, in its order: left to right and top to
    /// bottom, as tmux numbers them.
    pub fn panes(&self) -> Vec<PaneId> {
        let mut panes = Vec::new();
        let mut cells = vec![&self.root];
        while let Some(cell) = cells.pop() {
            match &cell.kind {
                Kind::Pane(pane) => panes.push(*pane),
                Kind::Row(children) | Kind::Column(children) => cells.extend(children.iter().rev()),
            }
        }
        panes
    }

    /// How many cells the layout holds, its panes' and its splits'.
    pub fn cell_count(&self) -> usize {
        let mut count = 0;
        let mut cells = vec![&self.root];
        while let Some(cell) = cells.pop() {
            count += 1;
            if let Kind::Row(children) | Kind::Column(children) = &cell.kind {
                cells.extend(children);
            }
        }
        count
    }

    /// The size of each pane of the layout, its columns and its rows, in
    /// its order.
    pub fn sizes(&self) -> Vec<(PaneId, u32, u32)> {
        let mut sizes = Vec::new();
        let mut cells = vec![&self.root];
        while let Some(cell) = cells.pop() {
            match &cell.kind {
                Kind::Pane(pane) => sizes.push((*pane, cell.width, cell.height)),
                Kind::Row(children) | Kind::Column(children) => cells.extend(children.iter().rev()),
            }
        }
        sizes
    }

    /// The layout as a binary tree of splits: a row or a column of more
    /// than two cells its first cell and a split of the others, each share
    /// that of its cells without the dividers between them.
    pub fn splits(&self) -> Split {
        split_of(&self.root)
    }
}

impl fmt::Display for Layout {
    /// The layout's text, as tmux prints it, its checksum first.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut body = String::new();
        self.root.write(&mut body)?;
        write!(f, "{:04x},{body}", checksum(body.as_bytes()))
    }
}

impl Cell {
    /// Whether its cells fill it as tmux lays them: a row's of its height,
    /// their widths and a divider between each two its width, a column's
    /// alike; no cell empty.
    fn fills(&self) -> bool {
        let mut cells = vec![self];
        while let Some(cell) = cells.pop() {
            if cell.width == 0 || cell.height == 0 {
                return false;
            }
            let (children, along, across): (_, Extent, Extent) = match &cell.kind {
                Kind::Pane(_) => continue,
                Kind::Row(children) => (children, |c| c.width, |c| c.height),
                Kind::Column(children) => (children, |c| c.height, |c| c.width),
            };
            let room: u64 = children
                .iter()
                .map(|child| u64::from(along(child)) + 1)
                .sum();
            if room != u64::from(along(cell)) + 1
                || children.iter().any(|child| across(child) != across(cell))
            {
                return false;
            }
            cells.extend(children);
        }
        true
    }

    fn write(&self, out: &mut String) -> fmt::Result {
        write!(out, "{}x{},{},{}", self.width, self.height, self.x, self.y)?;
        let (children, open, close) = match &self.kind {
            Kind::Pane(pane) => return write!(out, ",{}", pane.0),
            Kind::Row(children) => (children, '{', '}'),
            Kind::Column(children) => (children, '[', ']'),
        };
        out.push(open);
        for (index, child) in children.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            child.write(out)?;
        }
        out.push(close);
        Ok(())
    }
}

/// A cell's extent one way: its width or its height.
type Extent = fn(&Cell) -> u32;

/// The split of `cell`.
fn split_of(cell: &Cell) -> Split {
    match &cell.kind {
        Kind::Pane(pane) => Split::Pane(*pane),
        Kind::Row(children) => split_of_cells(children, Direction::Horizontal, |c| c.width),
        Kind::Column(children) => split_of_cells(children, Direction::Vertical, |c| c.height),
    }
}

/// The split of `cells` along `direction`, `along` their extent that way.
fn split_of_cells(cells: &[Cell], direction: Direction, along: Extent) -> Split {
    match cells {
        [] => unreachable!("a row or a column holds a cell at least"),
        [only] => split_of(only),
        [first, rest @ ..] => {
            let first_room = f64::from(along(first));
            let rest_room: f64 = rest.iter().map(|cell| f64::from(along(cell))).sum();
            Split::Parts {
                direction,
                share: first_room / (first_room + rest_room),
                first: Box::new(split_of(first)),
                second: Box::new(split_of_cells(rest, direction, along)),
            }
        }
    }
}

/// tmux's checksum of a layout's text after its own: each byte added to
/// the sum rotated right by a bit, in 16 bits.
pub fn checksum(body: &[u8]) -> u16 {
    body.iter().fold(0u16, |sum, &byte| {
        sum.rotate_right(1).wrapping_add(u16::from(byte))
    })
}

/// A layout's body read from its start.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    cells: usize,
}

impl Reader<'_> {
    fn cell(&mut self, depth: usize) -> Result<Cell, LayoutError> {
        if depth >= Layout::DEEPEST {
            return Err(LayoutError::TooDeep);
        }
        self.cells += 1;
        if self.cells > Layout::MOST_CELLS {
            return Err(LayoutError::TooMany);
        }
        let width = self.number()?;
        self.expect(b'x')?;
        let height = self.number()?;
        self.expect(b',')?;
        let x = self.number()?;
        self.expect(b',')?;
        let y = self.number()?;
        if [width, height, x, y]
            .iter()
            .any(|&number| number > crate::MOST_SIZE)
        {
            return Err(LayoutError::TooLarge);
        }
        let kind = match self.bytes.get(self.at) {
            Some(b',') => {
                self.at += 1;
                Kind::Pane(PaneId(self.number()?))
            }
            Some(b'{') => Kind::Row(self.cells_until(b'}', depth)?),
            Some(b'[') => Kind::Column(self.cells_until(b']', depth)?),
            _ => return Err(self.syntax()),
        };
        Ok(Cell {
            width,
            height,
            x,
            y,
            kind,
        })
    }

    /// The cells after an opening brace or bracket, up to `close`.
    fn cells_until(&mut self, close: u8, depth: usize) -> Result<Vec<Cell>, LayoutError> {
        self.at += 1;
        let mut cells = vec![self.cell(depth + 1)?];
        loop {
            match self.bytes.get(self.at) {
                Some(b',') => {
                    self.at += 1;
                    cells.push(self.cell(depth + 1)?);
                }
                Some(&byte) if byte == close => {
                    self.at += 1;
                    return Ok(cells);
                }
                _ => return Err(self.syntax()),
            }
        }
    }

    fn number(&mut self) -> Result<u32, LayoutError> {
        let digits = self.bytes[self.at..]
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        let value = number(&self.bytes[self.at..self.at + digits]).ok_or_else(|| self.syntax())?;
        self.at += digits;
        Ok(value)
    }

    fn expect(&mut self, byte: u8) -> Result<(), LayoutError> {
        if self.bytes.get(self.at) == Some(&byte) {
            self.at += 1;
            Ok(())
        } else {
            Err(self.syntax())
        }
    }

    fn syntax(&self) -> LayoutError {
        LayoutError::Syntax { at: self.at }
    }
}

#[cfg(test)]
mod tests;
