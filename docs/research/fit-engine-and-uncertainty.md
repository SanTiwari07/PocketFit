# When to withhold a verdict

**HYPOTHESIS** · Clothing needs room for movement and may have extra room by design. The intervals below are adjustable engineering assumptions in the [Rust rules](../../backend/src/fit.rs). They have no validated probability of comfort. [P3](https://faq-sg.uniqlo.com/articles/en_US/FAQ/Product-Measurement-Guidelines-SG) [P6](https://ergo.wisc.edu/wp-content/uploads/sites/901/2020/05/Yoon-and-Radwin-1994.pdf) [P7](https://www.seamwork.com/sewing-tutorials/understanding-ease)

## Two paths, one unit

For body chest C and flat garment width W, compare d = 2W − C. Add the uncertainty allowances as m = 2uW + uC. Against a favourite shirt F, use d = W − F and m = uW + uF. Store centimetres and convert only at the edges. One inch equals 2.54 cm.

| Zone | Slim | Regular | Relaxed | Favourite piece |
|---|---|---|---|---|
| Chest difference | 4 to 8 | 8 to 14 | 14 to 25 | −2 to 2 flat |
| Shoulder difference | −1 to 1 | 0 to 2 | 1 to 5 | −1.5 to 1.5 |
| Length difference | ±2 | ±2 | ±2 | ±2 |
| Sleeve difference | ±1.5 | ±1.5 | ±1.5 | ±1.5 |

Body chest only — add 4 cm to both bounds for jacket layering. Lower the minimum by 3 cm for reported stretch. Unknown stretch near a tight boundary requires a recheck. A tape estimate has at least ±0.5 cm per garment zone. Body chest contributes ±1 cm.

<!-- interval -->

## Decision rule

An interval entirely inside the preferred range is within range. A wholly lower or higher chest suggests another size. Overlap across a boundary prompts a recheck. Conflicting zones can favour another cut. A missing zone stays unknown. A chest-only decision names its limitation. High confidence requires a manual favourite-garment comparison with several bounded readings and known stretch. [Boundary tests](../../backend/src/fit/tests.rs).

**Illustration** · A 53.5 ± 0.5 cm width and a 96 ± 1 cm chest give 11 ± 2 cm of room. A 52 cm width gives 8 ± 2 cm. Only the first interval sits wholly inside the provisional regular range.
