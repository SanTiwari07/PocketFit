"""New synthetic cuts for a frozen Rust detector. No real photos or measurements."""

import argparse
import hashlib
import itertools
import json
import math
import tempfile
from dataclasses import dataclass, replace
from pathlib import Path

import cv2
import numpy as np

from .benchmark import BINARY, ROOT, _metadata, cli, observe
from .metrics import grouped, summarize, write_csv
from .scenes import REFERENCES, Sample, Scene


@dataclass(frozen=True)
class Cut:
    name: str
    category: str
    chest: float
    shoulders: float
    length: float
    armhole: float
    reach: float
    drop: float
    flare: float
    pattern: str
    color: tuple  # BGR in the synthetic raster


# Underarm and shoulder spans are full widths in cm. Reach is from the centre.
CUTS = (
    Cut("short-scoop", "top", 43, 35, 46, 18, 31, 11, 1, "plain", (54, 72, 157)),
    Cut("boxy-stripe", "top", 62, 55, 59, 26, 51, 18, 0, "stripe", (101, 57, 28)),
    Cut("fitted-knit", "top", 47, 38, 63, 20, 37, 16, -4, "rib", (88, 98, 44)),
    Cut("flared-check", "top", 54, 42, 72, 24, 44, 16, 6, "check", (107, 139, 160)),
    Cut("linen-tunic", "top", 57, 43, 84, 24, 51, 32, 3, "plain", (124, 79, 122)),
    Cut("cropped-zip", "jacket", 49, 39, 48, 21, 60, 39, 0, "plain", (57, 50, 48)),
    Cut("relaxed-zip", "jacket", 66, 57, 75, 29, 76, 44, -3, "rib", (77, 76, 118)),
    Cut("light-check", "jacket", 58, 49, 69, 25, 68, 45, 2, "check", (120, 155, 182)),
)


@dataclass(frozen=True)
class View:
    # Rotation vector in degrees, distortion coefficient, height above the reference.
    rotation: tuple = (0.0, 0.0, 0.0)
    radial: float = 0.0
    raised_cm: float = 0.0
    marker_roll: float = 0.0
    quality: int = 93
    light: float = 1.0
    noise: float = 1.7


VIEWS = {
    "level": View(),
    "rotated": View(rotation=(0, 0, 12), marker_roll=-23),
    "oblique": View(rotation=(11, -8, -5), marker_roll=9),
    "dim": View(rotation=(3, 2, 0), quality=62, light=0.60, noise=6.5),
    "wide": View(rotation=(-5, 7, 0), radial=-0.16),
    "raised": View(raised_cm=3.0),
}


def cases():
    for i, (cut, ref, condition) in enumerate(itertools.product(CUTS, REFERENCES, VIEWS)):
        yield cut, condition, Scene(cut.category, ref, 86000 + i, width=1440)


def geometry(cut):
    w, s = cut.chest / 2, cut.shoulders / 2
    n, h, pit = cut.shoulders * 0.2, cut.length, cut.armhole
    shoulder = [s, 4.0]
    cuff = [cut.reach, cut.drop]
    right = [
        [n, 0],
        shoulder,
        cuff,
        [cut.reach - 6, cut.drop + 10],
        [w, pit],
        [w, pit + 2],
        [w + cut.flare, h - 1],
        [n, h],
    ]
    edge = np.array(right)
    neckline = [[n * math.cos(a), 7 * math.sin(a)] for a in np.linspace(math.pi, 0, 24)]
    polygon = np.vstack([edge, edge[::-1] * [-1, 1], neckline])
    lines = {
        "chest": [[-w, pit + 1], [w, pit + 1]],
        "shoulder": [[-s, 4], shoulder],
        "sleeve": [shoulder, cuff],
        "length": [[n, 0], [n, h]],
    }
    return polygon, lines


def project_view(view, cut, ref):
    """A finite focal-length camera with radial distortion and two possible depths."""
    marker_size = np.array(REFERENCES[ref], dtype=float)
    a = math.radians(view.marker_roll)
    rot = np.array([[math.cos(a), math.sin(a)], [-math.sin(a), math.cos(a)]])
    # Circumscribed radius plus a fixed separation prevents reference overlap.
    centre = np.array([-cut.reach - 4 - np.linalg.norm(marker_size) / 2, cut.length * 0.45])

    def rectangle(inset=0):
        extent = marker_size / 2 - inset
        return np.array([[-1, -1], [1, -1], [1, 1], [-1, 1]]) * extent @ rot + centre

    rotation = np.radians(view.rotation)
    distance = 155.0
    centre_xy = np.array([(centre[0] + cut.reach - marker_size[0] / 2) / 2, cut.length / 2])
    radial = np.array([view.radial, 0, 0, 0, 0], dtype=float)

    def coords(points, height):
        cloud = np.column_stack((np.asarray(points) - centre_xy, np.full(len(points), -height)))
        uv, _ = cv2.projectPoints(
            cloud, rotation, np.array([0.0, 0.0, distance]), np.eye(3), radial
        )
        return uv.reshape(-1, 2)

    cloth, _ = geometry(cut)
    projected = np.vstack([coords(cloth, view.raised_cm), coords(rectangle(), 0)])
    mid = (projected.min(axis=0) + projected.max(axis=0)) / 2
    size = np.array([1440, 1080])
    scale = 0.87 * np.min(size / np.ptp(projected, axis=0))

    def pixel(points, marker=False):
        return (coords(points, 0 if marker else view.raised_cm) - mid) * scale + size / 2

    return pixel, rectangle, centre, rot


def interpolate(points, closed=False):
    """Subdivide long edges so radial distortion bends seams as well as vertices."""
    path = np.array(points, dtype=float)
    if closed:
        path = np.vstack((path, path[:1]))
    pieces = [
        np.linspace(a, b, max(1, math.ceil(math.dist(a, b))), endpoint=False)
        for a, b in itertools.pairwise(path)
    ]
    return np.vstack([*pieces, path[-1:]])


def render(cut, condition, scene):
    view = VIEWS[condition]
    pixel, rect, centre, rot = project_view(view, cut, scene.reference)
    outline, lines = geometry(cut)
    fabric = pixel(interpolate(outline, True))
    rng = np.random.default_rng(scene.seed)
    canvas = np.full((1080, 1440, 3), (170, 187, 194), dtype=np.uint8)
    mask = np.zeros(canvas.shape[:2], np.uint8)

    def poly(image, uv, col):
        cv2.fillPoly(image, [np.rint(32 * uv).astype(np.int32)], col, lineType=cv2.LINE_AA, shift=5)

    def line(points, col, width=2, marker=False):
        uv = pixel(interpolate(points), marker)
        cv2.polylines(
            canvas, [np.rint(32 * uv).astype(np.int32)], False, col, width, cv2.LINE_AA, 5
        )

    poly(canvas, fabric + [2, 5], (138, 152, 163))
    poly(mask, fabric, 255)
    canvas[mask > 0] = cut.color
    tone = tuple(min(255, c + 57) for c in cut.color)
    dark = tuple(max(0, c - 33) for c in cut.color)
    if cut.pattern != "plain":
        backing = canvas.copy()
        r = cut.reach + 1
        if cut.pattern in ("check", "stripe"):
            for y in range(3, round(cut.length) + 3, 5):
                line([[-r, y], [r, y]], tone, 10 if cut.pattern == "stripe" else 4)
        if cut.pattern in ("check", "rib"):
            for x in range(-round(r), round(r), 5 if cut.pattern == "check" else 2):
                line([[x, 0], [x, cut.length + 2]], dark, 2)
        canvas[mask == 0] = backing[mask == 0]

    for sign in (-1, 1):
        line(np.array([outline[1], outline[4]]) * [sign, 1], dark)
    n = cut.shoulders * 0.2
    line([[n * math.cos(a), 7 * math.sin(a) + 0.6] for a in np.linspace(0, math.pi, 32)], dark, 4)
    if cut.category == "jacket":
        line([[0, 7], [0, cut.length]], dark, 7)
        line([[0, 7], [0, cut.length]], (195, 191, 169), 2)
    target = scene.reference == "target"
    poly(
        canvas, pixel(interpolate(rect(), True), True), (22, 22, 22) if target else (250, 250, 250)
    )
    if target:
        poly(canvas, pixel(interpolate(rect(0.4), True), True), (251, 251, 249))
        for p in ([[-2.5, 0], [2.5, 0]], [[-2.5, -0.5], [-2.5, 0.5]], [[2.5, -0.5], [2.5, 0.5]]):
            line(np.array(p) @ rot + centre, (32, 32, 32), 1, True)

    y, x = np.ogrid[:1080, :1440]
    gain = (0.97 + 0.06 * x / 1440 - 0.03 * y / 1080) * view.light
    grain = rng.normal(0, view.noise, gain.shape)
    result = np.clip(canvas * gain[..., None] + grain[..., None], 0, 255).astype(np.uint8)
    ok, jpeg = cv2.imencode(".jpg", result, [cv2.IMWRITE_JPEG_QUALITY, view.quality])
    if not ok:
        raise RuntimeError("JPEG encoding failed")
    return Sample(
        jpeg.tobytes(),
        {z: pixel(pts).tolist() for z, pts in lines.items()},
        pixel(rect(), True).tolist(),
        {z: math.dist(*pts) for z, pts in lines.items()},
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=BINARY)
    parser.add_argument("--output", type=Path, default=ROOT / "private" / "challenge")
    args = parser.parse_args()
    cv2.setNumThreads(1)
    meta = _metadata(args.binary)
    meta["source_sha256"]["evaluation/challenge.py"] = hashlib.sha256(
        Path(__file__).read_bytes().replace(b"\r\n", b"\n")
    ).hexdigest()
    calls, readings = [], []
    with tempfile.TemporaryDirectory(prefix="pocketfit-") as work, cli(args.binary) as call:
        path = Path(work) / "challenge.jpg"
        for cut, condition, scene in cases():
            sample = render(cut, condition, scene)
            path.write_bytes(sample.jpeg)
            reply, elapsed = call(
                {"image_path": str(path), "category": cut.category, "reference": scene.reference}
            )
            run, results = observe(scene, condition, 1, "automatic", sample, reply, elapsed)
            calls.append({**run, "item": cut.name, "pattern": cut.pattern})
            readings.extend(replace(r, item=cut.name) for r in results)

    args.output.mkdir(parents=True, exist_ok=True)
    write_csv(args.output / "runs.csv", calls)
    write_csv(args.output / "observations.csv", [r.record() for r in readings])
    for name, fields in [
        ("summary", ["zone"]),
        ("by-marker", ["zone", "reference"]),
        ("by-condition", ["zone", "condition"]),
        ("by-item", ["zone", "item"]),
    ]:
        rows = [{**k, **summarize(v)} for k, v in grouped(readings, fields)]
        write_csv(args.output / (name + ".csv"), rows)
        if name == "summary":
            for row in rows:
                print(row)
    (args.output / "run.json").write_text(json.dumps(meta, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
