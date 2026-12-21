"""Summaries for rendered and tape studies. A missing prediction is a failed attempt."""

import csv
from collections import defaultdict
from collections.abc import Iterable
from dataclasses import dataclass
from html import escape
from math import ceil, sqrt
from pathlib import Path
from statistics import mean, median

ZONES = ("chest", "shoulder", "length", "sleeve")


@dataclass(frozen=True)
class Reading:
    split: str
    item: str
    category: str
    device: str
    condition: str
    reference: str
    repeat: int
    method: str
    zone: str
    truth: float
    prediction: float | None
    uncertainty: float | None
    confidence: str | None = None

    @property
    def error(self) -> float | None:
        return None if self.prediction is None else self.prediction - self.truth

    @property
    def capture(self):
        return self.item, self.device, self.condition, self.reference, self.repeat, self.zone

    def record(self):
        return {
            "split": self.split,
            "item": self.item,
            "category": self.category,
            "device": self.device,
            "condition": self.condition,
            "reference": self.reference,
            "repeat": self.repeat,
            "method": self.method,
            "zone": self.zone,
            "truth_cm": round3(self.truth),
            "estimate_cm": self.prediction,
            "uncertainty_cm": self.uncertainty,
            "confidence": self.confidence,
            "absolute_error_cm": round3(abs(self.error)) if self.error is not None else None,
        }


def round3(value):
    return None if value is None else round(value, 3)


def percentile95(values):
    return sorted(values)[ceil(len(values) * 0.95) - 1] if values else None


def grouped(rows, fields):
    groups = defaultdict(list)
    for row in rows:
        groups[tuple(getattr(row, field) for field in fields)].append(row)
    for group, members in sorted(groups.items()):
        yield dict(zip(fields, group, strict=True)), members


def summarize(rows: list[Reading]) -> dict:
    """Errors are conditional on success. 'within_2cm' uses every scheduled observation."""
    if not rows:
        raise ValueError("No observations")
    errors = [r.error for r in rows if r.error is not None]
    deviations = [abs(e) for e in errors]
    intervals = [r for r in rows if r.error is not None and r.uncertainty is not None]
    # Pool variances within matching repeated captures of a single item and zone.
    groups = ("split", "item", "device", "condition", "reference", "method", "zone")
    ss, df, repeated = 0, 0, 0
    for _, group in grouped(rows, groups):
        values = [r.prediction for r in group if r.prediction is not None]
        if len(values) > 1:
            centre = mean(values)
            ss += sum((x - centre) ** 2 for x in values)
            df += len(values) - 1
            repeated += 1
    return {
        "attempted": len(rows),
        "measured": len(errors),
        "failed": len(rows) - len(errors),
        "failed_pct": round3(100 * (len(rows) - len(errors)) / len(rows)),
        "mae_cm": round3(mean(deviations)) if errors else None,
        "median_ae_cm": round3(median(deviations)) if errors else None,
        "max_ae_cm": round3(max(deviations, default=None)),
        "bias_cm": round3(mean(errors)) if errors else None,
        "within_2cm": sum(x <= 2.0 for x in deviations),
        "within_2cm_pct": round3(100 * sum(x <= 2.0 for x in deviations) / len(rows)),
        "intervals": len(intervals),
        "covered": sum(abs(r.error) <= r.uncertainty + 1e-9 for r in intervals),
        "repeat_groups": repeated,
        "repeat_sd_cm": round3(sqrt(ss / df)) if df else None,
    }


def paired(rows: list[Reading], other: str):
    """A paired comparison cannot improve just by dropping the difficult cases."""
    values = {(r.capture, r.method): r.error for r in rows}
    a, b = [], []
    recovered = lost = 0
    for row in rows:
        if row.method != "automatic":
            continue
        left, right = row.error, values[row.capture, other]
        if left is not None and right is not None:
            a.append(abs(left))
            b.append(abs(right))
        recovered += int(left is None and right is not None)
        lost += int(left is not None and right is None)
    return {
        "paired": len(a),
        "automatic_mae_cm": round3(mean(a)) if a else None,
        "other_mae_cm": round3(mean(b)) if b else None,
        "recovered": recovered,
        "lost": lost,
    }


def write_csv(path: Path, rows: Iterable[dict]):
    iterator = iter(rows)
    first = next(iterator)
    with path.open("w", newline="", encoding="utf-8") as f:
        writer = csv.DictWriter(f, fieldnames=list(first), lineterminator="\n")
        writer.writeheader()
        writer.writerow(first)
        writer.writerows(iterator)


def _chart(path: Path, split: str, rows: list[dict]):
    """An editable figure. No observations is distinct from a measured zero."""
    title = "Synthetic scenes" if split == "synthetic" else f"Physical study · {split}"
    height = 136 + 38 * len(rows)
    largest = max(2.0, max((row["mae_cm"] or 0) for row in rows))
    references = {"a4": "A4 sheet", "card": "Blank card", "target": "Printed target"}
    methods = {
        "automatic": ("Automatic", "#235c4d"),
        "line_edits": ("Line edits", "#487a6e"),
        "jittered_edits": ("Jittered edits", "#ac5733"),
        "exact_points": ("Exact points", "#59636a"),
        "corrected": ("Reviewed", "#ac5733"),
    }
    rows.sort(key=lambda r: (r["reference"], list(methods).index(r["method"])))
    svg = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="820" height="{height}" '
        f'viewBox="0 0 820 {height}" role="img" aria-labelledby="title description">',
        f'<title id="title">{escape(title)} · Flat chest width</title>',
        '<desc id="description">Mean absolute error in centimetres over returned values, '
        "with successful measurements divided by all scheduled attempts.</desc>",
        '<rect width="100%" height="100%" fill="#fbfaf6"/>',
        '<g font-family="Arial, sans-serif" font-size="15" fill="#183830">',
        f'<text x="24" y="34" font-size="22" font-weight="bold">{escape(title)} · Flat chest width</text>',
        '<text x="24" y="60">Lower error is better. A missing estimate counts against coverage.</text>',
        '<g font-weight="bold"><text x="24" y="96">Reference</text><text x="148" y="96">Method</text>',
        '<text x="308" y="96">Mean absolute error (cm)</text>',
        '<text x="698" y="96">Measured</text></g>',
    ]
    for index, row in enumerate(rows):
        y = 128 + 38 * index
        value = row["mae_cm"]
        method, color = methods[row["method"]]
        reference = references[row["reference"]]
        svg.extend(
            [
                f'<text x="24" y="{y}">{escape(reference)}</text>',
                f'<text x="148" y="{y}">{escape(method)}</text>',
                f'<text x="698" y="{y}">{row["measured"]} / {row["attempted"]}</text>',
            ]
        )
        if value is None:
            svg.append(f'<text x="308" y="{y}">No values</text>')
        else:
            width = 275 * value / largest
            svg.append(
                f'<rect x="308" y="{y - 13}" width="{width:.2f}" height="14" fill="{color}"/>'
            )
            svg.append(f'<text x="{318 + width:.2f}" y="{y}">{value:.3f}</text>')
    path.write_text("\n".join([*svg, "</g>", "</svg>", ""]), encoding="utf-8")


def report(directory: Path, readings: list[Reading]):
    if not readings:
        raise ValueError("No measurements scheduled")
    directory.mkdir(exist_ok=True, parents=True)
    write_csv(directory / "observations.csv", (r.record() for r in readings))
    fields = ("split", "reference", "method", "zone")
    summary = [{**ids, **summarize(rows)} for ids, rows in grouped(readings, fields)]
    write_csv(directory / "summary.csv", summary)
    details = ("split", "category", "condition", "device", "reference", "method", "zone")
    write_csv(
        directory / "conditions.csv",
        ({**ids, **summarize(rows)} for ids, rows in grouped(readings, details)),
    )
    methods = sorted({r.method for r in readings} - {"automatic"})
    write_csv(
        directory / "paired.csv",
        (
            {**ids, "other": other, **paired(rows, other)}
            for ids, rows in grouped(readings, ("split", "reference", "zone"))
            for other in methods
        ),
    )
    for split in sorted({r.split for r in readings}):
        chart_rows = [r for r in summary if r["split"] == split and r["zone"] == "chest"]
        _chart(directory / f"{split}-chest.svg", split, chart_rows)
