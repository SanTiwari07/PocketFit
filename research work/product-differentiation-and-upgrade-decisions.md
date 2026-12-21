# Decision record · A top at a market stall

**Team Peach · 21 December 2026 · Try-On Commerce**

A shopper has permission to unfold a top, no convenient changing room and a favourite shirt at home. They need a reason to take this one, compare a second, or walk away. [Vintage shopping advice](https://www.collectorsweekly.com/articles/guest-column-the-ins-and-outs-of-buying-vintage-clothing/) describes this situation. [Some markets provide fitting rooms](https://www.midwestvintageflea.com/faq), so access and frequency are open questions. [A retailer recommends flat comparison](https://faq-sg.uniqlo.com/articles/en_US/FAQ/Product-Measurement-Guidelines-SG). Adoption at a stall remains a hypothesis.

## Options considered

| Journey | What a buyer learns | Cost or failure mode | Decision |
|---|---|---|---|
| Visual try-on alone | How a colour or cut might look | No verified physical scale, consumes credit | Keep as an optional second signal |
| Body scan then size prediction | Body shape estimate | Pose, clothing, depth and bias need a physical study | Defer automatic inference |
| Tape or favourite shirt plus manual entry | Comparable dimensions | Requires a tape or seller cooperation | Reliable fallback, works without camera |
| Calibrated flat photo, editable landmarks, comparison, optional preview | Inspectable difference in cm plus a style check | Requires a flat surface and verified scale | Primary journey |
| Notes and coins everywhere | Convenience on a trip | Edition ambiguity, small targets, tilt | Defer until independently measured |

## Chosen experiment

Start with upper-body garments laid flat. Use a verified blank reference beside the top. Derive a planar transformation, show editable points and an uncertainty range, and match like dimensions against a favourite shirt or a tape profile. Keep manual overrides distinct. Let the shopper decide whether to send a reviewed cutout and one consenting adult photo for a separate Clothsy preview. Show fit guidance separately from generated pixels. Save two alternatives locally and compare the exact zones.

[Prior garment scanning](https://www.thetailoredco.com/frequently-asked-questions/) and [fit-aware research](https://arxiv.org/abs/2604.08526) limit novelty claims. Our hypothesis concerns the combination of reviewable scale, an explicit remeasure decision, and a separate style choice at the stall. Do not infer a hem position, BMI, an inseam, or a return reduction. A small target can amplify tiny corner errors far outside it. Measure detection coverage, correction time, tape error, repeats and abstention by condition. Keep physical and synthetic observations separate. Compare against simply using a tape. If that is faster with equally good decisions, lead with manual comparison.

## Exit criteria

[The event](https://hackthefashion-global-26.devpost.com/rules) requires working Clothsy integration, consent, original implementation, a testable build and English submission assets. Use mock mode only while access is pending. Record real latency and a consented result before claiming the gate. No paid hosting, real ID cards, automatic external photo transfers or shared personal results. Target 31 December at 20:00 IST, keep free access through 9 January at 03:30 IST per the [schedule](https://hackthefashion-global-26.devpost.com/details/dates).
