# How to check a PocketFit measurement

[Read the synthetic run](synthetic/README.md) · [Print a blank field record](field-sheet.pdf) · [Print the scale target](../frontend/public/pocketfit-target.pdf) · [Open the fixture guide](../fixtures/README.md)

**This build contains synthetic evidence only.** The public [inventory](garments.csv), [results sheet](results.csv) and [future shopper comparison](comparison-protocol.md) contain no physical or human observations. Rendered garments test code and cannot establish accuracy on real fabrics, people or devices. No study requires a Clothsy key.

## Repeat the synthetic run

Run from the repository root with Rust, Python 3.12 and uv available. The Rust library performs measurement. Independent Python tools create fixtures, exercise the native executable and check the geometry. The application does not need Python.

```sh
cargo build --locked --manifest-path backend/Cargo.toml --release -p pocketfit-vision
uv run --project evaluation --frozen python -m evaluation.benchmark
uv run --project evaluation --frozen python -m evaluation.stress
uv run --project evaluation --frozen python -m evaluation.challenge
uv run --project evaluation --frozen python -m evaluation.holdout
uv run --project evaluation --frozen python -m evaluation.holdout --fresh
uv run --project evaluation --frozen python -m unittest discover -s evaluation -t . -v
uv run --project evaluation --frozen ruff check evaluation
uv run --project evaluation --frozen ruff format --check evaluation
```

The benchmark writes to `evaluation/private/benchmark/`. Use `--binary PATH` for a different Cargo target directory. To deliberately refresh the public evidence, rerun with `--output evaluation/synthetic` and inspect all changes. Timings vary. A clean build, fixed seeds and the dependency lock aid comparison across machines. Each run records package versions and SHA-256 file checksums in `run.json`.

### What gets measured

[Scene generation](scenes.py) uses a pinhole camera at 160 cm, an independent metric plane and two simplified outlines. Ground-truth distances are defined before projection. Pixel rasterization and JPEG compression introduce edge uncertainty. A projection test in [test_scenes.py](test_scenes.py) independently recovers the known lengths with OpenCV from ideal coordinates. It also checks visible chest and scale edges on the level top.

The matrix comprises two garments × three references × five conditions × two noise seeds, or **60 images**. The two seeds vary noise on the same scene. They are technical repeats. These cases informed changes to frame detection, reference validation and sensitivity checks. Treat the published numbers as development-set results. Generalization requires an independent holdout.

| Condition | Change from the 1,200 px wide level scene |
| --- | --- |
| Level | Original 52 cm flat-chest top or 56 cm jacket, marker alongside |
| Rotated | Camera roll 13°, marker turned 90° |
| Oblique | Pitch 14°, yaw −10°, roll −6°, marker turned 8° |
| Compressed | Width 720 px, noise σ 9 intensity levels, blur σ 1.2 px, JPEG quality 58 |
| Low contrast | Muted fabric near background colour and noise σ 4 |

[The harness](benchmark.py) sends one local request per method and image to the [Rust CLI](../backend/vision/src/main.rs). Each call includes a temporary JPEG path, category and reference. Tilt is withheld to simulate gallery uploads without a trusted sensor reading. These calls never reach a web server. The default comparison has 240 measured attempts after one warmup. The run log records the known short edge in pixels alongside estimated corner sensitivity and any stabilization adjustment.

| Method | Inputs and question |
| --- | --- |
| Automatic | Image only. Can the detector and landmark finder recover usable dimensions? |
| Line edits | Preserve detected corners, perturb true line endpoints with independent Gaussian noise σ 2 px per coordinate. What if only the seams are re-marked? |
| Jittered edits | Same endpoints plus noise σ 1 px per coordinate on true corners. How much does a small marker error travel? |
| Exact points | True corners and endpoints. Does the transform return the correct measurements when the quality checks accept them? |

All synthetic edits cap noise at three standard deviations. No human performed these edits. The 18 negative controls omit, crop or occlude the reference for each type and seed. The 12 mismatch trials deliberately select the wrong type for every pair of rectangles, using automatic or exact points. Both groups are separate from valid captures. A wrong size can be geometrically plausible. Confirm the selected rectangle's dimensions before accepting a result.

### Additional stress cases

The [stress script](stress.py) replays 96 synthetic development cases using the same two silhouettes and native executable. Each seed varies roll, pitch, yaw, marker angle, resolution, image noise, blur and compression together. Each reference has 16 tops and 16 jackets. All calls use automatic measurement without tilt metadata. These attempts stay separate from the 60-image matrix. This is a sensitivity check with known failure modes.

| Marker | Flat chest returned | Within 2 cm / scheduled | MAE on returned widths | Worst error | Interval hits |
| --- | ---: | ---: | ---: | ---: | ---: |
| Printed target | 29/32 | 25/32 | 0.91 cm | 3.39 cm | 27/29 |
| Blank card | 10/32 | 1/32 | 3.33 cm | 6.29 cm | 9/10 |
| A4 | 21/32 | 21/32 | 0.34 cm | 1.26 cm | 21/21 |

The small card was particularly sensitive. Only one scheduled capture produced a flat width within 2 cm. A rotated A4 sheet can touch the jacket in this renderer. In six cases its leftmost corner crossed the 28 cm torso edge, and all six attempts returned no chest value. Keep a gap between the garment and rectangle when capturing a photo.

See [all seeds and outcomes](synthetic/stress/chest.csv), [summary](synthetic/stress/summary.csv) and [build metadata](synthetic/stress/run.json). The command writes to `evaluation/private/stress/`. Use `--output evaluation/synthetic/stress` only when refreshing the published record.

### Eight further garment cuts

The [frozen protocol](challenge-protocol.md) covers 144 views, including cropped bodies, flared hems and patterned fabric. View [the first run](baseline/README.md) before reading the [revised results](synthetic/challenge/summary.csv). These cases informed the revised scanner. The first and revised runs use the same inputs, so their difference measures behaviour on known examples. Both lack physical validation.

| Zone | First within 2 cm | Revised within 2 cm | Revised returned | Revised MAE on returns |
|---|---|---|---|---|
| Flat chest | 80/144 | 85/144 | 96/144 | 0.93 cm |
| Shoulder | 67/144 | 90/144 | 101/144 | 1.02 cm |
| Length | 60/144 | 98/144 | 108/144 | 0.91 cm |
| Sleeve | 64/144 | 84/144 | 92/144 | 0.88 cm |

The upper torso now bounds the shoulder search, low cuffs are separated from the hem and the central projection has an additional consistency check. Chest coverage increased by two readings and worst error fell from 11.88 cm to 5.88 cm. Only 5/24 wide-angle attempts met the 2 cm check. Use a primary lens, avoid optical distortion and verify with tape. Inspect [conditions](synthetic/challenge/by-condition.csv), [individual observations](synthetic/challenge/observations.csv) and [source digests](synthetic/challenge/run.json).

### Two preregistered sets of 24 additional shapes

The [first set](baseline/holdout/summary.csv) returned 46/72 chest widths. One striped jacket measured 16.20 cm against 53.551 cm. Its photograph is now a [regression fixture](../fixtures/striped-jacket.jpg). After adding checks between the shoulder, chest and length lines, that case returned 54.19 ± 6.77 cm. This [repeat on the same inputs](synthetic/holdout/summary.csv) is a development check. Its worst width error was still 5.31 cm.

For the second set we froze the [protocol](holdout-protocol.md), generator and detector at [dbfefe7](https://github.com/SanTiwari07/PocketFit/commit/dbfefe7). Each of 24 new shapes appears with three markers, giving 72 attempts. Each shape uses one view condition. Views and shapes are therefore confounded. Treat marker comparisons as paired within each shape. A different seed reduces direct reuse, but the same renderer and design family limit independence.

| Fresh synthetic set | Returned | Within 2 cm / scheduled | MAE on returns | Median | Maximum | In stated margin |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Flat chest | 45/72 | 38/72 | 0.90 cm | 0.50 cm | 4.15 cm | 41/45 |
| Shoulder | 46/72 | 40/72 | 1.21 cm | 0.56 cm | 8.57 cm | 43/46 |
| Length | 50/72 | 47/72 | 0.85 cm | 0.73 cm | 5.78 cm | 49/50 |
| Sleeve | 43/72 | 38/72 | 1.07 cm | 0.67 cm | 4.38 cm | 41/43 |

Of the 45 chest returns, seven were more than 2 cm from the simulated width. Four missed the provisional margin. Only 1/12 wide-angle views reached the 2 cm goal. Each of A4 and the printed target reached it in 16/24 trials and the small card in 6/24. These proportions include all scheduled views. Use a normal lens, check scale and replace doubtful lines with tape readings.

Inspect [inputs](synthetic/validation/inputs.csv), [all observations](synthetic/validation/observations.csv), [aggregates](synthetic/validation/summary.csv), [markers](synthetic/validation/by-marker.csv), [conditions](synthetic/validation/by-condition.csv) and [checksums](synthetic/validation/run.json). The integrity tests check every group’s denominators, source digests and fixture separation. After changing the scanner, archive the original results and register another seed before claiming an independent run.

## Local runtime

From `frontend`, after building the production client and release server and installing Playwright Chromium, run `npm run benchmark`. It writes a private copy and starts and stops three mock servers. Close other tasks using port 46319. [Raw timing record](runtime.json) · [Measurement code](../frontend/scripts/performance.mjs).

| Median of five local trials, ms | Empty browser storage | Warm reload under service worker |
| --- | ---: | ---: |
| First contentful paint | 48 | 32 |
| Ready, including fonts, images and two frames | 142 | 98 |

After the warm load, click to sample editor took 217.1 ms and click to fit took 83.3 ms. The corresponding HTTP medians were 105 and 2 ms. In one emulated slow trial (120 ms latency, 1.6 Mbit/s down, 750 kbit/s up), cold readiness took 2,219 ms and click to editor took 5,165.6 ms. A slow connection matters when sending a photo. On Windows x64, server launch to successful health poll took 18.1–31.4 ms across three processes. The last process peaked at 52.3 MiB working set, excluding the browser.

These are local Chromium 161 touch-emulation runs on a Core i7-13650HX at a 390 × 844 CSS pixel viewport. Actual phones, HTTPS over a cellular network, hosting spin-up and live provider time remain unmeasured.

## Future physical study

Use an ordinary tape with checked markings. Get permission to place and photograph the item. Exclude people, sensitive information and visible IDs. Start with tops and jackets. The original goal of 12 garments, three reference types and a separate 6–10 adult study is a target only. Trousers, dresses and body-estimation studies require their own definitions and validation. Never enroll anyone without adult consent. These forms collect garment data only.

1. Create a private folder with `python -m evaluation.study --study pilot init`. The public headers stay blank. Work only in `evaluation/private/pilot/`, which Git ignores. Use a fresh code for each study.
2. Fill in `garments.csv` with a unique code such as G001, split `calibration` or `holdout`, and category `top` or `jacket`. Keep each garment in one split. Use calibration items for tuning. Freeze the build and protocol before viewing holdout results. Keep device and build notes privately on the printed form.
3. Button or zip the item and smooth it without stretching. Take two independent readings per zone in cm to 0.1 cm. Lift and replace the tape between readings. If the difference exceeds 0.5 cm, check landmarks and retake both before enrollment. Use their mean as the comparison value. Leave both shoulder or both sleeve cells empty only when that seam cannot be defined. Keep the tape readings hidden from the scan reviewer.
4. Generate a balanced order with `python -m evaluation.study --study pilot schedule`. The default is one device, two conditions, three references and three repeats, or 18 separate photographs per garment. It creates two rows per photograph. Use options such as `--devices D01 D02 --references target a4 --conditions controlled --repeats 2` for a smaller protocol. Each split is shuffled independently of the measurement values.
5. Verify both outer sides of each reference. Use the printed black frame at 15 × 10 cm, a blank 8.560 × 5.398 cm card or a blank 29.7 × 21 cm A4 sheet. No personal or payment cards. Place the marker beside the item in the same plane. Capture controlled images on a contrasting surface with diffuse light and a perpendicular camera. Capture stall images by hand with actual available light and a safe flat surface. Reposition both item and phone on every repeat.
6. In `results.csv`, record the untouched automatic output first. Then inspect and adjust corners and landmarks on the same image without seeing the tape. Record the reviewed output as `corrected`, even if no changes were needed. Do not type tape overrides. Keep failures. Never replace a bad capture with a more favourable one.
7. Run `python -m evaluation.study --study pilot report`. It checks the scheduled keys, frozen split and tape means, duplicate rows, missing attempts and impossible values. Read `evaluation/private/pilot/report/`. Share only reviewed aggregates. Delete local records under the agreed retention plan.

### Tape landmarks and entry rules

| Zone | Definition used in this study |
| --- | --- |
| Chest | Flat width across the torso 1 cm below the armpits. Never double this value for the study. |
| Shoulder | Straight line between outer shoulder seams |
| Length | High shoulder point by the neck vertically to the lower hem |
| Sleeve | Outer shoulder seam to outer cuff edge on the same side |

Use decimal centimetres throughout. The [field record](field-sheet.pdf) illustrates the landmarks. This follows the general practice of [comparing garments laid flat](https://faq-sg.uniqlo.com/articles/en_US/FAQ/Product-Measurement-Guidelines-SG) with explicit local definitions for repeatability.

- Keep the six scheduled identity columns unchanged. Enter outcomes `ok` for all applicable dimensions, `partial` for some, or `no_marker`, `bad_outline`, `rejected`, `error`, `aborted` or `not_run`. If a wrong marker produced numbers, retain the numbers and mark it incorrect.
- Enter the app's confidence (`low`, `medium`, `high`) and any displayed uncertainty half-width. Leave unavailable values blank. Zero is never a missing measurement.
- Use `yes`, `no` or `unknown` for marker correctness and cutout usability. A usable cutout contains the complete garment without scale, background objects or people.
- Record elapsed milliseconds per step. Time automatic measurement from photo approval to result. Time correction from review start through recalculation. A skipped attempt has outcome `not_run` and no observations.

### Reading the reports

[Metrics](metrics.py) groups by split, reference, method and zone in `summary.csv`, with category, device and condition detail in `conditions.csv`. `observations.csv` retains per-zone truth, prediction, confidence, uncertainty and absolute error. `runs.csv` records timings and quality outcomes.

MAE, median and maximum absolute error use returned values only. Bias is prediction minus truth. Failure rate counts absent estimates against all scheduled eligible observations. The provisional 2 cm check also includes failed rows in its denominator. Report all three together. Coverage counts how often the reported half-width contains truth. Treat it as empirical evidence about a heuristic, never a guaranteed confidence level.

`paired.csv` compares errors only where both methods returned a value and separately counts recoveries and losses. Repeatability is the pooled within-group standard deviation over matching repeats with at least two values. Blank statistics mean insufficient data. Charts show flat chest error and actual sample counts. No return-rate, purchase or body-fit claim follows from a synthetic scan.

### Reprint the field sheet

The [editable SVG](field-sheet.svg) uses physical A4 dimensions. The [one-page PDF](field-sheet.pdf) was exported with an optional local conversion tool, separate from the application and study dependencies. To rebuild it from the repository root, run the following command.

```sh
uv run --no-project --python 3.12 --with pymupdf==2.2 python -c "import pymupdf as p; s=p.open('evaluation/field-sheet.svg'); d=p.open('pdf',s.convert_to_pdf()); d.set_metadata({'title':'PocketFit | Flat garment record','author':'Team Peach','subject':'Blank measurement study form'}); d.save('evaluation/field-sheet.pdf', garbage=4, deflate=True, no_new_id=True)"
```
