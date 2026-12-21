use crate::{
    Shared,
    error::{ApiResult, Problem},
    forms::{Form, Upload},
    session::Owner,
};
use axum::{
    Extension, Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
};
use image::RgbImage;
use pocketfit_vision::{Corners, Lines, Scan};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub struct Original {
    pub pixels: RgbImage,
    reference: &'static str,
    category: &'static str,
    tilt: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    id: String,
    corners: Corners,
    lines: Lines,
}

#[derive(Serialize)]
pub struct Measured {
    id: String,
    #[serde(flatten)]
    scan: Scan,
}

impl Original {
    fn measure(&self, corrections: Option<(Corners, Lines)>) -> ApiResult<Scan> {
        let (corners, lines) = corrections.unzip();
        pocketfit_vision::analyze(
            &self.pixels,
            self.reference,
            self.category,
            self.tilt,
            corners,
            lines,
        )
        .map_err(|e| {
            Problem::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "INVALID_CALIBRATION",
                e.to_string(),
            )
        })
    }
}

pub async fn measure(
    State(app): State<Shared>,
    Extension(owner): Extension<Owner>,
    body: Upload,
) -> ApiResult<Json<Measured>> {
    let mut form = Form::read(
        body,
        &["file"],
        &["reference", "category", "tilt", "consent"],
    )
    .await?;
    let category = form.category()?;
    let reference = match form.get("reference") {
        Some("target") => "target",
        Some("card") => "card",
        Some("a4") => "a4",
        _ => return Err(Problem::invalid()),
    };
    let tilt = form
        .get("tilt")
        .map(str::parse::<f64>)
        .transpose()
        .map_err(|_| Problem::invalid())?;
    if tilt.is_some_and(|value| !(0.0..=180.0).contains(&value)) {
        return Err(Problem::invalid());
    }
    let file = form.take("file").ok_or_else(Problem::invalid)?;
    let (original, scan) = app
        .process(move || {
            let original = Original {
                pixels: file.decode()?,
                reference,
                category,
                tilt,
            };
            let scan = original.measure(None)?;
            Ok((original, scan))
        })
        .await?;
    let id = Uuid::new_v4().to_string();
    app.store
        .lock()
        .await
        .save_scan(owner, id.clone(), original)?;
    Ok(Json(Measured { id, scan }))
}

pub async fn remeasure(
    State(app): State<Shared>,
    Extension(owner): Extension<Owner>,
    body: Result<Json<Edit>, JsonRejection>,
) -> ApiResult<Json<Measured>> {
    let Json(Edit { id, corners, lines }) = body?;
    let original = app.store.lock().await.scan(owner, &id)?;
    let (width, height) = original.pixels.dimensions();
    let points = [lines.chest, lines.shoulder, lines.length, lines.sleeve]
        .into_iter()
        .flatten()
        .chain(corners);
    if points.into_iter().any(|[x, y]| {
        !(0.0..f64::from(width)).contains(&x) || !(0.0..f64::from(height)).contains(&y)
    }) {
        return Err(Problem::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "INVALID_CALIBRATION",
            "Keep every point inside the photo.",
        ));
    }
    let scan = app
        .process(move || original.measure(Some((corners, lines))))
        .await?;
    app.store.lock().await.check(owner)?;
    Ok(Json(Measured { id, scan }))
}
