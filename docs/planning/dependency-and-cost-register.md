# Components, obligations and cost

**Observed spend on this build · ₹0.** Work used local computation and the authorized source repository. No financial details were accessed, no paid deployment or billing was enabled, and no external try-on was started. This observation cannot establish an external account balance.

| Component | Purpose and version | Licence or limit | Recovery |
|---|---|---|---|
| Browser | React / React DOM 19.3.1, TypeScript 6.0.3, Vite 8.4.4 | [Lock and package metadata](../../frontend/package-lock.json), MIT and Apache-2.0. Runtime notices in the build. | Rebuild with `npm ci`. |
| Storage and UI | idb-keyval 6.3.0, Lucide React 1.94.0, Fontsource 5.3.1 | Apache-2.0, ISC and OFL-1.1. Local browser capacity varies. | Allow unsaved checks. Use the [asset record](design-assets-and-licenses.md). |
| Service | Rust 1.100.1, Axum 0.8.9, reqwest 0.13.5, rusqlite 0.44.0 and image 0.25 series | [Locked graph](../../backend/Cargo.lock), native compiler and TLS library. SQLite bundled. | Retain lock, run Clippy, release tests and RustSec advisory check. |
| Evaluation | Python 3.12.16, NumPy 2.5.5, OpenCV 5.1.0 | [Separate locked tools](../../evaluation/uv.lock). No server-side Python or model service. | Recreate with uv. |
| Browser checks and media | Playwright 1.66.1, axe, Sharp, FFmpeg, ReportLab, PyMuPDF and Pillow | Development tools. Their binaries are absent from the Windows app. No licensed music or stock library. | Use the supplied PDF, screenshots and reproduction scripts. |
| Clothsy | One event allocation [advertised as 100](https://hackthefashion-global-26.devpost.com/) | Unverified issuance, scope, balance and expiry. No top-ups. A 30-credit reserve is enforced locally for judging. | Leave demo on until confirmed. If any payment method is requested, stop live setup. |
| Hosting | Public GitHub source, loopback runtime | No hosted judge app. [Options reviewed](../research/model-stack-and-free-infrastructure.md). | Local build while no approved host exists. |

[Package script](../../scripts/package-windows.ps1) builds an explicit file list. [Server notice collection](../../scripts/rust-notices.mjs) reads Cargo package licences and Rust library notices. Record any new external requirement here before enabling it. Never add a billing account to resolve a quota error.
