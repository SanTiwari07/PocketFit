"""Check known physical lengths independently of any predicted landmarks."""

import math
import unittest

import cv2
import numpy as np

from .challenge import CUTS, VIEWS, cases, geometry, project_view
from .scenes import REFERENCES


class ChallengeGeometry(unittest.TestCase):
    def test_known_cuts_have_the_declared_measurements(self):
        self.assertEqual(len({cut.name for cut in CUTS}), 8)
        for cut in CUTS:
            _, lines = geometry(cut)
            for key, intended in [
                ("chest", cut.chest),
                ("shoulder", cut.shoulders),
                ("length", cut.length),
            ]:
                self.assertAlmostEqual(math.dist(*lines[key]), intended)

    def test_marker_and_garment_are_in_frame_and_do_not_overlap(self):
        self.assertEqual(len(list(cases())), 144)
        for cut, condition, scene in cases():
            point, rect, *_ = project_view(VIEWS[condition], cut, scene.reference)
            cloth, _ = geometry(cut)
            corners = point(rect(), True).astype(np.float32)
            outline = point(cloth).astype(np.float32)
            for x, y in np.vstack([corners, outline]):
                self.assertTrue(0 < x < 1440 and 0 < y < 1080)
            area, _ = cv2.intersectConvexConvex(cv2.convexHull(outline), corners)
            self.assertEqual(area, 0)

    def test_ideal_calibration_and_deliberate_model_violations(self):
        for cut, condition, scene in cases():
            view = VIEWS[condition]
            pixel, rect, *_ = project_view(view, cut, scene.reference)
            w, h = REFERENCES[scene.reference]
            corners = pixel(rect(), True).astype(np.float32)
            target = np.array([[0, 0], [w, 0], [w, h], [0, h]], dtype=np.float32)
            matrix = cv2.getPerspectiveTransform(corners, target)
            _, lines = geometry(cut)
            for segment in lines.values():
                result = cv2.perspectiveTransform(pixel(segment)[None, :, :], matrix)[0]
                actual = math.dist(*result)
                expected = math.dist(*segment)
                if view.raised_cm:
                    expected *= 155 / (155 - view.raised_cm)
                if not view.radial:
                    self.assertAlmostEqual(actual, expected, delta=0.005)
                elif segment == lines["chest"]:
                    self.assertGreater(abs(actual - expected), 0.1)
