# Evidence a judge can reproduce

Team Peach · 21 December 2026 · **Synthetic engineering evidence only**

## What happened on new cuts

The Rust detector and the [generator protocol](../../evaluation/holdout-protocol.md) were frozen before the last 24 designs were tested. Each has one simulated camera condition and three markers. The following outcomes use all 72 attempts for the count within 2 cm. Error statistics cover only returned readings.

| Dimension | Returned | Within 2 cm | Mean absolute error | Median | Maximum |
|---|---:|---:|---:|---:|---:|
| Flat chest width | 45 | 38 | 0.90 cm | 0.50 cm | 4.15 cm |
| High shoulder to hem | 50 | 47 | 0.85 cm | 0.73 cm | 5.78 cm |
| Shoulder width | 46 | 40 | 1.21 cm | 0.56 cm | 8.57 cm |
| Sleeve | 43 | 38 | 1.07 cm | 0.67 cm | 4.38 cm |

[All attempts](../../evaluation/synthetic/validation/observations.csv) · [Per-zone summary](../../evaluation/synthetic/validation/summary.csv) · [Source fingerprints](../../evaluation/synthetic/validation/run.json)

Four returned chest margins missed the simulated truth. Only 1/12 wide-angle widths met the 2 cm check. The printed marker and A4 each reached it for 16/24 shapes, the card for 6/24. These are repeated measurements of the same designs. Camera condition and shape vary together. The study is too narrow for a population claim.

The initial [striped jacket failure](../../evaluation/baseline/holdout/summary.csv) was 37.35 cm off. It is now a regression case. Retaining the failure prevents the revised result from being confused with unseen data.

## Runtime and scope

On the [packaged revision](../../evaluation/runtime-release.json) five local emulated Chromium sessions gave median readiness of 139 ms cold and 98 ms warm. Click to editor was 217.1 ms and click to fit 83.6 ms. One slow-network trial took 5.17 s to reach the editor. The Rust process peaked at 52 MiB on that laptop. The [verification ledger](../planning/testing-and-validation.md) lists 52 Rust tests, 11 client unit cases, 48 browser cases and 26 evaluation checks.

**Missing evidence** · Zero physical garments and zero wearer studies. Six live try-ons used AI-generated people only, which is too few to state a success rate. No claim about real-world accuracy, body measurements inferred from images, savings, sales or the speed of a live try-on. See the [field plan](../../evaluation/README.md#future-physical-study).
