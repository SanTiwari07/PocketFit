# Calibration fixtures

These are **synthetic engineering inputs**. No people, real purchases, camera captures or provider outputs are included. The [generator](../evaluation/scenes.py) starts with a flat centimetre plane and applies an independent pinhole projection. It creates synthetic JPEGs, a reproducible test of known pixel geometry and a control with no scale.

| File | Capture settings | Flat chest | Shoulder | Length | Sleeve |
| --- | --- | ---: | ---: | ---: | ---: |
| [market-top.jpg](market-top.jpg) | Top · 15 × 10 cm target, external border | 52 cm | 44 cm | 68 cm | 21.40 cm |
| [jacket-a4.jpg](jacket-a4.jpg) | Jacket · landscape A4, inclined view | 56 cm | 48 cm | 70 cm | 55.80 cm |
| [no-target.jpg](no-target.jpg) | Top · target absent | No usable scale | | | |

For a manual check, choose the matching category and reference, then upload the JPEG as a garment. For the negative control expect no trusted measurements until a valid scale is supplied. Do not submit these fixtures to a live service.

[ground-truth.json](ground-truth.json) gives the renderer settings, file hashes, ideal pixel points and unrounded metric truth. The no-target image retains the mathematical garment shape to check that missing scale actually triggers abstention. Do not enter these simulated dimensions in a physical study.

Recreate the three rendered scenes from the repository root with `uv run --project evaluation --frozen python -m evaluation.scenes`. OpenCV JPEG builds can differ across platforms. A fresh run updates hashes to match its local files. See the [evaluation kit](../evaluation/README.md) for the independent benchmark.
