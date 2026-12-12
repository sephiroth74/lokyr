//! The system's notifications, through the user notification center: each
//! request asks for the permission first, of alerts and of the Dock's
//! badges, which the center asks the user once and keeps, and a delegate
//! shows them while the application is active too, and tells the window of
//! the one that the user clicks. A badge asks for the same permission, as
//! the system shows the Dock's badge of an app that has it alone.
//!
//! The center keeps the notifications across launches, and each launch
//! numbers its windows and its notifications from the start: each
//! notification's identifier holds its launch's mark, so that one of an
//! earlier launch neither takes the place of one of this launch's nor,
//! clicked, tells a window of this launch. The system brings the
//! application forward of such a click, and that alone.

use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use block2::RcBlock;
use lokyr_platform_core::{Waker, WindowId};
use objc2::rc::Retained;
use objc2::runtime::{Bool, ProtocolObject};
use objc2::{AllocAnyThread, DefinedClass, define_class, msg_send};
use objc2_foundation::{NSBundle, NSError, NSObject, NSObjectProtocol, NSString};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotification,
    UNNotificationPresentationOptions, UNNotificationRequest, UNNotificationResponse,
    UNUserNotificationCenter, UNUserNotificationCenterDelegate,
};

/// What starts the identifier of each notification, before its launch's
/// mark, its window's number and its own.
const PREFIX: &str = "lokyr-";

/// This launch's mark: the time at which its notifier was made, in
/// nanoseconds since the Unix epoch, which no other launch shares.
fn launch_mark() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since| u64::try_from(since.as_nanos()).ok())
        .unwrap_or_default()
}

/// The identifier of the notification of the app's number `id` for
/// `window`, of the launch of the mark `launch`.
fn identifier(launch: u64, window: WindowId, id: u64) -> String {
    format!("{PREFIX}{launch}-{}-{id}", window.get())
}

/// The permission that the notifications and the badges ask for: alerts,
/// and the Dock's badges.
fn asked() -> UNAuthorizationOptions {
    UNAuthorizationOptions::Alert | UNAuthorizationOptions::Badge
}

/// The windows and the app's numbers of the notifications that the user
/// clicked, which the main thread takes once the delegate wakes it, as the
/// center calls the delegate from a thread of its own.
static CLICKED: Mutex<Vec<(WindowId, u64)>> = Mutex::new(Vec::new());

/// Takes the notifications clicked since the last take.
pub(crate) fn take_clicked() -> Vec<(WindowId, u64)> {
    CLICKED
        .lock()
        .map_or_default(|mut clicked| std::mem::take(&mut *clicked))
}

/// The window that the notification of `identifier` is for, and the app's
/// number of it, if the launch of the mark `launch` showed it: none of
/// another launch's, nor of the identifiers of the versions before the
/// launch's mark.
fn window_of(identifier: &str, launch: u64) -> Option<(WindowId, u64)> {
    let mut parts = identifier.strip_prefix(PREFIX)?.split('-');
    let (shown, window, id) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || shown.parse::<u64>().ok()? != launch {
        return None;
    }
    Some((WindowId::new(window.parse().ok()?), id.parse().ok()?))
}

/// The notifications of the application.
pub(crate) struct Notifier {
    center: Retained<UNUserNotificationCenter>,
    /// This launch's mark, in the identifiers of its notifications.
    launch: u64,
    /// The center's delegate, which the center does not keep.
    _delegate: Retained<NotificationDelegate>,
}

impl Notifier {
    /// The notifier, with a delegate that wakes the main thread with
    /// `waker` as the user clicks a notification; `None` outside a bundle
    /// with an identifier, as the center needs one.
    pub(crate) fn new(waker: Waker) -> Option<Self> {
        NSBundle::mainBundle().bundleIdentifier()?;
        let center = UNUserNotificationCenter::currentNotificationCenter();
        let launch = launch_mark();
        let delegate = NotificationDelegate::new(Delegated { waker, launch });
        center.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        Some(Self {
            center,
            launch,
            _delegate: delegate,
        })
    }

    /// Shows a notification of `title` and `body` for `window`, of the
    /// app's number `id`, once the user allows them: the center asks the
    /// first time, and answers at once after.
    pub(crate) fn notify(&mut self, window: WindowId, id: u64, title: &str, body: &str) {
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(title));
        content.setBody(&NSString::from_str(body));
        let identifier = NSString::from_str(&identifier(self.launch, window, id));
        let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
            &identifier,
            &content,
            None,
        );
        let center = self.center.clone();
        let add = RcBlock::new(move |granted: Bool, _error: *mut NSError| {
            if granted.as_bool() {
                center.addNotificationRequest_withCompletionHandler(&request, None);
            }
        });
        self.center
            .requestAuthorizationWithOptions_completionHandler(asked(), &add);
    }

    /// Asks for the permission of the Dock's badges, before the first
    /// badge, as the system shows none of an app that does not have it: the
    /// center asks the user once, and answers at once after.
    pub(crate) fn ask_badges(&mut self) {
        let answered = RcBlock::new(|_: Bool, _: *mut NSError| {});
        self.center
            .requestAuthorizationWithOptions_completionHandler(asked(), &answered);
    }
}

/// What the center's delegate keeps: what wakes the main thread, and the
/// launch's mark, which tells its notifications.
struct Delegated {
    waker: Waker,
    launch: u64,
}

define_class!(
    // SAFETY: `NSObject` has no requirement of its subclasses, and the
    // delegate does not implement `Drop`.
    #[unsafe(super = NSObject)]
    #[ivars = Delegated]
    struct NotificationDelegate;

    // SAFETY: `NSObjectProtocol` has no requirement.
    unsafe impl NSObjectProtocol for NotificationDelegate {}

    // SAFETY: `UNUserNotificationCenterDelegate` has no requirement; each
    // method has the framework's signature, and calls its completion
    // handler once.
    unsafe impl UNUserNotificationCenterDelegate for NotificationDelegate {
        // The app shows a notification only for a window without the
        // focus, which shows while the application is active too.
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn will_present(
            &self,
            _center: &UNUserNotificationCenter,
            _notification: &UNNotification,
            completion: &block2::DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            completion
                .call((UNNotificationPresentationOptions::Banner
                    | UNNotificationPresentationOptions::List,));
        }

        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn did_receive(
            &self,
            _center: &UNUserNotificationCenter,
            response: &UNNotificationResponse,
            completion: &block2::DynBlock<dyn Fn()>,
        ) {
            // One of another launch's, which the center kept, tells no
            // window: the system has brought the application forward.
            let identifier = response.notification().request().identifier().to_string();
            if let Some(clicked_one) = window_of(&identifier, self.ivars().launch)
                && let Ok(mut clicked) = CLICKED.lock()
            {
                clicked.push(clicked_one);
                self.ivars().waker.wake();
            }
            completion.call(());
        }
    }
);

impl NotificationDelegate {
    fn new(delegated: Delegated) -> Retained<Self> {
        let this = Self::alloc().set_ivars(delegated);
        // SAFETY: `NSObject`'s `init` has this signature.
        unsafe { msg_send![super(this), init] }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notification_s_identifier_tells_its_window_of_its_launch_alone() {
        let launch = 1_765_400_000_123_456_789;
        let shown = identifier(launch, WindowId::new(42), 7);
        assert_eq!(shown, "lokyr-1765400000123456789-42-7");
        assert_eq!(window_of(&shown, launch), Some((WindowId::new(42), 7)));
        // Of an earlier launch, whose window and number this launch has
        // too: none.
        assert_eq!(window_of(&shown, launch + 1), None);
        // Of the versions that marked no launch: none.
        assert_eq!(window_of("lokyr-42-7", launch), None);
        assert_eq!(window_of("lokyr-42-7", 42), None);
        assert_eq!(window_of(&format!("{shown}-1"), launch), None);
        assert_eq!(window_of(&format!("other-{launch}-42-7"), launch), None);
        assert_eq!(window_of(&format!("lokyr-{launch}-x-7"), launch), None);
        assert_eq!(window_of(&format!("lokyr-{launch}-42"), launch), None);
        // This launch's mark, a time.
        assert!(launch_mark() > 0);
    }
}
