//! A theme of the folder renamed: its question, its file, and what names
//! it.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use lokyr_platform_core::fake::FakeAlert;

use super::themes::{grays, pair, rgb, theme};
use super::*;

/// What the renaming plugin renames next, and what it heard: each answer of
/// its questions, in their order.
#[derive(Default)]
struct Heard {
    name: String,
    asked: Vec<u64>,
    answers: Vec<(u64, Option<String>)>,
    errors: Vec<String>,
}

/// A plugin that renames the theme that [`Heard::name`] says, as the Themes
/// page's Rename… does.
struct Renaming(Rc<RefCell<Heard>>);

impl plugins::Plugin for Renaming {
    fn activate(&mut self, cx: &mut plugins::Cx<'_>) -> Result<(), Error> {
        cx.register_command(Command {
            name: "renaming.rename".to_owned(),
            title: "Rename".to_owned(),
            category: Category::View,
            capabilities: Vec::new(),
            params: Vec::new(),
            when: None,
        })
    }

    fn on_command(&mut self, cx: &mut plugins::Cx<'_>, _: &str, _: Args) -> Result<(), Error> {
        let name = self.0.borrow().name.clone();
        match cx.rename_theme(&name) {
            Ok(id) => self.0.borrow_mut().asked.push(id),
            Err(error) => self.0.borrow_mut().errors.push(error.message),
        }
        Ok(())
    }

    fn on_event(
        &mut self,
        _: &mut plugins::Cx<'_>,
        events: &[plugins::Event],
    ) -> Result<(), Error> {
        for event in events {
            if let plugins::Event::Answered { id, text } = event {
                self.0.borrow_mut().answers.push((*id, text.clone()));
            }
        }
        Ok(())
    }
}

/// An app of the renaming plugin, beside a themes' folder, of a held theme,
/// Held Dawn.
struct World {
    fake: Fake,
    app: App,
    directory: PathBuf,
    heard: Rc<RefCell<Heard>>,
}

impl World {
    /// The app started, of a config file of `config` and a themes' folder of
    /// `files`, each a file's name and its text, in a folder that `test`
    /// names.
    fn new(test: &str, config: &str, files: &[(&str, &str)]) -> Self {
        let directory =
            std::env::temp_dir().join(format!("lokyr-app-renames-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        let themes = directory.join("themes");
        std::fs::create_dir_all(&themes).unwrap();
        for (name, text) in files {
            std::fs::write(themes.join(name), text).unwrap();
        }
        let held = directory.join("held");
        std::fs::create_dir_all(&held).unwrap();
        std::fs::write(held.join("Held Dawn.toml"), theme("#fafafa")).unwrap();
        let path = directory.join("config.toml");
        std::fs::write(&path, config).unwrap();
        let heard = Rc::<RefCell<Heard>>::default();
        let mut app = App::new(None, Config::read(&path).unwrap(), Some(path))
            .with_program(quiet())
            .with_plugin("renaming", Box::new(Renaming(Rc::clone(&heard))));
        app.held_themes = Some(held);
        let mut fake = Fake::default();
        fake.start(&mut app);
        let mut world = Self {
            fake,
            app,
            directory,
            heard,
        };
        world.listed(|names| names.iter().any(|name| name == "Held Dawn"));
        world
    }

    /// The names of the themes' list, once `until` holds of them.
    fn listed(&mut self, until: impl Fn(&[String]) -> bool) -> Vec<String> {
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        loop {
            let app = &mut self.app;
            pickers::theme_list(
                &app.theme_catalog,
                (&app.theme_places(), app.waker.as_ref()),
                self.fake.appearance(),
                &app.config.theme,
            );
            app.take_themes(&mut self.fake);
            let names: Vec<String> = app
                .theme_catalog
                .borrow()
                .listed
                .iter()
                .flatten()
                .map(|theme| theme.name.clone())
                .collect();
            if until(&names) {
                return names;
            }
            assert!(std::time::Instant::now() < deadline, "listed {names:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Asks to rename the theme `name`: the question.
    fn ask(&mut self, name: &str) -> FakeAlert {
        name.clone_into(&mut self.heard.borrow_mut().name);
        self.fake.send_app(
            &mut self.app,
            AppEvent::Command("renaming.rename".to_owned()),
        );
        assert!(self.heard.borrow().errors.is_empty());
        self.fake.alerts().last().cloned().expect("a question")
    }

    /// Renames the theme `name` to `new`, as the question's first button
    /// does: what its plugin heard.
    fn rename(&mut self, name: &str, new: &str) -> Option<String> {
        let asked = self.ask(name);
        self.fake
            .answer_alert_typed(&mut self.app, asked.id, (0, false), Some(new));
        self.answer()
    }

    /// The answer of the last question, once its plugin heard it.
    fn answer(&mut self) -> Option<String> {
        let count = self.heard.borrow().asked.len();
        run_until(&mut self.fake, &mut self.app, |_, _| {
            self.heard.borrow().answers.len() == count
        });
        let heard = self.heard.borrow();
        let (id, name) = heard.answers.last().cloned().expect("an answer");
        assert_eq!(Some(&id), heard.asked.last());
        name
    }

    /// The path of the themes' folder's file `name`.
    fn theme(&self, name: &str) -> PathBuf {
        self.directory.join("themes").join(name)
    }

    /// The text of the themes' folder's file `name`.
    fn text(&self, name: &str) -> String {
        std::fs::read_to_string(self.theme(name)).unwrap()
    }

    /// The text of the config file.
    fn config(&self) -> String {
        std::fs::read_to_string(self.directory.join("config.toml")).unwrap()
    }

    /// The names of the themes' folder's files, in their order.
    fn files(&self) -> Vec<String> {
        let mut files: Vec<String> = std::fs::read_dir(self.directory.join("themes"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        files.sort();
        files
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

#[test]
fn a_renamed_theme_keeps_its_place_in_the_config_and_in_the_themes_that_extend_it() {
    let mine = format!(
        "# Of the sea.\n[theme]\nname = \"Mine\"   # for people\nvariant = \"dark\"\n\n{}",
        theme("#102030")
    );
    let child = "[theme]\nextends = \"Mine\" # my own\n\n[interface]\naccent = \"#ff0000\"\n";
    let mut world = World::new(
        "names",
        "# Mine.\n[theme]\nlight = \"Mine\"   # in the day\ndark = \"Child\"\n",
        &[
            ("Mine.toml", &mine),
            ("Child.toml", child),
            ("Other.toml", "[theme]\nextends = \"Lokyr Dark\"\n"),
            ("Broken.toml", "[theme\nextends = \"Mine\"\n"),
        ],
    );
    let background = world.app.theme.light.colors.background;
    assert_eq!(background, rgb(0x102030));
    // The question: the name that it has in the field.
    let asked = world.ask("Mine");
    assert_eq!(asked.alert.message, "Rename “Mine”");
    assert_eq!(asked.alert.input.as_deref(), Some("Mine"));
    assert_eq!(asked.alert.buttons, ["Rename", "Cancel"]);
    world
        .fake
        .answer_alert_typed(&mut world.app, asked.id, (0, false), Some("  Deep Harbor "));
    assert_eq!(world.answer().as_deref(), Some("Deep Harbor"));
    assert_eq!(
        world.files(),
        [
            "Broken.toml",
            "Child.toml",
            "Deep Harbor.toml",
            "Other.toml"
        ]
    );
    // The name alone changed, in its file and in what names it.
    assert_eq!(
        world.text("Deep Harbor.toml"),
        mine.replace("name = \"Mine\"", "name = \"Deep Harbor\"")
    );
    assert_eq!(
        world.text("Child.toml"),
        child.replace("Mine", "Deep Harbor")
    );
    assert_eq!(
        world.text("Other.toml"),
        "[theme]\nextends = \"Lokyr Dark\"\n"
    );
    assert_eq!(world.text("Broken.toml"), "[theme\nextends = \"Mine\"\n");
    assert_eq!(
        world.config(),
        "# Mine.\n[theme]\nlight = \"Deep Harbor\"   # in the day\ndark = \"Child\"\n"
    );
    // In force still, of its new name, and listed of it alone.
    assert_eq!(world.app.config.theme.light.as_str(), "Deep Harbor");
    assert_eq!(world.app.theme.light.colors.background, background);
    assert_eq!(world.app.theme.dark.colors.background, background);
    assert!(world.fake.alerts().is_empty(), "{:?}", world.fake.alerts());
    let names = world.listed(|names| names.iter().any(|name| name == "Deep Harbor"));
    assert!(!names.iter().any(|name| name == "Mine"), "{names:?}");
    // Its new file followed: a change of it shows.
    assert_eq!(world.rename("Child", "Reef").as_deref(), Some("Reef"));
    assert_eq!(
        world.config(),
        "# Mine.\n[theme]\nlight = \"Deep Harbor\"   # in the day\ndark = \"Reef\"\n"
    );
    // A file that gives no name keeps giving none.
    assert_eq!(
        world.text("Reef.toml"),
        child.replace("Mine", "Deep Harbor")
    );
}

#[test]
fn a_new_name_that_cannot_be_asks_again_and_its_own_or_a_cancel_changes_nothing() {
    let config = "[theme]\ndark = \"Mine\"\n";
    let mut world = World::new(
        "refused",
        config,
        &[
            ("Mine.toml", &theme("#102030")),
            ("Taken.toml", &theme("#203040")),
            ("Grays.itermcolors", &grays()),
            ("Pair.itermcolors", &pair()),
        ],
    );
    // Another name of the same file, which is another theme.
    std::fs::hard_link(world.theme("Mine.toml"), world.theme("Twin.toml")).unwrap();
    let files = world.files();
    let mut asked = world.ask("Mine");
    let detail = asked.alert.detail.clone();
    for (name, why) in [
        ("", "“” cannot name a theme"),
        ("a/b", "“a/b” cannot name a theme"),
        (".hidden", "“.hidden” cannot name a theme"),
        ("Taken", "A theme named “Taken” is there already"),
        ("Grays", "A theme named “Grays” is there already"),
        (
            "Pair (Dark)",
            "A theme named “Pair (Dark)” is there already",
        ),
        ("Held Dawn", "A theme named “Held Dawn” is there already"),
        ("Lokyr Dark", "A theme named “Lokyr Dark” is there already"),
        // Whose file would take the place of the built-in one.
        ("lokyr dark", "A theme named “lokyr dark” is there already"),
        ("Twin", "A theme named “Twin” is there already"),
    ] {
        world
            .fake
            .answer_alert_typed(&mut world.app, asked.id, (0, false), Some(name));
        asked = world.fake.alerts().last().cloned().expect("asked again");
        assert!(asked.alert.detail.starts_with(why), "{:?}", asked.alert);
        assert!(asked.alert.detail.ends_with(&detail), "{:?}", asked.alert);
        assert_eq!(asked.alert.input.as_deref(), Some(name));
    }
    // Its own name: nothing changes, and nothing is told.
    world
        .fake
        .answer_alert_typed(&mut world.app, asked.id, (0, false), Some("Mine"));
    assert_eq!(world.answer(), None);
    assert!(world.fake.alerts().is_empty());
    // Cancelled, of a name typed.
    let asked = world.ask("Mine");
    world
        .fake
        .answer_alert_typed(&mut world.app, asked.id, (1, false), Some("Other"));
    assert_eq!(world.answer(), None);
    // The window of the question closed.
    let window = world.fake.windows().next().unwrap();
    world
        .fake
        .send(&mut world.app, window, WindowEvent::Focused(true));
    let asked = world.ask("Mine");
    assert_eq!(asked.window, Some(window));
    world.app.close(&mut world.fake, window);
    assert_eq!(world.answer(), None);
    assert_eq!(world.files(), files);
    assert_eq!(world.config(), config);
}

#[test]
fn a_name_of_another_case_alone_renames_and_what_writes_it_so_follows() {
    let mut world = World::new(
        "case",
        "[theme]\ndark = \"mine\"\n",
        &[
            ("mine.toml", &theme("#102030")),
            ("Child.toml", "[theme]\nextends = \"mine\"\n"),
        ],
    );
    assert_eq!(world.rename("mine", "Mine").as_deref(), Some("Mine"));
    assert_eq!(world.files(), ["Child.toml", "Mine.toml"]);
    assert_eq!(world.config(), "[theme]\ndark = \"Mine\"\n");
    assert_eq!(world.text("Child.toml"), "[theme]\nextends = \"Mine\"\n");
    assert_eq!(world.app.theme.dark.colors.background, rgb(0x102030));
}

#[test]
fn an_accent_written_otherwise_is_the_same_name_to_the_disk() {
    let mut world = World::new(
        "accents",
        "[theme]\ndark = \"cafe\u{301}\"\n",
        &[("cafe\u{301}.toml", &theme("#102030"))],
    );
    // Of one character for the letter and its accent, as a keyboard types it.
    let answer = world.rename("cafe\u{301}", "Caf\u{e9}");
    assert_eq!(answer.as_deref(), Some("Caf\u{e9}"));
    assert_eq!(world.files(), ["Caf\u{e9}.toml"]);
    assert_eq!(world.config(), "[theme]\ndark = \"Caf\u{e9}\"\n");
    assert_eq!(world.app.theme.dark.colors.background, rgb(0x102030));
}

#[test]
fn an_itermcolors_theme_is_renamed_and_a_file_of_two_renames_both() {
    let mut world = World::new(
        "itermcolors",
        "[theme]\nlight = \"Pair (Light)\"\ndark = \"Pair (Dark)\"\n",
        &[
            ("Grays.itermcolors", &grays()),
            ("Pair.itermcolors", &pair()),
            ("Child.toml", "[theme]\nextends = \"Pair (Dark)\"\n"),
        ],
    );
    let bytes = world.text("Grays.itermcolors");
    assert_eq!(world.rename("Grays", "Stone").as_deref(), Some("Stone"));
    assert_eq!(world.text("Stone.itermcolors"), bytes);
    // A file of both appearances: the name of the two, without either.
    let asked = world.ask("Pair (Dark)");
    assert_eq!(asked.alert.message, "Rename “Pair (Dark)”");
    assert_eq!(asked.alert.input.as_deref(), Some("Pair"));
    assert!(
        asked.alert.detail.contains("“Pair (Light)” too"),
        "{:?}",
        asked.alert
    );
    world
        .fake
        .answer_alert_typed(&mut world.app, asked.id, (0, false), Some("Twins"));
    assert_eq!(world.answer().as_deref(), Some("Twins (Dark)"));
    assert_eq!(
        world.files(),
        ["Child.toml", "Stone.itermcolors", "Twins.itermcolors"]
    );
    assert_eq!(
        world.config(),
        "[theme]\nlight = \"Twins (Light)\"\ndark = \"Twins (Dark)\"\n"
    );
    assert_eq!(
        world.text("Child.toml"),
        "[theme]\nextends = \"Twins (Dark)\"\n"
    );
    assert_eq!(world.app.theme.light.colors.background, rgb(0xffffff));
    assert_eq!(world.app.theme.dark.colors.background, rgb(0x333333));
}

#[test]
fn a_rename_that_fails_leaves_every_file_as_it_was() {
    let mine = format!("[theme]\nname = \"Mine\"\n\n{}", theme("#102030"));
    let child = "[theme]\nextends = \"Mine\"\n";
    let mut world = World::new(
        "fails",
        "[theme]\ndark = \"Mine\"\n",
        &[("Mine.toml", &mine), ("Child.toml", child)],
    );
    // A config that no longer reads, which is never written over: the
    // files renamed and written before it as they were.
    let broken = "[theme\ndark = \"Mine\"\n";
    std::fs::write(world.directory.join("config.toml"), broken).unwrap();
    assert_eq!(world.rename("Mine", "Harbor"), None);
    let told = world.fake.alerts().last().cloned().expect("an alert");
    assert_eq!(told.alert.message, "The theme cannot be renamed.");
    assert!(
        told.alert.detail.contains("config.toml"),
        "{:?}",
        told.alert
    );
    assert_eq!(world.files(), ["Child.toml", "Mine.toml"]);
    assert_eq!(world.text("Mine.toml"), mine);
    assert_eq!(world.text("Child.toml"), child);
    assert_eq!(world.config(), broken);
}

#[test]
fn a_theme_of_a_link_is_renamed_as_a_link_that_stays_one() {
    let mut world = World::new("link", "[theme]\ndark = \"Mine\"\n", &[]);
    let kept = world.directory.join("dotfiles.toml");
    std::fs::write(
        &kept,
        format!("[theme]\nname = \"Mine\"\n\n{}", theme("#102030")),
    )
    .unwrap();
    std::os::unix::fs::symlink(&kept, world.theme("Mine.toml")).unwrap();
    // The list read again of the new file.
    world.app.theme_catalog.borrow_mut().renew(
        world.app.theme_places(),
        world.app.waker.as_ref(),
        std::time::Instant::now(),
    );
    world.listed(|names| names.iter().any(|name| name == "Mine"));
    assert_eq!(world.rename("Mine", "Harbor").as_deref(), Some("Harbor"));
    assert_eq!(world.files(), ["Harbor.toml"]);
    assert_eq!(
        std::fs::read_link(world.theme("Harbor.toml")).unwrap(),
        kept
    );
    let text = std::fs::read_to_string(&kept).unwrap();
    assert!(text.starts_with("[theme]\nname = \"Harbor\"\n"), "{text}");
    assert_eq!(world.app.theme.dark.colors.background, rgb(0x102030));
}

#[test]
fn a_theme_of_the_app_s_own_is_not_renamed() {
    let mut world = World::new("own", "", &[("Mine.toml", &theme("#102030"))]);
    for name in ["Held Dawn", "Lokyr Dark", "Nothing"] {
        name.clone_into(&mut world.heard.borrow_mut().name);
        world.fake.send_app(
            &mut world.app,
            AppEvent::Command("renaming.rename".to_owned()),
        );
    }
    let heard = world.heard.borrow();
    assert!(heard.asked.is_empty());
    assert_eq!(heard.errors.len(), 3, "{:?}", heard.errors);
    assert!(world.fake.alerts().is_empty());
}
