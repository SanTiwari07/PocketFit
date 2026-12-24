//! Clothsy's documented asynchronous API. Never forward upstream messages, tokens or links.

use crate::{
    error::{ApiResult, Problem},
    images::{MAX_RESULT, Photo},
    quota::{Outcome, Scope},
    tryon::{Prepared, Timing},
};
use axum::{
    body::Bytes,
    http::{StatusCode, header},
};
use reqwest::{Client, RequestBuilder, Response, Url, multipart, redirect};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::json;
use std::time::Duration;
use tokio::{
    sync::Mutex,
    time::{Instant, sleep},
};
use uuid::Uuid;

const ORIGIN: &str = "https://api.clothsyai.fabricvton.com";
const JSON_LIMIT: usize = 32 * 1024;

pub struct Clothsy {
    origin: String,
    key: String,
    scope: Scope,
    http: Client,
    retry_at: Mutex<Instant>,
}

#[derive(Deserialize)]
struct Account {
    credits: u32,
    scope: String,
}

#[derive(Deserialize)]
struct Image {
    id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RemoteJob {
    id: String,
    status: String,
    result_url: Option<String>,
}

impl Clothsy {
    pub fn new(key: &str, scope: Scope) -> ApiResult<Self> {
        Self::build(key, scope, ORIGIN, true)
    }

    fn build(key: &str, scope: Scope, origin: &str, https_only: bool) -> ApiResult<Self> {
        let http = Client::builder()
            .https_only(https_only)
            .no_proxy()
            .timeout(Duration::from_secs(18))
            .connect_timeout(Duration::from_secs(5))
            .redirect(redirect::Policy::none())
            .retry(reqwest::retry::never())
            .build()
            .map_err(|_| Problem::unavailable())?;
        Ok(Self {
            origin: origin.to_owned(),
            key: key.to_owned(),
            scope,
            http,
            retry_at: Mutex::new(Instant::now()),
        })
    }

    #[cfg(test)]
    pub fn local_fixture(address: std::net::SocketAddr, key: &str, scope: Scope) -> Self {
        assert!(address.ip().is_loopback());
        Self::build(key, scope, &format!("http://{address}"), false).unwrap()
    }

    fn api(&self, path: &str) -> String {
        format!("{}/api/v1/{path}", self.origin)
    }

    async fn request<T: DeserializeOwned>(
        &self,
        builder: RequestBuilder,
        expected: StatusCode,
    ) -> ApiResult<T> {
        if *self.retry_at.lock().await > Instant::now() {
            return Err(Problem::limited());
        }
        let response = builder
            .bearer_auth(&self.key)
            .send()
            .await
            .map_err(transport)?;
        let status = response.status();
        if status == StatusCode::TOO_MANY_REQUESTS {
            let wait = response
                .headers()
                .get(header::RETRY_AFTER)
                .and_then(|h| h.to_str().ok())
                .and_then(|s| s.parse::<u32>().ok())
                .unwrap_or(60)
                .max(1);
            let mut at = self.retry_at.lock().await;
            *at = (*at).max(Instant::now() + Duration::from_secs(u64::from(wait)));
            return Err(Problem::limited());
        }
        let bytes = bounded(response, JSON_LIMIT).await?;
        if status != expected {
            let body = serde_json::from_slice::<serde_json::Value>(&bytes).unwrap_or_default();
            return Err(upstream(status, body.get("code").and_then(|v| v.as_str())));
        }
        serde_json::from_slice(&bytes).map_err(|_| protocol())
    }

    pub async fn balance(&self) -> ApiResult<u32> {
        let account: Account = self
            .request(self.http.get(self.api("account")), StatusCode::OK)
            .await?;
        // A personal account balance is only spent when the operator configured it explicitly.
        if account.scope != self.scope.name() {
            return Err(Problem::unavailable());
        }
        if account.credits == 0 {
            return Err(Problem::exhausted());
        }
        Ok(account.credits)
    }

    async fn upload(&self, bytes: Bytes) -> ApiResult<String> {
        let file = multipart::Part::stream(bytes)
            .file_name("input.jpg")
            .mime_str("image/jpeg")
            .map_err(|_| Problem::unavailable())?;
        let body = multipart::Form::new().part("file", file);
        let response: Image = self
            .request(
                self.http.post(self.api("images")).multipart(body),
                StatusCode::CREATED,
            )
            .await?;
        if !response.id.starts_with("img_") || !(5..=600).contains(&response.id.len()) {
            return Err(protocol());
        }
        Ok(response.id)
    }

    async fn create(
        &self,
        person: String,
        garment: String,
        title: &str,
        outcome: &mut Outcome,
    ) -> ApiResult<String> {
        let body = json!({
            "personImageId": person, "garmentImageId": garment,
            "title": title,
            "consent": true,
        });
        let key = Uuid::new_v4().to_string();
        let mut ambiguous = false;
        // An interrupted POST may have succeeded. At most one retry, always the same key.
        for attempt in 0..=1 {
            *outcome = Outcome::Uncertain;
            let request = self
                .http
                .post(self.api("tryons"))
                .header("Idempotency-Key", &key)
                .json(&body);
            match self
                .request::<RemoteJob>(request, StatusCode::ACCEPTED)
                .await
            {
                Ok(job) => {
                    if job.status != "pending" || !valid_id(&job.id) {
                        return Err(protocol());
                    }
                    return Ok(job.id);
                }
                Err(error) => {
                    let refused = error.status.is_client_error() || error.code == "START_FAILED";
                    ambiguous |= !refused;
                    if !ambiguous {
                        *outcome = Outcome::Released;
                    }
                    if attempt == 1
                        || !matches!(
                            error.code,
                            "START_FAILED"
                                | "PROVIDER_FAILURE"
                                | "NETWORK_ERROR"
                                | "PREVIEW_TIMEOUT"
                        )
                    {
                        return Err(error);
                    }
                    sleep(Duration::from_secs(1)).await;
                }
            }
        }
        Err(protocol())
    }

    pub async fn preview(
        &self,
        input: Prepared,
        timing: &mut Timing,
        outcome: &mut Outcome,
    ) -> ApiResult<Photo> {
        let start = Instant::now();
        let (garment, person) =
            tokio::try_join!(self.upload(input.garment), self.upload(input.person))?;
        timing.upload_ms = Some(start.elapsed().as_millis());
        let start = Instant::now();
        let id = self.create(person, garment, &input.title, outcome).await?;
        let path = self.api(&format!("tryons/{id}"));
        let mut failed_reads = 0;
        // The caller bounds the whole job. Giving up early would abandon a paid result.
        loop {
            sleep(Duration::from_millis(2500)).await;
            let progress: RemoteJob = match self.request(self.http.get(&path), StatusCode::OK).await
            {
                // Reading the same id is safe. Never turn a failed status read into a new create.
                Err(error)
                    if failed_reads < 5 && (transient(&error) || error.code == "RATE_LIMITED") =>
                {
                    failed_reads += 1;
                    let resume = *self.retry_at.lock().await;
                    tokio::time::sleep_until(resume).await;
                    continue;
                }
                other => other?,
            };
            failed_reads = 0;
            if progress.id != id {
                return Err(protocol());
            }
            match progress.status.as_str() {
                "pending" => continue,
                "failed" => {
                    *outcome = Outcome::Released;
                    timing.provider_ms = Some(start.elapsed().as_millis());
                    return Err(Problem::new(
                        StatusCode::UNPROCESSABLE_ENTITY,
                        "TRYON_FAILED",
                        "The preview could not be made. Check the photos and try again.",
                    ));
                }
                "success" => {
                    // Billing depends on provider completion, even if fetching the image later fails.
                    *outcome = Outcome::Spent;
                    timing.provider_ms = Some(start.elapsed().as_millis());
                    let url = progress.result_url.ok_or_else(protocol)?;
                    return self.download(&url).await;
                }
                _ => return Err(protocol()),
            }
        }
    }

    async fn download(&self, link: &str) -> ApiResult<Photo> {
        let url = Url::parse(link).map_err(|_| protocol())?;
        if url.origin().ascii_serialization() != self.origin
            || !url.path().starts_with("/i/")
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
        {
            return Err(protocol());
        }
        // The credit is already spent, so a brief network fault must not lose the image.
        for delay in [1, 2] {
            match self.fetch(url.clone()).await {
                Err(error) if transient(&error) => sleep(Duration::from_secs(delay)).await,
                other => return other,
            }
        }
        self.fetch(url).await
    }

    async fn fetch(&self, url: Url) -> ApiResult<Photo> {
        // Public result URL. Never send the account bearer credential to a result link.
        let response = self.http.get(url).send().await.map_err(transport)?;
        let status = response.status();
        if status != StatusCode::OK {
            // Record only the status. The link itself grants access to the image.
            eprintln!("Preview result returned HTTP {}.", status.as_u16());
            return Err(if status.is_redirection() {
                protocol()
            } else {
                provider_failure(StatusCode::BAD_GATEWAY)
            });
        }
        let bytes = bounded(response, MAX_RESULT).await?;
        Photo::result(bytes).map_err(|_| protocol())
    }
}

fn valid_id(value: &str) -> bool {
    (1..=128).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

async fn bounded(mut response: Response, limit: usize) -> ApiResult<Bytes> {
    if response.content_length().is_some_and(|n| n > limit as u64) {
        return Err(protocol());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(transport)? {
        if chunk.len() > limit - bytes.len() {
            return Err(protocol());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes.into())
}

fn transport(error: reqwest::Error) -> Problem {
    if error.is_timeout() {
        timeout()
    } else {
        Problem::new(
            StatusCode::BAD_GATEWAY,
            "NETWORK_ERROR",
            "Could not reach the preview service.",
        )
    }
}

pub fn timeout() -> Problem {
    Problem::new(
        StatusCode::GATEWAY_TIMEOUT,
        "PREVIEW_TIMEOUT",
        "The preview took too long. Your fit check is still available.",
    )
}

fn transient(error: &Problem) -> bool {
    matches!(
        error.code,
        "NETWORK_ERROR" | "PREVIEW_TIMEOUT" | "PROVIDER_FAILURE"
    )
}

fn provider_failure(status: StatusCode) -> Problem {
    Problem::new(
        status,
        "PROVIDER_FAILURE",
        "The preview service is temporarily unavailable.",
    )
}

fn protocol() -> Problem {
    Problem::new(
        StatusCode::BAD_GATEWAY,
        "INVALID_RESPONSE",
        "The preview service returned an unexpected response.",
    )
}

fn upstream(status: StatusCode, code: Option<&str>) -> Problem {
    use StatusCode as S;
    match (status, code) {
        (S::UNAUTHORIZED, _) => Problem::new(
            S::UNAUTHORIZED,
            "INVALID_API_KEY",
            "The preview service needs a valid credential.",
        ),
        (S::PAYMENT_REQUIRED, _) => Problem::exhausted(),
        (S::FORBIDDEN, _) => Problem::new(
            S::FORBIDDEN,
            "CONSENT_REQUIRED",
            "Confirm image permissions first.",
        ),
        (S::PAYLOAD_TOO_LARGE, _) => Problem::too_large(),
        (S::UNPROCESSABLE_ENTITY, Some("PERSON_PHOTO_REJECTED")) => Problem::new(
            status,
            "PERSON_PHOTO_REJECTED",
            "Use a clear photo showing one consenting adult.",
        ),
        (S::UNPROCESSABLE_ENTITY, Some("GARMENT_REJECTED")) => Problem::new(
            status,
            "GARMENT_REJECTED",
            "Choose another garment for the preview.",
        ),
        (S::UNPROCESSABLE_ENTITY | S::BAD_REQUEST, _) => Problem::new(
            status,
            "IMAGE_REJECTED",
            "Check the photos and try another image.",
        ),
        (S::BAD_GATEWAY, Some("START_FAILED")) => {
            Problem::new(status, "START_FAILED", "The preview could not be started.")
        }
        // Includes gateway errors that arrive without the documented JSON body.
        _ if status.is_server_error() => provider_failure(status),
        _ => protocol(),
    }
}
