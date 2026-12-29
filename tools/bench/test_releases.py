"""Tests of the releases' summary and charts: `python3 -m unittest
discover -s tools/bench`, as `just test-bench-tools` runs them."""
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import charts
import releases

sys.path.insert(0, str(Path(__file__).resolve().parent / "sessions"))
import release  # noqa: E402
import ttybench_version  # noqa: E402

LOWER = {"better": "lower", "budget": 35, "tolerance": 5, "digits": 1, "unit": "ms"}
HIGHER = {"better": "higher", "tolerance_pct": 4, "digits": 1, "unit": "MiB/s"}


class Verdict(unittest.TestCase):
    def test_a_change_within_its_tolerance_is_none(self):
        self.assertEqual(releases.verdict(LOWER, 20, 24), "✔ As before")
        self.assertEqual(releases.verdict(HIGHER, 330, 318.6), "✔ As before")

    def test_a_change_past_its_tolerance_is_better_or_worse_by_the_measure_s_direction(self):
        self.assertEqual(releases.verdict(LOWER, 20, 13), "✔ Better")
        self.assertEqual(releases.verdict(LOWER, 13, 26), "⚠️ Worse, within its budget")
        self.assertEqual(releases.verdict(HIGHER, 300, 280), "⚠️ Worse")
        self.assertEqual(releases.verdict(HIGHER, 280, 300), "✔ Better")

    def test_a_value_past_its_budget_is_over_it_whatever_its_change(self):
        self.assertEqual(releases.verdict(LOWER, 36, 36), "❌ Over its budget")

    def test_the_change_and_the_budget_read_in_the_measure_s_unit(self):
        self.assertEqual(releases.change_text(LOWER, 13.4, 26.6), "+13.2 ms, +99 %")
        self.assertEqual(releases.change_text(HIGHER, 330.0, 318.6), "−11.4 MiB/s, −3 %")
        self.assertEqual(releases.budget_text(LOWER, 26.6), "≤ 35 ms, 76 % of it")
        self.assertEqual(releases.budget_text(HIGHER, 300), "—")


class Trends(unittest.TestCase):
    def test_a_panel_draws_a_dot_of_each_value_a_ring_of_a_build_and_its_budget(self):
        columns = [("0.1.0", False), ("F3-49", True), ("0.5.1", False)]
        panel = {"title": "Startup", "unit": "ms", "digits": 1, "budget": 35,
                 "series": [[9.4, None, 26.6]]}
        svg = charts.trends("Starting", "The gap", columns, [panel])
        # Two dots of values, the release without one left out, and the
        # legend's ring of a build.
        self.assertEqual(svg.count("<circle"), 3)
        self.assertIn("stroke-dasharray", svg)
        self.assertIn("budget 35", svg)
        self.assertIn(">26.6</text>", svg)
        build = [(label, True) for label, _ in columns]
        ringed = charts.trends("Starting", "The gap", build, [panel])
        self.assertEqual(ringed.count('class="surface accent-line s0"'), 2)

    def test_two_series_take_two_colors_and_a_legend(self):
        columns = [("0.5.0", False), ("0.5.1", False)]
        panel = {"title": "A drag", "unit": "/s", "digits": 1, "budget": None,
                 "series": [[57.3, 58.0], [58.0, 58.0]]}
        svg = charts.trends("Motion", "Frames", columns, [panel], ["opaque", "a blur"])
        self.assertIn('class="second ring s1"', svg)
        self.assertIn(">a blur</text>", svg)

    def test_a_chart_carries_its_panels_releases_and_values_for_the_site(self):
        columns = [("1.2.0", False, "ab-F3b-29.md"), ("1.3.0", False, "ab-F5a-17.md")]
        panel = {"title": "Latency p50, ms", "unit": "ms", "digits": 1, "budget": 33.3,
                 "better": "lower", "names": ["opaque", "a blur"], "series": [[16.6, 17.3], [16.9, None]]}
        svg = charts.trends("Starting", "The gap", columns, [panel], ["opaque", "a blur"])
        self.assertIn('class="chart" data-chart="trends"', svg)
        self.assertIn('<g class="panel" data-title="Latency p50, ms" data-unit="ms" data-digits="1" '
                      'data-budget="33.3" data-better="lower" data-names="opaque|a blur">', svg)
        # A column of each release, of its report, under its dots.
        self.assertIn('data-release="1.3.0" data-index="1" data-report="ab-F5a-17.md"/>', svg)
        self.assertLess(svg.index('class="column"'), svg.index("<circle class=\"accent ring"))
        self.assertIn('data-release="1.3.0" data-series="0" data-value="17.3">', svg)
        self.assertEqual(svg.count('data-series="1" data-value='), 1)
        # Each series' marks of its class, which a legend's item turns off.
        self.assertIn('<g class="legend-item" data-series="1">', svg)
        self.assertIn(".chart.hide-1 .s1", svg)
        # The dark colors as the reader asks for them, or as the page names them.
        self.assertIn("@media (prefers-color-scheme: dark)", svg)
        self.assertIn(".chart.dark .surface { fill: #1a1a19; }", svg)


class Table(unittest.TestCase):
    DATA = {
        "releases": [{"id": "1.2.0", "label": "1.2.0", "report": "ab-F3b-29.md"},
                     {"id": "1.3.0", "label": "1.3.0", "report": "ab-F5a-17.md"}],
        "measures": [
            {"id": "p50", "better": "lower", "tolerance": 1, "budget": 33.3,
             "values": {"1.2.0": 16.6, "1.3.0": 19.0}, "baseline": {"1.2.0": 17.7, "1.3.0": 16.6}},
        ],
        "table": {"groups": [{"title": "Latency", "rows": [
            {"name": "A key to its echo, p50, ms", "budget": ["≤ 33.3", "2 refreshes at 60 Hz"], "measure": "p50",
             "limit": {"value": 33.3, "better": "lower"},
             "cells": {"1.2.0": ["16.6", "at 60 Hz"], "1.3.0": "19.0"}},
            {"name": "The gap, ms", "limit": {"value": 35, "better": "lower"},
             "cells": {"1.2.0": ["58.5", "at 60 Hz"], "1.3.0": "11 of 1592"}},
            {"name": "A drag, frames a second", "cells": {"1.3.0": "58.3"}},
        ]}]},
    }

    def test_the_table_of_every_measure_is_the_data_s_of_its_marks_and_notes(self):
        text = releases.table(self.DATA)
        # The releases' columns of their reports, right-aligned, a group's row.
        self.assertIn("| Measure | Budget | [1.2.0](ab-F3b-29.md) | [1.3.0](ab-F5a-17.md) |\n|---|---|---:|---:|", text)
        self.assertIn("| **Latency** | | | |", text)
        # Better and worse of the measure's verdicts against the release
        # before, past the limit of the value shown, none of no measure.
        self.assertIn("| A key to its echo, p50, ms | ≤\u00a033.3\u00a0¹ | 16.6\u00a0▲\u00a0² | 19.0\u00a0▼ |", text)
        self.assertIn("| The gap, ms |  | 58.5\u00a0✖\u00a0² | 11\u00a0of\u00a01592 |", text)
        # A cell of no value a dash.
        self.assertIn("| A drag, frames a second |  | — | 58.3 |", text)
        # The notes numbered in the cells' order, one of several rows of a
        # release told once, of the release alone.
        self.assertIn("1. The budget · A key to its echo, p50, ms: 2 refreshes at 60 Hz.", text)
        self.assertIn("2. 1.2.0: at 60 Hz.", text)
        self.assertNotIn("3. ", text)


class NotTaken(unittest.TestCase):
    def test_a_measure_that_the_release_did_not_take_tells_the_last_that_did(self):
        releases_ = [{"id": v, "title": v} for v in ("1.6.2", "1.7.0", "1.7.1")]
        data = {"releases": releases_, "measures": [
            {"name": "Motion", "ttybench": {}, "values": {"1.6.2": 59.0, "1.7.0": 58.0}},
            {"name": "Latency", "ttybench": {}, "values": {"1.6.2": 25.0, "1.7.0": 24.0, "1.7.1": 24.5}},
            {"name": "Old gap", "values": {"1.6.2": 30.0}},
            {"name": "Never", "ttybench": {}, "values": {}},
        ]}
        self.assertEqual(releases.not_taken(data, releases_[2]), ["Motion (1.7.0)"])
        # A measure of no value at all, and one of the tools before
        # ttybench, are told nowhere.
        self.assertEqual(releases.not_taken(data, releases_[1]), [])


class Files(unittest.TestCase):
    def test_the_summary_and_the_charts_are_those_of_the_data(self):
        # `python3 tools/bench/releases.py` writes them again.
        self.assertEqual(releases.main(["--check"]), 0)



class ChartFiles(unittest.TestCase):
    def test_a_chart_of_no_value_in_the_releases_shown_is_named(self):
        data = {
            "releases": [{"id": "1.7.0", "label": "1.7.0"}],
            "measures": [{"id": "old", "values": {"1.6.1": 0.3}}],
            "charts": [{"file": "releases/frames.svg", "title": "A frame", "subtitle": "Its time",
                        "panels": [{"title": "Plain", "series": ["old"]}]}],
        }
        with self.assertRaises(SystemExit) as refused:
            releases.chart_files(data)
        self.assertIn("releases/frames.svg", str(refused.exception))
        self.assertIn("old", str(refused.exception))


class FromSessions(unittest.TestCase):
    def report(self, name, groups, ab=("old", "new")):
        return {"session": name, "ab": {"a": ab[0], "b": ab[1]} if ab else None,
                "groups": groups}

    def group(self, tool, metric, conditions, values, feature=None):
        return {"tool": tool, "metric": metric, "conditions": conditions, "feature": feature,
                "rows": [{"terminal": terminal, "summary": {"median": median, "p99": median * 2}}
                         for terminal, median in values.items()]}

    def data(self):
        latency = {"tool": "latency", "metric": "latency_ms",
                   "conditions": {"beside": "rest", "phase": "random"}}
        return {
            "releases": [{"id": "1.4.0", "label": "1.4.0", "title": "1.4.0",
                          "report": "ab.md", "against": "1.3.0"}],
            "measures": [
                {"id": "latency-p50", "ttybench": {**latency, "stat": "median"}},
                {"id": "latency-p99", "ttybench": {**latency, "stat": "p99"}},
                {"id": "throughput-cat", "ttybench": {"tool": "throughput", "metric": "quiet_mib_s",
                                                     "conditions": {"text": "plain"}}},
                {"id": "startup-gap"},
            ],
        }

    def test_b_is_the_release_and_a_its_baseline_of_the_records_that_match(self):
        data = self.data()
        rest = {"beside": "rest", "phase": "random", "rounds": 1}
        reports = [
            self.report("ab-3-latency", [
                self.group("latency", "latency_ms", rest, {"old": 14.5, "new": 13.000000001}),
                self.group("latency", "latency_ms", {**rest, "beside": "flood"}, {"old": 40, "new": 30}),
                self.group("latency", "latency_ms", rest, {"old": 9, "new": 9}, feature="smooth"),
            ]),
            self.report("compare", [
                self.group("throughput", "quiet_mib_s", {"text": "plain"}, {"old": 300, "new": 310}),
            ], ab=None),
        ]
        told = releases.from_sessions(data, reports, "1.5.0", "1.4.0", "ab-F5b-20.md")
        measures = {m["id"]: m for m in data["measures"]}
        self.assertEqual(measures["latency-p50"]["values"], {"1.5.0": 13.0})
        self.assertEqual(measures["latency-p50"]["baseline"], {"1.5.0": 14.5})
        self.assertEqual(measures["latency-p99"]["values"], {"1.5.0": 26.0})
        # A session of no A/B gives nothing; a measure of no record stays.
        self.assertNotIn("values", measures["throughput-cat"])
        self.assertNotIn("values", measures["startup-gap"])
        self.assertIn("throughput-cat: no session holds its record", told)
        self.assertEqual(data["releases"][-1], {"id": "1.5.0", "label": "1.5.0", "title": "1.5.0",
                                                "report": "ab-F5b-20.md", "against": "1.4.0"})

    def test_two_sessions_of_one_record_are_refused(self):
        rest = {"beside": "rest", "phase": "random"}
        reports = [self.report(name, [self.group("latency", "latency_ms", rest, {"old": 1, "new": 2})])
                   for name in ("one", "two")]
        with self.assertRaises(ValueError):
            releases.from_sessions(self.data(), reports, "1.5.0", "1.4.0", "ab.md")


class QuickCheck(unittest.TestCase):
    LATENCY = {"id": "latency-p50", "better": "lower", "tolerance": 1, "unit": "ms",
               "ttybench": {"tool": "latency", "metric": "latency_ms", "stat": "median",
                            "conditions": {"beside": "rest"}}}
    OUTPUT = {"id": "throughput-cat", "better": "higher", "tolerance_pct": 5, "unit": "MiB/s",
              "ttybench": {"tool": "throughput", "metric": "quiet_mib_s", "stat": "median",
                           "conditions": {"text": "plain"}}}

    def group(self, tool, metric, unit, values, conditions=None, verdict="within-noise"):
        rows = [{"terminal": terminal, "summary": {"median": value}} for terminal, value in values.items()]
        change = None
        if "a" in values and "b" in values:
            change = {"stat": "median", "a": values["a"], "b": values["b"],
                      "change": values["b"] - values["a"], "interval": [0.0, 1.0], "verdict": verdict}
        return {"tool": tool, "metric": metric, "unit": unit, "feature": None,
                "conditions": conditions or {}, "rows": rows, "skipped": [], "change": change}

    def judgement(self, place, metric, group, terminal, value, held, limit="≤ 33.3 ms", **more):
        return {"budget": place, "metric": metric, "stat": "median", "group": group,
                "terminal": terminal, "limit": limit, "value": value, "percent": more.get("percent"),
                "interval": None, "held": held, "note": more.get("note")}

    def report(self, groups, judgements=(), unmeasured=(), budgets=None):
        return {"ab": {"a": "a", "b": "b"}, "groups": list(groups), "judgements": list(judgements),
                "unmeasured": list(unmeasured),
                "budgets": budgets or [{"metric": "latency_ms", "at-most": 33.3}]}

    def latency(self, values, **more):
        return self.group("latency", "latency_ms", "ms", values, {"beside": "rest", "rounds": 1}, **more)

    def test_a_run_of_b_that_failed_stops_the_session_of_its_reason_once(self):
        report = self.report(
            [self.latency({"a": 15.7}), self.group("latency", "missed_keys", "", {"a": 0})],
            [self.judgement(1, "latency_ms", 0, "a", 15.7, True)],
            [{"id": "c1-r3-latency-b", "tool": "latency", "terminal": "b", "cycle": 1, "status": "failed",
              "why": "it exited of 1:\nttybench-latency: b's typed line changed: turn its blinking off"}])
        self.assertEqual(release.findings(report), [
            "not measured: latency of b, cycle 1, failed: ttybench-latency: b's typed line changed: "
            "turn its blinking off"])
        # A's budget held tells nothing of B's, which none judged.
        self.assertEqual(release.budgets_of(report), "none, 1 run not measured")

    def test_a_record_that_b_lacks_of_no_failed_run_is_a_finding_too(self):
        report = self.report([self.latency({"a": 15.7})])
        self.assertEqual(release.findings(report), ["no record: latency of b"])

    def test_a_budget_that_none_could_judge_is_a_finding(self):
        report = self.report([self.latency({"a": 15, "b": 15.5})], [
            self.judgement(1, "latency_ms", None, None, None, None, note="no record of it")])
        self.assertEqual(release.findings(report),
                         ["budget not judged: latency_ms median, b against a: no record of it"])
        self.assertEqual(release.budgets_of(report), "0 held, 0 past, 1 not judged")

    def test_a_s_own_budget_past_is_told_and_stops_nothing(self):
        report = self.report([self.group("idle", "interrupt_wakeups_per_s", "/s", {"a": 0.597, "b": 0.498})], [
            self.judgement(1, "interrupt_wakeups_per_s", 0, "a", 0.597, False, "≤ 0.5 /s"),
            self.judgement(1, "interrupt_wakeups_per_s", 0, "b", 0.498, True, "≤ 0.5 /s"),
        ], budgets=[{"metric": "interrupt_wakeups_per_s", "at-most": 0.5}])
        self.assertEqual(release.findings(report), [])
        self.assertEqual(release.notes(report), [
            "A's own budget past: interrupt_wakeups_per_s median, a, 0.597 /s of ≤ 0.5 /s"])
        self.assertEqual(release.budgets_of(report), "1 held, 0 past")

    def test_a_value_just_past_its_limit_never_reads_as_the_limit(self):
        report = self.report([self.latency({"a": 15, "b": 33.31})],
                             [self.judgement(1, "latency_ms", 0, "b", 33.31, False)])
        self.assertEqual(release.findings(report),
                         ["budget past: latency_ms median, b, 33.31 ms of ≤ 33.3 ms"])
        self.assertEqual(release.number(33.30001, [33.3]), "33.30001")
        self.assertEqual(release.number(15.6841875, [33.3]), "15.7")

    def test_a_change_s_budget_past_reads_in_the_group_s_unit_and_its_share(self):
        report = self.report(
            [self.latency({"a": 20, "b": 21.002})],
            [self.judgement(1, "latency_ms", 0, None, 1.002, False, "≤ 5%", percent=5.01)],
            budgets=[{"metric": "latency_ms", "change-at-most": "5%"}])
        self.assertEqual(release.findings(report),
                         ["budget past: latency_ms median, b against a, +1 ms, +5.01 % of ≤ 5%"])

    def test_a_change_of_too_few_runs_stops_a_session_and_not_a_trial(self):
        report = self.report([self.latency({"a": 15, "b": 15.2}, verdict="too-few"),
                              self.group("latency", "missed_keys", "", {"a": 0, "b": 0}, verdict="too-few")])
        self.assertEqual(release.findings(report),
                         ["too few runs to tell A from B: latency's latency_ms, missed_keys"])
        self.assertEqual(release.findings(report, trial=True), [])

    def test_a_release_measure_stops_the_session_past_its_tolerance_alone(self):
        measures = [self.LATENCY, self.OUTPUT]
        within = self.report([
            self.latency({"a": 15, "b": 15.9}, verdict="worse"),
            self.group("throughput", "quiet_mib_s", "MiB/s", {"a": 300, "b": 290}, {"text": "plain"},
                       verdict="worse"),
            self.group("memory", "footprint_mib", "MiB", {"a": 40, "b": 49}, verdict="worse"),
        ])
        # ttybench's "worse" of an interval of no zero, whatever its size,
        # is told, and stops nothing.
        self.assertEqual(release.findings(within, measures), [])
        self.assertEqual(release.notes(within, measures), [
            "worse beyond the noise (within its release measure's tolerance): latency latency_ms, "
            "15 ms then 15.9 ms",
            "worse beyond the noise (within its release measure's tolerance): throughput quiet_mib_s, "
            "300 MiB/s then 290 MiB/s",
            "worse beyond the noise: memory footprint_mib, 40 MiB then 49 MiB",
        ])
        past = self.report([
            self.latency({"a": 15, "b": 16.2}),
            self.group("throughput", "quiet_mib_s", "MiB/s", {"a": 300, "b": 280}, {"text": "plain"}),
        ])
        self.assertEqual(release.findings(past, measures), [
            "worse: latency-p50, 15 ms then 16.2 ms, +1.2 ms, past its tolerance of 1 ms",
            "worse: throughput-cat, 300 MiB/s then 280 MiB/s, -6.67 %, past its tolerance of 5 %",
        ])

    def test_two_sessions_of_one_minute_take_two_folders(self):
        with tempfile.TemporaryDirectory() as place:
            first = release.fresh_folder(Path(place) / "sessions", "patch-2026-12-04-1000")
            second = release.fresh_folder(Path(place) / "sessions", "patch-2026-12-04-1000")
            self.assertEqual(first.name, "patch-2026-12-04-1000")
            self.assertEqual(second.name, "patch-2026-12-04-1000-2")

    def test_a_trial_waits_for_no_quiet_mac(self):
        with tempfile.TemporaryDirectory() as place:
            sessions = Path(place) / "sessions"
            (sessions / "ab").mkdir(parents=True)
            (sessions / "ab" / "plain.toml").write_text(
                'terminals-file = "../terminals.toml"\ncycles = 4\n\n[[run]]\ntool = "idle"\nrounds = 3\n')
            (sessions / "ab" / "traces.toml").write_text(
                'cycles = 2\n\n[quiet]\nwait = true\ntolerate = ["agent"]\n\n[[run]]\ntool = "frames"\n')
            with mock.patch.object(release, "SESSIONS", sessions):
                plain = release.trial_of("ab/plain", Path(place) / "trial").read_text()
                traces = release.trial_of("ab/traces", Path(place) / "trial").read_text()
            self.assertEqual(plain, (
                f'terminals-file = "{(sessions / "terminals.toml").resolve()}"\ncycles = 1\n\n'
                '[[run]]\ntool = "idle"\nrounds = 1\n\n[quiet]\nwait = false\n'))
            self.assertEqual(traces, (
                'cycles = 1\n\n[quiet]\nwait = false\ntolerate = ["agent"]\n\n[[run]]\ntool = "frames"\n'))


class TtybenchVersion(unittest.TestCase):
    def test_a_version_of_ttybench_s_line(self):
        self.assertEqual(ttybench_version.version_of("ttybench 0.5.0\n"), (0, 5, 0))
        self.assertEqual(ttybench_version.version_of("ttybench 0.10.1-rc.1"), (0, 10, 1))
        self.assertIsNone(ttybench_version.version_of("other 1.0.0"))
        self.assertIsNone(ttybench_version.version_of(""))

    def test_an_older_ttybench_is_told_to_install_anew(self):
        with tempfile.TemporaryDirectory() as place:
            for version, told in (("0.4.1", "is 0.4.1: these sessions take 0.5.1 or later"),
                                  ("0.5.0", "is 0.5.0: these sessions take 0.5.1 or later"),
                                  ("0.5.1", None), ("1.0.0", None)):
                fake = Path(place) / f"ttybench-{version}"
                fake.write_text(f"#!/bin/sh\necho ttybench {version}\n")
                fake.chmod(0o755)
                found = ttybench_version.check(str(fake))
                if told is None:
                    self.assertIsNone(found)
                else:
                    self.assertIn(told, found)
            self.assertIn("cargo install ttybench", ttybench_version.check(str(Path(place) / "none")))


if __name__ == "__main__":
    unittest.main()
