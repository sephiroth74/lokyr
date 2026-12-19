//! The notifications of tmux's control mode: a line of `%` and a name,
//! outside a command's reply, telling what changed.

use crate::escape::unescape;
use crate::id::{PaneId, SessionId, WindowId, long_number};
use crate::layout::{Layout, LayoutError};

/// A notification of tmux's control mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notification {
    /// `%output`: what a pane's program wrote.
    Output {
        /// The pane.
        pane: PaneId,
        /// Its bytes, of their escapes undone.
        data: Vec<u8>,
    },
    /// `%extended-output`, of the client's `pause-after` flag: what a pane's
    /// program wrote, and how long tmux held it.
    ExtendedOutput {
        /// The pane.
        pane: PaneId,
        /// The milliseconds that tmux held the bytes before it sent them.
        age: u64,
        /// Its bytes, of their escapes undone.
        data: Vec<u8>,
    },
    /// `%window-add`: a window linked into the client's session.
    WindowAdd {
        /// The window.
        window: WindowId,
    },
    /// `%window-close`: a window of the client's session closed.
    WindowClose {
        /// The window.
        window: WindowId,
    },
    /// `%window-renamed`: a window of the client's session took a name.
    WindowRenamed {
        /// The window.
        window: WindowId,
        /// Its name.
        name: String,
    },
    /// `%unlinked-window-add`: a window made in another session.
    UnlinkedWindowAdd {
        /// The window.
        window: WindowId,
    },
    /// `%unlinked-window-close`: a window of another session closed.
    UnlinkedWindowClose {
        /// The window.
        window: WindowId,
    },
    /// `%unlinked-window-renamed`: a window of another session took a name.
    UnlinkedWindowRenamed {
        /// The window.
        window: WindowId,
        /// Its name.
        name: String,
    },
    /// `%layout-change`: a window's panes laid out anew.
    LayoutChange {
        /// The window.
        window: WindowId,
        /// Its layout.
        layout: Layout,
        /// Its layout as shown, of a zoomed pane alone; tmux 2.9 and later.
        visible: Option<Layout>,
        /// Its flags, as `*` of the session's window and `Z` of a zoomed
        /// pane; tmux 2.9 and later.
        flags: String,
    },
    /// `%window-pane-changed`: a window's active pane changed.
    WindowPaneChanged {
        /// The window.
        window: WindowId,
        /// Its active pane.
        pane: PaneId,
    },
    /// `%session-changed`: the client attached to a session.
    SessionChanged {
        /// The session.
        session: SessionId,
        /// Its name.
        name: String,
    },
    /// `%client-session-changed`: another client attached to a session.
    ClientSessionChanged {
        /// The other client's name.
        client: String,
        /// The session.
        session: SessionId,
        /// Its name.
        name: String,
    },
    /// `%session-renamed`: a session took a name.
    SessionRenamed {
        /// The session.
        session: SessionId,
        /// Its name.
        name: String,
    },
    /// `%sessions-changed`: a session was made or closed.
    SessionsChanged,
    /// `%session-window-changed`: a session's current window changed.
    SessionWindowChanged {
        /// The session.
        session: SessionId,
        /// Its current window.
        window: WindowId,
    },
    /// `%pane-mode-changed`: a pane went into a mode, as copy mode, or
    /// left it.
    PaneModeChanged {
        /// The pane.
        pane: PaneId,
    },
    /// `%pause`: tmux holds a pane's output, which the client fell behind
    /// of, until the client asks for it again.
    Pause {
        /// The pane.
        pane: PaneId,
    },
    /// `%continue`: a held pane's output comes again.
    Continue {
        /// The pane.
        pane: PaneId,
    },
    /// `%subscription-changed`: the value of a format that the client
    /// subscribed to changed, of a session, a window or a pane.
    SubscriptionChanged {
        /// The subscription's name.
        name: String,
        /// The session.
        session: SessionId,
        /// The window, of a window's or a pane's.
        window: Option<WindowId>,
        /// The pane, of a pane's.
        pane: Option<PaneId>,
        /// The format's value.
        value: String,
    },
    /// `%exit`: the client leaves the control mode, the end of its lines.
    Exit {
        /// Why, where tmux tells it.
        reason: Option<String>,
    },
    /// A notification that this crate does not read, as tmux's newer ones.
    Other {
        /// Its name, after the `%`.
        name: String,
        /// What follows its name and a space.
        rest: Vec<u8>,
    },
}

/// Why a notification's line is not one of its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Malformed {
    /// Its words are not those of its kind.
    Words,
    /// Its layout is not one.
    Layout(LayoutError),
}

impl std::fmt::Display for Malformed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Words => f.write_str("its words are not those of its kind"),
            Self::Layout(error) => write!(f, "its layout is not one: {error}"),
        }
    }
}

impl std::error::Error for Malformed {}

impl Notification {
    /// About how many bytes the notification holds, of its texts, its
    /// bytes and its layouts' cells, so that a queue of them is bounded in
    /// memory and not in count alone.
    pub fn weight(&self) -> usize {
        let layout = |layout: &Layout| layout.cell_count() * size_of::<crate::Cell>();
        size_of::<Self>()
            + match self {
                Self::Output { data, .. } | Self::ExtendedOutput { data, .. } => data.len(),
                Self::WindowRenamed { name, .. }
                | Self::UnlinkedWindowRenamed { name, .. }
                | Self::SessionChanged { name, .. }
                | Self::SessionRenamed { name, .. } => name.len(),
                Self::ClientSessionChanged { client, name, .. } => client.len() + name.len(),
                Self::LayoutChange {
                    layout: laid,
                    visible,
                    flags,
                    ..
                } => layout(laid) + visible.as_ref().map_or(0, layout) + flags.len(),
                Self::SubscriptionChanged { name, value, .. } => name.len() + value.len(),
                Self::Exit { reason } => reason.as_ref().map_or(0, String::len),
                Self::Other { name, rest } => name.len() + rest.len(),
                Self::WindowAdd { .. }
                | Self::WindowClose { .. }
                | Self::UnlinkedWindowAdd { .. }
                | Self::UnlinkedWindowClose { .. }
                | Self::WindowPaneChanged { .. }
                | Self::SessionsChanged
                | Self::SessionWindowChanged { .. }
                | Self::PaneModeChanged { .. }
                | Self::Pause { .. }
                | Self::Continue { .. } => 0,
            }
    }

    /// The notification of `line`, which starts with `%`, of its end taken
    /// away.
    pub fn parse(line: &[u8]) -> Result<Self, Malformed> {
        let line = line.strip_prefix(b"%").ok_or(Malformed::Words)?;
        let (name, rest) = match line.iter().position(|&byte| byte == b' ') {
            Some(space) => (&line[..space], &line[space + 1..]),
            None => (line, &b""[..]),
        };
        let words = Words(rest);
        let notification = match name {
            b"output" => {
                let (pane, data) = words.first_and_rest()?;
                Self::Output {
                    pane: pane_id(pane)?,
                    data: unescape(data),
                }
            }
            b"extended-output" => {
                let (pane, rest) = words.first_and_rest()?;
                let (age, rest) = Words(rest).first_and_rest()?;
                // Words that later tmuxes may add, before " : " and the data.
                let data = if rest.starts_with(b": ") {
                    &rest[2..]
                } else {
                    let colon = rest
                        .windows(3)
                        .position(|w| w == b" : ")
                        .ok_or(Malformed::Words)?;
                    &rest[colon + 3..]
                };
                Self::ExtendedOutput {
                    pane: pane_id(pane)?,
                    age: long_number(age).ok_or(Malformed::Words)?,
                    data: unescape(data),
                }
            }
            b"window-add" => Self::WindowAdd {
                window: window_id(words.only()?)?,
            },
            b"window-close" => Self::WindowClose {
                window: window_id(words.only()?)?,
            },
            b"window-renamed" => {
                let (window, name) = words.first_and_rest()?;
                Self::WindowRenamed {
                    window: window_id(window)?,
                    name: text(name),
                }
            }
            b"unlinked-window-add" => Self::UnlinkedWindowAdd {
                window: window_id(words.only()?)?,
            },
            b"unlinked-window-close" => Self::UnlinkedWindowClose {
                window: window_id(words.only()?)?,
            },
            b"unlinked-window-renamed" => {
                let (window, name) = words.first_and_rest()?;
                Self::UnlinkedWindowRenamed {
                    window: window_id(window)?,
                    name: text(name),
                }
            }
            b"layout-change" => {
                let mut parts = rest.split(|&byte| byte == b' ');
                let window = window_id(parts.next().ok_or(Malformed::Words)?)?;
                let layout = layout_of(parts.next().ok_or(Malformed::Words)?)?;
                let visible = parts.next().map(layout_of).transpose()?;
                let flags = parts.next().map_or_default(text);
                if parts.next().is_some() {
                    return Err(Malformed::Words);
                }
                Self::LayoutChange {
                    window,
                    layout,
                    visible,
                    flags,
                }
            }
            b"window-pane-changed" => {
                let [window, pane] = words.exactly()?;
                Self::WindowPaneChanged {
                    window: window_id(window)?,
                    pane: pane_id(pane)?,
                }
            }
            b"session-changed" => {
                let (session, name) = words.first_and_rest()?;
                Self::SessionChanged {
                    session: session_id(session)?,
                    name: text(name),
                }
            }
            b"client-session-changed" => {
                let (client, rest) = words.first_and_rest()?;
                let (session, name) = Words(rest).first_and_rest()?;
                Self::ClientSessionChanged {
                    client: text(client),
                    session: session_id(session)?,
                    name: text(name),
                }
            }
            b"session-renamed" => {
                let (session, name) = words.first_and_rest()?;
                Self::SessionRenamed {
                    session: session_id(session)?,
                    name: text(name),
                }
            }
            b"sessions-changed" => {
                words.none()?;
                Self::SessionsChanged
            }
            b"session-window-changed" => {
                let [session, window] = words.exactly()?;
                Self::SessionWindowChanged {
                    session: session_id(session)?,
                    window: window_id(window)?,
                }
            }
            b"pane-mode-changed" => Self::PaneModeChanged {
                pane: pane_id(words.only()?)?,
            },
            b"pause" => Self::Pause {
                pane: pane_id(words.only()?)?,
            },
            b"continue" => Self::Continue {
                pane: pane_id(words.only()?)?,
            },
            // `<name> $<session> @<window> <index> %<pane> : <value>`, a
            // `-` of each part that the subscription is not of.
            b"subscription-changed" => {
                let colon = rest
                    .windows(3)
                    .position(|w| w == b" : ")
                    .ok_or(Malformed::Words)?;
                let [name, session, window, _index, pane] = Words(&rest[..colon]).exactly()?;
                Self::SubscriptionChanged {
                    name: text(name),
                    session: session_id(session)?,
                    window: (window != b"-").then(|| window_id(window)).transpose()?,
                    pane: (pane != b"-").then(|| pane_id(pane)).transpose()?,
                    value: text(&rest[colon + 3..]),
                }
            }
            b"exit" => Self::Exit {
                reason: (!rest.is_empty()).then(|| text(rest)),
            },
            _ => Self::Other {
                name: text(name),
                rest: rest.to_vec(),
            },
        };
        Ok(notification)
    }
}

/// The words after a notification's name.
#[derive(Clone, Copy)]
struct Words<'a>(&'a [u8]);

impl<'a> Words<'a> {
    /// The first word, and the rest after a space, which may be empty.
    fn first_and_rest(self) -> Result<(&'a [u8], &'a [u8]), Malformed> {
        let Words(text) = self;
        match text.iter().position(|&byte| byte == b' ') {
            Some(space) => Ok((&text[..space], &text[space + 1..])),
            None if text.is_empty() => Err(Malformed::Words),
            None => Ok((text, &b""[..])),
        }
    }

    /// The one word.
    fn only(self) -> Result<&'a [u8], Malformed> {
        let [word] = self.exactly()?;
        Ok(word)
    }

    /// Exactly `N` words, a space between each two.
    fn exactly<const N: usize>(self) -> Result<[&'a [u8]; N], Malformed> {
        let words: Vec<&[u8]> = self.0.split(|&byte| byte == b' ').collect();
        words.try_into().map_err(|_| Malformed::Words)
    }

    /// No word.
    fn none(self) -> Result<(), Malformed> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(Malformed::Words)
        }
    }
}

fn pane_id(word: &[u8]) -> Result<PaneId, Malformed> {
    PaneId::parse(word).ok_or(Malformed::Words)
}

fn window_id(word: &[u8]) -> Result<WindowId, Malformed> {
    WindowId::parse(word).ok_or(Malformed::Words)
}

fn session_id(word: &[u8]) -> Result<SessionId, Malformed> {
    SessionId::parse(word).ok_or(Malformed::Words)
}

fn layout_of(word: &[u8]) -> Result<Layout, Malformed> {
    let text = std::str::from_utf8(word).map_err(|_| Malformed::Words)?;
    Layout::parse(text).map_err(Malformed::Layout)
}

/// A name's text: tmux writes names of their control characters escaped,
/// and any byte that is not UTF-8's becomes a replacement character.
fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(line: &str) -> Notification {
        Notification::parse(line.as_bytes()).unwrap()
    }

    #[test]
    fn output_keeps_its_spaces_and_undoes_its_escapes() {
        assert_eq!(
            parsed("%output %0 \\015\\033[K$ "),
            Notification::Output {
                pane: PaneId(0),
                data: b"\r\x1b[K$ ".to_vec()
            }
        );
        assert_eq!(
            parsed("%output %3 "),
            Notification::Output {
                pane: PaneId(3),
                data: Vec::new()
            }
        );
        assert_eq!(
            Notification::parse(b"%output %0 \xc3\xa9 \xe2\x9c\x94\\015\\012"),
            Ok(Notification::Output {
                pane: PaneId(0),
                data: "é ✔\r\n".as_bytes().to_vec()
            })
        );
    }

    #[test]
    fn a_subscription_s_change_tells_its_pane_or_window_and_its_value() {
        assert_eq!(
            parsed("%subscription-changed lokyr-programs $0 @2 4 %2 : sleep"),
            Notification::SubscriptionChanged {
                name: "lokyr-programs".into(),
                session: SessionId(0),
                window: Some(WindowId(2)),
                pane: Some(PaneId(2)),
                value: "sleep".into(),
            }
        );
        assert_eq!(
            parsed("%subscription-changed x $1 @3 0 - : a : b"),
            Notification::SubscriptionChanged {
                name: "x".into(),
                session: SessionId(1),
                window: Some(WindowId(3)),
                pane: None,
                value: "a : b".into(),
            }
        );
        assert_eq!(
            parsed("%subscription-changed s $1 - - - : "),
            Notification::SubscriptionChanged {
                name: "s".into(),
                session: SessionId(1),
                window: None,
                pane: None,
                value: String::new(),
            }
        );
        assert_eq!(
            Notification::parse(b"%subscription-changed x $1 @3 0 %1 sleep"),
            Err(Malformed::Words)
        );
        assert_eq!(
            Notification::parse(b"%subscription-changed x $1 @3 %1 : sleep"),
            Err(Malformed::Words)
        );
    }

    #[test]
    fn extended_output_tells_its_age() {
        assert_eq!(
            parsed("%extended-output %0 0 : y\\015\\012"),
            Notification::ExtendedOutput {
                pane: PaneId(0),
                age: 0,
                data: b"y\r\n".to_vec()
            }
        );
        // Words that a later tmux may add before the data.
        assert_eq!(
            parsed("%extended-output %0 1500 more words : a : b"),
            Notification::ExtendedOutput {
                pane: PaneId(0),
                age: 1500,
                data: b"a : b".to_vec()
            }
        );
    }

    #[test]
    fn a_layout_change_reads_its_layouts_and_flags() {
        let Notification::LayoutChange {
            window,
            layout,
            visible,
            flags,
        } = parsed(
            "%layout-change @1 eb8f,100x30,0,0{50x30,0,0,1,49x30,51,0,2} eb8f,100x30,0,0{50x30,0,0,1,49x30,51,0,2} *",
        )
        else {
            panic!("a layout change");
        };
        assert_eq!(window, WindowId(1));
        assert_eq!(layout.panes(), [PaneId(1), PaneId(2)]);
        assert_eq!(visible, Some(layout));
        assert_eq!(flags, "*");
        // tmux before 2.9 gives the layout alone.
        assert!(matches!(
            parsed("%layout-change @0 a87d,100x30,0,0,0"),
            Notification::LayoutChange { visible: None, ref flags, .. } if flags.is_empty()
        ));
        assert_eq!(
            Notification::parse(b"%layout-change @0 a87e,100x30,0,0,0"),
            Err(Malformed::Layout(LayoutError::Checksum {
                given: 0xa87e,
                found: 0xa87d
            }))
        );
    }

    #[test]
    fn names_keep_their_spaces() {
        assert_eq!(
            parsed("%window-renamed @1 two words"),
            Notification::WindowRenamed {
                window: WindowId(1),
                name: "two words".into()
            }
        );
        assert_eq!(
            parsed("%session-renamed $0 renamed"),
            Notification::SessionRenamed {
                session: SessionId(0),
                name: "renamed".into()
            }
        );
        assert_eq!(
            parsed("%client-session-changed /dev/ttys004 $2 a session"),
            Notification::ClientSessionChanged {
                client: "/dev/ttys004".into(),
                session: SessionId(2),
                name: "a session".into()
            }
        );
    }

    #[test]
    fn each_kind_reads_its_ids() {
        for (line, notification) in [
            (
                "%window-add @1",
                Notification::WindowAdd {
                    window: WindowId(1),
                },
            ),
            (
                "%window-close @1",
                Notification::WindowClose {
                    window: WindowId(1),
                },
            ),
            (
                "%unlinked-window-add @2",
                Notification::UnlinkedWindowAdd {
                    window: WindowId(2),
                },
            ),
            (
                "%unlinked-window-close @2",
                Notification::UnlinkedWindowClose {
                    window: WindowId(2),
                },
            ),
            (
                "%unlinked-window-renamed @2 bash",
                Notification::UnlinkedWindowRenamed {
                    window: WindowId(2),
                    name: "bash".into(),
                },
            ),
            (
                "%window-pane-changed @1 %2",
                Notification::WindowPaneChanged {
                    window: WindowId(1),
                    pane: PaneId(2),
                },
            ),
            (
                "%session-changed $0 rec",
                Notification::SessionChanged {
                    session: SessionId(0),
                    name: "rec".into(),
                },
            ),
            ("%sessions-changed", Notification::SessionsChanged),
            (
                "%session-window-changed $0 @1",
                Notification::SessionWindowChanged {
                    session: SessionId(0),
                    window: WindowId(1),
                },
            ),
            (
                "%pane-mode-changed %1",
                Notification::PaneModeChanged { pane: PaneId(1) },
            ),
            ("%pause %0", Notification::Pause { pane: PaneId(0) }),
            ("%continue %0", Notification::Continue { pane: PaneId(0) }),
            ("%exit", Notification::Exit { reason: None }),
            (
                "%exit server exited",
                Notification::Exit {
                    reason: Some("server exited".into()),
                },
            ),
        ] {
            assert_eq!(parsed(line), notification, "{line}");
        }
    }

    #[test]
    fn a_notification_of_another_name_is_kept() {
        assert_eq!(
            parsed("%paste-buffer-changed buffer0"),
            Notification::Other {
                name: "paste-buffer-changed".into(),
                rest: b"buffer0".to_vec()
            }
        );
        assert_eq!(
            parsed("%client-detached"),
            Notification::Other {
                name: "client-detached".into(),
                rest: Vec::new()
            }
        );
    }

    #[test]
    fn a_known_name_of_wrong_words_is_malformed() {
        for line in [
            "%output",
            "%output @0 x",
            "%extended-output %0 x : y",
            "%extended-output %0 0 y",
            "%window-add",
            "%window-add %1",
            "%window-add @1 more",
            "%window-pane-changed @1",
            "%window-pane-changed @1 %2 %3",
            "%session-changed @0 rec",
            "%sessions-changed now",
            "%pause",
            "%layout-change @1",
            "%layout-change @1 a87d,100x30,0,0,0 a87d,100x30,0,0,0 * more",
            "%session-window-changed $0",
            "x",
        ] {
            assert!(Notification::parse(line.as_bytes()).is_err(), "{line}");
        }
    }
}
