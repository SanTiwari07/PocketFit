# PocketFit research notes

[Read the dossier](PocketFit_Research_Dossier.pdf) · [Inspect the claim register](source-register.csv) · [Read the product decision](product-differentiation-and-upgrade-decisions.md)

Team Peach · Checked 21 December 2026 UTC. Public source dates, evidence types, claims, caveats and product actions are kept separately in the CSV. An undated page has an access date only. Documentation describes declared behaviour. The result of executing an HTTP contract against a local test double establishes no live entitlement or performance.

## Start with the decision

- [A top at a market stall](product-differentiation-and-upgrade-decisions.md) compares alternative approaches.
- [User evidence](problem-user-research.md) includes a market with fitting rooms as counterevidence. [Prior art](competitor-and-prior-art-audit.md) limits novelty claims.
- [Event compliance](hackathon-rules-and-compliance.md), [sponsor and judging](sponsor-and-judging-intelligence.md) and a [skeptical review](judge-stress-test.md) separate a working prototype from an eligible entry.

## Inspect the method

- [Measurement definitions](body-and-garment-measurement.md) · [Reference sizes](reference-object-specifications.md) · [Projective calibration](computer-vision-and-calibration.md) · [Fit rules](fit-engine-and-uncertainty.md)
- [Architecture and hosting](model-stack-and-free-infrastructure.md) · [Provider contract](clothsy-api-contract.md) · [Data handling and licences](privacy-consent-and-licensing.md)
- [Evaluation and future study](evaluation-methodology.md) · [Raw synthetic record](../../evaluation/synthetic/validation/) · [Questions that could change the decision](assumptions-and-open-questions.md)

## Rebuild the publication

These Markdown files and the CSV are the sources. The [typesetting script](../../frontend/scripts/dossier.mjs) uses the local project fonts, [illustrations](../../frontend/scripts/figures.mjs), [system diagram](../submission/architecture-diagram.svg) and bundled examples. The [pitch](../submission/one-page-pitch.md) shares the same rendering checks. No external service is called to typeset them.

```sh
cd frontend
npm ci
npx playwright install chromium
npm run dossier
cd ..
python scripts/check_publications.py
```

The optional last step requires PyMuPDF and Pillow. It checks page bounds, links, source coverage and text, then renders every page and a review sheet under the ignored `tmp/publications` directory. Inspect those sheets after layout or font changes. The dossier is a dated release record. Check the official rules, terms, quotas and service status again before submitting.
