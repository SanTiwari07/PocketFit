# Who sees a photograph?

**DECISION** · Minimize collection before asking a shopper to trust the result. Use adult confirmation and explicit acceptance for a personal profile. Keep sample measurements fictional and independent of the illustrations. The demo never requests a face.

| Boundary | What crosses it | Retention and action |
|---|---|---|
| Browser | Nickname, preferences, cm readings and approved saves | Local IndexedDB. Delete items or clear all on shared devices. Browser storage can be evicted. |
| Rust scanner | Confirmed garment crop, reference and optional tilt | In-memory scans expire after ten minutes. The original camera roll stays under the user’s control. |
| Live gateway | Authorized person and garment images, affirmative consent | Keep jobs and cache scoped to a session. The private quota ledger survives restarts. No public media routes. |
| Clothsy | Two uploads and an asynchronous job | Standalone uploads up to 35 days. Separate review copies for 90 days can include failures. A 24-hour URL is still a bearer link. [C4](https://clothsyai.fabricvton.com/docs/api/endpoints/upload-image) [C6](https://clothsyai.fabricvton.com/docs/api/endpoints/get-try-on) [C8](https://clothsyai.fabricvton.com/docs/api/images) [C9](https://clothsyai.fabricvton.com/tos) [C10](https://clothsyai.fabricvton.com/privacy) |

## Guardrails and residual risks

Apply byte and dimension limits, inspect image content, decode and re-encode inputs, validate same-origin state changes and limit request rates. Keep API results outside the offline cache. Use HTTPS at any public boundary. Origin checks do not protect an unlocked shared phone. Review host logging and verify deletion before admitting testers. [H4](https://developer.mozilla.org/en-US/docs/Web/API/MediaDevices/getUserMedia) [H5](https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API/Using_Service_Workers) [H6](https://cheatsheetseries.owasp.org/cheatsheets/File_Upload_Cheat_Sheet.html) [H7](https://cheatsheetseries.owasp.org/cheatsheets/Cross-Site_Request_Forgery_Prevention_Cheat_Sheet.html)

A provider copy needs a separate deletion request. Confirm rights to the person, garment and output, including explicit permission for any public video or repository example. Retain the provider’s provenance metadata and visible label. Never pass off the preview as an actual fitting. [C9](https://clothsyai.fabricvton.com/tos) [C11](https://clothsyai.fabricvton.com/docs/api/ai-label)

## Rights audit

[MIT](../../LICENSE) covers the team’s code. The [asset register](../planning/design-assets-and-licenses.md) separates the original mark, generated examples, type, icons and software notices. Clear third-party marks and music before publication. Check [event promotion permissions](hackathon-rules-and-compliance.md) with participants individually. [E2](https://hackthefashion-global-26.devpost.com/rules)
