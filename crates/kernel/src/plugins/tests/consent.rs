//! The consent to an installed plugin's capabilities: its activation asks
//! the user first, once, what its trigger brought waiting for the answer;
//! the capabilities granted or refused; and those revoked, which stop it.

use std::sync::{Arc, Mutex};

use lokyr_plugin_sdk::view::Node;

use super::*;

/// What a test's plugin did, in its order.
type Did = Arc<Mutex<Vec<String>>>;

/// A plugin of a thread of its own that subscribes to `tab-created` as it
/// activates, tries to open a page, and tells what it did.
struct Asking(Did);

impl Plugin for Asking {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        let opened = cx.open("https://lokyr.dev/").is_ok();
        self.0
            .lock()
            .unwrap()
            .push(format!("activate opened={opened}"));
        cx.subscribe(&["tab-created"])
    }

    fn on_command(&mut self, _: &mut Cx<'_>, _: &str, _: Args) -> Result<(), Error> {
        Ok(())
    }

    fn on_event(&mut self, _: &mut Cx<'_>, events: &[Event]) -> Result<(), Error> {
        // Each event's name, of the tab that a tab's creation tells.
        let names: Vec<String> = events
            .iter()
            .map(|event| match event {
                Event::Workspace(WorkspaceEvent::TabCreated { tab, .. }) => {
                    format!("tab-created#{}", tab.0)
                }
                event => event.name().to_owned(),
            })
            .collect();
        self.0.lock().unwrap().push(names.join(" "));
        Ok(())
    }

    fn render(&mut self, _: &mut Cx<'_>, _: &ViewId) -> Option<Node> {
        self.0.lock().unwrap().push("render".to_owned());
        Some(Node::text("asked"))
    }
}

/// The manifest of `acme/asker`, of `open`, of the activation `on` and of
/// what follows, `more`.
fn manifest(on: &[&str], more: &str) -> Manifest {
    let on: Vec<String> = on.iter().map(|on| format!("\"{on}\"")).collect();
    Manifest::parse(&format!(
        "[plugin]\nname = \"acme/asker\"\nversion = \"1.0.0\"\nkind = \"luau\"\napi = \"^0.1\"\nlicense = \"MIT\"\n[activation]\non = [{}]\n[capabilities]\nopen = true\n{more}",
        on.join(", ")
    ))
    .unwrap()
}

/// The plugins of `acme/asker` of `on`, of no decision yet, and what it did.
fn asker(on: &[&str], more: &str) -> (Plugins, Did) {
    let did = Did::default();
    let mut plugins = Plugins::new();
    plugins
        .add_installed(
            manifest(on, more),
            {
                let did = Arc::clone(&did);
                Box::new(move || Box::new(Asking(Arc::clone(&did))))
            },
            (&[], &[]),
        )
        .unwrap();
    (plugins, did)
}

/// The questions that the plugins asked of the app since the last take.
fn questions(plugins: &mut Plugins) -> Vec<(String, Vec<Capability>)> {
    plugins
        .take_requests()
        .into_iter()
        .filter_map(|request| match request {
            Request::AskConsent {
                plugin,
                capabilities,
            } => Some((plugin, capabilities)),
            _ => None,
        })
        .collect()
}

/// Serves the plugins' threads until no call is under way.
fn served(plugins: &mut Plugins, app: &mut App) {
    let start = Instant::now();
    while plugins.waiting() {
        plugins.serve(&mut app.context());
        assert!(start.elapsed() < Duration::from_secs(10), "a call hangs");
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn an_activation_asks_once_and_runs_of_the_capabilities_granted_or_without_those_refused() {
    for allowed in [true, false] {
        let mut app = App::default();
        let (mut plugins, did) = asker(&[], "");
        assert!(plugins.activate(&mut app.context()).is_empty());
        assert_eq!(
            questions(&mut plugins),
            [("acme/asker".to_owned(), vec![Capability::Open])]
        );
        assert_eq!(plugins.status("acme/asker"), Some(Status::Inactive));
        // Asked once, however many times it is activated.
        assert!(plugins.activate(&mut app.context()).is_empty());
        assert!(questions(&mut plugins).is_empty());
        assert!(
            plugins
                .consent(
                    "acme/asker",
                    &[Capability::Open],
                    allowed,
                    &mut app.context()
                )
                .is_empty()
        );
        served(&mut plugins, &mut app);
        assert_eq!(plugins.status("acme/asker"), Some(Status::Active));
        assert_eq!(*did.lock().unwrap(), [format!("activate opened={allowed}")]);
        // Answered, a second answer changes nothing.
        assert!(
            plugins
                .consent(
                    "acme/asker",
                    &[Capability::Open],
                    !allowed,
                    &mut app.context()
                )
                .is_empty()
        );
    }
}

#[test]
fn the_events_and_the_views_of_a_trigger_come_once_the_user_answers() {
    let mut app = App::default();
    let window = window(&mut app, "sleep 10");
    let (mut plugins, did) = asker(
        &["event:tab-created", "slot:status-bar"],
        "[contributes]\nslots = [\"status-bar\"]\n",
    );
    assert!(plugins.activate(&mut app.context()).is_empty());
    assert!(questions(&mut plugins).is_empty());
    let created = Event::Workspace(WorkspaceEvent::TabCreated {
        tab: host::TabId(7),
        window: host::WindowId(window.get()),
        index: 0,
    });
    plugins.post(created);
    assert!(plugins.deliver(&mut app.context()).is_empty());
    let view = ViewId::StatusBar(host::WindowId(window.get()));
    plugins
        .render("acme/asker", &view, &mut app.context())
        .unwrap();
    // One question, of both triggers, which nothing came to before.
    assert_eq!(questions(&mut plugins).len(), 1);
    served(&mut plugins, &mut app);
    assert!(did.lock().unwrap().is_empty());
    assert!(plugins.take_renders().is_empty());
    assert!(
        plugins
            .consent("acme/asker", &[Capability::Open], true, &mut app.context())
            .is_empty()
    );
    served(&mut plugins, &mut app);
    assert_eq!(plugins.take_renders(), [("acme/asker".to_owned(), view)]);
    assert!(plugins.deliver(&mut app.context()).is_empty());
    served(&mut plugins, &mut app);
    let told = did.lock().unwrap().clone();
    assert_eq!(told.len(), 2, "{told:?}");
    assert_eq!(told[0], "activate opened=true");
    assert!(told[1].starts_with("tab-created#"), "{told:?}");
}

#[test]
fn a_capability_revoked_stops_its_plugin_and_one_decided_is_not_asked() {
    let mut app = App::default();
    let did = Did::default();
    let mut plugins = Plugins::new();
    let granted = [Capability::Open];
    plugins
        .add_installed(
            manifest(&[], ""),
            {
                let did = Arc::clone(&did);
                Box::new(move || Box::new(Asking(Arc::clone(&did))))
            },
            (&granted, &[]),
        )
        .unwrap();
    assert!(plugins.activate(&mut app.context()).is_empty());
    assert!(questions(&mut plugins).is_empty());
    served(&mut plugins, &mut app);
    assert_eq!(*did.lock().unwrap(), ["activate opened=true"]);
    // Granted still, it goes on.
    assert!(!plugins.set_consent("acme/asker", (&granted, &[]), &mut app.context()));
    assert_eq!(plugins.status("acme/asker"), Some(Status::Active));
    // Revoked, it stops, as a fault does.
    assert!(plugins.set_consent("acme/asker", (&[], &granted), &mut app.context()));
    assert_eq!(plugins.status("acme/asker"), Some(Status::Disabled));
    let disabled = plugins.take_disabled();
    assert_eq!(disabled.len(), 1);
    assert!(
        disabled[0]
            .1
            .contains("lost `open`, which the user revoked"),
        "{disabled:?}"
    );
    assert!(!plugins.waiting());
    // Not a fault of its own: it does not start again after a while, but
    // as it is turned off and on again.
    let _ = plugins.schedule_restarts(Instant::now());
    assert_eq!(plugins.next_restart(), None);
}

#[test]
fn a_plugin_turned_off_as_it_asks_does_not_activate_at_the_answer() {
    let mut app = App::default();
    let (mut plugins, did) = asker(&[], "");
    assert!(plugins.activate(&mut app.context()).is_empty());
    assert_eq!(questions(&mut plugins).len(), 1);
    let config = |text: &str| {
        crate::config::Config::parse(text, std::path::Path::new("config.toml")).unwrap()
    };
    assert!(
        plugins
            .configure(&config("[plugins.asker]\nenabled = false\n").plugins)
            .is_empty()
    );
    assert!(plugins.activate(&mut app.context()).is_empty());
    assert!(
        plugins
            .consent("acme/asker", &[Capability::Open], true, &mut app.context())
            .is_empty()
    );
    assert_eq!(plugins.status("acme/asker"), Some(Status::Off));
    assert!(did.lock().unwrap().is_empty());
}

#[test]
fn an_answer_grants_the_capabilities_of_its_question_alone_and_the_others_are_asked_again() {
    let mut app = App::default();
    let (mut plugins, did) = asker(&[], "clipboard-write = true\n");
    assert!(plugins.activate(&mut app.context()).is_empty());
    assert_eq!(
        questions(&mut plugins),
        [(
            "acme/asker".to_owned(),
            vec![Capability::ClipboardWrite, Capability::Open]
        )]
    );
    // An answer of a question of `open` alone, as of an older version's.
    assert!(
        plugins
            .consent("acme/asker", &[Capability::Open], true, &mut app.context())
            .is_empty()
    );
    assert_eq!(plugins.status("acme/asker"), Some(Status::Inactive));
    assert_eq!(
        questions(&mut plugins),
        [("acme/asker".to_owned(), vec![Capability::ClipboardWrite])]
    );
    assert!(did.lock().unwrap().is_empty());
    // Refused, it runs of `open` alone.
    assert!(
        plugins
            .consent(
                "acme/asker",
                &[Capability::ClipboardWrite],
                false,
                &mut app.context()
            )
            .is_empty()
    );
    served(&mut plugins, &mut app);
    assert_eq!(plugins.status("acme/asker"), Some(Status::Active));
    assert_eq!(*did.lock().unwrap(), ["activate opened=true"]);
}

#[test]
fn a_question_held_through_many_events_gives_the_one_that_woke_it_and_the_last_of_each_subject() {
    let mut app = App::default();
    let window = window(&mut app, "sleep 10");
    let (mut plugins, did) = asker(&["event:tab-created"], "");
    assert!(plugins.activate(&mut app.context()).is_empty());
    let created = |tab: u64| {
        Event::Workspace(WorkspaceEvent::TabCreated {
            tab: host::TabId(tab),
            window: host::WindowId(window.get()),
            index: 0,
        })
    };
    // The event that wakes it, then, as the user waits to answer, the same
    // tab's again, two other tabs', and the first of them again.
    for tab in [1, 1, 2, 3, 2] {
        plugins.post(created(tab));
        assert!(plugins.deliver(&mut app.context()).is_empty());
    }
    assert_eq!(questions(&mut plugins).len(), 1);
    assert!(
        plugins
            .consent("acme/asker", &[Capability::Open], true, &mut app.context())
            .is_empty()
    );
    assert!(plugins.deliver(&mut app.context()).is_empty());
    served(&mut plugins, &mut app);
    assert!(plugins.deliver(&mut app.context()).is_empty());
    served(&mut plugins, &mut app);
    // The one that woke it, and the last of each tab after it.
    assert_eq!(
        *did.lock().unwrap(),
        [
            "activate opened=true",
            "tab-created#1 tab-created#1 tab-created#3 tab-created#2"
        ]
    );
}

#[test]
fn a_question_held_through_more_events_than_it_holds_keeps_the_first_and_the_latest() {
    let mut app = App::default();
    let window = window(&mut app, "sleep 10");
    let (mut plugins, did) = asker(&["event:tab-created"], "");
    assert!(plugins.activate(&mut app.context()).is_empty());
    let created = |tab: u64| {
        Event::Workspace(WorkspaceEvent::TabCreated {
            tab: host::TabId(tab),
            window: host::WindowId(window.get()),
            index: 0,
        })
    };
    // More events of its trigger, each of a tab of its own, than a thread
    // holds, as the user waits to answer.
    let many = super::worker::MOST_EVENTS as u64 * 2;
    for tab in 0..many {
        plugins.post(created(tab));
        if tab % 1000 == 0 {
            assert!(plugins.deliver(&mut app.context()).is_empty());
        }
    }
    assert!(plugins.deliver(&mut app.context()).is_empty());
    assert_eq!(questions(&mut plugins).len(), 1);
    assert!(
        plugins
            .consent("acme/asker", &[Capability::Open], true, &mut app.context())
            .is_empty()
    );
    assert!(plugins.deliver(&mut app.context()).is_empty());
    served(&mut plugins, &mut app);
    assert!(plugins.deliver(&mut app.context()).is_empty());
    served(&mut plugins, &mut app);
    // The first, which woke it, and the latest after it, bounded.
    assert!(plugins.activated("acme/asker"));
    let told = did.lock().unwrap().clone();
    assert_eq!(told.len(), 2, "{told:?}");
    let delivered: Vec<&str> = told[1].split(' ').collect();
    assert_eq!(delivered.len(), MOST_HELD_EVENTS);
    assert_eq!(delivered[0], "tab-created#0");
    assert_eq!(
        delivered.last().copied(),
        Some(format!("tab-created#{}", many - 1).as_str())
    );
}

#[test]
fn a_question_holds_its_commands_runs_within_a_bound() {
    let mut app = App::default();
    let (mut plugins, _did) = asker(
        &["command:asker.go"],
        "[contributes]\ncommands = [{ name = \"asker.go\", title = \"Go\" }]\n",
    );
    assert!(plugins.activate(&mut app.context()).is_empty());
    let mut refused = 0;
    for _ in 0..(MOST_HELD_RUNS + 4) {
        if plugins
            .run("asker.go", Args::new(), &mut app.context())
            .is_err()
        {
            refused += 1;
        }
    }
    assert_eq!(questions(&mut plugins).len(), 1);
    assert_eq!(refused, 4);
}

/// A plugin of a thread of its own whose command saves a file and tells
/// whether the app showed its panel.
struct Saving(Did);

impl Plugin for Saving {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        cx.register_command(command("asker.go"))
    }

    fn on_command(&mut self, cx: &mut Cx<'_>, _: &str, _: Args) -> Result<(), Error> {
        let saved = cx.save_file(None, "Lokyr.png", b"x".to_vec());
        let told = match saved {
            Ok(_) => "saved".to_owned(),
            Err(error) => format!("refused {:?}", error.code),
        };
        self.0.lock().unwrap().push(told);
        Ok(())
    }
}

#[test]
fn a_command_held_by_the_question_saves_of_a_grant_alone_and_of_an_act_alone() {
    let since = Instant::now().checked_sub(host::SAVE_WITHIN + Duration::from_secs(1));
    // Whether the question is granted, and whether the user's act ran the
    // command, as long before the answer as a person reads the question.
    for (allowed, asked, told) in [
        (true, since, "saved"),
        (true, None, "refused Unavailable"),
        (false, since, "refused Unavailable"),
    ] {
        let mut app = App::default();
        window(&mut app, "sleep 10");
        let did = Did::default();
        let mut plugins = Plugins::new();
        plugins
            .add_installed(
                manifest(
                    &["command:asker.go"],
                    "[contributes]\ncommands = [{ name = \"asker.go\", title = \"Go\" }]\n",
                ),
                {
                    let did = Arc::clone(&did);
                    Box::new(move || Box::new(Saving(Arc::clone(&did))))
                },
                (&[], &[]),
            )
            .unwrap();
        assert!(plugins.activate(&mut app.context()).is_empty());
        app.workspace.set_asked(asked);
        plugins
            .run("asker.go", Args::new(), &mut app.context())
            .unwrap();
        app.workspace.turn_ended();
        assert_eq!(questions(&mut plugins).len(), 1);
        assert!(
            plugins
                .consent(
                    "acme/asker",
                    &[Capability::Open],
                    allowed,
                    &mut app.context()
                )
                .is_empty()
        );
        let start = Instant::now();
        while did.lock().unwrap().is_empty() {
            assert!(start.elapsed() < Duration::from_secs(10), "no run");
            plugins.serve(&mut app.context());
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(*did.lock().unwrap(), [told], "{allowed} {asked:?}");
    }
}

/// The answer to the question of `acme/asker`, which allows `open` and
/// what `more` names, then its activation served and its events delivered.
fn answered(plugins: &mut Plugins, app: &mut App, more: &[Capability]) {
    let mut capabilities = vec![Capability::Open];
    capabilities.extend_from_slice(more);
    assert!(
        plugins
            .consent("acme/asker", &capabilities, true, &mut app.context())
            .is_empty()
    );
    assert!(plugins.deliver(&mut app.context()).is_empty());
    served(plugins, app);
    assert!(plugins.deliver(&mut app.context()).is_empty());
    served(plugins, app);
}

#[test]
fn a_held_event_of_a_capability_that_the_plugin_lacks_never_reaches_it() {
    let mut app = App::default();
    window(&mut app, "sleep 10");
    let pane = host::PaneId(1);
    // Woken by the commands' ends, of no `history-read`, which subscribing
    // to them takes.
    let (mut plugins, did) = asker(&["event:command-ended"], "");
    assert!(plugins.activate(&mut app.context()).is_empty());
    plugins.post(Event::CommandEnded {
        pane,
        command: 1,
        status: Some(0),
    });
    assert!(plugins.deliver(&mut app.context()).is_empty());
    assert_eq!(questions(&mut plugins).len(), 1);
    answered(&mut plugins, &mut app, &[]);
    assert_eq!(*did.lock().unwrap(), ["activate opened=true"]);
}

#[test]
fn two_commands_of_a_pane_held_are_two_and_a_view_s_wake_keeps_no_first_event() {
    let mut app = App::default();
    let window = window(&mut app, "sleep 10");
    let pane = host::PaneId(1);
    let (mut plugins, did) = asker(
        &["event:command-started", "event:command-ended"],
        "history-read = true\n",
    );
    assert!(plugins.activate(&mut app.context()).is_empty());
    for command in [5, 6] {
        plugins.post(Event::CommandStarted { pane, command });
        assert!(plugins.deliver(&mut app.context()).is_empty());
        plugins.post(Event::CommandEnded {
            pane,
            command,
            status: Some(0),
        });
        assert!(plugins.deliver(&mut app.context()).is_empty());
    }
    answered(&mut plugins, &mut app, &[Capability::HistoryRead]);
    assert_eq!(
        *did.lock().unwrap(),
        [
            "activate opened=true",
            "command-started command-ended command-started command-ended"
        ]
    );
    // Woken by a view: the events held after it, the last of each subject.
    let (mut plugins, did) = asker(
        &["slot:status-bar", "event:tab-created"],
        "[contributes]\nslots = [\"status-bar\"]\n",
    );
    assert!(plugins.activate(&mut app.context()).is_empty());
    let view = ViewId::StatusBar(host::WindowId(window.get()));
    plugins
        .render("acme/asker", &view, &mut app.context())
        .unwrap();
    for _ in 0..2 {
        plugins.post(Event::Workspace(WorkspaceEvent::TabCreated {
            tab: host::TabId(1),
            window: host::WindowId(window.get()),
            index: 0,
        }));
        assert!(plugins.deliver(&mut app.context()).is_empty());
    }
    answered(&mut plugins, &mut app, &[]);
    let told = did.lock().unwrap().clone();
    assert!(told.contains(&"tab-created#1".to_owned()), "{told:?}");
    assert!(
        !told
            .iter()
            .any(|line| line.contains("tab-created#1 tab-created#1")),
        "{told:?}"
    );
}
