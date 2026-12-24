# What runs without a cloud account?

**TESTED** · One Rust process serves a React web app, computes flat measurements and compares fit. Python and OpenCV are used only to generate and independently check test images. There are no runtime model weights, client inference downloads or additional database accounts. The selector below separates local measurements from an external style request. [V1](https://docs.opencv.org/4.13.0/d9/dab/tutorial_homography.html) [V3](https://developers.google.com/edge/mediapipe/solutions/vision/pose_landmarker?tab=Web) [V4](https://opencv.org/releases/)

## Runtime choices

| Layer | Choice | Cost of the decision |
|---|---|---|
| Capture | Browser camera or file, local crop, same-origin HTTP | A phone requires permission and a secure context. Keep a file and tape route. [H4](https://developer.mozilla.org/en-US/docs/Web/API/MediaDevices/getUserMedia) |
| Measurement | Rust image decoding, regions, edge fitting and a metric plane | Plain backgrounds matter. Retake, edit or override. No claim about pose or body shape. |
| Comparison | Deterministic intervals in cm | Ease assumptions need a wear study. |
| Persistence | IndexedDB for approved items, SQLite for live counts | Deleting site data removes the closet. A live host needs a persistent private directory. |
| Offline | Cache the application shell and samples | New analysis and generation need connectivity. [H5](https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API/Using_Service_Workers) |

## Measured on one Windows laptop

Five empty Chromium profiles gave median readiness of **142 ms**, dropping to 98 ms on reload. After reload, opening the sample editor took 217 ms and checking fit 83 ms at the median. One throttled upload path took 5.17 seconds to reach the editor. The final Rust process peaked at 52.3 MiB working set. These figures exclude device camera capture, cloud startup and Clothsy. [Run details](../../evaluation/runtime.json).

## Hosting screen

Render lists 750 free instance hours per workspace per month, idling after 15 minutes and ephemeral local files. Losing a ledger on restart risks consuming the judging allowance. No signup or card requirement was tested. Compute-backed Spaces creation required a paid plan in the reviewed documentation. GitHub Pages serves static files only. Use a local build pending approved, no-card HTTPS hosting with persistent storage. Recheck plan terms before use. [H1](https://render.com/docs/free) [H2](https://huggingface.co/docs/hub/spaces-overview) [H3](https://docs.github.com/en/pages/getting-started-with-github-pages/creating-a-github-pages-site)
