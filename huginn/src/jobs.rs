//! The two jobs that make the agent graph run.
//!
//! Both jobs are serialisable: a `FileAdapter` writes the payload and registers
//! the decoder at worker start. The controller, scheduler and propagation code
//! all use the helpers here, so there is one execution path.
//!
//! The queue file is protected by an OS file lock in `crate::queue`, so two
//! app processes can share it.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use iron::prelude::*;
use iron_jobs::{Job, JobCodec, MemoryAdapter, Queue};
use serde_json::{json, Value};

use crate::runtime;
use crate::{agents, propagation, scheduler};

#[derive(Debug, Clone)]
pub struct RunAgentJob {
    pub agent_id: i64,
    /// Set by the scheduler; a manual run has no claim to release.
    pub claim_token: String,
}

impl Job for RunAgentJob {
    fn queue(&self) -> &'static str {
        "agents"
    }

    fn max_attempts(&self) -> u32 {
        2
    }

    fn perform(&mut self) -> Result<()> {
        let id = self.agent_id;
        let claim_token = self.claim_token.clone();
        if !claim_token.is_empty() {
            let token = claim_token.clone();
            runtime::block_on(async move {
                let rt = runtime::get()?;
                if !scheduler::owns_claim(&rt.db, id, &token).await? {
                    return Err(Error::internal(
                        "the scheduler claim expired before this job started",
                    ));
                }
                Ok(())
            })?;
        }
        // A long run renews its ten-minute lease every two minutes. The token
        // check above prevents a reclaimed agent from being run by the old job.
        let heartbeat = if claim_token.is_empty() {
            None
        } else {
            let token = claim_token.clone();
            Some(tokio::spawn(async move {
                let mut interval = tokio::time::interval(Duration::from_secs(120));
                loop {
                    interval.tick().await;
                    let Ok(rt) = runtime::get() else {
                        return;
                    };
                    if scheduler::renew_claim(&rt.db, id, &token, 10)
                        .await
                        .is_err()
                    {
                        return;
                    }
                }
            }))
        };
        let result = runtime::block_on(async move {
            let rt = runtime::get()?;
            agents::run_agent(&rt.db, &rt.queue, &rt.http, id, None).await
        });
        if let Some(heartbeat) = heartbeat {
            heartbeat.abort();
        }
        result?;
        if !claim_token.is_empty() {
            runtime::block_on(async move {
                let rt = runtime::get()?;
                scheduler::release_claim(&rt.db, id, &claim_token).await
            })?;
        }
        Ok(())
    }
}

impl JobCodec for RunAgentJob {
    fn kind() -> &'static str {
        "run_agent"
    }

    fn encode(&self) -> serde_json::Value {
        json!({ "agent_id": self.agent_id, "claim_token": self.claim_token })
    }

    fn decode(payload: &serde_json::Value) -> Result<Self> {
        Ok(RunAgentJob {
            agent_id: payload["agent_id"].as_i64().unwrap_or_default(),
            claim_token: payload["claim_token"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct ReceiveEventJob {
    pub link_id: i64,
    pub source_id: i64,
    pub event_id: i64,
    /// The event can be deleted by retention before this job runs. Carry the
    /// payload in the job so a receiver never depends on the source row.
    pub payload: Value,
}

impl Job for ReceiveEventJob {
    fn queue(&self) -> &'static str {
        "agents"
    }

    fn max_attempts(&self) -> u32 {
        2
    }

    fn perform(&mut self) -> Result<()> {
        let link_id = self.link_id;
        let source_id = self.source_id;
        let event_id = self.event_id;
        let payload = self.payload.clone();
        runtime::block_on(async move {
            propagation::receive(link_id, source_id, event_id, payload).await
        })
    }
}

impl JobCodec for ReceiveEventJob {
    fn kind() -> &'static str {
        "receive_event"
    }

    fn encode(&self) -> serde_json::Value {
        json!({
            "link_id": self.link_id,
            "source_id": self.source_id,
            "event_id": self.event_id,
            "payload": self.payload,
        })
    }

    fn decode(payload: &serde_json::Value) -> Result<Self> {
        Ok(ReceiveEventJob {
            link_id: payload["link_id"].as_i64().unwrap_or_default(),
            source_id: payload["source_id"].as_i64().unwrap_or_default(),
            event_id: payload["event_id"].as_i64().unwrap_or_default(),
            payload: payload["payload"].clone(),
        })
    }
}

pub fn memory_queue() -> Arc<Queue> {
    Arc::new(Queue::new(MemoryAdapter::new()))
}

pub fn file_queue(path: PathBuf) -> Result<Arc<Queue>> {
    crate::queue::file_queue(path)
}

/// Enqueue through the serialised path when the adapter persists, and fall
/// back to the in-memory path only when the adapter explicitly cannot persist.
/// A real file or lock error stays visible to the caller.
fn enqueue_job<J: JobCodec + Clone>(queue: &Queue, job: J) -> Result<()> {
    match queue.enqueue_serialized(job.clone()) {
        Ok(()) => Ok(()),
        Err(error) if error.message().contains("does not persist") => queue.enqueue(job),
        Err(error) => Err(error),
    }
}

pub fn enqueue_run(queue: &Queue, agent_id: i64) -> Result<()> {
    enqueue_run_claim(queue, agent_id, "")
}

pub fn enqueue_run_claim(queue: &Queue, agent_id: i64, claim_token: &str) -> Result<()> {
    enqueue_job(
        queue,
        RunAgentJob {
            agent_id,
            claim_token: claim_token.to_string(),
        },
    )
}

pub fn enqueue_receive(
    queue: &Queue,
    link_id: i64,
    source_id: i64,
    event_id: i64,
    payload: Value,
) -> Result<()> {
    enqueue_job(
        queue,
        ReceiveEventJob {
            link_id,
            source_id,
            event_id,
            payload,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_queue_survives_a_reopen_with_its_job() {
        let path = std::env::temp_dir().join(format!(
            "huginn-queue-test-{}-{}.json",
            std::process::id(),
            iron::time::now_rfc3339().replace(':', "-")
        ));
        let _ = std::fs::remove_file(&path);
        {
            let queue = file_queue(path.clone()).unwrap();
            queue
                .enqueue_serialized(RunAgentJob {
                    agent_id: 7,
                    claim_token: String::new(),
                })
                .unwrap();
            assert_eq!(queue.len("agents"), 1);
        }
        let reopened = file_queue(path.clone()).unwrap();
        assert_eq!(reopened.len("agents"), 1, "the serialised job was on disk");
        let mut lock_path = path.as_os_str().to_os_string();
        lock_path.push(".lock");
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(PathBuf::from(lock_path));
    }
}
