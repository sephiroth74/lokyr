//! The ids that tmux gives its panes (`%1`), windows (`@1`) and sessions
//! (`$1`), each a number after its sign, unique within the server's life.

use std::fmt;

macro_rules! id {
    ($(#[$doc:meta])* $name:ident, $sign:literal) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(pub u32);

        impl $name {
            /// The sign before the number.
            pub const SIGN: u8 = $sign;

            /// The id of `text`, its sign and a number of no sign nor
            /// space, as tmux prints it; `None` of anything else.
            pub fn parse(text: &[u8]) -> Option<Self> {
                match text.split_first() {
                    Some((&$sign, digits)) => number(digits).map(Self),
                    _ => None,
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}{}", char::from($sign), self.0)
            }
        }
    };
}

id!(
    /// A pane of the tmux server, `%<n>`.
    PaneId,
    b'%'
);
id!(
    /// A window of the tmux server, `@<n>`.
    WindowId,
    b'@'
);
id!(
    /// A session of the tmux server, `$<n>`.
    SessionId,
    b'$'
);

/// A number of decimal digits alone, which fits in a `u32`.
pub(crate) fn number(digits: &[u8]) -> Option<u32> {
    if digits.is_empty() || digits.len() > 10 || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(digits).ok()?.parse().ok()
}

/// A number of decimal digits alone, which fits in a `u64`.
pub(crate) fn long_number(digits: &[u8]) -> Option<u64> {
    if digits.is_empty() || digits.len() > 20 || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(digits).ok()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_read_their_sign_and_number() {
        assert_eq!(PaneId::parse(b"%0"), Some(PaneId(0)));
        assert_eq!(WindowId::parse(b"@12"), Some(WindowId(12)));
        assert_eq!(SessionId::parse(b"$4294967295"), Some(SessionId(u32::MAX)));
        assert_eq!(PaneId(7).to_string(), "%7");
        assert_eq!(WindowId(7).to_string(), "@7");
        assert_eq!(SessionId(7).to_string(), "$7");
    }

    #[test]
    fn ids_of_another_sign_or_no_number_are_refused() {
        for text in [
            &b"@1"[..],
            b"%",
            b"%-1",
            b"%+1",
            b"% 1",
            b"%1 ",
            b"%4294967296",
            b"%99999999999",
            b"1",
            b"",
        ] {
            assert_eq!(PaneId::parse(text), None, "{text:?}");
        }
    }
}
