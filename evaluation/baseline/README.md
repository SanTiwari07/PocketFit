# First run on the eight new cuts

The [frozen protocol](../challenge-protocol.md) was committed as 5f8db80 after the original scanner was published and before viewing predictions. [Source and binary fingerprints](challenge/run.json) match the original vision library and the first two studies. The detector returned 94/144 chest estimates. On returned values, mean absolute error was 1.186 cm. Across all scheduled captures 80/144 were within 2 cm. Review the [complete record](challenge/observations.csv).

The [breakdown by garment](challenge/by-item.csv) exposed two geometric assumptions. A cropped jacket with low cuffs never produced a measurable outline. The widening hem of a checked top moved the shoulder search outside the seam. In [radially distorted views](challenge/by-condition.csv), only 5/24 chest attempts were within 2 cm. The largest chest error was 11.88 cm on a small reference.

Any subsequent run informed by these results is a development comparison. The inputs remain synthetic. [Original two-cut and stress results](https://github.com/SanTiwari07/PocketFit/tree/45ec120/evaluation/synthetic) are preserved in history.

## First locked check on new dimensions

The revised scanner at bb0ecc0 was frozen for [24 additional cuts](../holdout-protocol.md), 72 images. It returned 46 chest readings, of which 41 were within 2 cm. On returned values the mean absolute error was 1.587 cm and the worst error was 37.351 cm. In a raised, striped jacket scene the extracted torso was visibly incomplete and the shoulder endpoints were strongly tilted relative to the chest line. The image was accepted with a low-confidence warning. A wrong width of 16.20 cm could still have led to a harmful decision.

Retain [the original inputs](holdout/inputs.csv), [all observations](holdout/observations.csv), [summary](holdout/summary.csv) and [version fingerprints](holdout/run.json). The error warrants a new release with an independent outline check. The original set becomes a regression set for that release. Use a separate seed before drawing conclusions about unseen dimensions.
