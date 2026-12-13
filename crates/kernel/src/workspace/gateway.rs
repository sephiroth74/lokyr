//! A pane whose program runs tmux's control mode, `tmux -CC`: its
//! gateway to tmux, which shows the session attached across it, and whose
//! keys detach the client or end the control mode.

use lokyr_session::ControlEvent;
use lokyr_tmux::{Event, Notification, SessionId};

/// What a pane in tmux's control mode knows of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gateway {
    /// The tmux session attached, its id and its name, as tmux told them.
    session: Option<(SessionId, String)>,
    /// Whether a detach was asked, which tmux's `%exit` ends.
    detaching: bool,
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

    /// Notes that the client's detach was asked.
    pub(super) fn detach(&mut self) {
        self.detaching = true;
    }

    /// Takes what tmux told of the attached session: whether that changed
    /// what the gateway shows.
    fn told(&mut self, event: &Event<u64>) -> bool {
        match event {
            Event::Notification(Notification::SessionChanged { session, name }) => {
                self.session = Some((*session, name.clone()));
                true
            }
            Event::Notification(Notification::SessionRenamed { session, name })
                if self.session.as_ref().is_some_and(|(id, _)| id == session) =>
            {
                self.session = Some((*session, name.clone()));
                true
            }
            _ => false,
        }
    }
}

/// Takes `events` of a pane's control mode into its `gateway`: whether
/// what it shows changed, as the control mode started, ended, or tmux
/// named the session attached.
pub(super) fn take(gateway: &mut Option<Gateway>, events: &[ControlEvent]) -> bool {
    let mut changed = false;
    for event in events {
        match event {
            ControlEvent::Started => {
                *gateway = Some(Gateway::default());
                changed = true;
            }
            ControlEvent::Told(event) => {
                changed |= gateway.as_mut().is_some_and(|gateway| gateway.told(event));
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

    #[test]
    fn a_gateway_lasts_from_the_start_to_the_end_of_its_session_s_name() {
        let mut gateway = None;
        assert!(!take(
            &mut gateway,
            &[notification(Notification::SessionsChanged)]
        ));
        assert!(take(&mut gateway, &[ControlEvent::Started]));
        assert_eq!(gateway.as_ref().and_then(Gateway::session), None);
        assert!(take(
            &mut gateway,
            &[
                notification(Notification::SessionChanged {
                    session: SessionId(1),
                    name: "work".to_owned(),
                }),
                notification(Notification::WindowAdd {
                    window: lokyr_tmux::WindowId(1),
                }),
            ]
        ));
        assert_eq!(gateway.as_ref().and_then(Gateway::session), Some("work"));
        // Another session's rename is not the attached one's.
        assert!(!take(
            &mut gateway,
            &[notification(Notification::SessionRenamed {
                session: SessionId(2),
                name: "other".to_owned(),
            })]
        ));
        assert!(take(
            &mut gateway,
            &[notification(Notification::SessionRenamed {
                session: SessionId(1),
                name: "renamed".to_owned(),
            })]
        ));
        assert_eq!(gateway.as_ref().and_then(Gateway::session), Some("renamed"));
        assert!(take(&mut gateway, &[ControlEvent::Ended]));
        assert_eq!(gateway, None);
    }

    #[test]
    fn a_control_mode_that_starts_and_ends_in_one_batch_changes_the_pane() {
        let mut gateway = None;
        assert!(take(
            &mut gateway,
            &[ControlEvent::Started, ControlEvent::Ended]
        ));
        assert_eq!(gateway, None);
    }
}
