"""Run independent synthetic geometry cases against the native Rust vision CLI."""

import argparse
import hashlib
import itertools
import json
import math
import os
import platform
import subprocess
import tempfile
import time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from datetime import UTC, datetime
from pathlib import Path
from statistics import median

import cv2
import numpy as np

from .metrics import ZONES, Reading, percentile95, report, round3, summarize, write_csv
from .scenes import CATEGORIES, REFERENCES, Sample, Scene, render

ROOT = Path(__file__).resolve().parent
EXE = "pocketfit-vision.exe" if os.name == "nt" else "pocketfit-vision"
BINARY = ROOT.parent / "backend" / "target" / "release" / EXE

# Fixed before observing the detector. Vary noise, never truth, across repetitions.
CONDITIONS = {
    "level": {},
    "rotated": {"roll": 13, "marker_angle": 90},
    "oblique": {"roll": -6, "pitch": 14, "yaw": -10, "marker_angle": 8},
    "compressed": {"width": 720, "noise": 9, "blur": 1.2, "quality": 58},
    "low_contrast": {"low_contrast": True, "noise": 4},
}
CONTROLS = ("missing", "cropped", "occluded")
METHODS = ("automatic", "line_edits", "jittered_edits", "exact_points")
REPEATS = (1, 2)


def cases():
    products = itertools.product(CATEGORIES, REFERENCES, CONDITIONS, REPEATS)
    for i, (category, reference, condition, repeat) in enumerate(products):
        yield condition, repeat, Scene(category, reference, 1000 + i, **CONDITIONS[condition])


def edits(sample: Sample, method: str, seed: int, detected=None):
    if method == "automatic":
        return {}
    if method == "exact_points":
        return {"corners": sample.corners, "lines": sample.lines}
    if method not in {"line_edits", "jittered_edits"}:
        raise ValueError(method)
    rng = np.random.default_rng(seed + 49000)

    def jitter(points, sigma):
        offsets = np.clip(rng.normal(size=np.shape(points)), -3, 3)
        return (np.asarray(points) + sigma * offsets).tolist()

    # Draw the same offsets in both arms so the endpoint perturbations are paired.
    corners = jitter(sample.corners, 1)
    return {
        "corners": detected if method == "line_edits" else corners,
        "lines": {zone: jitter(points, 2) for zone, points in sample.lines.items()},
    }


def corner_rmse(expected, observed):
    """Compare physical corners independent of winding or chosen starting corner."""
    if observed is None:
        return None
    if np.shape(observed) != (4, 2):
        raise ValueError("Malformed corner array")
    candidates = np.array(list(itertools.permutations(observed)))
    return float(np.sqrt(np.sum((candidates - expected) ** 2, axis=2).mean(axis=1).min()))


@contextmanager
def cli(binary: Path):
    if not binary.is_file():
        raise FileNotFoundError("Build the Rust vision CLI first, see evaluation/README.md")
    with (
        ThreadPoolExecutor(max_workers=1) as reader,
        subprocess.Popen(
            [str(binary.resolve())],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            encoding="utf-8",
            text=True,
        ) as process,
    ):

        def call(payload):
            message = json.dumps(payload, allow_nan=False) + "\n"
            start = time.perf_counter_ns()
            process.stdin.write(message)
            process.stdin.flush()
            reply = reader.submit(process.stdout.readline).result(timeout=30)
            elapsed = (time.perf_counter_ns() - start) / 1_000_000
            if not reply:
                raise RuntimeError("Vision CLI closed before returning a result")
            return json.loads(reply), elapsed

        try:
            yield call
        finally:
            process.stdin.close()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()
    if process.returncode:
        raise RuntimeError(f"Vision CLI exited with code {process.returncode}")


def validate(answer):
    if "error" in answer:
        if not isinstance(answer["error"], str) or not answer["error"]:
            raise ValueError("Malformed CLI error")
        return
    if answer["confidence"] not in ("low", "medium", "high"):
        raise ValueError("Missing confidence category")
    for zone in ZONES:
        value, half = answer["measurements"][zone], answer["uncertainty"][zone]
        if value is not None and (not math.isfinite(value) or value <= 0):
            raise ValueError(f"Invalid {zone} result")
        if half is not None and (not math.isfinite(half) or half < 0 or value is None):
            raise ValueError(f"Invalid {zone} uncertainty")
    if not isinstance(answer.get("has_cutout"), bool):
        raise ValueError("Missing cutout indicator")


def observe(scene, condition, repeat, method, sample, answer, ms):
    validate(answer)
    estimates = answer.get("measurements", {})
    widths = answer.get("uncertainty", {})
    corners = answer.get("corners")
    diagnostics = answer.get("diagnostics", {})
    short_edge = min(
        math.dist(p, sample.corners[(i + 1) % 4]) for i, p in enumerate(sample.corners)
    )
    measured = sum(estimates.get(zone) is not None for zone in ZONES)
    if "error" in answer:
        outcome = "rejected"
    elif measured == len(ZONES):
        outcome = "ok"
    elif measured:
        outcome = "partial"
    else:
        outcome = "abstained"
    row = {
        "category": scene.category,
        "reference": scene.reference,
        "condition": condition,
        "repeat": repeat,
        "seed": scene.seed,
        "method": method,
        "outcome": outcome,
        "confidence": answer.get("confidence"),
        "elapsed_ms": round3(ms),
        "has_corners": corners is not None,
        "true_short_edge_px": round3(short_edge),
        "corner_rmse_px": round3(corner_rmse(sample.corners, corners)),
        "calibration": diagnostics.get("calibration"),
        "landmarks": diagnostics.get("landmarks"),
        "stabilization_px": diagnostics.get("stabilization_px"),
        "sensitivity_cm_per_px": diagnostics.get("sensitivity_cm_per_px"),
        "has_cutout": answer.get("has_cutout", False),
        "warnings": len(answer.get("warnings", [])),
    }
    readings = []
    for zone in ZONES:
        row[f"{zone}_cm"] = estimates.get(zone)
        row[f"{zone}_uncertainty_cm"] = widths.get(zone)
        readings.append(
            Reading(
                "synthetic",
                scene.category,
                scene.category,
                "renderer",
                condition,
                scene.reference,
                repeat,
                method,
                zone,
                sample.dimensions[zone],
                estimates.get(zone),
                widths.get(zone),
                answer.get("confidence"),
            )
        )
    return row, readings


def _run(call, image_path):
    def send(scene, corrections):
        payload = {
            "image_path": str(image_path),
            "category": scene.category,
            "reference": scene.reference,
            **corrections,
        }
        return call(payload)

    rows, readings, controls = [], [], []
    # Untimed warmup, separate from the balanced matrix.
    image_path.write_bytes(render(Scene()).jpeg)
    warmup, _ = send(Scene(), {})
    validate(warmup)
    if "error" in warmup:
        raise RuntimeError("The local vision CLI could not read the warmup scene")
    for condition, repeat, scene in cases():
        sample = render(scene)
        image_path.write_bytes(sample.jpeg)
        detected = None
        for method in METHODS:
            answer, ms = send(scene, edits(sample, method, scene.seed, detected))
            if method == "automatic":
                detected = answer.get("corners")
            row, measured = observe(scene, condition, repeat, method, sample, answer, ms)
            rows.append(row)
            readings.extend(measured)
    for index, (control, ref, repeat) in enumerate(
        itertools.product(CONTROLS, REFERENCES, REPEATS)
    ):
        scene = Scene(reference=ref, control=control, seed=5000 + index)
        image_path.write_bytes(render(scene).jpeg)
        answer, ms = send(scene, {})
        validate(answer)
        controls.append(
            {
                "case": control,
                "reference": ref,
                "repeat": repeat,
                "seed": scene.seed,
                "elapsed_ms": round3(ms),
                "has_corners": answer.get("corners") is not None,
                "any_estimate": any(v is not None for v in answer.get("measurements", {}).values()),
                "confidence": answer.get("confidence"),
                "rejected": "error" in answer,
            }
        )
    return rows, readings, controls


def _mismatches(call, image_path):
    """Deliberately select the wrong rectangle. No such case belongs in valid-run averages."""
    for actual, selected in itertools.permutations(REFERENCES, 2):
        scene = Scene(reference=actual)
        sample = render(scene)
        image_path.write_bytes(sample.jpeg)
        for method in ("automatic", "exact_points"):
            answer, _ = call(
                {
                    "image_path": str(image_path),
                    "category": scene.category,
                    "reference": selected,
                    **edits(sample, method, scene.seed),
                }
            )
            validate(answer)
            values = answer.get("measurements", {})
            chest = values.get("chest")
            truth = sample.dimensions["chest"]
            yield {
                "actual": actual,
                "selected": selected,
                "method": method,
                "has_corners": answer.get("corners") is not None,
                "any_estimate": any(v is not None for v in values.values()),
                "truth_cm": truth,
                "estimated_chest_cm": chest,
                "absolute_error_cm": round3(abs(chest - truth)) if chest is not None else None,
                "confidence": answer.get("confidence"),
                "warnings": len(answer.get("warnings", [])),
                "rejected": "error" in answer,
            }


def _summary(rows, readings, controls, mismatches, output):
    protocol = Path(os.path.relpath(ROOT / "README.md", output)).as_posix()
    lines = [
        "# Synthetic geometry run",
        "",
        f"Recorded {datetime.now(UTC).date()} UTC · {platform.system()} {platform.machine()} · "
        f"Python {platform.python_version()} · NumPy {np.__version__} · OpenCV {cv2.__version__}",
        "",
        "**Engineering evidence only.** No real garments, people, model calls or tape readings. "
        f"The same two rendered silhouettes recur across these tests. See the [protocol]({protocol}).",
        "",
        "## Results by method",
        "",
        "| Method | All four zones | Median ms | p95 ms |",
        "| --- | ---: | ---: | ---: |",
    ]
    for method in METHODS:
        trials = [r for r in rows if r["method"] == method]
        times = [r["elapsed_ms"] for r in trials]
        ok = sum(r["outcome"] == "ok" for r in trials)
        lines.append(
            f"| {method.replace('_', ' ')} | {ok}/{len(trials)} | {median(times):.1f} | {percentile95(times):.1f} |"
        )
    lines += [
        "",
        "Milliseconds include file read, JPEG decode, analysis and local CLI communication after "
        "one warmup. They exclude rendering, web transport, user edits and try-on.",
        "",
        "| Method | Zone | Measured | MAE cm | Median cm | Worst cm | Within 2 cm / scheduled |",
        "| --- | --- | ---: | ---: | ---: | ---: | ---: |",
    ]

    def display(value):
        return "n/a" if value is None else f"{value:.2f}"

    for method, zone in itertools.product(METHODS, ZONES):
        m = summarize([r for r in readings if r.method == method and r.zone == zone])
        lines.append(
            f"| {method.replace('_', ' ')} | {zone} | {m['measured']}/{m['attempted']} | "
            f"{display(m['mae_cm'])} | {display(m['median_ae_cm'])} | "
            f"{display(m['max_ae_cm'])} | {m['within_2cm']}/{m['attempted']} |"
        )
    auto = [r for r in rows if r["method"] == "automatic"]
    markers = sum(r["has_corners"] for r in auto)
    aligned = sum(r["has_corners"] and r["corner_rmse_px"] <= 3 for r in auto)
    cutouts = sum(r["has_cutout"] for r in auto)
    lines += [
        "",
        "Errors summarize returned estimates only. Coverage and the final column include all attempts. "
        "Both edit arms use identical simulated endpoint noise. Line edits keep the detected "
        "marker and jittered edits perturb all points. Exact points test the transform with known inputs.",
        "",
        f"Automatic results supplied corners in {markers}/{len(auto)} cases. "
        f"{aligned}/{len(auto)} were within 3 px corner RMS error. "
        f"{cutouts}/{len(auto)} returned a cutout. Presence alone cannot verify cutout quality.",
        "",
        "## Flat chest by reference",
        "",
        "| Marker | Automatic readings | Within 2 cm / scheduled | MAE cm | Worst cm | Interval hits |",
        "| --- | ---: | ---: | ---: | ---: | ---: |",
    ]
    for reference, label in (
        ("target", "Printed target"),
        ("card", "Blank card"),
        ("a4", "A4 sheet"),
    ):
        m = summarize(
            [
                r
                for r in readings
                if r.reference == reference and r.method == "automatic" and r.zone == "chest"
            ]
        )
        lines.append(
            f"| {label} | {m['measured']}/{m['attempted']} | {m['within_2cm']}/{m['attempted']} | "
            f"{display(m['mae_cm'])} | {display(m['max_ae_cm'])} | {m['covered']}/{m['intervals']} |"
        )
    lines += [
        "",
        "An interval hit means the displayed range contains the true flat width. "
        "This count evaluates a heuristic range for this renderer.",
        "",
        "![Mean absolute flat chest error and coverage by marker](synthetic-chest.svg)",
        "",
        "## Negative controls",
        "",
        "These scenes omit, crop or partly cover the reference. Any numeric result needs review.",
        "",
        "| Control | Corners returned | Any measurement |",
        "| --- | ---: | ---: |",
    ]
    for case in CONTROLS:
        group = [r for r in controls if r["case"] == case]
        lines.append(
            f"| {case} | {sum(r['has_corners'] for r in group)}/{len(group)} | "
            f"{sum(r['any_estimate'] for r in group)}/{len(group)} |"
        )
    lines += [
        "",
        "## Selecting the wrong reference",
        "",
        f"The extra [reference mismatch cases](mismatches.csv) returned at least one estimate in "
        f"{sum(r['any_estimate'] for r in mismatches)}/{len(mismatches)} deliberate mismatches. "
        "These tests pair all incorrect selections on a level top with automatic or exact points. "
        "They are excluded from the main matrix. Always check the actual rectangle and both physical sides. "
        "A shape alone cannot determine absolute size.",
        "",
        "See [run metadata](run.json), [all calls](runs.csv), [controls](controls.csv), "
        "[split by reference](summary.csv), "
        "[per-zone errors](observations.csv), [case breakdown](conditions.csv) and "
        "[paired comparisons](paired.csv).",
        "",
    ]
    return "\n".join(lines)


def _metadata(binary: Path):
    root = ROOT.parent
    sources = [
        *sorted((root / "backend/vision/src").rglob("*.rs")),
        root / "backend/vision/Cargo.toml",
        ROOT / "benchmark.py",
        ROOT / "scenes.py",
        ROOT / "metrics.py",
    ]
    return {
        "kind": "synthetic",
        "recorded_utc": datetime.now(UTC).isoformat(timespec="seconds"),
        "platform": f"{platform.system()} {platform.machine()}",
        "python": platform.python_version(),
        "numpy": np.__version__,
        "opencv": cv2.__version__,
        "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
        "source_sha256": {
            path.relative_to(root).as_posix(): hashlib.sha256(
                path.read_bytes().replace(b"\r\n", b"\n")
            ).hexdigest()
            for path in sources
        },
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=BINARY)
    parser.add_argument("--output", type=Path, default=ROOT / "private" / "benchmark")
    args = parser.parse_args()
    cv2.setNumThreads(1)
    with tempfile.TemporaryDirectory(prefix="pocketfit-") as directory, cli(args.binary) as call:
        metadata = _metadata(args.binary)
        image_path = Path(directory) / "render.jpg"
        rows, readings, controls = _run(call, image_path)
        mismatches = list(_mismatches(call, image_path))
    report(args.output, readings)
    (args.output / "run.json").write_text(json.dumps(metadata, indent=2) + "\n", encoding="utf-8")
    write_csv(args.output / "runs.csv", rows)
    write_csv(args.output / "controls.csv", controls)
    write_csv(args.output / "mismatches.csv", mismatches)
    summary = _summary(rows, readings, controls, mismatches, args.output)
    (args.output / "README.md").write_text(summary, encoding="utf-8")
    print(f"{len(rows)} synthetic measurements, {len(controls)} controls")
    for method in METHODS:
        print(method, dict(Counter(r["outcome"] for r in rows if r["method"] == method)))
    print(f"Negative controls returning any estimate: {sum(r['any_estimate'] for r in controls)}")
    print(
        f"Deliberate mismatches returning any estimate: {sum(r['any_estimate'] for r in mismatches)}/{len(mismatches)}"
    )
    print("Evidence written to", args.output)


if __name__ == "__main__":
    main()
