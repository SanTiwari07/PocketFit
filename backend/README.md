# PocketFit server

One Rust process serves the built web app, measures flat tops and jackets, compares measurements and optionally requests a style preview. **The default mode is mock.** It accepts a garment without a person, returns a labelled job with no generated image and makes no external request. The Clothsy HTTP adapter has loopback contract tests. Verification with an issued key and a consenting adult is still required.

## Run locally

Use a recent stable Rust toolchain with a matching C/C++ compiler. This workspace uses Rust 2024 and was checked with Rust 1.100.1 on Windows GNU. The TLS dependency has [Windows](https://aws.github.io/aws-lc-rs/requirements/windows.html) and [Linux](https://aws.github.io/aws-lc-rs/requirements/linux.html) build prerequisites. SQLite is bundled. The [vision library](vision/src/lib.rs) runs in-process without a model download.

Start in the repository root. Build the frontend before starting the server to serve both from one origin. For API-only development skip the frontend commands and run the Vite dev server separately with its existing proxy.

```sh
cd frontend
npm ci
npm run build
cd ../backend
cargo run --locked --release -p pocketfit-server -- --bind 127.0.0.1:8000
```

Open [PocketFit](http://127.0.0.1:8000/) or [check health](http://127.0.0.1:8000/api/health). Keep the working directory at `backend/`. Use a single process. Browser sessions, deduplication and temporary media live in its memory. A restart clears these. The quota ledger must survive restarts when live previews are enabled.

### Exercises with no credits

From `backend/`, this PowerShell example measures an independent synthetic fixture through HTTP. It discards the large cutout before printing. It works without a Clothsy key.

```powershell
$base = 'http://127.0.0.1:8000/api'
$scan = curl.exe --silent --show-error --fail "$base/garment/measure" -F 'category=top' -F 'reference=target' -F 'consent=true' -F 'file=@../fixtures/market-top.jpg;type=image/jpeg' | ConvertFrom-Json
$scan | Select-Object measurements, uncertainty, confidence, warnings
```

To check a manual measurement, send the following JSON to `POST /api/fit`. The result has 107 cm estimated chest circumference and 11 cm of room with a ±2 cm combined margin. With the current provisional regular range of 8–14 cm, only the chest can be assessed and the verdict is `suitable` with medium confidence.

```json
{
  "unit": "cm",
  "profile": {
    "kind": "body",
    "preference": "regular",
    "measurements": {"chest": 96}
  },
  "garment": {
    "category": "top",
    "stretch": "none",
    "source": "manual",
    "measurements": {"chest": 53.5},
    "uncertainty": {"chest": 0.5}
  }
}
```

## HTTP interface

See [wire shapes, units and examples](../docs/planning/api-contracts.md) and [frontend types](../frontend/src/model.ts). All routes below share the `/api` prefix. Preserve the HttpOnly, SameSite=Strict session cookie. Start with health and finish outstanding jobs before closing a session. JSON errors contain a stable `code` and public `message`. All API responses carry `private, no-store`.

| Route | Success | Contract and recovery |
|---|---|---|
| GET /health | 200 | Establish a session. Reports configured mode and whether a private access code is needed. It never verifies an external balance. |
| POST /garment/measure | 200 | Multipart `file`, `consent=true`, `category` top or jacket, `reference` target, card or a4, optional `tilt` in degrees 0–180. Missing scale returns editable lines, null measurements and a warning. Review the garment and cutout. |
| POST /garment/remeasure | 200 | JSON `id`, `corners` and `lines` in original upright pixel coordinates. Bad geometry is 422. An expired scan or a different session is 404. |
| POST /fit | 200 | JSON as above. One row per zone. Unknown dimensions can be omitted or null. Unsupported units, ranges, extra fields or types return 422. |
| POST /tryon | 202 or 200 | Multipart `category`, `garment`, `consent=true`, optional `cache=true` for session reuse and optional `title` of up to 120 characters describing the garment. Live requires a previously established session, `access_code` and `person`. Mock rejects person files. A matching pending or reusable job can return 200 immediately. |
| GET /tryon/{id} | 200 | Poll a pending job every 2–3 seconds. Inspect `status` even on HTTP success. Treat `failed` as terminal. The response includes `mode`, safe error details and timings. |
| GET /tryon/{id}/image | 200 | Only the owning session may read the original, verified provider result. No signed URL leaves the server. Preserve metadata and show a visible generated-image label. |
| DELETE /session | 204 | Erase session-held data, expire the cookie and stop pending local preview work. A request already sent upstream cannot be recalled. |
| GET /admin/quota | 200 | Live only. Separate authorization via a private admin Bearer token. Returns local counts for each pool without personal data, credentials or external requests. |

The [handlers](src/scans.rs) reject duplicate and unknown form fields. Input files must match their declared JPEG or PNG type. Each is limited to 4,000,000 bytes, at least 128 pixels per edge, no more than 8192 per edge and at most 12 million pixels. Multipart overhead has a 32 KiB allowance. JSON requests are capped at 16 KiB. Animation and invalid images are refused. The [image layer](src/images.rs) rotates to the encoded orientation, composites transparency over white and re-encodes provider inputs to JPEG up to 1600 pixels on the long edge. No original filename goes to the provider.

## How to interpret fit

[Policy and decision logic](src/fit.rs) use provisional ranges for validation. Each comparison keeps the actual value, baseline, difference, preferred interval and combined error half-width in centimetres.

| Zone | Body tape comparison | Favourite garment comparison |
|---|---|---|
| Chest | 2 × flat width minus tape circumference. Slim 4–8, regular 8–14, relaxed 14–25. Add 4 for jacket layering. Known stretch lowers only the lower bound by 3. | Flat width minus flat width, within ±2 |
| Shoulder | Seam width minus shoulder width. Slim −1 to 1, regular 0 to 2, relaxed 1 to 5 | Within ±1.5 |
| Body length and sleeve | Compare only with explicit preferred garment lengths. No inference about a body landmark. | Length within ±2 and sleeve within ±1.5 |

The margin adds both measurement uncertainties. Profile tape contributes ±1 cm for a body chest and ±0.5 cm elsewhere. Garment error has a floor of ±0.5 cm and is doubled with flat width for the body chest. A scan or mixed source without a zone's error estimate cannot support that zone. Unknown stretch near a tight boundary prompts a recheck. Only an interval fully inside the target is within range. A boundary crossing prompts remeasurement. Missing chest, competing size signals and absent zones are handled separately. High confidence is restricted to close manual comparisons with a favourite piece and at least two measured areas. These labels describe evidence quality and carry no statistical guarantee.

## Configuration and private deployment

No environment file is required for the default mode. If needed, create a local `backend/.env` from [the template](.env.example) without replacing an existing file. Process variables override the working directory's file. Keep secrets out of all client builds, URLs, logs, repository files and recordings.

| Setting | Meaning |
|---|---|
| `POCKETFIT_HOST`, `PORT` | Default 127.0.0.1 and 8000. A numeric `--bind host:port` argument overrides both. |
| `POCKETFIT_STATIC_DIR` | Defaults to `../frontend/dist`. Use the built assets directory only. |
| `POCKETFIT_PUBLIC_ORIGIN` | For remote use, the exact HTTPS origin without a path. Terminate TLS at a trusted proxy and preserve Host. Local development uses loopback. |
| `POCKETFIT_TRYON_MODE` | Defaults to `mock`. Explicit `live` with missing configuration returns `unavailable`. A nonempty `CI` disables live mode. |
| `CLOTHSY_API_KEY` | Server-side only. A balance check must report the configured scope before any provider uploads. |
| `POCKETFIT_KEY_SCOPE` | Default `key` for an issued, separately metered event allowance. `account` opts in to a self-created key. It spends the owner's starter credits, uses a separate ledger and caps smoke at 6, demo at 10 and contingency at 4. |
| `POCKETFIT_ACCESS_CODE` | Private preview access code. Use a distinct random value, at least 16 printable ASCII characters without spaces. Distribute only through an approved private channel. |
| `POCKETFIT_ADMIN_TOKEN` | Separate optional random value, at least 24 printable ASCII characters without spaces. Admin counters are disabled when absent or not distinct. |
| `POCKETFIT_POOL` | Select one pool for the whole process. Default `smoke`. Change to `judge` only for judge testing with a fresh private access code. |
| `POCKETFIT_DATA_DIR` | Defaults to `.data`. Live mode requires durable private local storage for `pocketfit.sqlite3`. Keep it outside the static directory. |

For a remote deployment, reject plain HTTP at the edge, set request limits there, disable body and credential logging and verify the camera from a real phone. Avoid multiple replicas and ephemeral quota storage. If only ephemeral hosting is available, keep live mode off. The built-in server exposes same-origin routes without cross-origin grants. It checks browser Origin, Host and Fetch Metadata. Do not expose the development proxy on a public network.

### Credit handling and operational checks

The [local ledger](src/quota.rs) serializes reservations in SQLite. These protective ceilings sum to the advertised 100 event credits. Check the issued balance before use.

| smoke | development | evaluation | demo | judge | contingency |
|---:|---:|---:|---:|---:|---:|
| 5 | 25 | 10 | 15 | 30 | 15 |

Each new live request checks the local pool and [the key balance](https://clothsyai.fabricvton.com/docs/api/endpoints/account), then reserves against both. A second local check accounts for jobs that completed while the balance query was in flight. Ordinary requests preserve the remaining judge allocation. Use the event key exclusively in this deployment. A shared account balance is rejected unless `POCKETFIT_KEY_SCOPE=account` is set. No request can purchase or replenish credits.

A single process admits at most two concurrent live jobs, six reservations per rolling minute and ten starts per session. Session request limits per minute are 20 photo scans, 90 edits and 8 preview submissions. After 15 failed access checks in a rolling minute, the service stops checking that credential until the oldest failure expires. Admin and preview credentials have independent process-wide limits. Configure separate client request limits at the reverse proxy to keep these safeguards available for judges.

The [adapter](src/provider.rs) sends two uploads, creates one asynchronous job and polls its status. It may retry an ambiguous create once with the same idempotency key. It tolerates up to five consecutive status read faults, including rate limits, without creating a new job. Uploads run together. Provider polling uses 2.5-second intervals within a 170-second job limit. A finished image is fetched up to three times, because its credit is already spent. Rate limits pause further upstream requests according to Retry-After. A confirmed failure releases its reservation. Completion spends one even if the result download fails. A lost or interrupted create stays counted. A hold older than 180 seconds appears as uncertain in the totals. Keep the ledger, stop retries and reconcile uncertain events with the organizer before continuing. There is no reset endpoint. Reusing a completed job shows `cached` with null provider and upload timings and a measured local total.

If `POCKETFIT_ADMIN_TOKEN` is already available in the operator's shell, the following reads only local counters. Never substitute the provider key.

```powershell
Invoke-RestMethod -Uri 'http://127.0.0.1:8000/api/admin/quota' -Headers @{ Authorization = "Bearer $env:POCKETFIT_ADMIN_TOKEN" }
```

### Privacy and limitations

- Analysis runs in the PocketFit process. Images and normalized photo fingerprints stay in memory. The [session store](src/session.rs) bounds originals to 12 scans and 80 MB in aggregate, removing the oldest when necessary. A scan expires after ten minutes. A disconnected user session expires after 30 minutes of inactivity. Expiry is checked on access and a ten-second sweep clears idle records.
- A successful image is available for delivery for up to two minutes without cache permission. An opt-in result is reusable only in its session for at most ten minutes. Cache keys bind normalized image content and the garment description. The open page keeps the displayed image until you leave it. Ambiguous failures keep a session fingerprint for up to ten minutes to suppress duplicate spending. Local deletion also clears these. In-flight work can finish after deletion but cannot repopulate the expired session.
- Live preview requires a reviewed garment image and explicit permission for one adult's photo. [The upload guide](https://clothsyai.fabricvton.com/docs/api/images) describes retention of up to 35 days for uploaded files. [Developer terms](https://clothsyai.fabricvton.com/tos) describe separate 90-day review copies of the person, garment and result. Link expiry after 24 hours is a separate limit. Request early removal from the provider. Local deletion cannot erase provider copies.
- The service accepts only documented HTTPS result links on the API origin under `/i/` and JPEG, PNG or WebP responses up to 20 MB, identified by signature. It rejects redirects and never includes the Bearer header when fetching results. Verify these assumptions and event key scope during the first authorized smoke test. See the [documented provider contract](../docs/research/clothsy-api-contract.md).
- No body inference, fit guarantee, stored user account, payment operation or autonomous live retry loop is included. No real-image accuracy study or live timing result is implied by the synthetic tests.

## Verify from the backend directory

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --release --locked -p pocketfit-server
```

[Fit cases](src/fit/tests.rs) cover boundaries, inputs, stretch and conflicting zones. [Router checks](src/tests.rs) exercise the real vision library using [independent synthetic images](../fixtures/README.md). [Loopback tests](src/tests/clothsy.rs) simulate the documented external responses with temporary local databases, generated pixels and a local-only HTTP listener. They exercise consent, private delivery, deduplication, timeouts, provider failures, polling and reserved credits. Tests never use the working directory's environment file. No service account or payment information is needed.
