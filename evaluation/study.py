"""Private physical study planner and analysis. Uses only the Python standard library."""

import argparse
import csv
import itertools
import json
import math
import random
import re
from collections import defaultdict
from pathlib import Path
from statistics import median

from .metrics import ZONES, Reading, percentile95, report, write_csv

ROOT = Path(__file__).resolve().parent
KEY = ("item", "device", "condition", "reference", "repeat", "method")
METHODS = ("automatic", "corrected")
CONDITIONS = ("controlled", "stall")
REFERENCES = ("target", "card", "a4")
FAILURES = {"no_marker", "bad_outline", "rejected", "error", "aborted", "not_run"}


def _rows(path):
    expected = (ROOT / path.name).read_text(encoding="utf-8").splitlines()[0].split(",")
    with path.open(encoding="utf-8-sig", newline="") as file:
        reader = csv.DictReader(file)
        if reader.fieldnames != expected:
            raise ValueError(f"Check the header in {path.name}")
        for row in reader:
            if None in row or None in row.values():
                raise ValueError(f"{path.name} line {reader.line_num} has missing or extra columns")
            yield {key: value.strip() for key, value in row.items()}


def _number(text, name, *, allow_zero=False):
    try:
        value = float(text)
    except ValueError as exc:
        raise ValueError(f"{name} must be numeric") from exc
    if not math.isfinite(value) or value < 0 or (value == 0 and not allow_zero):
        raise ValueError(f"Invalid {name}")
    return value


def inventory(directory: Path):
    items = {}
    for row in _rows(directory / "garments.csv"):
        item = row["item"]
        if not re.fullmatch(r"G[0-9]{3,5}", item) or item in items:
            raise ValueError("Assign each garment a unique code, for example G001")
        if row["split"] not in ("calibration", "holdout") or row["category"] not in (
            "top",
            "jacket",
        ):
            raise ValueError(f"{item} has an invalid split or category")
        truth = {}
        for zone in ZONES:
            a, b = row[f"{zone}_a_cm"], row[f"{zone}_b_cm"]
            if zone in ("shoulder", "sleeve") and not a and not b:
                continue
            values = [_number(x, f"{item} tape {zone}") for x in (a, b)]
            if max(values) > 250 or abs(values[0] - values[1]) > 0.5:
                raise ValueError(f"Recheck both {zone} tape readings for {item} before enrollment")
            truth[zone] = sum(values) / 2
        items[item] = {"split": row["split"], "category": row["category"], "truth": truth}
    if not items:
        raise ValueError("No physical observations. Enter two independent tape readings first")
    return items


def initialize(directory: Path):
    directory.mkdir(parents=True, exist_ok=False)
    for name in ("garments.csv", "results.csv"):
        header = (ROOT / name).read_text(encoding="utf-8").splitlines()[0]
        (directory / name).write_text(header + "\n", encoding="utf-8")


def schedule(directory: Path, devices, conditions, references, repeats):
    items = inventory(directory)
    if any(not re.fullmatch("D[0-9]{2,3}", code) for code in devices):
        raise ValueError("Use device codes such as D01")
    if not 2 <= repeats <= 10:
        raise ValueError("Use 2–10 independent captures per condition")
    for group in (devices, conditions, references):
        if not group or len(set(group)) != len(group):
            raise ValueError("Choose distinct devices, conditions and references")
    plan = directory / "schedule.json"
    if plan.exists() or list(_rows(directory / "results.csv")):
        raise ValueError("A schedule or results already exist. Use another study name")
    captures = list(
        itertools.product(items, devices, conditions, references, range(1, repeats + 1))
    )
    random.Random(20261221).shuffle(captures)
    captures.sort(key=lambda capture: items[capture[0]]["split"])
    keys = [[*capture[:-1], str(capture[-1]), method] for capture in captures for method in METHODS]
    plan.write_text(json.dumps({"items": items, "keys": keys}, indent=2) + "\n", encoding="utf-8")
    header = (ROOT / "results.csv").read_text(encoding="utf-8").splitlines()[0].split(",")
    with (directory / "results.csv").open("w", newline="", encoding="utf-8") as file:
        writer = csv.DictWriter(file, fieldnames=header, lineterminator="\n")
        writer.writeheader()
        for key in keys:
            writer.writerow({**dict(zip(KEY, key, strict=True)), "outcome": "pending"})
    return len(captures)


def _measurements(row, info):
    outcome = row["outcome"]
    if outcome not in FAILURES | {"ok", "partial"}:
        raise ValueError("Record an outcome for every row, including skipped attempts")
    if row["confidence"] not in {"low", "medium", "high"}:
        if outcome not in FAILURES or row["confidence"]:
            raise ValueError("Expected high, medium or low confidence")
    if outcome == "not_run":
        if row["elapsed_ms"] or row["confidence"] or row["marker_ok"] or row["cutout_ok"]:
            raise ValueError("A skipped attempt cannot have observations")
    else:
        _number(row["elapsed_ms"], "elapsed_ms")
        for field in ("marker_ok", "cutout_ok"):
            if row[field] not in {"yes", "no", "unknown"}:
                raise ValueError(f"Set {field} to yes, no or unknown")
    # Keep wrong-marker numeric predictions in the error distribution. The marker
    # review flag is reported separately, even when a wrong answer looks plausible.
    values = {}
    for zone in ZONES:
        value, width = row[f"{zone}_cm"], row[f"{zone}_uncertainty_cm"]
        if value and zone not in info["truth"]:
            raise ValueError(f"No tape comparison specified for {zone}")
        if width and not value:
            raise ValueError(f"Missing {zone} prediction for reported interval")
        if value:
            values[zone] = (
                _number(value, f"{zone}_cm"),
                _number(width, f"{zone} uncertainty", allow_zero=True) if width else None,
            )
    if outcome == "ok" and len(values) != len(info["truth"]):
        raise ValueError("Provide every applicable estimate or mark partial")
    if outcome == "partial" and not 0 < len(values) < len(info["truth"]):
        raise ValueError("Partial requires both present and absent estimates")
    if outcome in FAILURES and values:
        raise ValueError("Do not substitute tape or zero for a failed measurement")
    return values


def analyze_study(directory: Path):
    plan = json.loads((directory / "schedule.json").read_text(encoding="utf-8"))
    items = inventory(directory)
    if items != plan["items"]:
        raise ValueError("The enrolled garment list, split or tape means changed")
    scheduled = {tuple(key) for key in plan["keys"]}
    readings, captures = [], defaultdict(list)
    for number, row in enumerate(_rows(directory / "results.csv"), start=2):
        key = tuple(row[k] for k in KEY)
        if key not in scheduled:
            raise ValueError(f"Unscheduled or duplicate result on line {number}")
        scheduled.remove(key)
        item, device, condition, reference, repeat, method = key
        info = items[item]
        try:
            values = _measurements(row, info)
        except ValueError as exc:
            raise ValueError(f"results.csv line {number}. {exc}") from exc
        captures[info["split"], condition, reference, method].append(row)
        for zone, truth in info["truth"].items():
            readings.append(
                Reading(
                    info["split"],
                    item,
                    info["category"],
                    device,
                    condition,
                    reference,
                    int(repeat),
                    method,
                    zone,
                    truth,
                    *values.get(zone, (None, None)),
                    confidence=row["confidence"] or None,
                )
            )
    if scheduled:
        raise ValueError(f"Missing {len(scheduled)} scheduled rows. Mark unrun captures as not_run")
    output = directory / "report"
    report(output, readings)
    timing = []
    for (split, condition, reference, method), rows in sorted(captures.items()):
        elapsed = [float(r["elapsed_ms"]) for r in rows if r["elapsed_ms"]]
        timing.append(
            {
                "split": split,
                "condition": condition,
                "reference": reference,
                "method": method,
                "scheduled": len(rows),
                "timed": len(elapsed),
                "median_ms": median(elapsed) if elapsed else None,
                "p95_ms": percentile95(elapsed),
                "marker_ok": sum(r["marker_ok"] == "yes" for r in rows),
                "cutout_ok": sum(r["cutout_ok"] == "yes" for r in rows),
                **{
                    name: sum(r["outcome"] == name for r in rows)
                    for name in sorted(FAILURES | {"ok", "partial"})
                },
            }
        )
    write_csv(output / "runs.csv", timing)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--study", default="pilot", help="An anonymous local study code")
    actions = parser.add_subparsers(dest="action", required=True)
    actions.add_parser("init", help="Copy the blank sheets to an ignored folder")
    plan = actions.add_parser("schedule", help="Freeze inventory and generate the run order")
    plan.add_argument("--devices", nargs="+", default=["D01"])
    plan.add_argument("--conditions", choices=CONDITIONS, nargs="+", default=list(CONDITIONS))
    plan.add_argument("--references", choices=REFERENCES, nargs="+", default=list(REFERENCES))
    plan.add_argument("--repeats", type=int, default=3)
    actions.add_parser("report", help="Check completeness and summarize the study")
    args = parser.parse_args()
    if not re.fullmatch("[a-zA-Z0-9_-]{1,40}", args.study):
        parser.error("Choose a short study code using letters, digits, hyphens or underscores")
    directory = ROOT / "private" / args.study
    try:
        if args.action == "init":
            initialize(directory)
            print("Fill in", directory / "garments.csv")
        elif args.action == "schedule":
            count = schedule(
                directory, args.devices, args.conditions, args.references, args.repeats
            )
            print(f"Scheduled {count} captures with two rows each in", directory / "results.csv")
        else:
            print("Private results saved to", analyze_study(directory))
    except (OSError, ValueError, csv.Error) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
