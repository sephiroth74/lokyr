"""Tests of the sessions' copies of Lokyr kept apart from the installed one:
`python3 -m unittest discover -s tools/bench`, as `just test-bench-tools`
runs them. They sign and read defaults as macOS does, and run there
alone."""
import os
import plistlib
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent / "sessions"))
import apart  # noqa: E402

ON_MACOS = sys.platform == "darwin"
JIT = "com.apple.security.cs.allow-jit"


def bundle(path, identifier, executable, form=plistlib.FMT_XML):
    """A bundle at `path` of `identifier`, its executable a copy of
    /usr/bin/true."""
    (path / "Contents/MacOS").mkdir(parents=True)
    shutil.copy("/usr/bin/true", path / "Contents/MacOS" / executable)
    info = {
        "CFBundleIdentifier": identifier,
        "CFBundleExecutable": executable,
        "CFBundlePackageType": "APPL" if path.suffix == ".app" else "BNDL",
        "SUFeedURL": "https://lokyr.dev/appcast.xml",
        "SUEnableAutomaticChecks": True,
    }
    (path / "Contents/Info.plist").write_bytes(plistlib.dumps(info, fmt=form))


def sign(code, granted, folder):
    entitlements = Path(folder) / "granted.plist"
    entitlements.write_bytes(plistlib.dumps({key: True for key in granted}))
    subprocess.run(
        ["codesign", "--force", "--options", "runtime", "--sign", "-",
         "--entitlements", str(entitlements), str(code)],
        check=True, capture_output=True,
    )


def granted(code):
    xml = subprocess.run(
        ["codesign", "-d", "--entitlements", "-", "--xml", str(code)],
        check=True, capture_output=True,
    ).stdout
    return plistlib.loads(xml) if xml else {}


def info(code):
    return plistlib.loads((code / "Contents/Info.plist").read_bytes())


class Rewrite(unittest.TestCase):
    def test_a_property_list_keeps_its_format_and_its_other_keys(self):
        with tempfile.TemporaryDirectory() as folder:
            for form in (plistlib.FMT_XML, plistlib.FMT_BINARY):
                path = Path(folder) / "Info.plist"
                path.write_bytes(plistlib.dumps({"A": 1, "B": "two"}, fmt=form))
                apart.rewrite(path, {"B": "three", "C": False})
                data = path.read_bytes()
                self.assertEqual(data.startswith(b"bplist"), form == plistlib.FMT_BINARY)
                self.assertEqual(plistlib.loads(data), {"A": 1, "B": "three", "C": False})


class Nested(unittest.TestCase):
    def test_the_nested_code_comes_innermost_first_as_the_build_signs_it(self):
        with tempfile.TemporaryDirectory() as folder:
            app = Path(folder) / "Lokyr.app"
            contents = app / "Contents"
            version = contents / "Frameworks/Sparkle.framework/Versions/B"
            for path in (
                version / "XPCServices/Downloader.xpc",
                version / "Updater.app",
                contents / "PlugIns/LokyrDockTile.docktileplugin",
            ):
                path.mkdir(parents=True)
            (version / "Autoupdate").touch()
            (contents / "MacOS").mkdir()
            for executable in ("lokyr", "sleip"):
                (contents / "MacOS" / executable).touch()
            (contents / "Info.plist").write_bytes(plistlib.dumps({"CFBundleExecutable": "lokyr"}))
            self.assertEqual(
                [path.relative_to(contents).as_posix() for path in apart.nested(app)],
                [
                    "Frameworks/Sparkle.framework/Versions/B/XPCServices/Downloader.xpc",
                    "Frameworks/Sparkle.framework/Versions/B/Autoupdate",
                    "Frameworks/Sparkle.framework/Versions/B/Updater.app",
                    "Frameworks/Sparkle.framework",
                    "MacOS/sleip",
                    "PlugIns/LokyrDockTile.docktileplugin",
                ],
            )


@unittest.skipUnless(ON_MACOS, "codesign is macOS's")
class Copy(unittest.TestCase):
    def test_a_copy_of_no_notarization_takes_an_identifier_of_its_own_signed_again_alike(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            app = root / "b/Lokyr.app"
            bundle(app, "io.github.sephiroth74.lokyr", "lokyr", plistlib.FMT_BINARY)
            plugin = app / "Contents/PlugIns/LokyrDockTile.docktileplugin"
            bundle(plugin, "io.github.sephiroth74.lokyr.docktile", "LokyrDockTile")
            sign(plugin, [], folder)
            sleip = app / "Contents/MacOS/sleip"
            shutil.copy("/usr/bin/true", sleip)
            sign(sleip, [JIT], folder)
            sign(app, [JIT], folder)
            # Of a time long past, so that a signature written again shows.
            for code in (sleip, plugin / "Contents/MacOS/LokyrDockTile"):
                os.utime(code, (946684800, 946684800))
            with mock.patch.object(apart, "PLACE", root), \
                    mock.patch.dict(os.environ, {"LOKYR_SIGN_IDENTITY": ""}):
                apart.copy(app, "b")
            self.assertTrue((root / "home/b").is_dir())
            self.assertEqual(info(app)["CFBundleIdentifier"], "io.github.sephiroth74.lokyr.bench-b")
            self.assertEqual(info(app)["SUFeedURL"], apart.NO_FEED)
            self.assertIs(info(app)["SUEnableAutomaticChecks"], False)
            self.assertEqual(
                info(plugin)["CFBundleIdentifier"], "io.github.sephiroth74.lokyr.bench-b.docktile"
            )
            # Each nested part signed again too, each of its own
            # entitlements, and the whole verifies.
            for code in (sleip, plugin / "Contents/MacOS/LokyrDockTile"):
                self.assertGreater(code.stat().st_mtime, 946684800, code)
            self.assertEqual(granted(app), {JIT: True})
            self.assertEqual(granted(sleip), {JIT: True})
            self.assertEqual(granted(plugin), {})
            subprocess.run(
                ["codesign", "--verify", "--deep", "--strict", str(app)],
                check=True, capture_output=True,
            )

    def test_a_notarized_copy_keeps_its_identifier_and_gets_its_home(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            app = root / "a/Lokyr.app"
            bundle(app, "io.github.sephiroth74.lokyr", "lokyr")
            sign(app, [], folder)
            before = (app / "Contents/Info.plist").read_bytes()
            with mock.patch.object(apart, "PLACE", root), \
                    mock.patch.object(apart, "notarized", return_value=True):
                apart.copy(app, "a")
            self.assertTrue((root / "home/a").is_dir())
            self.assertEqual((app / "Contents/Info.plist").read_bytes(), before)


@unittest.skipUnless(ON_MACOS, "the defaults are macOS's")
class Defaults(unittest.TestCase):
    # A domain of each process, so that tests run at once share none.
    DOMAIN = f"io.github.sephiroth74.lokyr.apart-test-{os.getpid()}"

    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        root = Path(self.folder.name)
        self.patches = [
            mock.patch.object(apart, "RELEASE", self.DOMAIN),
            mock.patch.object(apart, "BACKUP", root / "backup"),
            mock.patch.object(apart, "PLACE", root / "place"),
        ]
        for patch in self.patches:
            patch.start()

    def tearDown(self):
        subprocess.run(["defaults", "delete", self.DOMAIN], stderr=subprocess.DEVNULL)
        (Path.home() / f"Library/Preferences/{self.DOMAIN}.plist").unlink(missing_ok=True)
        for patch in self.patches:
            patch.stop()
        self.folder.cleanup()

    def write(self, key, value):
        subprocess.run(["defaults", "write", self.DOMAIN, key, "-string", value], check=True)

    def read(self):
        exported = subprocess.run(
            ["defaults", "export", self.DOMAIN, "-"], capture_output=True
        ).stdout
        return plistlib.loads(exported) if exported else {}

    def test_the_defaults_come_back_as_they_were_saved(self):
        self.write("SULastCheckTime", "before")
        apart.save()
        self.assertEqual(os.stat(apart.BACKUP).st_mode & 0o777, 0o700)
        self.assertEqual(os.stat(apart.saved()).st_mode & 0o777, 0o600)
        self.write("SULastCheckTime", "a copy's")
        self.write("SUEnableAutomaticChecks", "a copy's")
        apart.restore()
        self.assertEqual(self.read(), {"SULastCheckTime": "before"})
        self.assertFalse(apart.saved().exists())

    def test_defaults_that_were_none_are_none_again(self):
        subprocess.run(["defaults", "delete", self.DOMAIN], stderr=subprocess.DEVNULL)
        apart.save()
        self.write("SUHasLaunchedBefore", "a copy's")
        apart.restore()
        self.assertEqual(self.read(), {})
        self.assertFalse(apart.absent().exists())

    def test_a_backup_that_a_session_cut_off_left_is_given_back_first(self):
        self.write("SULastCheckTime", "before")
        apart.save()
        self.write("SULastCheckTime", "a copy's")
        # A second session of no restore between: the first's backup holds.
        apart.save()
        apart.restore()
        self.assertEqual(self.read(), {"SULastCheckTime": "before"})


if __name__ == "__main__":
    unittest.main()
