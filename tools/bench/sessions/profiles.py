#!/usr/bin/env python3
"""Gives Terminal.app and iTerm2 the sessions' profile for a comparison of
the terminals, and gives their preferences back after.

Neither reads a config folder, and both write a profile given at their
launch into their preferences, so a comparison changes them for its time
alone:

    profiles.py apply     each app's preferences exported into BACKUP, then
                          the profile of configs/base added and made the
                          default: Terminal.app's window settings `ttybench`,
                          iTerm2's dynamic profile `ttybench`
    profiles.py restore   each backup imported back as it was, the dynamic
                          profile removed, the backups too

`apply` refuses while either app runs, as a running app keeps its own
preferences and writes them over; and a backup that a session cut off left
is restored first, never exported over. The backups are their owner's
alone: in the account's caches, not in `/tmp`, their folder of mode 0700
and each file of 0600, made anew.
"""

import json
import os
import plistlib
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE = HERE / "configs" / "base"
BACKUP = Path.home() / "Library/Caches/lokyr-bench/ttybench-preferences"
DYNAMIC = Path.home() / "Library/Application Support/iTerm2/DynamicProfiles"
PROFILE = "ttybench"

TERMINAL = "com.apple.Terminal"
ITERM = "com.googlecode.iterm2"
APPS = {TERMINAL: "Terminal", ITERM: "iTerm2"}


def defaults(*args, check=True):
    return subprocess.run(["defaults", *args], check=check, capture_output=True)


def exported(domain):
    """The domain's preferences, or None where it has none: of the binary
    file that `defaults` writes, which keeps each date to its fraction of a
    second and the control characters of Terminal.app's key bindings, as
    its XML on the standard output does not."""
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "prefs.plist"
        out = defaults("export", domain, str(path), check=False)
        if out.returncode != 0 or not path.exists() or path.stat().st_size == 0:
            return None
        return plistlib.loads(path.read_bytes())


def imported(domain, prefs):
    """`prefs` written into the domain's preferences, over the keys that it
    has, those that it lacks left as they are."""
    subprocess.run(
        ["defaults", "import", domain, "-"],
        input=plistlib.dumps(prefs, fmt=plistlib.FMT_BINARY),
        check=True,
        capture_output=True,
    )


def running():
    return [
        name
        for name in APPS.values()
        if subprocess.run(["pgrep", "-x", name], capture_output=True).returncode == 0
    ]


def backup_of(domain):
    return BACKUP / f"{domain}.plist"


def absent_of(domain):
    return BACKUP / f"{domain}.absent"


def private_file(path, data=b""):
    """Writes `data` into `path`, a new file that its owner alone reads."""
    descriptor = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(descriptor, "wb") as file:
        file.write(data)


def apply():
    if names := running():
        sys.exit(
            f"profiles.py: quit {' and '.join(names)} first: a running app keeps its own "
            "preferences and writes them over, and the comparison measures it of a launch of "
            "its own"
        )
    if BACKUP.exists():
        print("profiles.py: a session cut off left its backups: restoring them first")
        restore()
    BACKUP.parent.mkdir(parents=True, exist_ok=True)
    BACKUP.mkdir(mode=0o700)
    # Whatever the umask left.
    BACKUP.chmod(0o700)
    for domain in APPS:
        prefs = exported(domain)
        if prefs is None:
            private_file(absent_of(domain))
            prefs = {}
        else:
            private_file(backup_of(domain), plistlib.dumps(prefs, fmt=plistlib.FMT_BINARY))
        if domain == TERMINAL:
            profile = plistlib.loads((BASE / "terminal" / f"{PROFILE}.plist").read_bytes())
            prefs.setdefault("Window Settings", {})[PROFILE] = profile
            prefs["Default Window Settings"] = PROFILE
            prefs["Startup Window Settings"] = PROFILE
        else:
            dynamic = json.loads((BASE / "iterm2" / f"{PROFILE}.json").read_text())
            DYNAMIC.mkdir(parents=True, exist_ok=True)
            shutil.copy(BASE / "iterm2" / f"{PROFILE}.json", DYNAMIC / f"{PROFILE}.json")
            prefs["Default Bookmark Guid"] = dynamic["Profiles"][0]["Guid"]
            prefs["OpenArrangementAtStartup"] = False
            prefs["OpenNoWindowsAtStartup"] = False
            prefs["PromptOnQuit"] = False
        imported(domain, prefs)
    print(f"profiles.py: Terminal.app and iTerm2 of the profile `{PROFILE}`, their "
          f"preferences kept in {BACKUP}")


def restore():
    if not BACKUP.exists():
        print("profiles.py: no backup: nothing to restore")
        return
    if names := running():
        sys.exit(f"profiles.py: quit {' and '.join(names)} first, then restore again")
    for domain in APPS:
        if backup_of(domain).exists():
            prefs = plistlib.loads(backup_of(domain).read_bytes())
            imported(domain, prefs)
            # An import writes its keys over the domain's, and leaves those
            # that `apply` added: they go.
            for key in set(exported(domain) or {}) - set(prefs):
                defaults("delete", domain, key)
            if exported(domain) != prefs:
                sys.exit(f"profiles.py: {domain} did not come back as it was: its backup "
                         f"stays in {backup_of(domain)}")
        elif absent_of(domain).exists():
            defaults("delete", domain, check=False)
    (DYNAMIC / f"{PROFILE}.json").unlink(missing_ok=True)
    shutil.rmtree(BACKUP)
    print("profiles.py: Terminal.app's and iTerm2's preferences given back as they were")


if __name__ == "__main__":
    match sys.argv[1:]:
        case ["apply"]:
            apply()
        case ["restore"]:
            restore()
        case _:
            sys.exit("usage: profiles.py apply | restore")
