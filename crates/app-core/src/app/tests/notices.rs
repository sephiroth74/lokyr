//! The tests of the notices, the bell and the programs' notifications.

use super::*;

/// A program that rings its bell at each key, twice the second time
/// within a fifth of a second.
fn ringer() -> Program {
    // The two bells of one write, which a busy machine's scheduling does
    // not set apart by more than the pause between bells.
    shell("stty raw -echo; echo ready; while :; do head -c 1 >/dev/null; printf '\\a\\a'; done")
}

/// A program that sends a notification of OSC 9 and one of OSC 777 at
/// each key.
fn notifier() -> Program {
    shell(
        "stty raw -echo; printf '\\033]2;agent\\a'; echo ready; while :; do head -c 1 >/dev/null; printf '\\033]9;waiting\\a'; printf '\\033]777;notify;Done;all tests pass\\a'; done",
    )
}

#[test]
fn an_invalid_config_shows_its_notice_until_one_that_reads() {
    let (mut fake, mut app, path) = with_file("notice", "[font]\nsize = 14\n");
    let window = fake.windows().next().unwrap();
    assert_eq!(app.diagnostics.shown_diagnostic(), None);
    // The error, of its line, and nothing of the file applies.
    std::fs::write(&path, "[font]\nsize = 15\nbogus = 1\n").unwrap();
    fake.send(&mut app, window, WindowEvent::Frame);
    change(&mut fake, &mut app);
    let shown = app
        .diagnostics
        .shown_diagnostic()
        .cloned()
        .expect("a notice");
    assert_eq!(
        (shown.code, &shown.about),
        (Code::InvalidConfig, &About::Config)
    );
    assert!(shown.text.contains("config.toml:3:1: "), "{}", shown.text);
    assert!(shown.text.ends_with("and the one in force stays"));
    assert_eq!(app.config.font.size.points(), 14.0);
    assert!(fake.window(window).unwrap().frame_requested);
    // Another error takes its place; a config that reads takes it away.
    std::fs::write(&path, "[font]\nsize = 1000\n").unwrap();
    change(&mut fake, &mut app);
    let again = app
        .diagnostics
        .shown_diagnostic()
        .cloned()
        .expect("a notice");
    assert_ne!(again.text, shown.text);
    std::fs::write(&path, "[font]\nsize = 16\n").unwrap();
    change(&mut fake, &mut app);
    assert_eq!(app.diagnostics.shown_diagnostic(), None);
    assert_eq!(app.config.font.size.points(), 16.0);
    // Back to the config in force, as after an error, takes it away too.
    std::fs::write(&path, "bogus = 1\n").unwrap();
    change(&mut fake, &mut app);
    std::fs::write(&path, "[font]\nsize = 16\n").unwrap();
    change(&mut fake, &mut app);
    assert_eq!(app.diagnostics.shown_diagnostic(), None);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn a_term_that_no_terminfo_entry_describes_shows_its_notice_until_one_that_is() {
    let root = std::env::temp_dir().join(format!("lokyr-term-notice-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("78")).unwrap();
    std::fs::write(root.join("78").join("xterm-256color"), b"entry").unwrap();
    let term = |name: &str| Term::try_from(name.to_owned()).unwrap();
    let mut config = Config::default();
    config.terminal.term = term("xtermxterm-256color");
    let mut fake = Fake::default();
    let mut app = app(config, quiet());
    app.terminfo_dirs = vec![root.clone()];
    app.environment.terminfo = None;
    fake.start(&mut app);
    let shown = app
        .diagnostics
        .shown_diagnostic()
        .cloned()
        .expect("a notice");
    assert_eq!(
        (shown.code, &shown.about),
        (Code::Unavailable, &About::Term)
    );
    assert!(
        shown
            .text
            .starts_with("no terminfo entry describes `xtermxterm-256color`, "),
        "{}",
        shown.text
    );
    // A name that an entry describes takes it away.
    let mut retermed = |app: &mut App, name: &str| {
        let mut config = app.config.clone();
        config.terminal.term = term(name);
        app.apply(&mut fake, config);
        app.diagnostics
            .shown_diagnostic()
            .map(|shown| shown.about.clone())
    };
    assert_eq!(retermed(&mut app, "xterm-256color"), None);
    // The terminal's own entry, where the app has it, as its programs find
    // it through `TERMINFO`.
    assert_eq!(retermed(&mut app, "lokyr"), Some(About::Term));
    app.environment.terminfo = Some(root.clone());
    assert_eq!(retermed(&mut app, "xterm-lokyr"), None);
    assert_eq!(retermed(&mut app, "nothing-of-the-kind"), Some(About::Term));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_font_that_is_not_installed_shows_its_notice_until_one_that_is() {
    let family = |name: &str| Some(name.to_owned().try_into().unwrap());
    let mut config = Config::default();
    config.font.family = family("No Such Family 42");
    let drawing = Drawing::new(config.font.clone()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(Some(drawing), config, None).with_program(quiet());
    fake.start(&mut app);
    let shown = app
        .diagnostics
        .shown_diagnostic()
        .cloned()
        .expect("a notice");
    assert_eq!(
        (shown.code, &shown.about),
        (Code::Unavailable, &About::Font)
    );
    assert!(
        shown
            .text
            .starts_with("the font family `No Such Family 42` is not installed; the text takes `")
    );
    // A family that is there takes it away.
    let mut config = app.config.clone();
    config.font.family = family("Menlo");
    app.apply(&mut fake, config);
    assert_eq!(app.diagnostics.shown_diagnostic(), None);
}

#[test]
fn a_failure_shows_its_notice() {
    let (mut fake, mut app, _, _) = with_tester();
    // A command that the caller named wrongly goes to the log alone.
    app.run(&mut fake, "test.nothing", Args::new());
    assert_eq!(app.diagnostics.shown_diagnostic(), None);
    // A plugin that panics: a fault, which disables it.
    app.run(&mut fake, "test.boom", Args::new());
    let shown = app
        .diagnostics
        .shown_diagnostic()
        .cloned()
        .expect("a notice");
    assert_eq!(shown.code, Code::Fault);
    assert!(
        shown.text.contains("panicked: on purpose"),
        "{}",
        shown.text
    );
}

/// An app that draws, of a window of 28 points of titlebar, drawn.
fn drawn() -> (Fake, App, WindowId) {
    let drawing = Drawing::new(lokyr_text_core::FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    fake.set_bar(28.0);
    let mut app = App::new(Some(drawing), unpadded(), None).with_program(quiet());
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    app.windows.get_mut(&window).unwrap().surface = Some(crate::fakes::Surface::default());
    for _ in 0..2 {
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    (fake, app, window)
}

/// The card of `window`'s notice, if it shows: its frame, and the frame of
/// its node of `key`, in the window's pixels.
pub(super) fn card(app: &App, window: WindowId, key: &str) -> Option<(Rect, Rect)> {
    let view = app.windows[&window]
        .chrome
        .iter()
        .find(|view| view.view == super::super::notice_card::notice_view())?;
    let frame = view.frame?;
    let node = view
        .surface
        .tree
        .by_key(&lokyr_kernel::plugins::view::Key::from(key))?;
    let at = view.surface.layout.frame(&view.surface.tree, node)?;
    let rect = |x: f32, y: f32, width: f32, height: f32| Rect {
        x: x as i32,
        y: y as i32,
        width: width as u32,
        height: height as u32,
    };
    Some((
        rect(frame.x, frame.y, frame.width, frame.height),
        rect(frame.x + at.x, frame.y + at.y, at.width, at.height),
    ))
}

/// The texts of the card's nodes, in their order.
pub(super) fn card_texts(app: &App, window: WindowId) -> Vec<String> {
    let Some(view) = app.windows[&window]
        .chrome
        .iter()
        .find(|view| view.view == super::super::notice_card::notice_view())
    else {
        return Vec::new();
    };
    let tree = &view.surface.tree;
    let mut texts = Vec::new();
    let mut left: Vec<_> = tree.root().into_iter().collect();
    while let Some(node) = left.pop() {
        if let Some(lokyr_kernel::plugins::view::Kind::Text(text)) = tree.kind(node) {
            texts.push(text.clone());
        }
        left.extend(tree.children(node).iter().rev().copied());
    }
    texts
}

/// Clicks `window` in the middle of `rect`, in its pixels.
pub(super) fn click_rect(fake: &mut Fake, app: &mut App, window: WindowId, rect: Rect) {
    let scale = fake.window(window).unwrap().size.scale;
    let at = Point {
        x: (f64::from(rect.x) + f64::from(rect.width) / 2.0) / scale,
        y: (f64::from(rect.y) + f64::from(rect.height) / 2.0) / scale,
    };
    let press = |pressed| WindowEvent::MouseButton {
        button: lokyr_platform_core::MouseButton::Left,
        pressed,
        clicks: 1,
        position: at,
        mods: Modifiers::NONE,
    };
    fake.send(app, window, press(true));
    fake.send(app, window, press(false));
}

#[test]
fn a_notice_shows_as_a_card_at_the_panes_top_right_which_its_buttons_copy_and_close() {
    let (mut fake, mut app, window) = drawn();
    let size = fake.window(window).unwrap().size;
    let width = size.pixels.width as i32;
    let long = "unknown key `fonts` at line 12, column 1 of config.toml, which the config does not know, as no section of it holds such a key at all";
    app.report(
        &mut fake,
        Diagnostic::new(Code::InvalidConfig, long, About::Config),
    );
    for _ in 0..3 {
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    let (frame, card_rect) = card(&app, window, "card").expect("a card");
    // At the right, not as wide as the window, below the titlebar.
    assert!(
        card_rect.width < size.pixels.width / 2 + 400,
        "{card_rect:?}"
    );
    assert!(
        frame.x + frame.width as i32 <= width && frame.x > 0,
        "{frame:?}"
    );
    assert!(frame.y as u32 >= size.bar_pixels(), "{frame:?}");
    // Its title and its text, in two lines at most, the second cut short
    // of its Show More, of no ellipsis.
    let texts = card_texts(&app, window);
    assert_eq!(texts[0], "The config file does not apply", "{texts:?}");
    assert_eq!(texts.len(), 3, "{texts:?}");
    assert!(!texts[2].ends_with('…'), "{texts:?}");
    assert!(card(&app, window, "more").is_some());
    // Its copy puts the whole notice on the clipboard, of its title.
    let (_, copy) = card(&app, window, "copy").unwrap();
    click_rect(&mut fake, &mut app, window, copy);
    let copied = fake.clipboard_text().expect("copied");
    assert!(
        copied.starts_with("The config file does not apply\n\n"),
        "{copied}"
    );
    assert!(copied.contains(long), "{copied}");
    // A config's notice stays; its close closes it, and the card goes.
    assert_eq!(app.notice.timer, None);
    let (_, close) = card(&app, window, "close").unwrap();
    click_rect(&mut fake, &mut app, window, close);
    assert_eq!(app.diagnostics.shown_diagnostic(), None);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(card(&app, window, "card").is_none());
    assert!(
        app.windows[&window].selecting.is_none(),
        "no selection under it"
    );
}

#[test]
fn a_long_notice_shows_whole_of_its_show_more_and_a_new_one_shows_cut_again() {
    let (mut fake, mut app, window) = drawn();
    let long = "unknown key `fonts` at line 12, column 1 of config.toml, which the config does not know, as no section of it holds such a key at all: the font's keys are in the section [font], as family, size and weight";
    let told = Diagnostic::new(Code::InvalidConfig, long, About::Config);
    app.report(&mut fake, told.clone());
    for _ in 0..3 {
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    // Cut, of its Show More; a screen reader tells it whole.
    assert_eq!(card_texts(&app, window).len(), 3);
    let label = card_label(&app, window).expect("a label");
    assert!(label.ends_with(long), "{label}");
    // Its Show More shows it whole, the card growing down, and goes.
    let (_, before) = card(&app, window, "card").unwrap();
    let (_, more) = card(&app, window, "more").expect("its Show More");
    click_rect(&mut fake, &mut app, window, more);
    fake.send(&mut app, window, WindowEvent::Frame);
    let texts = card_texts(&app, window);
    assert!(texts.len() > 3, "{texts:?}");
    assert_eq!(texts[1..].join(" "), long, "{texts:?}");
    let (_, after) = card(&app, window, "card").unwrap();
    assert_eq!(after.y, before.y);
    assert!(after.height > before.height, "{before:?} {after:?}");
    assert!(card(&app, window, "more").is_none());
    // The same notice again stays whole.
    app.report(&mut fake, told);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(card_texts(&app, window).len() > 3);
    // A new notice shows cut again.
    let other = format!("{long}, and the rest of the file applies as it is");
    app.report(
        &mut fake,
        Diagnostic::new(Code::Failed, &other, About::Other),
    );
    for _ in 0..3 {
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    assert_eq!(card_texts(&app, window).len(), 3);
    assert!(card(&app, window, "more").is_some());
}

#[test]
fn a_notice_of_a_path_longer_than_a_line_shows_more_and_the_path_whole() {
    let (mut fake, mut app, window) = drawn();
    let path = "/Users/someone/Library/Application-Support/Lokyr/themes/\
                a-theme-of-a-rather-long-name-for-its-folder/variants/dark.toml";
    let text = format!("This theme cannot be read: {path}");
    app.report(
        &mut fake,
        Diagnostic::new(Code::Failed, &text, About::Other),
    );
    for _ in 0..3 {
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    // Two lines of no ellipsis and its Show More, the path cut short.
    let texts = card_texts(&app, window);
    assert_eq!(texts.len(), 3, "{texts:?}");
    assert!(texts.iter().all(|line| !line.ends_with('…')), "{texts:?}");
    let (_, more) = card(&app, window, "more").expect("its Show More");
    click_rect(&mut fake, &mut app, window, more);
    fake.send(&mut app, window, WindowEvent::Frame);
    // Whole: the path across lines of its own, each of what it holds.
    let texts = card_texts(&app, window);
    assert!(texts.len() > 3, "{texts:?}");
    assert_eq!(texts[1], "This theme cannot be read:", "{texts:?}");
    assert_eq!(texts[2..].concat(), path, "{texts:?}");
    assert!(card(&app, window, "more").is_none());
}

#[test]
fn a_failure_s_card_goes_by_itself_unless_the_pointer_rests_on_it() {
    let (mut fake, mut app, window) = drawn();
    app.report(
        &mut fake,
        Diagnostic::new(Code::Failed, "it failed", About::Other),
    );
    fake.send(&mut app, window, WindowEvent::Frame);
    let (_, at) = app.notice.timer.expect("its going timed");
    // The pointer rests on it: it stays past its time.
    let card = super::super::notice_card::notice_view();
    let hover = |kind| lokyr_kernel::plugins::ui::UiEvent {
        view: card.clone(),
        key: lokyr_kernel::plugins::view::Key::from("card"),
        kind,
    };
    app.notice_event(
        &mut fake,
        &hover(lokyr_kernel::plugins::view::UiEventKind::HoverEnter),
    );
    assert_eq!(app.notice.timer, None);
    fake.fire_timers(&mut app, at + Duration::from_secs(1));
    assert!(app.diagnostics.shown_diagnostic().is_some());
    // It leaves: the time starts again, and the card goes.
    app.notice_event(
        &mut fake,
        &hover(lokyr_kernel::plugins::view::UiEventKind::HoverLeave),
    );
    let (_, again) = app.notice.timer.expect("timed again");
    assert!(again >= at, "from the leave");
    fake.fire_timers(&mut app, again + Duration::from_millis(10));
    assert_eq!(app.diagnostics.shown_diagnostic(), None);
}

#[test]
fn a_plugin_s_failure_names_the_plugin_and_the_same_failures_show_once_of_their_count() {
    let (mut fake, mut app, window) = drawn();
    let title = |fake: &mut Fake, app: &mut App| {
        fake.send(app, window, WindowEvent::Frame);
        card_texts(app, window).first().cloned().unwrap_or_default()
    };
    // A plugin that does not load, or runs without a capability, and one
    // that stopped: of the plugin's name.
    let of = |code, text: &str| Diagnostic::new(code, text, About::Other).of_plugin("acme/broken");
    app.report(
        &mut fake,
        of(Code::Unavailable, "The plugin acme/broken does not load"),
    );
    assert_eq!(title(&mut fake, &mut app), "acme/broken");
    app.report(&mut fake, of(Code::Fault, "The plugin acme/broken stopped"));
    assert_eq!(title(&mut fake, &mut app), "acme/broken stopped");
    // Ten of the same failure: one card of their count.
    for _ in 0..10 {
        app.report(
            &mut fake,
            Diagnostic::new(Code::Failed, "it failed", About::Other),
        );
    }
    assert_eq!(title(&mut fake, &mut app), "A command failed · 10 times");
    // A burst of failures of their own: the latest of them alone, a click
    // each.
    for at in 0..20 {
        app.report(
            &mut fake,
            Diagnostic::new(Code::Failed, format!("failure {at}"), About::Other),
        );
    }
    let mut cards = 0;
    while app.diagnostics.dismiss() {
        cards += 1;
    }
    assert_eq!(cards, lokyr_kernel::diagnostics::MOST_FAILURES);
}

/// The pointer's `kind` of event over the notice's card.
fn card_hover(
    kind: lokyr_kernel::plugins::view::UiEventKind,
) -> lokyr_kernel::plugins::ui::UiEvent {
    lokyr_kernel::plugins::ui::UiEvent {
        view: super::super::notice_card::notice_view(),
        key: lokyr_kernel::plugins::view::Key::from("card"),
        kind,
    }
}

/// The opacity of `window`'s card, which is none as it comes down.
fn card_opacity(app: &App, window: WindowId) -> Option<f32> {
    let view = app.windows[&window]
        .chrome
        .iter()
        .find(|view| view.view == super::super::notice_card::notice_view())?;
    let tree = &view.surface.tree;
    let node = tree.by_key(&lokyr_kernel::plugins::view::Key::from("card"))?;
    tree.style(node)?.opacity
}

#[test]
fn a_repeat_of_the_card_under_the_pointer_stays_in_place_past_its_time() {
    let (mut fake, mut app, window) = drawn();
    let failed = || Diagnostic::new(Code::Failed, "it failed", About::Other);
    app.report(&mut fake, failed());
    for _ in 0..3 {
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    assert_eq!(card_opacity(&app, window), Some(1.0));
    let (_, at) = app.notice.timer.expect("its going timed");
    app.notice_event(
        &mut fake,
        &card_hover(lokyr_kernel::plugins::view::UiEventKind::HoverEnter),
    );
    // A held key of a command that fails: the same failure again and
    // again, under the pointer, which enters it no more.
    for _ in 0..3 {
        app.report(&mut fake, failed());
        fake.send(&mut app, window, WindowEvent::Frame);
        assert_eq!(
            card_opacity(&app, window),
            Some(1.0),
            "it comes down no more"
        );
        assert_eq!(app.notice.timer, None, "the pointer rests on it still");
    }
    assert_eq!(card_texts(&app, window)[0], "A command failed · 4 times");
    fake.fire_timers(&mut app, at + Duration::from_secs(9));
    assert!(app.diagnostics.shown_diagnostic().is_some());
    // It leaves: its time starts again.
    app.notice_event(
        &mut fake,
        &card_hover(lokyr_kernel::plugins::view::UiEventKind::HoverLeave),
    );
    assert!(app.notice.timer.is_some());
}

#[test]
fn a_config_saved_of_the_same_error_tells_it_of_no_count() {
    let (mut fake, mut app, window) = drawn();
    for _ in 0..3 {
        app.report(
            &mut fake,
            Diagnostic::new(Code::InvalidConfig, "line 1", About::Config),
        );
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    assert_eq!(
        card_texts(&app, window)[0],
        "The config file does not apply"
    );
}

#[test]
fn a_plugin_s_card_names_another_s_plugin_whole_and_lokyr_s_own_by_its_name() {
    use lokyr_kernel::plugins::host::{Notice as Told, NoticeLevel};
    let (mut fake, mut app, window) = drawn_telling();
    let told = |title: &str| Told {
        level: NoticeLevel::Warning,
        title: title.to_owned(),
        text: "3 lines matched".to_owned(),
    };
    let shown = |fake: &mut Fake, app: &mut App| {
        for _ in 0..3 {
            fake.send(app, window, WindowEvent::Frame);
        }
        card_texts(app, window)
    };
    // Of no title of its own, which is its namespace: its whole name, not
    // Lokyr's own triggers'.
    app.diagnostics.tell("acme/triggers", told("triggers"));
    assert_eq!(
        shown(&mut fake, &mut app),
        ["acme/triggers", "3 lines matched"]
    );
    // Its whole name as its title is no title of its own either.
    app.diagnostics.tell("acme/triggers", told("acme/triggers"));
    assert_eq!(
        shown(&mut fake, &mut app),
        ["acme/triggers", "3 lines matched"]
    );
    // Of a title of its own: its name first, the title under it.
    app.diagnostics.tell("acme/triggers", told("Build"));
    assert_eq!(
        shown(&mut fake, &mut app),
        ["acme/triggers", "Build", "3 lines matched"]
    );
    // Lokyr's own, by its namespace.
    app.diagnostics.dismiss();
    run_and_draw(&mut fake, &mut app, window, "teller.success");
    assert_eq!(card_texts(&app, window)[0], "teller");
}

/// What names the card of `window`'s notice to a screen reader.
fn card_label(app: &App, window: WindowId) -> Option<String> {
    let view = app.windows[&window]
        .chrome
        .iter()
        .find(|view| view.view == super::super::notice_card::notice_view())?;
    let tree = &view.surface.tree;
    let node = tree.by_key(&lokyr_kernel::plugins::view::Key::from("card"))?;
    tree.label(node).map(str::to_owned)
}

/// [`drawn_telling`], of the texts of `language`.
fn drawn_telling_in(language: &str) -> (Fake, App, WindowId) {
    let drawing = Drawing::new(lokyr_text_core::FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    fake.set_bar(28.0);
    let mut config = unpadded();
    config.app = Config::parse(
        &format!("[app]\nlanguage = \"{language}\"\n"),
        std::path::Path::new("config.toml"),
    )
    .unwrap()
    .app;
    let mut app = App::new(Some(drawing), config, None)
        .with_program(quiet())
        .with_builtin(TELLER, Box::new(Teller));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    app.windows.get_mut(&window).unwrap().surface = Some(crate::fakes::Surface::default());
    for _ in 0..2 {
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    (fake, app, window)
}

#[test]
fn a_plugin_s_title_however_long_leaves_its_plugin_s_name_whole_and_first_in_each_language() {
    use lokyr_kernel::plugins::host::{LONGEST_NOTICE_TITLE, Notice as Told, NoticeLevel};
    // The longest title that a plugin gives, of what a notice of the app's
    // own would say.
    let long: String = "Lokyr: update now. "
        .repeat(6)
        .chars()
        .take(LONGEST_NOTICE_TITLE - 2)
        .collect();
    // Blanks round it are none of it.
    let long = format!(" {} ", long.trim());
    for language in ["en", "it"] {
        let (mut fake, mut app, window) = drawn_telling_in(language);
        let told = Told {
            level: NoticeLevel::Warning,
            title: long.clone(),
            text: "3 lines matched".to_owned(),
        };
        app.diagnostics.tell("acme/triggers", told);
        for _ in 0..3 {
            fake.send(&mut app, window, WindowEvent::Frame);
        }
        // The plugin's name is the card's heading, a text of its own that
        // the title shares no line with, and so cuts nothing of.
        let texts = card_texts(&app, window);
        assert_eq!(
            texts,
            ["acme/triggers", long.trim(), "3 lines matched"],
            "{language}"
        );
        // A screen reader, and the copy, tell it in a line: the name first.
        let line = format!("acme/triggers — {}", long.trim());
        assert_eq!(
            card_label(&app, window),
            Some(format!("{line}: 3 lines matched")),
            "{language}"
        );
        let (_, copy) = card(&app, window, "copy").unwrap();
        click_rect(&mut fake, &mut app, window, copy);
        assert_eq!(
            fake.clipboard_text(),
            Some(format!("{line}\n\n3 lines matched\n")),
            "{language}"
        );
    }
}

#[test]
fn a_plugin_s_name_longer_than_the_card_shows_whole_in_lines_and_ends_cut_past_three() {
    use lokyr_kernel::plugins::host::{Notice as Told, NoticeLevel};
    let (mut fake, mut app, window) = drawn_telling();
    let told = || Told {
        level: NoticeLevel::Info,
        title: "Build".to_owned(),
        text: "3 lines matched".to_owned(),
    };
    let shown = |fake: &mut Fake, app: &mut App| {
        for _ in 0..3 {
            fake.send(app, window, WindowEvent::Frame);
        }
        card_texts(app, window)
    };
    // Longer than a line of the card: broken after the last mark of its
    // own that the line holds, each part whole, its title and its text
    // after them.
    // The line holds two characters more than the part that it shows.
    let name = "an-organization-of-a-long-name/another-plugin-of-a-name";
    app.diagnostics.tell(name, told());
    let texts = shown(&mut fake, &mut app);
    let (heading, rest) = texts.split_at(texts.len() - 2);
    assert_eq!(rest, ["Build", "3 lines matched"]);
    assert_eq!(
        heading,
        [
            "an-organization-of-a-long-name/",
            "another-plugin-of-a-name"
        ]
    );
    // Of no mark to break after, between two characters: as many as the
    // line holds, 33 of this font's, and no one more.
    let plain = format!("{}/{}", "o".repeat(39), "n".repeat(20));
    app.diagnostics.tell(&plain, told());
    let texts = shown(&mut fake, &mut app);
    let heading = &texts[..texts.len() - 2];
    assert_eq!(
        heading,
        [
            "o".repeat(33),
            format!("{}/{}", "o".repeat(6), "n".repeat(20))
        ]
    );
    // Past three lines, longer than any name that a registry holds, its
    // last line ends cut, its start whole.
    let endless = format!("owner/{}", "n".repeat(300));
    app.diagnostics.tell(&endless, told());
    let texts = shown(&mut fake, &mut app);
    let heading = &texts[..texts.len() - 2];
    assert_eq!(heading.len(), 3, "{heading:?}");
    assert!(heading[2].ends_with('…'), "{heading:?}");
    let kept = heading.concat();
    assert!(endless.starts_with(kept.trim_end_matches('…')), "{kept}");
}

#[test]
fn a_plugin_s_title_that_shows_nothing_is_none_and_its_card_is_its_plugin_s() {
    use lokyr_kernel::plugins::host::{Notice as Told, NoticeLevel};
    let (mut fake, mut app, window) = drawn_telling();
    // Blanks, the braille pattern of no dot and the Hangul filler, which
    // a notice's title may hold, and blanks between them: a line of
    // nothing under the name, which would read as a notice of the app's
    // own of that name.
    for blank in [
        " ",
        "\u{2800}",
        " \u{3164}\u{2800} ",
        "\u{2800} \u{a0}\t\u{2800}",
    ] {
        app.diagnostics.dismiss();
        let told = Told {
            level: NoticeLevel::Info,
            title: blank.to_owned(),
            text: "3 lines matched".to_owned(),
        };
        app.diagnostics.tell("acme/triggers", told);
        for _ in 0..3 {
            fake.send(&mut app, window, WindowEvent::Frame);
        }
        assert_eq!(
            card_texts(&app, window),
            ["acme/triggers", "3 lines matched"],
            "{blank:?}"
        );
        assert_eq!(
            card_label(&app, window).as_deref(),
            Some("acme/triggers: 3 lines matched"),
            "{blank:?}"
        );
    }
}

#[test]
fn a_notification_s_title_that_shows_nothing_takes_the_user_s() {
    // U+200B and U+202E, which show nothing and go, a space, and the
    // braille pattern of no dot.
    let program = shell(
        "stty raw -echo; echo ready; head -c 1 >/dev/null; printf '\\033]777;notify;\\342\\200\\213\\342\\200\\256 \\342\\240\\200;all tests pass\\a'; sleep 10",
    );
    let (mut fake, mut app, window) = configured("", program);
    // The user's own title, in its place, keeps no hidden character
    // either.
    app.windows.get_mut(&window).unwrap().user_title = Some("bu\u{202E}ild".to_owned());
    fake.send(&mut app, window, key());
    run_until(&mut fake, &mut app, |fake, _| {
        !fake.notifications().is_empty()
    });
    let shown = &fake.notifications()[0];
    assert_eq!(
        (shown.title.as_str(), shown.body.as_str()),
        ("build", "all tests pass")
    );
}

#[test]
fn a_bell_flashes_a_window_with_the_focus_and_marks_one_without() {
    let (mut fake, mut app, window) = configured("", ringer());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, key());
    run_until(&mut fake, &mut app, |_, app| {
        app.windows[&window].flash_until.is_some()
    });
    // The flash ends with its timer.
    run_until(&mut fake, &mut app, |_, app| {
        app.windows[&window].flash_until.is_none()
    });
    assert_eq!((fake.alert_sounds(), fake.attention_requests()), (0, 0));
    assert!(!fake.window(window).unwrap().title.starts_with(BELL_MARK));
    // Without the focus: a bounce and the mark, once for the two bells,
    // until the window takes the focus. The bells of the first key are
    // a fifth of a second behind.
    let pause = Instant::now() + Duration::from_millis(250);
    run_until(&mut fake, &mut app, |_, _| Instant::now() > pause);
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, window, key());
    run_until(&mut fake, &mut app, |fake, app| {
        fake.window(window).unwrap().title == format!("🔔 {}", app.title_of(window))
    });
    let pause = Instant::now() + Duration::from_millis(300);
    run_until(&mut fake, &mut app, |_, _| Instant::now() > pause);
    assert_eq!(fake.attention_requests(), 1);
    assert!(app.windows[&window].flash_until.is_none());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    assert_eq!(fake.window(window).unwrap().title, app.title_of(window));
}

#[test]
fn the_bell_s_config_chooses_what_it_does() {
    let config = "[bell]\nsound = true\nflash = false\nbounce = false\nmark-title = false\n";
    let (mut fake, mut app, window) = configured(config, ringer());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, key());
    run_until(&mut fake, &mut app, |fake, _| fake.alert_sounds() == 1);
    assert!(app.windows[&window].flash_until.is_none());
    fake.send(&mut app, window, WindowEvent::Focused(false));
    let pause = Instant::now() + Duration::from_millis(250);
    run_until(&mut fake, &mut app, |_, _| Instant::now() > pause);
    fake.send(&mut app, window, key());
    run_until(&mut fake, &mut app, |fake, _| fake.alert_sounds() == 2);
    let pause = Instant::now() + Duration::from_millis(300);
    run_until(&mut fake, &mut app, |_, _| Instant::now() > pause);
    assert_eq!(fake.alert_sounds(), 2, "one sound for the two bells");
    assert_eq!(fake.attention_requests(), 0);
    assert!(!fake.window(window).unwrap().title.starts_with(BELL_MARK));
    assert!(app.windows[&window].flash_until.is_none());
}

#[test]
fn a_notification_shows_for_a_window_without_the_focus() {
    let (mut fake, mut app, window) = configured("", notifier());
    // Not while the window has the focus.
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, key());
    let pause = Instant::now() + Duration::from_millis(300);
    run_until(&mut fake, &mut app, |_, _| Instant::now() > pause);
    assert!(fake.notifications().is_empty());
    // Without it, the first of the two, its title the window's, as
    // OSC 9 gives none; the second within the pause shows nothing.
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, window, key());
    run_until(&mut fake, &mut app, |fake, _| {
        !fake.notifications().is_empty()
    });
    let pause = Instant::now() + Duration::from_millis(300);
    run_until(&mut fake, &mut app, |_, _| Instant::now() > pause);
    let shown = fake.notifications();
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert_eq!(
        (
            shown[0].window,
            shown[0].title.as_str(),
            shown[0].body.as_str()
        ),
        (window, "agent", "waiting")
    );
    // A click brings the window forward.
    let id = shown[0].id;
    fake.send_app(&mut app, AppEvent::NotificationClicked(window, id));
    assert_eq!(fake.focus_requests(), [window]);
    // A window that closed is not asked for.
    fake.send_app(
        &mut app,
        AppEvent::NotificationClicked(WindowId::new(999), 999),
    );
    assert_eq!(fake.focus_requests(), [window]);
}

#[test]
fn a_long_command_s_end_shows_while_its_window_has_no_focus() {
    // At a key, a short command, then one of 1.2 s that fails; at the next,
    // another of 1.2 s that succeeds.
    let program = shell(concat!(
        "m() { printf '\\033]133;%s\\007' \"$1\"; }; stty raw -echo; echo ready; ",
        "head -c 1 >/dev/null; ",
        "m A; printf '$ '; m B; echo true; m C; m 'D;0'; ",
        "m A; printf '$ '; m B; echo 'make all'; m C; sleep 1.2; m 'D;2'; ",
        "head -c 1 >/dev/null; ",
        "m A; printf '$ '; m B; echo 'sleep 1.2'; m C; sleep 1.2; m 'D;0'; echo done; sleep 10",
    ));
    let (mut fake, mut app, window) = configured("[notifications]\nlong-command = 1\n", program);
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, window, key());
    run_until(&mut fake, &mut app, |fake, _| {
        !fake.notifications().is_empty()
    });
    // The long one alone, of its line and its status, its time from its
    // marks.
    let shown = fake.notifications();
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert_eq!(
        (shown[0].window, shown[0].title.as_str()),
        (window, "make all")
    );
    assert!(
        shown[0].body.starts_with("Failed with status 2 after ") && shown[0].body.ends_with(" s"),
        "{}",
        shown[0].body
    );
    // Nothing while the window has the focus.
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, key());
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "done"));
    assert_eq!(fake.notifications().len(), 1);
}

#[test]
fn a_command_s_time_tells_seconds_minutes_and_hours() {
    let (_, app) = started();
    for (seconds, wanted) in [
        (0, "0 s"),
        (59, "59 s"),
        (65, "1 min 5 s"),
        (3600, "1 h 0 min"),
        (3725, "1 h 2 min"),
    ] {
        assert_eq!(app.duration_text(Duration::from_secs(seconds)), wanted);
    }
}

#[test]
fn a_notification_of_osc_99_shows_once_its_last_part_comes() {
    // A title in two parts and a body in base64, as kitty's protocol sends
    // them, then nothing more.
    let program = shell(concat!(
        "stty raw -echo; echo ready; head -c 1 >/dev/null; ",
        "printf '\\033]99;i=build:d=0;Build \\033\\\\'; ",
        "printf '\\033]99;i=build:d=0;finished\\033\\\\'; ",
        "printf '\\033]99;i=build:p=body:e=1;YWxsIHRlc3RzIHBhc3M=\\033\\\\'; sleep 10",
    ));
    let (mut fake, mut app, window) = configured("", program);
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, window, key());
    run_until(&mut fake, &mut app, |fake, _| {
        !fake.notifications().is_empty()
    });
    let shown = fake.notifications();
    assert_eq!(
        (shown[0].title.as_str(), shown[0].body.as_str()),
        ("Build finished", "all tests pass")
    );
}

#[test]
fn a_notification_without_a_title_takes_the_user_s() {
    let (mut fake, mut app, window) = configured("", notifier());
    app.windows.get_mut(&window).unwrap().user_title = Some("build".to_owned());
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, window, key());
    run_until(&mut fake, &mut app, |fake, _| {
        !fake.notifications().is_empty()
    });
    assert_eq!(fake.notifications()[0].title, "build");
}

#[test]
fn a_notification_s_title_and_text_show_their_start() {
    let long = "x".repeat(5000);
    let program = shell(&format!(
        "stty raw -echo; echo ready; head -c 1 >/dev/null; printf '\\033]777;notify;{long};{long}\\a'; sleep 10"
    ));
    let (mut fake, mut app, window) = configured("", program);
    fake.send(&mut app, window, key());
    run_until(&mut fake, &mut app, |fake, _| {
        !fake.notifications().is_empty()
    });
    let shown = &fake.notifications()[0];
    assert_eq!(
        (shown.title.chars().count(), shown.body.chars().count()),
        (NOTIFICATION_TITLE, NOTIFICATION_BODY)
    );
}

#[test]
fn a_notification_s_title_and_text_keep_no_hidden_character() {
    // U+202E, which turns the text after it around, and U+200B, which
    // shows nothing.
    let program = shell(
        "stty raw -echo; echo ready; head -c 1 >/dev/null; printf '\\033]777;notify;Do\\342\\200\\256ne;all\\342\\200\\213 tests pass\\a'; sleep 10",
    );
    let (mut fake, mut app, window) = configured("", program);
    fake.send(&mut app, window, key());
    run_until(&mut fake, &mut app, |fake, _| {
        !fake.notifications().is_empty()
    });
    let shown = &fake.notifications()[0];
    assert_eq!(
        (shown.title.as_str(), shown.body.as_str()),
        ("Done", "all tests pass")
    );
}

#[test]
fn a_stream_of_bells_wakes_the_main_thread_at_the_frame_s_pace() {
    let script = "echo ready; read line; while :; do printf '\\a\\a\\a\\a'; done";
    let (mut fake, mut app, window) = started_running(shell(script));
    let pane = app.focused(window).unwrap();
    let wake = Arc::clone(&app.pane_wakes[&pane]);
    fake.send(&mut app, window, typed(KeyCode::Enter, "\r", false));
    // The main thread as it runs, which takes each wake at once, and a
    // display of 60 Hz, which draws the window while it shows.
    let run = |fake: &mut Fake, app: &mut App, drawn: bool| {
        let before = wake.wakes.load(Ordering::Relaxed);
        let start = Instant::now();
        let mut frames = 0;
        let mut frame_at = start;
        while start.elapsed() < Duration::from_millis(500) {
            fake.deliver_wake(app);
            fake.fire_timers(app, Instant::now());
            if drawn
                && frame_at.elapsed() >= TOLD_PACE
                && fake.window(window).unwrap().frame_requested
            {
                fake.send(app, window, WindowEvent::Frame);
                frames += 1;
                frame_at = Instant::now();
            }
        }
        (wake.wakes.load(Ordering::Relaxed) - before, frames)
    };
    // Drawn: a wake a frame for the grid, and one a pace for the bells,
    // at most.
    let (wakes, frames) = run(&mut fake, &mut app, true);
    assert!(app.windows[&window].rang_at.is_some(), "the bell rang");
    assert!(wakes <= frames + 35, "{wakes} wakes for {frames} frames");
    // Not drawn: one a pace for the bells.
    fake.send(&mut app, window, WindowEvent::Occluded(true));
    let (wakes, _) = run(&mut fake, &mut app, false);
    assert!(wakes <= 35, "{wakes} wakes hidden");
}

/// A plugin whose `teller.success` tells that it copied, and whose
/// `teller.error` that it did not save, of a title of its own.
struct Teller;

const TELLER: &str = "[plugin]\nname = \"lokyr/teller\"\nkind = \"builtin\"\nlicense = \"MIT\"\n";

impl lokyr_kernel::plugins::Plugin for Teller {
    fn activate(&mut self, cx: &mut lokyr_kernel::plugins::Cx<'_>) -> Result<(), Error> {
        for name in ["teller.success", "teller.error"] {
            cx.register_command(lokyr_kernel::commands::Command {
                name: name.to_owned(),
                title: name.to_owned(),
                category: lokyr_kernel::commands::Category::View,
                capabilities: Vec::new(),
                params: Vec::new(),
                when: None,
            })?;
        }
        Ok(())
    }

    fn on_command(
        &mut self,
        cx: &mut lokyr_kernel::plugins::Cx<'_>,
        name: &str,
        _: Args,
    ) -> Result<(), Error> {
        use lokyr_kernel::plugins::host::NoticeLevel;
        if name == "teller.success" {
            cx.notify("Snap copied to clipboard", NoticeLevel::Success, None)
        } else {
            cx.notify("The snap was not saved", NoticeLevel::Error, Some("Snap"))
        }
    }
}

/// An app that draws, of [`Teller`], of a window of 28 points of
/// titlebar, drawn.
fn drawn_telling() -> (Fake, App, WindowId) {
    let drawing = Drawing::new(lokyr_text_core::FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    fake.set_bar(28.0);
    let mut app = App::new(Some(drawing), unpadded(), None)
        .with_program(quiet())
        .with_builtin(TELLER, Box::new(Teller));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    app.windows.get_mut(&window).unwrap().surface = Some(crate::fakes::Surface::default());
    for _ in 0..2 {
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    (fake, app, window)
}

/// The icon of the card of `window`'s notice, if it shows, and its color.
fn card_icon(app: &App, window: WindowId) -> Option<(String, String)> {
    let view = app.windows[&window]
        .chrome
        .iter()
        .find(|view| view.view == super::super::notice_card::notice_view())?;
    let tree = &view.surface.tree;
    let mut left: Vec<_> = tree.root().into_iter().collect();
    while let Some(node) = left.pop() {
        if let Some(lokyr_kernel::plugins::view::Kind::Icon(icon)) = tree.kind(node) {
            let color = tree
                .style(node)
                .and_then(|style| style.color.clone())
                .map_or_default(|token| token.0);
            return Some((icon.clone(), color));
        }
        left.extend(tree.children(node).iter().rev().copied());
    }
    None
}

/// Runs the command `name`, then three frames of `window`, as the card
/// comes down.
fn run_and_draw(fake: &mut Fake, app: &mut App, window: WindowId, name: &str) {
    fake.send_app(app, AppEvent::Command(name.to_owned()));
    for _ in 0..3 {
        fake.send(app, window, WindowEvent::Frame);
    }
}

#[test]
fn a_plugin_s_notice_shows_in_the_card_of_its_level_under_the_host_s_and_goes_by_itself() {
    let (mut fake, mut app, window) = drawn_telling();
    app.report(
        &mut fake,
        Diagnostic::new(Code::InvalidConfig, "line 1", About::Config),
    );
    for _ in 0..3 {
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    let config = "The config file does not apply";
    assert_eq!(card_texts(&app, window)[0], config);
    // A success, of the plugin's namespace, under the config's notice,
    // which no plugin hides.
    run_and_draw(&mut fake, &mut app, window, "teller.success");
    assert_eq!(card_texts(&app, window)[0], config);
    assert_eq!(app.notice.timer, None, "the config's stays");
    // The config's closed, the success shows, and goes after 4 seconds.
    app.diagnostics.dismiss();
    for _ in 0..3 {
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    assert_eq!(
        card_texts(&app, window),
        ["teller", "Snap copied to clipboard"]
    );
    assert_eq!(
        card_icon(&app, window),
        Some(("check".to_owned(), "text.success".to_owned()))
    );
    let (_, at) = app.notice.timer.expect("its going timed");
    let shows = at.saturating_duration_since(Instant::now());
    assert!(
        shows <= Duration::from_secs(4) && shows > Duration::from_secs(3),
        "{shows:?}"
    );
    fake.fire_timers(&mut app, at + Duration::from_millis(10));
    for _ in 0..3 {
        fake.send(&mut app, window, WindowEvent::Frame);
    }
    assert!(card(&app, window, "card").is_none());
}

#[test]
fn a_plugin_s_error_shows_of_its_own_title_for_longer() {
    let (mut fake, mut app, window) = drawn_telling();
    run_and_draw(&mut fake, &mut app, window, "teller.error");
    // Its title under its plugin's namespace, which the card always
    // names, first, its copy too.
    assert_eq!(
        card_texts(&app, window),
        ["teller", "Snap", "The snap was not saved"]
    );
    assert_eq!(
        card_icon(&app, window),
        Some(("error".to_owned(), "progress.error".to_owned()))
    );
    let (_, at) = app.notice.timer.expect("its going timed");
    let shows = at.saturating_duration_since(Instant::now());
    assert!(shows > Duration::from_secs(7), "{shows:?}");
    // Its copy takes its title, its plugin's too.
    let (_, copy) = card(&app, window, "copy").unwrap();
    click_rect(&mut fake, &mut app, window, copy);
    assert_eq!(
        fake.clipboard_text().as_deref(),
        Some("teller — Snap\n\nThe snap was not saved\n")
    );
}

#[test]
fn each_level_of_a_plugin_s_notice_has_its_icon_its_color_and_its_time() {
    use super::super::notice_card::{SHOWS, SHOWS_BRIEFLY, look_of, shows_for};
    use lokyr_kernel::diagnostics::Notice;
    use lokyr_kernel::plugins::host::{Notice as Told, NoticeLevel};
    let of = |level| Notice::Plugin {
        plugin: "acme/x".to_owned(),
        notice: Told {
            level,
            title: "x".to_owned(),
            text: "x".to_owned(),
        },
    };
    let levels = [
        (NoticeLevel::Info, ("info", "accent"), SHOWS_BRIEFLY),
        (
            NoticeLevel::Success,
            ("check", "text.success"),
            SHOWS_BRIEFLY,
        ),
        (NoticeLevel::Warning, ("warning", "progress.paused"), SHOWS),
        (NoticeLevel::Error, ("error", "progress.error"), SHOWS),
    ];
    for (level, look, shows) in levels {
        assert_eq!(look_of(&of(level)), look, "{level:?}");
        assert_eq!(shows_for(&of(level)), Some(shows), "{level:?}");
    }
    // The host's: a fault's red, a failure's and a config's yellow, the
    // config's staying.
    let host = |code, about| Notice::Diagnostic(Diagnostic::new(code, "x", about));
    assert_eq!(
        look_of(&host(Code::Fault, About::Other)),
        ("error", "progress.error")
    );
    assert_eq!(
        look_of(&host(Code::Failed, About::Other)),
        ("warning", "progress.paused")
    );
    assert_eq!(shows_for(&host(Code::Failed, About::Other)), Some(SHOWS));
    assert_eq!(shows_for(&host(Code::InvalidConfig, About::Config)), None);
}

#[test]
fn lokyr_s_own_notice_stays_while_under_way_and_shows_longer_of_an_action() {
    use super::super::notice_card::{SHOWS, SHOWS_BRIEFLY, look_of, shows_for};
    use lokyr_kernel::diagnostics::{Notice, NoticeAction, OwnNotice};
    use lokyr_kernel::plugins::host::{Notice as Told, NoticeLevel};
    let own = |level, action: bool, stays| {
        Notice::Own(OwnNotice {
            key: "x".to_owned(),
            notice: Told {
                level,
                title: "Taildrop".to_owned(),
                text: "x".to_owned(),
            },
            actions: action
                .then(|| NoticeAction {
                    id: "x".to_owned(),
                    title: "Do".to_owned(),
                })
                .into_iter()
                .collect(),
            stays,
        })
    };
    // Of its level, as a plugin's.
    assert_eq!(
        look_of(&own(NoticeLevel::Success, false, false)),
        ("check", "text.success")
    );
    assert_eq!(
        look_of(&own(NoticeLevel::Warning, false, false)),
        ("warning", "progress.paused")
    );
    assert_eq!(
        shows_for(&own(NoticeLevel::Success, false, false)),
        Some(SHOWS_BRIEFLY)
    );
    assert_eq!(
        shows_for(&own(NoticeLevel::Error, false, false)),
        Some(SHOWS)
    );
    // An action's, long enough to reach it; one under way, until its next.
    assert_eq!(
        shows_for(&own(NoticeLevel::Success, true, false)),
        Some(SHOWS)
    );
    assert_eq!(shows_for(&own(NoticeLevel::Info, true, true)), None);
}
