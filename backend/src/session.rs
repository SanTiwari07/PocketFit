//! Short-lived state belongs to one origin/session. Nothing here survives a restart.

use crate::{
    error::{ApiResult, Problem},
    scans::Original,
    tryon::Preview,
};
use std::{
    collections::{HashMap, VecDeque},
    sync::Arc,
    time::Duration,
};
use tokio::time::Instant;
use uuid::Uuid;

const SESSION_TTL: Duration = Duration::from_secs(30 * 60);
pub const MEDIA_TTL: Duration = Duration::from_secs(10 * 60);
const MAX_SESSIONS: usize = 512;
const MAX_SCANS: usize = 12;
const MAX_PIXELS_BYTES: usize = 80_000_000;

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct Owner(Uuid);

impl Owner {
    pub fn cookie(&self, secure: bool) -> String {
        let tag = if secure { "; Secure" } else { "" };
        format!(
            "pf_session={}; HttpOnly; SameSite=Strict; Path=/api{tag}",
            self.0
        )
    }
}

#[derive(Default)]
pub struct Window(VecDeque<Instant>);

impl Window {
    fn check(&mut self, max_per_minute: usize) -> ApiResult<Instant> {
        let now = Instant::now();
        while self
            .0
            .front()
            .is_some_and(|t| *t + Duration::from_secs(60) <= now)
        {
            self.0.pop_front();
        }
        if self.0.len() >= max_per_minute {
            return Err(Problem::limited());
        }
        Ok(now)
    }

    fn consume(&mut self, max_per_minute: usize) -> ApiResult<()> {
        let now = self.check(max_per_minute)?;
        self.0.push_back(now);
        Ok(())
    }

    // A locked window must stop comparing credentials, including valid ones.
    // Check and record failures under the same store lock.
    pub fn verify(&mut self, authorized: impl FnOnce() -> bool) -> ApiResult<()> {
        let now = self.check(15)?;
        if authorized() {
            return Ok(());
        }
        self.0.push_back(now);
        Err(Problem::forbidden())
    }
}

struct Session {
    expires: Instant,
    scans: Window,
    edits: Window,
    tryons: Window,
    live_starts: usize,
}

pub struct Entry<T> {
    pub owner: Owner,
    pub id: String,
    pub expires: Instant,
    pub item: T,
}

#[derive(Default)]
pub struct Store {
    users: HashMap<Owner, Session>,
    scans: VecDeque<Entry<Arc<Original>>>,
    pub jobs: VecDeque<Entry<Preview>>,
    pub preview_failures: Window,
    pub admin_failures: Window,
}

impl Store {
    pub fn sweep(&mut self) {
        let now = Instant::now();
        self.users.retain(|_, session| session.expires > now);
        self.scans
            .retain(|entry| entry.expires > now && self.users.contains_key(&entry.owner));
        // Dropping a pending job also drops its cancellation sender.
        self.jobs
            .retain(|entry| entry.expires > now && self.users.contains_key(&entry.owner));
    }

    pub fn session(&mut self, cookie: &str, path: &str) -> ApiResult<(Owner, bool)> {
        self.sweep();
        let owner = cookie
            .split(';')
            .filter_map(|item| item.trim().strip_prefix("pf_session="))
            .find_map(|v| Uuid::parse_str(v).ok().map(Owner))
            .filter(|id| self.users.contains_key(id));
        let is_new = owner.is_none();
        if is_new && self.users.len() >= MAX_SESSIONS {
            // Anonymous health probes do not keep cookies. Evict an idle session
            // without private state instead of allowing probes to fill every slot.
            let evict = self
                .users
                .iter()
                .filter(|(owner, _)| {
                    !self.scans.iter().any(|s| s.owner == **owner)
                        && !self.jobs.iter().any(|j| j.owner == **owner)
                })
                .min_by_key(|(_, session)| session.expires)
                .map(|(owner, _)| *owner)
                .ok_or_else(Problem::busy)?;
            self.users.remove(&evict);
        }
        let owner = owner.unwrap_or_else(|| Owner(Uuid::new_v4()));
        let expires = Instant::now() + SESSION_TTL;
        let user = self.users.entry(owner).or_insert_with(|| Session {
            expires,
            scans: Window::default(),
            edits: Window::default(),
            tryons: Window::default(),
            live_starts: 0,
        });
        user.expires = expires;
        match path {
            "/garment/measure" => user.scans.consume(20)?,
            "/garment/remeasure" => user.edits.consume(90)?,
            "/tryon" => user.tryons.consume(8)?,
            _ => {}
        }
        Ok((owner, is_new))
    }

    pub fn clear(&mut self, owner: Owner) {
        self.users.remove(&owner);
        self.sweep();
    }

    pub fn check(&self, owner: Owner) -> ApiResult<()> {
        if self.users.contains_key(&owner) {
            Ok(())
        } else {
            Err(Problem::missing())
        }
    }

    pub fn record_start(&mut self, owner: Owner) -> ApiResult<()> {
        let session = self.users.get_mut(&owner).ok_or_else(Problem::missing)?;
        if session.live_starts >= 10 {
            return Err(Problem::limited());
        }
        session.live_starts += 1;
        Ok(())
    }

    pub fn save_scan(&mut self, owner: Owner, id: String, original: Original) -> ApiResult<()> {
        self.check(owner)?;
        let mut bytes = self
            .scans
            .iter()
            .map(|s| s.item.pixels.len())
            .sum::<usize>();
        while self.scans.len() >= MAX_SCANS || bytes + original.pixels.len() > MAX_PIXELS_BYTES {
            let evicted = self.scans.pop_front().ok_or_else(Problem::busy)?;
            bytes -= evicted.item.pixels.len();
        }
        self.scans.push_back(Entry {
            owner,
            id,
            item: Arc::new(original),
            expires: Instant::now() + MEDIA_TTL,
        });
        Ok(())
    }

    pub fn scan(&self, owner: Owner, id: &str) -> ApiResult<Arc<Original>> {
        self.scans
            .iter()
            .find(|s| s.owner == owner && s.id == id && s.expires > Instant::now())
            .map(|s| s.item.clone())
            .ok_or_else(Problem::missing)
    }
}
