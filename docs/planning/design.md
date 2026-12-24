# Design and interaction guide

**Principle** · Keep the garment, the measurement and the next decision visible. Deliberately separate a style image from any physical reading. See the [real screens](../submission/screenshots/) and the [implementation tokens](../../frontend/src/base.css).

| Token | Current use |
|---|---|
| Paper `#fbfaf6`, ink `#18221d` | Reading surface and primary text |
| Forest `#115642`, deep `#083c2f`, pale `#e7f0e9` | Primary action, focus and selected states |
| Amber `#80500f`, red `#9c372b` | Recheck and destructive states with explicit text |
| Secondary `#5a655f`, rule `#dcded6` | Context and separators |
| Newsreader, DM Sans | Editorial headings at 38–59 px and 29–38 px, body typically 17 px. Local variable fonts only. |
| Gutter 24–88 px, width 1192 px, radius 18 px | Flexible desktop layout with tighter phone overrides. Use 4–8 px steps and aim for 44 px touch targets. |

## By screen

- **Home** · One real working example with line labels from the Rust CLI. Scan is primary. [Try a sample](../../frontend/src/home.tsx) works without setup. Switching garments changes both art and readings.
- **Consent and profile** · Use one primary measurement, optional further zones, a visible unit switch and a plain-language guide. Favourite and body paths explain their different landmarks. New personal profiles start with unchecked controls.
- **Capture** · Keep reference options near the example. Separate the whole target from the garment. Keep the shutter reachable, use the rear camera where available and allow manual alignment. Disconnect the stream when hidden or dismissed. Explain denied permissions and retain file or tape alternatives.
- **Editor** · Put handles in image coordinates. Keep guide points distinct from reviewed values. Selection, zoom and nudges serve users who cannot drag. Changing a marker or endpoint invalidates prior review. Recalculation never spends a preview credit.
- **Result** · Start with a sentence, confidence and an action. Call out flat width versus estimated circumference. Use interval bars, named statuses and numeric text. Put appearance behind an explicit disclosure. Live, session reuse, local save, pending, stopped, failed and unavailable states must be distinct.
- **Closet** · Use recognizable thumbnails only when permitted, meaningful empty states, an item detail and a pair comparison with swap. State that a past verdict uses its saved profile. Confirm destructive actions.
- **Settings** · Separate removing a profile from clearing the library. Explain residual external copies. Avoid ambiguous success when storage fails.

## Adaptive behaviour

[Layout rules](../../frontend/src/mobile.css) adapt around 1120, 900, 740 and 385 px. Narrow pages use a bottom bar with safe-area padding. Wide pages keep the scan and controls side by side. Native dialogs restore focus, route changes focus the main landmark and the operating system’s reduced-motion preference suppresses nonessential movement. Test keyboard-only operation, strong focus, field labels and inline errors. Use status text with colour. A scan spinner covers a real operation only. Do not animate a fictitious result.

For recorded material use the same palette, an unobstructed phone screen and one legible decision per caption. [Shot plan](../film/shot-list.md).
