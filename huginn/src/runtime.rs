//! Process-wide handles the background jobs and scheduler need.
//!
//! A request enqueues a job but no request owns the worker. The job therefore
//! reads its database and queue from here. The test helper may install a
//! replacement runtime; the production binary installs exactly one.

use std::future::Future;
use std::sync::{Arc, OnceLock, RwLock};

use iron::prelude::*;
use iron_jobs::Queue;

pub struct Runtime {
    pub db: Database,
    pub queue: Arc<Queue>,
    pub http: reqwest::Client,
}

static RUNTIME: OnceLock<RwLock<Option<Arc<Runtime>>>> = OnceLock::new();

fn slot() -> &'static RwLock<Option<Arc<Runtime>>> {
    RUNTIME.get_or_init(|| RwLock::new(None))
}

pub fn install(db: Database, queue: Arc<Queue>) -> Result<()> {
    let http = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .user_agent("huginn-on-iron/0.1")
        .build()
        .map_err(|error| Error::internal(format!("http client: {error}")))?;
    let mut guard = slot()
        .write()
        .map_err(|_| Error::internal("runtime lock poisoned"))?;
    *guard = Some(Arc::new(Runtime { db, queue, http }));
    Ok(())
}

pub fn get() -> Result<Arc<Runtime>> {
    slot()
        .read()
        .map_err(|_| Error::internal("runtime lock poisoned"))?
        .clone()
        .ok_or_else(|| Error::internal("background runtime is not installed"))
}

pub fn queue() -> Result<Arc<Queue>> {
    Ok(get()?.queue.clone())
}

/// Run an async job body on its own current-thread runtime.
///
/// `Job::perform` is synchronous and the queue calls it from inside the main
/// tokio runtime. Building a separate runtime on a worker thread avoids the
/// "cannot block on the current runtime" panic.
pub fn block_on<F, T>(future: F) -> Result<T>
where
    F: Future<Output = Result<T>> + Send + 'static,
    T: Send + 'static,
{
    let handle = std::thread::Builder::new()
        .name("huginn-job".into())
        .spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            runtime.block_on(future)
        })
        .map_err(|error| {
            Error::internal(format!("could not start a background job thread: {error}"))
        })?;
    handle
        .join()
        .map_err(|_| Error::internal("a background job thread panicked"))?
}
