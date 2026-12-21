"""The reference geometry is independently checked with OpenCV, outside the Rust engine."""

import hashlib
import json
import math
import unittest

import cv2
import numpy as np

from .benchmark import CONDITIONS, cases, corner_rmse, edits, observe, validate
from .scenes import EXAMPLES, FIXTURES, REFERENCES, Scene, render


class RendererTests(unittest.TestCase):
    def test_committed_manifest_and_images_match(self):
        meta = json.loads((FIXTURES / "ground-truth.json").read_text(encoding="utf-8"))
        self.assertEqual(set(meta), set(EXAMPLES))
        for filename, scene in EXAMPLES.items():
            expected = meta[filename]
            raw = (FIXTURES / filename).read_bytes()
            self.assertLessEqual(len(raw), 4_000_000)
            self.assertEqual(hashlib.sha256(raw).hexdigest(), expected["sha256"])
            self.assertTrue(expected["synthetic"])
            regenerated = render(scene)
            self.assertEqual(regenerated.dimensions, expected["dimensions_cm"])
            if scene.control:
                self.assertIsNone(expected["corners_px"])
            else:
                np.testing.assert_allclose(regenerated.corners, expected["corners_px"])

    def test_projected_points_recover_truth_for_every_condition(self):
        # Check the independent projection for each shape and camera. Repeats only add noise.
        count = 0
        for condition, repeat, scene in cases():
            if repeat != 1:
                continue
            with self.subTest(
                condition=condition, category=scene.category, reference=scene.reference
            ):
                sample = render(scene)
                w, h = REFERENCES[scene.reference]
                corners = np.float32(sample.corners)
                height, width = sample.decode().shape[:2]
                self.assertTrue(np.all((corners >= 1) & (corners < [width - 1, height - 1])))
                matrix = cv2.getPerspectiveTransform(
                    corners, np.float32([[0, 0], [w, 0], [w, h], [0, h]])
                )
                for zone, endpoints in sample.lines.items():
                    points = cv2.perspectiveTransform(np.float64([endpoints]), matrix)[0]
                    self.assertAlmostEqual(math.dist(*points), sample.dimensions[zone], delta=0.003)
                count += 1
        self.assertEqual(count, 2 * 3 * len(CONDITIONS))

    def test_level_rendered_pixels_follow_ideal_edges(self):
        sample = render(Scene())
        image = sample.decode()
        chest = np.asarray(sample.lines["chest"])
        y = round(chest[0, 1])
        # Select the central torso span. Sleeves also cross this row.
        dark = np.flatnonzero(image[y, :, 2] < 100)
        runs = np.split(dark, np.flatnonzero(np.diff(dark) > 1) + 1)
        torso = max(runs, key=len)
        np.testing.assert_allclose(torso[[0, -1]], chest[:, 0], atol=1.2)
        marker = np.asarray(sample.corners)
        y = round(marker[:, 1].mean() - 18)
        black = np.flatnonzero(image[y].max(axis=1) < 80)
        np.testing.assert_allclose(black[[0, -1]], marker[:2, 0], atol=1.2)

    def test_reproducible_jitter_and_corner_assignment(self):
        sample = render(Scene())
        self.assertEqual(edits(sample, "jittered_edits", 1), edits(sample, "jittered_edits", 1))
        self.assertNotEqual(edits(sample, "jittered_edits", 1), edits(sample, "jittered_edits", 2))
        self.assertEqual(edits(sample, "automatic", 1), {})
        self.assertEqual(edits(sample, "exact_points", 1)["corners"], sample.corners)
        detected = np.asarray(sample.corners) + 1
        line_edits = edits(sample, "line_edits", 1, detected.tolist())
        self.assertEqual(line_edits["lines"], edits(sample, "jittered_edits", 1)["lines"])
        self.assertEqual(line_edits["corners"], detected.tolist())
        self.assertEqual(corner_rmse(sample.corners, sample.corners[::-1]), 0)
        self.assertAlmostEqual(corner_rmse(sample.corners, np.array(sample.corners) + [3, 4]), 5)
        self.assertIsNone(corner_rmse(sample.corners, None))

    def test_rejection_preserves_all_zone_denominators(self):
        scene = Scene()
        row, readings = observe(scene, "level", 1, "automatic", render(scene), {"error": "x"}, 2.5)
        self.assertEqual(row["outcome"], "rejected")
        self.assertEqual(len(readings), 4)
        self.assertTrue(all(x.error is None for x in readings))

    def test_invalid_cli_numbers_stop_the_benchmark(self):
        for value in (-1, 0, math.nan, math.inf):
            with self.assertRaises(ValueError):
                validate(
                    {
                        "confidence": "low",
                        "measurements": {"chest": value},
                        "uncertainty": {"chest": 1},
                    }
                )


if __name__ == "__main__":
    unittest.main()
