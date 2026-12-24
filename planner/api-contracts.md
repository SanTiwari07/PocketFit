# PocketFit contracts

One origin serves the PWA and `/api`. Metric values use centimetres. Convert once at UI boundaries. JSON keys use snake_case. Pixel coordinates refer to the oriented input image at its returned width and height. Keep provider credentials, user-supplied URLs, EXIF, nickname and price out of client requests. The private judge access code is a separate, narrowly scoped field for live preview only.

API errors use HTTP 4xx/5xx with `{"code":"...","message":"..."}` and safe text. `GET /api/health` returns `status: "ok"`, a `tryon_mode` of `mock`, `live` or `unavailable`, and a boolean `access_required` that is true only in live mode. Use an HttpOnly SameSite cookie from the API. An initial health request may establish it. `DELETE /api/session` clears this user's temporary scans, jobs and cached results. Mutating calls have same-origin checks. Bound image inputs to JPEG or PNG, 4,000,000 bytes each, 12 MP decoded. Responses for `/api` are no-store. The app serves `../frontend/dist` at the root after API routes.

## Garments · V1, S1

1. POST /api/garment/measure, multipart fields file, consent=true, category (top or jacket), reference (target, card, a4), optional tilt (absolute degrees from level). The target is a 15 × 10 cm rectangle, card is blank 8.560 × 5.398 cm, A4 is a blank 29.7 × 21 cm sheet. Place the entire reference on the same surface beside the garment. No ID, money, body or background people.
2. POST /api/garment/remeasure, JSON `{id, corners, lines}`. A bounded session-local original lasts up to ten minutes. Another session or missing id gets 404/410. Corners and lines are user corrections. The returned shape is the same. Use the same id. Both routes run vision with no provider calls.
3. A Point is [x, y]. Corners are four points in perimeter order, longest edge first. The server must validate convexity and reject invalid order or implausible scale. Lines is an object with keys chest, shoulder, length, sleeve, each a pair of points. Chest ALWAYS represents **flat width** here. Length is shoulder to hem. A dimension object has these same keys, values numbers in cm or null. Return the following shape (notation uses types).

```ts
type Scan = {
  id: string
  width: number
  height: number
  corners: [Point, Point, Point, Point] | null
  lines: Record<'chest'|'shoulder'|'length'|'sleeve', [Point, Point]>
  measurements: Dimensions
  uncertainty: Dimensions
  confidence: 'low'|'medium'|'high'
  warnings: string[]
  cutout: string | null // data:image/jpeg;base64,... on white, exclude the reference
  diagnostics: Record<string, number | string | boolean | null>
}
```

If detection fails, still allow correction. Return corners=null if no reliable automatic target, null dimensions until calibrated, low confidence and initial draggable lines. Suppress the cutout if unsafe. A scan never proves flatness. Accept either reviewed dimensions or explicit tape overrides for fit.

**Rust library** in backend/vision. The server validates source media, normalizes orientation and passes decoded pixels and typed edits into the library. Return a serializable value as above except id, assigned by the API. Return a safe error on invalid manual geometry. HTTP and provider work remain outside the library. Its evaluation CLI processes local fixtures independently of web sessions.

## Fit · F1

POST /api/fit accepts the following JSON. Unknown dimensions may be null. Do not reinterpret a flat width as a circumference. Chest on a **body profile** is a circumference. For a **reference profile** use flat widths, measured on a favourite garment, and direct dimension differences. No names or images in this call.

```json
{
  "profile": {"kind":"body","preference":"regular","measurements":{"chest":96,"shoulder":null,"length":null,"sleeve":null}},
  "garment": {"category":"top","stretch":"none","source":"manual","measurements":{"chest":53.5,"shoulder":43,"length":67,"sleeve":23},"uncertainty":{"chest":0.5,"shoulder":0.5,"length":0.5,"sleeve":0.5}},
  "unit":"cm"
}
```

Allowed kind body/reference, preference slim/regular/relaxed, category top/jacket, stretch none/stretch/unknown, source manual/scan/mixed/sample. Require valid positive values where given and cm only. Per-zone uncertainty is an absolute half-width. Profile tape uncertainty and minimum manual error are part of the policy. For body length or sleeve absent, leave that zone unknown. Return

```ts
type Fit = {
  verdict: 'suitable'|'larger'|'smaller'|'uncertain'|'skip'
  confidence: 'low'|'medium'|'high'
  explanation: string
  zones: Array<{
    zone: 'chest'|'shoulder'|'length'|'sleeve'
    status: 'tight'|'within'|'loose'|'uncertain'|'unknown'
    actual: number | null
    baseline: number | null
    difference: number | null
    target: [number,number] | null // target difference, same units as difference
    uncertainty: number | null // combined half-width of difference
    explanation: string
  }>
}
```

## Style preview · C1

POST /api/tryon multipart fields category, consent=true, cache=true|false, garment (reviewed JPEG/PNG), person (consenting adult JPEG/PNG, required only live), optional access_code for restricted live use. In mock mode allow a garment with no person, return marked mock status with **no fabricated try-on**. Live mode requires explicit configuration and the free event key. Poll GET /api/tryon/{id}. A job always belongs to one session. For a success image either a protected relative API path or a data URL with original provider bytes is valid. No exposed external signed links. Return

```ts
type Job = {
  id: string
  status: 'pending'|'success'|'failed'
  mode: 'mock'|'live'|'cached'
  image: string | null
  code: string | null
  message: string | null
  timing: {upload_ms: number|null, provider_ms: number|null, total_ms: number|null}
}
```

Keep consent separate for analysis, transmission and saving. Show 90-day review retention, 35-day upload retention, 24-hour link expiry, preserve metadata on output. Govern local and remote balances conservatively. A finished image that changed other clothing, or that cannot be compared with the submitted photo, fails with `RESULT_WITHHELD`. It is discarded, counts as spent and is not requested again in that session. Distinguish rejection, invalid image, exhaustion, rate limit, missing key, timeout and unavailable. Never call an external provider in tests. Admin quota is separately protected. See [provider notes](../research%20work/clothsy-api-contract.md).
