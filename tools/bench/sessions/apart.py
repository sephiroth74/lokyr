#!/usr/bin/env python3
"""Keeps the sessions' copies of Lokyr apart from the Lokyr installed in
/Applications: its defaults, its registrations with the system and its
log.

    apart.py copy <app> <name>   a copy that is not notarized, as a tag's
                                 bundle or the code checked out's, given an
                                 identifier of its own,
                                 `io.github.sephiroth74.lokyr.bench-<name>`,
                                 and its Dock tile plug-in's after it, of no
                                 update to find, and signed again alike, its
                                 nested code first, of the identity that
                                 LOKYR_SIGN_IDENTITY names or ad hoc, each
                                 part of its own entitlements; a notarized copy, as a DMG's,
                                 kept as it is, as its signature holds its
                                 identifier; either's home made,
                                 /tmp/lokyr/ttybench/home/<name>, which its
                                 terminals give it as `HOME`, so that its
                                 log goes there
    apart.py save                a release's defaults, the installed Lokyr's
                                 and a notarized copy's alike, exported into
                                 BACKUP before a session
    apart.py restore             the backup imported back as it was, the
                                 copies under /tmp/lokyr/ttybench taken out
                                 of Launch Services' registrations

A notarized copy writes into the installed Lokyr's defaults, as both have
one identifier: each session saves them first and gives them back as it
ends, however it ends. `save` restores a backup that a session cut off
left first, never exporting over it. The backup is its owner's alone: in
the account's caches, not in `/tmp`, its folder of mode 0700 and its file
of 0600.
"""

import os
import plistlib
import subprocess
import sys
import tempfile
from pathlib import Path

PLACE = Path("/tmp/lokyr/ttybench")
BACKUP = Path.home() / "Library/Caches/lokyr-bench"
RELEASE = "io.github.sephiroth74.lokyr"
# A feed that never resolves, as a development build's, so that an old
# release's copy finds no update in the middle of a session.
NO_FEED = "https://updates.invalid/lokyr-bench/appcast.xml"
LSREGISTER = (
    "/System/Library/Frameworks/CoreServices.framework/Frameworks/"
    "LaunchServices.framework/Support/lsregister"
)


def run(*args, **kwargs):
    return subprocess.run(args, check=True, **kwargs)


def notarized(app):
    """Whether `app` holds a valid notarization ticket of its own."""
    return (
        subprocess.run(
            ["xcrun", "stapler", "validate", "-q", str(app)],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        ).returncode
        == 0
    )


def rewrite(info, changes):
    """Writes `changes` into the property list `info`, in its format."""
    data = info.read_bytes()
    form = plistlib.FMT_BINARY if data.startswith(b"bplist") else plistlib.FMT_XML
    values = plistlib.loads(data)
    values.update(changes)
    info.write_bytes(plistlib.dumps(values, fmt=form))


def entitlements(code, folder):
    """A file of the entitlements that `code`'s signature grants, none of
    code signed not."""
    shown = subprocess.run(
        ["codesign", "-d", "--entitlements", "-", "--xml", str(code)], capture_output=True
    )
    granted = shown.stdout if shown.returncode == 0 else b""
    path = Path(folder) / f"{code.name}.entitlements"
    path.write_bytes(granted or plistlib.dumps({}))
    return path


def sign(code, identity, folder):
    """Signs `code` again as the bundle's build signs it: the hardened
    runtime, its own entitlements, a secure timestamp unless ad hoc."""
    granted = entitlements(code, folder)
    command = ["codesign", "--force", "--options", "runtime", "--sign", identity]
    if identity != "-":
        command.append("--timestamp")
    run(*command, "--entitlements", str(granted), str(code))


def nested(app):
    """The code that `app` holds, innermost first, as the bundle's build
    signs it: each framework's helpers, then the framework; the
    executables beside the app's own, as Sleip; the Dock tile plug-in."""
    contents = app / "Contents"
    main = plistlib.loads((contents / "Info.plist").read_bytes()).get("CFBundleExecutable")
    for framework in sorted((contents / "Frameworks").glob("*.framework")):
        version = framework / "Versions/B"
        yield from sorted(version.glob("XPCServices/*.xpc"))
        for helper in ("Autoupdate", "Updater.app"):
            if (version / helper).exists():
                yield version / helper
        yield framework
    for executable in sorted((contents / "MacOS").glob("*")):
        if executable.name != main and executable.is_file():
            yield executable
    yield from sorted((contents / "PlugIns").glob("*.docktileplugin"))


def copy(app, name):
    app = Path(app)
    if not (app / "Contents/Info.plist").is_file():
        sys.exit(f"apart: {app} is no app's bundle")
    (PLACE / "home" / name).mkdir(parents=True, exist_ok=True)
    if notarized(app):
        print(
            f"{name}: notarized, kept of {RELEASE}; the sessions save its defaults "
            "and give them back"
        )
        return
    identifier = f"{RELEASE}.bench-{name}"
    identity = os.environ.get("LOKYR_SIGN_IDENTITY") or "-"
    for plugin in sorted((app / "Contents/PlugIns").glob("*.docktileplugin")):
        rewrite(plugin / "Contents/Info.plist", {"CFBundleIdentifier": f"{identifier}.docktile"})
    with tempfile.TemporaryDirectory() as folder:
        # Every nested code first, which the bundle's signature seals, of
        # one identity with the app's, as the hardened runtime loads no
        # framework of another, so that both copies of an A/B hold alike.
        for code in nested(app):
            sign(code, identity, folder)
        rewrite(
            app / "Contents/Info.plist",
            {
                "CFBundleIdentifier": identifier,
                "SUFeedURL": NO_FEED,
                "SUEnableAutomaticChecks": False,
            },
        )
        sign(app, identity, folder)
    run("codesign", "--verify", "--deep", "--strict", str(app))
    print(f"{name}: {identifier}, signed again {'ad hoc' if identity == '-' else 'alike'}")


def domain_exists():
    return (
        subprocess.run(
            ["defaults", "read", RELEASE],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        ).returncode
        == 0
    )


def saved():
    return BACKUP / f"{RELEASE}.plist"


def absent():
    return BACKUP / f"{RELEASE}.absent"


def save():
    if saved().exists() or absent().exists():
        print("apart: a backup that a session cut off left, given back first")
        restore()
    BACKUP.mkdir(parents=True, exist_ok=True, mode=0o700)
    os.chmod(BACKUP, 0o700)
    if not domain_exists():
        absent().touch(mode=0o600)
        return
    descriptor = os.open(saved(), os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(descriptor, "wb") as file:
        run("defaults", "export", RELEASE, "-", stdout=file)


def restore():
    if saved().exists():
        # `import` adds to the domain: the keys that a copy added go first.
        subprocess.run(["defaults", "delete", RELEASE], stderr=subprocess.DEVNULL)
        run("defaults", "import", RELEASE, str(saved()))
        saved().unlink()
    elif absent().exists():
        subprocess.run(["defaults", "delete", RELEASE], stderr=subprocess.DEVNULL)
        absent().unlink()
    for app in sorted([*PLACE.glob("*/Lokyr.app"), *PLACE.glob("history/*/Lokyr.app")]):
        subprocess.run([LSREGISTER, "-u", str(app)], stderr=subprocess.DEVNULL)


def main():
    match sys.argv[1:]:
        case ["copy", app, name]:
            copy(app, name)
        case ["save"]:
            save()
        case ["restore"]:
            restore()
        case _:
            sys.exit(__doc__)


if __name__ == "__main__":
    main()
