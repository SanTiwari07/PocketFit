"""Check the published record against its raw rows, without running a live provider."""

import csv
import math
import unittest
from collections import Counter, defaultdict
from itertools import product
from pathlib import Path
from statistics import mean

from .benchmark import CONTROLS, METHODS, REPEATS, cases
from .metrics import ZONES
from .scenes import REFERENCES
from .stress import scenes

ROOT = Path(__file__).resolve().parent


def rows(name):
    with (ROOT / "synthetic" / name).open(encoding="utf-8", newline="") as stream:
        return list(csv.DictReader(stream))


class EvidenceTests(unittest.TestCase):
    def test_stress_cases_preserve_every_seed_and_refusal(self):
        trials = rows("stress/chest.csv")
        self.assertEqual([int(t["seed"]) for t in trials], [s.seed for s in scenes()])
        for trial, scene in zip(trials, scenes(), strict=True):
            self.assertEqual(
                (trial["category"], trial["reference"]), (scene.category, scene.reference)
            )
            self.assertEqual(trial["zone"], "chest")
            self.assertEqual(trial["method"], "automatic")
            self.assertEqual(trial["split"], "synthetic")
        summaries = rows("stress/summary.csv")
        self.assertEqual({r["reference"] for r in summaries}, set(REFERENCES))
        for group in summaries:
            cases = [t for t in trials if t["reference"] == group["reference"]]
            errors = [
                abs(float(t["estimate_cm"]) - float(t["truth_cm"]))
                for t in cases
                if t["estimate_cm"]
            ]
            self.assertEqual(int(group["attempted"]), len(cases))
            self.assertEqual(int(group["failed"]), len(cases) - len(errors))
            self.assertEqual(int(group["within_2cm"]), sum(e <= 2 for e in errors))
            self.assertAlmostEqual(float(group["mae_cm"]), mean(errors), delta=0.001)

    def test_physical_and_participant_templates_stay_empty(self):
        for name in ("garments.csv", "results.csv", "comparison.csv"):
            with (ROOT / name).open(encoding="utf-8", newline="") as stream:
                self.assertEqual(list(csv.DictReader(stream)), [])

    def test_balanced_renderer_matrix(self):
        expected = {
            (scene.category, scene.reference, condition, str(repeat), method)
            for condition, repeat, scene in cases()
            for method in METHODS
        }
        keys = ("category", "reference", "condition", "repeat", "method")
        trials = rows("runs.csv")
        self.assertEqual(len(trials), len(expected))
        self.assertEqual({tuple(t[k] for k in keys) for t in trials}, expected)
        self.assertTrue(
            all(
                math.isfinite(float(t["elapsed_ms"])) and float(t["elapsed_ms"]) > 0 for t in trials
            )
        )
        measured = rows("observations.csv")
        expected_readings = Counter((*key, zone) for key in expected for zone in ZONES)
        self.assertEqual(
            Counter(tuple(t[k] for k in (*keys, "zone")) for t in measured), expected_readings
        )
        self.assertEqual({t["split"] for t in measured}, {"synthetic"})

    def test_summary_retains_failures_and_absolute_errors(self):
        groups = defaultdict(list)
        keys = ("reference", "method", "zone")
        for obs in rows("observations.csv"):
            key = tuple(obs[k] for k in keys)
            value = obs["estimate_cm"]
            error = abs(float(value) - float(obs["truth_cm"])) if value else None
            if error is not None:
                self.assertAlmostEqual(float(obs["absolute_error_cm"]), error, delta=0.001)
            else:
                self.assertEqual(obs["absolute_error_cm"], "")
            groups[key].append(error)
        for summary in rows("summary.csv"):
            group = groups.pop(tuple(summary[k] for k in keys))
            valid = [x for x in group if x is not None]
            self.assertEqual(int(summary["attempted"]), len(group))
            self.assertEqual(int(summary["measured"]), len(valid))
            self.assertEqual(int(summary["failed"]), len(group) - len(valid))
            if valid:
                self.assertAlmostEqual(float(summary["mae_cm"]), mean(valid), delta=0.001)
            else:
                self.assertEqual(summary["mae_cm"], "")
        self.assertFalse(groups)

    def test_invalid_scale_cases_report_every_attempt(self):
        controls = rows("controls.csv")
        mismatches = rows("mismatches.csv")
        self.assertEqual(len(controls), len(CONTROLS) * len(REFERENCES) * len(REPEATS))
        expected = {
            (a, b, mode)
            for a, b, mode in product(REFERENCES, REFERENCES, ("automatic", "exact_points"))
            if a != b
        }
        self.assertEqual({(r["actual"], r["selected"], r["method"]) for r in mismatches}, expected)
        self.assertTrue(all(r["any_estimate"] == "False" for r in controls + mismatches))


if __name__ == "__main__":
    unittest.main()
