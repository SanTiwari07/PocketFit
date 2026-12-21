# First run on the eight new cuts

The [frozen protocol](../challenge-protocol.md) was committed as 5f8db80 after the original scanner was published and before viewing predictions. [Source and binary fingerprints](challenge/run.json) match the original vision library and the first two studies. The detector returned 94/144 chest estimates. On returned values, mean absolute error was 1.186 cm. Across all scheduled captures 80/144 were within 2 cm. Review the [complete record](challenge/observations.csv).

The [breakdown by garment](challenge/by-item.csv) exposed two geometric assumptions. A cropped jacket with low cuffs never produced a measurable outline. The widening hem of a checked top moved the shoulder search outside the seam. In [radially distorted views](challenge/by-condition.csv), only 5/24 chest attempts were within 2 cm. The largest chest error was 11.88 cm on a small reference.

Any subsequent run informed by these results is a development comparison. The inputs remain synthetic. [Original two-cut and stress results](https://github.com/SanTiwari07/PocketFit/tree/45ec120/evaluation/synthetic) are preserved in history.
