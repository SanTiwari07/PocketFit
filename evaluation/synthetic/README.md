# Synthetic geometry run

Recorded 2026-12-21 UTC · Windows AMD64 · Python 3.12.16 · NumPy 2.5.5 · OpenCV 5.1.0

**Engineering evidence only.** No real garments, people, model calls or tape readings. The same two rendered silhouettes recur across these tests. See the [protocol](../README.md).

## Results by method

| Method | All four zones | Median ms | p95 ms |
| --- | ---: | ---: | ---: |
| automatic | 45/60 | 65.6 | 84.6 |
| line edits | 47/60 | 61.9 | 79.2 |
| jittered edits | 24/60 | 60.8 | 80.9 |
| exact points | 46/60 | 61.2 | 80.2 |

Milliseconds include file read, JPEG decode, analysis and local CLI communication after one warmup. They exclude rendering, web transport, user edits and try-on.

| Method | Zone | Measured | MAE cm | Median cm | Worst cm | Within 2 cm / scheduled |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| automatic | chest | 45/60 | 0.48 | 0.38 | 2.07 | 43/60 |
| automatic | shoulder | 47/60 | 0.54 | 0.36 | 2.13 | 45/60 |
| automatic | length | 51/60 | 0.65 | 0.48 | 2.64 | 49/60 |
| automatic | sleeve | 51/60 | 0.45 | 0.15 | 2.29 | 49/60 |
| line edits | chest | 47/60 | 0.57 | 0.43 | 2.16 | 46/60 |
| line edits | shoulder | 48/60 | 0.57 | 0.42 | 2.70 | 46/60 |
| line edits | length | 51/60 | 0.99 | 0.85 | 3.19 | 46/60 |
| line edits | sleeve | 51/60 | 0.51 | 0.29 | 1.67 | 51/60 |
| jittered edits | chest | 24/60 | 1.37 | 1.59 | 3.14 | 18/60 |
| jittered edits | shoulder | 24/60 | 1.34 | 1.07 | 3.61 | 19/60 |
| jittered edits | length | 26/60 | 1.49 | 1.25 | 7.20 | 20/60 |
| jittered edits | sleeve | 26/60 | 1.07 | 0.79 | 3.30 | 22/60 |
| exact points | chest | 46/60 | 0.00 | 0.00 | 0.00 | 46/60 |
| exact points | shoulder | 49/60 | 0.00 | 0.00 | 0.00 | 49/60 |
| exact points | length | 49/60 | 0.00 | 0.00 | 0.00 | 49/60 |
| exact points | sleeve | 55/60 | 0.00 | 0.00 | 0.00 | 55/60 |

Errors summarize returned estimates only. Coverage and the final column include all attempts. Both edit arms use identical simulated endpoint noise. Line edits keep the detected marker and jittered edits perturb all points. Exact points test the transform with known inputs.

Automatic results supplied corners in 59/60 cases. 59/60 were within 3 px corner RMS error. 57/60 returned a cutout. Presence alone cannot verify cutout quality.

## Flat chest by reference

| Marker | Automatic readings | Within 2 cm / scheduled | MAE cm | Worst cm | Interval hits |
| --- | ---: | ---: | ---: | ---: | ---: |
| Printed target | 18/20 | 16/20 | 0.66 | 2.07 | 18/18 |
| Blank card | 7/20 | 7/20 | 0.82 | 1.40 | 7/7 |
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
