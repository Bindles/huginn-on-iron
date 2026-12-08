//! Event propagation: one job per hop, with a hard hop limit.
//!
//! A cycle is possible in a graph, so the payload carries `_hops`. The limit is
//! checked before a receiver is called; the tenth hop is the last one that
//! runs, and the log records why the chain stopped.

use iron::prelude::*;
use iron_jobs::Queue;
use serde_json::{json, Value};

use crate::jobs;
use crate::models::{AgentLog, Event, Link};
use crate::runtime;

pub const MAX_HOPS: i64 = 10;

/// Continue the chain from one new event. `hops` is the event's current count.
/// The payload is copied into every receiver job, so source retention cannot
/// delete an event before its receiver runs.
pub async fn enqueue_for_event(
    db: &Database,
    queue: &Queue,
    source_id: i64,
    event_id: i64,
    hops: i64,
    payload: Value,
) -> Result<()> {
    if hops >= MAX_HOPS {
        let mut log = AgentLog {
            agent_id: source_id,
            level: "warn".into(),
            message: format!(
                "event {event_id} stopped at the {MAX_HOPS}-hop limit; check for a cycle"
            ),
            ..AgentLog::default()
        };
        log.save(db).await?;
        return Ok(());
    }

    let links: Vec<Link> = Link::query(db)
        .where_eq("source_id", source_id)
        .all()
        .await?;
    for link in links {
        if let Some(link_id) = link.id {
            jobs::enqueue_receive(queue, link_id, source_id, event_id, payload.clone())?;
        }
    }
    Ok(())
}

/// The queued path carries the payload; this wrapper is for direct tests and
/// callers that still have the event row available.
pub async fn receive(link_id: i64, source_id: i64, event_id: i64, payload: Value) -> Result<()> {
    let rt = runtime::get()?;
    receive_with_payload(
        &rt.db, &rt.queue, &rt.http, link_id, source_id, event_id, payload,
    )
    .await
}

pub async fn receive_with(
    db: &Database,
    queue: &Queue,
    http: &reqwest::Client,
    link_id: i64,
    event_id: i64,
) -> Result<()> {
    let link = Link::find(db, link_id).await?;
    let event = Event::find(db, event_id).await?;
    if event.agent_id != link.source_id {
        return Err(Error::unprocessable(format!(
            "event {event_id} does not belong to link {link_id}'s source"
        )));
    }
    receive_with_payload(
        db,
        queue,
        http,
        link_id,
        event.agent_id,
        event_id,
        event.payload,
    )
    .await
}

pub async fn receive_with_payload(
    db: &Database,
    queue: &Queue,
    http: &reqwest::Client,
    link_id: i64,
    source_id: i64,
    event_id: i64,
    payload: Value,
) -> Result<()> {
    let link = Link::find(db, link_id).await?;
    if source_id != link.source_id {
        return Err(Error::unprocessable(format!(
            "event {event_id} does not belong to link {link_id}'s source"
        )));
    }

    let mut payload = match payload {
        Value::Object(map) => map,
        other => {
            let mut map = serde_json::Map::new();
            map.insert("value".into(), other);
            map
        }
    };
    let prior = payload.get("_hops").and_then(Value::as_i64).unwrap_or(0);
    if prior >= MAX_HOPS {
        let mut log = AgentLog {
            agent_id: link.receiver_id,
            level: "warn".into(),
            message: format!("event {event_id} was not delivered; hop limit reached"),
            ..AgentLog::default()
        };
        log.save(db).await?;
        return Ok(());
    }
    payload.insert("_hops".into(), json!(prior + 1));

    let delivery = Value::Object(payload);
    let receiver = link.receiver_id;
    crate::agents::run_agent(db, queue, http, receiver, Some(delivery)).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::memory_queue;
    use crate::models::{Agent, AgentLog, Event, Link};

    async fn agent(name: &str) -> Agent {
        Agent {
            user_id: 1,
            kind: "trigger".into(),
            name: name.into(),
            options: json!({"kind": "trigger", "path": "/ok", "op": "eq", "value": "yes"}),
            schedule: "never".into(),
            keep_events: 10,
            ..Agent::default()
        }
    }

    #[tokio::test]
    async fn a_link_enqueues_one_receiver_job_and_the_hop_limit_stops_it() {
        let db = Database::memory();
        let mut source = agent("source").await;
        source.save(&db).await.unwrap();
        let mut receiver = agent("receiver").await;
        receiver.save(&db).await.unwrap();
        let mut link = Link {
            source_id: source.id.unwrap(),
            receiver_id: receiver.id.unwrap(),
            ..Link::default()
        };
        link.save(&db).await.unwrap();

        let mut event = Event {
            agent_id: source.id.unwrap(),
            payload: json!({"ok": "yes"}),
            ..Event::default()
        };
        event.save(&db).await.unwrap();

        let queue = memory_queue();
        enqueue_for_event(
            &db,
            &queue,
            source.id.unwrap(),
            event.id.unwrap(),
            0,
            event.payload.clone(),
        )
        .await
        .unwrap();
        assert_eq!(queue.len("agents"), 1);

        enqueue_for_event(
            &db,
            &queue,
            source.id.unwrap(),
            event.id.unwrap(),
            MAX_HOPS,
            event.payload.clone(),
        )
        .await
        .unwrap();
        assert_eq!(
            queue.len("agents"),
            1,
            "the limit did not enqueue another hop"
        );
        let logs = AgentLog::count(&db).await.unwrap();
        assert_eq!(logs, 1);
    }
}
