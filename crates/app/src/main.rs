//! The Lokyr terminal emulator.
//!
//! Wires the kernel to the platform backends of the target OS and to the
//! built-in plugins.

#![forbid(unsafe_code)]

#[cfg(target_os = "macos")]
mod mac;

use std::path::PathBuf;
use std::process::ExitCode;
#[cfg(target_os = "macos")]
use std::sync::atomic::Ordering;

use lokyr_kernel::config::{self, Config};
use lokyr_kernel::l10n::{Arg, Texts};
use lokyr_text_core::catalog::{self, Filter};

/// Lokyr's version: the crate's, with the date of the commit that it was
/// built from, as `0.2.0-20261101`.
const VERSION: &str = env!("LOKYR_VERSION");

/// How the app is started, which a wrong command line tells.
const USAGE: &str = "\
Usage: lokyr [--version | --api-version]
       lokyr --bench startup
       lokyr --bench latency [--keys <n>] [--flood]
       lokyr --bench output [--window <width>x<height>] -- <program> [args]
       lokyr +show-config [--default] [--docs]
       lokyr +validate-config [path]
       lokyr +list-fonts [--monospace] [--styles] [--family <name>]
       lokyr +ssh-term -- <ssh's arguments>
       lokyr +ssh-install [--ask] [--remove] [--ssh <program>] -- <ssh's arguments>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] => run(Bench::None),
        // From the process's start to the first frame on the display, as
        // JSON, and quits.
        ["--bench", "startup"] => run(Bench::Startup),
        // Each frame's time on the CPU as a program's output draws, as JSON,
        // as the program ends.
        ["--bench", "output", rest @ ..] => match output_options(rest) {
            Some((size, program)) => run(Bench::Output { size, program }),
            None => {
                eprintln!("{USAGE}");
                ExitCode::FAILURE
            }
        },
        // From each key to the frame that shows it, as JSON, as it quits.
        ["--bench", "latency", options @ ..] => match latency_options(options) {
            Some((keys, flood)) => run(Bench::Latency { keys, flood }),
            None => {
                eprintln!("{USAGE}");
                ExitCode::FAILURE
            }
        },
        ["--version" | "-V"] => {
            println!("lokyr {VERSION}");
            ExitCode::SUCCESS
        }
        // The plugin API's version, which Sleip resolves the plugins
        // against.
        ["--api-version"] => {
            println!("{}", lokyr_kernel::plugins::API_VERSION);
            ExitCode::SUCCESS
        }
        ["+show-config", flags @ ..] => show_config(flags),
        ["+validate-config"] => validate_config(None),
        ["+validate-config", path] if !path.starts_with('-') => {
            validate_config(Some(PathBuf::from(path)))
        }
        ["+list-fonts", options @ ..] => match list_fonts_options(options) {
            Some((filter, styles)) => list_fonts(&filter, styles),
            None => {
                eprintln!("{USAGE}");
                ExitCode::FAILURE
            }
        },
        // The `TERM` of an ssh session of the shells' `ssh`.
        ["+ssh-term", "--", ssh @ ..] => ssh_term(ssh),
        // The terminal's entry installed on the host of an ssh session, or
        // removed from it.
        ["+ssh-install", options @ ..] => match ssh_install_options(options) {
            Some(options) if options.removes => {
                ssh_remove(options.program, options.asks, options.ssh)
            }
            Some(options) => ssh_install(options.program, options.asks, options.ssh),
            None => {
                eprintln!("{USAGE}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

/// The config, read anew, or the defaults where it does not read.
fn read_config() -> Config {
    config::path()
        .filter(|path| path.exists())
        .and_then(|path| Config::read(&path).ok())
        .unwrap_or_default()
}

/// The texts of the command line's own lines: in the language that
/// `config` names, or of the environment's locale, the first that is set
/// of `LC_ALL`, `LC_MESSAGES` and `LANG`, where the app has it; in English
/// otherwise.
fn texts(config: &Config) -> Texts {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .find_map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()));
    lokyr_app_core::command_line_texts(&config.app.language, locale.as_slice())
}

/// `text` as a terminal's line shows it, of no control character.
fn printable(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// Prints the `TERM` of the ssh session of `args`, which the shells' `ssh`
/// runs it of: the shell's own toward a host that holds the terminal's
/// entry, as the state's folder remembers, or one that every host knows,
/// as the config's `[terminal]` says, read anew, of the defaults where it
/// does not read. It connects to no host. A host that lacks the entry, and
/// that nothing was known of, is kept for the app by the session's
/// terminal, which tells it in a notice of the item that installs it, once:
/// the state's folder remembers that it was as the notice shows.
fn ssh_term(args: &[&str]) -> ExitCode {
    use lokyr_kernel::ssh;
    let term = std::env::var("TERM").unwrap_or_default();
    let config = read_config();
    let args: Vec<String> = args.iter().map(ToString::to_string).collect();
    let state = lokyr_kernel::state::directory();
    let hosts = state.as_ref().map(|folder| folder.join(ssh::HOSTS_FILE));
    let (term, new) = ssh::term(&args, &term, &config.terminal, hosts.as_deref());
    // A host that lacks the entry: kept for the app by the session's
    // terminal, of its key, which it tells in a notice as it finds the
    // session's ssh in that terminal's pane; nothing on the terminal.
    if let Some(key) = new
        && let (Some(state), Some(device), Some(destination)) =
            (&state, error_terminal(), ssh::destination(&args))
    {
        // One that cannot be written is told at the host's next session.
        let _ = ssh::tell(
            &state.join(ssh::TOLD_FOLDER),
            device,
            &destination.host,
            &key,
        );
    }
    println!("{term}");
    ExitCode::SUCCESS
}

/// The number of the device of the terminal that the error output is, as
/// `stat` tells its `st_rdev`: the session's, as the shell's `ssh` takes
/// the standard output alone of what it asks. None of an output of another
/// kind.
fn error_terminal() -> Option<u64> {
    use std::io::IsTerminal;
    use std::os::fd::AsFd;
    use std::os::unix::fs::MetadataExt;
    let error = std::io::stderr();
    if !error.is_terminal() {
        return None;
    }
    let file = std::fs::File::from(error.as_fd().try_clone_to_owned().ok()?);
    file.metadata().ok().map(|metadata| metadata.rdev())
}

/// What `lokyr +ssh-install` takes before ssh's arguments.
struct InstallOptions<'a> {
    /// The ssh that `--ssh` names.
    program: Option<&'a str>,
    /// Whether `--ask` asks first.
    asks: bool,
    /// Whether `--remove` removes the integration rather than installs it.
    removes: bool,
    /// ssh's own arguments, past `--`.
    ssh: &'a [&'a str],
}

/// What `lokyr +ssh-install` takes of `words`; none of any other word
/// before ssh's arguments, nor without `--`.
fn ssh_install_options<'a>(words: &'a [&'a str]) -> Option<InstallOptions<'a>> {
    let (mut program, mut asks, mut removes) = (None, false, false);
    let mut rest = words;
    loop {
        match rest {
            ["--", ssh @ ..] => {
                return Some(InstallOptions {
                    program,
                    asks,
                    removes,
                    ssh,
                });
            }
            ["--ask", after @ ..] => {
                asks = true;
                rest = after;
            }
            ["--remove", after @ ..] => {
                removes = true;
                rest = after;
            }
            ["--ssh", named, after @ ..] => {
                program = Some(*named);
                rest = after;
            }
            _ => return None,
        }
    }
}

/// The ssh of an install or a removal, of the session of `args`: the
/// program that `program` names, a file, or the one that the system finds,
/// and the session's own arguments, of no terminal nor forwarding asked,
/// which it shows and runs; none of what is no program, nor a session of a
/// host, told.
fn host_ssh<'a>(
    texts: &Texts,
    program: Option<&'a str>,
    args: &[&str],
) -> Option<(&'a std::path::Path, Vec<String>)> {
    use lokyr_kernel::ssh;
    if let Some(named) = program.filter(|named| !std::path::Path::new(named).is_file()) {
        let named = printable(named);
        let line = texts.text_with("ssh-install-no-program", &[("program", Arg::Text(&named))]);
        eprintln!("{line}");
        return None;
    }
    let program = std::path::Path::new(program.unwrap_or(ssh::SSH));
    let args: Vec<String> = args.iter().map(ToString::to_string).collect();
    if ssh::session(&args).is_none() {
        eprintln!("{}", texts.text("ssh-install-no-session"));
        return None;
    }
    Some((program, ssh::for_install(&args)))
}

/// Installs the terminal's terminfo entry and the shells' integration on
/// the host of the ssh session of `args`, over a connection of its own,
/// where ssh asks what a session's would: the host told first, how it
/// ended after, of the entry, of the shells' files and of each startup
/// file, and the host remembered in the state's folder; a host remembered
/// as up to date is told so, of no connection. The ssh is `program`, a file, the one that a
/// session runs, or the one that the system finds. The session's options
/// that ask for a terminal or a forward are left out of what it shows and
/// runs.
///
/// Where it `asks`, as the app's own pane does of the session that it
/// found in a pane, it first shows the command whole and waits: nothing
/// runs, ssh's config unread, before Return; another key that ends it, or
/// the input's end, runs nothing at all. Then it tells what comes next,
/// and waits for a key once more, so that a pane that closes at its end
/// keeps it in view.
///
/// It exits of 0 of a host that holds the entry and took the shells'
/// integration whole, and of an install that was not confirmed; 1 of a
/// host that took either in part or not at all, ssh's own 255 of no
/// connection, and 2 of what is no session of a host, no program, or a
/// command too long to show.
fn ssh_install(program: Option<&str>, asks: bool, args: &[&str]) -> ExitCode {
    use lokyr_kernel::ssh::{self, Install, Next};
    let config = read_config();
    let texts = texts(&config);
    let told = |id: &str, name: &str, value: &str| texts.text_with(id, &[(name, Arg::Text(value))]);
    let Some((program, args)) = host_ssh(&texts, program, args) else {
        return ExitCode::from(2);
    };
    if asks {
        match confirmed(&texts, &config.terminal, &INSTALL_ASKED, program, &args) {
            Some(true) => {}
            Some(false) => return ExitCode::SUCCESS,
            None => return ExitCode::from(2),
        }
    }
    let Some(target) = ssh::target(program, &args) else {
        eprintln!("{}", texts.text("ssh-install-no-session"));
        return ExitCode::from(2);
    };
    let key = target.key();
    let host = printable(&key);
    println!("{}", told("ssh-install-installing", "host", &host));
    let folder = lokyr_kernel::state::directory();
    let hosts = folder.map(|folder| folder.join(ssh::HOSTS_FILE));
    let end = ssh::install(program, &args, &key, hosts.as_deref());
    match end.entry {
        Install::UpToDate => {
            println!("{}", told("ssh-install-up-to-date", "host", &host));
            if let Some(hosts) = &hosts {
                let path = hosts.display().to_string();
                println!("{}", told("ssh-install-again", "path", &path));
            }
        }
        Install::Installed => println!("{}", told("ssh-install-installed", "host", &host)),
        Install::ThereAlready => {
            println!("{}", told("ssh-install-there-already", "host", &host));
        }
        Install::Failed if end.shells.is_none() => {
            eprintln!("{}", told("ssh-install-not-run", "host", &host));
        }
        Install::Failed => eprintln!("{}", told("ssh-install-failed", "host", &host)),
        Install::NoConnection => {
            eprintln!("{}", told("ssh-install-no-connection", "host", &host));
            if asks {
                // The app's pane runs of the environment of the login
                // files, which may lack what the session's shell set.
                eprintln!("{}", texts.text("ssh-install-from-shell"));
            }
        }
    }
    let loads = end.shells.as_ref().is_some_and(|shells| {
        tell_shells(&texts, shells);
        shells
            .startups
            .iter()
            .any(|startup| startup.sourcing.loads())
    });
    if asks && end.entry.holds_entry() {
        // What the config gives the sessions to come, and the name that
        // the entry answers to, which a session that is open takes by hand.
        let term = config.terminal.term.as_str();
        let (next, sessions, own) = match ssh::next(&args, &config.terminal, &target) {
            Next::Own => ("ssh-install-next", term, term),
            Next::Ignored => (
                "ssh-install-next-ignored",
                ssh::FALLBACK_TERM,
                ssh::OWN_TERMS[0],
            ),
            Next::OtherTerm => ("ssh-install-next-term", term, ssh::OWN_TERMS[0]),
        };
        println!("\n{}\n", told(next, "term", sessions));
        println!("  export TERM={own}\n");
    }
    if asks && loads {
        // A session that is open loads the integration as its shell starts
        // again.
        println!("{}\n", texts.text("ssh-install-shells-open"));
        println!("  exec \"$SHELL\" -l\n");
    }
    if asks && end.status() == 0 {
        // The keys from here on, so that what was typed while ssh ran
        // closes nothing; a failure's pane keeps its screen until a key of
        // its own.
        let mut keys = lokyr_pty::Keys::of_input();
        println!("{}", texts.text("ssh-install-close"));
        let _ = keys.next();
    }
    ExitCode::from(end.status())
}

/// Removes the terminal's terminfo entry and the shells' integration from
/// the host of the ssh session of `args`, as [`ssh_install`] installs
/// them, over a connection of its own: the host told first, how it ended
/// after, of the entry, of the shells' files and of each startup file,
/// and what the host holds after it remembered in the state's folder. The
/// host is asked whatever the state's folder remembers of it, as it may
/// hold an install of another Mac's.
///
/// Where it `asks`, it first shows the command whole and waits, as an
/// install does; then it tells what a session that is open does to forget
/// what it had, and waits for a key once more.
///
/// It exits of 0 of a host that holds nothing of the integration after it,
/// and of a removal that was not confirmed; 1 of one that still holds a
/// part, or whose removal did not run to its end, ssh's own 255 of no
/// connection, and 2 of what is no session of a host, no program, or a
/// command too long to show.
fn ssh_remove(program: Option<&str>, asks: bool, args: &[&str]) -> ExitCode {
    use lokyr_kernel::ssh::{self, Removal, Removed, Unload};
    let config = read_config();
    let texts = texts(&config);
    let told = |id: &str, name: &str, value: &str| texts.text_with(id, &[(name, Arg::Text(value))]);
    let Some((program, args)) = host_ssh(&texts, program, args) else {
        return ExitCode::from(2);
    };
    if asks {
        match confirmed(&texts, &config.terminal, &REMOVE_ASKED, program, &args) {
            Some(true) => {}
            Some(false) => return ExitCode::SUCCESS,
            None => return ExitCode::from(2),
        }
    }
    let Some(target) = ssh::target(program, &args) else {
        eprintln!("{}", texts.text("ssh-install-no-session"));
        return ExitCode::from(2);
    };
    let key = target.key();
    let host = printable(&key);
    println!("{}", told("ssh-remove-removing", "host", &host));
    let hosts = lokyr_kernel::state::directory().map(|folder| folder.join(ssh::HOSTS_FILE));
    let end = ssh::remove(program, &args, &key, hosts.as_deref());
    match &end {
        Removed::Ran(taken) if taken.nothing() => {
            println!("{}", told("ssh-remove-nothing", "host", &host));
        }
        Removed::Ran(taken) => {
            if taken.whole() {
                println!("{}", told("ssh-remove-removed", "host", &host));
            } else {
                eprintln!("{}", told("ssh-remove-part", "host", &host));
            }
            tell_taken(&texts, taken);
        }
        Removed::Failed => eprintln!("{}", told("ssh-remove-not-run", "host", &host)),
        Removed::NoConnection => {
            eprintln!("{}", told("ssh-remove-no-connection", "host", &host));
            if asks {
                // The app's pane runs of the environment of the login
                // files, which may lack what the session's shell set.
                eprintln!("{}", texts.text("ssh-remove-from-shell"));
            }
        }
    }
    if let (true, Removed::Ran(taken)) = (asks, &end) {
        // What a session that is open does: a `TERM` that the host knows,
        // and its shell started again, of no integration.
        if taken.entry == Removal::Removed {
            println!("\n{}\n", texts.text("ssh-remove-next"));
            println!("  export TERM={}\n", ssh::FALLBACK_TERM);
        }
        if taken
            .startups
            .iter()
            .any(|startup| startup.end == Unload::Removed)
        {
            println!("{}\n", texts.text("ssh-remove-shells-open"));
            println!("  exec \"$SHELL\" -l\n");
        }
    }
    if asks && end.status() == 0 {
        // The keys from here on, so that what was typed while ssh ran
        // closes nothing; a failure's pane keeps its screen until a key of
        // its own.
        let mut keys = lokyr_pty::Keys::of_input();
        println!("{}", texts.text("ssh-install-close"));
        let _ = keys.next();
    }
    ExitCode::from(end.status())
}

/// Tells what a removal took away of a host, `taken`, which held a part of
/// the integration: the entry, the shells' files, each startup file's line
/// and fish's file, what stays on the error output. What the host told of
/// its paths is shown as a word that draws nothing but itself.
fn tell_taken(texts: &Texts, taken: &lokyr_kernel::ssh::Taken) {
    use lokyr_kernel::ssh::{self, Removal, Shell, Unload};
    let shown = |path: &str| ssh::shown(std::path::Path::new(path), &[]);
    match taken.entry {
        Removal::Removed => println!("{}", texts.text("ssh-remove-entry-removed")),
        Removal::Failed => eprintln!("{}", texts.text("ssh-remove-entry-kept")),
        Removal::Absent => {}
    }
    let folder = taken.folder.as_deref().map(shown);
    match (taken.files, folder) {
        (Removal::Absent, _) => {}
        (Removal::Removed, Some(folder)) => {
            let folder = Arg::Text(&folder);
            println!(
                "{}",
                texts.text_with("ssh-remove-files-removed", &[("folder", folder)])
            );
        }
        (_, Some(folder)) => {
            let folder = Arg::Text(&folder);
            eprintln!(
                "{}",
                texts.text_with("ssh-remove-files-failed", &[("folder", folder)])
            );
        }
        (_, None) => eprintln!("{}", texts.text("ssh-remove-files-unnamed")),
    }
    for startup in &taken.startups {
        let fish = startup.shell == Shell::Fish;
        let shell = Arg::Text(startup.shell.name());
        let Some(file) = startup.file.as_deref().map(shown) else {
            let id = if fish {
                "ssh-remove-fish-unnamed"
            } else {
                "ssh-remove-shell-unnamed"
            };
            eprintln!("{}", texts.text_with(id, &[("shell", shell)]));
            continue;
        };
        let id = match (startup.end, fish) {
            (Unload::Removed, true) => "ssh-remove-fish-removed",
            (Unload::Removed, false) => "ssh-remove-shell-removed",
            (_, true) => "ssh-remove-fish-failed",
            (Unload::Kept, false) => "ssh-remove-shell-unwritable",
            (Unload::Cut, false) => "ssh-remove-shell-cut",
        };
        let line = texts.text_with(id, &[("shell", shell), ("file", Arg::Text(&file))]);
        if startup.end == Unload::Removed {
            println!("{line}");
        } else {
            eprintln!("{line}");
        }
    }
}

/// Tells what an install did of the shells' integration on a host,
/// `shells`: its files that could not be written, each startup file of the
/// shells that the host has and fish's own file, a failure on the error
/// output; and a host of no shell to load it. What the host told of its paths is shown as a
/// word that draws nothing but itself.
fn tell_shells(texts: &Texts, shells: &lokyr_kernel::ssh::Shells) {
    use lokyr_kernel::ssh::{self, Shell, Sourcing};
    let shown = |path: &str| ssh::shown(std::path::Path::new(path), &[]);
    if !shells.written {
        let line = match &shells.folder {
            Some(folder) => {
                let folder = shown(folder);
                texts.text_with(
                    "ssh-install-files-failed",
                    &[("folder", Arg::Text(&folder))],
                )
            }
            None => texts.text("ssh-install-files-unnamed"),
        };
        eprintln!("{line}");
    }
    for startup in &shells.startups {
        let shell = Arg::Text(startup.shell.name());
        let Some(file) = startup.file.as_deref().map(shown) else {
            eprintln!(
                "{}",
                texts.text_with("ssh-install-shell-unnamed", &[("shell", shell)])
            );
            continue;
        };
        let id = match startup.sourcing {
            Sourcing::Added | Sourcing::Already if startup.shell == Shell::Fish => {
                "ssh-install-fish-added"
            }
            Sourcing::Added => "ssh-install-shell-added",
            Sourcing::Already => "ssh-install-shell-already",
            Sourcing::Updated => "ssh-install-shell-updated",
            Sourcing::Unwritable => "ssh-install-shell-unwritable",
            Sourcing::Theirs => "ssh-install-fish-theirs",
        };
        let line = texts.text_with(id, &[("shell", shell), ("file", Arg::Text(&file))]);
        if !startup.sourcing.loads() {
            eprintln!("{line}");
        } else {
            println!("{line}");
        }
    }
    if Shell::ALL.iter().all(|shell| shells.absent.contains(shell)) {
        println!("{}", texts.text("ssh-install-no-shell"));
    }
}

/// The texts that ask before an install or a removal, by their ids: the
/// question, what it does, and why it asks nothing, of a command too long
/// for any terminal or for this one.
struct Asked {
    ask: &'static str,
    detail: &'static str,
    too_long: &'static str,
    no_room: &'static str,
}

/// What asks before an install.
const INSTALL_ASKED: Asked = Asked {
    ask: "ssh-install-ask",
    detail: "ssh-install-ask-detail",
    too_long: "ssh-install-too-long",
    no_room: "ssh-install-no-room",
};

/// What asks before a removal.
const REMOVE_ASKED: Asked = Asked {
    ask: "ssh-remove-ask",
    detail: "ssh-remove-ask-detail",
    too_long: "ssh-remove-too-long",
    no_room: "ssh-remove-no-room",
};

/// Shows the command of the install, or the removal, of the ssh at
/// `program` and the session's `args`, with the folder that it runs in, of
/// the texts of `ids`, and waits for a key of the standard input:
/// whether Return confirmed it, rather than Escape, an interrupt or the
/// input's end. It runs nothing.
///
/// What it shows, it shows whole: it first measures it in the columns and
/// rows of the output's terminal, of the widths of `terminal`, and tells
/// what does not fit, or what is too long for any, or an output that is no
/// terminal or tells no size, in place of asking, none of it confirmed. A
/// Return in a terminal of another size than it showed in, as a pane that
/// took its place since, confirms nothing either: it shows again, and
/// waits again.
fn confirmed(
    texts: &Texts,
    terminal: &config::TerminalConfig,
    ids: &Asked,
    program: &std::path::Path,
    args: &[String],
) -> Option<bool> {
    use std::io::Write as _;

    use lokyr_kernel::ssh;
    let command = ssh::shown(program, args);
    let length = command.chars().count();
    if length > ssh::MOST_SHOWN {
        let length = i64::try_from(length).unwrap_or(i64::MAX);
        eprintln!(
            "{}",
            texts.text_with(ids.too_long, &[("length", Arg::Number(length))])
        );
        return None;
    }
    let mut asked = format!("{}\n\n  {command}\n", texts.text(ids.ask));
    if let Ok(folder) = std::env::current_dir() {
        let folder = ssh::shown(&folder, &[]);
        let line = texts.text_with("ssh-install-ask-folder", &[("folder", Arg::Text(&folder))]);
        asked.push_str(&format!("  {line}\n"));
    }
    asked.push_str(&format!(
        "\n{}\n\n{}\n",
        texts.text(ids.detail),
        texts.text("ssh-install-ask-keys")
    ));
    loop {
        let Some(size) = lokyr_pty::output_size() else {
            eprintln!("{}", texts.text("ssh-install-no-terminal"));
            return None;
        };
        let (columns, rows) = size;
        if ssh::rows(&asked, columns, terminal.widths()) > usize::from(rows) {
            let room = [
                ("columns", Arg::Number(i64::from(columns))),
                ("rows", Arg::Number(i64::from(rows))),
            ];
            eprintln!("{}", texts.text_with(ids.no_room, &room));
            return None;
        }
        // The keys from here on: one typed before the command shows, as
        // before this pane opened, confirms nothing.
        let mut keys = lokyr_pty::Keys::of_input();
        print!("{asked}");
        let _ = std::io::stdout().flush();
        let confirmed = keys.find_map(|key| match key {
            b'\r' | b'\n' => Some(true),
            // Escape, an interrupt and the input's end, as their keys give them.
            0x1b | 0x03 | 0x04 => Some(false),
            _ => None,
        });
        if confirmed == Some(true) && lokyr_pty::output_size() != Some(size) {
            // What it showed may have left the view with the size.
            println!();
            continue;
        }
        // An input that ends of no key confirms nothing.
        return Some(confirmed.unwrap_or(false));
    }
}

/// What the app measures of itself, and then quits.
enum Bench {
    /// Nothing: it runs as it does.
    None,
    /// Its startup, to its first frame.
    Startup,
    /// Its keys' latency: of `keys` that it types itself, or, with none,
    /// of the user's, until they quit; with `flood`, beside a window that
    /// floods its output.
    Latency { keys: usize, flood: bool },
    /// Its frames' time as `program`'s output draws, in a window of `size`
    /// points, or of the config's columns and rows without it.
    Output {
        size: Option<Points>,
        program: Vec<String>,
    },
}

/// A window's size, in points.
type Points = (f64, f64);

/// The output's bench's options, `[--window <width>x<height>] -- <program>
/// [args]`.
fn output_options(options: &[&str]) -> Option<(Option<Points>, Vec<String>)> {
    let (mut size, mut rest) = (None, options);
    if let ["--window", window, others @ ..] = rest {
        let (width, height) = window.split_once('x')?;
        size = Some((width.parse().ok()?, height.parse().ok()?));
        rest = others;
    }
    match rest {
        ["--", program @ ..] if !program.is_empty() => {
            Some((size, program.iter().map(ToString::to_string).collect()))
        }
        _ => None,
    }
}

/// The latency's bench's options, `--keys <n>` and `--flood`.
fn latency_options(options: &[&str]) -> Option<(usize, bool)> {
    let (mut keys, mut flood) = (0, false);
    let mut options = options.iter();
    while let Some(option) = options.next() {
        match *option {
            "--keys" => keys = options.next()?.parse().ok()?,
            "--flood" => flood = true,
            _ => return None,
        }
    }
    Some((keys, flood))
}

/// Prints every key of the config, with its value: the config file's, or
/// the defaults' with `--default`; with `--docs`, after the text of each.
fn show_config(flags: &[&str]) -> ExitCode {
    let (mut defaults, mut docs) = (false, false);
    for flag in flags {
        match *flag {
            "--default" => defaults = true,
            "--docs" => docs = true,
            _ => {
                eprintln!("{USAGE}");
                return ExitCode::FAILURE;
            }
        }
    }
    let config = if defaults {
        Config::default()
    } else {
        let Some(path) = config::path() else {
            eprintln!("lokyr: no home directory, and so no config file: the defaults apply");
            return ExitCode::FAILURE;
        };
        match Config::read(&path) {
            Ok(config) => config,
            Err(error) => {
                eprintln!("lokyr: {error}");
                return ExitCode::FAILURE;
            }
        }
    };
    print!("{}", config.written(docs));
    ExitCode::SUCCESS
}

/// Checks the config file at `path`, or the app's own without one: the
/// exit code tells whether the app takes it, and the error, with its
/// place in the file, what is wrong. A file that the app's own path does
/// not find is no error, as the defaults then apply; one that `path` names
/// must be there.
fn validate_config(path: Option<PathBuf>) -> ExitCode {
    let path = match path {
        Some(path) if !path.exists() => {
            eprintln!("lokyr: {}: there is no such file", path.display());
            return ExitCode::FAILURE;
        }
        Some(path) => path,
        None => match config::path() {
            Some(path) if !path.exists() => {
                println!("{}: no file, and so the defaults", path.display());
                return ExitCode::SUCCESS;
            }
            Some(path) => path,
            None => {
                eprintln!("lokyr: no home directory, and so no config file");
                return ExitCode::FAILURE;
            }
        },
    };
    let checked = Config::read(&path)
        .map_err(|error| error.to_string())
        .and_then(|config| check(&config).map_err(|error| format!("{}: {error}", path.display())));
    match checked {
        Ok(()) => {
            println!("{}: valid", path.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("lokyr: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The list of fonts' options, `--monospace`, `--styles` and `--family
/// <name>`: the families that it keeps, and whether it shows their styles,
/// as it does of a family named.
fn list_fonts_options<'a>(options: &[&'a str]) -> Option<(Filter<'a>, bool)> {
    let (mut filter, mut styles) = (Filter::default(), false);
    let mut options = options.iter();
    while let Some(option) = options.next() {
        match *option {
            "--monospace" => filter.monospaced = true,
            "--styles" => styles = true,
            "--family" => filter.family = Some(options.next()?),
            _ => return None,
        }
    }
    Some((filter, styles || filter.family.is_some()))
}

/// Prints the families of fonts that the system has, by the names that the
/// config's `family` takes, those that `filter` keeps, the config's marked;
/// with `styles`, each with its styles, by the names that `style` takes.
fn list_fonts(filter: &Filter<'_>, styles: bool) -> ExitCode {
    // A config that does not read leaves its family unmarked.
    let configured =
        config::path()
            .filter(|path| path.exists())
            .and_then(|path| match Config::read(&path) {
                Ok(config) => config.font.family.map(|name| name.as_str().to_owned()),
                Err(error) => {
                    eprintln!("lokyr: {error}; the list does not mark the config's family");
                    None
                }
            });
    let Some(families) = fonts(configured.as_deref(), filter) else {
        eprintln!("lokyr: this platform has no font backend yet");
        return ExitCode::FAILURE;
    };
    if let Some(family) = filter.family
        && families.is_empty()
    {
        let kind = if filter.monospaced {
            "monospaced family"
        } else {
            "family"
        };
        eprintln!(
            "lokyr: no {kind} `{family}` is installed; `lokyr +list-fonts` lists those that are"
        );
        return ExitCode::FAILURE;
    }
    match catalog::write(&families, styles, &mut std::io::stdout().lock()) {
        // A reader that stops early, as `head` does, ends the list.
        Err(error) if error.kind() != std::io::ErrorKind::BrokenPipe => {
            eprintln!("lokyr: the list does not write, {error}");
            ExitCode::FAILURE
        }
        _ => ExitCode::SUCCESS,
    }
}

/// The families that CoreText finds, which `filter` keeps.
#[cfg(target_os = "macos")]
fn fonts(configured: Option<&str>, filter: &Filter<'_>) -> Option<Vec<catalog::Family>> {
    let mut backend = lokyr_font_coretext::CoreText::new();
    Some(catalog::list(&mut backend, configured, filter))
}

/// No families, without a font backend.
#[cfg(not(target_os = "macos"))]
fn fonts(_: Option<&str>, _: &Filter<'_>) -> Option<Vec<catalog::Family>> {
    None
}

/// Checks `config` as the app takes it.
#[cfg(target_os = "macos")]
fn check(config: &Config) -> Result<(), String> {
    lokyr_app_core::check::<mac::Mac>(config)
}

/// Checks nothing more than the file's reading, without a platform.
#[cfg(not(target_os = "macos"))]
fn check(_: &Config) -> Result<(), String> {
    Ok(())
}

/// Runs the application until it quits: started through a link to its
/// bundle's binary, from the binary's own path, as its bundle; with
/// `bench`, until it measured what that names.
#[cfg(target_os = "macos")]
fn run(bench: Bench) -> ExitCode {
    use std::os::unix::process::CommandExt;

    if let Some(executable) = lokyr_app_core::bundle_executable() {
        // Returns only if the binary does not start.
        let error = std::process::Command::new(&executable)
            .args(std::env::args_os().skip(1))
            .exec();
        eprintln!(
            "lokyr: {} does not start, {error}; the app runs outside its bundle",
            executable.display()
        );
    }
    use lokyr_app_core::{App, Drawing};
    use lokyr_kernel::commands::Code;
    use lokyr_kernel::diagnostics::{About, Diagnostic, Diagnostics};

    // The app's log, where a panic writes its backtrace, and the standard
    // error when no terminal reads it, as from the Finder; the benches keep
    // theirs.
    if matches!(bench, Bench::None)
        && let Some(log) = lokyr_app_core::log::file()
        && let Err(error) = lokyr_app_core::log::start(&log, VERSION, true)
    {
        eprintln!(
            "lokyr: the log at {} does not start, {error}",
            log.display()
        );
    }
    let (mut config, path, error) = config();
    // The plugins that Sleip installed: of the lockfile beside the config
    // file, of their packages in the user's store; none in a bench, which
    // measures the app of its own plugins.
    let installed = path
        .as_ref()
        .and_then(|path| path.parent())
        .zip(std::env::home_dir())
        .filter(|_| matches!(bench, Bench::None))
        .map(|(folder, home)| {
            let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
            (
                folder.join(lokyr_pkg_model::lock::FILE),
                lokyr_pkg_model::store::Store::of_place(
                    lokyr_pkg_model::data_home().as_deref(),
                    &home,
                    data.as_deref(),
                ),
            )
        });
    // The GPU and the font take tens of milliseconds the first time in a
    // process, the next nearly nothing: a thread makes them, and lets them
    // go, as AppKit launches, and the app makes its own once it has.
    let warming = {
        let font = config.font.clone();
        std::thread::Builder::new()
            .name("drawing-warmup".into())
            .spawn(move || drop(Drawing::<mac::Mac>::new(font)))
            .ok()
    };
    let make = move || {
        if let Some(warming) = warming {
            let _ = warming.join();
        }
        let mut diagnostics = Diagnostics::default();
        let invalid = |error: &str| {
            let text =
                format!("{error}; none of the config applies, and the app takes the defaults");
            Diagnostic::new(Code::InvalidConfig, text, About::Config)
        };
        if let Some(error) = error {
            diagnostics.report(invalid(&error));
        }
        let drawing = match Drawing::<mac::Mac>::new(config.font.clone()) {
            Ok(drawing) => Some(drawing),
            // A config whose font fails is as invalid as one that does not
            // read.
            Err(error) if config.font != Config::default().font => {
                diagnostics.report(invalid(&error));
                config = Config::default();
                Drawing::new(config.font.clone())
                    .inspect_err(|error| eprintln!("lokyr: {error}"))
                    .ok()
            }
            Err(error) => {
                eprintln!("lokyr: {error}");
                None
            }
        };
        let mut app = App::new(drawing, config, path)
            .with_version(VERSION)
            .with_state(lokyr_kernel::state::directory())
            .with_diagnostics(diagnostics);
        if let Some((lock, store)) = installed {
            app = app.with_installed(lock, store);
        }
        match bench {
            Bench::None => app,
            Bench::Startup => app.with_startup_bench(),
            Bench::Latency { keys, flood } => app.with_latency_bench(keys, flood),
            Bench::Output { size, program } => {
                let (command, args) = program.split_first().expect("a program");
                app.with_output_bench(
                    lokyr_pty::Program::command(command, args),
                    size.map(|(width, height)| lokyr_platform_core::Size { width, height }),
                )
            }
        }
    };
    match lokyr_platform_macos::run_with(make) {
        Ok(()) if lokyr_app_core::BENCH_FAILED.load(Ordering::Relaxed) => ExitCode::FAILURE,
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("lokyr: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The config file's, or its defaults when there is none or it is invalid,
/// with the error; and the file's path.
#[cfg(target_os = "macos")]
fn config() -> (Config, Option<PathBuf>, Option<String>) {
    let Some(path) = config::path() else {
        return (Config::default(), None, None);
    };
    match Config::read(&path) {
        Ok(config) => (config, Some(path), None),
        Err(error) => (Config::default(), Some(path), Some(error.to_string())),
    }
}

/// Fails: the target has no platform backend yet.
#[cfg(not(target_os = "macos"))]
fn run(_: Bench) -> ExitCode {
    eprintln!("lokyr: this platform has no backend yet");
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_output_s_bench_takes_a_window_of_points_or_the_config_s() {
        assert_eq!(
            output_options(&["--window", "800x600", "--", "cat", "file"]),
            Some((
                Some((800.0, 600.0)),
                vec!["cat".to_owned(), "file".to_owned()]
            ))
        );
        assert_eq!(
            output_options(&["--", "yes"]),
            Some((None, vec!["yes".to_owned()]))
        );
        for options in [
            &[][..],
            &["--"],
            &["--window", "800", "--", "yes"],
            &["yes"],
        ] {
            assert_eq!(output_options(options), None, "{options:?}");
        }
    }

    #[test]
    fn the_list_of_fonts_takes_the_monospaced_ones_and_a_family() {
        let filter = |options: &[&str]| {
            list_fonts_options(options).map(|(filter, styles)| {
                (filter.monospaced, filter.family.map(str::to_owned), styles)
            })
        };
        // The families' names alone, but with `--styles` or of one family.
        assert_eq!(filter(&[]), Some((false, None, false)));
        assert_eq!(filter(&["--monospace"]), Some((true, None, false)));
        assert_eq!(
            filter(&["--styles", "--monospace"]),
            Some((true, None, true))
        );
        assert_eq!(
            filter(&["--family", "SF Mono", "--monospace"]),
            Some((true, Some("SF Mono".to_owned()), true))
        );
        for options in [&["--family"][..], &["--mono"], &["Menlo"]] {
            assert_eq!(filter(options), None, "{options:?}");
        }
    }
}
