"""Inspect the local PDF releases and render proof sheets. Requires PyMuPDF and Pillow."""

import csv
from pathlib import Path
from urllib.parse import unquote, urlsplit

import pymupdf as fitz
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "tmp" / "publications"
RESEARCH = ROOT / "docs" / "research"
OUTPUTS = [
    (RESEARCH / "PocketFit_Research_Dossier.pdf", "dossier", 26),
    (ROOT / "docs" / "submission" / "one-page-pitch.pdf", "pitch", 1),
]


def require(condition, message):
    if not condition:
        raise ValueError(message)


def inspect(path, title, count):
    links = set()
    named = set()
    previews = []
    with fitz.open(path) as document:
        require(
            len(document) == count and not document.needs_pass,
            "Check number of pages or lock",
        )
        require("Team Peach" in document.metadata["title"], "Missing title credit")
        require(not document.is_repaired and document.get_toc(), "Check PDF structure")
        for index, page in enumerate(document, start=1):
            rect = page.rect
            require(
                abs(rect.width - 595) < 1 and abs(rect.height - 842) < 1,
                "Check A4 size",
            )
            text = page.get_text()
            require("PocketFit" in text and "Team Peach" in text, f"Check page {index}")
            require(f"{index:02} / {count:02}" in text, f"Check page numbering {index}")
            for word in page.get_text("words"):
                x0, y0, x1, y1 = word[:4]
                require(
                    x0 >= 30
                    and y0 >= 23
                    and x1 <= rect.width - 30
                    and y1 <= rect.height - 22,
                    f"Check text boundary {index} {word}",
                )
            for link in page.get_links():
                if "uri" in link:
                    address = link["uri"]
                    parsed = urlsplit(address)
                    require(
                        parsed.scheme == "https" and parsed.hostname, f"Check {address}"
                    )
                    links.add(unquote(address))
                else:
                    require(0 <= link["page"] < count, "Invalid internal link")
                    named.add(link["page"] + 1)
            pixmap = page.get_pixmap(matrix=fitz.Matrix(1.55, 1.55), alpha=False)
            img = Image.frombytes("RGB", (pixmap.width, pixmap.height), pixmap.samples)
            img.save(OUT / f"{title}-{index:02}.png")
            img.thumbnail((277, 392), Image.Resampling.LANCZOS)
            previews.append(img)
    if title == "dossier":
        with (RESEARCH / "source-register.csv").open(
            encoding="utf-8", newline=""
        ) as stream:
            records = list(csv.DictReader(stream))
        require(
            len(records) == len({r["id"] for r in records}) == 60,
            "Invalid source register",
        )
        missing = {r["id"]: r["url"] for r in records if unquote(r["url"]) not in links}
        require(not missing, f"Sources missing clickable URLs {missing}")
        require(set(range(3, 23)) <= named, "Missing chapter link")
    for offset in range(0, len(previews), 9):
        group = previews[offset : offset + 9]
        sheet = Image.new("RGB", (3 * 293, ((len(group) + 2) // 3) * 420), "#dce2de")
        draw = ImageDraw.Draw(sheet)
        for n, preview in enumerate(group):
            x, y = (n % 3) * 293 + 8, (n // 3) * 420 + 8
            sheet.paste(preview, (x, y))
            draw.text((x + 122, y + 395), f"{offset + n + 1:02}", fill="#133225")
        sheet.save(OUT / f"{title}-proof-{offset // 9 + 1}.png")
    print(
        f"{path.name}: {count} pages, {len(links)} unique HTTPS destinations, "
        f"{len(named)} chapter destinations, {len(previews)} pages rendered"
    )


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for publication in OUTPUTS:
        inspect(*publication)
