# Fit policy in centimetres

Change thresholds in [fit.rs](../backend/src/fit.rs) and add boundary cases to the [Rust tests](../backend/src/fit/tests.rs). These are provisional decision ranges, with no validated relationship to comfort or a probability of fit. Preserve separate measurement definitions in [the research notes](../research%20work/body-and-garment-measurement.md).

## Match the dimensions

For a body chest, calculate twice the flat width less the chest circumference. Double the width error as well and add 1 cm for the tape profile. For every other comparison subtract matched dimensions directly. Add the two half-widths. Each garment or favourite tape reading contributes at least 0.5 cm. A missing scan allowance means insufficient evidence.

| Comparison | Slim | Regular | Relaxed |
|---|---:|---:|---:|
| Body chest ease for a top | 4–8 | 8–14 | 14–25 |
| Shoulder difference | −1 to 1 | 0–2 | 1–5 |
| Preferred length difference | ±2 | ±2 | ±2 |
| Preferred sleeve difference | ±1.5 | ±1.5 | ±1.5 |

Only body chest ease changes with category and stretch. Add 4 cm to both bounds for a jacket. A reported stretch fabric lowers the minimum by 3 cm. If stretch is unknown and this could change a tight verdict, return uncertain. Against a favourite piece use a flat tolerance of ±2 cm on chest and length, ±1.5 cm on shoulders and sleeves regardless of preference.

## Decide in order

1. Compare the full interval with the bounds. Equality at an endpoint is permitted when the remainder is inside. Crossing a boundary triggers remeasurement. Missing dimensions stay unknown.
2. An unknown chest or any uncertain zone takes priority. A tight and a loose zone together suggest another cut.
3. A wholly lower or higher chest suggests more room or a narrower chest. A conflicting non-chest zone with a good chest suggests a different cut. Otherwise state which evidence is available, including a chest-only result.
4. Reserve high confidence for manual favourite comparisons with known stretch, at least two comparisons and no present margin above 1.5 cm. Medium is the ceiling on scans. An uncertain verdict is low confidence.

**Regression** · For width 53.5 ± 0.5 and body chest 96 ± 1, regular top ease spans 9–13 cm. For 52 ± 0.5 it spans 6–10 cm and crosses the lower bound. A preview may still look convincing in either case.
