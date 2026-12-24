//! One asynchronous job per session and normalized photo pair. No uploads in mock mode.

use crate::{
    Shared,
    config::{Config, Mode},
    error::{ApiResult, Problem},
    forms::{Form, Upload},
    guard::{self, Risk},
    images::Photo,
    provider::{self, Clothsy},
    quota::{Ledger, Outcome},
    session::{Entry, MEDIA_TTL, Owner, Store},
};
use axum::{
    Extension, Json,
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
use tokio::{
    sync::oneshot,
    time::{Instant, timeout},
};
use uuid::Uuid;

// Below the ledger's 180 second hold. The browser waits slightly longer.
const JOB_LIMIT: Duration = Duration::from_secs(170);
const DELIVERY_TTL: Duration = Duration::from_secs(120);
const MAX_TITLE: usize = 120;
const MAX_JOBS: usize = 20;

pub struct Engine {
    pub client: Clothsy,
    pub ledger: Ledger,
}

impl Engine {
    pub fn new(config: &Config) -> ApiResult<Self> {
        Ok(Self {
            client: Clothsy::new(&config.key, config.scope)?,
            ledger: Ledger::init(&config.data_dir, config.scope)?,
        })
    }
}

pub struct Prepared {
    pub title: String,
    pub person: Bytes,
    pub garment: Bytes,
}

impl Prepared {
    fn fingerprint(&self) -> [u8; 32] {
        let mut hash = Sha256::new();
        hash.update(Sha256::digest(&self.title));
        hash.update(Sha256::digest(&self.person));
        hash.update(Sha256::digest(&self.garment));
        hash.finalize().into()
    }
}

#[derive(Serialize, Default, Clone)]
pub struct Timing {
    pub upload_ms: Option<u128>,
    pub provider_ms: Option<u128>,
    pub total_ms: Option<u128>,
}

#[derive(Serialize, Clone)]
pub struct Job {
    id: String,
    status: &'static str,
    mode: &'static str,
    image: Option<String>,
    code: Option<&'static str>,
    message: Option<String>,
    timing: Timing,
}

pub struct Preview {
    response: Job,
    photo: Option<Photo>,
    fingerprint: Option<[u8; 32]>,
    cache: bool,
    // Dropped on explicit deletion, expiry or completion. The task listens for closure.
    stop: Option<oneshot::Sender<()>>,
}

fn previous(
    store: &mut Store,
    owner: Owner,
    fingerprint: [u8; 32],
    cache: bool,
    start: Instant,
) -> Option<Job> {
    for entry in store.jobs.iter_mut().rev() {
        let item = &mut entry.item;
        if entry.owner != owner
            || item.fingerprint != Some(fingerprint)
            || entry.expires <= Instant::now()
        {
            continue;
        }
        let mut job = item.response.clone();
        if job.status == "pending" {
            // Duplicates cannot silently extend the original consent.
            item.cache &= cache;
            return Some(job);
        }
        if job.status == "failed" {
            // Only ambiguous or paid-but-unavailable failures retain the fingerprint.
            return Some(job);
        }
        if item.cache && item.photo.is_some() {
            // An earlier opt-in already covers this result. A later opt-out must
            // never trigger a second provider call or extend retention.
            if !cache {
                item.cache = false;
                item.fingerprint = None;
                entry.expires = entry.expires.min(Instant::now() + DELIVERY_TTL);
            }
            job.mode = "cached";
            job.timing = Timing {
                total_ms: Some(start.elapsed().as_millis()),
                ..Timing::default()
            };
            return Some(job);
        }
    }
    None
}

pub async fn create(
    State(app): State<Shared>,
    Extension(owner): Extension<Owner>,
    body: Upload,
) -> ApiResult<(StatusCode, Json<Job>)> {
    let start = Instant::now();
    let mut form = Form::read(
        body,
        &["person", "garment"],
        &["category", "consent", "cache", "access_code", "title"],
    )
    .await?;
    let live = match app.config.mode {
        Mode::Mock => false,
        Mode::Unavailable => return Err(Problem::unavailable()),
        Mode::Live => {
            let code = form.get("access_code").unwrap_or("");
            app.store
                .lock()
                .await
                .preview_failures
                .verify(|| app.config.can_preview(code))
                .map_err(|error| match error.status {
                    StatusCode::FORBIDDEN => Problem::new(
                        StatusCode::FORBIDDEN,
                        "ACCESS_DENIED",
                        "That preview access code isn’t right. Check it and try again.",
                    ),
                    _ => error,
                })?;
            true
        }
    };
    // The provider uses this description to place the garment.
    let title = match form.get("title").map(str::trim).unwrap_or_default() {
        "" if form.category()? == "jacket" => "Jacket".to_owned(),
        "" => "Top".to_owned(),
        text if text.chars().count() <= MAX_TITLE && !text.chars().any(char::is_control) => {
            form.category()?;
            text.to_owned()
        }
        _ => return Err(Problem::invalid()),
    };
    let cache = match form.get("cache") {
        Some("true") => true,
        None | Some("false") => false,
        _ => return Err(Problem::invalid()),
    };
    let garment = form.take("garment").ok_or_else(Problem::invalid)?;
    let person = form.take("person");
    if live != person.is_some() {
        return Err(Problem::invalid());
    }
    let input = app
        .process(move || {
            let garment = garment.for_provider()?;
            let person = person
                .map(Photo::for_provider)
                .transpose()?
                .unwrap_or_default();
            Ok(Prepared {
                title,
                person,
                garment,
            })
        })
        .await?;
    let hash = input.fingerprint();
    let mut store = app.store.lock().await;
    store.check(owner)?;
    if let Some(job) = previous(&mut store, owner, hash, cache, start) {
        return Ok((StatusCode::OK, Json(job)));
    }
    // Two active jobs at 2.5 s between provider polls stay below 60 polls/minute.
    if live && store.jobs.iter().filter(|e| e.item.stop.is_some()).count() >= 2 {
        return Err(Problem::busy());
    }
    if store.jobs.len() >= MAX_JOBS {
        let pos = store
            .jobs
            .iter()
            .position(|e| e.item.stop.is_none() && e.item.fingerprint.is_none());
        if let Some(index) = pos {
            store.jobs.remove(index);
        } else {
            return Err(Problem::busy());
        }
    }
    if live {
        store.record_start(owner)?;
    }
    let id = Uuid::new_v4().to_string();
    let job = Job {
        id: id.clone(),
        status: "pending",
        mode: if live { "live" } else { "mock" },
        image: None,
        code: None,
        message: None,
        timing: Timing::default(),
    };
    let (tx, stop) = oneshot::channel();
    store.jobs.push_back(Entry {
        id: id.clone(),
        owner,
        expires: Instant::now() + MEDIA_TTL,
        item: Preview {
            response: job.clone(),
            photo: None,
            fingerprint: Some(hash),
            cache,
            stop: Some(tx),
        },
    });
    drop(store);
    tokio::spawn(async move {
        run(app, owner, id, input, stop, start).await;
    });
    Ok((StatusCode::ACCEPTED, Json(job)))
}

/// Withholds a finished image when clothing outside the selected garment changed. Any
/// doubt counts against the image. The caller drops it, so it is never stored or served.
async fn inspect(app: &Shared, person: Bytes, garment: Bytes, photo: Photo) -> ApiResult<Photo> {
    let withheld = |message: &'static str| {
        Problem::new(StatusCode::UNPROCESSABLE_ENTITY, "RESULT_WITHHELD", message)
    };
    app.process(move || {
        let input = |bytes| {
            Photo {
                bytes,
                mime: "image/jpeg",
            }
            .decode()
        };
        let verdict = match (input(person), input(garment), photo.decode()) {
            (Ok(person), Ok(garment), Ok(result)) => guard::check(&person, &garment, &result),
            _ => Err(Risk::Unverified),
        };
        match verdict {
            Ok(()) => Ok(photo),
            Err(Risk::Unverified) => Err(withheld(
                "We hid this preview because we couldn’t check that only the garment changed.",
            )),
            Err(risk) => {
                eprintln!("Preview withheld: {risk:?}.");
                Err(withheld(
                    "We hid this preview because the AI changed more than the garment, such as other clothing.",
                ))
            }
        }
    })
    .await
}

async fn run(
    app: Shared,
    owner: Owner,
    id: String,
    input: Prepared,
    mut stop: oneshot::Receiver<()>,
    start: Instant,
) {
    let mut timing = Timing::default();
    let mut outcome = Outcome::Released;
    let result = if let Some(engine) = app.engine.as_ref() {
        let preflight = engine
            .ledger
            .reserve(app.config.pool, engine.client.balance());
        match preflight.await {
            Err(error) => Err(error),
            Ok(reservation) => {
                let (person, garment) = (input.person.clone(), input.garment.clone());
                let result = tokio::select! {
                    biased;
                    _ = &mut stop => Err(Problem::missing()),
                    response = timeout(JOB_LIMIT, engine.client.preview(input, &mut timing, &mut outcome)) =>
                        response.unwrap_or_else(|_|Err(provider::timeout())),
                };
                // A failure to write here leaves the original hold counted against the limit.
                if engine.ledger.settle(reservation, outcome).await.is_err() {
                    eprintln!("Preview settlement unavailable. Reservation remains held.");
                }
                match result {
                    Ok(photo) => inspect(&app, person, garment, photo).await.map(Some),
                    Err(error) => Err(error),
                }
            }
        }
    } else {
        Ok(None)
    };
    let mut store = app.store.lock().await;
    let Some(record) = store
        .jobs
        .iter_mut()
        .find(|e| e.owner == owner && e.id == id)
    else {
        return;
    };
    let preview = &mut record.item;
    let job = &mut preview.response;
    timing.total_ms = Some(start.elapsed().as_millis());
    job.timing = timing;
    preview.stop = None;
    record.expires = Instant::now()
        + if preview.cache || result.is_err() {
            MEDIA_TTL
        } else {
            DELIVERY_TTL
        };
    match result {
        Ok(Some(photo)) => {
            job.status = "success";
            job.image = Some(format!("/api/tryon/{id}/image"));
            preview.photo = Some(photo);
            if !preview.cache {
                preview.fingerprint = None;
            }
        }
        Ok(None) => {
            job.status = "success";
            job.message = Some(
                "Mock preview only. No photo went to Clothsy and no try-on was generated."
                    .to_owned(),
            );
            preview.fingerprint = None;
        }
        Err(error) => {
            job.status = "failed";
            job.code = Some(error.code);
            job.message = Some(match outcome {
                Outcome::Uncertain => format!("{} Credit status is unconfirmed. Do not resubmit.", error.message),
                Outcome::Spent if error.code == "RESULT_WITHHELD" => format!("{} It used one credit. Try another garment or a full-length photo.", error.message),
                Outcome::Spent => "The provider completed this preview, but the image is unavailable. Do not resubmit.".into(),
                Outcome::Released => {
                    preview.fingerprint = None;
                    error.message.into_owned()
                }
            });
        }
    }
}

pub async fn status(
    State(app): State<Shared>,
    Extension(owner): Extension<Owner>,
    Path(id): Path<String>,
) -> ApiResult<Json<Job>> {
    let store = app.store.lock().await;
    let record = store
        .jobs
        .iter()
        .find(|e| e.owner == owner && e.id == id && e.expires > Instant::now())
        .ok_or_else(Problem::missing)?;
    Ok(Json(record.item.response.clone()))
}

pub async fn image(
    State(app): State<Shared>,
    Extension(owner): Extension<Owner>,
    Path(id): Path<String>,
) -> ApiResult<Response> {
    let store = app.store.lock().await;
    let photo = store
        .jobs
        .iter()
        .find(|e| e.owner == owner && e.id == id && e.expires > Instant::now())
        .and_then(|e| e.item.photo.as_ref())
        .ok_or_else(Problem::missing)?;
    Ok(([(header::CONTENT_TYPE, photo.mime)], photo.bytes.clone()).into_response())
}

pub async fn quota(State(app): State<Shared>, headers: HeaderMap) -> ApiResult<Json<Value>> {
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("");
    app.store
        .lock()
        .await
        .admin_failures
        .verify(|| app.config.can_admin(token))?;
    let engine = app.engine.as_ref().ok_or_else(Problem::unavailable)?;
    let balances = engine.ledger.balances().await?;
    Ok(Json(
        json!({"active_pool":app.config.pool, "pools":balances}),
    ))
}
