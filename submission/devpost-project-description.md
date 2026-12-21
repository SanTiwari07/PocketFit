# PocketFit

**Short description**

Compare a market find with a shirt you already love. Check the measurements, see when to reach for a tape and save two options before leaving the stall.

**Team Peach** · Sanskar Tiwari and Shambhavi Patil

**Track** · Try-On Commerce. We extend the purchase decision to a garment without a product page. A shopper’s own flat lay supplies the item, and a favourite shirt supplies the comparison.

## Inspiration

At a vintage stall, a tag marked M tells you little about the top in front of you. There may be no convenient changing room. A [vintage buying guide](https://www.collectorsweekly.com/articles/guest-column-the-ins-and-outs-of-buying-vintage-clothing/) suggests taking a tape, and [UNIQLO’s measurement guidance](https://faq-sg.uniqlo.com/articles/en_US/FAQ/Product-Measurement-Guidelines-SG) shows how to compare flat garments. We wanted to preserve that simple comparison, including when the shop is busy and you have a second shirt to consider.

## What it does

Start with the flat chest width of a favourite shirt or a body tape measurement. Lay a top or jacket beside a blank A4 sheet or a verified printable marker. Check the crop, move the measurement points and decide whether the estimate is good enough to use. If the possible difference crosses the preferred range, PocketFit asks you to remeasure. Replace just that value with a tape reading. Save both candidates on your device and compare their widths and margins.

A 52 cm favourite and a 53 cm candidate look close. With half a centimetre allowed on each tape reading, the candidate could be zero to two centimetres wider. A photograph can leave a much broader range. PocketFit makes that distinction visible.

## How we built it

Rust and Axum serve the web app and process images in memory. We fit a reference rectangle, map endpoints to a plane in centimetres, trace seams and estimate sensitivity to corner placement. Deterministic rules compare like dimensions and keep missing evidence visible. React and TypeScript handle consent, capture, edits and an IndexedDB closet. A service worker keeps the shell and saved items usable offline.

## How Clothsy fits

The optional style path is designed to send a reviewed cutout and one consenting adult portrait to Clothsy. A private server checks access and the credit reserve, starts an asynchronous job, polls it and preserves attribution. The appearance check is separate from physical fit. The shopper can still finish a comparison if generation is unavailable.

**Integration status** · We have exercised the adapter against a local test service. Event access and a genuine result are pending. The public build labels its demonstration clearly and produces no try-on image. This draft must be updated with actual evidence before submission.

## What was difficult

A sleeve hanging below a cropped jacket can look like the hem. A stripe can look like the whole torso. We preserved a 37.35 cm miss, checked agreement between independent lines and froze the revision before testing new shapes. [Prior scanners](https://www.thetailoredco.com/frequently-asked-questions/) already establish object-based scale. Our contribution is making the comparison, its uncertainty and a corrective action available together while shopping.

## What we tested

Of 72 fresh simulated captures, 38 chest widths were within 2 cm, seven missed by more and 27 had no reading. Among the 45 returns the mean absolute error was 0.90 cm. On a local Windows laptop the median sample-to-editor time was 217 ms across five emulated Chromium sessions. These figures describe synthetic geometry and local software. Physical garment accuracy, wearer comfort, live provider latency and purchase impact remain unverified.

## What comes next

Check the authorized service on a phone. Compare scans and corrections with blinded tape readings, then compare the time and decisions with a tape alone. Expand beyond tops and jackets only when their landmarks have been tested.

**Built with** · Rust, Axum, Tokio, image, SQLite, React, TypeScript, Vite, IndexedDB, Playwright, Python, NumPy and OpenCV for evaluation. No Python backend.

[Source and setup](https://github.com/SanTiwari07/PocketFit) · [Judge instructions](judge-testing-instructions.md) · [Actual screenshots](screenshots/) · [Evidence](evaluation-summary.md)
