"""Untuned synthetic dimensions, one fixed protocol, no team key or personal data."""

import argparse
import hashlib
import json
import math
import random
import tempfile
from dataclasses import asdict, replace
from pathlib import Path

import cv2

from .benchmark import BINARY, ROOT, _metadata, cli, observe
from .challenge import VIEWS, Cut, render
from .metrics import grouped, summarize, write_csv
from .scenes import REFERENCES, Scene

# Derive the seed from the public commit that fixed the eight-cut protocol.
SEED = int("5f8db80", 16)
NEXT_SEED = int("1bacb3a", 16)


def cases(seed=SEED):
    rng = random.Random(seed)
    for i in range(24):
        category = "top" if i % 4 < 2 else "jacket"
        chest = rng.uniform(42, 66)
        length = rng.uniform(49, 82)
        armhole = length * rng.uniform(0.29, 0.40)
        shoulder = chest * rng.uniform(0.73, 0.94)
        reach = (
            chest / 2 + rng.uniform(12, 24)
            if category == "top"
            else shoulder / 2 + rng.uniform(38, 54)
        )
        drop = max(11, armhole - rng.uniform(2, 8)) if category == "top" else rng.uniform(30, 44)
        cut = Cut(
            f"shape-{i + 1:02}",
            category,
            chest,
            shoulder,
            length,
            armhole,
            reach,
            drop,
            rng.uniform(-4.5, 6.5),
            rng.choice(("plain", "stripe", "check", "rib")),
            tuple(rng.randint(25, 166) for _ in range(3)),
        )
        for reference in REFERENCES:
            yield cut, tuple(VIEWS)[i // 4], Scene(category, reference, seed + i, width=1440)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=BINARY)
    parser.add_argument("--output", type=Path)
    parser.add_argument(
        "--fresh", action="store_true", help="Use new dimensions after the striped-jacket fix"
    )
    args = parser.parse_args()
    args.output = args.output or ROOT / "private" / ("validation" if args.fresh else "holdout")
    seed = NEXT_SEED if args.fresh else SEED
    cv2.setNumThreads(1)
    meta = _metadata(args.binary)
    meta["generator_seed"] = seed
    for name in ("challenge.py", "holdout.py"):
        meta["source_sha256"]["evaluation/" + name] = hashlib.sha256(
            (ROOT / name).read_bytes().replace(b"\r\n", b"\n")
        ).hexdigest()
    rows = []
    inputs = []
    with tempfile.TemporaryDirectory(prefix="pocketfit-") as folder, cli(args.binary) as call:
        path = Path(folder) / "sample.jpg"
        for cut, condition, scene in cases(seed):
            sample = render(cut, condition, scene)
            if not math.isclose(sample.dimensions["chest"], cut.chest):
                raise ValueError("Ground-truth width mismatch")
            path.write_bytes(sample.jpeg)
            answer, ms = call(
                {"image_path": str(path), "category": cut.category, "reference": scene.reference}
            )
            _, readings = observe(scene, condition, 1, "automatic", sample, answer, ms)
            rows.extend(replace(r, item=cut.name) for r in readings)
            inputs.append(
                {
                    **asdict(cut),
                    "condition": condition,
                    "reference": scene.reference,
                    "seed": scene.seed,
                    "image_sha256": hashlib.sha256(sample.jpeg).hexdigest(),
                }
            )
    args.output.mkdir(parents=True, exist_ok=True)
    write_csv(args.output / "inputs.csv", inputs)
    write_csv(args.output / "observations.csv", [r.record() for r in rows])
    for filename, fields in (
        ("summary", ["zone"]),
        ("by-marker", ["zone", "reference"]),
        ("by-condition", ["zone", "condition"]),
    ):
        summaries = [{**key, **summarize(group)} for key, group in grouped(rows, fields)]
        write_csv(args.output / (filename + ".csv"), summaries)
        if filename == "summary":
            for summary in summaries:
                print(summary)
    (args.output / "run.json").write_text(json.dumps(meta, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
