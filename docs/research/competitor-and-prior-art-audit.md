# Where PocketFit differs

**VERIFIED** · The table records capabilities described in primary product documentation and papers. Vendor statements are descriptions of offerings. A missing feature in this sample of documentation is insufficient evidence of absence.

| Alternative | Documented approach | Decision for PocketFit |
|---|---|---|
| Tailored [A1](https://www.thetailoredco.com/frequently-asked-questions/) | Garment photos with an object of known size or printed reference for measurement | Treat the scale method as established. Expose corrections and sensitivity to shoppers. |
| 3DLOOK Mobile Tailor [A2](https://3dlook.ai/mobile-tailor/) | Guided body images to obtain sizing measurements | Allow a known shirt and avoid requiring a body image for fit. |
| True Fit [A3](https://www.truefit.com/) | Recommendations from retailer and shopper histories | Start with an unlisted garment and no purchase history. |
| Google Shopping [A4](https://blog.google/products-and-platforms/products/shopping/how-to-use-google-shopping-try-it-on/) [A5](https://support.google.com/merchants/answer/16159685?hl=en) | Photo-based appearance preview with explicit limitations on fit | Keep the measurement result available if rendering fails. |
| Whering [A6](https://whering.co.uk/how-it-works) | Digital wardrobe and outfit planning | Show a width difference between two candidates before buying. |
| SiCo [A9](https://arxiv.org/abs/2408.02803) | Interactive size control in virtual try-on | Make measurement inputs visible and adjustable independently. |
| FIT [A7](https://arxiv.org/abs/2604.08526) | Research dataset focused on garment fit fidelity | Test physical error separately from visual plausibility. |
| FitVTON [A8](https://arxiv.org/abs/2606.12012) | Explicit body and garment size control for generation | Do not assume the sponsor accepts physical dimensions. [C5](https://clothsyai.fabricvton.com/docs/api/endpoints/create-try-on) |

## The claim worth testing

A shopper can check an actual unlabelled top, inspect what the camera measured, decide when to remeasure and optionally preview appearance in one visit. Prior art covers much of this separately. There is no claim of being first, no head-to-head accuracy ranking and no copied model or competitor image.

## Disconfirming observations

A comparable tool with the same at-stall workflow would narrow the distinction. A simple tape and notes app that improves decisions as often and more quickly would weaken the product case. The next comparison should record setup time and harmful confident decisions, including sessions abandoned before a width is obtained. [Paired protocol](../../evaluation/comparison-protocol.md).
