# From four corners to centimetres

**VERIFIED** · A planar homography relates the camera image to coordinates on a flat surface. Use this model only for the part of the scene sharing the reference plane. The [Rust implementation](../../backend/vision/src/geometry.rs) works directly on points. [V1](https://docs.opencv.org/4.13.0/d9/dab/tutorial_homography.html)

<!-- geometry -->

## Measurement

Match four corners in perimeter order, starting on a long edge, to (0, 0), (W, 0), (W, H), (0, H) in cm. Write the image point as p = (x, y, 1). If (u, v, w) = T p, its plane coordinate is q = (u/w, v/w). A segment measures the Euclidean distance between its two transformed endpoints.

Four points can fit exactly even when they describe a wrong object. Check physical side lengths, aspect, convexity, extrapolation and corner order. Distortion bends straight lines. A lifted garment sits on another plane. Neither failure is repaired by a zero residual at the four corners. A centred pinhole consistency test can flag some suspect projections, but actual device intrinsics remain unknown. [V5](https://docs.opencv.org/4.13.0/d9/d0c/group__calib3d.html)

## Detection and recovery

The [mask](../../backend/vision/src/mask.rs) estimates background colour from corners, finds connected regions and fits marker sides using original-pixel gradients. The [garment pass](../../backend/vision/src/garment.rs) removes the reference, closes small gaps, fills holes and identifies a candidate outline. The [landmark pass](../../backend/vision/src/landmarks.rs) looks for underarm bends, shoulders, a hem and a cuff.

For each dimension, perturb the eight corner coordinates by ±0.5 px and combine finite differences to estimate sensitivity in cm/px. Add placement and tilt allowances. Reject unstable results and ambiguous cutouts. The confidence ceiling for a photo is medium. See the [exact safeguards](../../backend/vision/README.md).

**INFERENCE** · A larger, well-separated reference should limit error amplification. A mask initialized by the user, as in GrabCut, is another option for busy scenes. It adds an interaction and still needs inspection. Retain a tape fallback. [V2](https://docs.opencv.org/4.5.3/d8/d83/tutorial_py_grabcut.html)
