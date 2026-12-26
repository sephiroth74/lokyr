//! Smart selection: what four clicks select around a character of a line's
//! text, whole: a URL, a path and its line, a mail address, an IP address, a
//! hash, or a match of a pattern of the config; and the text between quotes,
//! where the character is part of none of them.

use std::net::Ipv6Addr;

use regex_automata::meta::{BuildError, Regex};
use regex_automata::{Anchored, Input};

use crate::hints::{Pattern, expand};
use crate::scan;

/// Characters of a line, from the first to the one before the end.
pub type Range = (usize, usize);

/// The characters on each side of the click that a pattern of the config
/// looks at, which bounds what it costs.
const PATTERN_REACH: usize = 1000;

/// The most bytes that a pattern of the config compiles to, which bounds
/// what it costs: `\w`, of every script's letters, takes 50 KB each time.
/// An ordinary pattern costs a tenth of a millisecond then; one made to look
/// far ahead from each character, some seconds, ten on a slow core.
const PATTERN_SIZE: usize = 1 << 20;

/// The most characters that an IP address takes, of its zone and its prefix
/// or its port.
const LONGEST_ADDRESS: usize = 96;

/// The quotes, each with the one that closes it.
const QUOTES: [(char, char); 7] = [
    ('"', '"'),
    ('\'', '\''),
    ('`', '`'),
    ('“', '”'),
    ('‘', '’'),
    ('«', '»'),
    ('「', '」'),
];

/// The regular expression of `pattern`, of the config, within
/// [`PATTERN_SIZE`]; what is wrong with it otherwise.
pub fn compiled(pattern: &str) -> Result<Regex, String> {
    Regex::builder()
        .configure(Regex::config().nfa_size_limit(Some(PATTERN_SIZE)))
        .build(pattern)
        .map_err(|error| why(&error))
}

/// What is wrong with a pattern that does not build, in a line: its syntax's
/// error, as `unclosed group`, without the pattern and the mark under it, or
/// its size.
pub fn why(error: &BuildError) -> String {
    if error.size_limit().is_some() {
        return "too large".to_owned();
    }
    let text = error
        .syntax_error()
        .map_or_else(|| error.to_string(), ToString::to_string);
    let last = text.lines().last().unwrap_or_default();
    last.strip_prefix("error: ").unwrap_or(last).to_owned()
}

/// The longest of `ranges`, the first of those as long.
pub fn longest(ranges: impl IntoIterator<Item = Range>) -> Option<Range> {
    ranges.into_iter().reduce(|best, range| {
        if range.1 - range.0 > best.1 - best.0 {
            range
        } else {
            best
        }
    })
}

/// The match of each of `patterns` that holds the character `at` of `text`,
/// as a search from the line's start finds them, within [`PATTERN_REACH`],
/// and the URL that it opens, of the pattern's template, if it has one.
pub fn matches<'a>(
    text: &str,
    at: usize,
    patterns: impl IntoIterator<Item = &'a Pattern>,
) -> Vec<(Range, Option<String>)> {
    let byte = |index: usize| {
        text.char_indices()
            .nth(index)
            .map_or(text.len(), |(byte, _)| byte)
    };
    let here = byte(at);
    let from = byte(at.saturating_sub(PATTERN_REACH));
    let to = byte(at + PATTERN_REACH);
    // The URL of the match that starts at `start`, of its groups.
    let url_of = |pattern: &Pattern, start: usize| {
        let template = pattern.url.as_deref()?;
        let mut caps = pattern.regex.create_captures();
        let input = Input::new(text).range(start..to).anchored(Anchored::Yes);
        pattern.regex.search_captures(&input, &mut caps);
        Some(expand(template, |index| {
            caps.get_group(index)
                .map_or("", |span| &text[span.start..span.end])
        }))
    };
    let find = |pattern: &Pattern| {
        let mut start = from;
        // The matches one after the other, up to the one that holds the
        // character.
        while start <= here {
            let found = pattern.regex.search(&Input::new(text).range(start..to))?;
            if found.start() > here {
                return None;
            }
            if found.end() > here {
                let range = (
                    at - text[found.start()..here].chars().count(),
                    at + text[here..found.end()].chars().count(),
                );
                return Some((range, url_of(pattern, found.start())));
            }
            // One of nothing goes a character on.
            start = if found.is_empty() {
                let next = text[found.end()..].chars().next()?;
                found.end() + next.len_utf8()
            } else {
                found.end()
            };
        }
        None
    };
    patterns.into_iter().filter_map(find).collect()
}

/// The word of `chars` around its character `at`, between spaces that no
/// backslash escapes; none of such a space.
fn word_at(chars: &[char], at: usize) -> Option<Range> {
    let ends = |&i: &usize| chars[i].is_whitespace() && (i == 0 || chars[i - 1] != '\\');
    if at >= chars.len() || ends(&at) {
        return None;
    }
    let first = (0..at).rev().find(ends).map_or(0, |space| space + 1);
    let end = (at..chars.len()).find(ends).unwrap_or(chars.len());
    Some((first, end))
}

/// What the character `at` of `chars`, a line's, is part of, by its shape
/// alone, whatever is there: a URL, of a scheme that opens or of another, a
/// path of a slash or of a line, a mail address, an IP address and a hash,
/// each once at most.
pub fn things(chars: &[char], at: usize) -> Vec<Range> {
    let Some((first, end)) = word_at(chars, at) else {
        return Vec::new();
    };
    let (word, at) = (&chars[first..end], at - first);
    [
        scan::urls(word).into_iter().find(|&range| holds(range, at)),
        scan::any_url(word, at),
        path(word, at)
            .filter(|path| path.shaped)
            .map(|path| path.range),
        mail(word, at),
        address(word, at),
        hash(word, at),
    ]
    .into_iter()
    .flatten()
    .map(|(from, to)| (first + from, first + to))
    .collect()
}

/// Whether `range` holds the character `at`.
fn holds((first, end): Range, at: usize) -> bool {
    (first..end).contains(&at)
}

/// A path that a line holds around a character: its characters, its line and
/// its column among them, the path itself, and whether its shape alone tells
/// it, of a slash or of a line.
struct Path {
    range: Range,
    path: String,
    shaped: bool,
}

/// The path of `word` that its character `at` is part of, of its line and
/// its column.
fn path(word: &[char], at: usize) -> Option<Path> {
    let (path, (first, end), place) = scan::path_span(word, at)?;
    let shaped = path.contains('/') || place.is_some();
    let end = end + place.map_or(0, |place| place.text.chars().count());
    Some(Path {
        range: (first, end),
        path,
        shaped,
    })
}

/// The paths around the character `at` of `chars` that only a file there
/// tells from other text: of the word, as `Makefile`, and of the text
/// between quotes that has spaces, as `"My notes/to do.md"`; each of its
/// characters, and the path.
pub fn files(chars: &[char], at: usize) -> Vec<(Range, String)> {
    let quoted = scan::quoted(chars, at);
    let word = word_at(chars, at);
    [quoted, word]
        .into_iter()
        .flatten()
        .filter_map(|(first, end)| {
            let found = path(&chars[first..end], at - first)?;
            let (from, to) = found.range;
            Some(((first + from, first + to), found.path))
        })
        .collect()
}

/// The mail address of `word` that its character `at` is part of, as
/// `me@example.com`; or what `ssh`, `scp` and `git` name a file of another
/// machine by, whole, as `git@example.com:acme/app.git`.
fn mail(word: &[char], at: usize) -> Option<Range> {
    let before = |c: &char| c.is_alphanumeric() || "._%+-".contains(*c);
    let after = |c: &char| c.is_alphanumeric() || matches!(c, '.' | '-');
    let of_sign = |sign: usize| {
        let mut first = sign - word[..sign].iter().rev().take_while(|c| before(c)).count();
        first += word[first..sign]
            .iter()
            .take_while(|c| !c.is_alphanumeric() && **c != '_')
            .count();
        let mut end = sign + 1 + word[sign + 1..].iter().take_while(|c| after(c)).count();
        while !word[end - 1].is_alphanumeric() && end > sign + 1 {
            end -= 1;
        }
        if first == sign || end == sign + 1 {
            return None;
        }
        let end = match remote_path(word, end) {
            Some(end) => end,
            None if is_domain(&word[sign + 1..end]) => end,
            None => return None,
        };
        holds((first, end), at).then_some((first, end))
    };
    (0..word.len())
        .filter(|&i| word[i] == '@')
        .find_map(of_sign)
}

/// Whether `host` is a domain's name, of two parts at least between its
/// dots, the last of letters, as `example.com`.
fn is_domain(host: &[char]) -> bool {
    let parts: Vec<&[char]> = host.split(|&c| c == '.').collect();
    parts.len() >= 2
        && parts.iter().all(|part| !part.is_empty())
        && parts
            .last()
            .is_some_and(|last| last.len() >= 2 && last.iter().all(|c| c.is_alphabetic()))
}

/// The end of the path of another machine that `word` holds right after its
/// host's name, which ends at `host`, as `:acme/app.git`: of a slash, or from
/// `~`, without the punctuation after it, nor the sign that ends a shell's
/// prompt, as `me@example.com:~/app$`.
fn remote_path(word: &[char], host: usize) -> Option<usize> {
    if word.get(host) != Some(&':') {
        return None;
    }
    let first = host + 1;
    let mut end = first
        + word[first..]
            .iter()
            .take_while(|c| !scan::PATH_ENDS.contains(c))
            .count();
    if end == word.len() && end > first && matches!(word[end - 1], '$' | '#' | '%') {
        end -= 1;
    }
    while end > first && ".:!?".contains(word[end - 1]) {
        end -= 1;
    }
    let path = &word[first..end];
    (path.first() == Some(&'~') || path.contains(&'/')).then_some(end)
}

/// The IP address of `word` that its character `at` is part of, of its port,
/// as `10.0.0.1:8080` and `[::1]:8080`, of its network's prefix, as
/// `10.0.0.0/8`, or of its zone, as `fe80::1%en0`.
fn address(word: &[char], at: usize) -> Option<Range> {
    let mut first = 0;
    while first <= at {
        let end = ipv4_from(word, first)
            .or_else(|| bracketed_from(word, first))
            .or_else(|| ipv6_from(word, first));
        match end {
            Some(end) if at < end => return Some((first, end)),
            Some(end) => first = end,
            None => first += 1,
        }
    }
    None
}

/// Whether an address may start at the character `first` of `word`: after no
/// letter, digit, dot nor underscore, which would make it another word's end.
fn starts(word: &[char], first: usize) -> bool {
    first == 0 || !(word[first - 1].is_alphanumeric() || matches!(word[first - 1], '.' | '_'))
}

/// Whether one may end before the character `end` of `word`: before no
/// letter, digit nor underscore, nor a dot and a digit.
fn ends(word: &[char], end: usize) -> bool {
    match word.get(end) {
        Some('.') => !word.get(end + 1).is_some_and(char::is_ascii_digit),
        Some(c) => !(c.is_alphanumeric() || *c == '_'),
        None => true,
    }
}

/// The end of the number of `word` that starts at `first`, of `most` or
/// less, its digits no more than `most`'s.
fn number_from(word: &[char], first: usize, most: u32) -> Option<usize> {
    let len = word
        .get(first..)?
        .iter()
        .take_while(|c| c.is_ascii_digit())
        .take(9)
        .count();
    let text: String = word[first..first + len].iter().collect();
    let number: u32 = text.parse().ok()?;
    (number <= most && len <= most.to_string().len()).then_some(first + len)
}

/// The end of the IPv4 address of `word` that starts at `first`, with its
/// port or its prefix after it, the port after a dot too, of two digits at
/// least, as macOS's `netstat` and `tcpdump` write it.
fn ipv4_from(word: &[char], first: usize) -> Option<usize> {
    if !starts(word, first) {
        return None;
    }
    let mut end = number_from(word, first, 255)?;
    for _ in 0..3 {
        if word.get(end) != Some(&'.') {
            return None;
        }
        end = number_from(word, end + 1, 255)?;
    }
    if !ends(word, end) {
        return (word.get(end) == Some(&'.'))
            .then(|| number_from(word, end + 1, 65_535))
            .flatten()
            .filter(|&port| port > end + 2 && ends(word, port));
    }
    Some(after_address(word, end, 32, true))
}

/// The end of an address that ends at `end` in `word`, with the port after
/// it, of `:`, where it can have one, or its network's prefix, of `/` and
/// `bits` at most.
fn after_address(word: &[char], end: usize, bits: u32, port: bool) -> usize {
    let after = match word.get(end) {
        Some(':') if port => number_from(word, end + 1, 65_535),
        Some('/') => number_from(word, end + 1, bits),
        _ => None,
    };
    after.filter(|&after| ends(word, after)).unwrap_or(end)
}

/// The end of the IPv6 address between brackets of `word`, whose first one
/// is at `first`, with the port after it, which it has.
fn bracketed_from(word: &[char], first: usize) -> Option<usize> {
    if word[first] != '[' {
        return None;
    }
    let close = ipv6_from(word, first + 1).filter(|&end| word.get(end) == Some(&']'))?;
    Some(after_address(word, close + 1, 0, true)).filter(|&end| end > close + 1)
}

/// The end of the IPv6 address of `word` that starts at `first`, with its
/// zone and its prefix after it.
fn ipv6_from(word: &[char], first: usize) -> Option<usize> {
    let part = |c: &char| c.is_ascii_hexdigit() || matches!(c, ':' | '.');
    if !word.get(first).is_some_and(|c| part(c) && *c != '.') || !starts(word, first) {
        return None;
    }
    let mut end = first
        + word[first..]
            .iter()
            .take_while(|c| part(c))
            .take(LONGEST_ADDRESS)
            .count();
    // A sentence's punctuation after it, not the `::` that ends one.
    let after = |end: usize| {
        let text = &word[first..end];
        text.ends_with(&['.'])
            || text.ends_with(&[':']) && !text.ends_with(&[':', ':'])
            || text.ends_with(&[':', ':', ':'])
    };
    while after(end) {
        end -= 1;
    }
    let text: String = word[first..end].iter().collect();
    let digits = text.contains(|c: char| c.is_ascii_hexdigit());
    if !digits || text.parse::<Ipv6Addr>().is_err() || !ends(word, end) {
        return None;
    }
    if word.get(end) == Some(&'%') {
        let zone = word[end + 1..]
            .iter()
            .take_while(|c| c.is_ascii_alphanumeric())
            .count();
        if zone > 0 {
            end += 1 + zone;
        }
    }
    Some(after_address(word, end, 128, false))
}

/// The hash of `word` that its character `at` is part of: from 7 to 128
/// hexadecimal digits, of a digit and a letter at least, as git's and
/// SHA-256's, or a UUID.
fn hash(word: &[char], at: usize) -> Option<Range> {
    let lone = |first: usize, end: usize| {
        let other = |c: &char| c.is_alphanumeric() || *c == '_';
        !(first > 0 && other(&word[first - 1])) && !word.get(end).is_some_and(other)
    };
    let uuid = |first: usize| {
        let text = word.get(first..first + UUID.len())?;
        let same = text.iter().zip(UUID.chars()).all(|(c, of)| match of {
            '-' => *c == '-',
            _ => c.is_ascii_hexdigit(),
        });
        (same && lone(first, first + UUID.len())).then_some((first, first + UUID.len()))
    };
    if let Some(found) = (at.saturating_sub(UUID.len() - 1)..=at).find_map(uuid) {
        return Some(found);
    }
    let digit = |c: &&char| c.is_ascii_hexdigit();
    // One digit past the longest on each side, which tells a longer run.
    let first = at - word[..at].iter().rev().take_while(digit).take(129).count();
    let end = at + word[at..].iter().take_while(digit).take(129).count();
    let text = &word[first..end];
    ((7..=128).contains(&text.len())
        && text.iter().any(char::is_ascii_digit)
        && text.iter().any(char::is_ascii_alphabetic)
        && holds((first, end), at)
        && lone(first, end))
    .then_some((first, end))
}

/// A UUID's shape, of a digit at each `0`.
const UUID: &str = "00000000-0000-0000-0000-000000000000";

/// The text between the innermost quotes around the character `at` of
/// `chars`, a line's, or that it is one of, without them; none of nothing
/// between them.
pub fn quoted(chars: &[char], at: usize) -> Option<Range> {
    QUOTES
        .iter()
        .filter_map(|&quotes| between(chars, at, quotes))
        .min_by_key(|(first, end)| end - first)
}

/// The text between the quotes `open` and `close` around the character `at`
/// of `chars`, as they pair from the line's start: a quote that is its own
/// closing one opens after no letter nor digit, and closes before none, so
/// that an apostrophe is none; one after a backslash is text.
fn between(chars: &[char], at: usize, (open, close): (char, char)) -> Option<Range> {
    let same = open == close;
    let escaped = |i: usize| i > 0 && chars[i - 1] == '\\' && !(i > 1 && chars[i - 2] == '\\');
    let opens = |&i: &usize| {
        chars[i] == open && !escaped(i) && !(same && i > 0 && chars[i - 1].is_alphanumeric())
    };
    let closes = |&i: &usize| {
        chars[i] == close
            && !escaped(i)
            && !(same && chars.get(i + 1).is_some_and(|c| c.is_alphanumeric()))
    };
    let mut from = 0;
    loop {
        let first = (from..=at.min(chars.len().checked_sub(1)?)).find(opens)?;
        let end = (first + 1..chars.len()).find(closes)?;
        if end >= at {
            return (end > first + 1).then_some((first + 1, end));
        }
        from = end + 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is selected around the character of `marked` that `^` comes
    /// before, which is no part of the text, of the shapes and the quotes
    /// alone.
    fn at(marked: &str) -> Option<String> {
        let (chars, at) = unmarked(marked);
        longest(things(&chars, at))
            .or_else(|| quoted(&chars, at))
            .map(|(first, end)| chars[first..end].iter().collect())
    }

    /// The characters of `marked` without its `^`, and the one after it.
    fn unmarked(marked: &str) -> (Vec<char>, usize) {
        let at = marked.chars().position(|c| c == '^').unwrap();
        (marked.replacen('^', "", 1).chars().collect(), at)
    }

    /// Asserts that each character of `thing` within `before` and `after`
    /// selects it, whole, and that the ones next to it do not.
    #[track_caller]
    fn whole(before: &str, thing: &str, after: &str) {
        let chars: Vec<char> = format!("{before}{thing}{after}").chars().collect();
        let first = before.chars().count();
        let end = first + thing.chars().count();
        for at in first.saturating_sub(1)..chars.len().min(end + 1) {
            let found = longest(things(&chars, at));
            let same = found == Some((first, end));
            assert_eq!(same, (first..end).contains(&at), "{at}: {found:?}");
        }
    }

    #[test]
    fn a_url_and_a_path_with_its_line_are_whole() {
        whole("see (", "https://lokyr.dev/a?b=1#c", "), then");
        whole("", "mailto:me@lokyr.dev", "");
        whole("  --> ", "src/main.rs:42:7", " error");
        whole("in ", "~/Notes/to\\ do.md", ", and");
        whole("(", "main.rs:42", ")");
        whole("", "/usr/local/bin", "");
    }

    #[test]
    fn a_url_of_any_scheme_is_whole() {
        whole("clone ", "ssh://git@github.com:22/acme/app.git", ".");
        whole("pip install ", "git+https://lokyr.dev/a.git@v1#egg=a", "");
        whole("(", "s3://bucket/key", ")");
        whole("open ", "vscode://file/a/b.rs:4", ",");
        whole("", "x-apple.systempreferences://a", "");
        whole("url=", "ftp://lokyr.dev/a", "");
        whole("“", "FTP://lokyr.dev/a", "”.");
        // One that holds another is whole.
        whole("", "web+a://b?of=ftp://c/d", "");
        // After a sentence's dot or a dash, one that opens is itself.
        whole("e.g.", "https://lokyr.dev/a", "");
        whole("--", "https://lokyr.dev/a", "");
        // Of no scheme, or nothing after it, none.
        for text in ["://lok^yr", "1://lok^yr", "ftp:/^/", "ftp:^//..", "日://^x"] {
            assert_eq!(at(text), None, "{text}");
        }
        // Of two next to each other, the one of the character.
        assert_eq!(at("ftp://a|s3:^//b|x").as_deref(), Some("s3://b"));
        assert_eq!(at("ftp://^a|s3://b|x").as_deref(), Some("ftp://a"));
        assert_eq!(at("ftp://a|s3://b|^x"), None);
    }

    #[test]
    fn a_name_of_no_shape_is_nothing() {
        for text in [
            "ca^rgo test",
            "README.^md",
            "^",
            "a ^ b",
            "it^'s",
            "a^@b",
            "12^34567",
        ] {
            assert_eq!(at(text), None, "{text}");
        }
        assert_eq!(things(&[], 0), []);
        assert_eq!(things(&['a'], 1), []);
    }

    #[test]
    fn a_mail_address_is_whole_without_the_punctuation_around_it() {
        whole("<", "jane.doe+tag@mail.example.com", ">,");
        whole("to ", "me@example.com", ".");
        whole("..", "me@example.com", "-");
        whole("", "_me@example.com", "");
        whole("", "me@lokyr.io", "");
        // A host of no domain, and an address of no name, are none.
        for text in [
            "me^@localhost",
            "^@example.com",
            "me@^.com",
            "me@example.^12",
            "me@example.^c1",
            "me@example.^c",
            "me^@",
        ] {
            assert_eq!(at(text), None, "{text}");
        }
        // Of two next to each other, the one of the character.
        assert_eq!(at("a@b.dev,c^@d.dev").as_deref(), Some("c@d.dev"));
    }

    #[test]
    fn a_file_of_another_machine_is_whole() {
        whole("From ", "git@example.com:acme/app.git", ".");
        whole("scp ", "pi@raspberry:/etc/hosts", " .");
        whole("scp ", "pi@raspberry:~", " .");
        whole("scp ", "pi@b:/etc", " .");
        // The sign that ends a shell's prompt is none of it, within it is.
        whole("(venv) ", "pi@raspberry:~/app", "$ ls");
        whole("", "root@b:/etc", "#");
        whole("", "pi@b:~", "%");
        whole("scp ", "pi@b:~/a$b#c", " .");
        // Of no host's name, none.
        let (chars, sign) = unmarked("me^@:/etc");
        assert_eq!(mail(&chars, sign), None);
        // What follows the host is no path: the address alone.
        assert_eq!(
            at("me^@example.com: hello").as_deref(),
            Some("me@example.com")
        );
        assert_eq!(
            at("me^@example.com:hello").as_deref(),
            Some("me@example.com")
        );
    }

    #[test]
    fn an_ipv4_address_is_whole_with_its_port_or_its_prefix() {
        whole("from ", "192.168.1.118", ".");
        whole("on ", "10.0.0.1:8080", ",");
        whole("(", "10.0.0.0/8", ")");
        whole("inet ", "255.255.255.255", "");
        whole("on ", "10.0.0.1:65535", ",");
        whole("tcp4 ", "192.168.1.5.52345", " ");
        whole("> ", "1.1.1.1.53", ": ");
        // A port or a prefix past the most is none of it.
        assert_eq!(address_at("10.0.^0.1:65536").as_deref(), Some("10.0.0.1"));
        assert_eq!(address_at("10.0.^0.1:70000").as_deref(), Some("10.0.0.1"));
        assert_eq!(address_at("10.0.^0.1/33").as_deref(), Some("10.0.0.1"));
        for text in [
            "1^.2.3",
            "256.1.^1.1",
            "1.1.^1.256",
            "1.2.3.^4.5",
            "1.2.3.^4.65536",
            "1.2.3.^4.50.6",
            "1.2.3.^4_50",
            "v1.2.^3.4",
            "1.2.3.^4a",
            "1.2.3.0^004",
        ] {
            assert_eq!(address_at(text), None, "{text}");
        }
    }

    #[test]
    fn an_ipv6_address_is_whole_with_its_zone_its_prefix_or_its_port() {
        whole("inet6 ", "fe80::1%en0", " prefixlen");
        whole("inet6 ", "2001:db8::8a2e:370:7334", ",");
        whole("", "2001:db8::/32", "");
        whole("on ", "::1", ".");
        whole("on ", "[::1]:8080", ".");
        whole("", "::ffff:192.0.2.1", "");
        whole("route ", "2001:db8::", ": up");
        // A sign with no zone after it is none of it.
        whole("ping ", "fe80::1", "% done");
        assert_eq!(address_at("[2001:db8::^1]").as_deref(), Some("2001:db8::1"));
        // Neither a prefix past the most, nor a port without brackets.
        assert_eq!(address_at("fe80::^1/129").as_deref(), Some("fe80::1"));
        assert_eq!(
            address_at("fe80::^1%en0:22").as_deref(),
            Some("fe80::1%en0")
        );
        // A time, a C++ name and a lone `::` are none.
        for text in [
            "12:34^:56",
            "std::^string",
            "a ^:: b",
            "^:",
            "fe80^::1::2",
            "x::^1",
        ] {
            assert_eq!(address_at(text), None, "{text}");
        }
    }

    /// The IP address of `marked`'s word around its `^`.
    fn address_at(marked: &str) -> Option<String> {
        let (chars, at) = unmarked(marked);
        let (first, end) = word_at(&chars, at)?;
        let word = &chars[first..end];
        address(word, at - first).map(|(first, end)| word[first..end].iter().collect())
    }

    #[test]
    fn a_hash_and_a_uuid_are_whole() {
        whole("commit ", "9f2c1ab", ",");
        whole("", "d4e31424f0c2b1a09f8e7d6c5b4a39281706f5e4", "");
        whole("sha256:", &"0a".repeat(32), "");
        whole("", &"0a".repeat(64), "");
        whole("id=", "123E4567-e89b-12d3-a456-426614174000", ";");
        for text in [
            // Six digits, no digit, no letter, and part of a longer word.
            "9f2c^1a",
            "defa^ced",
            "1234^5678",
            "9f2c^1abz",
            "_9f2c^1ab",
        ] {
            assert_eq!(at(text), None, "{text}");
        }
        assert_eq!(at(&format!("^0{}", "0a".repeat(64))), None);
        assert_eq!(at(&format!("^{}", "0a".repeat(65))), None);
        assert_eq!(at(&format!("{}^0a", "0a".repeat(200))), None);
        // Of another character, no UUID: its first part alone.
        assert_eq!(
            at("^123e4567-e89b-12d3-a456-42661417400z").as_deref(),
            Some("123e4567")
        );
        // A UUID one digit too long is its parts, none of seven digits but
        // the first and the last.
        assert_eq!(
            at("123e4567-e89b-12d3-a456-4266141740^00a").as_deref(),
            Some("426614174000a")
        );
    }

    #[test]
    fn quotes_give_the_text_between_them_where_nothing_else_is() {
        assert_eq!(
            at(r#"say "hello the^re" now"#).as_deref(),
            Some("hello there")
        );
        assert_eq!(at("say `cargo ^test` now").as_deref(), Some("cargo test"));
        assert_eq!(at("“un ^caffè”").as_deref(), Some("un caffè"));
        assert_eq!(at("«un ^caffè»").as_deref(), Some("un caffè"));
        assert_eq!(at("「日^本」").as_deref(), Some("日本"));
        // On a quote, its text too.
        assert_eq!(at(r#"^"a b""#).as_deref(), Some("a b"));
        assert_eq!(at(r#""a b^""#).as_deref(), Some("a b"));
        // The innermost of two.
        assert_eq!(at(r#""run 'a ^b' now""#).as_deref(), Some("a b"));
        assert_eq!(at(r#""r^un 'a b' now""#).as_deref(), Some("run 'a b' now"));
        // Between two quoted texts, and of one that does not close, none.
        assert_eq!(at(r#""a" ^and "b""#), None);
        assert_eq!(at(r#"5" ^wide"#), None);
        assert_eq!(at(r#"a "" ^b"#), None);
        assert_eq!(at(r#"^"""#), None);
        // One character, spaces at the ends, and quotes next to others.
        assert_eq!(at(r#""^a""#).as_deref(), Some("a"));
        assert_eq!(at(r#"" a ^b ""#).as_deref(), Some(" a b "));
        assert_eq!(at(r#""a""^b""#).as_deref(), Some("b"));
        assert_eq!(at(r#""" ^b """#), None);
        assert_eq!(at(r#""a " ^b "c""#), None);
        // An apostrophe is no quote, and an escaped quote is text.
        assert_eq!(at("don't say 'a ^b' now").as_deref(), Some("a b"));
        assert_eq!(at("it's what they're ^after"), None);
        assert_eq!(at("'it's ^here'").as_deref(), Some("it's here"));
        assert_eq!(at(r#""a \"^b\" c""#).as_deref(), Some(r#"a \"b\" c"#));
        assert_eq!(at(r#""a\\" ^b"#), None);
        // One escaped at the line's start too.
        assert_eq!(at(r#"\"a ^b" c"#), None);
        // A URL between them is itself.
        assert_eq!(
            at(r#""see https://^lokyr.dev now""#).as_deref(),
            Some("https://lokyr.dev")
        );
    }

    #[test]
    fn the_longest_wins_and_the_first_of_those_as_long() {
        assert_eq!(longest([]), None);
        assert_eq!(longest([(2, 4), (1, 5), (0, 4)]), Some((1, 5)));
        assert_eq!(longest([(1, 3), (2, 4)]), Some((1, 3)));
        // The hash of a URL's path is the URL's.
        whole("", "https://lokyr.dev/commit/9f2c1ab", "");
    }

    #[test]
    fn a_file_s_name_is_the_word_s_and_the_quoted_text_s() {
        let of = |marked: &str| -> Vec<(String, String)> {
            let (chars, at) = unmarked(marked);
            files(&chars, at)
                .into_iter()
                .map(|((first, end), path)| (chars[first..end].iter().collect(), path))
                .collect()
        };
        let pair = |text: &str, path: &str| (text.to_owned(), path.to_owned());
        assert_eq!(of("in Make^file, then"), [pair("Makefile", "Makefile")]);
        assert_eq!(of("main.rs:4^2"), [pair("main.rs:42", "main.rs")]);
        assert_eq!(
            of(r#"open "My notes/to ^do.md":"#).first(),
            Some(&pair("My notes/to do.md", "My notes/to do.md"))
        );
        assert_eq!(of("a ^ b"), []);
    }

    /// The pattern of the config of `pattern`, of the template `url`.
    fn of(pattern: &str, url: Option<&str>) -> Pattern {
        Pattern {
            regex: compiled(pattern).unwrap(),
            url: url.map(str::to_owned),
        }
    }

    #[test]
    fn a_match_s_url_is_its_template_s_of_the_match_s_groups() {
        let url = |pattern: &str, template: &str, marked: &str| -> Option<String> {
            let (chars, at) = unmarked(marked);
            let text: String = chars.iter().collect();
            let pattern = of(pattern, Some(template));
            let [(_, url)] = &matches(&text, at, [&pattern])[..] else {
                return None;
            };
            url.clone()
        };
        let tickets = r"([A-Z]+)-(\d+)";
        assert_eq!(
            url(tickets, "https://t.dev/$1/$2?of=$0&$$", "è AB-1, CD-4^2").as_deref(),
            Some("https://t.dev/CD/42?of=CD-42&$")
        );
        assert_eq!(url(tickets, "https://t.dev/$0", "AB-1^, CD-42"), None);
        // A group of no part, and what is around the match, which tells
        // whether it is one, as the search that found it does.
        assert_eq!(
            url(r"\bv(\d)(x)?\b", "https://t.dev/$1$2", "av1 v^2").as_deref(),
            Some("https://t.dev/2")
        );
        // Of the match that starts there, not one within it.
        assert_eq!(
            url("a|ab|b", "https://t.dev/$0", "a^b").as_deref(),
            Some("https://t.dev/b")
        );
        // Of what the search looked at alone, as the match.
        let long = "x".repeat(3 * PATTERN_REACH);
        let found = matches(&long, 0, [&of("x+", Some("$0"))]);
        let looked = "x".repeat(PATTERN_REACH);
        assert_eq!(found, [((0, PATTERN_REACH), Some(looked))]);
        let text = "PROJ-42";
        assert_eq!(matches(text, 0, [&of("PROJ", None)]), [((0, 4), None)]);
    }

    #[test]
    fn a_pattern_s_match_is_the_one_of_the_character() {
        let one = |pattern: &str, marked: &str| -> Option<String> {
            let (chars, at) = unmarked(marked);
            let text: String = chars.iter().collect();
            let pattern = of(pattern, None);
            longest(
                matches(&text, at, [&pattern])
                    .into_iter()
                    .map(|(range, _)| range),
            )
            .map(|(first, end)| chars[first..end].iter().collect())
        };
        let names = r"\w+(::\w+)+";
        assert_eq!(
            one(names, "use std::fs::^read, a::b").as_deref(),
            Some("std::fs::read")
        );
        assert_eq!(one(names, "use std::fs, a::^b").as_deref(), Some("a::b"));
        assert_eq!(one(names, "u^se std::fs"), None);
        assert_eq!(one(names, "std::fs^ a::b"), None);
        // Of characters of several bytes, before it and within it.
        assert_eq!(
            one(names, "日本 «è» caffè::^日本 ok").as_deref(),
            Some("caffè::日本")
        );
        // A pattern that matches nothing at some characters goes on.
        assert_eq!(one("x*", "日 xx^x"), Some("xxx".to_owned()));
        assert_eq!(one("x*", "x ^y"), None);
        assert_eq!(one("(?i)AB", "ab^aB").as_deref(), Some("aB"));
        // A line's start is the line's, whatever the reach.
        let far = format!("{}^a", "b".repeat(PATTERN_REACH));
        assert_eq!(one("^b+a", &far).map(|text| text.len()), Some(1001));
        let past = format!("b{far}");
        assert_eq!(one("^b+a", &past), None);
        assert_eq!(one("b+a", &past).map(|text| text.len()), Some(1001));
    }

    #[test]
    fn a_long_line_of_brackets_quotes_or_colons_is_nothing() {
        for unit in [
            "[", "[[::", "(", "\"", "'", ":", "/:", "@", "a@b:", "\\", "://", "a://|",
        ] {
            let chars: Vec<char> = unit.chars().cycle().take(4_000).collect();
            for at in [0, 2_000, 3_999] {
                for (first, end) in things(&chars, at) {
                    assert!((first..end).contains(&at), "{unit} {at}");
                }
                files(&chars, at);
                quoted(&chars, at);
            }
        }
    }

    #[test]
    fn a_pattern_that_does_not_read_or_is_too_large_is_refused() {
        for (pattern, why) in [
            ("(", "unclosed group"),
            ("a[b", "unclosed character class"),
            (r"a\y", "unrecognized escape sequence"),
            (r"\w{100}", "too large"),
            (r"(\w{1000}){1000}", "too large"),
        ] {
            assert_eq!(compiled(pattern).unwrap_err(), why, "{pattern}");
        }
        for pattern in [r"\w+(::\w+)+", r"[\w-]{11}", r"[\w.-]+@[\w.-]+\.\w{2,8}"] {
            assert!(compiled(pattern).is_ok(), "{pattern}");
        }
    }
}
