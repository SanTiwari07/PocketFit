# Data shapes and lifecycle

[Client types](../../frontend/src/model.ts) and the [wire contract](api-contracts.md) use cm. The locale affects the initial display unit. Conversion occurs only at input and display. A missing number is null. Zero never stands for an unknown measurement.

## In the browser

The [store](../../frontend/src/store.ts) uses IndexedDB database `pocketfit`, object store `closet` and key `library-v1`. Its logical snapshot contains the display unit, one optional profile, saved items and a revision. Random IDs use 16 random bytes rendered as 32 hex characters.

| Record | Stored fields | Scope |
|---|---|---|
| Profile | Nickname up to 32 characters, body or reference, preference, measurements | A profile exists only after confirmation. No weight, portrait, access code or provider ID. |
| SavedItem | Local ID, time, name up to 56, note up to 100, category and attributes in garment, zone measurements and errors, fit, profile kind, overrides, optional sample ID | Snapshot at save time. Fit includes the baselines used. Removing a profile alone keeps these items. |
| Optional media | Cutout thumbnail and separately approved generated preview | Saved locally as image data. Removing an item removes its copies. The app never saves the input portrait as a profile field. |
| Draft and Job | Crop, points, provider code while entering, job response and progress | Transient in page memory. Reload can lose unsaved work. Never serialize these into a URL. |

A read and revision comparison share the save transaction. Stale writes fail, and a cross-tab notification triggers reloading or clearing. Clear-all writes a fresh empty revision. If storage fails, keep checks temporary and never report a successful save. For an incompatible schema, introduce a new key, validate before copying, preserve absence of media consent and support rollback. There is no silent migration in v1.

## At the server

- `Scan` includes oriented pixel size, line endpoints, corners, cutout, estimates and diagnostic scalars. Session-bound images expire after ten minutes or earlier under memory pressure.
- `Job` carries pending, success or failed status. Session, normalized inputs and category govern temporary reuse. Ephemeral fingerprints, images and URLs stay out of the quota ledger.
- [Quota records](../../backend/src/quota.rs) count ownership of allowance by pool. A held request with uncertain delivery remains counted. Preserve the database and any journal files together across upgrades. Stop live work before a backup. Do not reset a ledger to resolve a failed run.

[Example image inputs](../../fixtures/README.md) · [Typed fit examples](../../frontend/src/model.test.ts) · [Snapshot tests](../../frontend/tests/desktop.spec.ts)
