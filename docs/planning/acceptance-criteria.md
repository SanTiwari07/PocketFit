# Acceptance gates

Pass a feature only with the input, visible result and evidence listed. Automated results describe this build. Any change to the detector invalidates the frozen comparison until a new independent run is recorded.

| Task | Observable result | Test or proof | State |
|---|---|---|---|
| R1 | Public rules, sources and trade-offs traced to decisions | [60-source record](../research/source-register.csv) and [decision](../research/product-differentiation-and-upgrade-decisions.md) | Pass |
| V1 | A top or jacket yields editable scale and lines. Invalid geometry withholds numbers. | [Rust cases](../../backend/vision/tests/scan.rs), [frozen run](../../evaluation/synthetic/validation/summary.csv) | Pass for engineering only |
| F1 | Known top and body use different arithmetic. A boundary crossing abstains. | [Engine tests](../../backend/src/fit/tests.rs) | Pass |
| S1 | Verify decoded bytes and orientation, reject cross-origin writes, deny other sessions, expire and delete scans. | [HTTP tests](../../backend/src/tests.rs) | Pass |
| C1 | A controlled workflow exercises upload, polling, retries, budget, caching and failure. A mock cannot accept a portrait. | [Transport](../../backend/src/tests/clothsy.rs), [jobs](../../backend/src/tests/previews.rs) | Pass locally |
| U1 | Complete a comparison by camera, file, manual or sample route. Save, recover offline and delete. | [Journeys](../../frontend/tests/journey.spec.ts), [camera](../../frontend/tests/touch.spec.ts), [storage](../../frontend/tests/desktop.spec.ts) | Pass in emulation |
| E1 | All scheduled simulated cases counted and physical templates empty | [Independent checks](../../evaluation/test_evidence.py) | Pass |
| E2 | Compare held-out garments to blinded tape readings | [Private protocol](../../evaluation/README.md#future-physical-study) | Open, no physical data |
| L1 | Fresh build, keyboard and viewport checks, portable local kit | [Verification ledger](testing-and-validation.md) | Pass locally |
| C2 | Genuine attributed preview, latency and ledger match an authorized event call | [Live checklist](handoff.md) | Blocked |
| D1 | Actual screens, English draft, rehearsal and judge proof paths | [Kit](../submission/README.md), [caption source](../film/assets/captions.json) | Pass for rehearsal |
| D2 | Eligible team, final approved film, free access and submission receipt | [Checklist](../submission/submission-checklist.md) | Blocked |

The release decision is **partially ready**. Live acceptance depends on C2. External submission depends on D2. Missing E2 prevents claims of physical accuracy.
