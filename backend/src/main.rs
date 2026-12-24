#![forbid(unsafe_code)]

mod config;
mod error;
mod fit;
mod forms;
mod guard;
mod images;
mod provider;
mod quota;
mod scans;
mod session;
#[cfg(test)]
mod tests;
mod tryon;

use axum::{
    Extension, Json, Router,
    extract::{DefaultBodyLimit, Request, State, rejection::JsonRejection},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header, uri::Authority},
    middleware::{self, Next},
    response::Response,
    routing::{delete, get, post},
};
use config::{Config, Mode};
use error::{ApiResult, Problem};
use serde_json::{Value, json};
use session::{Owner, Store};
use std::{sync::Arc, time::Duration};
use tokio::{
    net::TcpListener,
    sync::{Mutex, Semaphore},
    time::{sleep, timeout},
};
use tower_http::services::{ServeDir, ServeFile};
use tryon::Engine;

type Shared = Arc<App>;

struct App {
    config: Config,
    store: Mutex<Store>,
    cpu: Arc<Semaphore>,
    ingress: Semaphore,
    engine: Option<Engine>,
}

impl App {
    fn new(config: Config, engine: Option<Engine>) -> Shared {
        Arc::new(App {
            config,
            engine,
            store: Mutex::default(),
            cpu: Arc::new(Semaphore::new(1)),
            ingress: Semaphore::new(8),
        })
    }

    // Keep image processing off Tokio workers. Move the permit into the task so that
    // disconnecting does not accidentally admit parallel high-memory decodes.
    async fn process<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> ApiResult<T> + Send + 'static,
    ) -> ApiResult<T> {
        let permit = timeout(Duration::from_secs(12), self.cpu.clone().acquire_owned())
            .await
            .map_err(|_| Problem::busy())?
            .map_err(|_| Problem::busy())?;
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            work()
        })
        .await
        .map_err(|_| Problem::busy())?
    }
}

#[tokio::main]
async fn main() -> Result<(), &'static str> {
    let mut config = Config::load()?;
    let listener = TcpListener::bind(config.bind)
        .await
        .map_err(|_| "Cannot bind PocketFit address")?;
    let engine = if config.mode == Mode::Live {
        match Engine::new(&config) {
            Ok(engine) => Some(engine),
            Err(_) => {
                eprintln!("Preview initialization failed. Fit remains available.");
                config.mode = Mode::Unavailable;
                None
            }
        }
    } else {
        None
    };
    let app = App::new(config, engine);
    let background = app.clone();
    tokio::spawn(async move {
        loop {
            sleep(Duration::from_secs(10)).await;
            background.store.lock().await.sweep();
        }
    });
    let addr = listener
        .local_addr()
        .map_err(|_| "Cannot read local address")?;
    println!("PocketFit listening at {addr}");
    axum::serve(listener, router(app))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .map_err(|_| "PocketFit server stopped unexpectedly")
}

fn router(app: Shared) -> Router {
    let api = Router::new()
        .route("/health", get(health))
        .route("/session", delete(clear))
        .route("/fit", post(fit_check).layer(DefaultBodyLimit::max(16_384)))
        .route(
            "/garment/measure",
            post(scans::measure).layer(DefaultBodyLimit::max(images::MAX_FILE + forms::OVERHEAD)),
        )
        .route(
            "/garment/remeasure",
            post(scans::remeasure).layer(DefaultBodyLimit::max(16_384)),
        )
        .route(
            "/tryon",
            post(tryon::create).layer(DefaultBodyLimit::max(
                2 * images::MAX_FILE + forms::OVERHEAD,
            )),
        )
        .route("/tryon/{id}", get(tryon::status))
        .route("/tryon/{id}/image", get(tryon::image))
        .route("/admin/quota", get(tryon::quota))
        .fallback(|| async { Problem::missing() })
        .method_not_allowed_fallback(|| async {
            Problem::new(
                StatusCode::METHOD_NOT_ALLOWED,
                "METHOD_NOT_ALLOWED",
                "Use the documented request method.",
            )
        })
        .layer(middleware::from_fn_with_state(app.clone(), guard))
        .with_state(app.clone());
    let router = Router::new().nest("/api", api);
    let path = &app.config.static_dir;
    let index = path.join("index.html");
    let serves_private_data = match (path.canonicalize(), app.config.data_dir.canonicalize()) {
        (Ok(public), Ok(private)) => private.starts_with(public),
        _ => false,
    };
    let router = if index.is_file()
        && !path.join(".env").exists()
        && !path.join(".git").exists()
        && !serves_private_data
    {
        router.fallback_service(ServeDir::new(path).fallback(ServeFile::new(index)))
    } else {
        router
    };
    router.layer(middleware::from_fn(headers))
}

async fn headers(request: Request, next: Next) -> Response {
    let api = request.uri().path().starts_with("/api/");
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    if api {
        headers.insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("private, no-store"),
        );
    }
    for (name, value) in [
        ("x-content-type-options", "nosniff"),
        ("x-frame-options", "DENY"),
        ("referrer-policy", "no-referrer"),
        (
            "permissions-policy",
            "camera=(self), microphone=(), geolocation=()",
        ),
        ("cross-origin-resource-policy", "same-origin"),
        (
            "content-security-policy",
            "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; media-src 'self' blob:; connect-src 'self' data: blob:; font-src 'self' data:; worker-src 'self' blob:; base-uri 'self'; form-action 'self'; object-src 'none'; frame-ancestors 'none'",
        ),
    ] {
        headers.insert(name, HeaderValue::from_static(value));
    }
    response
}

fn origin_allowed(headers: &HeaderMap, public: Option<&str>) -> bool {
    if headers
        .get("sec-fetch-site")
        .is_some_and(|v| v != "same-origin" && v != "none")
    {
        return false;
    }
    let Some(host) = headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<Authority>().ok())
    else {
        return false;
    };
    let local = matches!(host.host(), "localhost" | "127.0.0.1" | "[::1]");
    let origin = match public {
        Some(https) if https.strip_prefix("https://") == Some(host.as_str()) => https.to_owned(),
        _ if local => format!("http://{host}"),
        _ => return false,
    };
    headers
        .get(header::ORIGIN)
        .is_none_or(|v| v == origin.as_str())
}

async fn guard(State(app): State<Shared>, mut req: Request, next: Next) -> ApiResult<Response> {
    if !origin_allowed(req.headers(), app.config.public_origin.as_deref()) {
        return Err(Problem::forbidden());
    }
    let path = req.uri().path();
    let changing = matches!(*req.method(), Method::POST | Method::DELETE);
    let _permit = if changing {
        Some(app.ingress.try_acquire().map_err(|_| Problem::busy())?)
    } else {
        None
    };
    let cookie = req
        .headers()
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let (owner, is_new) = app.store.lock().await.session(cookie, path)?;
    if is_new && path == "/tryon" && app.config.mode == Mode::Live {
        return Err(Problem::new(
            StatusCode::FORBIDDEN,
            "SESSION_REQUIRED",
            "Refresh to establish a private session.",
        ));
    }
    let clear = req.method() == Method::DELETE && path == "/session";
    req.extensions_mut().insert(owner);
    let mut response = timeout(Duration::from_secs(50), next.run(req))
        .await
        .map_err(|_| Problem::busy())?;
    if clear {
        response.headers_mut().insert(
            header::SET_COOKIE,
            HeaderValue::from_static(
                "pf_session=; Path=/api; HttpOnly; SameSite=Strict; Max-Age=0",
            ),
        );
    } else if is_new {
        let value = owner.cookie(app.config.public_origin.is_some());
        response.headers_mut().insert(
            header::SET_COOKIE,
            HeaderValue::from_str(&value).map_err(|_| Problem::busy())?,
        );
    }
    Ok(response)
}

async fn health(State(app): State<Shared>) -> Json<Value> {
    Json(json!({
        "status":"ok",
        "tryon_mode":app.config.mode,
        "access_required":app.config.mode == Mode::Live,
    }))
}

async fn clear(State(app): State<Shared>, Extension(owner): Extension<Owner>) -> StatusCode {
    app.store.lock().await.clear(owner);
    StatusCode::NO_CONTENT
}

async fn fit_check(input: Result<Json<fit::Input>, JsonRejection>) -> ApiResult<Json<fit::Fit>> {
    Ok(Json(input?.0.evaluate()?))
}
