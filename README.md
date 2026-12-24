# PocketFit

**See the look. Check the fit.** · [HackTheFashion Global ’26](https://hackthefashion-global-26.devpost.com/) · Try-On Commerce

Built by **Team Peach** — Sanskar Tiwari and Shambhavi Patil.

[Pitch](submission/one-page-pitch.pdf) · [Five-minute walkthrough](submission/judge-testing-instructions.md) · [Research dossier](research%20work/PocketFit_Research_Dossier.pdf) · [Test results](submission/evaluation-summary.md) · [Handbook](planner/README.md)

A shopper finds a shirt at a stall with no fitting room. PocketFit measures it laid flat, compares it with a tape measurement or a favourite shirt and explains when a second measurement could change the decision. Save two possibilities with a price or note and compare them before walking away.

[![PocketFit home with a sample flat garment](submission/screenshots/desktop.png)](submission/screenshots/desktop.png)

**Current build** · The Rust scanner, editable measurements, fit checks, saved closet and local demo run without an account or key. The Clothsy adapter has local contract tests and has completed six live try-ons with AI-generated people. The event key is pending.

**Result check** · In one of our live tests, Clothsy treated a long kurti as a dress and removed the person’s jeans. The server now [compares every finished image](backend/src/guard.rs) with the submitted photo and discards it if trousers, a skirt or a head covering changed. A repeat of that test was withheld. The check compares colours, so it is a safeguard and not a guarantee. A withheld result still uses a credit.

**Demo mode** · Accepts no portrait, makes no provider call and produces no try-on image.

## Run locally

Use Node.js 22.12+ and a recent stable Rust toolchain with a matching C/C++ compiler. We tested Node 26.13 and Rust 1.100.1 on Windows x64. Install the [native build prerequisites](backend/README.md#run-locally) for your platform. Python and a separate database server are unnecessary for the app.

```sh
git clone https://github.com/SanTiwari07/PocketFit.git
cd PocketFit/frontend
npm ci
npm run build
cd ../backend
cargo run --release --locked -p pocketfit-server -- --bind 127.0.0.1:8000
```

Open [PocketFit on this computer](http://127.0.0.1:8000/). Check [server health](http://127.0.0.1:8000/api/health) without using a credit. For UI development, run `npm run dev` from `frontend` with the server on port 8000. Use the built app for offline testing. Phone cameras require HTTPS or a loopback origin. A phone’s localhost refers to the phone itself.

**Windows x64** · If you received the portable kit, extract it fully, run `START.cmd` and open the same local address. It needs no compiler or account. To create a kit from source, stop the server, install the Chromium test browser as described below, then run [package-windows.ps1](scripts/package-windows.ps1) and [verify-windows.ps1](scripts/verify-windows.ps1) from the root. See [delivery options](planner/deployment.md) for the untested container recipe and the remaining hosting checks.

## Take a first look

1. Choose **Try a sample**. Inspect the target and the underarm endpoints. Drag an endpoint or nudge it with the arrow buttons and choose **Apply changes**. The server recomputes lengths and sensitivity.
2. Choose **Check sample fit**. Switch fictional profiles and expand the chest explanation. The range can cross a threshold even when its midpoint looks good. Open **Style preview** for the explicitly labelled demo.
3. Save the shirt. Return home, switch to the striped tee, run its check and save it. **My closet → Compare** shows flat measurements, differences and combined margins.
4. For your own check choose **Scan a garment**. Only adults may create a profile. Use a favourite garment or your chest circumference. Choose **Enter measurements by hand** if you have a tape.
5. For a photo, lay a buttoned top or jacket flat beside a blank A4 sheet or the [printable target](frontend/public/pocketfit-target.pdf). Check the printed border measures 150 × 100 mm. Leave a gap, use a contrasting surface and photograph straight down. Keep people, IDs and payment cards out. Confirm the crop and review each point. Replace uncertain values with tape readings.

<p>
<img src="submission/screenshots/editor.png" width="31%" alt="Editable underarm and length lines on the sample shirt">
<img src="submission/screenshots/fit.png" width="31%" alt="Fit explanation and fictional profile choices">
<img src="submission/screenshots/compare.png" width="31%" alt="Two saved garments with differences and error margins">
</p>

## How it works

- [React and TypeScript PWA](frontend/src/main.tsx) handles capture, crop, consent, touch and keyboard edits. IndexedDB stores the local profile and chosen items. Cached application files let you reopen saved items offline. New scans and fit calculations require the server.
- [Rust vision](backend/vision/README.md) detects the reference and garment, estimates a plane in centimetres, locates seams and checks how much corner errors change each reading. Bad scale can suppress a result. Readings depend on correct placement and real target size.
- [Rust fit rules](backend/src/fit.rs) double flat chest width only for a body comparison. A favourite top is compared flat to flat. The engine tests a range against provisional ease or similarity thresholds. It can recommend remeasurement. Fabric, drape and comfort remain uncertain.
- [Rust API](backend/README.md) serves everything from one origin. The optional [Clothsy adapter](backend/src/provider.rs) uses private asynchronous jobs and a persistent SQLite allowance ledger. A generated image is a style preview. Fit comes from measurements.

![PocketFit processing boundaries and separate style request](submission/architecture-diagram.svg)

## Privacy and live access

No key is required for the sample. Do not put credentials in frontend files or commit a working environment file. The [example configuration](backend/.env.example) contains placeholders. Read the [provider contract](research%20work/clothsy-api-contract.md) and [deployment controls](backend/README.md#configuration-and-private-deployment) before enabling live mode.

Only a reviewed garment photo goes to the scanner. In-memory scans expire after 10 minutes. A live preview separately requires authorization, permission for both images and a consenting adult’s photo. Clothsy describes up to 35 days of upload storage and a distinct 90-day review copy, including failed attempts. Clearing local data cannot remove provider copies. Use **Settings & privacy → Clear all PocketFit data** on a shared browser.

## Evidence and limits

**Latest synthetic check.** We froze the scanner before testing [24 new simulated cuts with three markers each](evaluation/synthetic/validation/summary.csv). Of 72 chest measurements attempted, **38 were within 2 cm**, seven missed by more and 27 produced no reading. Mean absolute error among the 45 returns was 0.90 cm, with a maximum of 4.15 cm. Only one of twelve wide-angle attempts passed. These results describe rendered scenes. Use a tape before relying on a number in a shop.

In the [synthetic study](evaluation/synthetic/README.md), automatic flat chest width was available in 45 of 60 views. Mean absolute error on those 45 was 0.48 cm. Of all 60 attempts, 43 were within 2 cm. All 30 invalid-reference controls withheld measurements. A [separate stress test](evaluation/synthetic/stress/summary.csv) found only 1 of 32 small-card attempts within 2 cm. Prefer A4 or the printed target.

Those runs used two silhouettes. A further [eight-cut challenge](evaluation/challenge-protocol.md) exposed problems with cropped jackets and flared hems. After changes to the scanner, [85 of 144 widths](evaluation/synthetic/challenge/summary.csv) met the same 2 cm check, including only 5 of 24 distorted views. These are development cases. There is no field accuracy, demographic performance, return reduction or live latency claim. The [physical protocol](evaluation/README.md) is ready for independent tape comparisons. Sample clothing, profiles and portraits are synthetic. Profile values were assigned separately from appearance.

## Verify

Run from the repository root. The browser tests start a separate loopback server forced into mock mode. Use `uv` only for the independent evaluation suite.

```sh
cd backend
cargo fmt --all -- --check
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo test --workspace --release --locked
cargo build --workspace --release --locked
cd ../frontend
npm ci
npm run lint
npm test
npm run build
npx playwright install chromium firefox webkit
npm run e2e
npm run screenshots
cd ..
uv run --project evaluation --frozen python -m unittest discover -s evaluation -t .
```

For the [packaged revision](evaluation/runtime-release.json), five local Chromium sessions gave median cold readiness of 139 ms, click to editor of 217 ms and click to fit of 84 ms. One throttled run took 5.17 s to reach the editor. See [test scope and commands](planner/testing-and-validation.md) before comparing these laptop results with a phone.

## Release materials

- [13 working screenshots](submission/README.md#actual-screen-captures), [English draft](submission/devpost-project-description.md), [judge questions](submission/judge-questions.md) and [release checklist](submission/submission-checklist.md).
- [Video rehearsal and recording guide](video/README.md). The local export is a silent 2:47 browser-emulation walkthrough with synthetic inputs. It exercises the actual workflow. The intended-device film with a genuine preview still requires permission and access.
- [Decision record](research%20work/product-differentiation-and-upgrade-decisions.md), [source register](research%20work/source-register.csv), [work board](planner/what-to-do.md), [API contract](planner/api-contracts.md) and [operator handoff](planner/handoff.md).

No public app, public film or Devpost submission has been created. The [event rules](https://hackthefashion-global-26.devpost.com/rules) require a working live integration before entry.

## License

[MIT](LICENSE) for Team Peach’s project code. Included fonts, icons and dependencies retain their own licenses. The production build serves notices at `/notices.txt`. Provider services and generated previews are subject to their own terms. Never add personal captures, private links, participant records or credentials to this repository.
