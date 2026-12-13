//! The escapes of tmux's text: `%output`'s data, of a backslash and each
//! control character as three octal digits (`\134`, `\033`), and
//! `capture-pane -C`'s lines, which write a backslash as two (`\\`).

/// `text` of its escapes undone: three octal digits after a backslash
/// their byte, two backslashes one; any other backslash stays as it is.
pub fn unescape(text: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut at = 0;
    while at < text.len() {
        let byte = text[at];
        if byte == b'\\' {
            if let Some(octal) = text.get(at + 1..at + 4).and_then(octal) {
                bytes.push(octal);
                at += 4;
                continue;
            }
            if text.get(at + 1) == Some(&b'\\') {
                bytes.push(b'\\');
                at += 2;
                continue;
            }
        }
        bytes.push(byte);
        at += 1;
    }
    bytes
}

/// The byte of three octal digits, up to `\377`.
fn octal(digits: &[u8]) -> Option<u8> {
    let mut value: u16 = 0;
    for &digit in digits {
        if !(b'0'..=b'7').contains(&digit) {
            return None;
        }
        value = value * 8 + u16::from(digit - b'0');
    }
    u8::try_from(value).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn octal_escapes_become_their_bytes() {
        assert_eq!(unescape(b"\\015\\033[K$ "), b"\r\x1b[K$ ");
        assert_eq!(unescape(b"a\\134b"), b"a\\b");
        assert_eq!(unescape(b"\\1340"), b"\\0");
        assert_eq!(unescape(b"\\377"), [0xff]);
    }

    #[test]
    fn two_backslashes_are_one() {
        assert_eq!(unescape(b"\\\\n"), b"\\n");
        assert_eq!(unescape(b"\\\\\\033"), b"\\\x1b");
    }

    #[test]
    fn other_backslashes_stay() {
        assert_eq!(unescape(b"\\400"), b"\\400");
        assert_eq!(unescape(b"\\08"), b"\\08");
        assert_eq!(unescape(b"\\x"), b"\\x");
        assert_eq!(unescape(b"end\\"), b"end\\");
        assert_eq!(unescape(b"\\01"), b"\\01");
    }

    #[test]
    fn other_bytes_pass_as_they_are() {
        assert_eq!(unescape("é ✔".as_bytes()), "é ✔".as_bytes());
        assert_eq!(unescape(b"\t"), b"\t");
    }
}
