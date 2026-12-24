# What each line measures

Use a closed, unwrinkled top or jacket with visible seams. Prefer matched construction. A raglan sleeve, large drop shoulder, cape or very curved hem can make endpoints undefined. Leave those zones unknown.

| Line | Definition | Principal failure |
|---|---|---|
| Chest | Flat underarm width, about 1 cm below the armholes | Pattern may split the torso or a sleeve may merge into it |
| Shoulder | Shoulder seam tip to seam tip | Dropped or seamless cuts |
| Length | High shoulder to bottom hem | Cuffs extending lower than a cropped body |
| Sleeve | One outer shoulder to cuff | Bent sleeves and hidden seams |

## Order of operations

The [geometry module](../../backend/vision/src/geometry.rs) maps ordered marker points to real dimensions. Estimate an image-to-plane homography and divide each projected point by its homogeneous third coordinate. Use the Euclidean distance between mapped endpoints. Transform points, avoiding a full enlarged image. A stable near-similarity can suppress corner noise under the [stated constraints](../../backend/vision/README.md).

The [outline pass](../../backend/vision/src/garment.rs) masks the reference and checks contrast and connected regions. [Landmarks](../../backend/vision/src/landmarks.rs) use central hem support, inward bends and a shoulder search centred on the upper torso. Inconsistent lines trigger one retry for low-contrast pattern gaps. After failure skip automatic values and the cutout. The editor can still offer guide points.

## Review order

1. Confirm marker type, physical dimensions and visible edges. Reject wrong prints even if the rectangle looks exact.
2. Correct corners first, then check where every line meets fabric. Leave no endpoints on shadows. Apply edits to refresh sensitivity and margins.
3. Check the generated cutout independently. Retake if the marker, scene or a partial garment remains. Manual dimensions cannot clean an image.
4. Confirm doubtful values with a tape. Margins are provisional. A wide-angle view can violate the model even with four perfectly fitted corners.

[Mathematical notes](../research/computer-vision-and-calibration.md) · [Pattern regression](../../fixtures/striped-jacket.jpg) · [Physical study](../../evaluation/README.md#future-physical-study)
