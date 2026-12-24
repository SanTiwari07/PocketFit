# PocketFit rehearsal and final recording plan

**Rehearsal only.** A continuous Playwright recording of the real production app follows a fictional shopper through two scans and a correction. Chromium emulates a 390 × 844 phone viewport. The browser never opens a physical camera. The input photos and typed tape readings are synthetic. The sponsor section explicitly demonstrates the local pending workflow. There is no generated portrait, provider request, audio track or public video.

## Verified local export

On 21 December 2026 the local export at `docs/film/exports/PocketFit-Rehearsal.mp4` ran **167.28 s**. It has H.264 video at 1920 × 1080, 25 fps, 4,182 frames, YUV 4:2:0 and fast start. The entire stream decoded successfully. A contact sheet, opening frame, preview and caption timing were inspected. The adjacent WebVTT file has 17 continuous cues. Use the [transcript](script.md) for text access.

Original rehearsal SHA-256 · `84e3d63c005e0a7fd05352b4784e3f648d56ad362c9f41d02d93bfb18a7098e8`. A new performance may differ in timing and bytes. The rehearsal preceded refinements to camera interruption and the live-only guidance panel. Its local flow was exercised again on the updated build.

## Reproduce

Start from the [built project](../../README.md#run-it-yourself). Install Playwright Chromium and make `ffmpeg` with libx264 and `ffprobe` available. Run in `frontend` with port 46319 free. Stop any screenshot or benchmark run first.

```sh
npm run rehearsal -- --dry-run
npm run rehearsal
```

The [capture driver](../../frontend/scripts/rehearsal.mjs) starts a forced mock service, uses a new temporary browser and checks the visible states. The [edit script](../../frontend/scripts/rehearsal-edit.mjs) prepares type panels from [captions](assets/captions.json), composites the unaltered browser recording, exports WebVTT and decodes the MP4. To change just the panels after a recording, run `npm run rehearsal -- --edit`.

Raw captures, panel images and cue times go under `docs/film/recordings`. The final local MP4 and VTT go in `docs/film/exports`. Both directories are excluded from Git. Keep personal footage outside this automated workflow. No external host or account is needed to reproduce the rehearsal.

## Before entry

[Storyboard](storyboard.md) · [Shot list](shot-list.md) · [Optional narration](voiceover.md) · [Permissions](../submission/license-and-consent-checklist.md)

Record the actual phone, approved live try-on, output attribution and verified timings. Review the film against the entry, obtain explicit approval, then publish the approved public 1–3 minute video on a [permitted platform](https://hackthefashion-global-26.devpost.com/rules). Test playback while signed out. Keep the rehearsal separate.
