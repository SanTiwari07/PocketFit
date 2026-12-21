//! Plain-backdrop segmentation, independent of the camera's colour balance.
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use image::codecs::jpeg::JpegEncoder;
use image::{Rgb, RgbImage};

use crate::geometry::{Vec2, edges};
use crate::mask::Preview;
use crate::{Corners, Point};

pub(crate) struct Garment {
    pub contour: Vec<Point>,
    pub cutout: Option<String>,
    pub area: f64,
    pub warning: Option<&'static str>,
}

/// Separate foreground from backdrop with a bounded Otsu threshold. Estimate
/// contrast relative to local background rather than absolute fabric brightness.
fn threshold(preview: &Preview) -> u8 {
    let mut histogram = [0_usize; 256];
    for &v in &preview.contrast {
        histogram[v as usize] += 1;
    }
    let n = preview.contrast.len();
    let total = histogram
        .iter()
        .enumerate()
        .map(|(v, c)| v * c)
        .sum::<usize>();
    let mut low = 0;
    let mut moment = 0;
    let mut best = (0.0, 0);
    for (v, count) in histogram.into_iter().enumerate() {
        low += count;
        moment += v * count;
        if low == 0 || low == n {
            continue;
        }
        let contrast = moment as f64 / low as f64 - (total - moment) as f64 / (n - low) as f64;
        let score = low as f64 * (n - low) as f64 * contrast * contrast;
        if score > best.0 {
            best = (score, v as u8);
        }
    }
    best.1.max(preview.noise.saturating_add(7)).clamp(13, 95)
}

fn reference_mask(preview: &Preview, corners: Option<Corners>) -> Vec<u8> {
    let mut excluded = vec![0; preview.width * preview.height];
    let Some(corners) = corners else {
        return excluded;
    };
    let q = corners.map(|p| preview.local(p));
    let sides = edges(q);
    let winding = sides[0].cross(sides[1]).signum();
    let normals = sides.map(|e| e.unit().normal().times(winding));
    let min = q
        .into_iter()
        .fold([f64::INFINITY; 2], |a, b| [a[0].min(b[0]), a[1].min(b[1])]);
    let max = q
        .into_iter()
        .fold([0.0_f64; 2], |a, b| [a[0].max(b[0]), a[1].max(b[1])]);
    // Include a small safety margin around the entire physical reference.
    for y in (min[1] - 4.0) as usize..((max[1] + 5.0) as usize).min(preview.height) {
        for x in (min[0] - 4.0) as usize..((max[0] + 5.0) as usize).min(preview.width) {
            let p = [x as f64, y as f64];
            if (0..4).all(|i| p.minus(q[i]).dot(normals[i]) >= -3.0) {
                excluded[y * preview.width + x] = 1;
            }
        }
    }
    excluded
}

/// Flood only the exterior, so plackets, printed graphics and holes in the colour
/// threshold do not become false sleeve or waist edges.
fn filled(preview: &Preview, region: &[usize]) -> Vec<u8> {
    let w = preview.width;
    let h = preview.height;
    let mut mask = vec![0; w * h];
    let mut stack = Vec::new();
    for &i in region {
        mask[i] = 1;
    }
    for y in 0..h {
        stack.extend([y * w, y * w + w - 1]);
    }
    for x in 0..w {
        stack.extend([x, (h - 1) * w + x]);
    }
    while let Some(i) = stack.pop() {
        if mask[i] != 0 {
            continue;
        }
        mask[i] = 2;
        if !i.is_multiple_of(w) && mask[i - 1] == 0 {
            stack.push(i - 1);
        }
        if i % w != w - 1 && mask[i + 1] == 0 {
            stack.push(i + 1);
        }
        if i >= w && mask[i - w] == 0 {
            stack.push(i - w);
        }
        if i < w * (h - 1) && mask[i + w] == 0 {
            stack.push(i + w);
        }
    }
    for v in &mut mask {
        *v = u8::from(*v != 2);
    }
    mask
}

fn cutout(preview: &Preview, mask: &[u8], bounds: [usize; 4]) -> Option<String> {
    let [left, top, right, bottom] = bounds;
    let pad = 12;
    let mut photo = RgbImage::from_pixel(
        (right - left + 1 + 2 * pad) as u32,
        (bottom - top + 1 + 2 * pad) as u32,
        Rgb([255; 3]),
    );
    for y in top..=bottom {
        for x in left..=right {
            if mask[y * preview.width + x] != 0 {
                photo.put_pixel(
                    (x - left + pad) as u32,
                    (y - top + pad) as u32,
                    *preview.image.get_pixel(x as u32, y as u32),
                );
            }
        }
    }
    // Encode from RGB pixels only. Never forward the source file or its metadata.
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, 91)
        .encode_image(&photo)
        .ok()?;
    Some(format!("data:image/jpeg;base64,{}", STANDARD.encode(jpeg)))
}

pub(crate) fn segment(
    preview: &Preview,
    corners: Option<Corners>,
    reconnect: bool,
) -> Option<Garment> {
    let w = preview.width;
    let h = preview.height;
    let excluded = reference_mask(preview, corners);
    let threshold = threshold(preview);
    let mask = |minimum| {
        preview
            .contrast
            .iter()
            .zip(&excluded)
            .map(|(&v, &blocked)| u8::from(v > minimum && blocked == 0))
            .collect()
    };
    let mut regions = preview.components(preview.close(mask(threshold), 2), 12);
    let mut striped = false;
    // On a light table a striped top may appear as many disjoint parallel bands.
    // Try a larger closing only if the main region failed to collect most colour.
    if reconnect
        || (regions.len() >= 4
            && regions[1..].iter().map(Vec::len).sum::<usize>() > regions[0].len() / 2)
    {
        let weak = preview.noise.saturating_add(7).clamp(18, 36);
        let mut low_contrast = preview.edges();
        for ((bit, &v), &excluded) in low_contrast
            .iter_mut()
            .zip(&preview.contrast)
            .zip(&excluded)
        {
            *bit = u8::from((*bit != 0 || v > weak) && excluded == 0);
        }
        regions = preview.components(preview.close(low_contrast, 8), 2);
        striped = true;
    }
    let region = regions.first()?;
    if region.len() < w * h / 30 {
        return None;
    }
    let body = filled(preview, region);
    let mut area = 0;
    let mut x0 = w;
    let mut y0 = h;
    let mut x1 = 0;
    let mut y1 = 0;
    let mut contour = Vec::new();
    let mut overlap = false;
    for (i, &v) in body.iter().enumerate() {
        if v == 0 {
            continue;
        }
        area += 1;
        let (x, y) = (i % w, i / w);
        x0 = x0.min(x);
        x1 = x1.max(x);
        y0 = y0.min(y);
        y1 = y1.max(y);
        overlap |= excluded[i] != 0;
        if x == 0
            || y == 0
            || x == w - 1
            || y == h - 1
            || body[i - 1] == 0
            || body[i + 1] == 0
            || body[i - w] == 0
            || body[i + w] == 0
        {
            contour.push(preview.point(i));
        }
    }
    let area = area as f64 / (w * h) as f64;
    if !(0.045..=0.85).contains(&area) || contour.len() < 48 {
        return None;
    }
    let unsafe_mask = if x0 == 0 || y0 == 0 || x1 == w - 1 || y1 == h - 1 {
        Some("Part of the garment may be cropped. Leave a gap on every side.")
    } else if overlap {
        Some("Move the reference beside the garment, leaving a clear gap.")
    } else if regions.get(1).is_some_and(|r| r.len() > region.len() / 5) {
        Some("More than one object found. Capture just one garment.")
    } else if preview.noise > 45 || contour.len() > 8 * (w + h) {
        Some("The outline is uneven. Smooth folds and use a plain backdrop.")
    } else {
        None
    };
    let warning = unsafe_mask
        .or(striped
            .then_some("The fabric blends into the background. Verify all four measurements."));
    let permitted = corners.is_some() && unsafe_mask.is_none();
    let cutout = if permitted {
        cutout(preview, &body, [x0, y0, x1, y1])
    } else {
        None
    };
    Some(Garment {
        contour,
        cutout,
        area,
        warning,
    })
}
