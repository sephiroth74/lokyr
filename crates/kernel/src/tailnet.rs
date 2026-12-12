//! The tailnet's hosts, as Tailscale's command line tells them: its state
//! on this machine, this machine's own node and the others, of
//! `tailscale status --json`, which speaks to Tailscale's own daemon. The
//! app runs it on a plugin's ask alone, never at rest, on a thread of its
//! own: [`Cache`] answers an ask at once of its last look, and looks anew
//! where that is older than two seconds.

use std::ffi::OsStr;
use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};

use lokyr_plugin_sdk::host::{Tailnet, TailnetHost, TailnetState};
use serde::Deserialize;

pub mod taildrop;

#[cfg(test)]
mod tests;

/// The name of Tailscale's command line on the `PATH`.
pub const TAILSCALE: &str = "tailscale";

/// The places of Tailscale's command line past the `PATH`, in their order:
/// the link that its macOS app installs, Homebrew's, and the macOS app's
/// own executable, which runs as the command line of arguments.
const PLACES: [&str; 3] = [
    "/usr/local/bin/tailscale",
    "/opt/homebrew/bin/tailscale",
    "/Applications/Tailscale.app/Contents/MacOS/Tailscale",
];

/// How long a look waits for the command line before it stops it.
pub const DEADLINE: Duration = Duration::from_secs(5);

/// The most bytes of the command line's output that a look reads, past
/// which it stops it: some 4000 hosts.
pub const MOST_OUTPUT: usize = 8 << 20;

/// The most hosts that a look gives, the online ones first.
pub const MOST_HOSTS: usize = 2000;

/// The most characters of a host's name, MagicDNS name, system, address
/// or tag, past which it is cut.
const MOST_TEXT: usize = 255;

/// The most addresses and tags of a host.
const MOST_EACH: usize = 32;

/// How long a look holds before an ask looks anew.
const FRESH: Duration = Duration::from_secs(2);

/// Tailscale's command line, as the `PATH` of `path` names it, or else at
/// one of its other places: none where it is not installed.
pub fn cli(path: Option<&OsStr>) -> Option<PathBuf> {
    find(path, &PLACES)
}

/// The first of `tailscale` in the folders of `path` from `/`, then of
/// `places`, that is a file that may run.
fn find(path: Option<&OsStr>, places: &[&str]) -> Option<PathBuf> {
    let on_path = path
        .into_iter()
        .flat_map(std::env::split_paths)
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join(TAILSCALE));
    on_path
        .chain(places.iter().map(PathBuf::from))
        .find(|place| is_executable(place))
}

/// Whether `place` is a file that may run.
fn is_executable(place: &Path) -> bool {
    let Ok(metadata) = place.metadata() else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        metadata.is_file()
    }
}

/// The tailnet as Tailscale's command line tells it now, of the app's
/// `PATH`: `missing` where it is not installed.
pub fn look() -> Tailnet {
    look_with(
        cli(std::env::var_os("PATH").as_deref()).as_deref(),
        DEADLINE,
    )
}

/// The tailnet as the command line `cli` tells it, which it waits for
/// `deadline` at most: `missing` of none; `failed` of one that does not
/// run, that ends of a status that tells no state, that runs past
/// `deadline` or that writes more than [`MOST_OUTPUT`].
pub fn look_with(cli: Option<&Path>, deadline: Duration) -> Tailnet {
    let Some(cli) = cli else {
        return Tailnet {
            state: TailnetState::Missing,
            ..Tailnet::default()
        };
    };
    run(cli, &["status", "--json"], deadline)
        .and_then(|output| parse(&output))
        .unwrap_or(Tailnet {
            state: TailnetState::Failed,
            ..Tailnet::default()
        })
}

/// The output of `cli` of `args`, of no input and its errors left out,
/// whatever its exit status, as a stopped daemon's status may end of one;
/// none of a program that does not start, that runs past `deadline`, which
/// stops it, or that writes more than [`MOST_OUTPUT`], which stops it too.
fn run(cli: &Path, args: &[&str], deadline: Duration) -> Option<Vec<u8>> {
    let mut command = Command::new(cli);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    // A group of its own, which a stop ends whole, the children that it
    // left holding its output among it.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut child = command.spawn().ok()?;
    let stdout = child.stdout.take()?;
    let child = Arc::new(Mutex::new(child));
    // A watch that stops it at its deadline, which the read's end tells
    // before the child is waited for, so that it stops none but its own.
    let (done, ended) = mpsc::channel::<()>();
    let watched = Arc::clone(&child);
    let watch = std::thread::Builder::new()
        .name("lokyr-tailnet-watch".to_owned())
        .spawn(move || {
            if let Err(mpsc::RecvTimeoutError::Timeout) = ended.recv_timeout(deadline) {
                stop(&watched);
            }
        });
    let mut output = Vec::new();
    let read = stdout.take(MOST_OUTPUT as u64 + 1).read_to_end(&mut output);
    let whole = read.is_ok() && output.len() <= MOST_OUTPUT;
    if !whole {
        stop(&child);
    }
    let _ = done.send(());
    if let Ok(watch) = watch {
        let _ = watch.join();
    }
    let status = child
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .wait()
        .ok()?;
    // A child that the watch stopped: no whole output.
    (whole && !killed(status)).then_some(output)
}

/// Stops `child` and the processes of its group, as it runs past its
/// deadline or writes past its bound: unwaited for, its group's number is
/// its own still.
fn stop(child: &Mutex<Child>) {
    let mut child = child.lock().unwrap_or_else(PoisonError::into_inner);
    #[cfg(unix)]
    lokyr_pty::stop_group(child.id());
    let _ = child.kill();
}

/// Whether the child of `status` ended of a signal, as a stop's.
fn killed(status: std::process::ExitStatus) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        status.signal().is_some()
    }
    #[cfg(not(unix))]
    {
        let _ = status;
        false
    }
}

/// `tailscale status --json`'s parts that a look reads.
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Status {
    backend_state: String,
    #[serde(rename = "Self")]
    this: Option<Peer>,
    peer: Option<std::collections::BTreeMap<String, Peer>>,
}

/// A node of `tailscale status --json`, its `PeerStatus`.
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Peer {
    #[serde(default)]
    host_name: String,
    #[serde(rename = "DNSName", default)]
    dns_name: String,
    #[serde(rename = "OS", default)]
    os: String,
    #[serde(rename = "TailscaleIPs", default)]
    tailscale_ips: Option<Vec<String>>,
    #[serde(default)]
    tags: Option<Vec<String>>,
    #[serde(default)]
    online: bool,
    #[serde(default)]
    last_seen: Option<String>,
    #[serde(rename = "sshHostKeys", default)]
    ssh_host_keys: Option<Vec<String>>,
}

/// The tailnet of `output`, `tailscale status --json`'s: its state of its
/// `BackendState`, and its hosts while it runs, the online ones first, then
/// by their names whatever their case, [`MOST_HOSTS`] at most; none of an
/// output that is no status.
pub fn parse(output: &[u8]) -> Option<Tailnet> {
    let status: Status = serde_json::from_slice(output).ok()?;
    let state = match status.backend_state.as_str() {
        "Running" => TailnetState::Running,
        "Stopped" => TailnetState::Stopped,
        "NeedsLogin" | "NeedsMachineAuth" => TailnetState::LoggedOut,
        _ => TailnetState::Failed,
    };
    if state != TailnetState::Running {
        return Some(Tailnet {
            state,
            ..Tailnet::default()
        });
    }
    let mut hosts: Vec<TailnetHost> = status
        .peer
        .unwrap_or_default()
        .into_values()
        .filter_map(host_of)
        .collect();
    hosts.sort_by(|a, b| {
        b.online
            .cmp(&a.online)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.dns_name.cmp(&b.dns_name))
    });
    hosts.truncate(MOST_HOSTS);
    Some(Tailnet {
        state,
        this: status.this.and_then(host_of),
        hosts,
    })
}

/// The host of `peer`, of its texts cleaned and bounded: none of one of no
/// name.
fn host_of(peer: Peer) -> Option<TailnetHost> {
    let name = text(&peer.host_name)?;
    let list = |values: Option<Vec<String>>| -> Vec<String> {
        values
            .unwrap_or_default()
            .iter()
            .filter_map(|value| text(value))
            .take(MOST_EACH)
            .collect()
    };
    let last_seen = (!peer.online)
        .then(|| peer.last_seen.as_deref().and_then(milliseconds))
        .flatten();
    Some(TailnetHost {
        name,
        dns_name: text(peer.dns_name.trim_end_matches('.')),
        addresses: list(peer.tailscale_ips),
        os: text(&peer.os),
        online: peer.online,
        last_seen,
        ssh: peer.ssh_host_keys.is_some_and(|keys| !keys.is_empty()),
        tags: list(peer.tags),
    })
}

/// `value` of no control character nor one that hides or moves the text
/// around it, cut at [`MOST_TEXT`] characters: none of nothing left, as a
/// node's name comes of its owner, who may be another than the tailnet's.
fn text(value: &str) -> Option<String> {
    let cleaned: String = value
        .chars()
        .filter(|&c| !c.is_control() && !lokyr_plugin_sdk::text::is_hidden(c))
        .take(MOST_TEXT)
        .collect();
    let cleaned = cleaned.trim();
    (!cleaned.is_empty()).then(|| cleaned.to_owned())
}

/// The milliseconds since 1970-01-01 in UTC of `time`, an RFC 3339 time as
/// Go writes it, `2026-12-07T10:20:30.5Z` or of an offset, `+01:00`; none
/// of another text, or of a time before 1970, as Go's zero time of a node
/// never seen.
fn milliseconds(time: &str) -> Option<u64> {
    let bytes = time.as_bytes();
    let digits = |from: usize, to: usize| -> Option<i64> {
        let part = time.get(from..to)?;
        part.bytes()
            .all(|byte| byte.is_ascii_digit())
            .then(|| part.parse().ok())
            .flatten()
    };
    if bytes.len() < 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !matches!(bytes[10], b'T' | b't')
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return None;
    }
    let (year, month, day) = (digits(0, 4)?, digits(5, 7)?, digits(8, 10)?);
    let (hour, minute, second) = (digits(11, 13)?, digits(14, 16)?, digits(17, 19)?);
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }
    // The fraction of a second, to the millisecond.
    let mut at = 19;
    let mut millis = 0;
    if bytes[at] == b'.' {
        let start = at + 1;
        at = start;
        while bytes.get(at).is_some_and(u8::is_ascii_digit) {
            at += 1;
        }
        let fraction = time.get(start..at)?;
        if fraction.is_empty() {
            return None;
        }
        let first: String = fraction.chars().chain("00".chars()).take(3).collect();
        millis = first.parse::<i64>().ok()?;
    }
    let offset = match time.get(at..)? {
        "Z" | "z" => 0,
        zone => {
            let sign = match zone.as_bytes().first()? {
                b'+' => 1,
                b'-' => -1,
                _ => return None,
            };
            if zone.len() != 6 || zone.as_bytes()[3] != b':' {
                return None;
            }
            let (hours, minutes) = (digits(at + 1, at + 3)?, digits(at + 4, at + 6)?);
            sign * (hours * 3600 + minutes * 60)
        }
    };
    let days = days_from_civil(year, month, day);
    let seconds = days * 86_400 + hour * 3600 + minute * 60 + second - offset;
    u64::try_from(seconds * 1000 + millis).ok()
}

/// The days since 1970-01-01 of the civil date `year`, `month` and `day`,
/// after Howard Hinnant's `days_from_civil`
/// (https://howardhinnant.github.io/date_algorithms.html).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year.rem_euclid(400);
    let shifted_month = if month > 2 { month - 3 } else { month + 9 };
    let of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let of_era_days = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    era * 146_097 + of_era_days - 719_468
}

/// The host of `tailnet` that `host`, a pane's remote host's name, names,
/// whatever their case, a dot at the end and an IPv6 address's brackets:
/// first one whose MagicDNS name or address it is, then one of that name's
/// first label, then one of that OS host name; none where two match at the
/// first of these that finds any, as two devices of one OS host name, which
/// Tailscale names `pi` and `pi-1` apart, or two tailnets' shared devices
/// of one label; this machine's own never.
pub fn peer_of<'a>(tailnet: &'a Tailnet, host: &str) -> Option<&'a TailnetHost> {
    let host = host.trim_end_matches('.');
    let host = host
        .strip_prefix('[')
        .and_then(|host| host.strip_suffix(']'))
        .unwrap_or(host);
    if host.is_empty() {
        return None;
    }
    let same = |name: &str| name.eq_ignore_ascii_case(host);
    let exact = |peer: &TailnetHost| {
        peer.dns_name.as_deref().is_some_and(same)
            || peer.addresses.iter().any(|address| same(address))
    };
    let label = |peer: &TailnetHost| {
        peer.dns_name
            .as_deref()
            .and_then(|dns| dns.split_once('.'))
            .is_some_and(|(label, _)| same(label))
    };
    let named = |peer: &TailnetHost| same(&peer.name);
    let steps: [&dyn Fn(&TailnetHost) -> bool; 3] = [&exact, &label, &named];
    for step in steps {
        let mut found = tailnet.hosts.iter().filter(|peer| step(peer));
        if let Some(peer) = found.next() {
            return found.next().is_none().then_some(peer);
        }
    }
    None
}

/// The host of `tailnet` that a pane's `remote` host is, of
/// [`peer_of`]: the one of the name that a shell there told, where it told
/// one, and the same of ssh's destination where that finds one too; else
/// the one of ssh's destination. A told name that finds none is looked up
/// again of its first label, as a shell tells its system's whole name,
/// `name.local` or `web01.corp.example.com`, of which a device's name
/// keeps the first label. None where they find two, or where the told
/// name finds none: as of nested sessions, whose first host ssh's
/// destination names and whose last the told name, or of a told name,
/// which any output may print, of another device than ssh's.
pub fn peer_of_remote<'a>(
    tailnet: &'a Tailnet,
    remote: &crate::workspace::RemoteHost,
) -> Option<&'a TailnetHost> {
    let ssh = remote
        .ssh
        .as_ref()
        .and_then(|destination| peer_of(tailnet, &destination.host));
    let Some(name) = remote.told.as_deref() else {
        return ssh;
    };
    let told = peer_of(tailnet, name).or_else(|| {
        // Not of an address, whose first label names no device.
        let (label, _) = name.split_once('.')?;
        (name.parse::<std::net::IpAddr>().is_err() && !label.is_empty())
            .then(|| peer_of(tailnet, label))
            .flatten()
    })?;
    ssh.is_none_or(|ssh| std::ptr::eq(ssh, told))
        .then_some(told)
}

/// The name that the menus and the notices give `peer`: its MagicDNS
/// name's first label, which Tailscale keeps apart from every other
/// device's, else its OS host name.
pub fn shown_name(peer: &TailnetHost) -> &str {
    peer.dns_name
        .as_deref()
        .and_then(|dns| dns.split_once('.'))
        .map(|(label, _)| label)
        .filter(|label| !label.is_empty())
        .unwrap_or(&peer.name)
}

/// The tailnet's hosts as a thread of their own looks at them, which an
/// ask takes at once of the last look.
#[derive(Clone)]
pub struct Cache {
    shared: Arc<Mutex<Looking>>,
    reader: Arc<dyn Fn() -> Tailnet + Send + Sync>,
    /// How long a look holds.
    fresh: Duration,
}

/// The last look, as it ended, and whether a look runs.
#[derive(Default)]
struct Looking {
    tailnet: Tailnet,
    ended: Option<Instant>,
    running: bool,
}

impl Default for Cache {
    fn default() -> Self {
        Self::with_reader(look)
    }
}

impl fmt::Debug for Cache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cache").finish_non_exhaustive()
    }
}

impl Cache {
    /// A cache whose looks are `reader`'s, as [`look`] looks.
    pub fn with_reader(reader: impl Fn() -> Tailnet + Send + Sync + 'static) -> Self {
        Self {
            shared: Arc::new(Mutex::new(Looking::default())),
            reader: Arc::new(reader),
            fresh: FRESH,
        }
    }

    /// The tailnet's hosts, at once: the last look's, of a state `unknown`
    /// before the first ends. Where no look runs, and the last is older
    /// than two seconds, a look starts on a thread of its own, which no
    /// ask waits for, as the command line takes some 70 ms. Nothing runs
    /// but of an ask.
    pub fn hosts(&self) -> Tailnet {
        let mut looking = self.shared.lock().unwrap_or_else(PoisonError::into_inner);
        let fresh = looking.ended.is_some_and(|at| at.elapsed() < self.fresh);
        if !looking.running && !fresh {
            let shared = Arc::clone(&self.shared);
            let reader = Arc::clone(&self.reader);
            let started = std::thread::Builder::new()
                .name("lokyr-tailnet".to_owned())
                .spawn(move || {
                    let tailnet = reader();
                    *shared.lock().unwrap_or_else(PoisonError::into_inner) = Looking {
                        tailnet,
                        ended: Some(Instant::now()),
                        running: false,
                    };
                });
            looking.running = started.is_ok();
        }
        looking.tailnet.clone()
    }
}
