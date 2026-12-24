# PocketFit · submission materials

Team Peach · Sanskar Tiwari and Shambhavi Patil · HackTheFashion Global ’26 · Try-On Commerce

**Partially ready.** Use this kit to evaluate the local prototype. Genuine Clothsy output, physical tests, intended-device footage and an approved public film and judge route remain outstanding. No entry has been submitted.

[One-page pitch](one-page-pitch.pdf) · [English draft](devpost-project-description.md) · [Test in five minutes](judge-testing-instructions.md) · [Questions](judge-questions.md) · [Results](evaluation-summary.md) · [Checklist](submission-checklist.md)

## Evidence by criterion

Times refer to the actual local rehearsal. The [planned public cut](../film/storyboard.md) must replace the demo section with working, authorized evidence. The [rules](https://hackthefashion-global-26.devpost.com/rules) place the integration gate before scoring.

| Criterion | Rehearsal segment | Evidence and current limit |
|---|---|---|
| Stage one · theme and actual integration | 1:35–1:46 | [Server adapter](../../backend/src/provider.rs) and [loopback cases](../../backend/src/tests/clothsy.rs). Mock only. **Blocked.** |
| Technical implementation | 0:46–1:15, 2:31–2:41 | [Calibration](../../backend/vision/src/geometry.rs), [landmarks](../../backend/vision/src/landmarks.rs), [frozen observations](../../evaluation/synthetic/validation/). Physical verification open. |
| Design | 0:09–0:46, 1:15–1:35 | [Profile and consent](../../frontend/src/profile.tsx), [editor](../../frontend/src/editor.tsx), [touch and camera](../../frontend/tests/touch.spec.ts). Emulated browsers only. |
| Potential impact | 0:00–0:09, 2:10–2:31 | [Comparison](../../frontend/src/closet.tsx), [future shopper study](../../evaluation/comparison-protocol.md). No adoption or financial claims. |
| Idea quality | 1:06–1:46 | [Interval reasoning](../../backend/src/fit.rs), [separate style guidance](../../frontend/src/tryon.tsx), [prior art](../research/competitor-and-prior-art-audit.md). |

## Actual screen captures

The [capture script](../../frontend/scripts/screenshots.mjs) navigates the built application with a clean browser. Phone emulation is 390 × 844 CSS pixels at 2×. Desktop is 1440 × 940. Use these images only as evidence of the screens they display. The mock panel is ineligible as proof of live generation.

| Start | Measure | Decide |
|---|---|---|
| [Home](screenshots/home.png) | [Capture](screenshots/capture.png) | [Fit](screenshots/fit.png) |
| [Profile](screenshots/profile.png) | [Reference](screenshots/scale.png) | [Different shopper](screenshots/roomier.png) |
| [Desktop home](screenshots/desktop.png) | [Editor](screenshots/editor.png) | [Local preview steps](screenshots/preview-demo.png) |
| [Closet](screenshots/closet.png) | [Desktop scan](screenshots/desktop-scan.png) | [Compare](screenshots/compare.png) |
| | | [Desktop fit](screenshots/desktop-fit.png) |

![PocketFit system and optional provider boundary](architecture-diagram.svg)

[Consent review](license-and-consent-checklist.md) · [Research dossier](../research/PocketFit_Research_Dossier.pdf) · [Release status](../planning/acceptance-criteria.md)
