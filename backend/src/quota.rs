//! Shared event budget. No session identifiers, photo fingerprints or provider URLs go to disk.
//! A missing final update always counts against the budget, including after a process crash.

use crate::error::{ApiResult, Problem};
use rusqlite::{Connection, OpenFlags, TransactionBehavior, params};
use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    str::FromStr,
    time::Duration,
};

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Pool {
    Smoke,
    Development,
    Evaluation,
    Demo,
    Judge,
    Contingency,
}

/// Which balance the configured key draws on. Matches the provider's own scope names.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scope {
    /// An issued event key with its own allowance.
    Key,
    /// A self-created key that spends the account owner's 20 starter credits.
    Account,
}

impl Scope {
    pub fn name(self) -> &'static str {
        match self {
            Scope::Key => "key",
            Scope::Account => "account",
        }
    }

    // Each allowance has its own ledger, so a later event key starts from a clean count.
    fn file(self) -> &'static str {
        match self {
            Scope::Key => "pocketfit.sqlite3",
            Scope::Account => "pocketfit-account.sqlite3",
        }
    }

    fn limit(self, pool: Pool) -> u32 {
        match (self, pool) {
            (Scope::Key, Pool::Smoke) => 5,
            (Scope::Key, Pool::Development) => 25,
            (Scope::Key, Pool::Evaluation) => 10,
            (Scope::Key, Pool::Demo) => 15,
            (Scope::Key, Pool::Judge) => 30,
            (Scope::Key, Pool::Contingency) => 15,
            (Scope::Account, Pool::Smoke) => 6,
            (Scope::Account, Pool::Demo) => 10,
            (Scope::Account, Pool::Contingency) => 4,
            (Scope::Account, _) => 0,
        }
    }
}

impl FromStr for Scope {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "key" => Ok(Scope::Key),
            "account" => Ok(Scope::Account),
            _ => Err("Set POCKETFIT_KEY_SCOPE to key or account"),
        }
    }
}

const POOLS: [(Pool, &str); 6] = [
    (Pool::Smoke, "smoke"),
    (Pool::Development, "development"),
    (Pool::Evaluation, "evaluation"),
    (Pool::Demo, "demo"),
    (Pool::Judge, "judge"),
    (Pool::Contingency, "contingency"),
];

impl FromStr for Pool {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        POOLS
            .iter()
            .find(|(_, name)| s == *name)
            .map(|p| p.0)
            .ok_or("Invalid POCKETFIT_POOL")
    }
}

#[derive(Serialize, Default)]
pub struct Counts {
    pub spent: u32,
    pub held: u32,
    pub uncertain: u32,
    pub released: u32,
}

#[derive(Serialize)]
pub struct Balance {
    pub pool: Pool,
    pub limit: u32,
    pub remaining: u32,
    #[serde(flatten)]
    pub counts: Counts,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Outcome {
    Released,
    Spent,
    Uncertain,
}

#[derive(Clone)]
pub struct Ledger {
    path: PathBuf,
    scope: Scope,
}

impl Ledger {
    pub fn init(dir: &Path, scope: Scope) -> ApiResult<Self> {
        std::fs::create_dir_all(dir).map_err(|_| Problem::unavailable())?;
        let path = dir.join(scope.file());
        let db = Connection::open(&path).map_err(db_error)?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS reservations (
                id INTEGER PRIMARY KEY,
                pool TEXT NOT NULL,
                state TEXT NOT NULL CHECK(state IN ('held','spent','released','uncertain')),
                created INTEGER NOT NULL DEFAULT(unixepoch())
            );",
        )
        .map_err(db_error)?;
        Ok(Self { path, scope })
    }

    // Each operation opens its own connection. BEGIN IMMEDIATE serializes preflights
    // across connections, without holding a lock during an HTTP request.
    async fn run<T: Send + 'static>(
        &self,
        operation: impl FnOnce(&mut Connection) -> ApiResult<T> + Send + 'static,
    ) -> ApiResult<T> {
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || {
            let mut db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)
                .map_err(db_error)?;
            db.busy_timeout(Duration::from_secs(2)).map_err(db_error)?;
            operation(&mut db)
        })
        .await
        .map_err(|_| Problem::unavailable())?
    }

    pub async fn balances(&self) -> ApiResult<Vec<Balance>> {
        let scope = self.scope;
        self.run(move |db| {
            let tx = db.transaction().map_err(db_error)?;
            balances(&tx, scope)
        })
        .await
    }

    pub async fn reserve(
        &self,
        pool: Pool,
        balance: impl Future<Output = ApiResult<u32>>,
    ) -> ApiResult<i64> {
        // Do not hold SQLite locks across a network call. A concurrent job may
        // transition from held to spent while this balance request is in flight.
        // Count those completions too, even if the remote reply is already stale.
        let before = self.balances().await?;
        if !before.iter().any(|r| r.pool == pool && r.remaining > 0) {
            return Err(Problem::exhausted());
        }
        let spent_before: u32 = before.iter().map(|r| r.counts.spent).sum();
        let remote_credits = balance.await?;
        let scope = self.scope;
        self.run(move |db| {
            let tx = db
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(db_error)?;
            let rows = balances(&tx, scope)?;
            let remaining = |p| rows.iter().find(|r| r.pool == p).map_or(0, |r| r.remaining);
            let protected = if pool == Pool::Judge {
                0
            } else {
                remaining(Pool::Judge)
            };
            let unconfirmed: u32 = rows
                .iter()
                .map(|r| r.counts.held + r.counts.uncertain)
                .sum();
            let spent_now: u32 = rows.iter().map(|r| r.counts.spent).sum();
            let recent_spend = spent_now.saturating_sub(spent_before);
            if remaining(pool) == 0 || remote_credits <= protected + unconfirmed + recent_spend {
                return Err(Problem::exhausted());
            }
            // At most two create attempts per reservation, 12 per account per minute.
            let recent: u32 = tx
                .query_row(
                    "SELECT count(*) FROM reservations WHERE created >= unixepoch() - 60",
                    [],
                    |row| row.get(0),
                )
                .map_err(db_error)?;
            if recent >= 6 {
                return Err(Problem::limited());
            }
            let name = POOLS
                .iter()
                .find(|entry| entry.0 == pool)
                .ok_or_else(Problem::unavailable)?
                .1;
            tx.execute(
                "INSERT INTO reservations(pool,state) VALUES (?1,'held')",
                [name],
            )
            .map_err(db_error)?;
            let id = tx.last_insert_rowid();
            tx.commit().map_err(db_error)?;
            Ok(id)
        })
        .await
    }

    pub async fn settle(&self, id: i64, outcome: Outcome) -> ApiResult<()> {
        self.run(move |db| {
            let state = match outcome {
                Outcome::Released => "released",
                Outcome::Spent => "spent",
                Outcome::Uncertain => "uncertain",
            };
            let changed = db
                .execute(
                    "UPDATE reservations SET state=?1 WHERE id=?2 AND state='held'",
                    params![state, id],
                )
                .map_err(db_error)?;
            if changed != 1 {
                return Err(Problem::unavailable());
            }
            Ok(())
        })
        .await
    }
}

fn db_error(_: rusqlite::Error) -> Problem {
    Problem::unavailable()
}

fn balances(db: &Connection, scope: Scope) -> ApiResult<Vec<Balance>> {
    let mut query = db.prepare(
        "SELECT
            count(*) FILTER (WHERE state='spent'),
            count(*) FILTER (WHERE state='held' AND created >= unixepoch() - 180),
            count(*) FILTER (WHERE state='uncertain' OR (state='held' AND created < unixepoch() - 180)),
            count(*) FILTER (WHERE state='released')
        FROM reservations WHERE pool=?1"
    ).map_err(db_error)?;
    POOLS
        .into_iter()
        .map(|(pool, name)| {
            let limit = scope.limit(pool);
            let counts = query
                .query_row([name], |row| {
                    Ok(Counts {
                        spent: row.get(0)?,
                        held: row.get(1)?,
                        uncertain: row.get(2)?,
                        released: row.get(3)?,
                    })
                })
                .map_err(db_error)?;
            let remaining = limit.saturating_sub(counts.spent + counts.held + counts.uncertain);
            Ok(Balance {
                pool,
                limit,
                remaining,
                counts,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn balance(credits: u32) -> impl Future<Output = ApiResult<u32>> {
        std::future::ready(Ok(credits))
    }

    #[tokio::test]
    async fn budget_survives_racing_connections_and_restart() {
        let dir = tempfile::tempdir().unwrap();
        let ledger = Ledger::init(dir.path(), Scope::Key).unwrap();
        let mut tasks = tokio::task::JoinSet::new();
        for _ in 0..14 {
            let ledger = ledger.clone();
            tasks.spawn(async move { ledger.reserve(Pool::Smoke, balance(100)).await });
        }
        let mut reservations = vec![];
        while let Some(result) = tasks.join_next().await {
            match result.unwrap() {
                Ok(id) => reservations.push(id),
                Err(e) => assert_eq!(e.code, "INSUFFICIENT_CREDITS"),
            }
        }
        assert_eq!(reservations.len(), 5);
        ledger
            .settle(reservations[0], Outcome::Spent)
            .await
            .unwrap();
        ledger
            .settle(reservations[1], Outcome::Uncertain)
            .await
            .unwrap();
        ledger
            .settle(reservations[2], Outcome::Released)
            .await
            .unwrap();
        assert!(
            ledger
                .settle(reservations[0], Outcome::Released)
                .await
                .is_err()
        );
        let next = Ledger::init(dir.path(), Scope::Key).unwrap();
        let totals = next.balances().await.unwrap();
        let smoke = &totals[0];
        assert_eq!(totals.iter().map(|r| r.limit).sum::<u32>(), 100);
        assert_eq!(
            (
                smoke.remaining,
                smoke.counts.spent,
                smoke.counts.held,
                smoke.counts.uncertain,
                smoke.counts.released
            ),
            (1, 1, 2, 1, 1)
        );
        next.reserve(Pool::Smoke, balance(100)).await.unwrap();
        assert_eq!(
            next.reserve(Pool::Judge, balance(100))
                .await
                .unwrap_err()
                .code,
            "RATE_LIMITED"
        );
    }

    #[tokio::test]
    async fn starter_credits_have_a_hard_testing_cap_and_their_own_ledger() {
        let dir = tempfile::tempdir().unwrap();
        let ledger = Ledger::init(dir.path(), Scope::Account).unwrap();
        for _ in 0..6 {
            let id = ledger.reserve(Pool::Smoke, balance(20)).await.unwrap();
            ledger.settle(id, Outcome::Spent).await.unwrap();
        }
        let refused = ledger.reserve(Pool::Smoke, balance(14)).await;
        assert_eq!(refused.unwrap_err().code, "INSUFFICIENT_CREDITS");
        assert!(ledger.reserve(Pool::Judge, balance(14)).await.is_err());
        let totals = ledger.balances().await.unwrap();
        assert_eq!(totals.iter().map(|r| r.limit).sum::<u32>(), 20);
        let event = Ledger::init(dir.path(), Scope::Key).unwrap();
        assert_eq!(event.balances().await.unwrap()[0].remaining, 5);
    }

    #[tokio::test]
    async fn protects_judges_and_uses_real_balance() {
        let dir = tempfile::tempdir().unwrap();
        let ledger = Ledger::init(dir.path(), Scope::Key).unwrap();
        assert!(
            ledger
                .reserve(Pool::Development, balance(30))
                .await
                .is_err()
        );
        let id = ledger.reserve(Pool::Judge, balance(30)).await.unwrap();
        assert!(ledger.reserve(Pool::Smoke, balance(30)).await.is_err());
        ledger.settle(id, Outcome::Spent).await.unwrap();
        assert!(ledger.reserve(Pool::Demo, balance(29)).await.is_err());
        assert!(ledger.reserve(Pool::Development, balance(30)).await.is_ok());
        assert!(ledger.reserve(Pool::Judge, balance(1)).await.is_err());
    }

    #[tokio::test]
    async fn delayed_credit_reply_cannot_spend_a_judge_credit() {
        let dir = tempfile::tempdir().unwrap();
        let ledger = Ledger::init(dir.path(), Scope::Key).unwrap();
        let last = ledger.reserve(Pool::Smoke, balance(31)).await.unwrap();
        let stale_balance = async {
            // A second request read 31 just before the first preview completed.
            ledger.settle(last, Outcome::Spent).await.unwrap();
            Ok(31)
        };
        let err = ledger
            .reserve(Pool::Smoke, stale_balance)
            .await
            .unwrap_err();
        assert_eq!(err.code, "INSUFFICIENT_CREDITS");
        assert_eq!(ledger.balances().await.unwrap()[0].counts.held, 0);
    }
}
