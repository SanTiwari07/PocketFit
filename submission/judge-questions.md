# Questions for the technical demonstration

**Why would someone use this instead of a tape?**

A tape is an excellent baseline and a supported input. The proposed benefit is an inspectable measurement, a second-reading prompt and a record across several stalls. [Compare both approaches](../evaluation/comparison-protocol.md) before claiming it saves time.

**What if a shopper cannot lay the garment flat?**

Ask for a comparable measurement from the seller. Use manual mode or skip the photo check. The plane model assumes a flat garment on the same surface as the marker.

**Why four corners?**

They determine an image-to-plane homography given an ordered rectangle with known dimensions. Apply it to both endpoints and measure their distance. Four wrong corners can still fit exactly. Check real marker size, distortion, edges, stability and placement.

**Why no camera body scan?**

Two shoppers can have the same front width and different torso depths. A known fitting shirt or an entered tape reading makes the reference explicit. The fictional profiles have independently assigned measurements. No group performance was inferred.

**Can an approximate result cause a bad decision?**

Yes. Seven of 45 returned fresh simulated widths missed by more than 2 cm. Four actual simulated widths lay outside the proposed margins. Tape and a retake remain available. Show the misses beside the successful cases.

**How do you match a flat shirt to a person?**

Double the body-comparison chest width only, subtract measured circumference and propagate both margins. Against a favourite shirt compare flat widths directly. A threshold crossing prompts a recheck. Fit preferences are provisional.

**Where does Clothsy add value?**

Its intended role is to preview a specific garment on the consenting shopper after comparison. The server code supports two uploads, a job, polling and private delivery. Local tests have exercised the documented interface. Six live try-ons have completed with AI-generated people. Clothsy’s part took about 17 to 20 seconds each. In two of them, both with the same long kurti, the check found that other clothing had changed. The first showed the jeans removed. The server now [discards such results](../backend/src/guard.rs) before anyone sees them. It compares colours, so it can miss a change or hide a good image.

**Why keep measurements away from generated pixels?**

A generated pose and drape need not preserve distances. The optional guidance panel reads the same fit result. It never claims to locate an exact hem or tight spot on an image.

**What limits repeated spending?**

The service checks a private code, session, matching inputs, local SQLite allowance and a separate key balance. It reserves before uploading, reuses the same idempotency key on a permitted retry, counts uncertain outcomes conservatively and protects 30 judge credits. Temporary reuse needs explicit consent.

**What if a result is deleted?**

A saved item can be removed locally. Clear-all also requests server session cleanup. Uploaded files and 90-day review copies have their own provider policy. A private link expiring does not erase the provider’s copy.

**What is original here?**

Reference-based measurement and virtual try-on already exist. The testable claim is that reviewing scale, correcting one value, seeing when uncertainty matters and comparing two real-world candidates helps a shopper decide. [Prior art](../research%20work/competitor-and-prior-art-audit.md).
