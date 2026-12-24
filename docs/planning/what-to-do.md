# Delivery board

Team Peach · Sanskar Tiwari and Shambhavi Patil. Dates are internal targets in IST. A check requires reproducible evidence. See [contracts](api-contracts.md).

| ID | Priority and date | Owner | Work, dependencies and acceptance |
|---|---|---|---|
| R1 | P0 · Dec 21 | Integration | [x] Verify rules, docs and decide scope. [Decision](../research/product-differentiation-and-upgrade-decisions.md) |
| V1 | P0 · Dec 23 | Vision | [x] Detect or correct a reference, measure a top and review the cutout. Test synthetic perspective, noise and failure cases in backend/vision. Depends on R1. [Scan tests](../../backend/vision/tests/scan.rs) |
| F1 | P0 · Dec 24 | API | [x] Compare body or favourite top. Exercise boundaries, conflicts and missing data. Depends on R1. [Rules](../../backend/src/fit/tests.rs) |
| S1 | P0 · Dec 24 | API | [x] Validate uploads, isolate sessions, expire edits, serve UI. Integrate V1. [Session tests](../../backend/src/tests.rs) |
| C1 | P0 · Dec 24 | API | [x] Safe asynchronous mock and documented provider adapter. Test deduplication, quotas, timeouts and failures. Depends on R1. [Loopback tests](../../backend/src/tests/clothsy.rs) |
| U1 | P0 · Dec 26 | Product | [x] Consent, profiles, camera and upload, editor, fit, style, save, compare, clear and sample route. Integrate F1, S1, C1. [Browser cases](../../frontend/tests/) |
| E1 | P0 · Dec 28 | Evaluation | [x] Reproducible study sheets, summary and independent synthetic verification with failure denominators. Depends on V1. [Held-out record](../../evaluation/synthetic/validation/summary.csv) |
| E2 | P0 · Dec 28 | Team Peach | [ ] Collect held-out physical observations with verified scale and adult consent. Depends on E1. **No physical observations.** |
| L1 | P0 · Dec 29 | Integration | [x] Verify fresh setup, test responsive routes and accessibility, prepare judge build and release instructions. Depends on U1. [Release ledger](testing-and-validation.md) |
| C2 | P0 · Before filming | Team Peach | [ ] Event key, permission, real smoke test and authentic sample, conserve judge reserve. Depends on C1. **Access requested. Key and consent pending.** |
| D1 | P0 · Dec 30 | Integration | [x] Working screenshots, script and video rehearsal, English submission kit. Depends on L1. [Rehearsal and draft](../submission/README.md) |
| D2 | P0 · Dec 31 20:00 | Representative | [ ] Approve and publish final real video, confirm free access through judging and submit. Depends on D1 and C2. **Awaiting C2, approved film and team authorization.** |
| P1 | After P0 | Product | [ ] Verify phrases with speakers, extra calibration media and subject studies before expansion. **Deferred until speaker and physical checks.** |
| P2 | Backlog | Product | [ ] Compare lens models and distortion on actual phones. No launch dependency. **Deferred until device data exists.** |

[Acceptance criteria](acceptance-criteria.md) distinguish local evidence, intended-device checks and submission obligations. [Handoff](handoff.md) gives recovery steps for the remaining gates.
