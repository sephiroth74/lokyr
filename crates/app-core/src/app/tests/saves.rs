//! A plugin's file saved through the save panel, on its window, written
//! where the user chose, a folder or a file chosen through the open panel,
//! and its image on the clipboard.

use std::cell::RefCell;
use std::rc::Rc;

use lokyr_kernel::commands::{Category, Code, Command};
use lokyr_kernel::plugins::image::Image;
use lokyr_kernel::plugins::{Cx, Event, Plugin};

use super::*;

/// What the plugin of [`Saver`] heard of its saves and of its windows'
/// focus, and its requests' errors' codes; and whether it saves as a window
/// takes the focus.
#[derive(Default)]
struct Heard {
    saved: Vec<Event>,
    codes: Vec<Code>,
    focus: Vec<bool>,
    save_on_focus: bool,
    /// The folder that `saver.folder`'s and `saver.file`'s panels show
    /// first.
    start: Option<String>,
}

/// A plugin whose `saver.save` saves a PNG through the panel, whose
/// `saver.copy` puts it on the clipboard, whose `saver.script` saves a
/// script of a name that ends as an image's, and whose `saver.folder` and
/// `saver.file` ask for a folder and for an image's file.
struct Saver {
    heard: Rc<RefCell<Heard>>,
}

const MANIFEST: &str = "[plugin]\nname = \"lokyr/saver\"\nkind = \"builtin\"\nlicense = \"MIT\"\n";

impl Plugin for Saver {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        for name in [
            "saver.save",
            "saver.copy",
            "saver.script",
            "saver.fault",
            "saver.folder",
            "saver.file",
        ] {
            cx.register_command(Command {
                name: name.to_owned(),
                title: name.to_owned(),
                category: Category::View,
                capabilities: Vec::new(),
                params: Vec::new(),
                when: None,
            })?;
        }
        cx.subscribe(&["window-focus"])
    }

    fn on_command(&mut self, cx: &mut Cx<'_>, name: &str, _: Args) -> Result<(), Error> {
        if name == "saver.fault" {
            return Err(Error::new(Code::Fault, "the plugin broke"));
        }
        let png = Image::blank(2.0).png.0;
        let done = match name {
            "saver.save" => cx.save_file(None, "Lokyr.png", png).map(drop),
            "saver.script" => cx
                .save_file(None, "shot.png.command", b"#!/bin/sh\necho hi\n".to_vec())
                .map(drop),
            "saver.folder" => {
                let start = self.heard.borrow().start.clone();
                cx.choose_folder(None, start.as_deref()).map(drop)
            }
            "saver.file" => {
                let start = self.heard.borrow().start.clone();
                cx.choose_file(None, start.as_deref(), &["png", "jpg"])
                    .map(drop)
            }
            _ => cx.set_clipboard_image(png),
        };
        if let Err(error) = done {
            self.heard.borrow_mut().codes.push(error.code);
        }
        Ok(())
    }

    fn on_event(&mut self, cx: &mut Cx<'_>, events: &[Event]) -> Result<(), Error> {
        let mut heard = self.heard.borrow_mut();
        for event in events {
            match event {
                Event::Saved { .. } | Event::FolderChosen { .. } | Event::FileChosen { .. } => {
                    heard.saved.push(event.clone());
                }
                Event::WindowFocus { focused, .. } => {
                    heard.focus.push(*focused);
                    if *focused
                        && heard.save_on_focus
                        && let Err(error) = cx.save_file(None, "Lokyr.png", Vec::new())
                    {
                        heard.codes.push(error.code);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}

/// The app of the plugin of [`Saver`], of a window focused.
fn saver() -> (Fake, App, WindowId, Rc<RefCell<Heard>>) {
    let heard = Rc::new(RefCell::new(Heard::default()));
    let plugin = Saver {
        heard: Rc::clone(&heard),
    };
    let mut fake = Fake::default();
    let mut app = App::new(None, unpadded(), None)
        .with_program(quiet())
        .with_builtin(MANIFEST, Box::new(plugin));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    (fake, app, window, heard)
}

#[test]
fn a_folder_s_choice_shows_its_panel_on_the_window_of_its_nearest_folder_and_tells_the_one_chosen()
{
    let (mut fake, mut app, window, heard) = saver();
    let folder = std::env::temp_dir().join(format!("lokyr-app-folders-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    // A first folder not there: its nearest parent that is.
    heard.borrow_mut().start = Some(
        folder
            .join("gone")
            .join("deeper")
            .to_string_lossy()
            .into_owned(),
    );
    fake.send_app(&mut app, AppEvent::Command("saver.folder".to_owned()));
    let panels = fake.folder_panels().to_vec();
    assert_eq!(panels.len(), 1);
    let (panel, shown, start, message) = panels[0].clone();
    assert_eq!(
        (shown, start.as_deref(), message.as_str()),
        (
            window,
            Some(folder.as_path()),
            "lokyr/saver asks for a folder."
        )
    );
    // A save on the window while it shows, refused.
    fake.send_app(&mut app, AppEvent::Command("saver.save".to_owned()));
    assert_eq!(heard.borrow().codes, [Code::Failed]);
    assert!(fake.save_panels().is_empty());
    // The folder chosen, to the plugin; its panel's window free again.
    assert!(fake.close_save_panel(&mut app, panel, Some(folder.clone())));
    let chosen = folder.to_string_lossy().into_owned();
    assert!(
        matches!(
            heard.borrow().saved.as_slice(),
            [Event::FolderChosen { path: Some(path), error: None, .. }] if *path == chosen
        ),
        "{:?}",
        heard.borrow().saved
    );
    fake.send_app(&mut app, AppEvent::Command("saver.save".to_owned()));
    assert_eq!(fake.save_panels().len(), 1);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_file_s_choice_shows_its_panel_of_its_extensions_and_tells_the_one_chosen_or_none() {
    let (mut fake, mut app, window, heard) = saver();
    let folder = std::env::temp_dir().join(format!("lokyr-app-files-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    // From the nearest folder that is there, as a folder's choice.
    let start = folder.join("gone").to_string_lossy().into_owned();
    heard.borrow_mut().start = Some(start);
    let choose = |fake: &mut Fake, app: &mut App| {
        fake.send_app(app, AppEvent::Command("saver.file".to_owned()));
        let [panel] = fake.file_panels() else {
            panic!("one panel: {:?}", fake.file_panels());
        };
        panel.clone()
    };
    let panel = choose(&mut fake, &mut app);
    assert_eq!(
        (panel.window, panel.start.as_deref()),
        (window, Some(folder.as_path()))
    );
    assert_eq!(panel.extensions, ["png", "jpg"]);
    assert_eq!(panel.message, "lokyr/saver asks for a file.");
    assert!(fake.folder_panels().is_empty());
    // Another question on the window while it shows, refused.
    fake.send_app(&mut app, AppEvent::Command("saver.folder".to_owned()));
    assert_eq!(heard.borrow().codes, [Code::Failed]);
    assert!(fake.folder_panels().is_empty());
    // The file chosen, to the plugin.
    let picture = folder.join("sea.png");
    assert!(fake.close_save_panel(&mut app, panel.id, Some(picture.clone())));
    let chosen = |heard: &Rc<RefCell<Heard>>| -> Option<String> {
        let saved = std::mem::take(&mut heard.borrow_mut().saved);
        match &saved[..] {
            [
                Event::FileChosen {
                    path, error: None, ..
                },
            ] => path.clone(),
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(chosen(&heard), Some(picture.to_string_lossy().into_owned()));
    // Cancelled, of none.
    let panel = choose(&mut fake, &mut app);
    assert!(fake.close_save_panel(&mut app, panel.id, None));
    assert_eq!(chosen(&heard), None);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_folder_s_choice_on_a_volume_that_may_wait_starts_there_of_no_look() {
    use crate::app::asks::first_folder;
    use std::path::Path;

    // A share that does not answer, as one unplugged: its folder as it is,
    // of no look, which would find it is not there.
    let share = |path: &Path| path.starts_with("/Volumes/lokyr-unplugged-share");
    assert_eq!(
        first_folder("/Volumes/lokyr-unplugged-share/projects/x", share).as_deref(),
        Some(Path::new("/Volumes/lokyr-unplugged-share/projects/x"))
    );
    // Elsewhere, the nearest folder that is there.
    let folder = std::env::temp_dir().join(format!("lokyr-app-first-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let gone = folder.join("gone").join("deeper");
    assert_eq!(
        first_folder(&gone.to_string_lossy(), share).as_deref(),
        Some(folder.as_path())
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_save_shows_its_panel_on_the_window_and_writes_the_file_where_the_user_chose() {
    let (mut fake, mut app, window, heard) = saver();
    let folder = std::env::temp_dir().join(format!("lokyr-app-saves-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let command = |fake: &mut Fake, app: &mut App, name: &str| {
        fake.send_app(app, AppEvent::Command(name.to_owned()));
    };
    command(&mut fake, &mut app, "saver.save");
    let panels = fake.save_panels().to_vec();
    assert_eq!(panels.len(), 1);
    let (panel, shown, name, message) = panels[0].clone();
    assert_eq!((shown, name.as_str()), (window, "Lokyr.png"));
    assert_eq!(message, "lokyr/saver saves this file.");
    // A second while it shows, refused.
    command(&mut fake, &mut app, "saver.save");
    assert_eq!(heard.borrow().codes, [Code::Failed]);
    assert_eq!(fake.save_panels().len(), 1);
    // The user chooses a place: the file holds the PNG, and the plugin
    // hears its path.
    let path = folder.join("chosen.png");
    assert!(fake.close_save_panel(&mut app, panel, Some(path.clone())));
    run_until(&mut fake, &mut app, |_, _| !heard.borrow().saved.is_empty());
    assert_eq!(std::fs::read(&path).unwrap(), Image::blank(2.0).png.0);
    assert!(
        lokyr_platform_core::fake::quarantined(&path),
        "marked as from elsewhere"
    );
    assert_eq!(
        heard.borrow().saved,
        [Event::Saved {
            id: match heard.borrow().saved[0] {
                Event::Saved { id, .. } => id,
                _ => unreachable!(),
            },
            path: Some(path.to_string_lossy().into_owned()),
            error: None,
        }]
    );
    heard.borrow_mut().saved.clear();
    // Cancelled: no file, a save of none.
    command(&mut fake, &mut app, "saver.save");
    let (panel, ..) = fake.save_panels()[0].clone();
    fake.close_save_panel(&mut app, panel, None);
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(matches!(
        &heard.borrow().saved[..],
        [Event::Saved {
            path: None,
            error: None,
            ..
        }]
    ));
    heard.borrow_mut().saved.clear();
    // A write that fails, told.
    command(&mut fake, &mut app, "saver.save");
    let (panel, ..) = fake.save_panels()[0].clone();
    let file = folder.join("file");
    std::fs::write(&file, "x").unwrap();
    fake.close_save_panel(&mut app, panel, Some(file.join("under-a-file.png")));
    run_until(&mut fake, &mut app, |_, _| !heard.borrow().saved.is_empty());
    assert!(matches!(
        &heard.borrow().saved[..],
        [Event::Saved { path: None, error: Some(error), .. }] if error.contains("cannot be written")
    ));
    // The user hears it too, as the plugin may tell nothing.
    let shown = app.diagnostics.shown_diagnostic().expect("a notice");
    assert_eq!(shown.code, Code::Failed);
    assert!(shown.text.contains("under-a-file.png"), "{}", shown.text);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_save_of_no_act_of_the_user_s_shows_no_panel() {
    let (mut fake, mut app, window, heard) = saver();
    heard.borrow_mut().save_on_focus = true;
    // The window's focus is the system's, not a command that the user ran.
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, _| !heard.borrow().codes.is_empty());
    assert_eq!(heard.borrow().codes, [Code::Unavailable]);
    assert!(fake.save_panels().is_empty());
    // The user's command shows it.
    heard.borrow_mut().save_on_focus = false;
    fake.send_app(&mut app, AppEvent::Command("saver.save".to_owned()));
    assert_eq!(fake.save_panels().len(), 1);
}

#[test]
fn a_plugin_s_png_goes_on_the_platform_s_clipboard() {
    let (mut fake, mut app, _, heard) = saver();
    fake.set_clipboard_text("old");
    fake.send_app(&mut app, AppEvent::Command("saver.copy".to_owned()));
    assert!(heard.borrow().codes.is_empty());
    assert_eq!(fake.clipboard_image(), Some(&Image::blank(2.0).png.0[..]));
    assert_eq!(fake.clipboard_text(), None);
}

#[test]
fn a_script_that_a_plugin_saved_asks_before_it_runs() {
    let (mut fake, mut app, _, _) = saver();
    let folder = std::env::temp_dir().join(format!("lokyr-app-scripts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    fake.send_app(&mut app, AppEvent::Command("saver.script".to_owned()));
    let (panel, ..) = fake.save_panels()[0].clone();
    let path = folder.join("shot.png.command");
    fake.close_save_panel(&mut app, panel, Some(path.clone()));
    run_until(&mut fake, &mut app, |_, _| path.exists());
    // Opened, as of a double click in the Finder: Lokyr asks first, as of a
    // download.
    let windows = fake.windows().count();
    fake.send_app(&mut app, AppEvent::OpenFiles(vec![path.clone()]));
    let asked = fake.alerts().last().cloned().expect("a question");
    assert!(
        asked.alert.message.contains("shot.png.command"),
        "{:?}",
        asked.alert
    );
    assert_eq!(
        fake.windows().count(),
        windows,
        "nothing runs before the answer"
    );
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_save_panel_holds_its_window_s_focus_as_a_question_does() {
    let (mut fake, mut app, window, heard) = saver();
    heard.borrow_mut().focus.clear();
    fake.send_app(&mut app, AppEvent::Command("saver.save".to_owned()));
    // The sheet takes the keyboard: the plugins hear nothing of it, as a
    // quick window that hides as it loses the focus would take the sheet
    // with it.
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(
        heard.borrow().focus.is_empty(),
        "{:?}",
        heard.borrow().focus
    );
    let (panel, ..) = fake.save_panels()[0].clone();
    fake.close_save_panel(&mut app, panel, None);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(heard.borrow().focus, [true]);
}

#[test]
fn a_second_panel_on_a_window_in_one_turn_ends_of_an_error() {
    let (mut fake, mut app, window, heard) = saver();
    let shown = app.windows[&window].window;
    // Two plugins' threads, each of a save asked before the other's
    // reached the app.
    app.ask_save(
        &mut fake,
        ("lokyr/saver".to_owned(), 1),
        shown,
        "a.png",
        vec![1],
    );
    app.ask_save(
        &mut fake,
        ("lokyr/saver".to_owned(), 2),
        shown,
        "b.png",
        vec![2],
    );
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(fake.save_panels().len(), 1);
    assert!(matches!(
        &heard.borrow().saved[..],
        [Event::Saved { id: 2, path: None, error: Some(error) }]
            if error == lokyr_kernel::plugins::SAVING
    ));
    // A file's choice alike, or a folder's, each of its own end.
    heard.borrow_mut().saved.clear();
    let files = ["png".to_owned()];
    for (id, files) in [(3, Some(&files[..])), (4, None)] {
        let asked = ("lokyr/saver".to_owned(), id);
        app.ask_panel(&mut fake, asked, shown, (None, files));
    }
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(fake.file_panels().is_empty() && fake.folder_panels().is_empty());
    assert!(matches!(
        &heard.borrow().saved[..],
        [
            Event::FileChosen {
                id: 3,
                path: None,
                error: Some(_)
            },
            Event::FolderChosen {
                id: 4,
                path: None,
                error: Some(_)
            },
        ]
    ));
}

#[test]
fn a_save_panel_goes_with_its_plugin_of_no_write() {
    let (mut fake, mut app, window, _) = saver();
    fake.send_app(&mut app, AppEvent::Command("saver.save".to_owned()));
    let (panel, ..) = fake.save_panels()[0].clone();
    fake.send_app(&mut app, AppEvent::Command("saver.fault".to_owned()));
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(fake.save_panels().is_empty(), "withdrawn");
    assert!(!fake.close_save_panel(&mut app, panel, None));
}

#[test]
fn a_window_that_closes_ends_its_save_of_no_path() {
    let (mut fake, mut app, window, heard) = saver();
    fake.send_app(&mut app, AppEvent::Command("saver.save".to_owned()));
    fake.send(&mut app, window, WindowEvent::CloseRequested);
    if let Some(close) = fake.alerts().last().map(|asked| asked.id) {
        fake.answer_alert(&mut app, close, 0);
    }
    assert!(fake.windows().all(|open| open != window));
    assert_eq!(fake.deliver_ended_saves(&mut app), 1);
    assert!(matches!(
        &heard.borrow().saved[..],
        [Event::Saved {
            path: None,
            error: None,
            ..
        }]
    ));
}
