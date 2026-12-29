use super::*;

/// The template of `sleip new`'s files, by their paths.
const TEMPLATE_ENTRY: &str = include_str!("../../luau/template/src/init.luau");
const TEMPLATE_TEST: &str = include_str!("../../luau/template/tests/hello.luau");

/// The outcomes of the tests of a package of the template's entry, of a
/// manifest of nothing more than its command, and of the test files of
/// `tests`, within `deadline`.
fn outcomes(tests: &[(&str, &str)], deadline: Duration) -> Vec<Outcome> {
    outcomes_of(tests, deadline, Execution::Native)
}

/// The outcomes of [`outcomes`], the plugin's VM of `execution`.
fn outcomes_of(tests: &[(&str, &str)], deadline: Duration, execution: Execution) -> Vec<Outcome> {
    let mut sources = vec![("src/init.luau".to_owned(), TEMPLATE_ENTRY.to_owned())];
    sources.extend(
        tests
            .iter()
            .map(|(path, text)| ((*path).to_owned(), (*text).to_owned())),
    );
    let package = Package::new(sources);
    let messages = [(
        "hello-notice".to_owned(),
        "Hello from your plugin!".to_owned(),
    )];
    run_within(
        &Plugin {
            name: "acme/hello",
            capabilities: &[],
            uses: &[],
            slots: &[],
            package: &package,
            messages: &messages,
            execution,
        },
        deadline,
    )
}

#[test]
fn the_template_s_tests_pass_of_the_native_code_generator_and_of_the_interpreter() {
    for execution in [Execution::Native, Execution::Interpreter] {
        let ran = outcomes_of(&[("tests/hello.luau", TEMPLATE_TEST)], DEADLINE, execution);
        assert_eq!(ran.len(), 1, "{execution:?}: {ran:?}");
        assert_eq!(ran[0].file, "tests/hello.luau");
        assert_eq!(
            ran[0].name,
            "the_command_shows_its_notice_which_goes_by_itself"
        );
        assert_eq!(ran[0].failure, None, "{execution:?}");
    }
}

#[test]
fn a_failing_test_tells_its_line_and_why_each_test_of_a_host_of_its_own() {
    let tests = r#"--!strict
local test = {}

function test.a_assert_fails(host: TestHost)
    host.activate()
    assert(#host.commands() == 2, "two commands")
end

function test.b_call_fails(host: TestHost)
    host.activate()
    host.render({ nope = "x" } :: any)
end

function test.c_activates_anew(host: TestHost)
    assert(#host.commands() == 0, "a host of its own")
    host.activate()
    host.command("hello.say")
    assert(host.panels()[1] == "notice")
    local view = host.render({ panel = "notice" })
    assert(view and view.children and view.children[1].text == "Hello from your plugin!")
    -- Its writes, each of its request's name.
    local done = host.done()
    assert(#done > 0, "its writes")
    for _, request in done do
        assert(type(next(request)) == "string", "a request's name")
    end
    assert(#host.done() == 0, "taken once")
end

function test.d_loops(host: TestHost)
    while true do end
end

return test
"#;
    let ran = outcomes(&[("tests/many.luau", tests)], Duration::from_millis(300));
    let names: Vec<&str> = ran.iter().map(|outcome| outcome.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "a_assert_fails",
            "b_call_fails",
            "c_activates_anew",
            "d_loops"
        ]
    );
    assert_eq!(
        ran[0].failure,
        Some(Failure {
            line: Some(6),
            message: "two commands".to_owned()
        })
    );
    let call = ran[1].failure.as_ref().unwrap();
    assert_eq!(call.line, Some(11), "{call:?}");
    assert!(call.message.contains("nope"), "{call:?}");
    assert_eq!(ran[2].failure, None);
    let looped = ran[3].failure.as_ref().unwrap();
    assert!(looped.message.contains("past its deadline"), "{looped:?}");
}

#[test]
fn a_test_file_reads_the_plugin_s_modules_and_one_of_no_tests_fails_whole() {
    let util = "return { twice = function(n: number): number return n * 2 end }";
    // A module of its folders, which a test requires and is no test file.
    let tests = r#"local util = require("../src/util")
local four = require("./helpers/four")
return {
    doubles = function(host)
        assert(util.twice(2) == four)
    end,
}
"#;
    let mut sources = vec![
        ("src/init.luau".to_owned(), TEMPLATE_ENTRY.to_owned()),
        ("src/util.luau".to_owned(), util.to_owned()),
        ("tests/util.luau".to_owned(), tests.to_owned()),
        ("tests/helpers/four.luau".to_owned(), "return 4".to_owned()),
        ("tests/wrong.luau".to_owned(), "return 1".to_owned()),
        ("tests/broken.luau".to_owned(), "return {".to_owned()),
    ];
    sources.sort();
    let package = Package::new(sources);
    let ran = run(&Plugin {
        name: "acme/hello",
        capabilities: &[],
        uses: &[],
        slots: &[],
        package: &package,
        messages: &[],
        execution: Execution::Native,
    });
    let summary: Vec<(&str, &str, bool)> = ran
        .iter()
        .map(|outcome| {
            (
                outcome.file.as_str(),
                outcome.name.as_str(),
                outcome.failure.is_none(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            ("tests/broken.luau", "(file)", false),
            ("tests/util.luau", "doubles", true),
            ("tests/wrong.luau", "(file)", false),
        ]
    );
    let wrong = ran[2].failure.as_ref().unwrap();
    assert!(wrong.message.contains("not integer"), "{wrong:?}");
    assert_eq!(ran[0].failure.as_ref().unwrap().line, Some(1));
}

/// A plugin that keeps what it sees in its state: its command's runs, the
/// events that it hears, and the calls that its commands make.
const PROBE: &str = r#"--!strict
local Plugin: Plugin = {}
local seen: { string } = {}

local function note(cx: Cx, what: string)
    table.insert(seen, what)
    assert(cx.set_state(seen))
end

function Plugin.activate(cx: Cx)
    assert(cx.register_command({
        name = "probe.say",
        title = "Say",
        category = "view",
        params = { { name = "times", kind = "integer", default = 2 } },
    }))
    for _, name in { "probe.listen", "probe.bind", "probe.keys", "probe.render", "probe.require" } do
        assert(cx.register_command({ name = name, title = name, category = "view" }))
    end
end

function Plugin.on_command(cx: Cx, name: string, args: Args)
    if name == "probe.say" then
        note(cx, "say " .. tostring(args.times))
    elseif name == "probe.listen" then
        assert(cx.subscribe({ "pane-focused" }))
    elseif name == "probe.bind" then
        assert(cx.bind({ keys = "cmd+shift+k", command = "pane.clear" }))
    elseif name == "probe.keys" then
        -- A key typed into a pane, of its own panel that has the keyboard
        -- alone, not one that shows.
        local bound, why = cx.bind({ keys = "a", command = "probe.say" })
        assert(not bound and string.find(why :: string, "probe.focused", 1, true), why)
        local shows = cx.bind({ keys = "b", command = "probe.say", when = "probe.open" })
        assert(not shows)
        local interrupt = cx.bind({ keys = "ctrl+c", command = "probe.say", when = "pane.focused" })
        assert(not interrupt)
        assert(cx.bind({ keys = "up", command = "probe.say", when = "probe.focused" }))
    elseif name == "probe.render" then
        assert(cx.request_render({ status_bar = 1 }))
    elseif name == "probe.require" then
        local helper: any = require("../tests/helpers/four")
        note(cx, tostring(helper))
    end
end

function Plugin.on_event(cx: Cx, events: { Event })
    for _, event in events do
        note(cx, event.kind)
    end
end

return Plugin
"#;

/// The tests of the probe, which check what each of its calls does.
const PROBE_TESTS: &str = r#"--!strict
local test = {}

local function seen(host: TestHost): string
    local state: any = host.state()
    if type(state) ~= "table" then
        return ""
    end
    return table.concat(state, ",")
end

function test.an_event_is_heard_once_subscribed_to(host: TestHost)
    host.activate()
    host.events({ { kind = "pane-focused", pane = 1, tab = 1 } })
    assert(seen(host) == "", "unheard: " .. seen(host))
    host.command("probe.listen")
    host.events({ { kind = "pane-focused", pane = 1, tab = 1 } })
    assert(seen(host) == "pane-focused", "heard: " .. seen(host))
end

function test.a_command_s_arguments_are_checked_and_its_defaults_given(host: TestHost)
    host.activate()
    host.command("probe.say")
    host.command("probe.say", { times = 3 })
    assert(seen(host) == "say 2,say 3", seen(host))
    assert(not pcall(host.command, "probe.say", { times = "x" }))
    assert(not pcall(host.command, "probe.say", { loud = true }))
    assert(not pcall(host.command, "probe.nothing"))
    assert(not host.applies("probe.say", { times = "x" }))
    assert(host.applies("probe.say", {}))
    assert(seen(host) == "say 2,say 3", seen(host))
end

function test.a_binding_of_the_app_s_command_that_it_declares(host: TestHost)
    host.activate()
    host.command("probe.bind")
end

function test.a_typed_key_holds_within_its_own_panel_alone(host: TestHost)
    host.activate()
    host.command("probe.keys")
end

function test.a_view_of_a_slot_that_it_fills(host: TestHost)
    host.activate()
    host.command("probe.render")
end

function test.its_sources_require_no_test_file(host: TestHost)
    host.activate()
    assert(not pcall(host.command, "probe.require"))
end

return test
"#;

/// The outcomes of the probe's tests, of `uses` and `slots`, beside a
/// helper of its tests and a test file of no test.
fn probed(uses: &[String], slots: &[Slot]) -> Vec<(String, Option<String>)> {
    let package = Package::new([
        ("src/init.luau".to_owned(), PROBE.to_owned()),
        ("tests/probe.luau".to_owned(), PROBE_TESTS.to_owned()),
        ("tests/helpers/four.luau".to_owned(), "return 4".to_owned()),
        ("tests/empty.luau".to_owned(), "return {}".to_owned()),
    ]);
    run(&Plugin {
        name: "acme/probe",
        capabilities: &[],
        uses,
        slots,
        package: &package,
        messages: &[],
        execution: Execution::Native,
    })
    .into_iter()
    .map(|outcome| (outcome.name, outcome.failure.map(|failure| failure.message)))
    .collect()
}

#[test]
fn the_plugin_is_set_up_as_the_app_sets_it_up() {
    let ran = probed(&["pane.clear".to_owned()], &[Slot::StatusBar]);
    let failed: Vec<&(String, Option<String>)> = ran
        .iter()
        .filter(|(_, failure)| failure.is_some())
        .collect();
    // A file of no test fails, alone.
    assert_eq!(failed.len(), 1, "{ran:?}");
    assert_eq!(failed[0].0, "(file)");
    assert!(
        failed[0].1.as_deref().unwrap().contains("no test"),
        "{failed:?}"
    );
    assert_eq!(ran.len(), 7, "{ran:?}");
    // Of no `[uses]` nor slot, the binding and the view are refused.
    let ran = probed(&[], &[]);
    let failure = |name: &str| {
        ran.iter()
            .find(|(test, _)| test == name)
            .and_then(|(_, failure)| failure.clone())
    };
    assert!(
        failure("a_binding_of_the_app_s_command_that_it_declares")
            .is_some_and(|message| message.contains("pane.clear")),
        "{ran:?}"
    );
    assert!(
        failure("a_view_of_a_slot_that_it_fills").is_some(),
        "{ran:?}"
    );
    assert!(
        failure("an_event_is_heard_once_subscribed_to").is_none(),
        "{ran:?}"
    );
    assert!(
        failure("a_typed_key_holds_within_its_own_panel_alone").is_none(),
        "{ran:?}"
    );
}

#[test]
fn the_app_s_commands_read() {
    let names: Vec<&str> = registry()
        .iter()
        .map(|registered| registered.command.name.as_str())
        .collect();
    assert!(
        names.contains(&"pane.clear") && names.contains(&"window.new"),
        "{names:?}"
    );
    assert!(
        registry()
            .iter()
            .any(|registered| registered.plugin.as_deref() == Some("lokyr/core-actions"))
    );
}

#[test]
fn a_timer_s_event_posted_fails_as_the_host_gives_it_alone() {
    let ran = outcomes(
        &[(
            "tests/timer.luau",
            "return { posted = function(host) host.events({ { kind = \"timer\", id = 1 } }) end }",
        )],
        DEADLINE,
    );
    assert_eq!(ran.len(), 1, "{ran:?}");
    let failure = ran[0].failure.as_ref().expect("a failure");
    assert!(
        failure.message.contains("a timer's event is the host's"),
        "{failure:?}"
    );
}

#[test]
fn a_test_gives_the_pane_s_cells_and_reads_the_clipboard_s_image_the_saves_and_the_kept_images() {
    // A plugin that snaps the selection's cells, or the screen's, keeps the
    // image, copies its PNG and saves it.
    const ENTRY: &str = r#"
    local kept = nil
    return {
        activate = function(cx)
            assert(cx.register_command({ name = "snapper.go", title = "Go", category = "view" }))
        end,
        on_command = function(cx, name, args)
            local pane = assert(cx.focused_pane())
            local rows = cx.selection_cells(pane) or assert(cx.screen_cells(pane))
            local image = assert(cx.render_image({ rows = { rows[1] }, keep = true }))
            kept = image.id
            assert(cx.set_clipboard_image(image.png))
            assert(cx.save_file(nil, rows[1].text .. ".png", image.png))
        end,
        on_event = function(cx, events)
            for _, event in events do
                if event.kind == "saved" and event.path then
                    assert(cx.drop_image(kept))
                end
            end
        end,
    }
    "#;
    const TEST: &str = r#"
    return {
        snaps_the_screen_then_the_selection = function(host)
            host.activate()
            host.set_screen({ { text = "ls -la", runs = {} } })
            host.command("snapper.go")
            assert(host.clipboard_image():sub(2, 4) == "PNG")
            local saves = host.saves()
            assert(#saves == 1 and saves[1].name == "ls -la.png")
            assert(#host.kept_images() == 1)
            host.answer_save(saves[1].id, "/tmp/x.png")
            assert(host.saved_file("/tmp/x.png"):sub(2, 4) == "PNG")
            assert(#host.saves() == 0 and #host.kept_images() == 0)
            host.set_selection({ { text = "selected" } })
            host.command("snapper.go")
            assert(host.saves()[1].name == "selected.png")
            host.answer_save(host.saves()[1].id, nil)
            assert(host.saved_file("/tmp/y.png") == nil)
        end,
    }
    "#;
    let package = Package::new([
        ("src/init.luau".to_owned(), ENTRY.to_owned()),
        ("tests/snapper.luau".to_owned(), TEST.to_owned()),
    ]);
    let ran = run_within(
        &Plugin {
            name: "acme/snapper",
            capabilities: &[Capability::TerminalRead, Capability::ClipboardWrite],
            uses: &[],
            slots: &[],
            package: &package,
            messages: &[],
            execution: Execution::Native,
        },
        DEADLINE,
    );
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0].failure, None, "{ran:?}");
}

#[test]
fn a_test_reads_the_folders_choices_and_answers_them() {
    // A plugin whose command asks for a folder, and that keeps the one
    // chosen.
    const ENTRY: &str = r#"
    local chosen = nil
    return {
        activate = function(cx)
            assert(cx.register_command({ name = "picker.go", title = "Go", category = "view" }))
            assert(cx.register_command({ name = "picker.file", title = "File", category = "view" }))
            assert(cx.register_command({ name = "picker.tell", title = "Tell", category = "view" }))
        end,
        on_command = function(cx, name, args)
            if name == "picker.tell" then
                assert(chosen == "/tmp/work", tostring(chosen))
                return
            end
            if name == "picker.file" then
                assert(cx.choose_file(nil, "~/Pictures", { "png", "jpg" }))
                return
            end
            assert(cx.choose_folder(nil, "~/src"))
        end,
        on_event = function(cx, events)
            for _, event in events do
                if event.kind == "folder-chosen" or event.kind == "file-chosen" then
                    chosen = event.path
                end
            end
        end,
    }
    "#;
    const TEST: &str = r#"
    return {
        chooses_a_folder = function(host)
            host.activate()
            host.command("picker.go")
            local choices = host.folder_choices()
            assert(#choices == 1 and choices[1].start == "~/src")
            host.answer_folder(choices[1].id, "/tmp/work")
            assert(#host.folder_choices() == 0)
            host.command("picker.tell")
        end,
        chooses_a_file = function(host)
            host.activate()
            host.command("picker.file")
            local choices = host.file_choices()
            assert(#choices == 1 and choices[1].start == "~/Pictures")
            assert(table.concat(choices[1].extensions, " ") == "png jpg")
            host.answer_file(choices[1].id, "/tmp/work")
            assert(#host.file_choices() == 0)
            host.command("picker.tell")
        end,
    }
    "#;
    let package = Package::new([
        ("src/init.luau".to_owned(), ENTRY.to_owned()),
        ("tests/picker.luau".to_owned(), TEST.to_owned()),
    ]);
    let ran = run_within(
        &Plugin {
            name: "acme/picker",
            capabilities: &[],
            uses: &[],
            slots: &[],
            package: &package,
            messages: &[],
            execution: Execution::Native,
        },
        DEADLINE,
    );
    assert_eq!(ran.len(), 2, "{ran:?}");
    assert!(ran.iter().all(|test| test.failure.is_none()), "{ran:?}");
}

#[test]
fn a_test_reads_the_plugin_s_notices_of_their_levels_and_titles() {
    // A plugin that tells what its command did, then that it failed, of a
    // title of its own, a second later; a second notice within it refused.
    const ENTRY: &str = r#"
    return {
        activate = function(cx)
            assert(cx.register_command({ name = "teller.go", title = "Go", category = "view" }))
            assert(cx.register_command({ name = "teller.fail", title = "Fail", category = "view" }))
        end,
        on_command = function(cx, name, args)
            if name == "teller.fail" then
                assert(cx.notify("It failed", "error", "Teller"))
            else
                assert(cx.notify("Done"))
                local ok, message = cx.notify("Again")
                assert(ok == nil and message == "a plugin shows a notice a second at most")
            end
        end,
    }
    "#;
    const TEST: &str = r#"
    return {
        tells_then_fails = function(host)
            host.activate()
            host.command("teller.go")
            local notices = host.notices()
            assert(#notices == 1, "one notice")
            assert(notices[1].level == "info" and notices[1].title == "teller")
            assert(notices[1].text == "Done")
            host.advance(1000)
            host.command("teller.fail")
            local last = host.notices()[2]
            assert(last.level == "error" and last.title == "Teller" and last.text == "It failed")
        end,
    }
    "#;
    let package = Package::new([
        ("src/init.luau".to_owned(), ENTRY.to_owned()),
        ("tests/teller.luau".to_owned(), TEST.to_owned()),
    ]);
    let ran = run_within(
        &Plugin {
            name: "acme/teller",
            capabilities: &[],
            uses: &[],
            slots: &[],
            package: &package,
            messages: &[],
            execution: Execution::Native,
        },
        DEADLINE,
    );
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0].failure, None, "{ran:?}");
}

#[test]
fn a_test_opens_tabs_marks_them_and_reads_the_menu_items() {
    // A plugin that ticks its item as a tab runs a program, of the tabs'
    // marks that it reads at each of their changes.
    const ENTRY: &str = r#"
    local function busy(cx)
        for _, window in assert(cx.windows()) do
            for _, tab in assert(cx.tabs(window.id)) do
                if tab.running then
                    return true
                end
            end
        end
        return false
    end
    local function item(cx, ticked)
        assert(cx.add_menu_item({
            place = { bar = "view" }, command = "marker.go", title = "Busy",
            submenu = "Marker", ticked = ticked,
        }))
    end
    return {
        activate = function(cx)
            assert(cx.register_command({ name = "marker.go", title = "Go", category = "view" }))
            assert(cx.subscribe({ "tab-changed", "tab-created" }))
            item(cx, false)
        end,
        on_event = function(cx, events)
            item(cx, busy(cx))
        end,
    }
    "#;
    const TEST: &str = r#"
    return {
        a_running_tab_ticks_the_item = function(host)
            host.activate()
            assert(host.window() ~= nil and host.tab() ~= nil)
            local first = host.tab()
            local second = host.open_tab()
            assert(second ~= first)
            local items = host.menu_items()
            assert(#items == 1 and items[1].submenu == "Marker" and not items[1].ticked)
            host.set_tab_marks({ running = true }, second)
            assert(host.menu_items()[1].ticked, "a program runs")
            host.set_tab_marks({ running = true })
            host.set_tab_marks({ running = false }, second)
            assert(host.menu_items()[1].ticked, "the first tab's runs still")
            host.set_tab_marks({})
            assert(not host.menu_items()[1].ticked, "none runs")
        end,
    }
    "#;
    let package = Package::new([
        ("src/init.luau".to_owned(), ENTRY.to_owned()),
        ("tests/marker.luau".to_owned(), TEST.to_owned()),
    ]);
    let ran = run_within(
        &Plugin {
            name: "acme/marker",
            capabilities: &[Capability::ProcessRead],
            uses: &[],
            slots: &[],
            package: &package,
            messages: &[],
            execution: Execution::Native,
        },
        DEADLINE,
    );
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0].failure, None, "{ran:?}");
}

#[test]
fn a_test_gives_the_pane_its_commands_and_reads_a_block_s_rows() {
    // A plugin that reads the block of the command at a row, its rows'
    // cells, and copies their text.
    const ENTRY: &str = r#"
    return {
        activate = function(cx)
            assert(cx.register_command({ name = "rows.go", title = "Go", category = "view" }))
        end,
        on_command = function(cx, name, args)
            local pane = assert(cx.focused_pane())
            local command = assert(cx.command_at(pane, 1))
            local first, last = command.prompt[2], command["end"][2] - 1
            local rows = assert(cx.row_cells(pane, first, last - first + 1))
            local texts = {}
            for _, row in rows do
                table.insert(texts, row.text)
            end
            assert(cx.set_clipboard_text(table.concat(texts, "\n")))
        end,
    }
    "#;
    const TEST: &str = r#"
    return {
        reads_the_block_s_rows = function(host)
            host.activate()
            host.set_screen({
                { text = "$ ls", runs = {} },
                { text = "a.txt", runs = {} },
                { text = "$", runs = {} },
            })
            host.set_commands({
                { id = 1, prompt = { 0, 0 }, output = { 0, 1 }, ["end"] = { 0, 2 }, status = 0 },
            })
            host.command("rows.go")
            assert(host.clipboard() == "$ ls\na.txt", host.clipboard())
        end,
    }
    "#;
    let package = Package::new([
        ("src/init.luau".to_owned(), ENTRY.to_owned()),
        ("tests/rows.luau".to_owned(), TEST.to_owned()),
    ]);
    let ran = run_within(
        &Plugin {
            name: "acme/rows",
            capabilities: &[
                Capability::TerminalRead,
                Capability::HistoryRead,
                Capability::ClipboardWrite,
            ],
            uses: &[],
            slots: &[],
            package: &package,
            messages: &[],
            execution: Execution::Native,
        },
        DEADLINE,
    );
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0].failure, None, "{ran:?}");
}

#[test]
fn a_test_types_a_line_at_the_pane_s_prompt() {
    // A plugin that copies each line as it changes, and the same line as it
    // reads it.
    const ENTRY: &str = r#"
    return {
        activate = function(cx)
            assert(cx.subscribe({ "line-changed" }))
        end,
        on_event = function(cx, events)
            for _, event in events do
                if event.kind == "line-changed" then
                    local read = assert(cx.focused_pane())
                    local line = cx.typed_line(read)
                    local told = event.line
                    local text = "none"
                    if told and line then
                        assert(line.before == told.before)
                        text = `{told.before}|{told.after}|{told.below}|{told.host or "here"}`
                    end
                    assert(cx.set_clipboard_text(text))
                end
            end
        end,
    }
    "#;
    const TEST: &str = r#"
    return {
        hears_the_line = function(host)
            host.activate()
            host.set_typed_line({ before = "git ", after = "st", below = false })
            assert(host.clipboard() == "git |st|false|here", host.clipboard())
            host.set_typed_line({ before = "ls", after = "", below = true, host = "server" })
            assert(host.clipboard() == "ls||true|server", host.clipboard())
            host.set_typed_line(nil)
            assert(host.clipboard() == "none", host.clipboard())
        end,
    }
    "#;
    let package = Package::new([
        ("src/init.luau".to_owned(), ENTRY.to_owned()),
        ("tests/line.luau".to_owned(), TEST.to_owned()),
    ]);
    let ran = run_within(
        &Plugin {
            name: "acme/line",
            capabilities: &[Capability::TerminalRead, Capability::ClipboardWrite],
            uses: &[],
            slots: &[],
            package: &package,
            messages: &[],
            execution: Execution::Native,
        },
        DEADLINE,
    );
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0].failure, None, "{ran:?}");
}

#[test]
fn a_test_gives_the_pane_s_shell_its_past_commands() {
    // A plugin that copies the commands that go on after the line typed,
    // each marked as it ran in the folder of the prompt.
    const ENTRY: &str = r#"
    local asked = nil
    return {
        activate = function(cx)
            assert(cx.subscribe({ "line-changed", "past-commands" }))
        end,
        on_event = function(cx, events)
            for _, event in events do
                if event.kind == "line-changed" and event.line then
                    asked = assert(cx.past_commands(event.pane, event.line.before, 2))
                elseif event.kind == "past-commands" and event.id == asked then
                    local found = {}
                    for _, past in event.commands do
                        table.insert(found, if past.here then past.line .. "*" else past.line)
                    end
                    assert(cx.set_clipboard_text(table.concat(found, "|")))
                end
            end
        end,
    }
    "#;
    const TEST: &str = r#"
    return {
        finds_the_commands = function(host)
            host.activate()
            host.set_past_commands({
                { line = "git status", here = true, time = 1798000000 },
                { line = "ls", here = true },
                { line = "git st", here = false },
                { line = "git stash", here = false },
                { line = "git stripspace", here = false },
            })
            host.set_typed_line({ before = "git st", after = "", below = false })
            host.events({})
            assert(host.clipboard() == "git status*|git stash", host.clipboard())
        end,
    }
    "#;
    let package = Package::new([
        ("src/init.luau".to_owned(), ENTRY.to_owned()),
        ("tests/past.luau".to_owned(), TEST.to_owned()),
    ]);
    let ran = run_within(
        &Plugin {
            name: "acme/past",
            capabilities: &[
                Capability::TerminalRead,
                Capability::HistoryRead,
                Capability::ClipboardWrite,
            ],
            uses: &[],
            slots: &[],
            package: &package,
            messages: &[],
            execution: Execution::Native,
        },
        DEADLINE,
    );
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0].failure, None, "{ran:?}");
}

#[test]
fn a_test_gives_the_word_typed_its_completions() {
    // A plugin that copies what completes the word of each line typed.
    const ENTRY: &str = r#"
    return {
        activate = function(cx)
            assert(cx.subscribe({ "line-changed" }))
        end,
        on_event = function(cx, events)
            for _, event in events do
                if event.kind == "line-changed" and event.line then
                    local shell = if event.line.before == "git " then "now" else nil
                    assert(cx.completions(event.pane, 10, shell))
                elseif event.kind == "completions" then
                    local found = { event.line, tostring(event.command) }
                    for _, completion in event.completions do
                        local typed = string.rep("-", completion.erase) .. completion.insert
                        local does = completion.description or ""
                        table.insert(found, `{completion.kind} {completion.name} {typed}{does}`)
                    end
                    assert(cx.set_clipboard_text(table.concat(found, "|")))
                end
            end
        end,
    }
    "#;
    const TEST: &str = r#"
    return {
        completes_the_word = function(host)
            host.activate()
            host.set_completions({
                { kind = "folder", name = "Documents", erase = 2, insert = "Documents/" },
                { kind = "file", name = "do it", insert = "\\ it" },
            })
            host.set_typed_line({ before = "ls do", after = "", below = false })
            host.events({})
            local found = "ls do|false|folder Documents --Documents/|file do it \\ it"
            assert(host.clipboard() == found, host.clipboard())
            -- What the shell itself tells, where the plugin asks it.
            host.set_shell_completions({
                { kind = "argument", name = "add", insert = "add", description = ": a file" },
                { kind = "option", name = "-C", insert = "-C", goes_on = true },
            })
            host.set_typed_line({ before = "ls do", after = "x", below = false })
            host.events({})
            assert(host.clipboard() == found, host.clipboard())
            host.set_typed_line({ before = "git ", after = "", below = false })
            host.events({})
            found = "git |false|argument add add: a file|option -C -C"
            assert(host.clipboard() == found, host.clipboard())
        end,
    }
    "#;
    let package = Package::new([
        ("src/init.luau".to_owned(), ENTRY.to_owned()),
        ("tests/completes.luau".to_owned(), TEST.to_owned()),
    ]);
    let ran = run_within(
        &Plugin {
            name: "acme/completes",
            capabilities: &[
                Capability::TerminalRead,
                Capability::ProcessRead,
                Capability::PtyWrite,
                Capability::ClipboardWrite,
            ],
            uses: &[],
            slots: &[],
            package: &package,
            messages: &[],
            execution: Execution::Native,
        },
        DEADLINE,
    );
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0].failure, None, "{ran:?}");
}

#[test]
fn a_test_reads_a_temporary_file_and_gives_a_folder_its_branch() {
    // A plugin that writes the screen's text as a temporary file, and the
    // branch of the pane's folder.
    const ENTRY: &str = r#"
    return {
        activate = function(cx)
            assert(cx.register_command({ name = "files.go", title = "Go", category = "view" }))
        end,
        on_command = function(cx, name, args)
            local pane = assert(cx.focused_pane())
            local rows = assert(cx.screen_cells(pane))
            local path = assert(cx.temp_file("screen.txt", rows[1].text))
            local branch = cx.git_branch("/work/lokyr/src") or "none"
            assert(cx.set_clipboard_text(path .. " " .. branch))
        end,
    }
    "#;
    const TEST: &str = r#"
    return {
        writes_and_reads = function(host)
            host.activate()
            host.set_screen({ { text = "$ ls", runs = {} } })
            host.set_git_branch("/work/lokyr", "main")
            host.command("files.go")
            assert(host.temporary_file("screen.txt") == "$ ls", host.temporary_file("screen.txt"))
            assert(host.clipboard() == "/tmp/lokyr-temporary/files/screen.txt main", host.clipboard())
            host.set_git_branch("/work/lokyr", nil)
            host.command("files.go")
            assert(host.clipboard():sub(-5) == " none", host.clipboard())
            assert(host.temporary_file("other.txt") == nil)
        end,
    }
    "#;
    let package = Package::new([
        ("src/init.luau".to_owned(), ENTRY.to_owned()),
        ("tests/files.luau".to_owned(), TEST.to_owned()),
    ]);
    let ran = run_within(
        &Plugin {
            name: "acme/files",
            capabilities: &[
                Capability::TerminalRead,
                Capability::ProcessRead,
                Capability::ClipboardWrite,
            ],
            uses: &[],
            slots: &[],
            package: &package,
            messages: &[],
            execution: Execution::Native,
        },
        DEADLINE,
    );
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0].failure, None, "{ran:?}");
}

#[test]
fn a_test_tells_the_plugin_s_reads_and_cuts_its_reads_of_rows_short() {
    // A plugin that reads the pane's folder and its rows, and copies
    // whether the read of its rows went to its end.
    const ENTRY: &str = r#"
    return {
        activate = function(cx)
            assert(cx.register_command({ name = "reads.go", title = "Go", category = "view" }))
        end,
        on_command = function(cx, name, args)
            local pane = assert(cx.focused_pane())
            cx.working_directory(pane)
            assert(cx.read_lines(pane, 0, 1))
        end,
        on_event = function(cx, events)
            for _, event in events do
                if event.kind == "lines" then
                    assert(cx.set_clipboard_text(if event.complete then "whole" else "cut"))
                end
            end
        end,
    }
    "#;
    const TEST: &str = r#"
    return {
        reads = function(host)
            host.activate()
            host.reads()
            host.command("reads.go")
            local reads = host.reads()
            assert(#reads == 3, #reads)
            assert(reads[1] == "focused-pane" and reads[2].working_directory ~= nil)
            assert(reads[3].read_lines ~= nil)
            assert(#host.reads() == 0, "taken")
            host.events({})
            assert(host.clipboard() == "whole", host.clipboard())
            host.command("reads.go")
            host.cut_reads()
            host.events({})
            assert(host.clipboard() == "cut", host.clipboard())
        end,
    }
    "#;
    let package = Package::new([
        ("src/init.luau".to_owned(), ENTRY.to_owned()),
        ("tests/reads.luau".to_owned(), TEST.to_owned()),
    ]);
    let ran = run_within(
        &Plugin {
            name: "acme/reads",
            capabilities: &[
                Capability::TerminalRead,
                Capability::ProcessRead,
                Capability::ClipboardWrite,
            ],
            uses: &[],
            slots: &[],
            package: &package,
            messages: &[],
            execution: Execution::Native,
        },
        DEADLINE,
    );
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0].failure, None, "{ran:?}");
}

#[test]
fn a_luau_plugin_opens_a_popup_and_hears_its_close_of_its_status() {
    // A plugin that runs lazygit in a popup, and tells its status as it
    // closes.
    const ENTRY: &str = r#"
    return {
        activate = function(cx)
            assert(cx.register_command({ name = "popper.git", title = "Git", category = "view" }))
        end,
        on_command = function(cx, name, args)
            assert(cx.open_popup(nil, "lazygit", "~", 0.9, nil))
        end,
        on_event = function(cx, events)
            for _, event in events do
                if event.kind == "popup-closed" then
                    assert(cx.notify("lazygit ended: " .. tostring(event.status)))
                end
            end
        end,
    }
    "#;
    const TEST: &str = r#"
    return {
        runs_lazygit_in_a_popup = function(host)
            host.activate()
            host.command("popper.git")
            local popups = host.popups()
            assert(#popups == 1)
            local popup = popups[1]
            assert(popup.command == "lazygit" and popup.folder == "~")
            assert(popup.width == 0.9 and popup.height == 0.7 and popup.tab == host.tab())
            host.close_popup(popup.pane, 130)
            assert(#host.popups() == 0)
            local notices = host.notices()
            assert(#notices == 1 and notices[1].text == "lazygit ended: 130", notices[1].text)
        end,
    }
    "#;
    let package = Package::new([
        ("src/init.luau".to_owned(), ENTRY.to_owned()),
        ("tests/popper.luau".to_owned(), TEST.to_owned()),
    ]);
    let ran = run_within(
        &Plugin {
            name: "acme/popper",
            capabilities: &[Capability::WorkspaceWrite, Capability::PtyWrite],
            uses: &[],
            slots: &[],
            package: &package,
            messages: &[],
            execution: Execution::Native,
        },
        DEADLINE,
    );
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0].failure, None, "{ran:?}");
}
