//! Detect isolated rectangles and refine their four sides at full resolution.
use image::RgbImage;

use crate::geometry::{Plane, Vec2, edges, inside, ratio};
use crate::mask::{Preview, corner_seed};
use crate::{Corners, Point, VisionError};

fn sample(image: &RgbImage, p: Point) -> f64 {
    let [x, y] = p;
    let x = x.clamp(0.0, (image.width() - 1) as f64);
    let y = y.clamp(0.0, (image.height() - 1) as f64);
    let (a, b) = (x as u32, y as u32);
    let (c, d) = (
        (a + 1).min(image.width() - 1),
        (b + 1).min(image.height() - 1),
    );
    let luma = |x, y| {
        let [r, g, b] = image.get_pixel(x, y).0.map(f64::from);
        0.299 * r + 0.587 * g + 0.114 * b
    };
    let (dx, dy) = (x.fract(), y.fract());
    (1.0 - dy) * ((1.0 - dx) * luma(a, b) + dx * luma(c, b))
        + dy * ((1.0 - dx) * luma(a, d) + dx * luma(c, d))
}

/// A dark frame with a light interior distinguishes the printed target from
/// blank paper even when their apparent aspect ratios are similar. This is a
/// visual cross-check only. It cannot establish the scale of a printout.
pub(crate) fn check_reference(image: &RgbImage, plane: Plane) -> Result<(), VisionError> {
    let sides = edges(plane.corners);
    let winding = sides[0].cross(sides[1]).signum();
    let short = plane.px_per_cm * plane.size[1];
    let mut ink = 0;
    let mut plain = 0;
    for (i, side) in sides.iter().enumerate() {
        let normal = side.unit().normal().times(winding * short);
        for j in 0..12 {
            let point = plane.corners[i].plus(side.times(0.17 + 0.06 * f64::from(j)));
            let inward = |distance| sample(image, point.plus(normal.times(distance)));
            let edge = [0.015, 0.03, 0.045, 0.06, 0.075]
                .map(inward)
                .into_iter()
                .fold(f64::INFINITY, f64::min);
            let inner = inward(0.15);
            ink += usize::from(inner - edge > 55.0);
            plain += usize::from(inner > 130.0 && (inner - edge).abs() < 30.0);
        }
    }
    let printed = plane.size == [15.0, 10.0];
    if !printed && ink >= 24 {
        return Err(VisionError(
            "That looks like a printed frame. Select the printed target or use a blank reference.",
        ));
    }
    if printed && plain >= 34 && ink < 8 {
        return Err(VisionError(
            "Mark the outer black border of the printed target, or select a blank reference.",
        ));
    }
    Ok(())
}

/// Median luma step across the four edges. A low score alone cannot distinguish
/// blur from low contrast and should only be a capture-quality warning.
pub(crate) fn edge_contrast(image: &RgbImage, plane: Plane) -> f64 {
    let mut steps = [0.0; 48];
    for (i, side) in edges(plane.corners).iter().enumerate() {
        let normal = side.unit().normal();
        for j in 0..12 {
            let t = 0.17 + 0.06 * j as f64;
            let p = plane.corners[i].plus(side.times(t));
            steps[12 * i + j] =
                (sample(image, p.plus(normal)) - sample(image, p.minus(normal))).abs();
        }
    }
    steps.sort_unstable_by(f64::total_cmp);
    steps[24]
}

/// Subpixel centroid of a single gradient peak. Restrict the neighbourhood and
/// polarity so the inside edge of a printed border cannot shift its outside edge.
fn offset(
    image: &RgbImage,
    point: Point,
    normal: Point,
    radius: i32,
    printed: bool,
) -> Option<f64> {
    let at = |t| sample(image, point.plus(normal.times(t)));
    let mut best = (0.0, 0.0, 0.0);
    for i in -radius..=radius {
        let t = f64::from(i);
        let slope = at(t + 0.5) - at(t - 0.5);
        if printed && slope >= 0.0 {
            continue;
        }
        let weight = slope.abs() / (1.0 + (t / 2.5).powi(2));
        if weight > best.0 {
            best = (weight, t, slope);
        }
    }
    if best.2.abs() < 7.0 {
        return None;
    }
    let mut weighted = 0.0;
    let mut total = 0.0;
    for i in -4..=4 {
        let t = best.1 + f64::from(i) * 0.5;
        let weight = (best.2.signum() * (at(t + 0.5) - at(t - 0.5))).max(0.0);
        weighted += weight * t;
        total += weight;
    }
    Some(weighted / total)
}

struct Side {
    origin: Point,
    direction: Point,
}

fn fit_side(
    image: &RgbImage,
    start: Point,
    end: Point,
    radius: i32,
    printed: bool,
) -> Option<Side> {
    let direction = end.minus(start);
    let normal = direction.unit().normal();
    // Ignore rounded tips and use many edge samples to limit perspective error.
    let mut samples = Vec::with_capacity(64);
    for i in 0..64 {
        let t = 0.1 + 0.8 * f64::from(i) / 63.0;
        if let Some(shift) = offset(
            image,
            start.plus(direction.times(t)),
            normal,
            radius,
            printed,
        ) {
            samples.push((t, shift));
        }
    }
    let mut line = (0.0, 0.0);
    for tolerance in [2.4, 1.5, 1.2] {
        if samples.len() < 50 {
            return None;
        }
        let n = samples.len() as f64;
        let (mut sum_t, mut sum_v, mut sum_tt, mut sum_tv) = (0.0, 0.0, 0.0, 0.0);
        for &(t, v) in &samples {
            sum_t += t;
            sum_v += v;
            sum_tt += t * t;
            sum_tv += t * v;
        }
        let slope = (n * sum_tv - sum_t * sum_v) / (n * sum_tt - sum_t * sum_t);
        let intercept = (sum_v - slope * sum_t) / n;
        line = (intercept, slope);
        samples.retain(|&(t, v)| (v - (intercept + slope * t)).abs() <= tolerance);
    }
    if samples.len() < 50 {
        return None;
    }
    Some(Side {
        origin: start.plus(normal.times(line.0)),
        direction: direction.plus(normal.times(line.1)),
    })
}

fn refine(image: &RgbImage, corners: Corners, printed: bool) -> Option<Corners> {
    let short = edges(corners)
        .map(Vec2::length)
        .into_iter()
        .fold(f64::INFINITY, f64::min);
    if short < 16.0 {
        return None;
    }
    let radius = (short * 0.08).clamp(4.0, 16.0) as i32;
    let mut sides = Vec::with_capacity(4);
    for i in 0..4 {
        sides.push(fit_side(
            image,
            corners[i],
            corners[(i + 1) % 4],
            radius,
            printed,
        )?);
    }
    let mut result = corners;
    for i in 0..4 {
        let a = &sides[i];
        let b = &sides[(i + 3) % 4];
        let den = a.direction.cross(b.direction);
        if den.abs() < 1.0 {
            return None;
        }
        let t = b.origin.minus(a.origin).cross(b.direction) / den;
        result[i] = a.origin.plus(a.direction.times(t));
        if result[i].minus(corners[i]).length() > 2.0 * f64::from(radius) {
            return None;
        }
    }
    Some(result)
}

/// Search both colour and gradient components. Multiple plausible references
/// require manual selection, even when one is larger or nearer the centre.
pub(crate) fn detect(
    image: &RgbImage,
    preview: &Preview,
    size: Point,
    frame: Point,
) -> Result<Plane, &'static str> {
    let threshold = preview.noise.saturating_add(9).clamp(16, 60);
    let printed = size == [15.0, 10.0];
    let foreground = if printed {
        // Cut paper may leave a white margin. Detect black ink, not the paper.
        preview
            .image
            .pixels()
            .map(|p| u8::from(p[0].max(p[1]).max(p[2]) < 120))
            .collect()
    } else {
        preview
            .contrast
            .iter()
            .map(|&v| u8::from(v > threshold))
            .collect()
    };
    let mut chosen: Option<Plane> = None;
    for mask in [foreground, preview.edges()].into_iter().chain(
        // On a dim backdrop a small, blurred black line may disappear into
        // the table. Also try the white interior, still fitting the ink edge.
        printed.then(|| {
            preview
                .image
                .pixels()
                .map(|p| u8::from(p[0].min(p[1]).min(p[2]) > 208))
                .collect()
        }),
    ) {
        for region in preview.components(preview.close(mask, 1), 24) {
            if region.len() > preview.width * preview.height * 2 / 5 {
                continue;
            }
            let mut corners = corner_seed(preview, &region);
            if !corners.iter().all(|p| inside(*p, frame, 1.0)) {
                continue;
            }
            if ratio(corners) < 1.0 {
                corners.rotate_left(1);
            }
            if !(0.77..=1.25).contains(&(ratio(corners) * size[1] / size[0])) {
                continue;
            }
            let Some(points) = refine(image, corners, printed) else {
                continue;
            };
            let Ok(plane) = Plane::calibrate(points, size, frame) else {
                continue;
            };
            // Automatic selection is deliberately stricter than a reviewed correction.
            if plane.skew > 0.32 || check_reference(image, plane).is_err() {
                continue;
            }
            if let Some(prior) = chosen {
                let centre = |q: Corners| q[0].plus(q[2]).times(0.5);
                if centre(prior.corners).minus(centre(points)).length()
                    > plane.px_per_cm * size[1] * 0.25
                {
                    return Err("Several rectangles found. Mark the reference corners.");
                }
                // A printed reference may have nested contours. Use the outer border.
                if plane.px_per_cm <= prior.px_per_cm {
                    continue;
                }
            }
            chosen = Some(plane);
        }
    }
    chosen.ok_or("Mark the reference corners or retake with all four edges visible and in focus.")
}
