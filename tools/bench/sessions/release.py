#!/usr/bin/env python3
"""A release's measures in tiers, of ttybench's sessions, A against B, the
two copies that `just bench-prepare` puts in /tmp/lokyr/ttybench.

Every release runs the quick check first, `ab/check`: a budget that it
breaks, or a measure that it finds worse beyond its noise, stops the
session there, to be fixed before anything else runs. Then the steps that
the release's changes touch, each named, as the README's table of the
areas tells: a minor's steps and its new features' scenarios, a patch's
steps alone. Every step goes into one folder, of a summary of the steps
that ran, their cycles and their lengths, against the tier's aim.

    release.py patch 4-output 3-latency
    release.py minor 1-start 2-idle 5-scroll scenarios/triggers
    release.py patch --dry-run            the steps and their lengths alone
    release.py patch 4-output --go-on     past the check's findings

The candidate's startup at rest is a session of its own, run from a
terminal of the Mac at rest: `candidate/run.sh`.
"""

import json
import os
import subprocess
import sys
import time
from pathlib import Path

SESSIONS = Path(__file__).resolve().parent
PLACE = Path("/tmp/lokyr/ttybench")
# The tools' temporary files, as Instruments' traces, where the Mac's
# antivirus scans them not.
TEMPORARY = Path("/tmp/lokyr/ttybench-tmp")
# Each tier's aim, in minutes, of every step but the candidate's startup.
AIMS = {"patch": 30, "minor": 60}
CHECK = "ab/check"
# Each step's area of the app's changes and its length at most, in
# minutes, of every cycle: a step of budgets may stop sooner, once they
# are decided.
STEPS = {
    "ab/check": ("the quick check: rest, memory, latency, a frame on the CPU, output", 7),
    "ab/1-start": ("the start, the bundle and the dependencies; the memory", 13),
    "ab/1-first-frame": ("the renderer's first frame", 6),
    "ab/2-idle": ("what runs at rest: timers, watches, threads, plugins", 7),
    "ab/3-latency": ("the keys, the input and a key's frame", 7),
    "ab/4-output": ("the VT core and the session's output", 5),
    "ab/4-output-large": ("the output's frames in a large window", 2),
    "ab/5-scroll": ("the renderer and a frame's work", 9),
    "ab/6-motion": ("the window's drags, resizes and pacing", 10),
}
DRY = "ab/dry"


def name_of(step):
    """The session's name of `step`: `4-output` of the A/B's, or as it is,
    such as `scenarios/triggers`."""
    step = step.removesuffix(".toml")
    return step if "/" in step else f"ab/{step}"


def length_of(name):
    """A step's length at most, in minutes, of its file's first line where
    the table has it not."""
    if name in STEPS:
        return STEPS[name][1]
    first = (SESSIONS / f"{name}.toml").read_text().split("\n", 1)[0]
    words = first.replace(",", " ").split()
    for at, word in enumerate(words[:-1]):
        if word == "about" and words[at + 1].isdigit():
            return int(words[at + 1])
    return 10


def area_of(name):
    if name in STEPS:
        return STEPS[name][0]
    if name.startswith("scenarios/"):
        return f"the feature's scenario, {name.split('/', 1)[1]}"
    return "named by hand"


def read_json(path):
    try:
        return json.loads(path.read_text())
    except (OSError, json.JSONDecodeError):
        return None


def findings(report):
    """The budgets that a report's session broke, and its measures that
    its A/B found worse beyond the noise, a line each."""
    lines = []
    for judgement in report.get("judgements", []):
        if judgement.get("held") is False:
            lines.append(f"budget past: {judgement['metric']}, {judgement.get('terminal') or 'B against A'}, "
                         f"{judgement.get('value')} of {judgement['limit']}")
    for group in report.get("groups", []):
        change = group.get("change") or {}
        if change.get("verdict") == "worse":
            lines.append(f"worse: {group['tool']} {group['metric']}, {change['a']:.3g} then "
                         f"{change['b']:.3g}, interval {change['interval'][0]:.3g} … {change['interval'][1]:.3g}")
    return lines


def cycles_of(name, folder):
    """The cycles that a step ran, of how many, and why it stopped, if."""
    text = (SESSIONS / f"{name}.toml").read_text()
    cycles = 1
    for line in text.splitlines():
        if line.startswith("cycles"):
            cycles = int(line.split("=", 1)[1].split("#")[0])
    stopped = read_json(folder / "stopped.json")
    if stopped:
        return f"{stopped['cycle']} of {cycles}, stopped: {stopped['why']}"
    return f"{cycles} of {cycles}"


def budgets_of(report):
    if not report:
        return "no report"
    judged = report.get("judgements", [])
    held = sum(1 for j in judged if j.get("held") is True)
    past = sum(1 for j in judged if j.get("held") is False)
    if not judged:
        return "none"
    return f"{held} held, {past} past"


def run_step(ttybench, name, folder, log):
    """Runs the session `name` into `folder`, its minutes and its status
    added to `log`."""
    print(f"\n== {name}: {area_of(name)}, {length_of(name)} minutes at most", flush=True)
    start = time.monotonic()
    status = subprocess.call([ttybench, "run", str(SESSIONS / f"{name}.toml"), "--folder", str(folder)])
    log.append((name, folder, (time.monotonic() - start) / 60, status))


def summary(tier, release_folder, log, started, ended, stopped_by=None):
    aim = AIMS[tier]
    total = sum(minutes for name, _, minutes, _ in log)
    lines = [
        f"# A {tier}'s measures",
        "",
        f"From {time.strftime('%Y-%m-%d %H:%M', time.localtime(started))} to "
        f"{time.strftime('%H:%M', time.localtime(ended))}: {total:.0f} minutes of steps, "
        f"{'within' if total <= aim else 'past'} a {tier}'s aim of {aim}.",
        "",
        "| Step | Its area | Cycles | Minutes | Budgets | Runs |",
        "|---|---|---|---:|---|---|",
    ]
    for name, folder, minutes, status in log:
        report = read_json(folder / "report.json")
        runs = "all ended well" if status == 0 else f"some failed: `ttybench run --resume {folder}`"
        lines.append(f"| {name} | {area_of(name)} | {cycles_of(name, folder)} | {minutes:.1f} | "
                     f"{budgets_of(report)} | {runs} |")
    if stopped_by:
        lines += ["", "The quick check stopped the session:", ""] + [f"- {line}" for line in stopped_by]
    text = "\n".join(lines) + "\n"
    (release_folder / "release.md").write_text(text)
    return text


def main(argv):
    args = [arg for arg in argv if not arg.startswith("--")]
    flags = {arg for arg in argv if arg.startswith("--")}
    unknown = flags - {"--dry-run", "--go-on"}
    if not args or args[0] not in AIMS or unknown:
        print(__doc__.strip().split("\n\n")[2], file=sys.stderr)
        return 2
    tier, steps = args[0], [name_of(step) for step in args[1:]]
    for name in steps:
        if not (SESSIONS / f"{name}.toml").exists():
            print(f"release.py: no session {name} in {SESSIONS}", file=sys.stderr)
            return 2
        if name in (CHECK, DRY):
            print(f"release.py: {name} is the session's own, not a step to name", file=sys.stderr)
            return 2
    planned = [CHECK] + steps
    most = sum(length_of(name) for name in planned)
    print(f"a {tier}'s measures, A against B: {', '.join(planned)}")
    print(f"{most} minutes at most, a {tier}'s aim {AIMS[tier]}; leave the Mac alone while they run")
    if most > AIMS[tier]:
        print("release.py: the steps may take past the aim: name fewer, or let their budgets stop them sooner")
    if "--dry-run" in flags:
        return 0
    for copy in ("a", "b"):
        if not (PLACE / copy / "Lokyr.app").is_dir():
            print(f"release.py: no {PLACE / copy / 'Lokyr.app'}: `just bench-prepare <a> <b>` first",
                  file=sys.stderr)
            return 2
    ttybench = os.environ.get("TTYBENCH", "ttybench")
    TEMPORARY.mkdir(parents=True, exist_ok=True)
    os.environ.setdefault("TMPDIR", f"{TEMPORARY}/")
    started = time.time()
    release_folder = PLACE / "sessions" / f"{tier}-{time.strftime('%Y-%m-%d-%H%M')}"
    release_folder.mkdir(parents=True)
    # The display kept on while the steps run, until this ends.
    awake = subprocess.Popen(["caffeinate", "-d", "-w", str(os.getpid())])
    log = []
    try:
        run_step(ttybench, CHECK, release_folder / "check", log)
        report = read_json(release_folder / "check" / "report.json")
        if report is None:
            print("release.py: the quick check wrote no report", file=sys.stderr)
            return 1
        found = findings(report)
        if found and "--go-on" not in flags:
            text = summary(tier, release_folder, log, started, time.time(), found)
            print("\n" + text)
            print("release.py: the quick check found these: fix them, then measure again; "
                  "`--go-on` runs the steps past them")
            return 1
        for name in steps:
            run_step(ttybench, name, release_folder / name.replace("/", "-"), log)
    finally:
        awake.terminate()
    print("\n" + summary(tier, release_folder, log, started, time.time()))
    print(f"each step's report in {release_folder}; `just bench-import <release> <before> <report> "
          f"{release_folder}/ab-*` gives releases.json its values")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
