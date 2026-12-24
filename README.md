<div align="center">

<a href="https://pocketfit.up.railway.app"><img src="docs/media/hero.gif" width="100%" alt="A navy polo lifts off the bed and lands on an AI-generated person. The words say: It looks good. But would it actually fit?"></a>

# PocketFit

### See the look. *Check the fit.*

One photo shows how a garment looks when worn.<br>One sheet of paper shows whether it is likely to fit.

[![Watch the film](https://img.shields.io/badge/Watch_the_film-FF0000?style=for-the-badge&logo=youtube&logoColor=white)](https://youtu.be/HqDnehRjBTg) [![Open the app](https://img.shields.io/badge/Open_the_app-115642?style=for-the-badge&logo=googlechrome&logoColor=white)](https://pocketfit.up.railway.app) [![HackTheFashion Global 26](https://img.shields.io/badge/HackTheFashion_Global_'26-B1441E?style=for-the-badge&logo=devpost&logoColor=white)](https://hackthefashion-global-26.devpost.com/) [![Try-on by Clothsy](https://img.shields.io/badge/Try--on_by-Clothsy_API-0A2E24?style=for-the-badge)](https://clothsyai.fabricvton.com/docs/api)

![Rust](https://img.shields.io/badge/Rust-2024-B1441E?logo=rust&logoColor=white) ![Axum](https://img.shields.io/badge/Axum-0.8-B1441E) ![React](https://img.shields.io/badge/React-19-115642?logo=react&logoColor=white) ![TypeScript](https://img.shields.io/badge/TypeScript-6-115642?logo=typescript&logoColor=white) ![Vite](https://img.shields.io/badge/Vite-8-115642?logo=vite&logoColor=white) ![PWA](https://img.shields.io/badge/PWA-works_offline-115642?logo=pwa&logoColor=white) [![Tests](https://img.shields.io/badge/tests-124_passing-1F7A5C)](#run-the-tests) [![License](https://img.shields.io/badge/license-MIT-5F6963)](LICENSE)

[**Film**](#watch-the-film) · [**What it does**](#what-it-does) · [**Try it**](#try-it-in-two-minutes) · [**How it works**](#how-it-works) · [**Clothsy**](#how-we-use-the-clothsy-api) · [**Evidence**](#what-we-measured) · [**Run it**](#run-it-yourself)

</div>

---

<div align="center">

## Watch the film

<a href="https://youtu.be/HqDnehRjBTg"><img src="docs/media/film.jpg" width="100%" alt="Watch the PocketFit film on YouTube, 2 minutes 23 seconds"></a>

**[Watch on YouTube →](https://youtu.be/HqDnehRjBTg)** · 2 min 23 s

</div>

## Two different questions

When you buy clothes online, or at a stall with no fitting room, you are really asking two things.

| | **Will it look good?** | **Will it fit?** |
|---|---|---|
| What answers it | A picture | A measurement |
| How PocketFit does it | Clothsy AI try-on, checked before you see it | Our own Rust scanner and a sheet of A4 |
| What it never does | Pretend the picture tells you the size | Guess when there is no scale in the photo |

A try-on picture answers only the first question. PocketFit helps with both, and keeps them apart.

## What it does

### 1 · See the look

<img src="docs/media/try-on.gif" width="100%" alt="A photo of the polo and a photo of a person go to our server, then to the Clothsy API. 19.8 seconds later the finished try-on appears with close-ups of the zip, collar and ribs.">

Take one photo of the garment and choose a person. There are nine ready-made AI-generated people, so nobody has to share their own picture. The time in this clip is real: 19.8 seconds, measured on that request.

### 2 · Every picture is checked

<img src="docs/media/safety-check.gif" width="100%" alt="The app compares the original and the new picture. When the jeans have changed, it blurs the new picture and shows the words Held back.">

In one of our live tests, the AI removed a person's jeans. So the server now compares each new picture with the original, and holds it back if trousers, a skirt or a head covering changed.

<details>
<summary><b>How does the check work, and where does it stop?</b></summary>
<br>

[`guard.rs`](backend/src/guard.rs) compares colours in the areas that should not change. We repeated the failed test and the bad picture was withheld. It is a safeguard and not a guarantee, and a withheld picture still uses a credit. The clip above is an illustration. We do not publish the failed picture.

</details>

### 3 · Measure the real garment

<img src="docs/media/measure.gif" width="100%" alt="The scanner finds the four corners of the printed target, traces the shirt outline and marks a 53.1 cm chest line. Dragging a point changes the number.">

Lay it flat beside a blank A4 sheet or our [printable target](frontend/public/pocketfit-target.pdf) and take a photo. The scanner finds the four corners, traces the outline and marks the chest. If a point is off, drag it and the number moves with your finger.

### 4 · Same shirt, different advice

<img src="docs/media/fit.gif" width="100%" alt="The same shirt is likely a good fit for Mira and too small for Eli, who is told to try a roomier cut. The shirt did not change. The advice did.">

A size label is the same for everyone. Advice should not be. PocketFit compares the garment with your own chest measurement, or with a favourite shirt you already own.

### 5 · Too close to call? It says so

<img src="docs/media/compare.gif" width="100%" alt="Two saved garments are compared. Their ranges meet, so the app asks for a tape check.">

Save your finds, compare them side by side, and see the margin on every number. When the difference is smaller than the margin, PocketFit asks you to check with a tape.

## On your phone

<a href="https://pocketfit.up.railway.app"><img src="docs/media/screens.jpg" width="100%" alt="Five phone screens: choosing clothes, choosing a person, editing measurements, a likely good fit and a roomier cut suggestion"></a>

<details>
<summary><b>See more screens</b> (click any picture to enlarge)</summary>
<br>

| Home | Capture | Fit | Closet | Compare |
|:---:|:---:|:---:|:---:|:---:|
| <a href="docs/submission/screenshots/home.png"><img src="docs/submission/screenshots/home.png" width="150" alt="Home"></a> | <a href="docs/submission/screenshots/capture.png"><img src="docs/submission/screenshots/capture.png" width="150" alt="Capture guide"></a> | <a href="docs/submission/screenshots/fit.png"><img src="docs/submission/screenshots/fit.png" width="150" alt="Fit result"></a> | <a href="docs/submission/screenshots/closet.png"><img src="docs/submission/screenshots/closet.png" width="150" alt="Saved closet"></a> | <a href="docs/submission/screenshots/compare.png"><img src="docs/submission/screenshots/compare.png" width="150" alt="Compare two finds"></a> |

It also works on a laptop:

<a href="docs/submission/screenshots/desktop.png"><img src="docs/submission/screenshots/desktop.png" width="49%" alt="Desktop home"></a>
<a href="docs/submission/screenshots/desktop-fit.png"><img src="docs/submission/screenshots/desktop-fit.png" width="49%" alt="Desktop fit result"></a>

</details>

## Try it in two minutes

Open **[pocketfit.up.railway.app](https://pocketfit.up.railway.app)** on a phone or laptop. No account and nothing to install.

1. Tap **Try a sample**. Drag one end of the chest line, tap **Apply changes** and watch the measurements update.
2. Tap **Check sample fit**. Switch between **Mira**, **Eli** and **June** and see the advice change for the same shirt.
3. Save it, do the same with the striped tee, then open **My closet → Compare**.
4. Under **Try on clothes**, pick a garment and a person. Live try-ons need a private access code, because each one spends a real Clothsy credit. Judges get the code with our submission.

[Full five-minute walkthrough for judges →](docs/submission/judge-testing-instructions.md)

## How it works

```mermaid
%%{init: {"theme":"base","themeVariables":{"primaryColor":"#E8EFE9","primaryBorderColor":"#115642","primaryTextColor":"#18221D","lineColor":"#4E9A7B","clusterBkg":"#FBF8F2","clusterBorder":"#C9B9A8","titleColor":"#115642"}}}%%
flowchart TB
  subgraph look["See the look"]
    direction LR
    A["Garment photo<br/>and a person"] --> B["Permission<br/>and credit check"] --> C["Clothsy<br/>try-on API"] --> D["Result check<br/>in Rust"] --> E["Try-on picture<br/>or held back"]
  end
  subgraph fit["Check the fit"]
    direction LR
    F["Garment photo<br/>with an A4 sheet"] --> G["Rust scanner<br/>scale and outline"] --> H["Measurements<br/>with margins"] --> I["Fit rules<br/>your size"] --> J["Advice<br/>or check with a tape"]
  end
  look ~~~ fit
  style C fill:#115642,color:#ffffff,stroke:#0A2E24
  style D fill:#F9EDE6,stroke:#B1441E,color:#18221D
```

The picture and the measurement are separate paths. A try-on picture can never change a fit result.

<details>
<summary><b>What each part is built with</b></summary>
<br>

| Part | Built with | Where |
|---|---|---|
| App | React 19, TypeScript, Vite, IndexedDB, service worker | [`frontend/src`](frontend/src) |
| Scanner | Our own Rust vision code, with no model to download | [`backend/vision`](backend/vision/README.md) |
| Fit rules | Ranges with error margins | [`backend/src/fit.rs`](backend/src/fit.rs) |
| Try-on | Rust adapter for the Clothsy API | [`backend/src/provider.rs`](backend/src/provider.rs) |
| Result check | Before and after comparison | [`backend/src/guard.rs`](backend/src/guard.rs) |
| Credits | SQLite ledger that survives restarts | [`backend/src/quota.rs`](backend/src/quota.rs) |
| Hosting | One Docker image on Railway | [`Dockerfile`](Dockerfile) |

</details>

<details>
<summary><b>How a photo becomes centimetres</b></summary>
<br>

1. **Find the reference.** An A4 sheet is always 210 × 297 mm, and the printed target is 150 × 100 mm.
2. **Correct the angle.** The four corners give a flat plane measured in centimetres.
3. **Trace the garment** and find the underarm, shoulder, hem and sleeve points.
4. **Test the corners.** Small corner errors are simulated to see how much each number moves. That becomes the ± margin.
5. **Refuse when unsure.** With no usable scale, there is no number. You can still type tape measurements.

[Read more about the vision code →](backend/vision/README.md)

</details>

## How we use the Clothsy API

Clothsy does the part only it can do: putting the garment on a person. Our server handles everything around it.

- **The key stays on the server.** The browser never sees it.
- **Permission first.** Nothing is sent until the person agrees to share both photos.
- **Credits are protected.** Each request is reserved in a ledger before it is sent, so a slow connection or a double tap does not spend twice.
- **It waits properly.** Uploads run together, status is polled calmly, and a finished picture is fetched again if the download fails.
- **Every result is checked** before it is shown, and labelled as AI-generated.

[API contract notes](docs/research/clothsy-api-contract.md) · [Adapter code](backend/src/provider.rs) · [Adapter tests](backend/src/tests/clothsy.rs)

## What we measured

We would rather show honest numbers than big ones. These come from **simulated photos**, not real garments.

| Test | Result |
|---|---|
| 72 chest measurements on 24 new simulated designs | **38 within 2 cm**, 7 further off, 27 gave no reading |
| Average error when a number was returned | 0.90 cm, worst case 4.15 cm |
| 30 photos with an unusable reference | All 30 correctly gave no measurement |
| Photos taken at a wide angle | Weak: only 1 of 12 passed. Hold the phone straight above |

<details>
<summary><b>What we do not claim</b></summary>
<br>

- We have not yet measured accuracy on real garments with a tape. [The plan for that study is ready](evaluation/README.md).
- We do not claim fewer returns, savings or a try-on success rate.
- Fabric, drape and comfort still need a real try-on.
- Mira, Eli and June are fictional, and the sample shirts are simulated.

[Evaluation summary](docs/submission/evaluation-summary.md) · [All attempts, including failures](evaluation/synthetic/validation/observations.csv) · [Research dossier (PDF)](docs/research/PocketFit_Research_Dossier.pdf)

</details>

## Private by design

- Your profile and closet stay in your browser. There is no account.
- Garment scans stay in server memory and expire after 10 minutes.
- A person's photo leaves our server only for a try-on, and only with permission.
- Clothsy keeps uploads for up to 35 days, and a review copy for up to 90 days. We tell you before you agree.
- **Settings & privacy → Clear all PocketFit data** removes everything PocketFit holds. It cannot delete Clothsy's copies.

## Run it yourself

You need Node.js 22.12 or newer, stable Rust and a C/C++ compiler. No key is needed. Without one, everything works except the live try-on.

```sh
git clone https://github.com/SanTiwari07/PocketFit.git
cd PocketFit/frontend
npm ci && npm run build
cd ../backend
cargo run --release --locked -p pocketfit-server -- --bind 127.0.0.1:8000
```

Then open <http://127.0.0.1:8000>.

<details>
<summary><b>Build notes, live mode and phone testing</b></summary>
<br>

- Tested with Node 26.13 and Rust 1.100.1 on Windows x64. See the [native build tools](backend/README.md#run-locally) for each platform.
- In Windows PowerShell 5.1, run `npm ci` and `npm run build` as two separate commands.
- For UI work, run `npm run dev` in `frontend` while the server runs on port 8000.
- Live try-on needs a Clothsy key and an access code. Copy [`backend/.env.example`](backend/.env.example) and read the [configuration guide](backend/README.md#configuration-and-private-deployment). Never commit a real `.env`.
- Phone cameras need HTTPS, so use the live site or an HTTPS tunnel.
- [Deployment and the Windows package](docs/planning/deployment.md)

</details>

### Run the tests

124 tests pass: 61 in Rust, 11 unit tests and 52 browser tests.

<details>
<summary><b>Show the commands</b></summary>
<br>

```sh
cd backend
cargo fmt --all -- --check
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo test --workspace --release --locked
cargo build --workspace --release --locked

cd ../frontend
npm run lint
npm test
npm run build
npx playwright install chromium firefox webkit
npm run e2e

cd ..
uv run --project evaluation --frozen python -m unittest discover -s evaluation -t .
python scripts/check_links.py
```

The browser tests start their own server in demo mode, so they never spend a credit. The last two commands check the evaluation code and every link in these documents.

</details>

## Find your way around

```text
PocketFit
├── frontend/      React app, screens and browser tests
├── backend/       Rust server, fit rules, Clothsy adapter
│   └── vision/    Rust garment scanner
├── evaluation/    Accuracy studies and raw results
├── fixtures/      Test photos with known sizes
├── scripts/       Packaging, link and PDF checks
└── docs/
    ├── submission/  Pitch, judge walkthrough, screenshots
    ├── research/    Research dossier and sources
    ├── planning/    Architecture, decisions, API contracts
    ├── film/        Early rehearsal and film notes
    └── media/       Pictures used on this page
```

**Good places to start:** [One-page pitch](docs/submission/one-page-pitch.pdf) · [Judge walkthrough](docs/submission/judge-testing-instructions.md) · [Judge questions](docs/submission/judge-questions.md) · [Architecture](docs/planning/architecture.md) · [All documents](docs/README.md)

---

<div align="center">

### Made by Team Peach

**[Sanskar Tiwari](https://github.com/SanTiwari07)** and **Shambhavi Patil**<br>
for [HackTheFashion Global '26](https://hackthefashion-global-26.devpost.com/), Try-On Commerce track

[MIT License](LICENSE) for our code. Fonts, icons and libraries keep their own licences. See the [asset credits](docs/planning/design-assets-and-licenses.md).<br>
<sub>The person in the pictures is AI-generated. Try-on pictures were made with the Clothsy API.</sub>

[**Open PocketFit →**](https://pocketfit.up.railway.app) · [**Watch the film →**](https://youtu.be/HqDnehRjBTg)

</div>
