# Eight additional cuts

This second renderer targets the Rust detector from [d7504ce](https://github.com/SanTiwari07/PocketFit/commit/d7504ce) after its development tests. Freeze the implementation and inputs before inspecting predictions. Keep the first measurements even if a later build improves. This is an internal synthetic challenge, with no independent physical observations.

## Fixed design

[The generator](challenge.py) defines five tops and three jackets, with flat widths of 43–66 cm, varied sleeve and armhole geometry, cropped and long bodies, tapered and flared hems, ribs, checks and stripes. A pinhole projection with a focal scale that fits the scene produces 1440 × 1080 JPEGs. The camera is 155 cm from the centre plane. World-space lines define truth before rasterization. Each garment receives each of the three references and six views once. All **144** runs are automatic, with no tilt hint, edited points or best-of retries.

| View | Parameter to test |
|---|---|
| level | Coplanar fronto-parallel plane |
| rotated | 12° roll with an independently rotated reference |
| oblique | Rotation vector (11°, −8°, −5°) and reference rotation |
| dim | Reduced illumination, noise, JPEG quality 62 |
| wide | Deliberate radial distortion, first coefficient −0.16 |
| raised | Deliberate 3 cm displacement of the entire garment above the reference |

The last two conditions violate the plane model. Report them separately. A perfect transform for the raised case still overstates length by a factor of 155/152. The radial case bends lines, so even a correct four-corner fit is generally incorrect elsewhere. [Independent checks](test_challenge.py) verify visibility, marker separation and ideal distances before evaluating the scanner.

## Outcomes

Primary outcome is flat chest error within 2 cm divided by **all** scheduled captures. Also report return rate, mean/median/worst absolute error on returns, bias and containment by the reported interval. Report the other zones and break down by item, condition and marker. Treat each view of the same garment as a repeated observation. This is an engineering diagnostic. The 2 cm threshold is provisional. Do not compute population estimates from these images.

```sh
cargo build --locked --manifest-path backend/Cargo.toml --release -p pocketfit-vision
uv run --project evaluation --frozen python -m unittest evaluation.test_challenge
uv run --project evaluation --frozen python -m evaluation.challenge
```

Results default to the ignored `evaluation/private/challenge` directory. Source hashes, executable hash, versions and UTC time accompany each run. Compare source hashes and outputs when the platform produces a different executable.
