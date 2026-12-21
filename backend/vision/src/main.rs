//! Local NDJSON harness for independent measurement studies. This is never an HTTP route.
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use pocketfit_vision::{Corners, Lines, analyze};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    image_path: PathBuf,
    reference: Option<String>,
    category: Option<String>,
    tilt: Option<f64>,
    corners: Option<Corners>,
    lines: Option<Lines>,
}

fn evaluate(line: &str) -> Result<Value, String> {
    let input: Input = serde_json::from_str(line).map_err(|_| "Invalid input record.")?;
    let reader = ImageReader::open(input.image_path)
        .and_then(|r| r.with_guessed_format())
        .map_err(|_| "Cannot read evaluation image.")?;
    if !matches!(reader.format(), Some(ImageFormat::Jpeg | ImageFormat::Png)) {
        return Err("Use JPEG or PNG.".into());
    }
    let mut decoder = reader
        .into_decoder()
        .map_err(|_| "Invalid evaluation image.")?;
    let (w, h) = decoder.dimensions();
    if w.max(h) > 8192 || w.min(h) < 128 || w * h > 12_000_000 {
        return Err("Invalid evaluation image size.".into());
    }
    let orientation = decoder
        .orientation()
        .map_err(|_| "Invalid image orientation.")?;
    let mut image =
        DynamicImage::from_decoder(decoder).map_err(|_| "Cannot decode evaluation image.")?;
    image.apply_orientation(orientation);
    let mut scan = analyze(
        &image.into_rgb8(),
        input.reference.as_deref().unwrap_or("target"),
        input.category.as_deref().unwrap_or("top"),
        input.tilt,
        input.corners,
        input.lines,
    )
    .map_err(|e| e.to_string())?;
    let has_cutout = scan.cutout.take().is_some();
    let mut output = json!(scan);
    output["has_cutout"] = json!(has_cutout);
    Ok(output)
}

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();
    for line in stdin.lock().lines() {
        let result = evaluate(&line?).unwrap_or_else(|error| json!({"error":error}));
        writeln!(stdout, "{result}")?;
        stdout.flush()?;
    }
    Ok(())
}
