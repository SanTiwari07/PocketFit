# Would the evidence survive judging?

**BLOCKED** · The [rules](hackathon-rules-and-compliance.md) require a real Clothsy workflow. No preview has been generated, so stage one cannot yet pass. The ratings below are a team rehearsal on a five-point scale with equal weight, contingent on passing the first gate. They do not predict a prize. [E1](https://hackthefashion-global-26.devpost.com/) [E2](https://hackthefashion-global-26.devpost.com/rules)

| Criterion | Internal assessment | Evidence to show | What could lower it |
|---|---|---|---|
| Technical implementation | 3 / 5 | [Scanner](../../backend/vision/README.md), [rules](../../backend/src/fit.rs), quota and timeout tests | No external job. Distortion and unusual cuts still cause large errors. |
| Design | 3 / 5 | [Editable points](../submission/screenshots/editor.png), manual recovery, consent, profile and offline closet | Actual camera ergonomics, outdoor glare and motor accessibility need phone tests. |
| Potential impact | 2 / 5 | [Two comparable tops](../submission/screenshots/compare.png) and a [tape baseline](../../evaluation/comparison-protocol.md) | Frequency, seller permission and additional value over tape are unknown. |
| Idea quality | 3 / 5 | Inspectable scale, explicit abstention and optional appearance check at a stall | Prior scanners and fit-aware try-on exist. The combined journey needs field evidence. |

## What a skeptical judge should try

- **Remove the rectangle.** Inspect the warning. Recover with corrected points or enter a tape width. The API must never infer a real scale from an unknown object.
- **Change only the shopper.** Choose Mira, Eli and June in the same shirt. Explain which interval changed and why the image is irrelevant.
- **Challenge the numbers.** Ask for failures, marker-specific results, worst width and the size of the physical study. That last number is zero.
- **Disconnect.** Reopen an approved saved item. A new scan and a live request need a connection.
- **Ask for the real preview.** The demo shows state transitions only. Before entry, show an attributed result, upload and generation times, retry behaviour and remaining free access.

[Judge testing guide](../submission/judge-testing-instructions.md) · [Technical questions](../submission/judge-questions.md)
