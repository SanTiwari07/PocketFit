# Synthetic geometry run

Recorded 2026-12-21 UTC · Windows AMD64 · Python 3.12.16 · NumPy 2.5.5 · OpenCV 5.1.0

**Engineering evidence only.** No real garments, people, model calls or tape readings. The same two rendered silhouettes recur across these tests. See the [protocol](../README.md).

## Results by method

| Method | All four zones | Median ms | p95 ms |
| --- | ---: | ---: | ---: |
| automatic | 49/60 | 62.4 | 81.5 |
| line edits | 51/60 | 58.2 | 77.6 |
| jittered edits | 33/60 | 56.9 | 77.8 |
| exact points | 46/60 | 57.0 | 77.2 |

Milliseconds include file read, JPEG decode, analysis and local CLI communication after one warmup. They exclude rendering, web transport, user edits and try-on.

| Method | Zone | Measured | MAE cm | Median cm | Worst cm | Within 2 cm / scheduled |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| automatic | chest | 49/60 | 0.69 | 0.42 | 3.93 | 43/60 |
| automatic | shoulder | 51/60 | 0.67 | 0.44 | 3.55 | 49/60 |
| automatic | length | 55/60 | 0.74 | 0.51 | 2.64 | 51/60 |
| automatic | sleeve | 55/60 | 0.58 | 0.44 | 2.29 | 53/60 |
| line edits | chest | 51/60 | 0.76 | 0.45 | 3.51 | 46/60 |
| line edits | shoulder | 52/60 | 0.73 | 0.43 | 3.55 | 47/60 |
| line edits | length | 55/60 | 1.03 | 0.88 | 3.19 | 48/60 |
| line edits | sleeve | 55/60 | 0.52 | 0.31 | 1.67 | 55/60 |
| jittered edits | chest | 35/60 | 1.61 | 1.63 | 3.98 | 23/60 |
| jittered edits | shoulder | 35/60 | 1.51 | 1.38 | 3.85 | 24/60 |
| jittered edits | length | 37/60 | 1.66 | 1.20 | 7.20 | 27/60 |
| jittered edits | sleeve | 39/60 | 1.40 | 0.97 | 6.18 | 31/60 |
| exact points | chest | 46/60 | 0.00 | 0.00 | 0.00 | 46/60 |
| exact points | shoulder | 49/60 | 0.00 | 0.00 | 0.00 | 49/60 |
| exact points | length | 49/60 | 0.00 | 0.00 | 0.00 | 49/60 |
| exact points | sleeve | 55/60 | 0.00 | 0.00 | 0.00 | 55/60 |

Errors summarize returned estimates only. Coverage and the final column include all attempts. Both edit arms use identical simulated endpoint noise. Line edits keep the detected marker and jittered edits perturb all points. Exact points test the transform with known inputs.

Automatic results supplied corners in 59/60 cases. 59/60 were within 3 px corner RMS error. 57/60 returned a cutout. Presence alone cannot verify cutout quality.

## Flat chest by reference

| Marker | Automatic readings | Within 2 cm / scheduled | MAE cm | Worst cm | Interval hits |
| --- | ---: | ---: | ---: | ---: | ---: |
| Printed target | 20/20 | 16/20 | 0.80 | 2.13 | 20/20 |
| Blank card | 9/20 | 7/20 | 1.50 | 3.93 | 9/9 |
| A4 sheet | 20/20 | 20/20 | 0.21 | 0.42 | 20/20 |

An interval hit means the displayed range contains the true flat width. This count evaluates a heuristic range for this renderer.

![Mean absolute flat chest error and coverage by marker](synthetic-chest.svg)

## Negative controls

These scenes omit, crop or partly cover the reference. Any numeric result needs review.

| Control | Corners returned | Any measurement |
| --- | ---: | ---: |
| missing | 0/6 | 0/6 |
| cropped | 0/6 | 0/6 |
| occluded | 0/6 | 0/6 |

## Selecting the wrong reference

The extra [reference mismatch cases](mismatches.csv) returned at least one estimate in 0/12 deliberate mismatches. These tests pair all incorrect selections on a level top with automatic or exact points. They are excluded from the main matrix. Always check the actual rectangle and both physical sides. A shape alone cannot determine absolute size.

See [run metadata](run.json), [all calls](runs.csv), [controls](controls.csv), [split by reference](summary.csv), [per-zone errors](observations.csv), [case breakdown](conditions.csv) and [paired comparisons](paired.csv).
