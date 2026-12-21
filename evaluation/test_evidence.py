"""Check the published record against its raw rows, without running a live provider."""

import csv
import hashlib
import json
import math
import unittest
from collections import Counter, defaultdict
from itertools import product
from pathlib import Path
from statistics import mean

from .benchmark import CONTROLS, METHODS, REPEATS, cases
from .holdout import NEXT_SEED, SEED
from .holdout import cases as holdout_cases
from .metrics import ZONES
from .scenes import REFERENCES
from .stress import scenes

ROOT = Path(__file__).resolve().parent


def rows(name):
    with (ROOT / "synthetic" / name).open(encoding="utf-8", newline="") as stream:
        return list(csv.DictReader(stream))


class EvidenceTests(unittest.TestCase):
    def test_reports_use_one_detector_and_the_published_sources(self):
        digests = set()
        for group in ("", "stress", "challenge", "holdout", "validation"):
            path = ROOT / "synthetic" / group / "run.json"
            record = json.loads(path.read_text(encoding="utf-8"))
            digests.add(record["binary_sha256"])
            self.assertEqual(record["kind"], "synthetic")
            for source, expected in record["source_sha256"].items():
                content = (ROOT.parent / source).read_bytes().replace(b"\r\n", b"\n")
                self.assertEqual(hashlib.sha256(content).hexdigest(), expected, source)
        self.assertEqual(len(digests), 1)

    def test_held_out_inputs_and_regression_fixture_are_distinct(self):
        seen = set()
        fixture = (ROOT.parent / "fixtures" / "striped-jacket.jpg").read_bytes()
        for group, seed in (("holdout", SEED), ("validation", NEXT_SEED)):
            samples = rows(group + "/inputs.csv")
            expected = list(holdout_cases(seed))
            self.assertEqual(len(samples), 72)
            self.assertEqual(len({r["name"] for r in samples}), 24)
            for row, (cut, condition, scene) in zip(samples, expected, strict=True):
                self.assertEqual(row["name"], cut.name)
                self.assertEqual(row["condition"], condition)
                self.assertEqual(row["reference"], scene.reference)
                self.assertEqual(float(row["chest"]), cut.chest)
                self.assertEqual(int(row["seed"]), scene.seed)
                self.assertNotIn(row["image_sha256"], seen)
                seen.add(row["image_sha256"])
            if group == "holdout":
                self.assertIn(hashlib.sha256(fixture).hexdigest(), seen)

    def test_summaries_count_all_scheduled_widths_and_abstentions(self):
        for group, count in (("challenge", 144), ("holdout", 72), ("validation", 72)):
            data = rows(group + "/observations.csv")
            for zone in ZONES:
                attempts = [r for r in data if r["zone"] == zone]
                self.assertEqual(len(attempts), count)
                self.assertEqual(
                    len({(r["item"], r["condition"], r["reference"]) for r in attempts}), count
                )
                errors = [
                    abs(float(r["estimate_cm"]) - float(r["truth_cm"]))
                    for r in attempts
                    if r["estimate_cm"]
                ]
                (summary,) = [r for r in rows(group + "/summary.csv") if r["zone"] == zone]
                self.assertEqual(int(summary["attempted"]), count)
                self.assertEqual(int(summary["measured"]), len(errors))
                self.assertEqual(int(summary["failed"]), count - len(errors))
                self.assertEqual(int(summary["within_2cm"]), sum(x <= 2 for x in errors))
                self.assertAlmostEqual(float(summary["mae_cm"]), mean(errors), delta=0.001)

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
