//! Parse only named fields. Files are bounded in memory, filenames are ignored.

use crate::{
    error::{ApiResult, Problem},
    images::{MAX_FILE, Photo},
};
use axum::{
    extract::multipart::{Multipart, MultipartError, MultipartRejection},
    http::StatusCode,
};
use std::collections::HashMap;

pub type Upload = Result<Multipart, MultipartRejection>;
pub const OVERHEAD: usize = 32_768;

#[derive(Default)]
pub struct Form {
    data: HashMap<String, String>,
    files: HashMap<String, Photo>,
}

impl Form {
    pub async fn read(body: Upload, file_names: &[&str], fields: &[&str]) -> ApiResult<Self> {
        let mut body = body.map_err(|_| Problem::invalid())?;
        let mut form = Self::default();
        while let Some(field) = body.next_field().await.map_err(multipart_error)? {
            let name = field.name().ok_or_else(Problem::invalid)?.to_owned();
            if form.files.contains_key(&name) || form.data.contains_key(&name) {
                return Err(Problem::invalid());
            }
            if file_names.contains(&name.as_str()) {
                let mime = field.content_type().unwrap_or_default().to_owned();
                let bytes = field.bytes().await.map_err(multipart_error)?;
                form.files
                    .insert(name, Photo::checked(bytes, &mime, MAX_FILE)?);
            } else if fields.contains(&name.as_str()) && field.file_name().is_none() {
                let bytes = field.bytes().await.map_err(multipart_error)?;
                if bytes.len() > 512 {
                    return Err(Problem::invalid());
                }
                let value = std::str::from_utf8(&bytes).map_err(|_| Problem::invalid())?;
                form.data.insert(name, value.to_owned());
            } else {
                return Err(Problem::invalid());
            }
        }
        if form.get("consent") != Some("true") {
            return Err(Problem::new(
                StatusCode::FORBIDDEN,
                "CONSENT_REQUIRED",
                "Confirm consent before sending photos.",
            ));
        }
        Ok(form)
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.data.get(name).map(String::as_str)
    }

    pub fn category(&self) -> ApiResult<&'static str> {
        match self.get("category") {
            Some("top") => Ok("top"),
            Some("jacket") => Ok("jacket"),
            _ => Err(Problem::invalid()),
        }
    }

    pub fn take(&mut self, name: &str) -> Option<Photo> {
        self.files.remove(name)
    }
}

fn multipart_error(error: MultipartError) -> Problem {
    if error.status() == StatusCode::PAYLOAD_TOO_LARGE {
        Problem::too_large()
    } else {
        Problem::invalid()
    }
}
