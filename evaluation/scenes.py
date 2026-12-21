"""Original, deterministic flat garments projected from a known centimetre plane.

This renderer has no dependency on PocketFit's detector or measurement code.
Run 'python -m evaluation.scenes' from the project root to export the examples.
"""

import hashlib
import json
import math
from dataclasses import asdict, dataclass
from pathlib import Path

import cv2
import numpy as np

FIXTURES = Path(__file__).resolve().parents[1] / "fixtures"
REFERENCES = {"target": (15.0, 10.0), "card": (8.56, 5.398), "a4": (29.7, 21.0)}
CATEGORIES = ("top", "jacket")


@dataclass(frozen=True)
class Scene:
    category: str = "top"
    reference: str = "target"
    seed: int = 21
    roll: float = 0
    pitch: float = 0
    yaw: float = 0
    marker_angle: float = 0
    width: int = 1200
    noise: float = 2
    blur: float = 0.5
    quality: int = 94
    low_contrast: bool = False
    control: str | None = None


@dataclass
class Sample:
    jpeg: bytes
    lines: dict
    corners: list | None
    dimensions: dict

    def decode(self) -> np.ndarray:
        return cv2.imdecode(np.frombuffer(self.jpeg, np.uint8), cv2.IMREAD_COLOR)


def _rotation(degrees: float) -> np.ndarray:
    c, s = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    return np.array([[c, -s], [s, c]])


def _garment(category: str):
    # Outline traces the right side from neck to hem, then mirrors it.
    if category == "top":
        neck, shoulder, cuff, inner, pit, hem = (
            (9, -34),
            (22, -29),
            (39, -16),
            (32, -5),
            (26, -10),
            (26, 34),
        )
    elif category == "jacket":
        neck, shoulder, cuff, inner, pit, hem = (
            (10, -35),
            (24, -30),
            (69, 3),
            (62, 12),
            (28, -10),
            (28, 35),
        )
    else:
        raise ValueError("Expected top or jacket")

    def across(p):
        return [[-p[0], p[1]], [p[0], p[1]]]

    half = np.array([neck, shoulder, cuff, inner, pit, hem], dtype=float)
    outline = np.vstack([half, half[::-1] * [-1, 1]])
    lines = {
        "chest": across([pit[0], pit[1] + 1]),
        "shoulder": across(shoulder),
        "length": [[neck[0], neck[1]], [neck[0], hem[1]]],
        "sleeve": [list(shoulder), list(cuff)],
    }
    return outline, lines


def _projector(scene: Scene, world: np.ndarray, height: int):
    # Project a tilted plane through a pinhole, then fit the view with a margin.
    pitch, yaw = np.radians([scene.pitch, scene.yaw])
    distance = 160.0  # cm, distance from camera to centre of plane

    def perspective(points):
        x, y = np.asarray(points, dtype=float).T
        u = x * np.cos(yaw) + y * np.sin(yaw) * np.sin(pitch)
        v = y * np.cos(pitch)
        z = distance - x * np.sin(yaw) + y * np.cos(yaw) * np.sin(pitch)
        return (np.column_stack([u / z, v / z])) @ _rotation(scene.roll).T

    bounds = perspective(world)
    size = np.array([scene.width, height])
    scale = 0.865 * min(size / np.ptp(bounds, axis=0))
    middle = (bounds.max(axis=0) + bounds.min(axis=0)) / 2

    def project(points):
        return (perspective(points) - middle) * scale + size / 2

    return project, scale / distance


def render(scene: Scene) -> Sample:
    outline, lines = _garment(scene.category)
    w, h = REFERENCES[scene.reference]
    marker_center = [31 + w / 2, 19 if scene.category == "top" else 26]
    box = np.array([[-1, -1], [1, -1], [1, 1], [-1, 1]], dtype=float)

    def rectangle(inset=0.0):
        shape = box * [w / 2 - inset, h / 2 - inset]
        return shape @ _rotation(scene.marker_angle).T + marker_center

    target = rectangle()
    height = round(scene.width * (0.88 if scene.category == "top" else 0.72))
    project, scale = _projector(scene, np.vstack([outline, target]), height)
    image = np.empty((height, scene.width, 3), dtype=np.uint8)
    image[:] = (164, 178, 189)  # warm neutral tabletop, BGR

    # Use fixed-point primitives so the projection is never rounded to whole cm.
    def polygon(points, color, offset=(0, 0)):
        poly = np.rint(32 * (project(points) + offset)).astype(np.int32)
        cv2.fillPoly(image, [poly], color, lineType=cv2.LINE_AA, shift=5)

    def stitch(points, color, cm=0.2):
        poly = np.rint(32 * project(points)).astype(np.int32)
        cv2.polylines(image, [poly], False, color, max(1, round(scale * cm)), cv2.LINE_AA, 5)

    if scene.low_contrast:
        fabric, seam = (145, 154, 162), (121, 136, 144)
    elif scene.category == "top":
        fabric, seam = (95, 105, 34), (59, 66, 21)
    else:
        fabric, seam = (119, 74, 44), (80, 49, 28)
    polygon(outline, (137, 151, 164), offset=(0.25 * scale, 0.38 * scale))
    polygon(outline, fabric)
    neck, shoulder, cuff, inner, pit, hem = outline[:6]
    for side in (-1, 1):
        reflect = [side, 1]
        stitch(np.array([neck, shoulder, pit]) * reflect, seam)
        cuff_stitch = np.array([cuff, inner]) * 0.94 + np.array([shoulder, pit]) * 0.06
        stitch(cuff_stitch * reflect, seam, 0.15)
    stitch([(-hem[0], hem[1] - 1.3), (hem[0], hem[1] - 1.3)], seam, 0.15)
    if scene.category == "top":
        angles = np.linspace(0, math.pi, 45)
        neckline = np.column_stack([neck[0] * np.cos(angles), neck[1] + 6 * np.sin(angles)])
        polygon(neckline, seam)
        stitch(neckline, (137, 145, 75), 0.65)
    else:
        stitch([(0, neck[1]), (0, hem[1])], seam, 0.8)
        stitch([(0, neck[1]), (0, hem[1])], (174, 171, 166), 0.23)
        for direction in (-1, 1):
            collar = np.array([(0, -29), (10, -35), (13, -23)]) * [direction, 1]
            polygon(collar, seam)
            stitch(collar, (155, 147, 125), 0.15)
            pocket = np.array([(9, 19), (22, 5)]) * [direction, 1]
            stitch(pocket, seam, 0.7)

    if scene.control != "missing":
        if scene.reference == "target":
            # Match the printable 4 mm border, 50 mm ruler and a 3 mm cutting margin.
            polygon(rectangle(-0.3), (250, 250, 248))
            polygon(target, (28, 28, 28))
            polygon(rectangle(0.4), (250, 250, 248))
            for marks in (
                [[-2.5, 0], [2.5, 0]],
                [[-2.5, -0.5], [-2.5, 0.5]],
                [[2.5, -0.5], [2.5, 0.5]],
            ):
                placed = np.asarray(marks) @ _rotation(scene.marker_angle).T + marker_center
                stitch(placed, (28, 28, 28), 0.12)
        elif scene.reference == "card":
            arcs = []
            for i, (sx, sy) in enumerate(box):
                angles = np.linspace(math.pi + i * math.pi / 2, math.pi + (i + 1) * math.pi / 2, 8)
                arcs.extend(
                    np.column_stack(
                        [
                            sx * (w / 2 - 0.32) + 0.32 * np.cos(angles),
                            sy * (h / 2 - 0.32) + 0.32 * np.sin(angles),
                        ]
                    )
                )
            polygon(
                np.asarray(arcs) @ _rotation(scene.marker_angle).T + marker_center, (250, 250, 248)
            )
        else:
            polygon(target, (250, 250, 248))
    if scene.control == "occluded":
        # Cover one target corner with a non-rectangular piece of dark fabric.
        blocker = np.array([[-0.8, -0.8], [0.1, -0.7], [-0.5, 0.1]]) * [w, h]
        polygon(blocker + marker_center, (72, 55, 72))
    if scene.control == "cropped":
        x = int(project(target)[:, 0].max() - w * scale * 0.32)
        image = image[:, :x].copy()
    rng = np.random.default_rng(scene.seed)
    if scene.blur:
        image = cv2.GaussianBlur(image, (0, 0), scene.blur)
    # Mild illumination falloff and sensor noise.
    y, x = np.ogrid[:height, : image.shape[1]]
    shade = 6 - 8 * x / scene.width - 6 * y / height
    texture = rng.normal(0, scene.noise, image.shape[:2]) + shade
    image = np.clip(image + texture[:, :, None], 0, 255).astype(np.uint8)
    success, encoded = cv2.imencode(".jpg", image, [cv2.IMWRITE_JPEG_QUALITY, scene.quality])
    if not success:
        raise RuntimeError("JPEG encoding failed")
    return Sample(
        encoded.tobytes(),
        {key: project(pair).tolist() for key, pair in lines.items()},
        None if scene.control else project(target).tolist(),
        {key: math.dist(*pair) for key, pair in lines.items()},
    )


EXAMPLES = {
    "market-top.jpg": Scene(),
    "jacket-a4.jpg": Scene(category="jacket", reference="a4", pitch=6, roll=-3),
    "no-target.jpg": Scene(control="missing"),
}


def export_examples(directory: Path = FIXTURES):
    directory.mkdir(parents=True, exist_ok=True)
    manifest = {}
    for name, scene in EXAMPLES.items():
        sample = render(scene)
        (directory / name).write_bytes(sample.jpeg)
        manifest[name] = {
            "synthetic": True,
            "scene": asdict(scene),
            "sha256": hashlib.sha256(sample.jpeg).hexdigest(),
            "dimensions_cm": sample.dimensions,
            "corners_px": sample.corners,
            "lines_px": sample.lines,
        }
    (directory / "ground-truth.json").write_text(
        json.dumps(manifest, indent=2) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    export_examples()
