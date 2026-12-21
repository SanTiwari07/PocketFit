"""Unit tests use in-memory readings and temporary forms. Never add trial data to templates."""

import csv
import math
import tempfile
import unittest
import xml.etree.ElementTree as ET
from dataclasses import replace
from pathlib import Path

from . import study
from .metrics import Reading, paired, percentile95, summarize, write_csv


def read(path):
    with path.open(encoding="utf-8", newline="") as file:
        return list(csv.DictReader(file))


class MetricTests(unittest.TestCase):
    def setUp(self):
        self.row = Reading(
            "test", "G001", "top", "D01", "stall", "a4", 1, "automatic", "chest", 50, 51, 1
        )

    def test_errors_repeatability_and_denominators(self):
        rows = [
            self.row,
            replace(self.row, repeat=2, prediction=47, uncertainty=2),
            replace(self.row, repeat=3, prediction=None, uncertainty=None),
        ]
        out = summarize(rows)
        self.assertEqual((out["attempted"], out["measured"], out["failed"]), (3, 2, 1))
        self.assertEqual((out["mae_cm"], out["median_ae_cm"], out["max_ae_cm"]), (2, 2, 3))
        self.assertEqual(out["bias_cm"], -1)
        self.assertEqual(out["within_2cm_pct"], 33.333)
        self.assertEqual((out["covered"], out["intervals"]), (1, 2))
        self.assertAlmostEqual(out["repeat_sd_cm"], math.sqrt(8), places=3)
        self.assertEqual(percentile95(range(1, 21)), 19)

    def test_no_predictions_is_not_zero_error(self):
        missing = replace(self.row, prediction=None, uncertainty=None)
        result = summarize([missing])
        self.assertEqual(result["failed_pct"], 100)
        for key in ("mae_cm", "median_ae_cm", "max_ae_cm", "bias_cm", "repeat_sd_cm"):
            self.assertIsNone(result[key])

    def test_repeats_never_mix_setup_or_device(self):
        group = [
            self.row,
            replace(self.row, item="G002"),
            replace(self.row, device="D02"),
            replace(self.row, condition="controlled"),
            replace(self.row, method="corrected"),
        ]
        self.assertEqual(summarize(group)["repeat_groups"], 0)

    def test_pairs_track_losses_and_recoveries(self):
        rows = [
            self.row,
            replace(self.row, method="corrected", prediction=50),
            replace(self.row, repeat=2, prediction=None),
            replace(self.row, repeat=2, method="corrected", prediction=52),
            replace(self.row, repeat=3, prediction=60),
            replace(self.row, repeat=3, method="corrected", prediction=None),
        ]
        self.assertEqual(
            paired(rows, "corrected"),
            {
                "paired": 1,
                "recovered": 1,
                "lost": 1,
                "automatic_mae_cm": 1,
                "other_mae_cm": 0,
            },
        )


class PhysicalStudyTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.path = Path(temporary.name) / "study"
        study.initialize(self.path)
        self.results = self.path / "results.csv"
        self.inventory = self.path / "garments.csv"

    def plan(self):
        with self.inventory.open("a", encoding="utf-8") as file:
            file.write("G001,calibration,top,49,49.2,,,62,62.2,,\n")
            file.write("G002,holdout,jacket,52,52,,,67,67,,\n")
        n = study.schedule(self.path, ["D01"], ["stall"], ["a4"], 2)
        self.assertEqual(n, 4)
        rows = read(self.results)
        self.assertEqual(len(rows), 8)
        for row in rows:
            row.update(outcome="not_run")
        return rows

    def test_blank_forms_never_create_results(self):
        self.assertEqual(read(self.results), [])
        self.assertEqual(read(self.inventory), [])
        with self.assertRaisesRegex(ValueError, "No physical"):
            study.inventory(self.path)
        with self.assertRaises(FileExistsError):
            study.initialize(self.path)

    def test_reject_unreliable_tape_or_missing_pair(self):
        for values in ("49,51", "nan,51", "49,", "0,0"):
            with self.subTest(values=values):
                header = self.inventory.read_text(encoding="utf-8").splitlines()[0]
                self.inventory.write_text(header + f"\nG001,holdout,top,{values},,,62,62,,\n")
                with self.assertRaises(ValueError):
                    study.inventory(self.path)

    def test_missing_duplicate_pending_and_changed_inventory_are_detected(self):
        rows = self.plan()
        with self.assertRaisesRegex(ValueError, "every row"):
            study.analyze_study(self.path)
        with self.assertRaisesRegex(ValueError, "already exist"):
            study.schedule(self.path, ["D01"], ["stall"], ["a4"], 2)
        write_csv(self.results, rows[:-1])
        with self.assertRaisesRegex(ValueError, "Missing 1"):
            study.analyze_study(self.path)
        write_csv(self.results, [*rows, rows[0]])
        with self.assertRaisesRegex(ValueError, "duplicate"):
            study.analyze_study(self.path)
        write_csv(self.results, rows)
        self.inventory.write_text(self.inventory.read_text().replace("holdout", "calibration"))
        with self.assertRaisesRegex(ValueError, "changed"):
            study.analyze_study(self.path)

    def test_bad_values_and_partial_outcomes(self):
        rows = self.plan()
        for overrides in (
            {"chest_cm": "48"},
            {"outcome": "ok", "chest_cm": "48", "length_cm": ""},
            {"chest_cm": "inf", "outcome": "partial"},
            {"chest_uncertainty_cm": "-1"},
            {"chest_cm": "0", "outcome": "partial"},
            {"elapsed_ms": "nan"},
            {"sleeve_cm": "12", "outcome": "partial"},
        ):
            with self.subTest(overrides=overrides):
                altered = dict(
                    rows[0],
                    outcome="no_marker",
                    confidence="low",
                    elapsed_ms="200",
                    marker_ok="no",
                    cutout_ok="no",
                )
                write_csv(self.results, [{**altered, **overrides}, *rows[1:]])
                with self.assertRaises(ValueError):
                    study.analyze_study(self.path)

    def test_separate_holdout_partial_and_wrong_marker_numbers(self):
        rows = self.plan()
        for row in rows:
            if row["item"] == "G002" and row["repeat"] == "1":
                row.update(
                    outcome="partial",
                    confidence="low",
                    elapsed_ms="400",
                    marker_ok="no",
                    cutout_ok="unknown",
                    chest_cm="60",
                    chest_uncertainty_cm="1",
                )
                if row["method"] == "corrected":
                    row.update(outcome="ok", length_cm="67", chest_cm="52", marker_ok="yes")
        write_csv(self.results, rows)
        output = study.analyze_study(self.path)
        metrics = {(r["split"], r["method"], r["zone"]): r for r in read(output / "summary.csv")}
        self.assertEqual(metrics["calibration", "automatic", "chest"]["mae_cm"], "")
        self.assertEqual(metrics["holdout", "automatic", "chest"]["mae_cm"], "8.0")
        self.assertEqual(metrics["holdout", "corrected", "chest"]["mae_cm"], "0.0")
        self.assertEqual(metrics["holdout", "automatic", "length"]["failed"], "2")
        self.assertEqual(metrics["holdout", "corrected", "length"]["measured"], "1")
        self.assertEqual(len(read(output / "runs.csv")), 4)
        observations = read(output / "observations.csv")
        self.assertEqual(len(observations), 16)
        self.assertEqual({r["absolute_error_cm"] for r in observations}, {"", "8.0", "0.0"})
        self.assertEqual({r["confidence"] for r in observations}, {"", "low"})
        for name in ("calibration", "holdout"):
            chart = ET.parse(output / f"{name}-chest.svg")
            self.assertIn(name, "".join(chart.getroot().itertext()))


if __name__ == "__main__":
    unittest.main()
