//! A pane whose program runs tmux's control mode, `tmux -CC`: its
//! gateway to tmux, which shows the session attached across it, and whose
//! keys detach the client or end the control mode. It keeps what tmux
//! tells of the session's windows, their panes and their layouts, which
//! the workspace shows as the tabs of a window of their own.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use lokyr_session::ControlEvent;
use lokyr_tmux::{self as tmux, Command, Event, Layout, Notification, Reply, SessionId};

use super::{PaneId, RESIZE_PACE, TabId, WindowId};

/// What a pane in tmux's control mode knows of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gateway {
    /// The tmux session attached, its id and its name, as tmux told them.
    session: Option<(SessionId, String)>,
    /// Whether a detach was asked, which tmux's `%exit` ends.
    detaching: bool,
    /// The attached session's windows, as tmux told them last.
    windows: BTreeMap<tmux::WindowId, TmuxWindow>,
    /// The session's current window.
    current: Option<tmux::WindowId>,
    /// The tags of the listing under way, of `list-windows` and of
    /// `list-panes`.
    listing: Option<(u64, u64)>,
    /// Whether the windows changed since the workspace showed them.
    pub(super) unshown: bool,
    /// What the workspace shows of them.
    pub(super) shown: Shown,
    /// The sizes that tmux was told of the windows.
    sizes: Sizes,
}

/// The sizes of tmux's windows, in cells, that its client was told, those
/// that wait to be told at [`RESIZE_PACE`], and when it was told last.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Sizes {
    told: BTreeMap<tmux::WindowId, (u16, u16)>,
    held: BTreeMap<tmux::WindowId, (u16, u16)>,
    at: Option<Instant>,
}

/// A window of tmux's, as its gateway knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TmuxWindow {
    /// Its index in the session, which orders the tabs.
    pub index: u32,
    /// Its name.
    pub name: String,
    /// Its panes' layout.
    pub layout: Layout,
    /// Its active pane, once tmux told it.
    pub active: Option<tmux::PaneId>,
    /// Whether it is zoomed, its active pane alone showing.
    pub zoomed: bool,
}

/// What the workspace shows of a gateway's tmux: the window of its tabs, a
/// tab of each of tmux's windows and a pane of each of its panes, of the
/// window that it is in; what showed of the windows' keyboards and of the
/// session's current window, which a change of tmux's alone shows anew;
/// and the tabs and the panes that Lokyr closed, which no change of tmux's
/// opens again, nor anything once the window closed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Shown {
    pub(super) window: Option<WindowId>,
    pub(super) tabs: BTreeMap<tmux::WindowId, TabId>,
    pub(super) panes: BTreeMap<tmux::PaneId, (tmux::WindowId, PaneId)>,
    pub(super) focus: BTreeMap<tmux::WindowId, (Option<tmux::PaneId>, bool)>,
    pub(super) current: Option<tmux::WindowId>,
    pub(super) closed: bool,
    pub(super) let_go_tabs: BTreeSet<tmux::WindowId>,
    pub(super) let_go_panes: BTreeSet<tmux::PaneId>,
}

impl Gateway {
    /// The name of the tmux session attached, once tmux told it.
    pub fn session(&self) -> Option<&str> {
        self.session.as_ref().map(|(_, name)| name.as_str())
    }

    /// Whether the client's detach was asked, which tmux's `%exit` ends.
    pub fn detaching(&self) -> bool {
        self.detaching
    }

    /// The attached session's windows, as tmux told them last.
    pub fn windows(&self) -> &BTreeMap<tmux::WindowId, TmuxWindow> {
        &self.windows
    }

    /// The session's current window, as tmux told it last.
    pub fn current(&self) -> Option<tmux::WindowId> {
        self.current
    }

    /// Notes that the client's detach was asked.
    pub(super) fn detach(&mut self) {
        self.detaching = true;
    }

    /// Tells tmux, through `send`, that its client has `size`, its columns
    /// and its rows, for `window`, and for the windows that it was told
    /// none for, as new ones: unless it was told that size already, or a
    /// size within [`RESIZE_PACE`] before `now`, the size then held until
    /// then, in place of one held before. Returns when to tell it, if it
    /// waits.
    pub(super) fn tell_size(
        &mut self,
        window: tmux::WindowId,
        size: (u16, u16),
        now: Instant,
        send: &mut dyn FnMut(&Command) -> Option<u64>,
    ) -> Option<Instant> {
        if self.sizes.told.get(&window) == Some(&size) {
            self.sizes.held.remove(&window);
        } else {
            self.sizes.held.insert(window, size);
        }
        self.pace(now, send)
    }

    /// Tells tmux the sizes held, through `send`, once none was told within
    /// [`RESIZE_PACE`] before `now`: returns when to tell them, if they
    /// wait.
    pub(super) fn pace(
        &mut self,
        now: Instant,
        send: &mut dyn FnMut(&Command) -> Option<u64>,
    ) -> Option<Instant> {
        let sizes = &mut self.sizes;
        if sizes.held.is_empty() {
            return None;
        }
        if let Some(at) = sizes.at
            && now < at + RESIZE_PACE
        {
            return Some(at + RESIZE_PACE);
        }
        sizes.at = Some(now);
        let mut last = None;
        for (window, size) in std::mem::take(&mut sizes.held) {
            let (columns, rows) = size;
            send(&Command::refresh_window_size(
                window,
                u32::from(columns),
                u32::from(rows),
            ));
            sizes.told.insert(window, size);
            last = Some(size);
        }
        // The client's own, which tmux gives a new window.
        if let Some((columns, rows)) = last {
            send(&Command::refresh_client_size(
                u32::from(columns),
                u32::from(rows),
            ));
        }
        None
    }

    /// Takes what tmux told of the attached session, sending through `send`
    /// what lists its windows anew as they change: whether that changed
    /// what the gateway shows, or the windows.
    fn told(&mut self, event: &Event<u64>, send: &mut dyn FnMut(&Command) -> Option<u64>) -> bool {
        match event {
            Event::Notification(notification) => self.notified(notification, send),
            Event::Reply { tag, reply } => self.replied(*tag, reply),
            _ => false,
        }
    }

    fn notified(
        &mut self,
        notification: &Notification,
        send: &mut dyn FnMut(&Command) -> Option<u64>,
    ) -> bool {
        match notification {
            Notification::SessionChanged { session, name } => {
                // Another session's windows, which a listing tells.
                if self.session.as_ref().is_none_or(|(id, _)| id != session) {
                    self.windows.clear();
                    self.current = None;
                    self.unshown = true;
                }
                self.session = Some((*session, name.clone()));
                self.list(send);
                true
            }
            Notification::SessionRenamed { session, name } if self.is_attached(*session) => {
                self.session = Some((*session, name.clone()));
                true
            }
            Notification::SessionWindowChanged { session, window }
                if self.is_attached(*session) =>
            {
                self.current = Some(*window);
                self.changed()
            }
            // A window's panes come of a listing, as tmux tells no layout
            // of a window of one pane.
            Notification::WindowAdd { .. } => {
                self.list(send);
                false
            }
            Notification::WindowClose { window } => {
                self.windows.remove(window).is_some() && self.changed()
            }
            Notification::WindowRenamed { window, name } => match self.windows.get_mut(window) {
                Some(known) => {
                    known.name.clone_from(name);
                    self.changed()
                }
                None => false,
            },
            Notification::LayoutChange {
                window,
                layout,
                flags,
                ..
            } => match self.windows.get_mut(window) {
                Some(known) => {
                    known.layout = layout.clone();
                    known.zoomed = flags.contains('Z');
                    if known
                        .active
                        .is_some_and(|pane| !layout.panes().contains(&pane))
                    {
                        known.active = None;
                    }
                    self.changed()
                }
                None => {
                    if self.listing.is_none() {
                        self.list(send);
                    }
                    false
                }
            },
            Notification::WindowPaneChanged { window, pane } => {
                match self.windows.get_mut(window) {
                    Some(known) => {
                        known.active = Some(*pane);
                        self.changed()
                    }
                    None => false,
                }
            }
            _ => false,
        }
    }

    /// Takes the reply of the command of `tag`, if it is the listing's.
    fn replied(&mut self, tag: u64, reply: &Reply) -> bool {
        let Some((windows, panes)) = self.listing else {
            return false;
        };
        if tag == windows {
            let listed = (!reply.failed)
                .then(|| tmux::windows_of(&reply.lines))
                .flatten();
            let Some(listed) = listed else {
                self.listing = None;
                return false;
            };
            // Each window's keyboard and zoom as they were, until the
            // panes' listing tells them.
            let mut known = BTreeMap::new();
            for window in listed {
                let before = self.windows.get(&window.window);
                let panes = window.layout.panes();
                if window.active {
                    self.current = Some(window.window);
                }
                known.insert(
                    window.window,
                    TmuxWindow {
                        index: window.index,
                        name: window.name,
                        active: before
                            .and_then(|before| before.active)
                            .filter(|pane| panes.contains(pane)),
                        zoomed: before.is_some_and(|before| before.zoomed),
                        layout: window.layout,
                    },
                );
            }
            self.windows = known;
            return self.changed();
        }
        if tag != panes {
            return false;
        }
        self.listing = None;
        let Some(listed) = (!reply.failed)
            .then(|| tmux::panes_of(&reply.lines))
            .flatten()
        else {
            return false;
        };
        for pane in listed {
            if let Some(window) = self.windows.get_mut(&pane.window) {
                window.zoomed = pane.zoomed;
                if pane.active {
                    window.active = Some(pane.pane);
                }
            }
        }
        self.changed()
    }

    /// Lists the session's windows and their panes anew.
    fn list(&mut self, send: &mut dyn FnMut(&Command) -> Option<u64>) {
        let windows = send(&Command::list_windows());
        let panes = send(&Command::list_panes());
        self.listing = windows.zip(panes);
    }

    /// Whether `session` is the one attached.
    fn is_attached(&self, session: SessionId) -> bool {
        self.session.as_ref().is_some_and(|(id, _)| *id == session)
    }

    /// Notes that the windows changed, for the workspace to show: true.
    fn changed(&mut self) -> bool {
        self.unshown = true;
        true
    }
}

/// Takes `events` of a pane's control mode into its `gateway`, sending
/// tmux what lists its windows through `send`: whether what it shows
/// changed, as the control mode started, ended, tmux named the session
/// attached, or its windows changed.
pub(super) fn take(
    gateway: &mut Option<Gateway>,
    send: &mut dyn FnMut(&Command) -> Option<u64>,
    events: &[ControlEvent],
) -> bool {
    let mut changed = false;
    for event in events {
        match event {
            ControlEvent::Started => {
                *gateway = Some(Gateway::default());
                changed = true;
            }
            ControlEvent::Told(event) => {
                changed |= gateway
                    .as_mut()
                    .is_some_and(|gateway| gateway.told(event, send));
            }
            ControlEvent::Ended => {
                changed |= gateway.take().is_some();
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notification(notification: Notification) -> ControlEvent {
        ControlEvent::Told(Event::Notification(notification))
    }

    /// A tmux that takes the commands sent, each of the next tag.
    #[derive(Default)]
    struct Sent(Vec<String>);

    impl Sent {
        fn send(&mut self) -> impl FnMut(&Command) -> Option<u64> + '_ {
            |command| {
                self.0.push(command.line().to_owned());
                Some(self.0.len() as u64 - 1)
            }
        }
    }

    /// A layout's text of `body`, its checksum first.
    pub(crate) fn layout(body: &str) -> String {
        format!("{:04x},{body}", tmux::checksum(body.as_bytes()))
    }

    fn reply(tag: u64, lines: &[String]) -> ControlEvent {
        ControlEvent::Told(Event::Reply {
            tag,
            reply: Reply {
                guard: tmux::Guard {
                    time: 1,
                    number: tag,
                    flags: 1,
                },
                failed: false,
                lines: lines.iter().map(|line| line.as_bytes().to_vec()).collect(),
                cut: false,
            },
        })
    }

    #[test]
    fn a_window_s_size_is_told_once_at_the_pace_of_the_last_held() {
        let mut gateway = Gateway::default();
        let mut sent = Sent::default();
        let (one, two) = (tmux::WindowId(1), tmux::WindowId(2));
        let start = Instant::now();
        assert_eq!(
            gateway.tell_size(one, (100, 30), start, &mut sent.send()),
            None
        );
        assert_eq!(
            sent.0,
            ["refresh-client -C @1:100x30", "refresh-client -C 100x30"]
        );
        // The same size again tells nothing.
        let soon = start + RESIZE_PACE / 2;
        assert_eq!(
            gateway.tell_size(one, (100, 30), soon, &mut sent.send()),
            None
        );
        assert_eq!(sent.0.len(), 2);
        // Sizes within the pace wait, the last held of each window.
        let due = Some(start + RESIZE_PACE);
        assert_eq!(
            gateway.tell_size(one, (90, 30), soon, &mut sent.send()),
            due
        );
        assert_eq!(
            gateway.tell_size(one, (80, 30), soon, &mut sent.send()),
            due
        );
        assert_eq!(
            gateway.tell_size(two, (70, 20), soon, &mut sent.send()),
            due
        );
        assert_eq!(gateway.pace(soon, &mut sent.send()), due);
        assert_eq!(sent.0.len(), 2);
        assert_eq!(gateway.pace(start + RESIZE_PACE, &mut sent.send()), None);
        assert_eq!(
            sent.0[2..],
            [
                "refresh-client -C @1:80x30",
                "refresh-client -C @2:70x20",
                "refresh-client -C 70x20"
            ]
        );
        // A size held back to the one told goes untold.
        let later = start + RESIZE_PACE * 3 / 2;
        assert!(
            gateway
                .tell_size(one, (60, 30), later, &mut sent.send())
                .is_some()
        );
        assert_eq!(
            gateway.tell_size(one, (80, 30), later, &mut sent.send()),
            None
        );
        assert_eq!(
            gateway.pace(start + RESIZE_PACE * 3, &mut sent.send()),
            None
        );
        assert_eq!(sent.0.len(), 5);
    }

    #[test]
    fn a_gateway_lasts_from_the_start_to_the_end_of_its_session_s_name() {
        let mut gateway = None;
        let mut sent = Sent::default();
        assert!(!take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::SessionsChanged)]
        ));
        assert!(take(
            &mut gateway,
            &mut sent.send(),
            &[ControlEvent::Started]
        ));
        assert_eq!(gateway.as_ref().and_then(Gateway::session), None);
        assert!(take(
            &mut gateway,
            &mut sent.send(),
            &[
                notification(Notification::SessionChanged {
                    session: SessionId(1),
                    name: "work".to_owned(),
                }),
                notification(Notification::WindowAdd {
                    window: tmux::WindowId(1),
                }),
            ]
        ));
        assert_eq!(gateway.as_ref().and_then(Gateway::session), Some("work"));
        // Another session's rename is not the attached one's.
        assert!(!take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::SessionRenamed {
                session: SessionId(2),
                name: "other".to_owned(),
            })]
        ));
        assert!(take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::SessionRenamed {
                session: SessionId(1),
                name: "renamed".to_owned(),
            })]
        ));
        assert_eq!(gateway.as_ref().and_then(Gateway::session), Some("renamed"));
        assert!(take(&mut gateway, &mut sent.send(), &[ControlEvent::Ended]));
        assert_eq!(gateway, None);
    }

    #[test]
    fn a_control_mode_that_starts_and_ends_in_one_batch_changes_the_pane() {
        let mut gateway = None;
        assert!(take(
            &mut gateway,
            &mut Sent::default().send(),
            &[ControlEvent::Started, ControlEvent::Ended]
        ));
        assert_eq!(gateway, None);
    }

    /// A gateway attached to a session of two windows, the first of two
    /// panes side by side, zoomed, the second current, of one pane.
    fn attached(sent: &mut Sent) -> Option<Gateway> {
        let mut gateway = None;
        take(
            &mut gateway,
            &mut sent.send(),
            &[
                ControlEvent::Started,
                notification(Notification::SessionChanged {
                    session: SessionId(0),
                    name: "work".to_owned(),
                }),
            ],
        );
        assert_eq!(
            sent.0,
            [Command::list_windows().line(), Command::list_panes().line()]
        );
        let windows = [
            format!(
                "@0 0 0 80 24 {} editor",
                layout("80x24,0,0{40x24,0,0,0,39x24,41,0,1}")
            ),
            format!("@1 1 1 80 24 {} two words", layout("80x24,0,0,2")),
        ];
        let panes = ["@0 %0 0 1", "@0 %1 1 1", "@1 %2 1 0"].map(str::to_owned);
        assert!(take(
            &mut gateway,
            &mut sent.send(),
            &[reply(0, &windows), reply(1, &panes)]
        ));
        gateway
    }

    #[test]
    fn a_listing_tells_the_windows_their_panes_and_the_current_one() {
        let mut sent = Sent::default();
        let gateway = attached(&mut sent).unwrap();
        assert!(gateway.unshown);
        assert_eq!(gateway.current(), Some(tmux::WindowId(1)));
        let windows = gateway.windows();
        let first = &windows[&tmux::WindowId(0)];
        assert_eq!((first.index, first.name.as_str()), (0, "editor"));
        assert_eq!(first.layout.panes(), [tmux::PaneId(0), tmux::PaneId(1)]);
        assert_eq!((first.active, first.zoomed), (Some(tmux::PaneId(1)), true));
        let second = &windows[&tmux::WindowId(1)];
        assert_eq!((second.index, second.name.as_str()), (1, "two words"));
        assert_eq!(
            (second.active, second.zoomed),
            (Some(tmux::PaneId(2)), false)
        );
    }

    #[test]
    fn the_windows_follow_what_tmux_tells() {
        let mut sent = Sent::default();
        let mut gateway = attached(&mut sent);
        let window = tmux::WindowId(1);
        // A split of the second window, its new pane active.
        let split = Layout::parse(&layout("80x24,0,0[80x12,0,0,2,80x11,0,13,3]")).unwrap();
        assert!(take(
            &mut gateway,
            &mut sent.send(),
            &[
                notification(Notification::WindowPaneChanged {
                    window,
                    pane: tmux::PaneId(3),
                }),
                notification(Notification::LayoutChange {
                    window,
                    layout: split.clone(),
                    visible: Some(split.clone()),
                    flags: "*".to_owned(),
                }),
                notification(Notification::WindowRenamed {
                    window,
                    name: "logs".to_owned(),
                }),
                notification(Notification::SessionWindowChanged {
                    session: SessionId(0),
                    window: tmux::WindowId(0),
                }),
            ]
        ));
        let known = &gateway.as_ref().unwrap().windows()[&window];
        assert_eq!(known.layout, split);
        assert_eq!(known.active, Some(tmux::PaneId(3)));
        assert_eq!(known.name, "logs");
        assert_eq!(gateway.as_ref().unwrap().current(), Some(tmux::WindowId(0)));
        // Another session's current window is not this one's.
        assert!(!take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::SessionWindowChanged {
                session: SessionId(5),
                window,
            })]
        ));
        // A window added lists them anew; a layout of a window not known
        // waits for it.
        sent.0.clear();
        assert!(!take(
            &mut gateway,
            &mut sent.send(),
            &[
                notification(Notification::WindowAdd {
                    window: tmux::WindowId(2),
                }),
                notification(Notification::LayoutChange {
                    window: tmux::WindowId(2),
                    layout: split.clone(),
                    visible: None,
                    flags: String::new(),
                }),
            ]
        ));
        assert_eq!(
            sent.0,
            [Command::list_windows().line(), Command::list_panes().line()]
        );
        // A window closed goes.
        assert!(take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::WindowClose { window })]
        ));
        assert!(!gateway.as_ref().unwrap().windows().contains_key(&window));
    }
}
