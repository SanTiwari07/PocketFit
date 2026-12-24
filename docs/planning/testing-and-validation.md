# Verification ledger

Run the [exact command sequence](../../README.md#run-the-tests) from a fresh checkout. Playwright starts its own production server on 46317. Screenshot, timing and rehearsal scripts share a separate loopback port 46319 and run one at a time. The Windows archive test needs 8000. Automated work forces demo mode and uses fictional or generated data.

| 21 December 2026 check | Result | Evidence |
|---|---|---|
| Rust format, Clippy with warnings denied, locked release tests | 61 passed across the service and vision workspace | [HTTP](../../backend/src/tests.rs), [fit](../../backend/src/fit/tests.rs), [preview](../../backend/src/tests/previews.rs), [scanner](../../backend/vision/tests/scan.rs) |
| TypeScript, production bundle, lint, Vitest | Passed, 11 unit tests | [Client tests](../../frontend/src/model.test.ts) |
| Playwright | 48 passed, no retries | [Projects](../../frontend/playwright.config.ts) and [journeys](../../frontend/tests/journey.spec.ts) |
| Python synthetic and study checks | 26 passed, Ruff lint and format clean | [Raw integrity](../../evaluation/test_evidence.py), [protocol](../../evaluation/README.md) |
| Windows package | Fresh extraction and offline deletion passed | [Archive check](../../scripts/verify-windows.ps1) |
| PDFs and film | All 26 research pages and the pitch rendered. Captioned rehearsal fully decoded. | [PDF checks](../../scripts/check_publications.py), [recording notes](../film/README.md) |
| Physical phone, tape and live provider | Open | Needs devices, permission and issued free access |

## Browser matrix

Touch Chromium at 390 × 844, WebKit at 360 × 800, Firefox at 414 × 896 and desktop Chromium at 1440 × 900. Chromium performs additional width sweeps from 320 to 1920 CSS px. [Axe and keyboard checks](../../frontend/tests/accessibility.spec.ts) cover home, guide, setup, reference mode, capture, manual, editor, corners, result and a saved item. The checks do not certify accessibility or replicate iOS Safari hardware.

[Camera tests](../../frontend/tests/touch.spec.ts) inject local synthetic frames and orientation events. They exercise tap, drag, denied level, a hidden page, a late grant and a failed player. [Preview tests](../../frontend/tests/provider.spec.ts) isolate the browser contract, using the local app icon for the successful display branch. Server loopback tests cover genuine HTTP serialization, transport errors, idempotency, rate limits, cache scope and quota accounting. No live result is implied.

## Performance and field work

The [packaged revision](../../evaluation/runtime-release.json) gave median empty and warm readiness of 139 and 98 ms over five touches in fresh emulated profiles. Median click to editor was 217.1 ms and click to fit 83.6 ms. HTTP medians were 103 and 3 ms. One slow-network run took 5.17 s to open the editor. Three server launches took 18.2–23.8 ms. The last process peaked at 52 MiB working set. Compare the [earlier run](../../evaluation/runtime.json) before treating small differences as meaningful. Run `npm run benchmark` in `frontend` to reproduce.

Before field claims, use the [blinded tape protocol](../../evaluation/README.md#future-physical-study). Test real Safari and Chrome with storage restrictions, interrupted photo selection, rotation, poor light, camera permission recovery, accessibility settings and cellular uploads. Record failures, frame rate, capture time and actual cold starts separately from laptop timings.
