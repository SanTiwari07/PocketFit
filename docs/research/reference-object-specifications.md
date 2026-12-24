# What belongs next to a shirt?

**DECISION** · Start with blank A4. Prefer a verified printed frame when a plain sheet blends into the background. Use a ruler, leave a visible gap and confirm that both objects lie on one surface. No IDs, bank cards or currency belong in a capture.

| Available | Nominal width × height in mm | What to verify |
|---|---|---|
| A4 | 297 × 210 | Blank outer edges. ISO 216 identifies the paper family. Check both sides of the actual sheet. [R1](https://www.iso.org/standard/36631.html) [R2](https://www.adobe.com/uk/creativecloud/design/discover/a4-format.html) |
| [PocketFit target](../../frontend/public/pocketfit-target.pdf) | 150 × 100 | Print at actual size. Verify the outer black border and the 50 mm check line with a ruler. Discard a resized print. |
| Blank rectangle | 85.60 × 53.98 | Use the intersections of its straight edges. The nominal value is from a prior ID-1 edition. No tolerance certification. [R3](https://webstore.iec.ch/en/publication/11595) [R4](https://www.iso.org/standard/70483.html) |

**TESTED** · The small rectangle met a 2 cm chest check in only 1 of 32 [stress scenes](../../evaluation/synthetic/stress/summary.csv). A single pixel can move a short edge appreciably, especially when extrapolating across the garment. The same aspect ratio at two sizes can pass visual checks.

## Why the travel catalogue stays disabled

| Example | Published nominal dimensions in mm | Ambiguity |
|---|---|---|
| INR 10 | Earlier 137 × 63, newer 123 × 63 | Same value, unequal lengths. [R5](https://rbi.org.in/Scripts/BS_ViewMasDirections.aspx?id=13361) [R6](https://www.rbi.org.in/scripts/FS_PressRelease.aspx?fn=2753&prid=42782) |
| EUR 10, GBP 10 | Europa 127 × 67, Austen about 132 × 69 | Series and rounding matter. [R8](https://www.ecb.europa.eu/euro/banknotes/images/html/ecb.faq_reproduction_rules_euro_banknotes.en.html) [R9](https://www.bankofengland.co.uk/banknotes/polymer-10-pound-note) |
| AUD 10, USD 10 | 137 × 65, about 156 × 66.3 | Windows, creases and conversion from inches. [R10](https://www.banknotes.rba.gov.au/assets/pdf/brochures/banknote-brochure-10-dollars.pdf#page=2) [R11](https://www.uscurrency.gov/denominations/10) |
| INR 10, US quarter, EUR 2 coins | Diameters 27, 24.26, 25.75 | Variant-specific. A circle provides no four ordered corners. [R7](https://www.spmcil.com/wp-content/uploads/2022/08/Annual_Report_2019_20.41cd0ccb-ff6a-4e6e-906a-6e0fe422eaaa-1.pdf#page=49) [R12](https://www.usmint.gov/content/usmint/us/en/learn/coins-and-medals/circulating-coins/coin-specifications.html) [R13](https://www.ecb.europa.eu/euro/coins/common/html/index.ga.html) |

The figures above describe selected issues. There is no banknote recognition or location inference. A circular marker under tilt would require a different calibration method and its own tests.
