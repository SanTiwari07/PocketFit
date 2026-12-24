//! The only place that reads environment variables. Secrets are never Debug-printed.
use crate::quota::{Pool, Scope};
use std::{collections::HashMap, env, net::SocketAddr, path::PathBuf};
use subtle::ConstantTimeEq;

pub struct Config {
    pub bind: SocketAddr,
    pub public_origin: Option<String>,
    pub static_dir: PathBuf,
    pub data_dir: PathBuf,
    pub pool: Pool,
    pub scope: Scope,
    pub mode: Mode,
    pub key: String,
    pub access: String,
    pub admin: String,
}

#[derive(PartialEq, Clone, Copy, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Mock,
    Live,
    Unavailable,
}

impl Config {
    pub fn load() -> Result<Self, &'static str> {
        // Read this project's .env only. Process variables have precedence.
        let mut vars = HashMap::new();
        if std::path::Path::new(".env").is_file() {
            let file = dotenvy::from_path_iter(".env").map_err(|_| "Cannot open .env")?;
            for var in file {
                let (name, value) = var.map_err(|_| "Invalid .env entry")?;
                vars.insert(name, value);
            }
        }
        let read = |key: &str| {
            env::var(key)
                .ok()
                .or_else(|| vars.get(key).cloned())
                .unwrap_or_default()
        };
        let args: Vec<_> = env::args().skip(1).collect();
        let bind = match args.as_slice() {
            [] => None,
            [flag, value] if flag == "--bind" => Some(value.as_str()),
            _ => return Err("Usage: pocketfit-server [--bind 127.0.0.1:8000]"),
        };
        Self::parse(read, bind)
    }

    pub fn parse(read: impl Fn(&str) -> String, bind: Option<&str>) -> Result<Self, &'static str> {
        let value = |name, default: &str| {
            let v = read(name);
            if v.is_empty() { default.to_owned() } else { v }
        };
        let default = format!(
            "{}:{}",
            value("POCKETFIT_HOST", "127.0.0.1"),
            value("PORT", "8000")
        );
        let bind = bind
            .unwrap_or(&default)
            .parse()
            .map_err(|_| "Invalid host or port")?;
        let origin = read("POCKETFIT_PUBLIC_ORIGIN")
            .trim_end_matches('/')
            .to_ascii_lowercase();
        let public_origin = if origin.is_empty() {
            None
        } else {
            let url = reqwest::Url::parse(&origin).map_err(|_| "Invalid public origin")?;
            if url.scheme() != "https" || url.origin().ascii_serialization() != origin {
                return Err(
                    "Set POCKETFIT_PUBLIC_ORIGIN to the public HTTPS origin without a path",
                );
            }
            Some(origin)
        };
        let key = read("CLOTHSY_API_KEY");
        let access = read("POCKETFIT_ACCESS_CODE");
        let admin = read("POCKETFIT_ADMIN_TOKEN");
        let mode = match value("POCKETFIT_TRYON_MODE", "mock").as_str() {
            "mock" => Mode::Mock,
            "live" if !read("CI").is_empty() => Mode::Mock,
            "live" if valid(&key, 1) && valid(&access, 16) && key != access => Mode::Live,
            "live" => Mode::Unavailable,
            _ => return Err("Set POCKETFIT_TRYON_MODE to mock or live"),
        };
        Ok(Self {
            bind,
            public_origin,
            static_dir: PathBuf::from(value("POCKETFIT_STATIC_DIR", "../frontend/dist")),
            data_dir: PathBuf::from(value("POCKETFIT_DATA_DIR", ".data")),
            pool: value("POCKETFIT_POOL", "smoke").parse()?,
            scope: value("POCKETFIT_KEY_SCOPE", "key").parse()?,
            mode,
            key,
            access,
            admin,
        })
    }

    pub fn can_preview(&self, code: &str) -> bool {
        self.mode == Mode::Live && bool::from(self.access.as_bytes().ct_eq(code.as_bytes()))
    }

    pub fn can_admin(&self, token: &str) -> bool {
        self.mode == Mode::Live
            && valid(&self.admin, 24)
            && self.admin != self.key
            && self.admin != self.access
            && bool::from(self.admin.as_bytes().ct_eq(token.as_bytes()))
    }
}

fn valid(value: &str, min: usize) -> bool {
    (min..=512).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_graphic())
}
