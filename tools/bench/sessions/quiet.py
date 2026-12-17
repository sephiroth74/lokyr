#!/usr/bin/env python3
"""Tells whether the Mac is quiet enough to measure, and what keeps it
busy otherwise.

    quiet.py [seconds]   one look over `seconds`, 5 by default: exits 0
                         and prints one line when the Mac is quiet, exits 1
                         and prints what to close or wait for when it is not

Each process's share of a core is top's second sample, over the seconds
given, as its first tells nothing. The Mac is quiet when

- the load average of a minute is below LOAD_MOST;
- WindowServer takes WINDOW_SERVER_MOST of a core at most, as it does
  with nothing on screen moving: a video, an animated page, a spinner or
  a moving wallpaper keeps it busy, and it composes every window that a
  session opens;
- no app of the account takes more than APP_MOST, its helpers summed:
  these are the apps to close, of /Applications, ~/Applications or the
  system's own apps, as Safari;
- no other process takes more than SYSTEM_MOST: the system's own work, as
  Spotlight's indexing or an antivirus scan, which ends by itself and is
  waited for.
"""

import os
import subprocess
import sys

LOAD_MOST = 3.0
WINDOW_SERVER_MOST = 5.0
APP_MOST = 3.0
SYSTEM_MOST = 10.0
# The apps under WINDOW_SERVER_MOST's suspicion while it is busy: an app
# that draws spends some of a core of its own.
DRAWING_LEAST = 0.5
# The system's places, whose bundles are agents and daemons rather than
# apps that one quits.
SYSTEM_PLACES = ("/System/Library/", "/Library/", "/usr/", "/bin/", "/sbin/")


def shares(seconds):
    """Each process's share of a core, in percent, over `seconds`."""
    out = subprocess.run(
        ["top", "-l", "2", "-s", str(seconds), "-o", "cpu", "-n", "60", "-stats", "pid,cpu"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    # The rows after the second sample's header.
    rows = out.split("\nPID")[-1].splitlines()[1:]
    found = {}
    for row in rows:
        fields = row.split()
        if len(fields) != 2:
            continue
        try:
            found[int(fields[0])] = float(fields[1])
        except ValueError:
            continue
    return found


def processes():
    """Each process's owner and executable path."""
    out = subprocess.run(
        ["ps", "-A", "-o", "pid=,uid=,comm="], check=True, capture_output=True, text=True
    ).stdout
    found = {}
    for row in out.splitlines():
        fields = row.split(None, 2)
        if len(fields) == 3 and fields[0].isdigit() and fields[1].isdigit():
            found[int(fields[0])] = (int(fields[1]), fields[2])
    return found


def app_of(uid, path):
    """The name of the app that one quits, of a process of the account
    inside a bundle, its outermost; None of anything else."""
    if uid != os.getuid() or ".app/" not in path or path.startswith(SYSTEM_PLACES):
        return None
    return os.path.basename(path[: path.index(".app/")])


def look(seconds):
    """The reasons that the Mac is not quiet, none once it is, and a line
    of what was seen."""
    load = os.getloadavg()[0]
    cpu = shares(seconds)
    owners = processes()
    me = os.getpid()
    window_server = 0.0
    apps = {}
    system = {}
    for pid, share in cpu.items():
        if pid == me or pid not in owners:
            continue
        uid, path = owners[pid]
        name = os.path.basename(path)
        if name == "top":
            continue
        if name == "WindowServer":
            window_server += share
            continue
        app = app_of(uid, path)
        if app is not None:
            apps[app] = apps.get(app, 0.0) + share
        else:
            system[name] = max(system.get(name, 0.0), share)

    def listed(found, least):
        busy = sorted(((s, n) for n, s in found.items() if s > least), reverse=True)
        return ", ".join(f"{n} {s:.0f} %" for s, n in busy)

    reasons = []
    if window_server > WINDOW_SERVER_MOST:
        line = (
            f"something on screen keeps drawing: WindowServer {window_server:.0f} % of a core,"
            f" at most {WINDOW_SERVER_MOST:.0f}; close or hide what moves, as a video,"
            " an animated page, a spinner or a moving wallpaper"
        )
        drawing = listed({a: s for a, s in apps.items() if s <= APP_MOST}, DRAWING_LEAST)
        if drawing:
            line += f"; apps that draw a little: {drawing}"
        reasons.append(line)
    to_close = listed(apps, APP_MOST)
    if to_close:
        reasons.append(f"close: {to_close}")
    waited = listed(system, SYSTEM_MOST)
    if waited:
        reasons.append(f"the system's own work, waited for: {waited}")
    if load >= LOAD_MOST:
        reasons.append(f"the load of a minute {load:.2f}, below {LOAD_MOST:.0f} to start")
    seen = f"load {load:.2f}, WindowServer {window_server:.1f} %, apps {listed(apps, 0.0) or 'none'}"
    return reasons, seen


def main():
    seconds = int(sys.argv[1]) if len(sys.argv) > 1 else 5
    reasons, seen = look(seconds)
    if reasons:
        print("not quiet yet:")
        for reason in reasons:
            print(f"  - {reason}")
        return 1
    print(f"quiet: {seen}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
