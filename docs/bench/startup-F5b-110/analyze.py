"""Where the startup's gap to ttybench's floor app goes, of the App Launch
traces of run.sh: each launch period's start and duration for Lokyr and
the floor app, and where Lokyr's main thread spends each period, of the
time profile's samples, by the frame of Lokyr's own executable nearest the
leaf, or else the leaf's library.

    python3 analyze.py [<reports' directory>]
"""
import collections
import os
import statistics as st
import sys
import xml.etree.ElementTree as ET

OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(
    os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "target", "bench", "startup-F5b-110")
COPIES = {"v160": "lokyr", "floor": "ttybench-floor"}
TRACES = range(1, 6)
ONGOING = 2**64 - 1


def table(path):
    """The rows of an exported table, each a dict of its columns'
    mnemonics to their elements, every element of a `ref` given as the
    element that it refers to."""
    if not os.path.exists(path) or os.path.getsize(path) == 0:
        return []
    root = ET.parse(path).getroot()
    schema = root.find(".//schema")
    if schema is None:
        return []
    names = [col.findtext("mnemonic") for col in schema.findall("col")]
    ids = {e.attrib["id"]: e for e in root.iter() if "id" in e.attrib}
    global DEREF
    DEREF = lambda e: ids.get(e.attrib["ref"], e) if "ref" in e.attrib else e
    out = []
    for row in root.iter("row"):
        out.append(dict(zip(names, [DEREF(c) for c in row])))
    return out


DEREF = lambda e: e


def of(rows, process):
    return [r for r in rows if r.get("process") is not None
            and r["process"].attrib.get("fmt", "").startswith(process + " ")]


def ms(e):
    return int(e.text) / 1e6


def periods(v, i):
    """The launch's time and each period's start and duration, ms."""
    base = f"{OUT}/trace-{v}-{i}"
    process = COPIES[v]
    launch = None
    for r in of(table(f"{base}-dyld-activity-interval.xml"), process):
        if r.get("type") is not None and r["type"].text == "Launch Executable":
            launch = ms(r["start"])
            break
    found = []
    for r in of(table(f"{base}-life-cycle-period.xml"), process):
        name = r["period"].attrib.get("fmt").replace("Initializing - ", "").replace("Launching - ", "")
        if any(name == n for n, _, _ in found):
            continue
        duration = int(r["duration"].text)
        found.append((name, ms(r["start"]), None if duration == ONGOING else duration / 1e6))
    out = {}
    for k, (name, start, duration) in enumerate(found):
        if duration is None and k + 1 < len(found):
            duration = found[k + 1][1] - start
        out[name] = (start, duration)
    return launch, out


def frame_of(stack, executable):
    """The frame of `executable` nearest the leaf, else the leaf's binary."""
    frames = [DEREF(f) for f in DEREF(stack).findall("frame")]

    def binary(f):
        b = f.find("binary")
        return DEREF(b).attrib.get("name") if b is not None else None

    for f in frames:
        if binary(f) == executable:
            return readable(f.attrib.get("name", "?"))
    if frames:
        return f"[{binary(frames[0])}] {readable(frames[0].attrib.get('name', '?'))[:60]}"
    return "?"


import re


def readable(name):
    """A Rust symbol of the v0 mangling, `_RNv…`, as its last two names,
    as `app::open_window_running`; any other as it is."""
    if not name.startswith("_R"):
        return name
    names = []
    at = 0
    for m in re.finditer(r"(\d+)", name):
        if m.start() < at:
            continue
        n = int(m.group(1))
        word = name[m.end():m.end() + n]
        if len(word) == n and re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", word):
            names.append(word)
            at = m.end() + n
    return "::".join(names[-2:]) if names else name


def lokyr_frames(stack):
    """The names of Lokyr's own frames of a stack, but the message sends'
    wrappers, which every call into AppKit goes through."""
    out = []
    for f in DEREF(stack).findall("frame"):
        f = DEREF(f)
        b = f.find("binary")
        if b is None or DEREF(b).attrib.get("name") != "lokyr":
            continue
        name = f.attrib.get("name", "?")
        if name.startswith("__invoke") or "{{closure}}" in name:
            continue
        out.append(readable(name))
    return out


def windows(launch, ps):
    """The main thread's windows of the launch, from dyld's launch to the
    foreground."""
    def at(name):
        return ps.get(name, (None, None))[0]
    will, scene, did, fg = (at("applicationWillFinishLaunching()"), at("AppKit Scene Creation"),
                            at("applicationDidFinishLaunching()"), at("Foreground"))
    marks = [("before willFinishLaunching", launch, will or scene),
             ("scene creation", scene, did),
             ("didFinishLaunching", did, fg)]
    return [(n, a, b) for n, a, b in marks if a is not None and b is not None]


print("== each period's start from dyld's launch and its duration, ms: the mean of five traces")
summary = {}
for v in COPIES:
    starts = collections.defaultdict(list)
    durations = collections.defaultdict(list)
    for i in TRACES:
        launch, ps = periods(v, i)
        if launch is None:
            continue
        for name, (start, duration) in ps.items():
            starts[name].append(start - launch)
            if duration is not None:
                durations[name].append(duration)
    print(f"-- {v}")
    for name in starts:
        d = durations.get(name)
        print(f"  {name}: at {st.mean(starts[name]):.1f} (sd {st.pstdev(starts[name]):.1f})"
              + (f", {st.mean(d):.1f} long" if d else ""))
    summary[v] = {n: st.mean(s) for n, s in starts.items()}
if "Foreground" in summary.get("v160", {}) and "Foreground" in summary.get("floor", {}):
    print(f"\nthe foreground's gap: {summary['v160']['Foreground'] - summary['floor']['Foreground']:.1f} ms")

print("\n== Lokyr's main thread in each window, its samples of the five traces, 1 ms each of the CPU")
counts = collections.defaultdict(collections.Counter)
inclusive = collections.defaultdict(collections.Counter)
totals = collections.Counter()
for i in TRACES:
    launch, ps = periods("v160", i)
    if launch is None:
        continue
    ws = windows(launch, ps)
    rows = of(table(f"{OUT}/trace-v160-{i}-time-profile.xml"), "lokyr")
    seen = set()
    for r in rows:
        if r.get("thread") is None or not r["thread"].attrib.get("fmt", "").startswith("Main Thread"):
            continue
        # A sample's row comes twice in the export, one of no backtrace.
        stack = r.get("stack")
        if stack is None or DEREF(stack).tag not in ("backtrace", "tagged-backtrace") or r["time"].text in seen:
            continue
        seen.add(r["time"].text)
        t = ms(r["time"])
        for name, a, b in ws:
            if a <= t < b:
                counts[name][frame_of(stack, "lokyr")] += 1
                for f in set(lokyr_frames(stack)):
                    inclusive[name][f] += 1
                totals[name] += 1
for name, c in counts.items():
    print(f"-- {name}: {totals[name]} samples")
    print("   of Lokyr's functions, each sample counted in every function on its stack:")
    shown = 0
    for frame, n in inclusive[name].most_common():
        # The run loop's and the launch's frames, on every sample, tell nothing.
        if n >= totals[name] - 1:
            continue
        print(f"  {n:4d}  {frame[:140]}")
        shown += 1
        if shown == 30:
            break
    print("   of the frame nearest the leaf, Lokyr's or else its library's:")
    for frame, n in c.most_common(12):
        print(f"  {n:4d}  {frame[:140]}")


print("\n== Lokyr's main thread's system calls in didFinishLaunching, ms a trace")
calls = collections.Counter()
waits = collections.Counter()
traced = 0


def chain(stack):
    return [n for n in lokyr_frames(stack) if "send" not in n]


for i in TRACES:
    launch, ps = periods("v160", i)
    if launch is None:
        continue
    did = ps.get("applicationDidFinishLaunching()", (None,))[0]
    fg = ps.get("Foreground", (None,))[0]
    rows = of(table(f"{OUT}/trace-v160-{i}-syscall.xml"), "lokyr")
    if did is None or fg is None or not rows:
        continue
    traced += 1
    for r in rows:
        if not r["thread"].attrib.get("fmt", "").startswith("Main Thread"):
            continue
        start = ms(r["start"])
        if not did <= start < fg:
            continue
        duration = int(r["duration"].text) / 1e6
        call = r["call"].attrib.get("fmt")
        calls[call] += duration
        stack = r.get("backtrace")
        frames = chain(stack) if stack is not None and DEREF(stack).tag != "sentinel" else []
        if duration >= 0.05:
            waits[(call, " < ".join(frames[:3]) or "(no frame of Lokyr's)")] += duration
if traced:
    print(f"of {traced} traces; by call:")
    for call, v in calls.most_common(10):
        print(f"  {v / traced:6.1f}  {call}")
    print("by call and Lokyr's three innermost frames, calls of 50 µs or more:")
    for (call, frames), v in waits.most_common(25):
        print(f"  {v / traced:6.1f}  {call}  {frames[:150]}")
