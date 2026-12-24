//! The cells of a pane, as an image draws them, of `terminal-read`; an
//! image on the clipboard, of `clipboard-write`; and a file saved through
//! the save panel, and a folder or a file chosen through the open panel, of
//! no capability.

use lokyr_plugin_sdk::host::{Bytes, TextStyle};
use lokyr_plugin_sdk::image::Image;
use lokyr_plugin_sdk::message::{NO_WINDOW, SAVING};

use super::*;

/// What the calls of a plugin got of each request, in order.
type Got = Rc<RefCell<Vec<Response>>>;

/// A plugin whose command `taker.go` makes the requests that `asks` gives,
/// given the focused pane and window, and keeps what each got, with the
/// events that it hears.
fn taker(
    asks: impl Fn(host::PaneId, host::WindowId) -> Vec<lokyr_plugin_sdk::message::Request> + 'static,
    got: &Got,
    heard: &Rc<RefCell<Vec<Event>>>,
) -> Box<dyn Plugin> {
    let (got, heard) = (Rc::clone(got), Rc::clone(heard));
    Box::new(Scripted {
        activate: Box::new(|cx| cx.register_command(command("taker.go"))),
        on_command: Box::new(move |cx, _, _| {
            let pane = cx.focused_pane().expect("a focused pane");
            let window = cx.focused_window().expect("a focused window");
            for request in asks(pane, window) {
                let response = cx.request(request);
                got.borrow_mut().push(response);
            }
            Ok(())
        }),
        on_event: Some(Box::new(move |_, events| {
            heard.borrow_mut().extend(events.iter().cloned());
            Ok(())
        })),
    })
}

/// The PNG of a clear pixel.
fn png() -> Bytes {
    Image::blank(1.0).png
}

#[test]
fn a_pane_s_screen_and_selection_read_as_their_cells_of_their_styles() {
    use lokyr_plugin_sdk::message::Request as Asked;
    let mut app = App::default();
    let window = window(&mut app, "printf '\\033[1mls\\033[0m -l\\n'; sleep 10");
    let pane = app.workspace.active_pane(window).unwrap();
    text_once(&app, pane, "ls -l");
    // Of no selection, which the look above made.
    app.workspace.pane(pane).unwrap().clear_selection();
    let (got, heard) = (Got::default(), Rc::default());
    let mut plugins = Plugins::new();
    plugins
        .add(
            "taker",
            taker(
                |pane, _| vec![Asked::ScreenCells(pane), Asked::SelectionCells(pane)],
                &got,
                &heard,
            ),
        )
        .unwrap();
    assert!(plugins.activate(&mut app.context()).is_empty());
    let run = |plugins: &mut Plugins, app: &mut App| -> Vec<Response> {
        plugins
            .run("taker.go", Args::new(), &mut app.context())
            .unwrap();
        got.borrow_mut().drain(..).collect()
    };
    let read = run(&mut plugins, &mut app);
    let [Response::Cells(Some(screen)), Response::Cells(None)] = &read[..] else {
        panic!("{read:?}");
    };
    // A row of the view each, the first of its text and its bold run.
    assert_eq!(screen.len(), 24);
    assert_eq!(screen[0].text, "ls -l");
    let bold = TextStyle {
        bold: true,
        ..TextStyle::default()
    };
    assert_eq!(
        (
            screen[0].runs[0].first,
            screen[0].runs[0].last,
            screen[0].runs[0].style
        ),
        (0, 1, bold)
    );
    // The selection's cells, of the columns that it takes.
    let row = app.workspace.pane(pane).unwrap().viewport().unwrap().top;
    app.workspace.pane(pane).unwrap().select(
        (3, row),
        (4, row),
        lokyr_vt_core::terminal::SelectionShape::Cells,
        lokyr_vt_core::terminal::SelectionUnit::Cell,
    );
    let read = run(&mut plugins, &mut app);
    let Response::Cells(Some(selected)) = &read[1] else {
        panic!("{read:?}");
    };
    assert_eq!(
        selected
            .iter()
            .map(|row| row.text.as_str())
            .collect::<Vec<_>>(),
        ["-l"]
    );
    assert_eq!(selected[0].runs[0].style, TextStyle::default());
}

#[test]
fn a_png_goes_on_the_clipboard_in_place_of_its_text_and_what_is_none_is_refused() {
    use lokyr_plugin_sdk::message::Request as Asked;
    let mut app = App::default();
    window(&mut app, "sleep 10");
    app.clipboard.0 = Some("old".to_owned());
    let (got, heard) = (Got::default(), Rc::default());
    let mut plugins = Plugins::new();
    plugins
        .add(
            "taker",
            taker(
                |_, _| {
                    vec![
                        Asked::SetClipboardImage(Bytes(b"GIF89a".to_vec())),
                        Asked::SetClipboardImage(png()),
                    ]
                },
                &got,
                &heard,
            ),
        )
        .unwrap();
    assert!(plugins.activate(&mut app.context()).is_empty());
    plugins
        .run("taker.go", Args::new(), &mut app.context())
        .unwrap();
    let got: Vec<Response> = got.borrow_mut().drain(..).collect();
    assert!(matches!(&got[0], Response::Failed(error) if error.message.contains("PNG")));
    assert_eq!(got[1], Response::Done);
    assert_eq!(app.clipboard.0, None);
    assert_eq!(app.clipboard.2, Some(png().0));
}

#[test]
fn a_save_of_an_answer_to_its_question_is_the_user_s_ask_and_of_a_cancel_none_whatever_the_turn() {
    let mut app = App::default();
    window(&mut app, "sleep 10");
    let tried = Rc::new(RefCell::new(Vec::new()));
    let kept = Rc::clone(&tried);
    let mut plugins = Plugins::new();
    plugins
        .add(
            "saver",
            Box::new(Scripted {
                activate: Box::new(|_| Ok(())),
                on_command: Box::new(|_, _, _| Ok(())),
                on_event: Some(Box::new(move |cx, _| {
                    let saved = cx.save_file(None, "Lokyr.png", b"x".to_vec());
                    kept.borrow_mut().push(saved.map_err(|error| error.code));
                    Ok(())
                })),
            }),
        )
        .unwrap();
    assert!(plugins.activate(&mut app.context()).is_empty());
    let mut answered = |text: Option<&str>, app: &mut App| {
        plugins.answer("saver", 1, text.map(str::to_owned));
        assert!(plugins.deliver(&mut app.context()).is_empty());
        let _ = plugins.take_requests();
        tried.borrow_mut().pop().unwrap()
    };
    // A text given: the user's act.
    assert!(answered(Some("shot"), &mut app).is_ok());
    // A question cancelled, none, even in the turn of the user's command,
    // which is not the event's call's.
    app.workspace.commanded();
    assert_eq!(answered(None, &mut app), Err(Code::Unavailable));
    app.workspace.turn_ended();
}

#[test]
fn a_save_asks_the_app_for_the_focused_window_s_panel_one_at_a_time_and_its_end_is_heard() {
    use lokyr_plugin_sdk::message::Request as Asked;
    let mut app = App::default();
    let shown = window(&mut app, "sleep 10");
    let (got, heard) = (Got::default(), Rc::default());
    let save = |window: Option<host::WindowId>, name: &str| Asked::SaveFile {
        window,
        name: name.to_owned(),
        bytes: png(),
    };
    let mut plugins = Plugins::new();
    plugins
        .add(
            "taker",
            taker(
                move |_, window| {
                    vec![
                        save(None, "Lokyr.png"),
                        save(Some(window), "again.png"),
                        save(None, "../x.png"),
                    ]
                },
                &got,
                &heard,
            ),
        )
        .unwrap();
    assert!(plugins.activate(&mut app.context()).is_empty());
    // Of no act of the user's, as a timer's or an event's call, refused.
    plugins
        .run("taker.go", Args::new(), &mut app.context())
        .unwrap();
    let unasked = Response::Failed(Error::new(
        Code::Unavailable,
        lokyr_plugin_sdk::message::SAVE_UNASKED,
    ));
    let refused: Vec<Response> = got.borrow_mut().drain(..).collect();
    assert_eq!(refused[..2], [unasked.clone(), unasked]);
    assert!(
        matches!(&refused[2], Response::Failed(error) if error.message.contains("file's name"))
    );
    assert!(plugins.take_requests().is_empty());
    // Of a command that the user ran, taken.
    app.workspace.commanded();
    plugins
        .run("taker.go", Args::new(), &mut app.context())
        .unwrap();
    let taken: Vec<Response> = got.borrow_mut().drain(..).collect();
    let Response::Asking(id) = taken[0] else {
        panic!("{taken:?}");
    };
    // A second on the window while the first is asked, refused; a name of
    // a `/` refused.
    assert_eq!(taken[1], Response::Failed(Error::new(Code::Failed, SAVING)));
    assert!(matches!(&taken[2], Response::Failed(error) if error.message.contains("file's name")));
    let requests = plugins.take_requests();
    let saves: Vec<_> = requests
        .iter()
        .filter_map(|request| match request {
            Request::SaveFile {
                plugin,
                id,
                window,
                name,
                bytes,
            } => Some((plugin.clone(), *id, *window, name.clone(), bytes.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(
        saves,
        [(
            "taker".to_owned(),
            id,
            shown,
            "Lokyr.png".to_owned(),
            png().0
        )]
    );
    // While the app shows its panel, the next call's is refused too.
    app.saving = Some(Box::new(move |window| window == shown));
    plugins
        .run("taker.go", Args::new(), &mut app.context())
        .unwrap();
    assert_eq!(
        got.borrow()[0],
        Response::Failed(Error::new(Code::Failed, SAVING))
    );
    got.borrow_mut().clear();
    // Once of each act: again of the same, as the user cancelled its
    // panel, refused; of the user's next act, taken.
    let unasked = Response::Failed(Error::new(
        Code::Unavailable,
        lokyr_plugin_sdk::message::SAVE_UNASKED,
    ));
    let first = |plugins: &mut Plugins, app: &mut App| {
        plugins
            .run("taker.go", Args::new(), &mut app.context())
            .unwrap();
        let _ = plugins.take_requests();
        let answer = got.borrow()[0].clone();
        got.borrow_mut().clear();
        answer
    };
    app.saving = None;
    assert_eq!(first(&mut plugins, &mut app), unasked);
    app.workspace.commanded();
    assert!(matches!(first(&mut plugins, &mut app), Response::Asking(_)));
    // Long after its act, as of a call that waited, refused.
    let long_ago = std::time::Instant::now()
        .checked_sub(host::SAVE_WITHIN + std::time::Duration::from_millis(100))
        .unwrap();
    app.workspace.set_asked(Some(long_ago));
    assert_eq!(first(&mut plugins, &mut app), unasked);
    app.workspace.turn_ended();
    // The save's end, to the plugin alone.
    plugins.saved("taker", id, Some("/tmp/Lokyr.png".to_owned()), None);
    assert!(plugins.deliver(&mut app.context()).is_empty());
    assert_eq!(
        *heard.borrow(),
        [Event::Saved {
            id,
            path: Some("/tmp/Lokyr.png".to_owned()),
            error: None,
        }]
    );
    // Without a focused window, nowhere to show it.
    app.saving = None;
    app.focused = None;
    let mut cx_less = Plugins::new();
    let refused = Got::default();
    let kept = Rc::clone(&refused);
    cx_less
        .add(
            "lone",
            scripted(
                |cx| cx.register_command(command("lone.save")),
                move |cx, _, _| {
                    kept.borrow_mut().push(cx.request(Asked::SaveFile {
                        window: None,
                        name: "x.png".to_owned(),
                        bytes: png(),
                    }));
                    Ok(())
                },
            ),
        )
        .unwrap();
    assert!(cx_less.activate(&mut app.context()).is_empty());
    cx_less
        .run("lone.save", Args::new(), &mut app.context())
        .unwrap();
    assert_eq!(
        refused.borrow()[0],
        Response::Failed(Error::new(Code::Unavailable, NO_WINDOW))
    );
}

#[test]
fn a_folder_s_choice_shows_on_a_window_of_the_terminals_or_on_the_settings_one_of_config_alone() {
    use lokyr_plugin_sdk::message::Request as Asked;
    let mut app = App::default();
    let shown = window(&mut app, "sleep 10");
    let own = app.workspace.open_settings_window("Settings");
    let got = Got::default();
    let heard: Rc<RefCell<Vec<Event>>> = Rc::default();
    let mut plugins = Plugins::new();
    for (name, kind) in [("acme/picker", "luau"), ("lokyr/chooser", "builtin")] {
        let manifest = Manifest::parse(&format!(
            "[plugin]\nname = \"{name}\"\nversion = \"1.0.0\"\nkind = \"{kind}\"\napi = \"^0.1\"\nlicense = \"MIT\"\n[capabilities]\nconfig = true\n"
        ))
        .unwrap();
        let go = format!("{}.go", name.split_once('/').unwrap().1);
        let (got, heard) = (Rc::clone(&got), Rc::clone(&heard));
        plugins
            .add_declared(
                manifest,
                Box::new(Scripted {
                    activate: Box::new(move |cx| cx.register_command(command(&go))),
                    on_command: Box::new(move |cx, _, _| {
                        for window in [Some(own.into()), None] {
                            let asked = cx.request(Asked::ChooseFolder {
                                window,
                                start: Some("~/src".to_owned()),
                            });
                            got.borrow_mut().push(asked);
                        }
                        // A save on a window that a folder's panel takes,
                        // refused.
                        let save = cx.request(Asked::SaveFile {
                            window: None,
                            name: "x.png".to_owned(),
                            bytes: png(),
                        });
                        got.borrow_mut().push(save);
                        Ok(())
                    }),
                    on_event: Some(Box::new(move |_, events| {
                        heard.borrow_mut().extend(events.iter().cloned());
                        Ok(())
                    })),
                }),
            )
            .unwrap();
    }
    assert!(plugins.activate(&mut app.context()).is_empty());
    let chosen = |requests: Vec<Request>| -> Vec<(String, WindowId, Option<String>)> {
        requests
            .into_iter()
            .filter_map(|request| match request {
                Request::ChooseFolder {
                    plugin,
                    window,
                    start,
                    ..
                } => Some((plugin, window, start)),
                _ => None,
            })
            .collect()
    };
    // Another's plugin, of no `config`: on the terminals' window alone,
    // the settings' refused, a save after it refused.
    let _ = plugins.take_requests();
    app.workspace.commanded();
    plugins
        .run("picker.go", Args::new(), &mut app.context())
        .unwrap();
    let answers: Vec<Response> = got.borrow_mut().drain(..).collect();
    assert_eq!(
        answers[0],
        Response::Failed(Error::new(
            Code::Failed,
            lokyr_plugin_sdk::message::SETTINGS_OWN
        ))
    );
    assert!(matches!(answers[1], Response::Asking(_)), "{answers:?}");
    assert_eq!(
        answers[2],
        Response::Failed(Error::new(Code::Failed, SAVING))
    );
    assert_eq!(
        chosen(plugins.take_requests()),
        [("acme/picker".to_owned(), shown, Some("~/src".to_owned()))]
    );
    // Lokyr's own, of `config`: on the settings' window, given or as it
    // has the focus, whose window the plugins see none of.
    app.focused = None;
    app.workspace.set_window_focused(own, true);
    app.workspace.commanded();
    plugins
        .run("chooser.go", Args::new(), &mut app.context())
        .unwrap();
    let answers: Vec<Response> = got.borrow_mut().drain(..).collect();
    let Response::Asking(id) = answers[0] else {
        panic!("{answers:?}");
    };
    // The second on the same window, refused as the first's panel shows.
    assert_eq!(
        answers[1],
        Response::Failed(Error::new(Code::Failed, SAVING))
    );
    assert_eq!(
        chosen(plugins.take_requests()),
        [("lokyr/chooser".to_owned(), own, Some("~/src".to_owned()))]
    );
    // The folder chosen, to the plugin alone.
    plugins.folder_chosen("lokyr/chooser", id, Some("/tmp".to_owned()), None);
    assert!(plugins.deliver(&mut app.context()).is_empty());
    assert_eq!(
        *heard.borrow(),
        [Event::FolderChosen {
            id,
            path: Some("/tmp".to_owned()),
            error: None,
        }]
    );
}

#[test]
fn a_file_s_choice_shows_of_its_folder_and_its_extensions_and_its_plugin_alone_hears_its_end() {
    use lokyr_plugin_sdk::message::Request as Asked;
    let mut app = App::default();
    let shown = window(&mut app, "sleep 10");
    let (got, heard) = (Got::default(), Rc::default());
    let asks = |start: &str, extensions: &[&str]| Asked::ChooseFile {
        window: None,
        start: Some(start.to_owned()),
        extensions: extensions.iter().map(|&own| own.to_owned()).collect(),
    };
    let mut plugins = Plugins::new();
    plugins
        .add(
            "taker",
            taker(
                move |_, own| {
                    vec![
                        asks("Pictures", &["png"]),
                        asks("~/Pictures", &[".png"]),
                        asks("~/Pictures", &["png", "heic"]),
                        // One panel a window, a folder's too.
                        Asked::ChooseFolder {
                            window: Some(own),
                            start: None,
                        },
                    ]
                },
                &got,
                &heard,
            ),
        )
        .unwrap();
    assert!(plugins.activate(&mut app.context()).is_empty());
    let _ = plugins.take_requests();
    app.workspace.commanded();
    plugins
        .run("taker.go", Args::new(), &mut app.context())
        .unwrap();
    let answers: Vec<Response> = got.borrow_mut().drain(..).collect();
    for refused in &answers[..2] {
        assert!(
            matches!(refused, Response::Failed(error) if error.code == Code::Failed),
            "{refused:?}"
        );
    }
    let Response::Asking(id) = answers[2] else {
        panic!("{answers:?}");
    };
    assert_eq!(
        answers[3],
        Response::Failed(Error::new(Code::Failed, SAVING))
    );
    let asked: Vec<Request> = plugins
        .take_requests()
        .into_iter()
        .filter(|request| {
            matches!(
                request,
                Request::ChooseFile { .. } | Request::ChooseFolder { .. }
            )
        })
        .collect();
    let [
        Request::ChooseFile {
            plugin,
            id: own,
            window,
            start,
            extensions,
        },
    ] = &asked[..]
    else {
        panic!("one panel: {asked:?}");
    };
    assert_eq!((plugin.as_str(), *own, *window), ("taker", id, shown));
    assert_eq!(start.as_deref(), Some("~/Pictures"));
    assert_eq!(*extensions, ["png", "heic"]);
    // Its panel gone, another of the same act of the person's is refused.
    plugins
        .run("taker.go", Args::new(), &mut app.context())
        .unwrap();
    let again: Vec<Response> = got.borrow_mut().drain(..).collect();
    for refused in &again[2..] {
        assert_eq!(
            *refused,
            Response::Failed(Error::new(
                Code::Unavailable,
                lokyr_plugin_sdk::message::SAVE_UNASKED
            ))
        );
    }
    // Its end, or why it showed none, to its plugin alone.
    for (path, error) in [
        (Some("/tmp/sea.png".to_owned()), None),
        (None, Some("the window is gone".to_owned())),
    ] {
        plugins.file_chosen("another", id, path.clone(), error.clone());
        assert!(plugins.deliver(&mut app.context()).is_empty());
        assert!(heard.borrow().is_empty());
        plugins.file_chosen("taker", id, path.clone(), error.clone());
        assert!(plugins.deliver(&mut app.context()).is_empty());
        assert_eq!(
            heard.borrow_mut().split_off(0),
            [Event::FileChosen { id, path, error }]
        );
    }
}
