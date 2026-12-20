//! Grapheme cluster boundaries, as UAX #29 defines them
//! (<https://www.unicode.org/reports/tr29/>), found one codepoint at a time.

use super::{GraphemeBreak, IndicConjunctBreak, Properties, properties};

/// Finds where grapheme clusters start, from the codepoints given to it one
/// after the other, as text arrives.
///
/// It keeps what the rules need to remember of the codepoints before: the
/// last one, how many regional indicators came in a row, and whether an
/// emoji ZWJ sequence or an Indic conjunct is under way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Segmenter {
    previous: Option<GraphemeBreak>,
    /// Whether an odd number of regional indicators came last.
    odd_flags: bool,
    emoji: Emoji,
    /// Whether an Indic linker came last, or only extenders after it, so
    /// that a consonant joins (rule GB9c).
    after_linker: bool,
}

/// How far an emoji ZWJ sequence has come (rule GB11).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Emoji {
    #[default]
    None,
    /// An Extended_Pictographic, then Extend characters.
    Pictographic,
    /// The same, then a ZWJ: a pictographic joins.
    Joiner,
}

impl Segmenter {
    /// A segmenter at the start of the text.
    pub fn new() -> Self {
        Self::default()
    }

    /// Forgets the codepoints before, as at the start of the text.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Whether `c` starts a new grapheme cluster, rather than joining the
    /// cluster of the codepoint before it.
    pub fn starts_cluster(&mut self, c: char) -> bool {
        self.starts_cluster_with(properties(c))
    }

    /// Whether the codepoint with `properties` starts a new grapheme
    /// cluster, as [`Segmenter::starts_cluster`] says, for a caller that
    /// has looked them up already.
    #[inline]
    pub fn starts_cluster_with(&mut self, properties: Properties) -> bool {
        self.starts_with(properties, true)
    }

    /// Whether `c` starts a new cluster of a terminal's cells: as
    /// [`Segmenter::starts_cluster`] says, but for rule GB9c, so that each
    /// consonant of an Indic conjunct, as क्ष's `ष` after `क्`, starts a
    /// cluster of its own, as the programs that count text codepoint by
    /// codepoint, shells among them, place it. A font still draws the
    /// conjunct as one, across its cells. Both find their boundaries of
    /// the same state, so that one segmenter may take either.
    pub fn starts_cell_cluster(&mut self, c: char) -> bool {
        self.starts_cell_cluster_with(properties(c))
    }

    /// Whether the codepoint with `properties` starts a new cluster of a
    /// terminal's cells, as [`Segmenter::starts_cell_cluster`] says, for a
    /// caller that has looked them up already.
    ///
    /// Kept out of line: inlined into the terminal's loop over the
    /// codepoints that it prints, the segmenter's state, copied in and out
    /// of the loop's registers at each codepoint, costs more than the call.
    #[inline(never)]
    pub fn starts_cell_cluster_with(&mut self, properties: Properties) -> bool {
        self.starts_with(properties, false)
    }

    /// Whether the codepoint with `properties` starts a new cluster, a
    /// consonant after a linker joining it as rule GB9c says where
    /// `conjuncts` is true. Inlined into each of its callers, whose
    /// `conjuncts` is a constant, so that the rule costs nothing where it
    /// is left out, and the segmenter's state stays as small.
    #[inline(always)]
    fn starts_with(&mut self, properties: Properties, conjuncts: bool) -> bool {
        use GraphemeBreak::*;

        let class = properties.grapheme_break;
        let conjunct = properties.indic_conjunct_break;
        let pictographic = properties.extended_pictographic;
        // Most text, as ASCII, joins only a prepended character, and leaves
        // the state that ASCII leaves.
        if class == Other && conjunct == IndicConjunctBreak::None && !pictographic {
            return self.ascii_starts_cluster();
        }

        let starts = match self.previous {
            // GB1: the start of the text.
            None => true,
            Some(previous) => match (previous, class) {
                // GB3, then GB4 and GB5.
                (CR, LF) => false,
                (Control | CR | LF, _) | (_, Control | CR | LF) => true,
                // GB6, GB7, GB8: Hangul syllables.
                (L, L | V | LV | LVT) | (LV | V, V | T) | (LVT | T, T) => false,
                // GB9, GB9a, GB9b.
                (_, Extend | ZWJ | SpacingMark) | (Prepend, _) => false,
                // GB9c: a consonant after a linker and extenders.
                _ if conjuncts
                    && conjunct == IndicConjunctBreak::Consonant
                    && self.after_linker =>
                {
                    false
                }
                // GB11: a pictographic after a pictographic, extenders and a ZWJ.
                _ if pictographic && self.emoji == Emoji::Joiner => false,
                // GB12 and GB13: regional indicators pair up.
                (RegionalIndicator, RegionalIndicator) => !self.odd_flags,
                // GB999.
                _ => true,
            },
        };

        self.odd_flags =
            class == RegionalIndicator && !(previous_is_flag(self.previous) && self.odd_flags);
        self.emoji = match (self.emoji, class) {
            _ if pictographic => Emoji::Pictographic,
            (Emoji::Pictographic, Extend) => Emoji::Pictographic,
            (Emoji::Pictographic, ZWJ) => Emoji::Joiner,
            _ => Emoji::None,
        };
        self.after_linker = conjunct == IndicConjunctBreak::Linker
            || (self.after_linker && conjunct == IndicConjunctBreak::Extend);
        self.previous = Some(class);
        starts
    }

    /// Whether printable ASCII (`0x20..=0x7E`) starts a new grapheme
    /// cluster, as [`Segmenter::starts_cluster`] says for any of its
    /// characters, but without looking up their properties. It joins only
    /// a prepended character (rule GB9b), and every one of its characters
    /// leaves the same state, so this also stands for a whole run of them.
    pub fn ascii_starts_cluster(&mut self) -> bool {
        let starts = self.previous != Some(GraphemeBreak::Prepend);
        *self = Self {
            previous: Some(GraphemeBreak::Other),
            ..Self::default()
        };
        starts
    }
}

fn previous_is_flag(previous: Option<GraphemeBreak>) -> bool {
    previous == Some(GraphemeBreak::RegionalIndicator)
}
