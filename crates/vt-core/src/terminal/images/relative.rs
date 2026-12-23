//! The placements that are relative to another's, as kitty's graphics
//! protocol has them (`P`, `Q`, `H` and `V`,
//! <https://sw.kovidgoyal.net/kitty/graphics-protocol/#relative-placements>):
//! a number of cells right and down of their parent's top left cell, which
//! may be relative to another in turn. They move with the placement at the
//! chain's root, which alone has a pin, and go with their parent, however
//! it goes.

use super::{Placement, Placing, Source, Terminal};
use crate::terminal::selection::CellPin;

/// The most placements that one is relative to, its parent, its parent's
/// and so on: the fewest that the protocol lets a terminal take.
pub(super) const MOST_ANCESTORS: usize = 8;

/// Where a placement is.
#[derive(Debug)]
pub(super) enum Anchor {
    /// At a pin of its top left cell.
    Cell(CellPin),
    /// Relative to another placement.
    Parent(Parent),
    /// Nowhere: a virtual placement, which the text shows.
    Virtual,
}

/// The placement that another is relative to.
#[derive(Clone, Copy, Debug)]
pub(super) struct Parent {
    /// Its [`Placement::id`].
    placement: u64,
    /// The cells from its top left cell to the other's, right and down
    /// where positive.
    apart: (i32, i32),
}

impl Placement {
    /// The pin of its top left cell, of one that has a cell of its own.
    pub(super) fn pin(&self) -> Option<&CellPin> {
        match &self.anchor {
            Anchor::Cell(pin) => Some(pin),
            Anchor::Parent(_) | Anchor::Virtual => None,
        }
    }

    /// The placement that it is relative to, if it is to one.
    pub(super) fn parent(&self) -> Option<Parent> {
        match self.anchor {
            Anchor::Cell(_) | Anchor::Virtual => None,
            Anchor::Parent(parent) => Some(parent),
        }
    }
}

/// The places of the placements in their list, by their ids, for the
/// parents to be found: of none relative, empty.
pub(super) struct Places(Vec<(u64, usize)>);

impl Places {
    /// The places of `placements`, of which `relative` are relative.
    pub(super) fn of(placements: &[Placement], relative: usize) -> Self {
        if relative == 0 {
            return Self(Vec::new());
        }
        let ids = placements.iter().map(|placement| placement.id);
        let mut places: Vec<_> = ids.enumerate().map(|(at, id)| (id, at)).collect();
        places.sort_unstable();
        Self(places)
    }

    /// The place of the placement `id`.
    fn place(&self, id: u64) -> Option<usize> {
        let found = self.0.binary_search_by_key(&id, |&(id, _)| id).ok()?;
        Some(self.0[found].1)
    }

    /// The placements that `placement` of `placements` is relative to, its
    /// parent first, the chain's root last.
    fn ancestors<'a>(
        &'a self,
        placements: &'a [Placement],
        placement: &'a Placement,
    ) -> impl Iterator<Item = &'a Placement> {
        let parent = |of: &&'a Placement| placements.get(self.place(of.parent()?.placement)?);
        // No chain is longer, and none turns round, as each is checked
        // where it is made.
        std::iter::successors(parent(&placement), parent).take(MOST_ANCESTORS)
    }

    /// The root of the chain of `placement` of `placements`, itself of one
    /// that is relative to none, and the cells from the root's top left cell
    /// to the placement's, right and down.
    pub(super) fn root<'a>(
        &'a self,
        placements: &'a [Placement],
        placement: &'a Placement,
    ) -> (&'a Placement, (i64, i64)) {
        let mut apart = (0, 0);
        let mut root = placement;
        for next in std::iter::once(placement).chain(self.ancestors(placements, placement)) {
            root = next;
            if let Some(parent) = next.parent() {
                apart.0 += i64::from(parent.apart.0);
                apart.1 += i64::from(parent.apart.1);
            }
        }
        (root, apart)
    }

    /// Whether `placement` of `placements` is on the alternate screen, if
    /// `alternate`, or on the primary, as the root of its chain is: both,
    /// of a virtual one, whose text either may show.
    pub(super) fn is_on(
        &self,
        placements: &[Placement],
        placement: &Placement,
        alternate: bool,
    ) -> bool {
        match &self.root(placements, placement).0.anchor {
            Anchor::Cell(pin) => pin.is_alternate() == alternate,
            Anchor::Virtual => true,
            // No root is relative to another.
            Anchor::Parent(_) => false,
        }
    }

    /// The placements of `placements` that go with those that `gone` tells,
    /// by their places, as they are relative to them, or to one that goes
    /// with them.
    pub(super) fn led(&self, placements: &[Placement], gone: &[bool]) -> Vec<bool> {
        placements
            .iter()
            .enumerate()
            .map(|(at, placement)| {
                !gone[at]
                    && self
                        .ancestors(placements, placement)
                        .any(|ancestor| self.place(ancestor.id).is_some_and(|at| gone[at]))
            })
            .collect()
    }
}

impl Terminal {
    /// Places the kept image `id`, sized as `placing` asks, `apart` cells
    /// right and down of the placement of the image `parent.0` of the
    /// number `parent.1`, or of its first of none; the cursor stays. It
    /// takes the place of its image's placement of its number, whose
    /// children it keeps. The protocol's error of a parent that is not
    /// there, of a chain that turns round or is too long.
    pub(in crate::terminal) fn place_relative(
        &mut self,
        id: u32,
        placing: Placing,
        parent: (u32, Option<u32>),
        apart: (i32, i32),
    ) -> Result<(), &'static str> {
        const NO_PARENT: &str = "ENOPARENT:no such parent placement";
        let shape = self
            .sized(id, &placing, (self.cols, self.rows))
            .ok_or("EINVAL:the image does not place there")?;
        let images = &self.images;
        let alternate = self.alternate_active;
        let places = Places::of(&images.placements, images.relative);
        let above = images
            .placements
            .iter()
            .find(|placement| {
                placement.image == parent.0
                    && parent.1.is_none_or(|number| placement.number == Some(number))
                    && places.is_on(&images.placements, placement, alternate)
                    // One that text cuts is replaced by its pieces.
                    && !placement.carves
            })
            .filter(|above| {
                let (root, _) = places.root(&images.placements, above);
                root.pin().is_none_or(|pin| !self.is_lost(pin))
            })
            .ok_or(NO_PARENT)?;
        let above_id = above.id;
        let mut depth = 1 + places.ancestors(&images.placements, above).count();
        if let Some(own) = self.numbered_placement(id, placing.number) {
            let own = images.placements[own].id;
            if above_id == own
                || places
                    .ancestors(&images.placements, above)
                    .any(|ancestor| ancestor.id == own)
            {
                return Err("ECYCLE:the placement would be relative to itself");
            }
            // Those relative to it go on from its new place.
            depth += images
                .placements
                .iter()
                .filter_map(|placement| {
                    places
                        .ancestors(&images.placements, placement)
                        .position(|ancestor| ancestor.id == own)
                })
                .map(|between| between + 1)
                .max()
                .unwrap_or(0);
        }
        if depth > MOST_ANCESTORS {
            return Err("ETOODEEP:too many parents");
        }
        let own = self.make_room(self.numbered_placement(id, placing.number));
        // The oldest that went to make room may be the parent, or the last
        // that kept the image.
        if !self
            .images
            .placements
            .iter()
            .any(|placement| placement.id == above_id)
        {
            return Err(NO_PARENT);
        }
        if !self.keeps_image(id) {
            return Err("ENOENT:no such image");
        }
        let anchor = Anchor::Parent(Parent {
            placement: above_id,
            apart,
        });
        self.add_placed(id, &placing, shape, anchor, own, false);
        Ok(())
    }
}

/// The columns left of a placement of `columns` by `rows` cells of `cell`
/// pixels without its first `cut`, left of the screen, and the part of
/// `source` that they show, of a placement that keeps the image's
/// proportions if `fit`; none of one wholly left of the screen.
pub(super) fn cut_left(
    cut: i64,
    (columns, rows): (u16, u16),
    (source, fit): (Source, bool),
    cell: (u16, u16),
) -> Option<(u16, Source)> {
    let cut = u16::try_from(cut).ok().filter(|&cut| cut < columns)?;
    let (width, height) = (f64::from(source.width), f64::from(source.height));
    let room = f64::from(columns) * f64::from(cell.0);
    // The image's pixels in one of the cells'.
    let share = if fit {
        let tall = f64::from(rows) * f64::from(cell.1);
        (width / room).max(height / tall)
    } else {
        width / room
    };
    let lost = (f64::from(cut) * f64::from(cell.0) * share).round();
    // Fewer pixels than the source's, which a `u32` holds.
    let lost = (lost < width).then_some(lost as u32)?;
    let source = Source {
        x: source.x + lost,
        width: source.width - lost,
        ..source
    };
    Some((columns - cut, source))
}

#[cfg(test)]
mod tests;
