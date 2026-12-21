//! Procedural fixtures. No camera, filesystem, provider or physical accuracy claim.
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use image::{Rgb, RgbImage};
use pocketfit_vision::{Corners, Dimensions, Lines, Scan, analyze};

const BACKDROP: Rgb<u8> = Rgb([205, 194, 176]);
const INK: Rgb<u8> = Rgb([15, 15, 15]);
const PAPER: Rgb<u8> = Rgb([248, 248, 248]);
const FABRIC: Rgb<u8> = Rgb([33, 78, 138]);

fn rect(image: &mut RgbImage, left: u32, top: u32, w: u32, h: u32, colour: Rgb<u8>) {
    for y in top..(top + h).min(image.height()) {
        for x in left..(left + w).min(image.width()) {
            image.put_pixel(x, y, colour);
        }
    }
}

fn target(image: &mut RgbImage, left: u32, top: u32) {
    rect(image, left - 3, top - 3, 96, 66, PAPER);
    rect(image, left, top, 90, 60, INK);
    rect(image, left + 2, top + 2, 86, 56, PAPER);
    rect(image, left + 30, top + 30, 30, 1, INK);
}

fn top() -> RgbImage {
    // A symmetric flat top at six pixels/cm. Edges are piecewise linear per row.
    let mut photo = RgbImage::from_pixel(620, 520, BACKDROP);
    for y in 72..450 {
        let half = match y {
            72..101 => 48 + (y - 72) * 72 / 29,
            101..185 => 120 + (y - 101) * 96 / 84,
            185..245 => 216 - (y - 185) * 42 / 60,
            _ => 144,
        };
        rect(&mut photo, 258 - half, y, 2 * half, 1, FABRIC);
        if (209..245).contains(&y) {
            let gap = (y - 209) * 30 / 36;
            rect(&mut photo, 402, y, gap, 1, BACKDROP);
            rect(&mut photo, 114 - gap, y, gap, 1, BACKDROP);
        }
    }
    photo
}

fn fixture() -> RgbImage {
    let mut photo = top();
    target(&mut photo, 455, 324);
    photo
}

fn scan(photo: &RgbImage, reference: &str) -> Scan {
    analyze(photo, reference, "top", None, None, None).unwrap()
}

#[test]
fn measures_flat_width_and_excludes_marker_from_white_cutout() {
    let mut photo = fixture();
    // A repeatable small colour perturbation simulates sensor noise.
    for (i, p) in photo.pixels_mut().enumerate() {
        p.0 = p.0.map(|v| v + ((i * 17) % 5) as u8 - 2);
    }
    let result = scan(&photo, "target");
    let corners = result.corners.unwrap();
    assert!((corners[0][0] - 454.5).abs() < 0.5);
    assert!((corners[1][0] - 544.5).abs() < 0.5);
    let dims = result.measurements;
    assert!((dims.chest.unwrap() - 48.0).abs() < 0.6);
    assert!((dims.length.unwrap() - 63.0).abs() < 0.8);
    assert!((dims.shoulder.unwrap() - 40.0).abs() < 1.0);
    assert!((dims.sleeve.unwrap() - 21.26).abs() < 1.0);
    assert!(result.uncertainty.chest.unwrap() > 0.0);
    assert_eq!(result.diagnostics["landmarks"], "outline");
    let cutout = result.cutout.unwrap();
    let encoded = cutout.strip_prefix("data:image/jpeg;base64,").unwrap();
    let bytes = STANDARD.decode(encoded).unwrap();
    let jpeg = image::load_from_memory(&bytes).unwrap().into_rgb8();
    assert_eq!(jpeg.get_pixel(0, 0).0, [255; 3]);
    assert!(jpeg.get_pixel(jpeg.width() / 2, jpeg.height() / 2)[2] > 110);
    // The marker fits partly inside the crop rectangle. Check its location is blank.
    assert!(jpeg.get_pixel(jpeg.width() - 16, jpeg.height() - 92)[0] > 245);
    assert!(jpeg.pixels().all(|p| p[2] > 60));
}

#[test]
fn missing_cropped_and_ambiguous_reference_request_correction() {
    let mut cropped = top();
    target(&mut cropped, 568, 320);
    let mut ambiguous = fixture();
    target(&mut ambiguous, 460, 50);
    for image in [top(), cropped, ambiguous] {
        let result = scan(&image, "target");
        assert!(result.corners.is_none());
        assert!(result.cutout.is_none());
        assert_eq!(result.confidence, "low");
        assert_eq!(result.measurements, Dimensions::default());
        assert!(!result.warnings.is_empty());
    }
}

#[test]
fn refuse_selected_reference_mismatch_even_with_supplied_corners() {
    let mut paper = top();
    rect(&mut paper, 423, 288, 178, 126, PAPER);
    let blank = scan(&paper, "a4");
    assert!((blank.measurements.chest.unwrap() - 48.0).abs() < 1.0);
    for wrong in ["card", "target"] {
        assert!(scan(&paper, wrong).corners.is_none());
        assert!(analyze(&paper, wrong, "top", None, blank.corners, Some(blank.lines)).is_err());
    }
    let printed = fixture();
    let marked = scan(&printed, "target");
    for wrong in ["card", "a4"] {
        assert!(scan(&printed, wrong).corners.is_none());
        assert!(
            analyze(
                &printed,
                wrong,
                "top",
                None,
                marked.corners,
                Some(marked.lines)
            )
            .is_err()
        );
    }
}

#[test]
fn overlap_prevents_cutout_even_after_manual_selection() {
    let mut photo = top();
    target(&mut photo, 197, 289);
    let q = [
        [196.5, 288.5],
        [286.5, 288.5],
        [286.5, 348.5],
        [196.5, 348.5],
    ];
    let scan = analyze(&photo, "target", "top", None, Some(q), None).unwrap();
    assert!(scan.cutout.is_none());
    assert!(scan.warnings.iter().any(|w| w.contains("beside")));
}

#[test]
fn corrections_use_original_pixels_and_do_not_mutate_input() {
    let photo = fixture();
    let original = photo.clone();
    let initial = scan(&photo, "target");
    let mut edits = initial.lines;
    edits.chest[1][0] -= 12.0;
    let changed = analyze(
        &photo,
        "target",
        "top",
        Some(13.0),
        initial.corners,
        Some(edits),
    )
    .unwrap();
    assert_eq!(changed.lines, edits);
    assert_eq!(changed.diagnostics["calibration"], "detected");
    assert_eq!(changed.diagnostics["landmarks"], "manual");
    assert_eq!(changed.confidence, "low");
    assert!(changed.warnings.iter().any(|w| w.contains("tilt")));
    assert_eq!(changed.measurements.shoulder, initial.measurements.shoulder);
    let delta = initial.measurements.chest.unwrap() - changed.measurements.chest.unwrap();
    assert!((delta - 2.0).abs() < 0.02);
    assert_eq!(photo, original);
}

#[test]
fn manual_geometry_works_on_a_low_contrast_surface() {
    let image = RgbImage::from_pixel(600, 520, BACKDROP);
    let corners: Corners = [[320., 160.], [468.5, 160.], [468.5, 265.], [320., 265.]];
    let lines = Lines {
        chest: [[50., 190.], [290., 190.]],
        shoulder: [[70., 80.], [270., 80.]],
        length: [[210., 60.], [210., 375.]],
        sleeve: [[270., 80.], [330., 160.]],
    };
    let result = analyze(&image, "a4", "top", None, Some(corners), Some(lines)).unwrap();
    assert_eq!(
        result.measurements,
        Dimensions {
            chest: Some(48.),
            shoulder: Some(40.),
            length: Some(63.),
            sleeve: Some(20.),
        }
    );
    assert!(result.cutout.is_none());
    assert_eq!(result.confidence, "low");
}

#[test]
fn moving_one_line_does_not_confirm_placeholder_guides() {
    let photo = RgbImage::from_pixel(600, 520, BACKDROP);
    let corners: Corners = [[320., 160.], [468.5, 160.], [468.5, 265.], [320., 265.]];
    let mut guides = scan(&photo, "a4").lines;
    guides.chest = [[50., 190.], [290., 190.]];
    let result = analyze(&photo, "a4", "top", None, Some(corners), Some(guides)).unwrap();
    assert_eq!(
        result.measurements,
        Dimensions {
            chest: Some(48.),
            ..Dimensions::default()
        }
    );
    assert!(result.uncertainty.shoulder.is_none());
}

#[test]
fn untouched_lines_keep_their_outline_uncertainty() {
    let image = fixture();
    let original = scan(&image, "target");
    let mut edits = original.lines;
    edits.chest[1][0] -= 6.;
    let result = analyze(&image, "target", "top", None, original.corners, Some(edits)).unwrap();
    assert_eq!(result.uncertainty.length, original.uncertainty.length);
    assert_eq!(result.uncertainty.shoulder, original.uncertainty.shoulder);
    assert_eq!(result.uncertainty.sleeve, original.uncertainty.sleeve);
}

#[test]
fn a_wider_hem_does_not_push_the_shoulder_points_into_the_sleeves() {
    let mut image = fixture();
    for y in 246..450 {
        let half = 144 + 36 * (y - 246) / 204;
        rect(&mut image, 258 - half, y, 2 * half, 1, FABRIC);
    }
    let result = scan(&image, "target");
    assert!((result.measurements.chest.unwrap() - 48.).abs() < 1.);
    assert!((result.measurements.shoulder.unwrap() - 40.).abs() < 1.5);
}

#[test]
fn fragmented_stripes_cannot_become_a_spurious_narrow_torso() {
    let image = image::load_from_memory(include_bytes!("../../../fixtures/striped-jacket.jpg"))
        .unwrap()
        .into_rgb8();
    let result = analyze(&image, "target", "jacket", None, None, None).unwrap();
    assert_eq!(result.confidence, "low");
    assert!(result.warnings.iter().any(|s| s.contains("fabric")));
    assert!((result.measurements.chest.unwrap() - 53.551).abs() < 2.);
    assert!((result.measurements.shoulder.unwrap() - 49.011).abs() < 2.);
}

#[test]
fn low_cuffs_do_not_set_the_width_of_a_short_jacket() {
    let mut image = top();
    rect(&mut image, 46, 202, 29, 258, FABRIC);
    rect(&mut image, 441, 202, 29, 258, FABRIC);
    target(&mut image, 499, 340);
    let result = analyze(&image, "target", "jacket", None, None, None).unwrap();
    assert!((result.measurements.chest.unwrap() - 48.).abs() < 1.);
    assert!((result.measurements.length.unwrap() - 63.).abs() < 1.);
}

#[test]
fn reject_out_of_frame_non_finite_and_collapsed_edits() {
    let photo = fixture();
    let scan = scan(&photo, "target");
    for invalid in [
        [-1.0, 120.0],
        [620.0, 40.0],
        [f64::NAN, 0.0],
        scan.lines.chest[1],
    ] {
        let mut lines = scan.lines;
        lines.chest[0] = invalid;
        assert!(analyze(&photo, "target", "top", None, scan.corners, Some(lines)).is_err());
    }
    for tilt in [f64::INFINITY, -0.1, 181.0] {
        assert!(analyze(&photo, "target", "jacket", Some(tilt), None, None).is_err());
    }
    assert!(analyze(&photo, "unknown", "top", None, None, None).is_err());
    assert!(analyze(&photo, "a4", "trousers", None, None, None).is_err());
    assert!(analyze(&RgbImage::new(125, 140), "target", "top", None, None, None).is_err());
}

#[test]
fn preserve_perspective_when_the_level_signal_warns_against_stabilization() {
    let photo = fixture();
    let flat = scan(&photo, "target");
    assert!(flat.diagnostics["stabilization_px"].is_number());
    let angled = analyze(&photo, "target", "top", Some(15.), None, None).unwrap();
    assert!(angled.diagnostics["stabilization_px"].is_null());
    assert!(angled.uncertainty.chest.unwrap() > flat.uncertainty.chest.unwrap());
    assert_eq!(angled.confidence, "low");
}

#[test]
fn small_reference_with_perspective_abstains_even_with_manual_lines() {
    let photo = RgbImage::from_pixel(620, 520, BACKDROP);
    let q = [[440., 270.], [505., 270.], [504., 310.], [440., 310.]];
    let lines = Lines {
        chest: [[72., 194.], [410., 194.]],
        shoulder: [[99., 90.], [383., 90.]],
        length: [[158., 30.], [158., 460.]],
        sleeve: [[383., 90.], [486., 159.]],
    };
    let result = analyze(&photo, "card", "top", None, Some(q), Some(lines)).unwrap();
    assert_eq!(result.lines, lines);
    assert_eq!(result.measurements, Dimensions::default());
    assert_eq!(result.uncertainty, Dimensions::default());
    assert!(result.warnings.iter().any(|w| w.contains("too small")));
}

#[test]
fn distant_markers_do_not_create_unbounded_measurements() {
    let photo = RgbImage::from_pixel(1250, 900, BACKDROP);
    let q = [[1100., 690.], [1190., 690.], [1190., 747.], [1100., 747.]];
    let lines = Lines {
        chest: [[110., 330.], [655., 330.]],
        shoulder: [[160., 140.], [600., 140.]],
        length: [[410., 70.], [410., 782.]],
        sleeve: [[600., 140.], [775., 270.]],
    };
    let result = analyze(&photo, "card", "top", None, Some(q), Some(lines)).unwrap();
    assert!(result.measurements.chest.is_none());
    assert!(result.uncertainty.chest.is_none());
    assert!(result.warnings.iter().any(|w| w.contains("tape")));
    assert_eq!(result.confidence, "low");
}

#[test]
fn a_clipped_sleeve_keeps_the_guide_but_withholds_the_cutout_and_results() {
    let mut photo = fixture();
    rect(&mut photo, 0, 182, 70, 14, FABRIC);
    let result = scan(&photo, "target");
    assert!(result.corners.is_some());
    assert!(result.cutout.is_none());
    assert_eq!(result.measurements, Dimensions::default());
    assert!(result.warnings.iter().any(|w| w.contains("cropped")));
}

#[test]
fn evaluation_cli_omits_image_bytes_and_handles_bad_records_independently() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(directory).unwrap();
    let path = directory.join(format!("synthetic-top-{}.png", std::process::id()));
    fixture().save(&path).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_pocketfit-vision"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut writer = child.stdin.take().unwrap();
        writeln!(writer, "invalid input").unwrap();
        writeln!(writer, "{}", serde_json::json!({"image_path":path})).unwrap();
    }
    let output = child.wait_with_output().unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    let rows: Vec<serde_json::Value> = text
        .lines()
        .map(|v| serde_json::from_str(v).unwrap())
        .collect();
    assert_eq!(rows.len(), 2);
    assert!(rows[0]["error"].is_string());
    assert_eq!(rows[1]["has_cutout"], true);
    assert!(rows[1]["measurements"]["chest"].is_number());
    assert!(!text.contains("base64,"));
    assert!(!text.contains("synthetic-top-"));
}
