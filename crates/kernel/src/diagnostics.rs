//! The diagnostics: what goes wrong that the user is to learn of, each of a
//! code, whose hundreds tell its category, and of a text. The log takes
//! them all, and the windows' notice those that the user can act on, beside
//! the plugins' own notices; later, the audit log and MCP take them too.

use crate::commands::{Code, ErrorCategory};

/// The most notices of failures of no subject that the sink keeps, the
/// latest, so that a burst of them, which a click each would close, leaves
/// a bounded list.
pub const MOST_FAILURES: usize = 8;

/// What a diagnostic is about, which a later one about the same takes the
/// place of, and a fix takes away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum About {
    /// The config file, which a config that reads fixes.
    Config,
    /// The font, which a font that is there fixes.
    Font,
    /// The global keys, which the system gives once no other app takes
    /// them, or the config takes others.
    GlobalKeys,
    /// The double taps of modifiers that plugins hear, which the system's
    /// leave to see the modifiers in other apps fixes.
    DoubleTaps,
    /// The `TERM` that the programs take, which a name of a terminfo entry
    /// fixes.
    Term,
    /// The themes of `[theme]`, which themes that resolve fix.
    Theme,
    /// The windows' background image, which a file that shows one, or a
    /// config of none, fixes.
    BackgroundImage,
    /// The config's `[keys]`, of two entries of the same keys written two
    /// ways, which a config of none fixes.
    Keys,
    /// The config's `[triggers]`, of triggers that are wrong, which a
    /// config of none fixes.
    Triggers,
    /// A plugin's section of the config, `[plugins.<namespace>]`, by the
    /// namespace, which a section that its plugin takes fixes.
    PluginConfig(String),
    /// The windows kept as the app last quit, whose file does not read,
    /// which the next quit's file takes the place of.
    KeptWindows,
    /// The user's decisions on the plugins' capabilities,
    /// `permissions.toml`, which a file that reads fixes.
    Permissions,
    /// The installed plugins' lockfile, `plugins.lock`, which a lockfile
    /// that reads fixes.
    InstalledPlugins,
    /// Anything else, as a plugin or a command, of which each diagnostic
    /// is its own.
    Other,
}

/// Something that went wrong, for the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// What went wrong, and how serious it is.
    pub code: Code,
    /// What went wrong, for a person, in English, as the log is.
    pub text: String,
    /// What it is about.
    pub about: About,
    /// The plugin that it is of, as one that does not load, runs without a
    /// capability or stopped, which its notice names; none of Lokyr's own.
    pub plugin: Option<String>,
    /// How many times it came, as its notice takes the same again: one at
    /// first.
    pub times: u32,
}

impl Diagnostic {
    /// A diagnostic of `code` about `about`, which `text` tells.
    pub fn new(code: Code, text: impl Into<String>, about: About) -> Self {
        Self {
            code,
            text: text.into(),
            about,
            plugin: None,
            times: 1,
        }
    }

    /// It, of `plugin`, which its notice names.
    pub fn of_plugin(mut self, plugin: impl Into<String>) -> Self {
        self.plugin = Some(plugin.into());
        self
    }

    /// Whether it tells what `other` tells, of the same code, text, subject
    /// and plugin, whichever times each came.
    fn same(&self, other: &Self) -> bool {
        self.code == other.code
            && self.text == other.text
            && self.about == other.about
            && self.plugin == other.plugin
    }

    /// How serious it is, as its code's hundreds tell.
    pub fn category(&self) -> ErrorCategory {
        self.code.category()
    }

    /// Whether a notice shows it: of the config or of the font, which the
    /// user fixes, and the failures and the faults; the other errors of
    /// usage go back to their callers, and those of security to the log,
    /// and later the audit log.
    pub fn noticed(&self) -> bool {
        self.about != About::Other
            || matches!(
                self.category(),
                ErrorCategory::Failure | ErrorCategory::Fault
            )
    }

    /// Its line of the log.
    pub fn log_line(&self) -> String {
        format!(
            "lokyr: error {} ({}): {}",
            self.code.number(),
            self.category(),
            self.text
        )
    }
}

/// What a notice shows: something that went wrong, a plugin's own, or
/// Lokyr's own of something under way or done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// Something that went wrong.
    Diagnostic(Diagnostic),
    /// A plugin's notice, by the plugin's name, which its next takes the
    /// place of.
    Plugin {
        /// The plugin.
        plugin: String,
        /// The notice.
        notice: lokyr_plugin_sdk::host::Notice,
    },
    /// Lokyr's own notice, as of a send of files under way.
    Own(OwnNotice),
}

/// Lokyr's own notice of something under way or done: by its key, which
/// its next takes the place of, where it stands; its level, title and
/// text; the buttons of its actions, if it has some; and whether it stays
/// until its next or a click, as one of something under way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnNotice {
    /// What tells it apart from another, its next's too.
    pub key: String,
    /// Its level, title and text.
    pub notice: lokyr_plugin_sdk::host::Notice,
    /// Its actions' buttons, in their order.
    pub actions: Vec<NoticeAction>,
    /// Whether it stays rather than going by itself.
    pub stays: bool,
}

/// The button of a notice's action: what the app does of it, and its
/// title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeAction {
    /// What the app does as it is clicked.
    pub id: String,
    /// Its title.
    pub title: String,
}

impl Notice {
    /// The diagnostic that it shows, if it shows one.
    pub fn diagnostic(&self) -> Option<&Diagnostic> {
        match self {
            Self::Diagnostic(diagnostic) => Some(diagnostic),
            Self::Plugin { .. } | Self::Own(_) => None,
        }
    }

    /// Whether it shows a diagnostic about `about`.
    fn about(&self, about: &About) -> bool {
        self.diagnostic()
            .is_some_and(|diagnostic| diagnostic.about == *about)
    }

    /// What it tells.
    pub fn text(&self) -> &str {
        match self {
            Self::Diagnostic(diagnostic) => &diagnostic.text,
            Self::Plugin { notice, .. } | Self::Own(OwnNotice { notice, .. }) => &notice.text,
        }
    }
    /// Whether it tells what `other` tells: of a diagnostic the same
    /// whichever times each came, so that a repeat is the notice that
    /// shows, of a new count; of Lokyr's own the same key, so that its
    /// next is the notice that shows, of a new text.
    pub fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Diagnostic(one), Self::Diagnostic(other)) => one.same(other),
            (Self::Own(one), Self::Own(other)) => one.key == other.key,
            _ => self == other,
        }
    }
}

/// The sink of the diagnostics, which keeps those that the notices show,
/// and the plugins' notices, which show under Lokyr's own.
#[derive(Clone, Debug, Default)]
pub struct Diagnostics {
    /// What the notices show, the latest last: the plugins' notices first,
    /// then the diagnostics.
    notices: Vec<Notice>,
}

impl Diagnostics {
    /// Tells `diagnostic`: the log's line, and, where a notice shows it,
    /// the notice, in place of the one about the same, or of the same
    /// diagnostic, which a failure of no subject counts one time more, as
    /// a subject's is its state checked again, not something that happened
    /// again; of the failures of no subject, the latest [`MOST_FAILURES`]
    /// alone. Whether the notices changed.
    pub fn report(&mut self, mut diagnostic: Diagnostic) -> bool {
        eprintln!("{}", diagnostic.log_line());
        if !diagnostic.noticed() {
            return false;
        }
        let same = self.notices.iter().position(|shown| {
            shown
                .diagnostic()
                .is_some_and(|shown| shown.same(&diagnostic))
        });
        if let Some(Notice::Diagnostic(same)) = same.map(|at| self.notices.remove(at))
            && diagnostic.about == About::Other
        {
            diagnostic.times = same.times.saturating_add(1);
        }
        if diagnostic.about != About::Other {
            self.notices.retain(|shown| !shown.about(&diagnostic.about));
        }
        self.notices.push(Notice::Diagnostic(diagnostic));
        let failures = self
            .notices
            .iter()
            .filter(|shown| shown.about(&About::Other))
            .count();
        let mut past = failures.saturating_sub(MOST_FAILURES);
        self.notices.retain(|shown| {
            let oldest = past > 0 && shown.about(&About::Other);
            past -= usize::from(oldest);
            !oldest
        });
        true
    }

    /// Shows `notice` of `plugin`, in place of the plugin's last one, on
    /// top of the other plugins' and under Lokyr's own, which no plugin
    /// hides.
    pub fn tell(&mut self, plugin: &str, notice: lokyr_plugin_sdk::host::Notice) {
        self.notices
            .retain(|shown| !matches!(shown, Notice::Plugin { plugin: own, .. } if own == plugin));
        let under = self
            .notices
            .iter()
            .position(|shown| shown.diagnostic().is_some())
            .unwrap_or(self.notices.len());
        self.notices.insert(
            under,
            Notice::Plugin {
                plugin: plugin.to_owned(),
                notice,
            },
        );
    }

    /// Shows Lokyr's own `notice`: in place of the one of its key, where
    /// one shows, so that it keeps its place among the others; else on top
    /// of the plugins' and under what went wrong, as a plugin's.
    pub fn tell_own(&mut self, notice: OwnNotice) {
        let same = self
            .notices
            .iter_mut()
            .find(|shown| matches!(shown, Notice::Own(own) if own.key == notice.key));
        if let Some(same) = same {
            *same = Notice::Own(notice);
            return;
        }
        let under = self
            .notices
            .iter()
            .position(|shown| shown.diagnostic().is_some())
            .unwrap_or(self.notices.len());
        self.notices.insert(under, Notice::Own(notice));
    }

    /// Takes away Lokyr's own notice of `key`. Whether there was one.
    pub fn forget_own(&mut self, key: &str) -> bool {
        let before = self.notices.len();
        self.notices
            .retain(|shown| !matches!(shown, Notice::Own(own) if own.key == key));
        self.notices.len() != before
    }

    /// Lokyr's own notice of `key`, if it shows, on top or under others.
    pub fn own(&self, key: &str) -> Option<&OwnNotice> {
        self.notices.iter().find_map(|shown| match shown {
            Notice::Own(own) if own.key == key => Some(own),
            _ => None,
        })
    }

    /// Takes away the notice about `about`, as a fix does. Whether there
    /// was one.
    pub fn resolve(&mut self, about: &About) -> bool {
        let before = self.notices.len();
        self.notices.retain(|shown| !shown.about(about));
        self.notices.len() != before
    }

    /// Takes away the notices about what `of` holds for, as the plugins'
    /// sections that a config's reload checks again. Whether there were
    /// any.
    pub fn resolve_all(&mut self, of: impl Fn(&About) -> bool) -> bool {
        let before = self.notices.len();
        self.notices.retain(|shown| {
            !shown
                .diagnostic()
                .is_some_and(|diagnostic| of(&diagnostic.about))
        });
        self.notices.len() != before
    }

    /// Whether a notice tells about `about`.
    pub fn tells(&self, about: &About) -> bool {
        self.notices.iter().any(|shown| shown.about(about))
    }

    /// The notice that shows: the latest.
    pub fn shown(&self) -> Option<&Notice> {
        self.notices.last()
    }

    /// The diagnostic that the notice that shows tells, if it tells one,
    /// not a plugin's.
    pub fn shown_diagnostic(&self) -> Option<&Diagnostic> {
        self.shown().and_then(Notice::diagnostic)
    }

    /// Closes the notice that shows, as a click does, so that the one
    /// before shows. Whether there was one.
    pub fn dismiss(&mut self) -> bool {
        self.notices.pop().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notices_show_what_the_user_can_act_on_the_latest_first() {
        let mut sink = Diagnostics::default();
        // A usage error of a command, and a security one, the log alone.
        assert!(!sink.report(Diagnostic::new(Code::NotFound, "no `x.y`", About::Other)));
        assert!(!sink.report(Diagnostic::new(
            Code::Undeclared,
            "runs `a.b`",
            About::Other
        )));
        assert_eq!(sink.shown(), None);
        // The config's error, of usage, shows; a later one takes its place.
        let config = |text| Diagnostic::new(Code::InvalidConfig, text, About::Config);
        assert!(sink.report(config("line 1")));
        assert!(sink.report(Diagnostic::new(Code::Unavailable, "no Menlo", About::Font)));
        assert!(sink.report(config("line 2")));
        assert_eq!(sink.shown().map(Notice::text), Some("line 2"));
        // A failure and a fault each show, of their own.
        let failed = Diagnostic::new(Code::Failed, "it failed", About::Other);
        let fault = Diagnostic::new(Code::Fault, "it stopped", About::Other);
        assert!(sink.report(failed.clone()));
        assert!(sink.report(fault));
        assert_eq!(sink.notices.len(), 4);
        // A click closes the one that shows; a fix, the config's.
        assert!(sink.dismiss());
        assert_eq!(sink.shown(), Some(&Notice::Diagnostic(failed)));
        assert!(sink.resolve(&About::Config));
        assert!(!sink.resolve(&About::Config));
        let texts: Vec<&str> = sink.notices.iter().map(Notice::text).collect();
        assert_eq!(texts, ["no Menlo", "it failed"]);
        assert_eq!(config("x").log_line(), "lokyr: error 109 (usage): x");
    }

    #[test]
    fn a_plugin_s_notice_takes_the_place_of_its_last_under_lokyr_s_own() {
        use lokyr_plugin_sdk::host::{Notice as Told, NoticeLevel};
        let told = |text: &str| Told {
            level: NoticeLevel::Success,
            title: "snap".to_owned(),
            text: text.to_owned(),
        };
        let mut sink = Diagnostics::default();
        assert!(sink.report(Diagnostic::new(
            Code::InvalidConfig,
            "line 1",
            About::Config
        )));
        sink.tell("acme/snap", told("copied"));
        sink.tell("acme/other", told("other"));
        sink.tell("acme/snap", told("saved"));
        // Under the config's, which no plugin's hides.
        let texts: Vec<&str> = sink.notices.iter().map(Notice::text).collect();
        assert_eq!(texts, ["other", "saved", "line 1"]);
        assert_eq!(sink.shown().map(Notice::text), Some("line 1"));
        // A later diagnostic over them too.
        assert!(sink.report(Diagnostic::new(Code::Failed, "failed", About::Other)));
        sink.tell("acme/other", told("again"));
        let texts: Vec<&str> = sink.notices.iter().map(Notice::text).collect();
        assert_eq!(texts, ["saved", "again", "line 1", "failed"]);
        // A fix takes the config's away; each goes as it is closed, the one
        // under it showing.
        assert!(sink.resolve(&About::Config));
        assert!(!sink.tells(&About::Config));
        assert!(sink.dismiss());
        assert_eq!(sink.shown().map(Notice::text), Some("again"));
        assert!(sink.shown().unwrap().diagnostic().is_none());
    }

    #[test]
    fn lokyr_s_own_notice_takes_its_next_in_place_and_goes_by_its_key() {
        use lokyr_plugin_sdk::host::{Notice as Told, NoticeLevel};
        let own = |key: &str, text: &str| OwnNotice {
            key: key.to_owned(),
            notice: Told {
                level: NoticeLevel::Info,
                title: "Taildrop".to_owned(),
                text: text.to_owned(),
            },
            actions: Vec::new(),
            stays: true,
        };
        let told = |text: &str| Told {
            level: NoticeLevel::Success,
            title: "snap".to_owned(),
            text: text.to_owned(),
        };
        let mut sink = Diagnostics::default();
        assert!(sink.report(Diagnostic::new(Code::Failed, "failed", About::Other)));
        sink.tell_own(own("send-1", "0 %"));
        sink.tell("acme/snap", told("copied"));
        // Its next in its place, under the plugin's that came after it.
        sink.tell_own(own("send-1", "40 %"));
        sink.tell_own(own("send-2", "0 %"));
        let texts: Vec<&str> = sink.notices.iter().map(Notice::text).collect();
        assert_eq!(texts, ["40 %", "copied", "0 %", "failed"]);
        assert_eq!(
            sink.own("send-1").map(|own| own.notice.text.as_str()),
            Some("40 %")
        );
        assert!(sink.own("send-3").is_none());
        // The same as its next, of another text; not another's.
        let (first, next) = (
            Notice::Own(own("send-1", "0 %")),
            Notice::Own(own("send-1", "9 %")),
        );
        assert!(first.same(&next));
        assert!(!first.same(&Notice::Own(own("send-2", "0 %"))));
        assert!(first.diagnostic().is_none());
        assert!(sink.forget_own("send-1"));
        assert!(!sink.forget_own("send-1"));
        let texts: Vec<&str> = sink.notices.iter().map(Notice::text).collect();
        assert_eq!(texts, ["copied", "0 %", "failed"]);
    }

    #[test]
    fn the_same_diagnostic_shows_once_of_its_count_and_the_failures_are_bounded() {
        let mut sink = Diagnostics::default();
        let config = Diagnostic::new(Code::InvalidConfig, "line 1", About::Config);
        assert!(sink.report(config.clone()));
        // Ten of the same failure, one notice of ten times, over the
        // config's.
        let failed = Diagnostic::new(Code::Failed, "it failed", About::Other);
        for _ in 0..10 {
            assert!(sink.report(failed.clone()));
        }
        assert_eq!(sink.notices.len(), 2);
        let shown = sink.shown_diagnostic().unwrap();
        assert_eq!((shown.text.as_str(), shown.times), ("it failed", 10));
        // Another plugin's, or another code's, of the same text, its own.
        assert!(sink.report(failed.clone().of_plugin("acme/one")));
        assert!(sink.report(failed.clone().of_plugin("acme/two")));
        assert!(sink.report(Diagnostic::new(Code::Fault, "it failed", About::Other)));
        assert_eq!(sink.notices.len(), 5);
        // The config's again, as a save of the same error checks it again,
        // taking its old one's place of no count: nothing happened again.
        assert!(sink.report(config.clone()));
        assert!(sink.report(config));
        assert_eq!(sink.notices.len(), 5);
        assert_eq!(sink.shown_diagnostic().unwrap().times, 1);
        // A repeat is the same notice, whichever times each came.
        let once = Notice::Diagnostic(failed.clone());
        let again = Notice::Diagnostic(Diagnostic {
            times: 3,
            ..failed.clone()
        });
        assert!(once.same(&again) && once != again);
        assert!(!once.same(&Notice::Diagnostic(failed.clone().of_plugin("acme/one"))));
        // A burst of failures of their own: the latest eight, the config's
        // kept.
        for at in 0..20 {
            assert!(sink.report(Diagnostic::new(
                Code::Failed,
                format!("failure {at}"),
                About::Other
            )));
        }
        assert_eq!(sink.notices.len(), MOST_FAILURES + 1);
        assert!(sink.tells(&About::Config));
        let texts: Vec<&str> = sink.notices.iter().map(Notice::text).collect();
        assert_eq!(
            texts[1..],
            (12..20)
                .map(|at| format!("failure {at}"))
                .collect::<Vec<_>>()
        );
    }
}
