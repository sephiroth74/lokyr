//! A schema's descriptions as the page shows them: the same text makes the
//! config's guide, which is Markdown, while the page's text takes no
//! marks.

/// `text`, of Markdown, without the marks of its code and of its links: a
/// code's text as it is, and of a link its words alone. A mark that nothing
/// closes stays, as Markdown keeps it.
pub(crate) fn without_marks(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(['`', '[']) {
        plain.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some((code, after)) = code(rest) {
            plain.push_str(code);
            rest = after;
        } else if let Some((words, after)) = link(rest) {
            plain.push_str(&without_marks(words));
            rest = after;
        } else {
            let marks = backquotes(rest).max(1);
            plain.push_str(&rest[..marks]);
            rest = &rest[marks..];
        }
    }
    plain.push_str(rest);
    plain
}

/// The backquotes that `text` starts with.
fn backquotes(text: &str) -> usize {
    text.bytes().take_while(|byte| *byte == b'`').count()
}

/// The text of the code that `text` starts with, between two runs of as
/// many backquotes, and what comes after it.
fn code(text: &str) -> Option<(&str, &str)> {
    let marks = backquotes(text);
    if marks == 0 {
        return None;
    }
    let inside = &text[marks..];
    let mut at = 0;
    loop {
        at += inside[at..].find('`')?;
        let closing = backquotes(&inside[at..]);
        if closing == marks {
            break;
        }
        at += closing;
    }
    let code = &inside[..at];
    // A space at both ends sets off a code that starts or ends of a
    // backquote, and is none of it.
    let code = code
        .strip_prefix(' ')
        .and_then(|code| code.strip_suffix(' '))
        .filter(|code| !code.trim().is_empty())
        .unwrap_or(code);
    Some((code, &inside[at + marks..]))
}

/// The words of the link that `text` starts with, `[words](address)`, and
/// what comes after it. A bracket within a code of the words is no end of
/// them.
fn link(text: &str) -> Option<(&str, &str)> {
    let inside = text.strip_prefix('[')?;
    let mut at = 0;
    let mut open = 0_usize;
    loop {
        at += inside[at..].find(['`', '[', ']'])?;
        match inside.as_bytes()[at] {
            b'`' => {
                at = match code(&inside[at..]) {
                    Some((_, after)) => inside.len() - after.len(),
                    None => at + backquotes(&inside[at..]),
                };
                continue;
            }
            b'[' => open += 1,
            _ if open == 0 => break,
            _ => open -= 1,
        }
        at += 1;
    }
    let address = inside[at + 1..].strip_prefix('(')?;
    let end = address.find(')')?;
    Some((&inside[..at], &address[end + 1..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_description_shows_the_words_of_its_marks() {
        for (text, shown) in [
            ("The size of the text.", "The size of the text."),
            (
                "The `TERM` that programs see, of `.` and `_`.",
                "The TERM that programs see, of . and _.",
            ),
            (
                "Without [`smooth-blink`](#smooth-blink), in ms.",
                "Without smooth-blink, in ms.",
            ),
            ("[Two words](https://lokyr.dev) of it", "Two words of it"),
            // What code holds is no mark.
            (
                "Takes `[font]`'s, as `printf '\\a'`",
                "Takes [font]'s, as printf '\\a'",
            ),
            ("`[a](b)` as it is", "[a](b) as it is"),
            ("[`]`](#a) and `` a`b ``", "] and a`b"),
            // Nor what closes nothing.
            (
                "A ` alone, [brackets] and [more",
                "A ` alone, [brackets] and [more",
            ),
            ("``two `one` and [open](here", "``two one and [open](here"),
            ("[a [b] c](d)è", "a [b] cè"),
            ("", ""),
        ] {
            assert_eq!(without_marks(text), shown, "{text}");
        }
    }

    #[test]
    fn no_description_of_lokyr_s_own_schemas_shows_a_mark() {
        /// The descriptions of `schema`, shown as the page shows them.
        fn shown(schema: &serde_json::Value, into: &mut Vec<String>) {
            match schema {
                serde_json::Value::Object(object) => {
                    if let Some(serde_json::Value::String(text)) = object.get("description") {
                        into.push(without_marks(text));
                    }
                    object.values().for_each(|value| shown(value, into));
                }
                serde_json::Value::Array(values) => {
                    values.iter().for_each(|value| shown(value, into));
                }
                _ => {}
            }
        }
        for schema in [
            include_str!("../../../crates/kernel/config.schema.json"),
            include_str!("../../links/links.schema.json"),
            include_str!("../../blocks/blocks.schema.json"),
            include_str!("../../command-header/command-header.schema.json"),
        ] {
            let mut texts = Vec::new();
            shown(&serde_json::from_str(schema).unwrap(), &mut texts);
            assert!(!texts.is_empty());
            for text in texts {
                assert!(!text.contains('`') && !text.contains("]("), "{text}");
            }
        }
    }
}
