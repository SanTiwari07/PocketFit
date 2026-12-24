# How often is a width usable?

**TESTED** · The detector was [frozen](https://github.com/SanTiwari07/PocketFit/commit/dbfefe7) before the last 24 synthetic garment cuts were run. Each cut has three markers and one view condition. This makes 72 planned attempts, with correlated rows. The images share a renderer with development data. They contain no physical tape truth.

<!-- trials -->

## All 72 attempts count

| Zone | Returned | Within 2 cm | Mean absolute error | Median | Worst |
|---|---:|---:|---:|---:|---:|
| Chest | 45 | 38 | 0.90 cm | 0.50 cm | 4.15 cm |
| Shoulder | 46 | 40 | 1.21 cm | 0.56 cm | 8.57 cm |
| Length | 50 | 47 | 0.85 cm | 0.73 cm | 5.78 cm |
| Sleeve | 43 | 38 | 1.07 cm | 0.67 cm | 4.38 cm |

The last three columns cover returned values only. [Raw observations](../../evaluation/synthetic/validation/observations.csv) include all refusals. Mean signed chest error was +0.086 cm. Opposing errors cancel in that number. Forty-one of 45 returned chest margins contained the reference value. Four misses rule out treating a margin as a guaranteed bound. The 2 cm criterion is a reporting choice, with no demonstrated relationship to comfort.

## Watch the lens and the marker

[Wide-angle simulations](../../evaluation/synthetic/validation/by-condition.csv) produced one width within 2 cm in 12 attempts, compared with nine on level views. Different cuts appeared in those conditions. [A4 and printed frames](../../evaluation/synthetic/validation/by-marker.csv) each met the target in 16 of 24 trials. Small rectangles managed six. Keep the large choices prominent and make manual entry available even after a seemingly good photo.

<!-- page -->

# From a renderer to a field test

**TESTED** · The [development matrix](../../evaluation/synthetic/README.md) repeats two garment outlines in five conditions with three references and two noise seeds. Four methods compare unedited output, ideal line edits, imprecise edits and exact corners plus endpoints. Only 43/60 automatic and 18/60 jittered-edit chest readings met the 2 cm check. A correction can make things worse. All 30 invalid-reference controls withheld measurements.

## Retain the failures

The [eight-cut challenge](../../evaluation/challenge-protocol.md) exposed hems confused with cuffs and shoulders inferred from flared bodies. After changing the detector, 85/144 chest readings met the check, up from 80. Those cases became development data. A [subsequent trial](../../evaluation/baseline/holdout/summary.csv) found a striped jacket 37.35 cm off. The revised code checks alignment of three independent lines. We kept the bad row and used [another seed](../../evaluation/holdout-protocol.md) for the results on the preceding page.

## Next study · no observations yet

1. Seek permission for 12 physical garments. Assign each to a calibration or held-out split before capture. Freeze changes before opening held-out data.
2. Take two independent tape readings per zone. Resolve discrepancies over 0.5 cm before enrolment. Hide tape truth from the person adjusting the endpoints.
3. Use three measured blank references, repeated views and controlled variation in lens angle, lighting and contrast. Keep refusals and record correction time.
4. Report absolute error, signed bias, maximum, repeatability and availability by zone, split, marker and method. Retain all attempted rows in the within-tolerance denominator.

Use the [field sheet](../../evaluation/field-sheet.pdf) and [study validator](../../evaluation/study.py) in private storage. The separate [tape comparison](../../evaluation/comparison-protocol.md) proposes up to five adult volunteers. A 6–10 adult body-estimation study would need independent consent and a defined method before enrolment. No subject data or interviews have been collected.
