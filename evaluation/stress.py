"""Probe automatic flat chest under combined camera and image perturbations."""

import argparse
import hashlib
import json
import tempfile
from dataclasses import asdict
from pathlib import Path

import cv2
import numpy as np

from .benchmark import BINARY, ROOT, _metadata, cli, observe
from .metrics import summarize, write_csv
from .scenes import REFERENCES, Scene, render


def scenes():
    for i in range(96):
        seed = 20261221 + i
        rng = np.random.default_rng(seed)
        yield Scene(
            "top" if i % 2 == 0 else "jacket",
            tuple(REFERENCES)[i % 3],
            seed,
            roll=rng.uniform(-21, 21),
            pitch=rng.uniform(-15, 15),
            yaw=rng.uniform(-12, 12),
            marker_angle=rng.uniform(-80, 80),
            width=int(rng.choice([860, 1080, 1480])),
            noise=rng.uniform(1, 8),
            blur=rng.uniform(0.3, 1.15),
            quality=int(rng.integers(65, 96)),
        )


def probe(call, path):
    for scene in scenes():
        sample = render(scene)
        path.write_bytes(sample.jpeg)
        answer, ms = call(
            {
                "image_path": str(path),
                "category": scene.category,
                "reference": scene.reference,
            }
        )
        row, readings = observe(scene, f"seed-{scene.seed}", 1, "automatic", sample, answer, ms)
        chest = next(r for r in readings if r.zone == "chest")
        yield (
            chest,
            {
                **asdict(scene),
                "true_short_edge_px": row["true_short_edge_px"],
                "corner_rmse_px": row["corner_rmse_px"],
                "has_corners": row["has_corners"],
                "warnings": row["warnings"],
                "rejected": "error" in answer,
                **chest.record(),
            },
        )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=BINARY)
    parser.add_argument("--output", type=Path, default=ROOT / "private" / "stress")
    args = parser.parse_args()
    cv2.setNumThreads(1)
    metadata = _metadata(args.binary)
    metadata["source_sha256"]["evaluation/stress.py"] = hashlib.sha256(
        Path(__file__).read_bytes().replace(b"\r\n", b"\n")
    ).hexdigest()
    with tempfile.TemporaryDirectory(prefix="pocketfit-") as folder, cli(args.binary) as call:
        readings, rows = zip(*probe(call, Path(folder) / "sample.jpg"), strict=True)
    summary = [
        {"reference": ref, **summarize([r for r in readings if r.reference == ref])}
        for ref in REFERENCES
    ]
    args.output.mkdir(parents=True, exist_ok=True)
    write_csv(args.output / "chest.csv", rows)
    write_csv(args.output / "summary.csv", summary)
    (args.output / "run.json").write_text(json.dumps(metadata, indent=2) + "\n", encoding="utf-8")
    for entry in summary:
        print(entry)


if __name__ == "__main__":
    main()
