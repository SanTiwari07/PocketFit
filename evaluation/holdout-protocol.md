# Locked synthetic check

The eight-cut challenge exposed weaknesses in the first detector. After the fixes, freeze the Rust source and the [case generator](holdout.py) before reading a new set of predictions. Retain all outcomes and avoid changing the scanner in response to these rows. Future detector versions need a fresh set.

Use seed 0x5f8db80 from the commit establishing the earlier protocol. Generate 24 fresh dimension and colour combinations, two tops and two jackets for each of the six [view conditions](challenge-protocol.md). Render each with A4, the printed target and a blank rectangle. Reuse the same grain seed within a garment. The 72 trials cover 24 distinct cuts. They share the renderer with development. Do not infer performance on other cameras, fabrics or people.

Primary outcome is absolute chest-width error up to 2 cm divided by all 72 scheduled attempts. Secondary results include the rate of returned estimates, signed and absolute error on returns, margin containment, the other zones and condition-specific outcomes. There is no release threshold or post-hoc filtering.

Run `uv run --project evaluation --frozen python -m evaluation.holdout` after building `pocketfit-vision` in release mode. The default report goes to the ignored `evaluation/private/holdout` directory. Record the input hashes and the executable and source fingerprints with the first results.
