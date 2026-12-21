#!/usr/bin/env python3
"""A release's measures in tiers, of ttybench's sessions, A against B, the
two copies that `just bench-prepare` puts in /tmp/lokyr/ttybench.

Every release runs the quick check first, `ab/check`, which stops the
session there, to be fixed before anything else runs, of a run that
failed, a budget that B or its change breaks or that could not be judged,
a change of too few runs to tell, or a release measure of
`releases.json` that B makes worse past its tolerance. A's own budgets,
and a change beyond the noise within what a release tells, are told and
stop nothing. Then the steps that
the release's changes touch, each named, as the README's table of the
areas tells: a minor's steps and its new features' scenarios, a patch's
steps alone. Every step goes into one folder, of a summary of the steps
that ran, their cycles and their lengths, against the tier's aim.

    release.py patch 4-output 3-latency
    release.py minor 1-start 2-idle 5-scroll scenarios/triggers
    release.py patch --dry-run            the steps and their lengths alone
    release.py patch 4-output --go-on     past the check's findings
    release.py patch 4-output --trial     every step of a cycle and a round

`--trial` runs the tier end to end of a cycle and a round of each tool, as
`ab/dry` does, to check the copies, the steps and the summary before the
measures; its figures tell nothing, and the check's findings stop nothing.

The candidate's startup at rest is a session of its own, run from a
terminal of the Mac at rest: `candidate/run.sh`.
"""

import itertools
import json
import os
import subprocess
import sys
import time
from pathlib import Path

SESSIONS = Path(__file__).resolve().parent
sys.path.insert(0, str(SESSIONS.parent))
import releases  # noqa: E402

sys.path.insert(0, str(SESSIONS))
import ttybench_version  # noqa: E402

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


def number(value, limits=()):
    """`value` of three significant digits, or of as many more as tell it
    apart from each of `limits`, so that a value just past a limit never
    reads as the limit itself."""
    for digits in range(3, 18):
        text = f"{value:.{digits}g}"
        if all(float(text) != limit for limit in limits):
            return text
    return repr(value)


def signed(value, limits=()):
    return ("+" if value > 0 else "") + number(value, limits)


def of_unit(text, unit):
    return f"{text} {unit}" if unit else text


def limits_of(report, judgement):
    """The numbers of the budget that `judgement` judged: its limits of a
    value, and of a change its shares, in percent."""
    budgets = report.get("budgets") or []
    place = judgement.get("budget")
    if not isinstance(place, int) or not 1 <= place <= len(budgets):
        return [], []
    values, shares = [], []
    for key in ("at-most", "at-least", "change-at-most", "change-at-least"):
        limit = budgets[place - 1].get(key)
        if isinstance(limit, (int, float)):
            values.append(float(limit))
        elif isinstance(limit, str) and limit.strip().endswith("%"):
            try:
                shares.append(float(limit.strip()[:-1]))
            except ValueError:
                pass
    return values, shares


def judged_text(report, judgement):
    """A judgement's value in its group's unit, of a change its share too,
    of as many digits as tell it from its budget's limits."""
    value = judgement.get("value")
    if not isinstance(value, (int, float)):
        return "no value"
    groups = report.get("groups") or []
    at = judgement.get("group")
    unit = groups[at].get("unit") or "" if isinstance(at, int) and 0 <= at < len(groups) else ""
    values, shares = limits_of(report, judgement)
    if judgement.get("terminal") is not None:
        return of_unit(number(value, values), unit)
    text = of_unit(signed(value, values), unit)
    percent = judgement.get("percent")
    if isinstance(percent, (int, float)):
        text += f", {signed(percent, shares)} %"
    return text


def sides(report):
    ab = report.get("ab") or {}
    return ab.get("a"), ab.get("b")


def own_judgements(report):
    """The judgements of B and of its change from A: A's tell how A
    measures now, the release before as it was released, not B."""
    a, _ = sides(report)
    return [j for j in report.get("judgements") or [] if a is None or j.get("terminal") != a]


def judgement_line(report, judgement):
    a, b = sides(report)
    terminal = judgement.get("terminal")
    who = terminal or (f"{b} against {a}" if a else "every terminal")
    metric = f"{judgement['metric']} {judgement.get('stat') or ''}".strip()
    if judgement.get("held") is False:
        return f"budget past: {metric}, {who}, {judged_text(report, judgement)} of {judgement.get('limit')}"
    return f"budget not judged: {metric}, {who}: {judgement.get('note') or 'no value'}"


def release_changes(report, measures):
    """Of each release measure that names a record of the report, A's and
    B's values of its statistic: (measure, group, before, after)."""
    a, b = sides(report)
    if not (a and b):
        return []
    found = []
    for measure in measures:
        spec = measure.get("ttybench")
        if not spec:
            continue
        stat = spec.get("stat", "median")
        for group in report.get("groups") or []:
            if not releases.matches(group, spec):
                continue
            rows = {row["terminal"]: row.get("summary") or {} for row in group.get("rows") or []}
            if stat in rows.get(a, {}) and stat in rows.get(b, {}):
                found.append((measure, group, rows[a][stat], rows[b][stat]))
    return found


def findings(report, measures=(), trial=False):
    """What stops a release's session in its quick check's `report`, a
    line each: a run that failed or a record missing, a budget that B or
    its change broke or that could not be judged, a change of too few runs
    to tell, and a release measure of `measures` that B made worse past
    its tolerance. A trial's single cycle tells no change, of too few runs
    each."""
    a, b = sides(report)
    groups = report.get("groups") or []
    lines, told = [], set()
    for entry in report.get("unmeasured") or []:
        why = (entry.get("why") or "").strip().splitlines()
        lines.append(f"not measured: {entry['tool']} of {entry['terminal']}, cycle {entry.get('cycle')}, "
                     f"{entry.get('status')}" + (f": {why[-1]}" if why else ""))
        told.add((entry["tool"], entry["terminal"]))
    for group in groups:
        if not (a and b) or group.get("change"):
            continue
        present = {row["terminal"] for row in group.get("rows") or []}
        present |= {skip["terminal"] for skip in group.get("skipped") or []}
        for terminal in (a, b):
            if terminal not in present and (group["tool"], terminal) not in told:
                told.add((group["tool"], terminal))
                lines.append(f"no record: {group['tool']} of {terminal}")
    for judgement in own_judgements(report):
        if judgement.get("held") is not True:
            lines.append(judgement_line(report, judgement))
    if not trial:
        few = {}
        for group in groups:
            if (group.get("change") or {}).get("verdict") == "too-few":
                few.setdefault(group["tool"], []).append(group["metric"])
        for tool, metrics in few.items():
            lines.append(f"too few runs to tell A from B: {tool}'s {', '.join(dict.fromkeys(metrics))}")
    for measure, group, before, after in release_changes(report, measures):
        if releases.worse(measure, before, after):
            unit = measure.get("unit", "")
            if "tolerance_pct" in measure:
                change = f"{signed((after - before) / abs(before) * 100)} %" if before else "of none before"
                tolerance = f"{measure['tolerance_pct']} %"
            else:
                tolerance = measure.get("tolerance", 0)
                change = of_unit(signed(after - before, [tolerance, -tolerance]), unit)
                tolerance = of_unit(number(tolerance), unit)
            lines.append(f"worse: {measure['id']}, {of_unit(number(before), unit)} then "
                         f"{of_unit(number(after), unit)}, {change}, past its tolerance of {tolerance}")
    return lines


def notes(report, measures=()):
    """What the quick check's `report` tells that stops nothing, a line
    each: A's own budgets that it broke, as a Mac that was not at rest
    breaks them, and a change beyond the noise that no release measure
    holds, or that one holds within its tolerance."""
    a, b = sides(report)
    lines = []
    for judgement in report.get("judgements") or []:
        if a and judgement.get("terminal") == a and judgement.get("held") is False:
            lines.append(f"A's own {judgement_line(report, judgement)}")
    held = {id(group) for _, group, _, _ in release_changes(report, measures)}
    for group in report.get("groups") or []:
        change = group.get("change") or {}
        if change.get("verdict") != "worse":
            continue
        unit = group.get("unit") or ""
        within = " (within its release measure's tolerance)" if id(group) in held else ""
        lines.append(f"worse beyond the noise{within}: {group['tool']} {group['metric']}, "
                     f"{of_unit(number(change['a']), unit)} then {of_unit(number(change['b']), unit)}")
    return lines


def cycles_of(session, folder):
    """The cycles that a step of the file `session` ran, of how many, and
    why it stopped, if."""
    text = session.read_text()
    cycles = 1
    for line in text.splitlines():
        if line.startswith("cycles"):
            cycles = int(line.split("=", 1)[1].split("#")[0])
    stopped = read_json(folder / "stopped.json")
    if stopped:
        return f"{stopped['cycle']} of {cycles}, stopped: {stopped['why']}"
    return f"{cycles} of {cycles}"


def budgets_of(report):
    """B's budgets and its change's, of a step's `report`: how many held,
    how many it broke, and how many could not be judged."""
    if not report:
        return "no report"
    judged = own_judgements(report)
    held = sum(1 for j in judged if j.get("held") is True)
    past = sum(1 for j in judged if j.get("held") is False)
    unjudged = len(judged) - held - past
    missing = len(report.get("unmeasured") or [])
    text = f"{held} held, {past} past" if judged else "none"
    if unjudged:
        text += f", {unjudged} not judged"
    if missing:
        text += f", {missing} {'run' if missing == 1 else 'runs'} not measured"
    return text


def fresh_folder(parent, name):
    """A new folder `name` in `parent`, or `name-2`, `name-3`… where one of
    that name is there, as of two sessions started in the same minute."""
    parent.mkdir(parents=True, exist_ok=True)
    for count in itertools.count(1):
        folder = parent / (name if count == 1 else f"{name}-{count}")
        try:
            folder.mkdir()
            return folder
        except FileExistsError:
            continue


def trial_of(name, folder):
    """The session `name` of a cycle and a round of each tool, written in
    `folder`, its terminals' file named by its whole path, of no wait for a
    quiet Mac, as a trial measures nothing worth one."""
    source = SESSIONS / f"{name}.toml"
    lines = []
    quiet = False
    for line in source.read_text().splitlines():
        key = line.split("=", 1)[0].strip()
        if key == "[quiet]":
            quiet = True
            lines += [line, "wait = false"]
            continue
        if quiet and key == "wait":
            continue
        if key.startswith("["):
            quiet = False
        if key == "cycles":
            line = "cycles = 1"
        elif key == "rounds":
            line = "rounds = 1"
        elif key == "season":
            line = "season = 2"
        elif key == "terminals-file":
            given = line.split("=", 1)[1].strip().strip('"')
            line = f'terminals-file = "{(source.parent / given).resolve()}"'
        lines.append(line)
    if "wait = false" not in lines:
        lines += ["", "[quiet]", "wait = false"]
    folder.mkdir(parents=True, exist_ok=True)
    trial = folder / f"{name.replace('/', '-')}.toml"
    trial.write_text("\n".join(lines) + "\n")
    return trial


def run_step(ttybench, name, session, folder, log, trial):
    """Runs the session `name` of its file `session` into `folder`, its
    minutes and its status added to `log`."""
    length = "a cycle, a round of each tool" if trial else f"{length_of(name)} minutes at most"
    print(f"\n== {name}: {area_of(name)}, {length}", flush=True)
    start = time.monotonic()
    status = subprocess.call([ttybench, "run", str(session), "--folder", str(folder)])
    log.append((name, session, folder, (time.monotonic() - start) / 60, status))


def summary(tier, release_folder, log, started, ended, trial, found=None, stopped=False, told=None):
    aim = AIMS[tier]
    total = sum(minutes for _, _, _, minutes, _ in log)
    span = (f"From {time.strftime('%Y-%m-%d %H:%M', time.localtime(started))} to "
            f"{time.strftime('%H:%M', time.localtime(ended))}: {total:.0f} minutes of steps")
    if trial:
        span += ", a trial of a cycle and a round of each tool, whose figures tell nothing."
    else:
        span += f", {'within' if total <= aim else 'past'} a {tier}'s aim of {aim}."
    lines = [
        f"# A {tier}'s {'trial' if trial else 'measures'}",
        "",
        span,
        "",
        "| Step | Its area | Cycles | Minutes | Budgets | Runs |",
        "|---|---|---|---:|---|---|",
    ]
    for name, session, folder, minutes, status in log:
        report = read_json(folder / "report.json")
        runs = "all ended well" if status == 0 else f"some failed: `ttybench run --resume {folder}`"
        lines.append(f"| {name} | {area_of(name)} | {cycles_of(session, folder)} | {minutes:.1f} | "
                     f"{budgets_of(report)} | {runs} |")
    if found:
        heading = "The quick check stopped the session:" if stopped else "The quick check found these, and the steps ran on:"
        lines += ["", heading, ""] + [f"- {line}" for line in found]
    if told:
        lines += ["", "The quick check told these, which stop nothing:", ""] + [f"- {line}" for line in told]
    text = "\n".join(lines) + "\n"
    (release_folder / "release.md").write_text(text)
    return text


def main(argv):
    args = [arg for arg in argv if not arg.startswith("--")]
    flags = {arg for arg in argv if arg.startswith("--")}
    unknown = flags - {"--dry-run", "--go-on", "--trial"}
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
    trial = "--trial" in flags
    planned = [CHECK] + steps
    most = sum(length_of(name) for name in planned)
    print(f"a {tier}'s {'trial' if trial else 'measures'}, A against B: {', '.join(planned)}")
    if trial:
        print("a cycle and a round of each tool, some minutes a step; leave the Mac alone while they run")
    else:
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
    told = ttybench_version.check(ttybench)
    if told is not None:
        print(f"release.py: {told}", file=sys.stderr)
        return 2
    TEMPORARY.mkdir(parents=True, exist_ok=True)
    os.environ.setdefault("TMPDIR", f"{TEMPORARY}/")
    started = time.time()
    kind = f"{tier}-trial" if trial else tier
    release_folder = fresh_folder(PLACE / "sessions", f"{kind}-{time.strftime('%Y-%m-%d-%H%M')}")
    measures = (read_json(Path(releases.DATA)) or {}).get("measures", [])

    def session_of(name):
        if trial:
            return trial_of(name, release_folder / "trial")
        return SESSIONS / f"{name}.toml"

    # The display kept on while the steps run, until this ends; the
    # release's defaults, which a notarized copy writes into, given back as
    # it ends, however it ends.
    apart = [sys.executable, str(SESSIONS / "apart.py")]
    subprocess.run([*apart, "save"], check=True)
    awake = subprocess.Popen(["caffeinate", "-d", "-w", str(os.getpid())])
    log = []
    try:
        run_step(ttybench, CHECK, session_of(CHECK), release_folder / "check", log, trial)
        report = read_json(release_folder / "check" / "report.json")
        if report is None:
            print("release.py: the quick check wrote no report", file=sys.stderr)
            return 1
        found, told = findings(report, measures, trial), notes(report, measures)
        status = log[-1][4]
        if status != 0:
            found.append(f"the quick check's `ttybench run` ended of {status}")
        if found and not trial and "--go-on" not in flags:
            text = summary(tier, release_folder, log, started, time.time(), trial, found, stopped=True,
                           told=told)
            print("\n" + text)
            print("release.py: the quick check found these: fix them, then measure again; "
                  "`--go-on` runs the steps past them")
            return 1
        for name in steps:
            run_step(ttybench, name, session_of(name), release_folder / name.replace("/", "-"), log, trial)
    finally:
        awake.terminate()
        subprocess.run([*apart, "restore"])
    print("\n" + summary(tier, release_folder, log, started, time.time(), trial, found, told=told))
    if trial:
        print(f"each step's report in {release_folder}; a trial's figures go into no table")
    else:
        print(f"each step's report in {release_folder}; `just bench-import <release> <before> <report> "
              f"{release_folder}/ab-*` gives releases.json its values")
    failed = [name for name, _, _, _, status in log if status != 0]
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
