//! The notice of what went wrong, of a plugin's, or of Lokyr's own, as a
//! card that comes down at the panes' top right, over them, not as wide as
//! the window: an icon of its kind, its heading, its text in two lines at
//! most, a longer one ending of a link that shows it whole, the buttons of
//! its actions where Lokyr's own has some, and two buttons, one that
//! copies its whole text and one that closes it. A
//! plugin's card is headed by the plugin's name, whole, and the title that
//! the plugin gave its notice shows under it, so that no plugin's title
//! reads as the name of who tells it. A failure of an action, a plugin's
//! or a command's, and a plugin's notice go by themselves after a while
//! unless the pointer rests on them; one that a fix takes away, as a
//! config's, stays until the fix or a click, and Lokyr's own of something
//! under way until its next.

use std::time::{Duration, Instant};

use lokyr_kernel::commands::ErrorCategory;
use lokyr_kernel::diagnostics::{About, Diagnostic, Notice, OwnNotice};
use lokyr_kernel::l10n::Arg;
use lokyr_kernel::plugins::host::NoticeLevel;
use lokyr_kernel::plugins::ui::{
    Anchor as PanelAnchor, Corner as PanelCorner, PanelId, PanelOptions, Role as PanelRole,
    UiEvent, ViewId,
};
use lokyr_kernel::plugins::view::{
    Align, Border, Button, ControlSize, Direction, Edges, FontWeight, Hover, Justify, Kind, Layout,
    Length, Node, Role as NodeRole, Shadow, Style, TextSize, Token, Transition, UiEventKind,
};
use lokyr_platform_core::{Platform, WindowId};
use lokyr_text_core::FontBackend;
use lokyr_ui_core::font::Font;
use lokyr_ui_core::panel::{Anchor, Dismiss, Options, Role};
use lokyr_ui_core::tree::Typeset;

use super::App;
use super::chrome::{OVERFLOW, PanelPlace, SlotView, free_access};
use crate::drawing::Backend;

/// The id of the card's panel, the app's own, of no plugin's.
pub(super) const NOTICE: &str = "notice";

/// The card's width, in points.
const CARD: f32 = 380.0;

/// The card's padding, its icon's side, and its buttons' side, in points.
const PADDING: f32 = 12.0;
const ICON: f32 = 16.0;
const BUTTON: f32 = 22.0;

/// The room of the card's text: its width less its padding, its icon, its
/// two buttons and the gaps between them.
const TEXT: f32 = CARD - 2.0 * PADDING - ICON - 2.0 * BUTTON - 4.0 * GAP;

/// The gap between the card's parts, in points.
const GAP: f32 = 8.0;

/// The most lines of the card's text as it first shows; the rest, which the
/// copy takes whole, shows as its Show More is clicked.
const LINES: usize = 2;

/// The most lines of the card's whole text, its last cut of an ellipsis
/// past them, which the copy takes whole.
const WHOLE_LINES: usize = 20;

/// The gap between the last line of a text cut short and its Show More, in
/// points.
const MORE_GAP: f32 = 4.0;

/// The key of the card's Show More.
const MORE: &str = "more";

/// The most lines of the card's heading, a plugin's name among them: one
/// longer still ends cut of an ellipsis.
const HEADING_LINES: usize = 3;

/// How the card's heading is set.
const HEADING: Typeset = Typeset {
    size: TextSize::Regular,
    points: None,
    weight: FontWeight::Semibold,
    family: lokyr_kernel::plugins::view::FontFamily::Interface,
};

/// How far the card comes down as it shows, in points.
const DOWN: f32 = 8.0;

/// How long a failure's card shows before it goes by itself, from its
/// showing or from the pointer leaving it, and a plugin's warning's or
/// error's.
pub(super) const SHOWS: Duration = Duration::from_secs(8);

/// How long a plugin's info's or success's card shows before it goes by
/// itself.
pub(super) const SHOWS_BRIEFLY: Duration = Duration::from_secs(4);

/// The notice that the card shows, as it was last settled: what tells it
/// apart from another, its card's revision, whether its card shows its first
/// frame, before it comes down, the timer of a failure's going, whether
/// the pointer rests on it, and whether its text shows whole, of its Show
/// More.
#[derive(Debug, Default)]
pub(super) struct NoticeCard {
    shown: Option<Notice>,
    pub(super) revision: u64,
    entering: bool,
    pub(super) timer: Option<(lokyr_platform_core::TimerId, Instant)>,
    hovered: bool,
    pub(super) whole: bool,
}

/// The card's view.
pub(super) fn notice_view() -> ViewId {
    ViewId::Panel(PanelId::from(NOTICE))
}

/// How long `notice` shows before it goes by itself: a failure of an
/// action, which no fix takes away, and a plugin's, by its level; `None`
/// of one that a fix takes away.
pub(super) fn shows_for(notice: &Notice) -> Option<Duration> {
    let of_level = |level| match level {
        NoticeLevel::Info | NoticeLevel::Success => SHOWS_BRIEFLY,
        NoticeLevel::Warning | NoticeLevel::Error => SHOWS,
    };
    match notice {
        Notice::Diagnostic(diagnostic) => (diagnostic.about == About::Other).then_some(SHOWS),
        Notice::Plugin { notice, .. } => Some(of_level(notice.level)),
        // One of an action shows as long as a warning, so that the pointer
        // has the time to reach it.
        Notice::Own(own) if own.stays => None,
        Notice::Own(own) if !own.actions.is_empty() => Some(SHOWS),
        Notice::Own(own) => Some(of_level(own.notice.level)),
    }
}

/// The icon of `notice`'s card, and its color: a fault's, a failure's or a
/// warning's, or a plugin's notice's of its level.
pub(super) fn look_of(notice: &Notice) -> (&'static str, &'static str) {
    match notice {
        Notice::Diagnostic(diagnostic) if diagnostic.category() == ErrorCategory::Fault => {
            ("error", "progress.error")
        }
        Notice::Diagnostic(_) => ("warning", "progress.paused"),
        Notice::Plugin { notice, .. } | Notice::Own(OwnNotice { notice, .. }) => match notice.level
        {
            NoticeLevel::Info => ("info", "accent"),
            NoticeLevel::Success => ("check", "text.success"),
            NoticeLevel::Warning => ("warning", "progress.paused"),
            NoticeLevel::Error => ("error", "progress.error"),
        },
    }
}

/// The message of the catalogs of the title of `diagnostic`'s card.
fn title_of(diagnostic: &Diagnostic) -> &'static str {
    match (&diagnostic.about, diagnostic.category()) {
        (About::Config, _) => "notice-config",
        (About::Font, _) => "notice-font",
        (About::GlobalKeys, _) => "notice-global-keys",
        (About::DoubleTaps, _) => "notice-double-taps",
        (About::Term, _) => "notice-term",
        (About::Theme, _) => "notice-theme",
        (About::BackgroundImage, _) => "notice-background-image",
        (About::Keys, _) => "notice-keys",
        (About::Triggers, _) => "notice-triggers",
        (About::PluginConfig(_), _) => "notice-plugin-config",
        (About::KeptWindows, _) => "notice-kept-windows",
        (About::Permissions, _) => "notice-permissions",
        (About::InstalledPlugins, _) => "notice-installed-plugins",
        (About::Other, ErrorCategory::Fault) => "notice-fault",
        (About::Other, _) => "notice-failed",
    }
}

/// What a notice's card shows.
#[derive(Clone, Copy, Debug)]
pub struct NoticeLook<'a> {
    /// The lines of its heading, as [`notice_heading_lines`] breaks it:
    /// its title, or, of a plugin's notice, the plugin's name.
    pub heading: &'a [String],
    /// The title that a plugin gave its notice, which shows under the
    /// plugin's name, in a line that ends cut where it is longer; none of
    /// any other notice.
    pub title: Option<&'a str>,
    /// The lines of its text, as [`notice_text_lines`] breaks it.
    pub lines: &'a [String],
    /// Its whole text, which a screen reader tells.
    pub text: &'a str,
    /// The label of the link that shows its text whole, after its last
    /// line, where that line ends cut, and the height of a line of its
    /// text, which the link's line keeps; none of a text that shows whole.
    pub more: Option<(&'a str, f32)>,
    /// Its icon, and the token of its color.
    pub look: (&'a str, &'a str),
    /// What names it to a screen reader, before its text.
    pub named: &'a str,
    /// The tooltips of its buttons, the one that copies and the one that
    /// closes.
    pub buttons: (&'a str, &'a str),
    /// The id of each of its actions and the title of its button, in a
    /// row under its text.
    pub actions: &'a [(&'a str, &'a str)],
}

/// The key of a notice's action's button, before its action's id: a click
/// acts only while that action is one of the shown notice's, so that a
/// click on a button that the notice changed under it does nothing.
const ACTION: &str = "action:";

/// `heading`, a card's first text, in the lines that the card's room
/// holds of its face: broken where it does not fit, after a space, a `/`
/// or a `-` where the line holds one, between two characters otherwise,
/// so that a plugin's name shows whole; of [`HEADING_LINES`] at most, the
/// last cut of an ellipsis past them.
pub fn notice_heading_lines<F: FontBackend>(font: &mut Font<F>, heading: &str) -> Vec<String> {
    font.set_typeset(HEADING);
    let mut lines = Vec::new();
    let mut rest = heading.trim();
    while !rest.is_empty() {
        let width = |font: &mut Font<F>, text: &str| {
            font.interface_carets(text)
                .last()
                .map_or(0.0, |&(_, end)| end)
        };
        if width(font, rest) <= TEXT {
            lines.push(rest.to_owned());
            break;
        }
        if lines.len() + 1 == HEADING_LINES {
            lines.push(font.interface_shortened(rest, TEXT).to_string());
            break;
        }
        // The ends of its characters, and the most of them that the line
        // holds, one at least.
        let mut ends: Vec<usize> = font
            .interface_carets(rest)
            .iter()
            .map(|&(byte, _)| byte)
            .filter(|&byte| byte > 0)
            .collect();
        ends.sort_unstable();
        ends.dedup();
        let (mut fit, mut over) = (1, ends.len());
        while fit < over {
            let middle = (fit + over).div_ceil(2);
            if width(font, &rest[..ends[middle - 1]]) <= TEXT {
                fit = middle;
            } else {
                over = middle - 1;
            }
        }
        let most = ends[fit - 1];
        let at = rest[..most]
            .rfind([' ', '/', '-'])
            .map_or(most, |mark| mark + 1);
        lines.push(rest[..at].trim_end().to_owned());
        rest = rest[at..].trim_start();
    }
    font.set_typeset(Typeset::default());
    lines
}

/// `text`, a notice's, in the lines that the card's room holds of the
/// interface's small text, a word longer than a line, as a path, going on
/// across lines, and, where they end cut short of `more`, the height of a
/// line of that text: of [`WHOLE_LINES`] at most where `more` is none, as
/// it shows whole, the last cut of an ellipsis past them; else of
/// [`LINES`], where it is longer the last of what leaves room for `more`,
/// the label of the link that shows it whole, and of no ellipsis. The font
/// left at the regular size.
pub fn notice_text_lines<F: FontBackend>(
    font: &mut Font<F>,
    text: &str,
    more: Option<&str>,
) -> (Vec<String>, Option<f32>) {
    font.set_text_size(TextSize::Small);
    let lines = match more {
        None => (
            font.interface_wrapped_lines(text, TEXT, WHOLE_LINES)
                .to_vec(),
            None,
        ),
        Some(more) => {
            let first = font.interface_wrapped_lines(text, TEXT, LINES + 1);
            if first.len() <= LINES {
                (first.to_vec(), None)
            } else {
                // What the lines before the last hold, of the text's words
                // a space apart, as the lines break them; the rest after.
                let before = &first[..LINES - 1];
                let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
                let mut rest = words.as_str();
                for line in before {
                    // A line cut short, of a cluster wider than the line,
                    // takes its words whole.
                    rest = match rest.strip_prefix(line.as_str()) {
                        Some(after) => after.trim_start(),
                        None => {
                            let taken = line.split_whitespace().count();
                            rest.splitn(taken + 1, ' ').nth(taken).unwrap_or("")
                        }
                    };
                }
                let room = font
                    .interface_carets(more)
                    .last()
                    .map_or(0.0, |&(_, end)| end);
                let room = (TEXT - room - MORE_GAP).max(0.0);
                let last = font
                    .interface_wrapped_lines(rest, room, 2)
                    .first()
                    .cloned()
                    .unwrap_or_default();
                let mut lines = before.to_vec();
                lines.push(last);
                (lines, Some(font.interface().line()))
            }
        }
    };
    font.set_text_size(TextSize::Regular);
    lines
}

/// Whether `text` shows nothing: of blanks alone, and of characters that
/// draw nothing.
pub(super) fn shows_nothing(text: &str) -> bool {
    text.chars()
        .all(|c| c.is_whitespace() || c == '\u{2800}' || super::asks::invisible(c))
}

/// The card of `shown`, as it comes down where `entering`, faded and at
/// its top, before it slides into place.
pub fn notice_card(shown: &NoticeLook<'_>, entering: bool) -> Node {
    let (icon, tint) = shown.look;
    let (copy, close) = shown.buttons;
    let mut texts: Vec<Node> = shown
        .heading
        .iter()
        .map(|line| {
            Node::text(line.as_str()).style(Style {
                font_weight: Some(FontWeight::Semibold),
                ..Style::default()
            })
        })
        .collect();
    if let Some(title) = shown.title {
        texts.push(Node::text(title));
    }
    let small = |line: &str| {
        Node::text(line).style(Style {
            text_size: Some(TextSize::Small),
            color: Some(Token::from("text.secondary")),
            ..Style::default()
        })
    };
    let last = shown.lines.len().saturating_sub(1);
    for (at, line) in shown.lines.iter().enumerate() {
        match shown.more {
            // The last line cut short, of the link that shows it whole: of
            // a line's height, as a link's room, a control's, is taller.
            Some((more, height)) if at == last => {
                let link = Node::new(Kind::Button(Button {
                    label: more.to_owned(),
                    link: true,
                    size: ControlSize::Mini,
                    ..Button::default()
                }))
                .key(MORE)
                .style(Style {
                    text_size: Some(TextSize::Small),
                    ..Style::default()
                });
                texts.push(Node::container(vec![small(line), link]).layout(Layout {
                    direction: Direction::Row,
                    gap: MORE_GAP,
                    align: Align::Center,
                    height: Length::Points(height),
                    ..Layout::default()
                }));
            }
            _ => texts.push(small(line)),
        }
    }
    if !shown.actions.is_empty() {
        let buttons = shown
            .actions
            .iter()
            .map(|&(id, title)| Node::button(title).key(format!("{ACTION}{id}").as_str()))
            .collect();
        texts.push(Node::container(buttons).layout(Layout {
            direction: Direction::Row,
            gap: GAP,
            padding: Edges {
                top: GAP - 2.0,
                ..Edges::default()
            },
            ..Layout::default()
        }));
    }
    let button = |icon: &str, key: &str, tooltip: &str| {
        Node::icon_button(icon)
            .key(key)
            .tooltip(tooltip)
            .layout(Layout {
                width: Length::Points(BUTTON),
                height: Length::Points(BUTTON),
                justify: Justify::Center,
                align: Align::Center,
                ..Layout::default()
            })
            .style(Style {
                background: Some(Token::from("transparent")),
                radius: 5.0,
                hover: Some(Hover {
                    background: Some(Token::from("button.hover.bg")),
                    ..Hover::default()
                }),
                pressed: Some(Hover {
                    background: Some(Token::from("button.pressed.bg")),
                    ..Hover::default()
                }),
                ..Style::default()
            })
    };
    let label = format!("{}: {}", shown.named, shown.text);
    let body = Node::container(vec![
        Node::icon(icon).style(Style {
            color: Some(Token::from(tint)),
            ..Style::default()
        }),
        Node::container(texts).layout(Layout {
            direction: Direction::Column,
            gap: 2.0,
            grow: 1.0,
            width: Length::Points(TEXT),
            ..Layout::default()
        }),
        button("copy", "copy", copy),
        button("close", "close", close),
    ])
    .key("card")
    .role(NodeRole::Alert)
    .label(label)
    .layout(Layout {
        direction: Direction::Row,
        gap: GAP,
        align: Align::Start,
        width: Length::Points(CARD),
        padding: Edges {
            top: PADDING,
            right: PADDING,
            bottom: PADDING,
            left: PADDING,
        },
        ..Layout::default()
    })
    .style(Style {
        background: Some(Token::from("panel.bg")),
        border: Some(Border {
            color: Token::from("panel.border"),
            width: 1.0,
        }),
        radius: 10.0,
        shadow: Some(Shadow::default()),
        opacity: Some(if entering { 0.0 } else { 1.0 }),
        transition: Some(Transition::default()),
        hover: Some(Hover::default()),
        ..Style::default()
    });
    // The room above it, which it comes down through as it shows.
    Node::container(vec![body]).key("notice").layout(Layout {
        padding: Edges {
            top: if entering { 0.0 } else { DOWN },
            ..Edges::default()
        },
        ..Layout::default()
    })
}

impl<B: Backend> App<B> {
    /// The card of the notice that shows, as it comes down or in place,
    /// its text in lines of the interface's small text, cut of a Show More
    /// until that shows it whole; `None` of none.
    pub(super) fn notice_tree(&mut self) -> Option<Node> {
        let shown = self.diagnostics.shown()?.clone();
        let named = self.notice_title(&shown);
        let (heading, title) = self.notice_heading(&shown);
        let more = self.texts.text("notice-more");
        let more = (!self.notice.whole).then_some(more.as_str());
        let (heading, (lines, cut)) = match &mut self.drawing {
            Some(drawing) => (
                notice_heading_lines(&mut drawing.font, &heading),
                notice_text_lines(&mut drawing.font, shown.text(), more),
            ),
            None => (vec![heading], (vec![shown.text().to_owned()], None)),
        };
        let (copy, close) = (
            self.texts.text("notice-copy"),
            self.texts.text("notice-close"),
        );
        let actions: Vec<(&str, &str)> = match &shown {
            Notice::Own(own) => own
                .actions
                .iter()
                .map(|action| (action.id.as_str(), action.title.as_str()))
                .collect(),
            Notice::Diagnostic(_) | Notice::Plugin { .. } => Vec::new(),
        };
        Some(notice_card(
            &NoticeLook {
                heading: &heading,
                title: title.as_deref(),
                lines: &lines,
                text: shown.text(),
                more: more.zip(cut),
                look: look_of(&shown),
                named: &named,
                buttons: (&copy, &close),
                actions: &actions,
            },
            self.notice.entering,
        ))
    }

    /// What heads `notice`'s card: its title, of what went wrong; of a
    /// plugin's notice, the plugin's name, and the title of its own that
    /// the plugin gave it, if any, which shows under the name.
    fn notice_heading(&self, notice: &Notice) -> (String, Option<String>) {
        match notice {
            Notice::Diagnostic(_) | Notice::Own(_) => (self.notice_title(notice), None),
            Notice::Plugin {
                plugin,
                notice: told,
            } => (
                self.notice_plugin_name(plugin).to_owned(),
                self.notice_own_title(plugin, &told.title)
                    .map(str::to_owned),
            ),
        }
    }

    /// `title`, as `plugin` gave its notice, where it is one of its own:
    /// none of its plugin's namespace or name, which a notice of no title
    /// has, nor of one that shows nothing, which would leave the plugin's
    /// name alone to read as the title.
    fn notice_own_title<'a>(&self, plugin: &str, title: &'a str) -> Option<&'a str> {
        let namespace = plugin.split_once('/').map_or(plugin, |(_, name)| name);
        let title = title.trim();
        let own =
            title != namespace && title != self.notice_plugin_name(plugin) && !shows_nothing(title);
        own.then_some(title)
    }

    /// The title of `notice` in a line, as its copy and a screen reader
    /// tell it: of the catalogs, of what went wrong, the plugin's name of a
    /// plugin's failure, and how many times it came past one; or a
    /// plugin's name, before the title of its own where it gives one, so
    /// that a notice always names its plugin, first; or the title of
    /// Lokyr's own.
    fn notice_title(&self, notice: &Notice) -> String {
        match notice {
            Notice::Own(own) => own.notice.title.clone(),
            Notice::Diagnostic(diagnostic) => {
                let title = match &diagnostic.plugin {
                    Some(plugin) if diagnostic.category() == ErrorCategory::Fault => self
                        .texts
                        .text_with("notice-plugin-fault", &[("plugin", Arg::Text(plugin))]),
                    Some(plugin) => self
                        .texts
                        .text_with("notice-plugin-failed", &[("plugin", Arg::Text(plugin))]),
                    None => self.texts.text(title_of(diagnostic)),
                };
                if diagnostic.times < 2 {
                    return title;
                }
                self.texts.text_with(
                    "notice-repeated",
                    &[
                        ("title", Arg::Text(&title)),
                        ("times", Arg::Number(i64::from(diagnostic.times))),
                    ],
                )
            }
            Notice::Plugin { plugin, notice } => {
                let named = self.notice_plugin_name(plugin);
                match self.notice_own_title(plugin, &notice.title) {
                    None => named.to_owned(),
                    Some(title) => self.texts.text_with(
                        "notice-plugin-titled",
                        &[("title", Arg::Text(title)), ("plugin", Arg::Text(named))],
                    ),
                }
            }
        }
    }

    /// The name that a card of `plugin`'s notice gives it: one of Lokyr's
    /// own by its namespace, the part after `/`, and another by its whole
    /// `owner/name`, so that no plugin's card reads as Lokyr's own or as
    /// another's.
    fn notice_plugin_name<'a>(&self, plugin: &'a str) -> &'a str {
        let own = self
            .plugins
            .manifest(plugin)
            .is_some_and(|manifest| manifest.kind == lokyr_pkg_model::manifest::Kind::Builtin);
        match plugin.split_once('/') {
            Some((_, name)) if own => name,
            _ => plugin,
        }
    }

    /// Settles the card of `window` to the notice that shows, before the
    /// frame takes its trees: a new notice's card, of a new revision, comes
    /// down from its first frame, its going timed of a failure's; the
    /// window's card opens as one shows and closes as none does, but in the
    /// settings' window, which shows none.
    pub(super) fn settle_notice(&mut self, platform: &mut dyn Platform, window: WindowId) {
        let shown = self.diagnostics.shown().cloned();
        if shown != self.notice.shown {
            // A repeat of the notice that shows, of a new count, stays in
            // place under the pointer that rests on it, its title drawn
            // anew: the card neither comes down again nor forgets the
            // pointer, which enters it no more.
            let repeat = matches!(
                (&shown, &self.notice.shown),
                (Some(shown), Some(before)) if shown.same(before)
            );
            self.notice.shown = shown;
            self.notice.revision += 1;
            if !repeat {
                self.notice.entering = self.notice.shown.is_some();
                self.notice.hovered = false;
                self.notice.whole = false;
            }
            self.time_notice(platform);
            // Its next frame slides it into place.
            for &other in self.windows.keys() {
                platform.request_frame(other);
            }
        } else if self.notice.entering {
            self.notice.entering = false;
            self.notice.revision += 1;
        }
        let open = self.windows.get(&window).and_then(|state| {
            state
                .chrome
                .iter()
                .find(|view| view.plugin == OVERFLOW && view.view == notice_view())
                .map(|view| view.id)
        });
        // The settings' window shows no notice: the terminals' windows
        // do.
        let shows = self.notice.shown.is_some() && !self.shows_settings(window);
        match (shows, open) {
            (true, None) => self.open_notice(platform, window),
            (false, Some(view)) => self.close_panel(platform, window, view, false),
            _ => {}
        }
    }

    /// Opens `window`'s card, over its panes at their top right, of the
    /// pointer that goes to it and no keyboard.
    fn open_notice(&mut self, platform: &mut dyn Platform, window: WindowId) {
        let scale = platform.window_scale(window).unwrap_or(1.0) as f32;
        let Some(state) = self.windows.get_mut(&window) else {
            return;
        };
        state.next_view += 1;
        let view = state.next_view;
        let access = free_access(state.chrome.iter());
        state.panels.open(
            view,
            Options {
                anchor: Anchor::At((0.0, 0.0)),
                role: Role::Overlay,
                dismiss: Dismiss {
                    outside: false,
                    escape: false,
                },
            },
        );
        let options = PanelOptions {
            anchor: PanelAnchor::WindowCorner {
                window: state.window.into(),
                corner: PanelCorner::TopRight,
            },
            role: PanelRole::Overlay,
            close_outside: false,
            close_escape: false,
            takes_keys: false,
            close_typing: false,
        };
        state.chrome.push(SlotView::panel(
            (view, access),
            (OVERFLOW.to_owned(), PanelId::from(NOTICE)),
            scale,
            PanelPlace {
                options,
                pointer: (0.0, 0.0),
            },
        ));
    }

    /// Starts the timer of the shown notice's going, of a failure's or a
    /// plugin's, as long as it shows; stops it otherwise.
    fn time_notice(&mut self, platform: &mut dyn Platform) {
        if let Some((timer, _)) = self.notice.timer.take() {
            platform.cancel_timer(timer);
        }
        let shows = self.diagnostics.shown().and_then(shows_for);
        if let Some(shows) = shows
            && !self.notice.hovered
        {
            let at = Instant::now() + shows;
            self.notice.timer = Some((platform.start_timer(at), at));
        }
    }

    /// The time of the shown failure's card came: it goes, unless the
    /// pointer rests on it.
    pub(super) fn notice_timer_fired(&mut self, platform: &mut dyn Platform) {
        self.notice.timer = None;
        if self.notice.hovered || self.diagnostics.shown().and_then(shows_for).is_none() {
            return;
        }
        self.diagnostics.dismiss();
        self.request_frames(platform);
    }

    /// The action `id` of Lokyr's own notice, of the button that a click
    /// found on the shown card: a Taildrop send's, or a host's that lacks
    /// the terminal's entry.
    pub(super) fn notice_action(&mut self, platform: &mut dyn Platform, id: &str) {
        if !self.taildrop_action(platform, id) {
            self.lacking_action(platform, id);
        }
    }

    /// An event of the card's nodes: its close closes it, its copy puts the
    /// notice's whole text on the clipboard, of its title, its Show More
    /// shows the text whole, the card growing down, an action's
    /// button does that action of Lokyr's own notice while it is one that
    /// the card showed as it was clicked, and the pointer that rests
    /// on it holds a failure's going, which starts again as it leaves.
    pub(super) fn notice_event(&mut self, platform: &mut dyn Platform, event: &UiEvent) {
        match (&event.kind, event.key.0.as_str()) {
            (UiEventKind::Click, key) if key.starts_with(ACTION) => {
                let clicked = &key[ACTION.len()..];
                if let Some(Notice::Own(own)) = self.diagnostics.shown()
                    && own.actions.iter().any(|action| action.id == clicked)
                {
                    let clicked = clicked.to_owned();
                    self.notice_action(platform, &clicked);
                }
            }
            (UiEventKind::Click, MORE) if !self.notice.whole => {
                self.notice.whole = true;
                self.notice.revision += 1;
                self.request_frames(platform);
            }
            (UiEventKind::Click, "close") => {
                self.diagnostics.dismiss();
                self.request_frames(platform);
            }
            (UiEventKind::Click, "copy") => {
                if let Some(shown) = self.diagnostics.shown() {
                    let title = self.notice_title(shown);
                    let whole = format!("{title}\n\n{}\n", shown.text());
                    platform.set_clipboard_text(&whole);
                }
            }
            (UiEventKind::HoverEnter, "card") => {
                self.notice.hovered = true;
                if let Some((timer, _)) = self.notice.timer.take() {
                    platform.cancel_timer(timer);
                }
            }
            (UiEventKind::HoverLeave, "card") => {
                self.notice.hovered = false;
                self.time_notice(platform);
            }
            _ => {}
        }
    }
}
