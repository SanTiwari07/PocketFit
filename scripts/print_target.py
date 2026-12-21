"""Build the A4 scale target. Run from any directory with reportlab installed."""
from pathlib import Path

from reportlab.lib.colors import HexColor
from reportlab.lib.pagesizes import A4
from reportlab.lib.units import mm
from reportlab.pdfgen import canvas

OUTPUT = Path(__file__).resolve().parents[1] / "frontend/public/pocketfit-target.pdf"
INK, ACCENT, MUTED = "#18251f", "#115642", "#48554f"


def label(x, y, s, pts=11, color=INK, font="Helvetica"):
    page.setFont(font, pts)
    page.setFillColor(HexColor(color))
    page.drawString(x * mm, y * mm, s)


if __name__ == "__main__":
    page = canvas.Canvas(str(OUTPUT), pagesize=A4, invariant=1)
    page.setTitle("PocketFit | 150 x 100 mm calibration target")
    page.setAuthor("Team Peach")
    label(24, 271, "PocketFit", 21, ACCENT, "Helvetica-Bold")
    label(143, 272, "MEASUREMENT GUIDE", 9, MUTED, "Helvetica-Bold")
    label(24, 252, "Print at actual size", 28, INK, "Times-Roman")
    label(24, 242, "Choose A4 paper and 100% scale. Turn off Fit to page and any printer scaling.", 11)
    label(24, 235, "Verify the outer edges against a ruler before you measure a garment.", 11)

    # A filled frame avoids stroke placement changing the outer metric bounds.
    page.setFillColorRGB(0, 0, 0)
    page.rect(30 * mm, 118 * mm, 150 * mm, 100 * mm, stroke=0, fill=1)
    page.setFillColorRGB(1, 1, 1)
    page.rect(34 * mm, 122 * mm, 142 * mm, 92 * mm, stroke=0, fill=1)
    page.setLineCap(0)
    page.setLineWidth(1.2 * mm)
    page.line(80 * mm, 168 * mm, 130 * mm, 168 * mm)
    for x in (80, 130):
        page.line(x * mm, 163 * mm, x * mm, 173 * mm)

    label(30, 109, "150 mm wide  x  100 mm high", 11, INK, "Helvetica-Bold")
    label(115, 109, "Middle marks 50 mm apart", 11, MUTED)
    label(24, 90, "Before your first photo", 20, INK, "Times-Roman")
    steps = [
        ("Check", "Measure both outside edges and the centre-to-centre line. Reprint if off scale."),
        ("Cut", "Leave a narrow white margin outside the black frame. Keep all four corners intact."),
        ("Place", "Lay the target flat beside the top with a gap. Keep the collar up and smooth folds."),
        ("Capture", "Hold your phone directly above. Keep the full top and all four corners in view."),
    ]
    for i, (heading, detail) in enumerate(steps):
        y = 78 - i * 11
        label(24, y, heading, 10, ACCENT, "Helvetica-Bold")
        label(45, y, detail, 10)
    label(24, 25, "Use this blank target. Keep people, payment cards and private documents out of frame.", 10, MUTED)
    page.showPage()
    page.save()
