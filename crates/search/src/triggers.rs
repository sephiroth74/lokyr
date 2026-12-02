//! Triggers: regexes that each logical line of new output is matched
//! against, once, as it completes. One set of every pattern looks at a line
//! first, in one pass, which most lines leave at once; the patterns that
//! match it then give their matches, each of its groups.

use std::ops::Range;

use regex_automata::meta::{self, Regex};
use regex_automata::util::syntax;
use regex_automata::{Input, MatchKind, PatternSet};

use crate::query::{Text, next_char};
use crate::{Case, PatternError};

/// The most characters of a line that the triggers look at, from its
/// start, as a line of megabytes, as a minified file's, would hold the
/// output's thread for as long as its matching takes.
pub const MOST_CHARS: usize = 4096;

/// The most memory of the triggers' set's compiled patterns, in bytes,
/// past each pattern's own, the regex crate's 10 MiB: patterns that read
/// alone, as of Unicode's `\w`, may need more of it together.
pub const SET_NFA: usize = 64 << 20;

/// The most groups of a match that it keeps, `$1` to `$9`.
pub const MOST_GROUPS: usize = 9;

/// The most characters of a group that it keeps, and of its line.
pub const MOST_GROUP_CHARS: usize = 256;

/// Regexes, each of its case, that lines are matched against.
#[derive(Debug)]
pub struct Triggers {
    /// Every pattern, of the matches of all of them, so that one pass tells
    /// which of them match a line.
    set: Regex,
    /// Each pattern alone, which gives its matches and their groups.
    each: Vec<Regex>,
}

/// A trigger's match in a line: the trigger, by its index; its first and
/// its last cell, each of its row's index in the list and its column, the
/// last the first half of a wide character that ends it; its groups, `$1`
/// on, none of a group that took no part, each of [`MOST_GROUP_CHARS`] at
/// most; and its line's text, of as many characters at most.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TriggerMatch {
    /// The trigger's index, in the order of the patterns.
    pub trigger: usize,
    /// The first cell: its row's index and its column.
    pub start: (usize, u16),
    /// The last cell: its row's index and its column.
    pub end: (usize, u16),
    /// The groups' texts, `$1` on.
    pub groups: Vec<Option<String>>,
    /// The text of the line that it is in.
    pub line: String,
    /// Its own text, as its cells read.
    pub text: String,
}

impl Triggers {
    /// The triggers of `patterns`, each a regex and its case, in their
    /// order; the index of the first that does not compile, and why,
    /// otherwise.
    pub fn new(patterns: &[(&str, Case)]) -> Result<Self, (usize, PatternError)> {
        Self::within(patterns, SET_NFA)
    }

    /// The triggers of `patterns`, as [`Triggers::new`] makes them, their
    /// set of `set_nfa` bytes at most.
    pub fn within(
        patterns: &[(&str, Case)],
        set_nfa: usize,
    ) -> Result<Self, (usize, PatternError)> {
        let each = patterns
            .iter()
            .enumerate()
            .map(|(at, &(pattern, case))| {
                let syntax = syntax::Config::new().case_insensitive(case == Case::Insensitive);
                Regex::builder()
                    .syntax(syntax)
                    .build(pattern)
                    .map_err(|error| (at, PatternError(Box::new(error))))
            })
            .collect::<Result<Vec<_>, _>>()?;
        // The set of every pattern, each of its own case, as the set takes
        // one syntax for all of them.
        let cased: Vec<String> = patterns
            .iter()
            .map(|&(pattern, case)| match case {
                Case::Insensitive => format!("(?i){pattern}"),
                Case::Sensitive => pattern.to_owned(),
            })
            .collect();
        let set = Regex::builder()
            .configure(
                meta::Config::new()
                    .match_kind(MatchKind::All)
                    .nfa_size_limit(Some(set_nfa)),
            )
            .build_many(&cased)
            .map_err(|error| (0, PatternError(Box::new(error))))?;
        Ok(Self { set, each })
    }

    /// How many triggers there are.
    pub fn len(&self) -> usize {
        self.each.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.each.is_empty()
    }

    /// Whether any trigger matches `text`, of one pass of the set, as most
    /// lines match none.
    pub(crate) fn any(&self, text: &[u8]) -> bool {
        !self.each.is_empty() && self.set.is_match(Input::new(text))
    }

    /// Goes through the matches of `text` of each trigger that matches it,
    /// in the triggers' order, each trigger's from the text's start, none
    /// of them overlapping another of its own, with `found`, until it
    /// answers false. A match counts as a search's does: not empty, from
    /// the start of a cell to the end of one.
    pub(crate) fn each(
        &self,
        text: &Text<'_>,
        mut found: impl FnMut(usize, Range<usize>, Vec<Option<String>>) -> bool,
    ) {
        if self.each.is_empty() {
            return;
        }
        let mut which = PatternSet::new(self.each.len());
        self.set
            .which_overlapping_matches(&Input::new(text.bytes), &mut which);
        for id in which.iter() {
            let regex = &self.each[id.as_usize()];
            let mut captures = regex.create_captures();
            let mut at = 0;
            while at <= text.bytes.len() {
                regex.search_captures(&Input::new(text.bytes).range(at..), &mut captures);
                let Some(range) = captures.get_match().map(|found| found.range()) else {
                    break;
                };
                if !counts(text, &range) {
                    at = next_char(text.bytes, range.start);
                    continue;
                }
                let groups = (1..captures.group_len().min(MOST_GROUPS + 1))
                    .map(|group| {
                        captures.get_group(group).map(|span| {
                            String::from_utf8_lossy(&text.bytes[span.range()])
                                .chars()
                                .take(MOST_GROUP_CHARS)
                                .collect()
                        })
                    })
                    .collect();
                at = range.end;
                if !found(id.as_usize(), range, groups) {
                    return;
                }
            }
        }
    }
}

/// Whether `found` counts: not empty, from the start of a cell to the end
/// of one.
fn counts(text: &Text<'_>, found: &Range<usize>) -> bool {
    !found.is_empty()
        && text.cell_at(found.start).is_some()
        && (found.end == text.bytes.len() || text.cell_at(found.end).is_some())
}

/// The matches of `triggers` in `text`, as [`crate::match_text`] tells.
pub(crate) fn match_text(
    text: &[u8],
    cols: u16,
    triggers: &Triggers,
    most: usize,
) -> Vec<TriggerMatch> {
    let mut found = Vec::new();
    let text = &text[..text.len().min(MOST_CHARS)];
    let text = &text[..text
        .iter()
        .rposition(|&byte| byte != b' ')
        .map_or(0, |at| at + 1)];
    if most == 0 || cols == 0 || !triggers.any(text) {
        return found;
    }
    // A byte a cell, from the line's first.
    let starts: Vec<u32> = (0..u32::try_from(text.len()).unwrap_or(u32::MAX)).collect();
    let cols = usize::from(cols);
    // Within the line's cols, a column fits in a u16.
    let place = |offset: usize| (offset / cols, (offset % cols) as u16);
    let line: String = String::from_utf8_lossy(text)
        .chars()
        .take(MOST_GROUP_CHARS)
        .collect();
    triggers.each(
        &Text {
            bytes: text,
            starts: &starts,
        },
        |trigger, range, groups| {
            found.push(TriggerMatch {
                trigger,
                start: place(range.start),
                end: place(range.end - 1),
                groups,
                line: line.clone(),
                text: String::from_utf8_lossy(&text[range]).into_owned(),
            });
            found.len() < most
        },
    );
    found
}
