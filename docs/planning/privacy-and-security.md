# Privacy and threat checks

**Data boundary** · No user authentication service, payment inputs, tracking scripts or third-party page assets. A browser profile is local to one origin and can be read by someone using the same unlocked browser. The shopper chooses a profile, accepts a crop and decides separately about transmission, short reuse and saving images.

| Risk | Mitigation and test |
|---|---|
| Camera or EXIF left active | [Camera](../../frontend/src/camera.tsx) stops tracks on hiding, dismissal and errors. Canvas redraw strips input metadata. [Synthetic camera checks](../../frontend/tests/touch.spec.ts) use no real stream. |
| Invalid files or excessive memory | Client accepts JPEG, PNG or WebP up to 20 MB and 48 MP. [Canvas](../../frontend/src/images.ts) emits JPEG up to 2048 px and 4 MB. [Server](../../backend/src/images.rs) independently caps bytes and decoded size, rejects animation and checks type. Bound processing concurrency. |
| Cross-site or cross-session access | The [server guard](../../backend/src/main.rs) checks Host, Origin and Fetch Metadata. HttpOnly SameSite=Strict session cookie, Secure in public mode. No broad CORS. IDs alone do not authorize reads. [HTTP tests](../../backend/src/tests.rs). |
| Cached private data | Shell allowlist excludes the API. No-store on responses. In-memory expiry, session-bound cache and normalized fingerprints. [Cache tests](../../backend/src/tests/previews.rs). |
| Try-on removes other clothing | The [result check](../../backend/src/guard.rs) runs on the server before an image is stored or served, and rejects anything it cannot compare. It uses colour, so trousers close to the wearer’s skin tone can defeat it. Tests cover six drawn skin tones and the saved live results. |
| Stale tab restoring deleted images | Revision check inside the write transaction plus tab notifications. [Deletion tests](../../frontend/tests/desktop.spec.ts). |
| Key exposure or duplicate credit | Keep credentials in server environment only. Separate admin and judge credentials. Fixed upstream domain, no redirects, no signed link in replies. Serialize allowances and retain ambiguous holds. |

## Deletion and disclosure

Remove one saved garment to erase its local snapshot. Removing a profile retains past items with their original comparison values. **Clear all** replaces the library, clears temporary views and attempts `DELETE /api/session`. If disconnected, read the warning. Server expiry still applies. Clearing a browser cannot remove a camera-roll original or provider copy.

Live requests require an adult’s informed authorization and rights for both images. Disclose [35-day upload storage](https://clothsyai.fabricvton.com/docs/api/images), [90-day review copies](https://clothsyai.fabricvton.com/tos) including failures, and [24-hour result links](https://clothsyai.fabricvton.com/docs/api/endpoints/get-try-on). Use the [provider privacy route](https://clothsyai.fabricvton.com/privacy) for external deletion. Keep original result bytes and visible attribution.

## Operational response

If access is suspect, switch to mock, stop new submissions and rotate the affected credential through its issuer. Preserve the private quota database and reconcile pending usage. Remove exposed links from sharing, notify affected participants as appropriate and request provider deletion. Never send keys or private images to public issue trackers. Verify TLS and disabled body, cookie, code and query logging on any future host.
