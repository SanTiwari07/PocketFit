//! A disposable loopback service verifies the real HTTP adapter and billing transitions.
//! No process environment, issued key, person's likeness, public URL or external call.

use super::*;
use crate::{
    provider::Clothsy,
    quota::{Ledger, Scope},
};
use axum::{
    extract::Multipart,
    response::IntoResponse,
    routing::{get as get_route, post as post_route},
};
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::{sync::Notify, task::JoinHandle, time::Instant};
use uuid::Uuid;

const ACCESS: &str = "local-preview-fixture";
const ADMIN: &str = "local-admin-for-loopback-fixture";
const KEY: &str = "local-fake-service";
const PREVIEW: &str = "/api/tryon";

#[derive(Clone, Copy, PartialEq)]
enum Scenario {
    Success,
    Retry,
    Failed,
    Slow,
    Reject,
    Missing,
    Exhausted,
    SharedAccount,
    RateLimited,
    BadImage,
    BadLink,
    Unknown,
    ConfirmedStartFailure,
    WrongJob,
    FlakyDownload,
    BusyPolls,
    Webp,
    LostClothing,
    Unrelated,
}

struct Fixture {
    mode: Scenario,
    url: String,
    result: Vec<u8>,
    accounts: AtomicUsize,
    uploads: AtomicUsize,
    polls: AtomicUsize,
    downloads: AtomicUsize,
    created: Notify,
    keys: Mutex<Vec<String>>,
}

fn auth(headers: &HeaderMap) {
    assert_eq!(headers[header::AUTHORIZATION], format!("Bearer {KEY}"));
}

async fn account(State(f): State<Arc<Fixture>>, headers: HeaderMap) -> Response {
    auth(&headers);
    f.accounts.fetch_add(1, Ordering::Relaxed);
    match f.mode {
        Scenario::Missing => (
            StatusCode::UNAUTHORIZED,
            Json(json!({"code":"INVALID_API_KEY","error":"private failure"})),
        )
            .into_response(),
        Scenario::Exhausted => Json(json!({"scope":"key","credits":30})).into_response(),
        Scenario::SharedAccount => Json(json!({"scope":"account","credits":250})).into_response(),
        Scenario::RateLimited => (
            StatusCode::TOO_MANY_REQUESTS,
            [(header::RETRY_AFTER, "120")],
            "private failure",
        )
            .into_response(),
        _ => Json(json!({"scope":"key","credits":100})).into_response(),
    }
}

async fn upload(
    State(f): State<Arc<Fixture>>,
    headers: HeaderMap,
    mut body: Multipart,
) -> Response {
    auth(&headers);
    let field = body.next_field().await.unwrap().unwrap();
    assert_eq!(field.content_type(), Some("image/jpeg"));
    assert_eq!(field.name(), Some("file"));
    assert_eq!(field.file_name(), Some("input.jpg"));
    let bytes = field.bytes().await.unwrap();
    assert!(!bytes.windows(4).any(|window| window == b"Exif"));
    assert!(body.next_field().await.unwrap().is_none());
    let id = f.uploads.fetch_add(1, Ordering::Relaxed);
    (
        StatusCode::CREATED,
        Json(json!({"id":format!("img_{id}"),"expiresAt":"2027-01-02T00:00:00Z"})),
    )
        .into_response()
}

async fn start(
    State(f): State<Arc<Fixture>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    auth(&headers);
    let id = headers["Idempotency-Key"].to_str().unwrap();
    assert!(Uuid::parse_str(id).is_ok());
    let mut keys = f.keys.lock().await;
    keys.push(id.to_string());
    let length = keys.len();
    drop(keys);
    assert!(body["personImageId"].as_str().unwrap().starts_with("img_"));
    assert!(body["garmentImageId"].as_str().unwrap().starts_with("img_"));
    assert_ne!(body["garmentImageId"], body["personImageId"]);
    assert!(body["title"] == "Top" || body["title"] == "Linen camp shirt");
    assert_eq!(body["consent"], true);
    assert_eq!(body.as_object().unwrap().len(), 4);
    f.created.notify_one();
    if f.mode == Scenario::Retry && length == 1 || f.mode == Scenario::Unknown {
        return (StatusCode::INTERNAL_SERVER_ERROR, "private failure").into_response();
    }
    if f.mode == Scenario::ConfirmedStartFailure {
        return (
            StatusCode::BAD_GATEWAY,
            Json(json!({"code":"START_FAILED"})),
        )
            .into_response();
    }
    if f.mode == Scenario::Reject {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"code":"PERSON_PHOTO_REJECTED","error":"private failure"})),
        )
            .into_response();
    }
    (
        StatusCode::ACCEPTED,
        Json(json!({"status":"pending","id":"job-1","pollUrl":"ignored"})),
    )
        .into_response()
}

async fn poll(State(f): State<Arc<Fixture>>, headers: HeaderMap) -> Response {
    auth(&headers);
    let count = f.polls.fetch_add(1, Ordering::Relaxed);
    let mut link = format!("{}/i/fixture", f.url);
    if f.mode == Scenario::BadLink {
        link = "https://untrusted.invalid/i/fixture".to_string();
    }
    if f.mode == Scenario::Failed {
        return Json(json!({"status":"failed","id":"job-1","message":"private failure"}))
            .into_response();
    }
    if f.mode == Scenario::Retry && count == 1 {
        return (StatusCode::SERVICE_UNAVAILABLE, "private failure").into_response();
    }
    if f.mode == Scenario::Slow || (f.mode == Scenario::Retry && count == 0) {
        return Json(json!({"id":"job-1","status":"pending"})).into_response();
    }
    if f.mode == Scenario::BusyPolls && count == 0 {
        return (StatusCode::TOO_MANY_REQUESTS, [(header::RETRY_AFTER, "1")]).into_response();
    }
    if f.mode == Scenario::BusyPolls && count < 4 {
        return (StatusCode::BAD_GATEWAY, "<html>private failure</html>").into_response();
    }
    let id = if f.mode == Scenario::WrongJob {
        "not-mine"
    } else {
        "job-1"
    };
    Json(json!({"id":id,"status":"success","resultUrl":link})).into_response()
}

async fn image(State(f): State<Arc<Fixture>>, headers: HeaderMap) -> Response {
    assert!(!headers.contains_key(header::AUTHORIZATION));
    let count = f.downloads.fetch_add(1, Ordering::Relaxed);
    if f.mode == Scenario::FlakyDownload && count < 2 {
        return (StatusCode::SERVICE_UNAVAILABLE, "private failure").into_response();
    }
    if f.mode == Scenario::Webp {
        let photo = image::load_from_memory(&jpeg(192, 160)).unwrap();
        let mut bytes = std::io::Cursor::new(Vec::new());
        photo
            .write_to(&mut bytes, image::ImageFormat::WebP)
            .unwrap();
        let bytes = bytes.into_inner();
        return ([(header::CONTENT_TYPE, "application/octet-stream")], bytes).into_response();
    }
    let bytes = if f.mode == Scenario::BadImage {
        b"not an image".to_vec()
    } else if matches!(f.mode, Scenario::LostClothing | Scenario::Unrelated) {
        // The submitted fixture is one flat colour, turned upright as 192 x 160.
        let from = if f.mode == Scenario::Unrelated { 0 } else { 90 };
        let photo = RgbImage::from_fn(192, 160, |_, y| {
            image::Rgb(if y < from {
                [122, 73, 31]
            } else {
                [40, 90, 170]
            })
        });
        let mut bytes = Vec::new();
        JpegEncoder::new(&mut bytes).encode_image(&photo).unwrap();
        bytes
    } else {
        f.result.clone()
    };
    ([(header::CONTENT_TYPE, "image/jpeg")], bytes).into_response()
}

struct Rig {
    app: Router,
    cookie: String,
    remote: Arc<Fixture>,
    _dir: tempfile::TempDir,
    server: JoinHandle<()>,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.server.abort();
    }
}

impl Rig {
    async fn new(mode: Scenario) -> Self {
        Self::scoped(mode, Scope::Key).await
    }

    async fn scoped(mode: Scenario, scope: Scope) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let remote = Arc::new(Fixture {
            mode,
            url: format!("http://{address}"),
            result: jpeg(160, 192),
            accounts: AtomicUsize::new(0),
            uploads: AtomicUsize::new(0),
            polls: AtomicUsize::new(0),
            downloads: AtomicUsize::new(0),
            created: Notify::new(),
            keys: Mutex::default(),
        });
        let upstream = Router::new()
            .route("/api/v1/account", get_route(account))
            .route("/api/v1/images", post_route(upload))
            .route("/api/v1/tryons", post_route(start))
            .route("/api/v1/tryons/job-1", get_route(poll))
            .route("/i/fixture", get_route(image))
            .with_state(remote.clone());
        let server = tokio::spawn(async move {
            axum::serve(listener, upstream).await.unwrap();
        });
        let dir = tempfile::tempdir().unwrap();
        let cfg = settings(&[
            ("POCKETFIT_TRYON_MODE", "live"),
            ("CLOTHSY_API_KEY", KEY),
            ("POCKETFIT_ACCESS_CODE", ACCESS),
            ("POCKETFIT_ADMIN_TOKEN", ADMIN),
        ]);
        let engine = Engine {
            client: Clothsy::local_fixture(address, KEY, scope),
            ledger: Ledger::init(dir.path(), scope).unwrap(),
        };
        let app = router(App::new(cfg, Some(engine)));
        let health = get(&app, "/api/health", "").await;
        assert_eq!(
            health.json(),
            json!({"status":"ok","tryon_mode":"live","access_required":true})
        );
        Self {
            app,
            cookie: health.cookie(),
            remote,
            _dir: dir,
            server,
        }
    }

    async fn submit_with(&self, cookie: &str, code: &str, cache: bool) -> Reply {
        let fields = [
            ("category", "top"),
            ("consent", "true"),
            ("cache", if cache { "true" } else { "false" }),
            ("access_code", code),
        ];
        let person = jpeg(160, 192);
        let garment = jpeg(192, 192);
        let files = [
            ("person", "image/jpeg", person.as_slice()),
            ("garment", "image/jpeg", garment.as_slice()),
        ];
        form(&self.app, PREVIEW, cookie, &fields, &files).await
    }

    async fn submit(&self) -> Reply {
        self.submit_with(&self.cookie, ACCESS, true).await
    }

    async fn wait(&self, started: &Reply) -> Value {
        let path = format!("{PREVIEW}/{}", started.json()["id"].as_str().unwrap());
        let deadline = Instant::now() + Duration::from_secs(24);
        loop {
            let reply = get(&self.app, &path, &self.cookie).await;
            assert_eq!(reply.status, 200);
            let json = reply.json();
            for marker in [
                "private failure",
                KEY,
                ACCESS,
                ADMIN,
                self.remote.url.as_str(),
            ] {
                assert!(!String::from_utf8_lossy(&reply.bytes).contains(marker));
            }
            if json["status"] != "pending" {
                return json;
            }
            assert!(
                Instant::now() < deadline,
                "pending job exceeded fixture time limit"
            );
            sleep(Duration::from_millis(20)).await;
        }
    }

    async fn counters(&self) -> Value {
        let header = request(Method::GET, "/api/admin/quota", &self.cookie)
            .header(header::AUTHORIZATION, format!("Bearer {ADMIN}"));
        let reply = submit(&self.app, header, Body::empty()).await;
        assert_eq!(reply.status, 200);
        assert!(!String::from_utf8_lossy(&reply.bytes).contains(KEY));
        let smoke = &reply.json()["pools"][0];
        assert_eq!(smoke["pool"], "smoke");
        smoke.clone()
    }
}

#[tokio::test]
async fn access_limits_apply_before_validation_and_recover_independently() {
    let rig = Rig::new(Scenario::Success).await;
    tokio::time::pause();
    for _ in 0..15 {
        get(&rig.app, "/api/admin/quota", "")
            .await
            .error(403, "ACCESS_DENIED");
    }
    let authorized = request(Method::GET, "/api/admin/quota", &rig.cookie)
        .header(header::AUTHORIZATION, format!("Bearer {ADMIN}"));
    submit(&rig.app, authorized, Body::empty())
        .await
        .error(429, "RATE_LIMITED");
    // Preview authorization is separate. Missing images reach input validation.
    let fields = [
        ("consent", "true"),
        ("category", "top"),
        ("access_code", ACCESS),
    ];
    form(&rig.app, PREVIEW, &rig.cookie, &fields, &[])
        .await
        .error(422, "INVALID_INPUT");
    tokio::time::advance(Duration::from_secs(60)).await;
    tokio::time::resume();
    assert_eq!(rig.counters().await["remaining"], 5);
    assert_eq!(rig.remote.accounts.load(Ordering::Relaxed), 0);
}

#[tokio::test]
async fn signed_image_never_leaks_and_cached_hit_costs_nothing() {
    let rig = Rig::new(Scenario::Success).await;
    rig.submit_with("", ACCESS, true)
        .await
        .error(403, "SESSION_REQUIRED");
    rig.submit_with(&rig.cookie, "wrong", true)
        .await
        .error(403, "ACCESS_DENIED");
    get(&rig.app, "/api/admin/quota", "")
        .await
        .error(403, "ACCESS_DENIED");
    assert_eq!(rig.remote.accounts.load(Ordering::Relaxed), 0);
    let (a, b) = tokio::join!(rig.submit(), rig.submit());
    assert_eq!(a.json()["id"], b.json()["id"]);
    assert_eq!(a.json()["status"], "pending");
    let completed = rig.wait(&a).await;
    assert_eq!(completed["status"], "success");
    assert_eq!(completed["mode"], "live");
    assert!(completed["timing"]["provider_ms"].as_u64().unwrap() >= 2500);
    assert!(completed["timing"]["upload_ms"].is_number());
    let path = completed["image"].as_str().unwrap();
    assert!(path.starts_with("/api/tryon/"));
    get(&rig.app, path, "").await.error(404, "NOT_FOUND");
    let bytes = get(&rig.app, path, &rig.cookie).await;
    assert_eq!(bytes.bytes, rig.remote.result);
    let cache = rig.submit().await.json();
    assert_eq!(cache["mode"], "cached");
    assert!(cache["timing"]["provider_ms"].is_null());
    let last = rig.submit_with(&rig.cookie, ACCESS, false).await.json();
    assert_eq!(last["mode"], "cached");
    assert_eq!(rig.remote.accounts.load(Ordering::Relaxed), 1);
    assert_eq!(rig.remote.uploads.load(Ordering::Relaxed), 2);
    assert_eq!(rig.remote.downloads.load(Ordering::Relaxed), 1);
    assert_eq!(rig.remote.keys.lock().await.len(), 1);
    assert_eq!(rig.counters().await["spent"], 1);
    clear(&rig.app, &rig.cookie).await;
    get(&rig.app, path, &rig.cookie)
        .await
        .error(404, "NOT_FOUND");
}

#[tokio::test]
async fn retries_use_one_idempotency_key_and_poll_through_pending() {
    let rig = Rig::new(Scenario::Retry).await;
    let result = rig.wait(&rig.submit().await).await;
    assert_eq!(result["status"], "success");
    let keys = rig.remote.keys.lock().await;
    assert_eq!(keys.len(), 2);
    assert_eq!(keys[0], keys[1]);
    assert_eq!(rig.remote.polls.load(Ordering::Relaxed), 3);
    assert_eq!(rig.counters().await["spent"], 1);
}

#[tokio::test]
async fn denied_balance_or_service_never_uploads_photos() {
    for (mode, expected) in [
        (Scenario::SharedAccount, "TRYON_UNAVAILABLE"),
        (Scenario::Exhausted, "INSUFFICIENT_CREDITS"),
        (Scenario::Missing, "INVALID_API_KEY"),
        (Scenario::RateLimited, "RATE_LIMITED"),
    ] {
        let rig = Rig::new(mode).await;
        let result = rig.wait(&rig.submit().await).await;
        assert_eq!(result["status"], "failed");
        assert_eq!(result["code"], expected);
        if mode == Scenario::RateLimited {
            assert_eq!(rig.wait(&rig.submit().await).await["code"], "RATE_LIMITED");
            assert_eq!(rig.remote.accounts.load(Ordering::Relaxed), 1);
        }
        assert_eq!(rig.remote.uploads.load(Ordering::Relaxed), 0);
        assert_eq!(rig.counters().await["remaining"], 5);
    }
}

#[tokio::test]
async fn account_credits_need_an_explicit_matching_scope() {
    let rig = Rig::scoped(Scenario::SharedAccount, Scope::Account).await;
    let result = rig.wait(&rig.submit().await).await;
    assert_eq!(result["status"], "success");
    assert_eq!(rig.counters().await["remaining"], 5);
    let rig = Rig::scoped(Scenario::Success, Scope::Account).await;
    let result = rig.wait(&rig.submit().await).await;
    assert_eq!(result["code"], "TRYON_UNAVAILABLE");
    assert_eq!(rig.remote.uploads.load(Ordering::Relaxed), 0);
}

#[tokio::test]
async fn no_cache_limits_result_delivery_to_two_minutes() {
    let rig = Rig::new(Scenario::Success).await;
    let started = rig.submit_with(&rig.cookie, ACCESS, false).await;
    let completed = rig.wait(&started).await;
    let path = completed["image"].as_str().unwrap();
    assert_eq!(get(&rig.app, path, &rig.cookie).await.status, 200);
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(121)).await;
    get(&rig.app, path, &rig.cookie)
        .await
        .error(404, "NOT_FOUND");
}

#[tokio::test]
async fn same_photos_in_a_different_session_do_not_share_images_or_cache() {
    let rig = Rig::new(Scenario::Success).await;
    let cookie = get(&rig.app, "/api/health", "").await.cookie();
    let first = rig.submit().await;
    let second = rig.submit_with(&cookie, ACCESS, true).await;
    assert_ne!(first.json()["id"], second.json()["id"]);
    assert_eq!(second.json()["mode"], "live");
    let result = rig.wait(&first).await;
    get(&rig.app, result["image"].as_str().unwrap(), &cookie)
        .await
        .error(404, "NOT_FOUND");
    let other_path = format!("{PREVIEW}/{}", second.json()["id"].as_str().unwrap());
    timeout(Duration::from_secs(8), async {
        while get(&rig.app, &other_path, &cookie).await.json()["status"] == "pending" {
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(rig.counters().await["spent"], 2);
    assert_eq!(rig.remote.accounts.load(Ordering::Relaxed), 2);
}

#[tokio::test]
async fn explicit_rejection_confirmed_failure_and_refund_release_reservation() {
    for (mode, expected) in [
        (Scenario::Reject, "PERSON_PHOTO_REJECTED"),
        (Scenario::Failed, "TRYON_FAILED"),
        (Scenario::ConfirmedStartFailure, "START_FAILED"),
    ] {
        let rig = Rig::new(mode).await;
        let result = rig.wait(&rig.submit().await).await;
        assert_eq!(result["code"], expected);
        let counters = rig.counters().await;
        assert_eq!(counters["released"], 1);
        assert_eq!(counters["remaining"], 5);
    }
}

#[tokio::test]
async fn ambiguous_failure_stays_charged_and_blocks_duplicate() {
    for mode in [Scenario::Unknown, Scenario::WrongJob] {
        let rig = Rig::new(mode).await;
        let result = rig.wait(&rig.submit().await).await;
        assert_eq!(result["status"], "failed");
        assert!(result["message"].as_str().unwrap().contains("unconfirmed"));
        assert_eq!(rig.counters().await["uncertain"], 1);
        let next = rig.submit().await;
        assert_eq!(next.json()["id"], result["id"]);
        assert_eq!(rig.remote.accounts.load(Ordering::Relaxed), 1);
    }
}

#[tokio::test]
async fn brief_faults_after_payment_never_lose_the_image() {
    for (mode, downloads) in [
        (Scenario::FlakyDownload, 3),
        (Scenario::BusyPolls, 1),
        (Scenario::Webp, 1),
    ] {
        let rig = Rig::new(mode).await;
        let result = rig.wait(&rig.submit().await).await;
        assert_eq!(result["status"], "success");
        assert_eq!(rig.remote.downloads.load(Ordering::Relaxed), downloads);
        assert_eq!(rig.remote.keys.lock().await.len(), 1);
        assert_eq!(rig.counters().await["spent"], 1);
        let image = get(&rig.app, result["image"].as_str().unwrap(), &rig.cookie).await;
        assert_eq!(image.status, 200);
        assert!(!image.bytes.is_empty());
    }
}

#[tokio::test]
async fn unsafe_results_are_never_served_or_bought_twice() {
    for (mode, reason) in [
        (Scenario::LostClothing, "changed more than the garment"),
        (Scenario::Unrelated, "couldn’t check"),
    ] {
        let rig = Rig::new(mode).await;
        let result = rig.wait(&rig.submit().await).await;
        assert_eq!(result["status"], "failed");
        assert_eq!(result["code"], "RESULT_WITHHELD");
        assert!(result["message"].as_str().unwrap().contains(reason));
        assert!(result["message"].as_str().unwrap().contains("one credit"));
        assert!(result["image"].is_null());
        let id = result["id"].as_str().unwrap();
        get(&rig.app, &format!("{PREVIEW}/{id}/image"), &rig.cookie)
            .await
            .error(404, "NOT_FOUND");
        assert_eq!(rig.submit().await.json()["id"], result["id"]);
        assert_eq!(rig.remote.keys.lock().await.len(), 1);
        assert_eq!(rig.counters().await["spent"], 1);
    }
}

#[tokio::test]
async fn garment_description_is_bounded_and_reaches_the_provider() {
    let rig = Rig::new(Scenario::Success).await;
    let photo = jpeg(160, 192);
    let files = [
        ("person", "image/jpeg", photo.as_slice()),
        ("garment", "image/jpeg", photo.as_slice()),
    ];
    let long = "x".repeat(121);
    for (title, status) in [
        ("line\nbreak", 422),
        (long.as_str(), 422),
        (" Linen camp shirt ", 202),
    ] {
        let fields = [
            ("category", "top"),
            ("consent", "true"),
            ("access_code", ACCESS),
            ("title", title),
        ];
        let reply = form(&rig.app, PREVIEW, &rig.cookie, &fields, &files).await;
        assert_eq!(reply.status, status);
        if status == 202 {
            assert_eq!(rig.wait(&reply).await["status"], "success");
        }
    }
}

#[tokio::test]
async fn completed_but_invalid_result_is_still_spent() {
    for mode in [Scenario::BadLink, Scenario::BadImage] {
        let rig = Rig::new(mode).await;
        let result = rig.wait(&rig.submit().await).await;
        assert_eq!(result["status"], "failed");
        assert!(result["image"].is_null());
        assert_eq!(rig.counters().await["spent"], 1);
        let next = rig.submit().await;
        assert_eq!(next.json()["id"], result["id"]);
        if mode == Scenario::BadLink {
            assert_eq!(rig.remote.downloads.load(Ordering::Relaxed), 0);
        }
    }
}

#[tokio::test]
async fn cancelled_after_create_erases_reply_and_keeps_uncertain_hold() {
    let rig = Rig::new(Scenario::Slow).await;
    let started = rig.submit().await;
    timeout(Duration::from_secs(6), rig.remote.created.notified())
        .await
        .unwrap();
    clear(&rig.app, &rig.cookie).await;
    let path = format!("{PREVIEW}/{}", started.json()["id"].as_str().unwrap());
    get(&rig.app, &path, &rig.cookie)
        .await
        .error(404, "NOT_FOUND");
    timeout(Duration::from_secs(5), async {
        while rig.counters().await["uncertain"] != 1 {
            sleep(Duration::from_millis(15)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(rig.remote.polls.load(Ordering::Relaxed), 0);
}

#[tokio::test]
async fn timeout_after_submission_never_replays_a_billable_request() {
    let rig = Rig::new(Scenario::Slow).await;
    let started = rig.submit().await;
    timeout(Duration::from_secs(6), rig.remote.created.notified())
        .await
        .unwrap();
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(171)).await;
    tokio::time::resume();
    let result = rig.wait(&started).await;
    assert_eq!(result["status"], "failed");
    assert_eq!(result["code"], "PREVIEW_TIMEOUT");
    assert_eq!(rig.counters().await["uncertain"], 1);
    assert_eq!(rig.remote.keys.lock().await.len(), 1);
}
