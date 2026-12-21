//! The HTTP tests exercise the actual router. No test reads .env or connects to Clothsy.

mod clothsy;
mod previews;

use super::*;
use axum::{
    body::{Body, Bytes, to_bytes},
    http::Request as HttpRequest,
};
use image::{ImageEncoder, RgbImage, codecs::jpeg::JpegEncoder};
use serde_json::{Value, json};
use tower::ServiceExt;

fn settings(vars: &[(&str, &str)]) -> Config {
    Config::parse(
        |key| {
            vars.iter()
                .find(|v| v.0 == key)
                .map_or("", |v| v.1)
                .to_owned()
        },
        None,
    )
    .unwrap()
}

fn app() -> Router {
    router(App::new(settings(&[]), None))
}

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    bytes: Bytes,
}

impl Reply {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.bytes).expect("JSON response")
    }

    fn cookie(&self) -> String {
        self.headers[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_owned()
    }

    fn error(&self, status: u16, code: &str) {
        assert_eq!(self.status.as_u16(), status);
        let json = self.json();
        assert_eq!(json["code"], code);
        assert_eq!(json.as_object().unwrap().len(), 2);
    }
}

fn request(method: Method, path: &str, cookie: &str) -> axum::http::request::Builder {
    HttpRequest::builder()
        .method(method)
        .uri(path)
        .header(header::HOST, "127.0.0.1:8000")
        .header(header::COOKIE, cookie)
}

async fn submit(
    app: &Router,
    builder: axum::http::request::Builder,
    body: impl Into<Body>,
) -> Reply {
    let request = builder.body(body.into()).unwrap();
    let api = request.uri().path().starts_with("/api/");
    let response = app.clone().oneshot(request).await.unwrap();
    let (parts, body) = response.into_parts();
    if api {
        assert_eq!(parts.headers[header::CACHE_CONTROL], "private, no-store");
    }
    assert_eq!(parts.headers["x-content-type-options"], "nosniff");
    Reply {
        status: parts.status,
        headers: parts.headers,
        bytes: to_bytes(body, 8_000_000).await.unwrap(),
    }
}

async fn get(app: &Router, path: &str, cookie: &str) -> Reply {
    submit(app, request(Method::GET, path, cookie), Body::empty()).await
}

async fn post(app: &Router, path: &str, cookie: &str, json: Value) -> Reply {
    submit(
        app,
        request(Method::POST, path, cookie).header(header::CONTENT_TYPE, "application/json"),
        json.to_string(),
    )
    .await
}

async fn clear(app: &Router, cookie: &str) -> Reply {
    submit(
        app,
        request(Method::DELETE, "/api/session", cookie),
        Body::empty(),
    )
    .await
}

async fn form(
    app: &Router,
    path: &str,
    cookie: &str,
    fields: &[(&str, &str)],
    files: &[(&str, &str, &[u8])],
) -> Reply {
    let mut body = Vec::new();
    for (key, value) in fields {
        body.extend_from_slice(
            format!(
                "--BoundaryPF\r\nContent-Disposition: form-data; name=\"{key}\"\r\n\r\n{value}\r\n"
            )
            .as_bytes(),
        );
    }
    for (name, mime, bytes) in files {
        body.extend_from_slice(format!("--BoundaryPF\r\nContent-Disposition: form-data; name=\"{name}\"; filename=\"private.jpg\"\r\nContent-Type: {mime}\r\n\r\n").as_bytes());
        body.extend_from_slice(bytes);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(b"--BoundaryPF--\r\n");
    submit(
        app,
        request(Method::POST, path, cookie).header(
            header::CONTENT_TYPE,
            "multipart/form-data; boundary=BoundaryPF",
        ),
        body,
    )
    .await
}

// Synthetic flat colour with EXIF rotate-90 orientation. No personal likeness.
fn jpeg(width: u32, height: u32) -> Vec<u8> {
    let image = RgbImage::from_pixel(width, height, image::Rgb([122, 73, 31]));
    let mut bytes = Vec::new();
    let mut enc = JpegEncoder::new(&mut bytes);
    enc.set_exif_metadata(vec![
        0x49, 0x49, 42, 0, 8, 0, 0, 0, 1, 0, 0x12, 1, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0,
    ])
    .unwrap();
    enc.encode_image(&image).unwrap();
    bytes
}

#[test]
fn config_is_explicit_and_defaults_to_mock() {
    let defaults = settings(&[]);
    assert_eq!(defaults.bind.to_string(), "127.0.0.1:8000");
    assert!(defaults.mode == Mode::Mock);
    let configured = settings(&[
        ("PORT", "8080"),
        ("POCKETFIT_HOST", "0.0.0.0"),
        ("POCKETFIT_STATIC_DIR", "site"),
    ]);
    assert_eq!(configured.bind.to_string(), "0.0.0.0:8080");
    assert_eq!(configured.static_dir.to_str(), Some("site"));
    let override_port = Config::parse(|_| String::new(), Some("[::1]:8123")).unwrap();
    assert_eq!(override_port.bind.to_string(), "[::1]:8123");
    assert!(
        Config::parse(
            |k| if k == "POCKETFIT_PUBLIC_ORIGIN" {
                "http://plain.local".into()
            } else {
                String::new()
            },
            None
        )
        .is_err()
    );
    assert!(settings(&[("POCKETFIT_TRYON_MODE", "live")]).mode == Mode::Unavailable);
    assert!(settings(&[("POCKETFIT_TRYON_MODE", "live"), ("CI", "true")]).mode == Mode::Mock);
}

#[tokio::test]
async fn cookies_origin_checks_and_default_mode() {
    let app = app();
    let first = get(&app, "/api/health", "pf_session=fixed").await;
    assert_eq!(
        first.json(),
        json!({"status":"ok","tryon_mode":"mock","access_required":false})
    );
    let cookie = first.headers[header::SET_COOKIE].to_str().unwrap();
    assert!(
        cookie.contains("HttpOnly")
            && cookie.contains("SameSite=Strict")
            && cookie.contains("Path=/api")
    );
    assert!(!cookie.contains("fixed"));
    let same = get(&app, "/api/health", &first.cookie()).await;
    assert!(same.headers.get(header::SET_COOKIE).is_none());
    for (header, value) in [
        ("origin", "https://other.local"),
        ("origin", "null"),
        ("sec-fetch-site", "cross-site"),
    ] {
        let builder = request(Method::POST, "/api/fit", &first.cookie()).header(header, value);
        submit(&app, builder, "{}")
            .await
            .error(403, "ACCESS_DENIED");
    }
    get(&app, "/api/admin/quota", "")
        .await
        .error(403, "ACCESS_DENIED");
    get(&app, "/api/unknown", "").await.error(404, "NOT_FOUND");
    get(&app, "/api/fit", "")
        .await
        .error(405, "METHOD_NOT_ALLOWED");
    let clear = clear(&app, &first.cookie()).await;
    assert_eq!(clear.status, StatusCode::NO_CONTENT);
    assert!(
        clear.headers[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .contains("Max-Age=0")
    );
}

#[tokio::test]
async fn public_origin_with_strict_secure_cookie() {
    let app = router(App::new(
        settings(&[("POCKETFIT_PUBLIC_ORIGIN", "https://example.test")]),
        None,
    ));
    let builder = HttpRequest::builder()
        .uri("/api/health")
        .header(header::HOST, "example.test")
        .header(header::ORIGIN, "https://example.test");
    let health = submit(&app, builder, Body::empty()).await;
    assert_eq!(health.status, 200);
    assert!(
        health.headers[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .contains("; Secure")
    );
    let spoof = HttpRequest::builder()
        .uri("/api/health")
        .header(header::HOST, "elsewhere.test");
    submit(&app, spoof, Body::empty())
        .await
        .error(403, "ACCESS_DENIED");
}

#[tokio::test]
async fn frontend_and_api_routes_remain_separate() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "PocketFit fixture").unwrap();
    std::fs::write(dir.path().join("app.js"), "app()").unwrap();
    let mut cfg = settings(&[]);
    cfg.static_dir = dir.path().to_path_buf();
    let app = router(App::new(cfg, None));
    assert_eq!(get(&app, "/", "").await.bytes, "PocketFit fixture");
    assert_eq!(get(&app, "/app.js", "").await.bytes, "app()");
    assert_eq!(get(&app, "/closet", "").await.bytes, "PocketFit fixture");
    get(&app, "/api/unknown", "").await.error(404, "NOT_FOUND");
}

#[tokio::test]
async fn fit_http_rejects_bad_dimensions_without_echoing_input() {
    let app = app();
    let mut data = json!({
        "profile":{"kind":"body","preference":"regular","measurements":{"chest":96}},
        "garment":{"category":"top","stretch":"none","source":"sample","measurements":{"chest":53.5}},
        "unit":"cm",
    });
    let result = post(&app, "/api/fit", "", data.clone()).await;
    assert_eq!(result.json()["verdict"], "suitable");
    data["unit"] = json!("private-fields");
    let bad = post(&app, "/api/fit", "", data).await;
    bad.error(422, "INVALID_INPUT");
    assert!(!String::from_utf8_lossy(&bad.bytes).contains("private-fields"));
    post(&app, "/api/fit", "", json!({"large":"x".repeat(17_000)}))
        .await
        .error(413, "TOO_LARGE");
}

#[test]
fn checks_pixels_normalizes_orientation_and_drops_exif() {
    use crate::images::{MAX_FILE, Photo};
    let input = jpeg(160, 192);
    assert!(input.windows(4).any(|w| w == b"Exif"));
    let photo = Photo::checked(input.into(), "image/jpeg", MAX_FILE).unwrap();
    assert_eq!(photo.decode().unwrap().dimensions(), (192, 160));
    let encoded = photo.for_provider().unwrap();
    assert!(!encoded.windows(4).any(|w| w == b"Exif"));
    assert_eq!(image::load_from_memory(&encoded).unwrap().width(), 192);
    let too_wide = Photo::checked(jpeg(8193, 128).into(), "image/jpeg", MAX_FILE).unwrap();
    assert_eq!(too_wide.decode().unwrap_err().code, "IMAGE_TOO_LARGE");
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::new(128, 128)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let pixels = Photo::checked(png.into_inner().into(), "image/png", MAX_FILE)
        .unwrap()
        .decode()
        .unwrap();
    assert_eq!(pixels.get_pixel(0, 0).0, [255, 255, 255]);
}

const MEASURE: &str = "/api/garment/measure";
const EDIT: &str = "/api/garment/remeasure";
const FIELDS: &[(&str, &str)] = &[
    ("category", "top"),
    ("reference", "target"),
    ("consent", "true"),
];
const TOP: &[u8] = include_bytes!("../../fixtures/market-top.jpg");

#[tokio::test]
async fn validates_upload_before_vision_and_rejects_unknown_fields() {
    let app = app();
    let file = [("file", "image/jpeg", TOP)];
    form(&app, MEASURE, "", &FIELDS[..2], &file)
        .await
        .error(403, "CONSENT_REQUIRED");
    for extra in [("consent", "false"), ("tilt", "nan"), ("title", "private")] {
        let mut fields = FIELDS.to_vec();
        fields.push(extra);
        form(&app, MEASURE, "", &fields, &file)
            .await
            .error(422, "INVALID_INPUT");
    }
    form(&app, MEASURE, "", FIELDS, &[("file", "image/gif", TOP)])
        .await
        .error(415, "UNSUPPORTED_IMAGE");
    form(&app, MEASURE, "", FIELDS, &[("file", "image/png", TOP)])
        .await
        .error(422, "INVALID_IMAGE");
    form(
        &app,
        MEASURE,
        "",
        FIELDS,
        &[("file", "image/jpeg", b"not an image")],
    )
    .await
    .error(422, "INVALID_IMAGE");
    form(
        &app,
        MEASURE,
        "",
        FIELDS,
        &[("file", "image/jpeg", &jpeg(50, 160))],
    )
    .await
    .error(422, "IMAGE_TOO_SMALL");
    for n in [4_000_001, 4_100_000] {
        let bytes = vec![0u8; n];
        form(&app, MEASURE, "", FIELDS, &[("file", "image/jpeg", &bytes)])
            .await
            .error(413, "IMAGE_TOO_LARGE");
    }
}

#[tokio::test]
async fn measures_edits_and_deletes_a_private_scan() {
    let app = app();
    let reply = form(&app, MEASURE, "", FIELDS, &[("file", "image/jpeg", TOP)]).await;
    let cookie = reply.cookie();
    let measurement = reply.json();
    assert_eq!(reply.status, 200);
    assert_eq!(measurement["diagnostics"]["calibration"], "detected");
    assert!(
        measurement["cutout"]
            .as_str()
            .unwrap()
            .starts_with("data:image/jpeg;base64,")
    );
    let truth: Value =
        serde_json::from_str(include_str!("../../fixtures/ground-truth.json")).unwrap();
    let top = &truth["market-top.jpg"];
    let mut edit = json!({
        "id":measurement["id"],"corners":top["corners_px"],"lines":top["lines_px"],
    });
    post(&app, EDIT, "", edit.clone())
        .await
        .error(404, "NOT_FOUND");
    let correction = post(&app, EDIT, &cookie, edit.clone()).await;
    assert_eq!(correction.status, 200);
    let corrected = correction.json();
    assert_eq!(corrected["id"], measurement["id"]);
    assert!((corrected["measurements"]["chest"].as_f64().unwrap() - 52.0).abs() < 0.05);
    let mut bad = edit.clone();
    bad["corners"][0] = bad["corners"][1].clone();
    post(&app, EDIT, &cookie, bad)
        .await
        .error(422, "INVALID_CALIBRATION");
    edit["lines"]["chest"][0][0] = json!(-1);
    post(&app, EDIT, &cookie, edit.clone())
        .await
        .error(422, "INVALID_CALIBRATION");
    clear(&app, &cookie).await;
    post(&app, EDIT, &cookie, edit)
        .await
        .error(404, "NOT_FOUND");
}

#[tokio::test]
async fn missing_reference_is_editable_then_expires() {
    let app = app();
    let bytes = include_bytes!("../../fixtures/no-target.jpg");
    let response = form(&app, MEASURE, "", FIELDS, &[("file", "image/jpeg", bytes)]).await;
    let scan = response.json();
    assert!(scan["corners"].is_null() && scan["measurements"]["chest"].is_null());
    assert!(scan["lines"]["chest"].is_array() && !scan["warnings"].as_array().unwrap().is_empty());
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(601)).await;
    let edit = json!({"id":scan["id"],"corners":[[10,10],[100,10],[100,70],[10,70]],"lines":scan["lines"]});
    post(&app, EDIT, &response.cookie(), edit)
        .await
        .error(404, "NOT_FOUND");
}
