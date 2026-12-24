# Flat-garment measurement

This Rust library accepts an oriented RGB image in memory. It reads no files and makes no network requests. The server handles consent, size limits, decoding, session ownership and expiration. A separate local executable reads synthetic evaluation images.

## Capture contract

Lay a closed, smooth top or jacket flat on a plain contrasting surface. Keep the collar at the top and both sleeves visible. Aim straight down. Place one blank reference **beside** the garment with a clear gap on the same plane. A reference on top of a thick garment introduces a height difference. Avoid wide-angle lenses, raised edges and heavy shadows.

| Setting | What to mark | Physical dimensions |
| --- | --- | --- |
| `target` | Outside of the black border on the [printable marker](../../frontend/public/pocketfit-target.pdf) | 15 × 10 cm after checking both sides with a ruler |
| `a4` | Four outer corners of a blank A4 sheet | 29.7 × 21 cm |
| `card` | Intersection of the four straight edges of a blank ID-1 size rectangle | 8.56 × 5.398 cm |

Never use a payment card or personal ID. Prefer the larger rectangles. The application can reject obvious aspect and border mismatches, but a scaled photocopy can have a perfect aspect ratio. Verify the real dimensions.

## How it works

- [Preview and masks](src/mask.rs) limit the working image to a 1,024 px long edge. A background estimate interpolates median corner colours. Local colour difference, edges and connected components provide candidates.
- [Reference detection](src/reference.rs) proposes four diagonal extremes along each region's principal axes. It samples gradients on the original photograph, fits each side away from rounded tips, intersects adjacent lines and checks the printed frame. Multiple plausible rectangles require a manual choice.
- [Geometry](src/geometry.rs) checks finite coordinates, winding, aspect, edge lengths, angles and extrapolation across the full image. An analytic homography maps the four corners to a rectangle in cm. Only points are transformed, avoiding a potentially enormous image warp. If automatic corners agree with a rotated, uniformly scaled rectangle within 0.707 px RMS and 1.2% of the short side, that constrained fit reduces noise. A level reading over 6° disables that stabilization. User corrections keep their own geometry.
- [Segmentation](src/garment.rs) masks the reference, separates the largest garment using a contrast threshold, closes small gaps and fills enclosed holes. A second pass recovers low-contrast patterns. A clipped or ambiguous mask, overlap, missing reference or unsupported outline prevents a cutout. JPEG output is encoded from pixels against white. Review it before use.
- [Landmarks](src/landmarks.rs) orient the contour by its hem, seek the inward underarm bends and follow the shoulder and cuff contours. The chest line is **flat width just below the arms**. Shoulder spans the seam tips, length runs from high shoulder to hem and sleeve follows the outer shoulder to cuff. These are starting points for editing. Both categories share the same upper-body landmarks. Collars, dropped shoulders, curves and folds can move them.

## Interpreting numbers

A four-point transform can reproduce all four input corners even when they are wrong. [The measurement policy](src/lib.rs) independently perturbs each x and y by ±0.5 px and computes the norm of the eight finite differences for each dimension. This estimates local sensitivity in cm per pixel at the garment.

The reported half-width is a **provisional error budget**. It combines that sensitivity with assumed corner error (0.35 px automatically, 1.5 px for a correction), endpoint allowance and a tilt penalty above 6°. When both methods locate the same marker, the automatic error plus their disagreement may narrow the manual bound. The automatic endpoint allowances for chest, shoulder, length and sleeve are 0.65, 1.4, 1.1 and 1.6 cm. Edited endpoints use 3 px at the local reference scale. All half-widths have a 0.5 cm floor. These parameters need physical calibration. Reported confidence never exceeds medium.

The system withholds projective measurements for references below 50 px on the short side when projection varies appreciably across the image or the phone reports over 6° tilt. It also withholds a line when estimated scale error exceeds 8 cm or the larger of 2 cm and 18% of its length. A null dimension means the user should review the points, retake with a larger reference or enter a tape measurement. None of these checks detect all folds, lens distortion or off-plane placement.

## Additional checks after the eight-cut challenge

Sleeve cuffs can hang below a short torso. The orientation pass estimates a supporting line at the centre, follows the connected hem and ignores separated cuffs. The shoulder search is then recentered on the underarms. This avoids using flared hem width to locate shoulder seams. A descending collar edge must precede the shoulder slope before the high point is lowered. [Original failures](../../evaluation/baseline/README.md) and [updated results](../../evaluation/synthetic/challenge/summary.csv) use the same synthetic designs.

The camera check assumes square pixels and a centred pinhole, similar to the [calibration model](https://docs.opencv.org/4.13.0/d9/d0c/group__calib3d.html). At the optical centre, two directions parallel and perpendicular to the inverse homography’s depth gradient should remain orthogonal on the plane. The parallel one has an extra depth component and should be at least as long. The implementation combines the normalized dot product and any relative shortening by Euclidean norm. It skips this check for negligible gradients. Above 2% it warns, above 4% it withholds readings. Cropping can displace the principal point. This check can both miss distortion and reject good photos.

The error allowance uses the maximum of corner sensitivity error, mismatch times length, and half the disagreement with the marker’s constant scale if disagreement exceeds 15% of length. Placement and tilt are added afterwards. These are provisional safeguards. No lens parameters are fitted. Moving a line keeps other unchanged lines at their original allowance and leaves placeholder guides unmeasured.

## Patterned garments

A single stripe can resemble the torso if the intervening fabric blends into the table. In the rectified plane, the chest and shoulder directions must be nearly parallel (absolute unit cross product below 0.25), their centres must align within 20% of the chest width across the torso, and length must be nearly perpendicular to chest (absolute unit dot product below 0.30). A failed check triggers one attempt to reconnect low-contrast fabric. If both outlines fail, the scanner withholds automatic lines and the cutout. These checks catch some incomplete outlines. Asymmetric cuts can also fail them.

## Reproduce

Run from the repository root.

```sh
cargo test --manifest-path backend/Cargo.toml --locked -p pocketfit-vision
cargo clippy --manifest-path backend/Cargo.toml --locked -p pocketfit-vision --all-targets -- -D warnings
cargo build --manifest-path backend/Cargo.toml --locked --release -p pocketfit-vision
```

Pass UTF-8 newline-delimited JSON to `backend/target/release/pocketfit-vision` (add `.exe` on Windows). Each line produces one JSON response. Paths resolve from the caller’s working directory. Keep this file-based tool local and use only trusted fixtures.

```json
{"image_path":"fixtures/market-top.jpg","reference":"target","category":"top"}
{"image_path":"fixtures/jacket-a4.jpg","reference":"a4","category":"jacket"}
```

Optional `tilt`, `corners` and `lines` follow the [service contract](../../docs/planning/api-contracts.md). Corners are in perimeter order with the first segment along a long edge. Each point is an [x, y] pair in original, oriented pixels. The harness omits cutout bytes and reports `has_cutout`. It has no session or provider access.

See [synthetic study](../../evaluation/synthetic/README.md) for denominators, failed detections, wrong-reference probes and timing. The [physical study](../../evaluation/README.md) is a separate validation requirement.
