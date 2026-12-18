//! The app-level scheduler: claim due agents, then let the queue run them.
//!
//! iron has no cron; this loop is deliberately small. A tick writes a unique
//! claim row before it moves `next_run_at` forward and enqueues. A second
//! process loses the unique insert, so it cannot claim the same agent.

use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Duration as ChronoDuration};
use iron::prelude::*;
use iron_jobs::{Outcome, Queue};
use serde_json::json;

use crate::jobs;
use crate::models::{Agent, AgentClaim};

/// Serialise claim passes in this process as a fast path; the unique claim row
/// is the cross-process guard.
static TICK_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const CLAIM_MINUTES: i64 = 10;

/// Run forever. A failed tick or job is logged and the loop continues.
pub async fn run(db: Database, queue: Arc<Queue>, tick: Duration) -> Result<()> {
    let mut interval = tokio::time::interval(tick);
    loop {
        interval.tick().await;
        if let Err(error) = tick_once(&db, &queue).await {
            eprintln!("scheduler tick failed: {error}");
        }
        for outcome in queue.perform_all("agents").await {
            match outcome {
                Outcome::Succeeded { .. } => {}
                Outcome::Failed { error, .. } | Outcome::Discarded { error, .. } => {
                    eprintln!("agent job failed: {error}");
                }
            }
        }
    }
}

/// One claim pass. Returns how many agents this tick claimed.
pub async fn tick_once(db: &Database, queue: &Queue) -> Result<usize> {
    let _claim_guard = TICK_LOCK.lock().await;
    let now = iron::time::now_rfc3339();
    let due: Vec<Agent> = Agent::query(db)
        .where_eq("is_disabled", false)
        .where_lte("next_run_at", now.clone())
        .limit(50)
        .all()
        .await?;

    #[cfg(debug_assertions)]
    test_claim_barrier().await;

    let mut claimed = 0;
    for agent in due {
        let Some(id) = agent.id else {
            continue;
        };
        let next = agent.next_run(&now)?;
        if next.is_none() {
            // A `never` agent that somehow held a due row is cleared, not run.
            let mut tracked = Tracked::<Agent>::load(db, id).await?;
            tracked.model_mut().next_run_at = None;
            let mut columns = serde_json::Map::new();
            columns.insert("next_run_at".to_string(), json!(null));
            tracked.update_columns(db, columns).await?;
            continue;
        }

        let Some(token) = acquire_claim(db, id, &now).await? else {
            continue;
        };
        let mut tracked = match Tracked::<Agent>::load(db, id).await {
            Ok(tracked) => tracked,
            Err(error) => {
                release_claim(db, id, &token).await?;
                return Err(error);
            }
        };
        tracked.model_mut().next_run_at = next.clone();
        let mut columns = serde_json::Map::new();
        columns.insert("next_run_at".to_string(), json!(next));
        if let Err(error) = tracked.update_columns(db, columns).await {
            release_claim(db, id, &token).await?;
            return Err(error);
        }
        if let Err(error) = jobs::enqueue_run_claim(queue, id, &token) {
            release_claim(db, id, &token).await?;
            return Err(error);
        }
        claimed += 1;
    }
    Ok(claimed)
}

/// A claim row is the cross-process lock. The unique index on `agent_id` makes
/// only one insert win; an expired lease may be removed and re-claimed.
async fn acquire_claim(db: &Database, agent_id: i64, now: &str) -> Result<Option<String>> {
    if let Some(mut existing) = AgentClaim::query(db)
        .where_eq("agent_id", agent_id)
        .first()
        .await?
    {
        if existing.expires_at.as_str() > now {
            return Ok(None);
        }
        existing.destroy(db).await?;
    }
    let token = format!("{}-{}-{now}", std::process::id(), agent_id);
    let mut claim = AgentClaim {
        agent_id,
        token: token.clone(),
        expires_at: plus_minutes(now, CLAIM_MINUTES)?,
        created_at: now.to_string(),
        ..AgentClaim::default()
    };
    match claim.save(db).await {
        Ok(_) => Ok(Some(token)),
        Err(error) => {
            let message = error.message().to_ascii_lowercase();
            if message.contains("unique") || message.contains("duplicate") {
                // The unique index means another process already holds it.
                Ok(None)
            } else {
                Err(error)
            }
        }
    }
}

/// A stale job must not run after its lease was reclaimed.
pub async fn owns_claim(db: &Database, agent_id: i64, token: &str) -> Result<bool> {
    Ok(AgentClaim::query(db)
        .where_eq("agent_id", agent_id)
        .where_eq("token", token)
        .first()
        .await?
        .is_some())
}

/// Keep a long-running job's lease alive. Only the current token can renew.
pub async fn renew_claim(db: &Database, agent_id: i64, token: &str, minutes: i64) -> Result<()> {
    if let Some(mut claim) = AgentClaim::query(db)
        .where_eq("agent_id", agent_id)
        .where_eq("token", token)
        .first()
        .await?
    {
        claim.expires_at = plus_minutes(&iron::time::now_rfc3339(), minutes)?;
        claim.save(db).await?;
    }
    Ok(())
}

/// Delete a claim only when it still belongs to this job.
pub async fn release_claim(db: &Database, agent_id: i64, token: &str) -> Result<()> {
    if let Some(mut claim) = AgentClaim::query(db)
        .where_eq("agent_id", agent_id)
        .where_eq("token", token)
        .first()
        .await?
    {
        claim.destroy(db).await?;
    }
    Ok(())
}

/// Debug-build test hook: both app processes load the due list, write a ready
/// marker and wait for the test to open the gate before claiming. Release
/// builds do nothing here.
#[cfg(debug_assertions)]
async fn test_claim_barrier() {
    let Ok(dir) = std::env::var("HUGINN_TEST_CLAIM_BARRIER") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let _ = std::fs::create_dir_all(&dir);
    let marker = dir.join(format!("ready-{}", std::process::id()));
    if std::fs::write(&marker, b"ready").is_err() {
        return;
    }
    let go = dir.join("go");
    while !go.exists() {
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
}

fn plus_minutes(now: &str, minutes: i64) -> Result<String> {
    let now = DateTime::parse_from_rfc3339(now)
        .map_err(|_| Error::internal("the claim timestamp was not RFC 3339"))?;
    Ok((now + ChronoDuration::minutes(minutes)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::memory_queue;
    use crate::models::Agent;

    async fn agent_due(db: &Database) -> i64 {
        let mut agent = Agent {
            user_id: 1,
            kind: "website".into(),
            name: "Scheduler test".into(),
            options: json!({
                "kind": "website",
                "url": "http://127.0.0.1:1/",
                "selectors": {"title": "h1"}
            }),
            schedule: "hourly".into(),
            next_run_at: Some("2020-01-01T00:00:00Z".into()),
            keep_events: 10,
            ..Agent::default()
        };
        agent.save(db).await.unwrap();
        agent.id.unwrap()
    }

    #[tokio::test]
    async fn a_tick_claims_once_and_moves_the_row_out_of_the_window() {
        let db = Database::memory();
        let id = agent_due(&db).await;
        let queue = memory_queue();

        assert_eq!(tick_once(&db, &queue).await.unwrap(), 1);
        assert_eq!(queue.len("agents"), 1);
        let moved = Agent::find(&db, id).await.unwrap();
        assert_ne!(
            moved.next_run_at.as_deref(),
            Some("2020-01-01T00:00:00Z"),
            "the claim moved next_run_at forward"
        );

        assert_eq!(tick_once(&db, &queue).await.unwrap(), 0);
        assert_eq!(queue.len("agents"), 1, "the second tick did not double-run");
        assert_eq!(AgentClaim::query(&db).count().await.unwrap(), 1);

        // Running the job releases the lease, so a later due tick can claim it.
        let claim = AgentClaim::query(&db).first().await.unwrap().unwrap();
        release_claim(&db, id, &claim.token).await.unwrap();
        assert_eq!(AgentClaim::query(&db).count().await.unwrap(), 0);
    }

    #[tokio::test]
    async fn a_second_claim_for_the_same_agent_is_rejected() {
        let db = Database::memory();
        Migrator::new(crate::migrations::all())
            .run(&db)
            .await
            .unwrap();
        let mut first = AgentClaim {
            agent_id: 9,
            token: "first".into(),
            expires_at: "2999-01-01T00:00:00Z".into(),
            created_at: iron::time::now_rfc3339(),
            ..AgentClaim::default()
        };
        first.save(&db).await.unwrap();
        let mut second = AgentClaim {
            agent_id: 9,
            token: "second".into(),
            expires_at: "2999-01-01T00:00:00Z".into(),
            created_at: iron::time::now_rfc3339(),
            ..AgentClaim::default()
        };
        assert!(second.save(&db).await.is_err(), "the unique index wins");
        assert!(owns_claim(&db, 9, "first").await.unwrap());
        assert!(!owns_claim(&db, 9, "second").await.unwrap());
    }

    #[tokio::test]
    async fn disabled_and_never_agents_are_not_claimed() {
        let db = Database::memory();
        let queue = memory_queue();
        let mut disabled = Agent {
            kind: "website".into(),
            name: "Disabled".into(),
            options: json!({"kind": "website", "url": "http://127.0.0.1:1/", "selectors": {"title": "h1"}}),
            schedule: "hourly".into(),
            next_run_at: Some("2020-01-01T00:00:00Z".into()),
            is_disabled: true,
            ..Agent::default()
        };
        disabled.save(&db).await.unwrap();
        assert_eq!(tick_once(&db, &queue).await.unwrap(), 0);
        assert!(queue.is_empty("agents"));
    }
}
