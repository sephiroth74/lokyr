"""The releases' benchmarks at a glance: from `docs/bench/releases.json`,
the summary at the top of `docs/bench/RELEASES.md`, the last release
against the one before as its own session measured it, and the charts of
each group of measures over the releases, in `docs/bench/releases/`.

    python3 tools/bench/releases.py            # writes them
    python3 tools/bench/releases.py --check    # fails where they differ

A release's session of ttybench gives its values to `releases.json`: of
each measure that names its `ttybench` record, the A/B's B's statistic is
the release's value, and A's its baseline.

    python3 tools/bench/releases.py --from <folder>... --release 1.5.0 \
        --against 1.4.0 --report ab-F5b-20.md [--dry-run]
"""
import json
import os
import re
import sys

import charts

BENCH = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "docs", "bench")
DATA = os.path.join(BENCH, "releases.json")
# How many releases the summary and the charts show, the last ones, of no
# build between two.
SHOWN = 8
PAGE = os.path.join(BENCH, "RELEASES.md")
START = "<!-- The summary and the charts, which tools/bench/releases.py writes from releases.json: edit those, not this. -->"
END = "<!-- The end of what tools/bench/releases.py writes. -->"
TABLE_START = "<!-- The table of every measure, which tools/bench/releases.py writes from releases.json's `table`: edit that, not this. -->"
TABLE_END = "<!-- The end of the table that tools/bench/releases.py writes. -->"
# The marks of a cell: better or worse than the release before beyond its
# rounds' spread, as the release's own session measured both, or past its
# budget; each a sign that reads without color.
MARKS = {"better": "▲", "worse": "▼", "over": "✖"}
SUPERSCRIPTS = str.maketrans("0123456789", "⁰¹²³⁴⁵⁶⁷⁸⁹")


def value_text(value, measure):
    unit = measure.get("unit", "")
    text = charts.number(value, measure.get("digits", 1))
    return f"{text} {unit}".strip() if unit and not unit.startswith("/") else f"{text}{unit}"


def tolerance_of(measure, before):
    """The change of `measure` from `before` that is none: its tolerance,
    or its share of `before`."""
    if "tolerance_pct" in measure:
        return abs(before) * measure["tolerance_pct"] / 100
    return measure.get("tolerance", 0)


def worse(measure, before, after):
    """Whether `after` is worse than `before` of `measure`, past its
    tolerance."""
    change, tolerance = after - before, tolerance_of(measure, before)
    return change > tolerance if measure["better"] == "lower" else change < -tolerance


def verdict(measure, before, after):
    """The change from `before` to `after` of `measure`, its share of its
    budget, and its verdict: over its budget, worse, better, or as before,
    a change within its tolerance being none."""
    lower = measure["better"] == "lower"
    budget = measure.get("budget")
    over = budget is not None and (after > budget if lower else after < budget)
    change, tolerance = after - before, tolerance_of(measure, before)
    better = (change < -tolerance) if lower else (change > tolerance)
    if over:
        return "❌ Over its budget"
    if worse(measure, before, after):
        return "⚠️ Worse, within its budget" if budget is not None else "⚠️ Worse"
    if better:
        return "✔ Better"
    return "✔ As before"


def change_text(measure, before, after):
    change = after - before
    digits = measure.get("digits", 1)
    sign = "+" if change > 0 else "−" if change < 0 else "±"
    amount = charts.number(abs(change), digits)
    unit = measure.get("unit", "")
    amount = f"{amount} {unit}".strip() if unit and not unit.startswith("/") else f"{amount}{unit}"
    if before:
        return f"{sign}{amount}, {sign}{abs(change) / abs(before) * 100:.0f} %"
    return f"{sign}{amount}"


def budget_text(measure, after):
    budget = measure.get("budget")
    if budget is None:
        return "—"
    sign = "≤" if measure["better"] == "lower" else "≥"
    unit = measure.get("unit", "")
    text = f"{sign} {budget:g}" + (unit if unit.startswith("/") else f" {unit}")
    if budget and measure["better"] == "lower":
        text += f", {after / budget * 100:.0f} % of it"
    return text


def summary(data):
    """The Markdown of the summary and of the charts' images."""
    releases = data["releases"]
    last = next(r for r in reversed(releases) if not r.get("build"))
    against = next(r for r in releases if r["id"] == last["against"])
    lines = [
        "## At a glance",
        "",
        f"{last['title']} against {against['title']}, both measured in {last['title']}'s session, "
        f"[{last['report'][:-3]}]({last['report']}), but a measure that names another: each measure's "
        "change, the share of its budget, "
        "the best of the other terminals, of [the comparison of 30 November and 1 December 2026](compare-F5b-153.md), "
        "and of [the window's motion](motion-F3-152.md) for a translucent window's, with Lokyr's own value of that "
        "session, and whether it is as before, better, or worse beyond its rounds' spread.",
        "",
        f"| Measure | {against['title']} | {last['title']} | Change | Budget | The best of the others | |",
        "|---|---|---|---|---|---|---|",
    ]
    for measure in data["measures"]:
        after = measure["values"].get(last["id"])
        before = measure.get("baseline", {}).get(last["id"])
        if after is None or before is None:
            continue
        reference = reference_of(measure)
        best = reference["label"] if reference else "—"
        name = measure["name"]
        session = measure.get("sessions", {}).get(last["id"])
        if session:
            name += f", of [{session['title']}]({session['report']})'s session"
        lines.append(f"| {name} | {value_text(before, measure)} | {value_text(after, measure)} | "
                     f"{change_text(measure, before, after)} | {budget_text(measure, after)} | {best} | "
                     f"{verdict(measure, before, after)} |")
    untaken = not_taken(data, last)
    if untaken:
        lines += ["", f"Left out of {last['title']}'s measures, each of the last release that took it: "
                  + "; ".join(untaken) + "."]
    lines += ["", "The latency's budgets, 2 refreshes at the p50 and 4.5 at the p99, set of a display at 120 Hz, "
              "are of these sessions' 60 Hz here: 33.3 and 75 ms. The throughput's of `cat` is the fastest of "
              "the other terminals less 10 %, of [the comparison of 30 November and 1 December 2026](compare-F5b-153.md): Ghostty's 316.4 MiB/s.",
              "", "## Over the releases", "",
              "Each measure over the last eight releases, a dot of each release, its budget a dashed line, and the best of the other terminals a dotted one, of "
              "[the comparison of 30 November and 1 December 2026](compare-F5b-153.md), and of [the window's motion](motion-F3-152.md) for a translucent window's, "
              "measured once of their versions then, by ttybench as the releases' sessions, Lokyr's own value of that session beside it; "
              "of the columns of [the table](#every-measure): different sessions, which compare "
              "within a few percent alone. A panel without a dashed line has no budget, as `seq`'s, SGR's, "
              "CJK's, a frame's and the window's motion; without a dotted one, no other terminal was measured of it.", ""]
    for chart in data["charts"]:
        subtitle = chart["subtitle"][0].lower() + chart["subtitle"][1:]
        lines.append(f"![{chart['title']}: {subtitle}]({chart['file']})")
        lines.append("")
    return "\n".join(lines).rstrip() + "\n"


def not_taken(data, last):
    """The measures of ttybench's records that the release `last` did not
    take, of a value of an earlier release shown, each of the last release
    that took it, as `A drag of the window (1.6.2)`."""
    shown = [r for r in data["releases"] if not r.get("build")]
    before = shown[:shown.index(last)]
    untaken = []
    for measure in data["measures"]:
        if "ttybench" not in measure or last["id"] in measure.get("values", {}):
            continue
        took = next((r for r in reversed(before) if r["id"] in measure.get("values", {})), None)
        if took:
            untaken.append(f"{measure['name']} ({took['title']})")
    return untaken


def reference_of(measure):
    """The line of the best of the other terminals of `measure`, if it has
    one: its value, and its label, of Lokyr's own value of the same session
    where the releases' sessions measure otherwise."""
    reference = measure.get("reference")
    if not reference:
        return None
    label = f"{reference['name']} {reference['value']:g}"
    if "lokyr" in reference:
        label += f", Lokyr {reference['lokyr']:g} then"
    return {"value": reference["value"], "label": label}


def reference_pair(series):
    """The label of a panel's references of two series, of one terminal:
    its name and both values, as `Ghostty 57 · 57.7`."""
    references = [m.get("reference") for m in series]
    if len(references) < 2 or not all(references):
        return None
    return f"{references[0]['name']} " + " · ".join(f"{r['value']:g}" for r in references)


def chart_files(data):
    """Each chart's path and its SVG."""
    releases = data["releases"]
    columns = [(r["label"], bool(r.get("build")), r.get("report")) for r in releases]
    measures = {m["id"]: m for m in data["measures"]}
    files = {}
    for chart in data["charts"]:
        # From the first release that a measure of the chart has, as the
        # window's motion was first measured of 0.5.0.
        names = [name for panel in chart["panels"] for name in panel["series"]]
        held = [i for i, r in enumerate(releases)
                if any(r["id"] in measures[name]["values"] for name in names)]
        if not held:
            sys.exit(f"releases.py: {chart['file']}: no release shown has a value of its measures, "
                     f"{', '.join(names)}: name others in releases.json's `charts`")
        first, last = min(held), max(held)
        shown = releases[first:last + 1]
        panels = []
        for panel in chart["panels"]:
            series = [measures[name] for name in panel["series"]]
            panels.append({
                "title": panel["title"],
                "unit": series[0].get("unit", ""),
                "digits": series[0].get("digits", 1),
                "budget": series[0].get("budget"),
                "better": series[0].get("better", "lower"),
                "budget_label": series[0].get("budget_label"),
                "names": chart.get("legend", [None, None]),
                "series": [[m["values"].get(r["id"]) for r in shown] for m in series],
                "references": [reference_of(m) for m in series],
                "reference_label": reference_pair(series),
            })
        files[chart["file"]] = charts.trends(chart["title"], chart["subtitle"], columns[first:last + 1],
                                             panels, chart.get("legend")) + "\n"
    return files


def page(text, block, start_marker=START, end_marker=END):
    """`text`, RELEASES.md, with `block` between its markers."""
    start, end = text.index(start_marker) + len(start_marker), text.index(end_marker)
    return text[:start] + "\n\n" + block + "\n" + text[end:]


def cell_mark(row, release, shown, measures):
    """The mark of `row`'s cell of `release`, whose value shows as `shown`:
    past the row's limit, as its value shows; or better or worse, of the
    verdict of its measure against the release before in its own session;
    none as before, or of no measure."""
    limit = row.get("limit")
    number = re.match(r"[0-9]+(\.[0-9]+)?", shown)
    if limit and number:
        value = float(number.group())
        if value > limit["value"] if limit["better"] == "lower" else value < limit["value"]:
            return MARKS["over"]
    measure = measures.get(row.get("measure"))
    if not measure:
        return ""
    after, before = measure["values"].get(release), measure.get("baseline", {}).get(release)
    if after is None or before is None:
        return ""
    told = verdict(measure, before, after)
    if told.startswith("❌"):
        return MARKS["over"]
    if "Worse" in told:
        return MARKS["worse"]
    if "Better" in told:
        return MARKS["better"]
    return ""


def table(data):
    """The Markdown of the table of every measure, of `table`'s groups and
    rows, the releases' columns linked to their reports, and its notes
    numbered under it: a note of several rows of one release told once."""
    releases = data["releases"]
    measures = {m["id"]: m for m in data["measures"]}
    rows = [row for group in data["table"]["groups"] for row in group["rows"]]
    # Each note's number, of its release and text, in the order the cells
    # take them, and the rows that take it.
    numbers, notes = {}, []

    def numbered(release, text, name):
        key = (release, text)
        if key not in numbers:
            numbers[key] = len(notes) + 1
            notes.append([release, text, []])
        taken = notes[numbers[key] - 1][2]
        if name not in taken:
            taken.append(name)
        return f"\u00a0{str(numbers[key]).translate(SUPERSCRIPTS)}"

    lines = [
        "Each release's measures in its own session: ▲ better and ▼ worse than the release before, "
        "as that session measured both, beyond the rounds' spread; ✖ past the budget; — not measured; "
        "the numbers, the notes under the table.",
        "",
        "| Measure | Budget | " + " | ".join(f"[{r['label']}]({r['report']})" for r in releases) + " |",
        "|---|---|" + "---:|" * len(releases),
    ]
    for group in data["table"]["groups"]:
        lines.append(f"| **{group['title']}** | |" + " |" * len(releases))
        for row in group["rows"]:
            budget = row.get("budget", "")
            if isinstance(budget, list):
                budget = budget[0].replace(" ", "\u00a0") + numbered(None, budget[1], row["name"])
            else:
                budget = budget.replace(" ", "\u00a0")
            cells = []
            for release in releases:
                cell = row["cells"].get(release["id"], "—")
                shown, note = (cell[0], cell[1]) if isinstance(cell, list) else (cell, None)
                mark = cell_mark(row, release["id"], shown, measures)
                # A value, its sign and its note's number kept on one line.
                text = shown.replace(" ", "\u00a0") + (f"\u00a0{mark}" if mark else "")
                if note:
                    text += numbered(release["id"], note, row["name"])
                cells.append(text)
            lines.append(f"| {row['name']} | {budget} | " + " | ".join(cells) + " |")
    lines += ["", "Notes:", ""]
    for number, (release, text, names) in enumerate(notes, start=1):
        if release is None:
            told = f"The budget · {names[0]}: {text}"
        elif len(names) == 1:
            told = f"{release} · {names[0]}: {text}"
        else:
            told = f"{release}: {text}"
        lines.append(f"{number}. {told}.")
    return "\n".join(lines) + "\n"


def recent(data):
    """`data` of its last [`SHOWN`] releases alone, of no build."""
    releases = [r for r in data["releases"] if not r.get("build")]
    return {**data, "releases": releases[-SHOWN:]}


def matches(group, spec):
    """Whether the report's `group` holds the record that `spec`, a
    measure's `ttybench`, names: its tool, metric, the conditions that it
    names, and no feature but the one that it names."""
    conditions = group.get("conditions", {})
    wanted = spec.get("conditions", {})
    return (group["tool"] == spec["tool"]
            and group["metric"] == spec["metric"]
            and all(conditions.get(key) == value for key, value in wanted.items())
            and group.get("feature") == spec.get("feature"))


def from_sessions(data, reports, release, against, report):
    """Gives `data` the values of `release`, of the A/B of the ttybench
    sessions' `reports`, each a session's `report.json`: of each measure
    that names its record, B's statistic its value and A's its baseline,
    and the release's entry, against `against`, of its `report`. The lines
    that tell what it took, and what it did not."""
    told = []
    for measure in data["measures"]:
        spec = measure.get("ttybench")
        if not spec:
            told.append(f"{measure['id']}: of no ttybench record, left as it is")
            continue
        found = []
        for session in reports:
            ab = session.get("ab")
            if not ab:
                continue
            for group in session["groups"]:
                if not matches(group, spec):
                    continue
                rows = {row["terminal"]: row["summary"] for row in group["rows"]}
                if ab["a"] in rows and ab["b"] in rows:
                    stat = spec.get("stat", "median")
                    found.append((session["session"], rows[ab["a"]][stat], rows[ab["b"]][stat]))
        if len(found) > 1:
            raise ValueError(f"{measure['id']}: {len(found)} sessions hold its record: "
                             + ", ".join(name for name, _, _ in found))
        if not found:
            told.append(f"{measure['id']}: no session holds its record")
            continue
        name, before, after = found[0]
        # Two decimals past the measure's own, as the reports' figures.
        places = measure.get("digits", 1) + 2
        before, after = round(before, places), round(after, places)
        measure.setdefault("values", {})[release] = after
        measure.setdefault("baseline", {})[release] = before
        told.append(f"{measure['id']}: {before:g} then {after:g}, of {name}")
    if not any(entry["id"] == release for entry in data["releases"]):
        data["releases"].append({"id": release, "label": release, "title": release,
                                 "report": report, "against": against})
        told.append(f"the release {release}, against {against}, of {report}: added")
    return told


def import_sessions(argv):
    """`--from <folder>... --release <id> --against <id> --report <page>
    [--data <file>] [--dry-run]`: the release's values of its sessions."""
    options, folders, at = {}, [], 0
    while at < len(argv):
        arg = argv[at]
        if arg == "--from":
            at += 1
            while at < len(argv) and not argv[at].startswith("--"):
                folders.append(argv[at])
                at += 1
            continue
        if arg == "--dry-run":
            options["dry-run"] = True
        elif arg in ("--release", "--against", "--report", "--data") and at + 1 < len(argv):
            options[arg[2:]] = argv[at + 1]
            at += 1
        else:
            print(f"releases.py: {arg} is no option", file=sys.stderr)
            return 2
        at += 1
    missing = [name for name in ("release", "against", "report") if name not in options]
    if not folders or missing:
        print("releases.py: --from takes the sessions' folders, with --release, --against "
              "and --report", file=sys.stderr)
        return 2
    path = options.get("data", DATA)
    with open(path) as file:
        data = json.load(file)
    reports = []
    for folder in folders:
        with open(os.path.join(folder, "report.json")) as file:
            reports.append(json.load(file))
    try:
        told = from_sessions(data, reports, options["release"], options["against"],
                             options["report"])
    except ValueError as error:
        print(f"releases.py: {error}", file=sys.stderr)
        return 1
    for line in told:
        print(line)
    if options.get("dry-run"):
        print(f"(a dry run: {path} left as it was)")
        return 0
    with open(path, "w") as file:
        file.write(json.dumps(data, indent=2, ensure_ascii=False) + "\n")
    print(f"wrote {path}: `just release-charts` draws it; "
          "the table's cells and the release's notes are yours to write")
    return 0


def main(argv):
    if "--from" in argv:
        return import_sessions(argv)
    check = "--check" in argv
    with open(DATA) as file:
        data = recent(json.load(file))
    outputs = {os.path.join(BENCH, path): svg for path, svg in chart_files(data).items()}
    with open(PAGE) as file:
        written = page(file.read(), summary(data))
        outputs[PAGE] = page(written, table(data), TABLE_START, TABLE_END)
    stale = []
    for path, content in outputs.items():
        current = open(path).read() if os.path.exists(path) else None
        if current == content:
            continue
        stale.append(os.path.relpath(path, os.getcwd()))
        if not check:
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w") as file:
                file.write(content)
    for path in stale:
        print(f"{'stale' if check else 'wrote'}: {path}")
    return 1 if check and stale else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
