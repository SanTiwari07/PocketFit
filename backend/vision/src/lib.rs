//! Local, bounded flat-top measurements. All points are in the oriented input frame.
//! The chest line is flat width. Circumference conversion belongs to the fit engine.

mod garment;
mod geometry;
mod landmarks;
mod mask;
mod reference;

use geometry::{Plane, Vec2, inside};
use image::RgbImage;
use mask::Preview;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::fmt;

pub type Point = [f64; 2];
pub type Line = [Point; 2];
pub type Corners = [Point; 4];

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Lines {
    pub chest: Line,
    pub shoulder: Line,
    pub length: Line,
    pub sleeve: Line,
}

impl Lines {
    fn all(&self) -> [Line; 4] {
        [self.chest, self.shoulder, self.length, self.sleeve]
    }

    fn validate(&self, frame: Point) -> Result<(), VisionError> {
        for [a, b] in self.all() {
            if !inside(a, frame, 0.0) || !inside(b, frame, 0.0) {
                return Err(VisionError("Keep each measurement point inside the photo."));
            }
            if a.minus(b).length() < 2.0 {
                return Err(VisionError(
                    "Place each pair of points on opposite ends of the measurement.",
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
pub struct Dimensions {
    pub chest: Option<f64>,
    pub shoulder: Option<f64>,
    pub length: Option<f64>,
    pub sleeve: Option<f64>,
}

impl From<[Option<f64>; 4]> for Dimensions {
    fn from([chest, shoulder, length, sleeve]: [Option<f64>; 4]) -> Self {
        Self {
            chest,
            shoulder,
            length,
            sleeve,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scan {
    pub width: u32,
    pub height: u32,
    pub corners: Option<Corners>,
    pub lines: Lines,
    pub measurements: Dimensions,
    pub uncertainty: Dimensions,
    pub confidence: String,
    pub warnings: Vec<String>,
    pub cutout: Option<String>,
    pub diagnostics: Map<String, Value>,
}

/// User-correctable failure. Messages never include data from an uploaded image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VisionError(&'static str);

impl fmt::Display for VisionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for VisionError {}

/// Analyze one in-memory RGB photograph. No personal data, network or file access.
pub fn analyze(
    image: &RgbImage,
    reference: &str,
    category: &str,
    tilt: Option<f64>,
    corners: Option<Corners>,
    lines: Option<Lines>,
) -> Result<Scan, VisionError> {
    let (width, height) = image.dimensions();
    if width.min(height) < 128 || width.max(height) > 8192 || width * height > 12_000_000 {
        return Err(VisionError(
            "Use a photo between 128 pixels and 12 megapixels.",
        ));
    }
    let size = match reference {
        "target" => [15.0, 10.0],
        "card" => [8.56, 5.398],
        "a4" => [29.7, 21.0],
        _ => return Err(VisionError("Select a supported reference.")),
    };
    if !matches!(category, "top" | "jacket") {
        return Err(VisionError("Select a top or jacket."));
    }
    if tilt.is_some_and(|value| !(0.0..=180.0).contains(&value)) {
        return Err(VisionError("Check the camera angle."));
    }
    let frame = [f64::from(width), f64::from(height)];
    if let Some(edits) = lines {
        edits.validate(frame)?;
    }
    let manual = corners
        .map(|p| Plane::calibrate(p, size, frame))
        .transpose()?;
    if let Some(plane) = manual {
        reference::check_reference(image, plane)?;
    }
    let preview = Preview::new(image);
    let mut warnings = Vec::new();
    let found =
        reference::detect(image, &preview, size, frame).map(|plane| plane.stabilize(frame, tilt));
    // Dragging a garment handle also sends the original corners back. Preserve
    // their automatic tolerance unless the user moved a corner.
    let corrected = manual.is_some_and(|p| {
        found.is_err()
            || found.is_ok_and(|auto| {
                auto.corners
                    .iter()
                    .zip(p.corners)
                    .any(|(a, b)| a.minus(b).length() > 0.1)
            })
    });
    let calibration = if corrected {
        manual
    } else {
        match found {
            Ok(plane) => Some(plane),
            Err(message) => {
                warnings.push(message.to_string());
                None
            }
        }
    };
    let mask_corners = calibration.map(|p| p.corners);
    let locate = |g: &garment::Garment| landmarks::locate(&preview, &g.contour, calibration);
    let mut garment = garment::segment(&preview, mask_corners, false);
    let mut auto = garment.as_ref().and_then(locate);
    if auto.is_some_and(|lines| !landmarks::consistent(lines, calibration)) {
        // One bounded attempt to reconnect low-contrast fabric. Neither the
        // original nor the retry may supply a cutout with contradictory lines.
        warnings.push(
            "The fabric pattern may break up the outline. Check the full garment and all points."
                .into(),
        );
        garment = garment::segment(&preview, mask_corners, true);
        auto = garment
            .as_ref()
            .and_then(locate)
            .filter(|&lines| landmarks::consistent(lines, calibration));
    }
    if let Some(warning) = garment.as_ref().and_then(|g| g.warning) {
        warnings.push(warning.to_string());
    }
    if auto.is_none() {
        warnings.push(
            "No clear top outline. Check the points manually or use a plain, contrasting surface."
                .into(),
        );
    }
    let edited = lines.is_some();
    let point = |x, y| [x * f64::from(width), y * f64::from(height)];
    let guide = Lines {
        chest: [point(0.25, 0.4), point(0.75, 0.4)],
        shoulder: [point(0.29, 0.16), point(0.71, 0.16)],
        length: [point(0.59, 0.1), point(0.59, 0.9)],
        sleeve: [point(0.71, 0.16), point(0.89, 0.32)],
    };
    let lines = lines.or(auto).unwrap_or(guide);
    let mut scan = Scan {
        width,
        height,
        corners: calibration.map(|p| p.corners),
        lines,
        measurements: Dimensions::default(),
        uncertainty: Dimensions::default(),
        confidence: "low".into(),
        warnings,
        cutout: None,
        diagnostics: Map::new(),
    };
    scan.diagnostics.insert("tilt_deg".into(), json!(tilt));
    scan.diagnostics
        .insert("reference".into(), json!(reference));
    scan.diagnostics.insert(
        "calibration".into(),
        json!(match (corrected, calibration) {
            (true, _) => "manual",
            (_, Some(_)) => "detected",
            _ => "missing",
        }),
    );
    scan.diagnostics.insert(
        "landmarks".into(),
        json!(match (edited, auto) {
            (true, _) => "manual",
            (_, Some(_)) => "outline",
            _ => "guide",
        }),
    );
    if let Some(g) = garment {
        scan.diagnostics
            .insert("foreground_fraction".into(), json!(round(g.area)));
        if auto.is_some() {
            scan.cutout = g.cutout;
        }
    }
    if let Some(plane) = calibration {
        scan.diagnostics
            .insert("px_per_cm".into(), json!(round(plane.px_per_cm)));
        scan.diagnostics
            .insert("perspective".into(), json!(round(plane.perspective)));
        scan.diagnostics.insert(
            "stabilization_px".into(),
            json!(plane.stabilization_px.map(round)),
        );
        let edge_contrast = reference::edge_contrast(image, plane);
        scan.diagnostics
            .insert("edge_contrast".into(), json!(round(edge_contrast)));
        scan.diagnostics.insert(
            "short_side_px".into(),
            json!(round(plane.px_per_cm * size[1])),
        );
        if edge_contrast < 20.0 {
            scan.warnings.push(
                "Reference edges look faint or blurred. Refocus and check the corners.".into(),
            );
        }
        // An unsafe, clipped or ambiguous silhouette may provide starting
        // handles, but never promotes its own measurements without review.
        if edited || scan.cutout.is_some() {
            let corroborating = found.ok().filter(|p| corrected && p.near(&plane));
            // The editor returns all points together. Moving one handle must
            // neither validate untouched guides nor reduce another zone's error.
            let placements = std::array::from_fn(|i| {
                let line = lines.all()[i];
                let near = |other: Line| {
                    line.iter()
                        .zip(other)
                        .all(|(a, b)| a.minus(b).length() < 0.1)
                };
                if near(guide.all()[i]) {
                    Placement::Guide
                } else if !edited || auto.is_some_and(|a| near(a.all()[i])) {
                    if scan.cutout.is_none() {
                        Placement::Guide
                    } else {
                        Placement::Outline
                    }
                } else {
                    Placement::Edited
                }
            });
            assess(&mut scan, plane, tilt, corrected, placements, corroborating)?;
        }
    }
    Ok(scan)
}

fn round(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

#[derive(Clone, Copy, PartialEq)]
enum Placement {
    Guide,
    Outline,
    Edited,
}

fn assess(
    scan: &mut Scan,
    plane: Plane,
    tilt: Option<f64>,
    corrected: bool,
    placements: [Placement; 4],
    corroborating: Option<Plane>,
) -> Result<(), VisionError> {
    let mut measurements = [None; 4];
    let mut uncertainty = [None; 4];
    let mut sensitivity: f64 = 0.0;
    let limits = [12.0..=150.0, 5.0..=120.0, 5.0..=200.0, 1.0..=150.0];
    let mut max_scale_error: f64 = 0.0;
    let mut unstable = false;
    let angle = tilt.unwrap_or_default();
    let short_side = plane.px_per_cm * plane.size[1];
    let mismatch = plane.axis_mismatch([f64::from(scan.width) / 2.0, f64::from(scan.height) / 2.0]);
    scan.diagnostics
        .insert("axis_mismatch_pct".into(), json!(round(mismatch * 100.0)));
    // At 50 px, a one-pixel error spans 2% of the reference before any
    // extrapolation. Reject perspective estimates below this sampling floor.
    if short_side < 50.0 && (plane.perspective > 1.05 || angle > 6.0) {
        scan.warnings.push("The reference is too small at this angle. Try a blank A4 sheet or confirm with a tape.".into());
        return Ok(());
    }
    if mismatch > 0.04 {
        scan.warnings.push("The scale is inconsistent across the frame. Avoid wide angle, keep the camera level and retake with A4 or use a tape.".into());
        return Ok(());
    }
    let mut large_drift = false;
    for (i, line) in scan.lines.all().into_iter().enumerate() {
        if placements[i] == Placement::Guide {
            continue;
        }
        let edited = placements[i] == Placement::Edited;
        let (distance, rate) = plane.measure(line);
        sensitivity = sensitivity.max(rate);
        // Keep the user's geometry authoritative. If the detector found the
        // same target, its own uncertainty plus measured disagreement gives
        // another estimate of scale risk, without silently moving a handle.
        let corner_error = if corrected {
            let manual_error = 1.5 * rate;
            corroborating.map_or(manual_error, |other| {
                let (auto, derivative) = other.measure(line);
                manual_error
                    .min((auto - distance).abs() + 0.35 * derivative)
                    .max(0.35 * rate)
            })
        } else {
            0.35 * rate
        };
        // Compare to a constant scale at the marker. Strong extrapolation can
        // be real perspective or distortion, which four points cannot resolve.
        let approximate = line[0].minus(line[1]).length() / plane.px_per_cm;
        let drift = (distance - approximate).abs();
        large_drift |= drift > 0.15 * distance;
        let allowance = if drift > 0.15 * distance {
            0.5 * drift
        } else {
            0.0
        };
        let scale_error = corner_error.max(allowance).max(mismatch * distance);
        max_scale_error = max_scale_error.max(scale_error);
        if !rate.is_finite() || scale_error > 8.0 || scale_error > (0.18 * distance).max(2.0) {
            unstable = true;
            continue;
        }
        if !limits[i].contains(&distance) {
            if !edited {
                unstable = true;
                continue;
            }
            return Err(VisionError(
                "This measurement is outside the supported range. Check the scale and endpoints.",
            ));
        }
        let placement = if edited {
            3.0 / plane.px_per_cm
        } else {
            [0.65, 1.4, 1.1, 1.6][i]
        };
        let error = scale_error + placement + distance * (angle - 6.0).max(0.0) * 0.001;
        measurements[i] = Some(round(distance));
        uncertainty[i] = Some(round(error.max(0.5)));
    }
    scan.diagnostics
        .insert("sensitivity_cm_per_px".into(), json!(round(sensitivity)));
    scan.measurements = measurements.into();
    scan.uncertainty = uncertainty.into();
    if large_drift || mismatch > 0.02 {
        scan.warnings.push(
            "Scale varies across the photo. Avoid wide angle and confirm with a tape.".into(),
        );
    }
    if angle > 10.0 || plane.skew > 0.2 || plane.perspective > 1.4 {
        scan.warnings
            .push("The camera may be tilted. Retake directly overhead.".into());
    }
    if unstable {
        scan.warnings.push("Some measurements are too sensitive to corner placement. Try a blank A4 sheet or confirm with a tape.".into());
    } else if plane.px_per_cm * plane.size[1] < 55.0 || max_scale_error > 2.0 {
        scan.warnings.push(
            "Small corner changes affect the result. Try a blank A4 sheet or confirm with a tape."
                .into(),
        );
    }
    if scan.warnings.is_empty() {
        scan.confidence = "medium".into();
    }
    Ok(())
}
