//! Cross-process wrapper around iron-jobs' file adapter.
//!
//! `iron_jobs::FileAdapter` keeps its job list in memory and has no file lock,
//! so two processes must not open the same path. This wrapper takes an OS lock
//! on `<path>.lock` for every queue operation and opens a fresh adapter under
//! the lock. A running job keeps the active adapter reachable so enqueue calls
//! from inside the job reuse it instead of deadlocking on the lock.

use std::fs::{self, File, OpenOptions};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};

use iron::prelude::*;
use iron_jobs::{Adapter, FileAdapter, Job, PerformFuture, Queue};
use serde_json::Value;

use crate::jobs::{ReceiveEventJob, RunAgentJob};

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

/// Clears the active adapter even if the job future unwinds or is cancelled.
struct ActiveGuard<'a> {
    owner: &'a SharedFileAdapter,
}

impl Drop for ActiveGuard<'_> {
    fn drop(&mut self) {
        self.owner.deactivate_and_wait();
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
            let _active = ActiveGuard { owner: self };
            adapter.perform_one(queue).await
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

pub(crate) fn file_queue(path: PathBuf) -> Result<Arc<Queue>> {
    let adapter = SharedFileAdapter::open(path)?;
    Ok(Arc::new(Queue::new(adapter)))
}
