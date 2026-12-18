//! The two jobs that make the agent graph run.
//!
//! Both jobs are serialisable: a `FileAdapter` writes the payload and registers
//! the decoder at worker start. The controller, scheduler and propagation code
//! all use the helpers here, so there is one execution path.
//!
//! The queue file is protected by an OS file lock, so two app processes can
//! share it. `iron_jobs::FileAdapter` itself is single-process only; the
//! wrapper below opens a fresh adapter under the lock for each operation and
//! keeps that adapter available to jobs that enqueue more work while they run.

use std::fs::{self, File, OpenOptions};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use iron::prelude::*;
use iron_jobs::{Adapter, FileAdapter, Job, JobCodec, MemoryAdapter, PerformFuture, Queue};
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

/// A file queue that is safe to share between app processes on one host.
///
/// Every operation holds an exclusive OS lock on `<path>.lock`. While a job
/// runs, the active adapter stays reachable so the job's own enqueue calls
/// reuse it instead of deadlocking on the lock. Other processes wait for the
/// lock and then reopen the file, so they never act on a stale snapshot.
struct SharedFileAdapter {
    path: PathBuf,
    lock_path: PathBuf,
    active: Mutex<ActiveAdapter>,
    idle: Condvar,
}

#[derive(Default)]
struct ActiveAdapter {
    adapter: Option<Arc<FileAdapter>>,
    users: usize,
}

struct ActiveUser<'a> {
    owner: &'a SharedFileAdapter,
    adapter: Arc<FileAdapter>,
}

impl Deref for ActiveUser<'_> {
    type Target = FileAdapter;

    fn deref(&self) -> &FileAdapter {
        &self.adapter
    }
}

impl Drop for ActiveUser<'_> {
    fn drop(&mut self) {
        let mut state = self
            .owner
            .active
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.users = state.users.saturating_sub(1);
        if state.users == 0 {
            self.owner.idle.notify_all();
        }
    }
}

struct QueueLock {
    _file: File,
}

impl SharedFileAdapter {
    fn open(path: PathBuf) -> Result<Self> {
        let mut lock_name = path.as_os_str().to_os_string();
        lock_name.push(".lock");
        let adapter = SharedFileAdapter {
            path,
            lock_path: PathBuf::from(lock_name),
            active: Mutex::new(ActiveAdapter::default()),
            idle: Condvar::new(),
        };
        // Keep the old startup check for a corrupt or future-version file.
        let _lock = adapter.lock_exclusive()?;
        let _ = adapter.open_adapter()?;
        Ok(adapter)
    }

    fn open_adapter(&self) -> Result<FileAdapter> {
        let adapter = FileAdapter::open(self.path.clone())?;
        adapter.register::<RunAgentJob>();
        adapter.register::<ReceiveEventJob>();
        Ok(adapter)
    }

    fn lock_exclusive(&self) -> Result<QueueLock> {
        if let Some(parent) = self.lock_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)
                    .map_err(|error| queue_io_error(&self.lock_path, error))?;
            }
        }
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(&self.lock_path)
            .map_err(|error| queue_io_error(&self.lock_path, error))?;
        file.lock()
            .map_err(|error| queue_io_error(&self.lock_path, error))?;
        Ok(QueueLock { _file: file })
    }

    fn borrow_active(&self) -> Option<ActiveUser<'_>> {
        let mut state = self
            .active
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let adapter = state.adapter.clone()?;
        state.users += 1;
        Some(ActiveUser {
            owner: self,
            adapter,
        })
    }

    fn activate(&self, adapter: Arc<FileAdapter>) {
        let mut state = self
            .active
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.adapter = Some(adapter);
    }

    fn deactivate_and_wait(&self) {
        let mut state = self
            .active
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.adapter = None;
        while state.users > 0 {
            state = self
                .idle
                .wait(state)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
    }

    fn with_adapter<T>(&self, work: impl FnOnce(&FileAdapter) -> Result<T>) -> Result<T> {
        if let Some(active) = self.borrow_active() {
            return work(&active);
        }
        let _lock = self.lock_exclusive()?;
        let adapter = self.open_adapter()?;
        work(&adapter)
    }
}

impl Adapter for SharedFileAdapter {
    fn enqueue(&self, _job: Box<dyn Job>) -> Result<()> {
        Err(Error::internal(
            "this adapter persists only serialised jobs; use Queue::enqueue_serialized",
        ))
    }

    fn enqueue_serialized(&self, queue: &str, kind: &str, payload: Value) -> Result<()> {
        self.with_adapter(|adapter| adapter.enqueue_serialized(queue, kind, payload))
    }

    fn perform_one<'a>(&'a self, queue: &'a str) -> PerformFuture<'a> {
        Box::pin(async move {
            let _lock = match self.lock_exclusive() {
                Ok(lock) => lock,
                Err(error) => {
                    eprintln!("huginn: could not lock the job queue: {error}");
                    return None;
                }
            };
            let adapter = match self.open_adapter() {
                Ok(adapter) => Arc::new(adapter),
                Err(error) => {
                    eprintln!("huginn: could not open the job queue: {error}");
                    return None;
                }
            };
            self.activate(adapter.clone());
            let outcome = adapter.perform_one(queue).await;
            self.deactivate_and_wait();
            outcome
        })
    }

    fn len(&self, queue: &str) -> usize {
        self.with_adapter(|adapter| Ok(adapter.len(queue)))
            .unwrap_or_else(|error| {
                eprintln!("huginn: could not read the job queue: {error}");
                0
            })
    }
}

fn queue_io_error(path: &Path, error: std::io::Error) -> Error {
    Error::internal(format!("job queue {} failed: {error}", path.display()))
}

pub fn file_queue(path: PathBuf) -> Result<Arc<Queue>> {
    let adapter = SharedFileAdapter::open(path)?;
    Ok(Arc::new(Queue::new(adapter)))
}

/// Enqueue through the serialised path when the adapter persists, and fall
/// back to the in-memory path for `MemoryAdapter`. The fallback is safe: a
/// persistent adapter accepts the first call and never reaches the second.
pub fn enqueue_run(queue: &Queue, agent_id: i64) -> Result<()> {
    enqueue_run_claim(queue, agent_id, "")
}

pub fn enqueue_run_claim(queue: &Queue, agent_id: i64, claim_token: &str) -> Result<()> {
    let job = RunAgentJob {
        agent_id,
        claim_token: claim_token.to_string(),
    };
    match queue.enqueue_serialized(job.clone()) {
        Ok(()) => Ok(()),
        Err(_) => queue.enqueue(job),
    }
}

pub fn enqueue_receive(
    queue: &Queue,
    link_id: i64,
    source_id: i64,
    event_id: i64,
    payload: Value,
) -> Result<()> {
    let job = ReceiveEventJob {
        link_id,
        source_id,
        event_id,
        payload,
    };
    match queue.enqueue_serialized(job.clone()) {
        Ok(()) => Ok(()),
        Err(_) => queue.enqueue(job),
    }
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
