# Build sequence and change guide

## Repeat a local build

The [root guide](../../README.md#run-it-yourself) starts at a fresh clone. Tested on Windows x64 with Node 26.13.0, Rust 1.100.1 GNU, matching C/C++ compiler, CMake and the checked-in locks. Confirm [native prerequisites](../../backend/README.md#run-locally). Python 3.12 and uv are separate evaluation tools. Use [these full checks](testing-and-validation.md) before a release.

1. Review the [contracts](api-contracts.md). Run `cargo build --locked --release --workspace` in `backend`. This builds a server plus the local vision command. There is no Python HTTP service.
2. In `frontend` run `npm ci`. If examples or vision changed, run `npm run samples` to regenerate the two annotation records. Run `npm run build`. TypeScript checks the client, Vite bundles the app, then [notices](../../frontend/scripts/notices.mjs) and a [hashed shell](../../frontend/scripts/offline.mjs) are emitted.
3. Start `cargo run --locked --release -p pocketfit-server -- --bind 127.0.0.1:8000` from `backend`. Verify [health](http://127.0.0.1:8000/api/health) before opening the app. For quick development use `npm run dev` in `frontend` against the same backend. Validate the offline worker on a production build.
4. Use the built-in samples first. Test a missing reference through [the fixture route](../../frontend/tests/journey.spec.ts). The live switch remains off during automated checks.

## Where to change behaviour

| Change | Producer and consumer | Regression |
|---|---|---|
| Geometry | [Rust scan](../../backend/src/scans.rs) → [editor](../../frontend/src/editor.tsx) using [typed data](../../frontend/src/model.ts) | Marker ordering, withheld values, edits and synthetic runs |
| Fit | [Rules](../../backend/src/fit.rs) → [explanation](../../frontend/src/result.tsx) and [closet](../../frontend/src/closet.tsx) | Boundaries, stale profiles, mixed sources |
| Preview | [Private jobs](../../backend/src/tryon.rs) → [provider](../../backend/src/provider.rs) → [display](../../frontend/src/tryon.tsx) | [Loopback transport](../../backend/src/tests/clothsy.rs), [browser states](../../frontend/tests/provider.spec.ts) |
| Storage | [IndexedDB](../../frontend/src/store.ts) and [server sessions](../../backend/src/session.rs) | Cross-tab deletion, expiry and offline restore |
| Presentation | [Home](../../frontend/src/home.tsx), [navigation](../../frontend/src/main.tsx) and [styles](../../frontend/src/styles.css) | Narrow layouts, keyboard, screen captures and contrast |

Failures return short actionable messages. A camera or upload failure must still allow a tape. A provider failure must still allow a fit save. The team’s issued access check is a separate [manual gate](handoff.md).
