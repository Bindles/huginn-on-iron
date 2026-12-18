//! Two real app processes share one SQLite database and one file queue.
//!
//! The test starts the compiled `huginn` binary twice with different ports.
//! One set of due agents tests the scheduler claim race. A second set of
//! `never` agents has jobs already written to the queue, so both processes
//! would run the same jobs if the queue were not cross-process safe.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use huginn::jobs::{file_queue, RunAgentJob};
use huginn::models::{Agent, AgentClaim, Event, Run, User};
use iron::prelude::*;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

struct Children(Vec<Child>);

impl Children {
    fn stop(&mut self) {
        for child in &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.0.clear();
    }
}

impl Drop for Children {
    fn drop(&mut self) {
        self.stop();
    }
}

fn forward(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn temp_dir() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "huginn-multi-process-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn logs(dir: &Path) -> String {
    let mut text = String::new();
    for name in ["one.log", "two.log"] {
        let path = dir.join(name);
        if let Ok(body) = std::fs::read_to_string(&path) {
            text.push_str(&format!("--- {name} ---\n{body}\n"));
        }
    }
    text
}

fn spawn_app(dir: &Path, name: &str, port: u16, database: &str, queue: &str) -> Child {
    let log = File::create(dir.join(format!("{name}.log"))).unwrap();
    let errors = log.try_clone().unwrap();
    Command::new(env!("CARGO_BIN_EXE_huginn"))
        .current_dir(huginn::root())
        .env("HOST", "127.0.0.1")
        .env("PORT", port.to_string())
        .env("IRON_ENV", "development")
        .env("IRON_DATABASE", database)
        .env("HUGINN_QUEUE_PATH", queue)
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(errors))
        .spawn()
        .expect("the huginn binary starts")
}

async fn website_agent(
    db: &Database,
    user_id: i64,
    name: &str,
    url: &str,
    schedule: &str,
    next_run_at: Option<&str>,
) -> i64 {
    let mut agent = Agent {
        user_id,
        kind: "website".into(),
        name: name.into(),
        options: json!({
            "kind": "website",
            "url": url,
            "selectors": {"title": "h1"}
        }),
        schedule: schedule.into(),
        next_run_at: next_run_at.map(str::to_string),
        keep_events: 10,
        ..Agent::default()
    };
    agent.save(db).await.unwrap();
    agent.id.unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_processes_share_the_scheduler_claims_and_the_queue() {
    let dir = temp_dir();
    let sqlite_path = dir.join("shared.sqlite3");
    let queue_path = dir.join("queue.json");
    let database_env = format!("sqlite:{}", forward(&sqlite_path));
    let queue_env = forward(&queue_path);

    let db = Database::sqlite(&sqlite_path).unwrap();
    Migrator::new(huginn::migrations::all())
        .run(&db)
        .await
        .unwrap();
    let mut user = User {
        email: "admin@example.com".into(),
        password_digest: huginn::auth::hash_password("password").unwrap(),
        admin: true,
        ..User::default()
    };
    user.save(&db).await.unwrap();
    let user_id = user.id.unwrap();

    // Local HTTP peer. The short delay keeps each job in flight long enough
    // for the second process to overlap with it.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    let hits = Arc::new(AtomicUsize::new(0));
    let recorded = hits.clone();
    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                break;
            };
            let recorded = recorded.clone();
            tokio::spawn(async move {
                let mut buffer = [0u8; 4096];
                let _ = socket.read(&mut buffer).await;
                tokio::time::sleep(Duration::from_millis(80)).await;
                recorded.fetch_add(1, Ordering::SeqCst);
                let body = "<html><body><h1>Shared work</h1></body></html>";
                let response = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: text/html\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = socket.write_all(response.as_bytes()).await;
            });
        }
    });
    let page_url = format!("{base_url}/page");

    // Four due agents: both schedulers see them and race to claim them.
    let mut scheduled_ids = Vec::new();
    for index in 0..4 {
        scheduled_ids.push(
            website_agent(
                &db,
                user_id,
                &format!("Scheduled {index}"),
                &page_url,
                "hourly",
                Some("2020-01-01T00:00:00Z"),
            )
            .await,
        );
    }

    // Six never agents with pending manual jobs already on disk. A single
    // process file adapter would load the same six jobs in both processes.
    let mut queued_ids = Vec::new();
    for index in 0..6 {
        queued_ids.push(
            website_agent(
                &db,
                user_id,
                &format!("Queued {index}"),
                &page_url,
                "never",
                None,
            )
            .await,
        );
    }
    {
        let queue = file_queue(queue_path.clone()).unwrap();
        for id in &queued_ids {
            queue
                .enqueue_serialized(RunAgentJob {
                    agent_id: *id,
                    claim_token: String::new(),
                })
                .unwrap();
        }
    }

    let port_one = free_port();
    let port_two = free_port();
    let mut children = Children(vec![
        spawn_app(&dir, "one", port_one, &database_env, &queue_env),
        spawn_app(&dir, "two", port_two, &database_env, &queue_env),
    ]);

    let client = reqwest::Client::builder()
        .timeout(Duration::from_millis(500))
        .build()
        .unwrap();
    let mut ready = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
    while tokio::time::Instant::now() < deadline {
        let mut both = true;
        for port in [port_one, port_two] {
            let ok = client
                .get(format!("http://127.0.0.1:{port}/sessions/new"))
                .send()
                .await
                .map(|response| response.status().as_u16() == 200)
                .unwrap_or(false);
            both &= ok;
        }
        if both {
            ready = true;
            break;
        }
        if let Some(exit) = children
            .0
            .iter_mut()
            .find_map(|child| child.try_wait().ok().flatten())
        {
            panic!("a child process exited early with {exit}:\n{}", logs(&dir));
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(ready, "both processes did not start:\n{}", logs(&dir));

    let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
    loop {
        let runs = Run::query(&db).count().await.unwrap();
        let got = hits.load(Ordering::SeqCst) as u64;
        if runs == 10 && got == 10 {
            break;
        }
        if tokio::time::Instant::now() >= deadline {
            panic!(
                "expected 10 runs and 10 HTTP requests; got {runs} runs and {got} requests\n{}",
                logs(&dir)
            );
        }
        if let Some(exit) = children
            .0
            .iter_mut()
            .find_map(|child| child.try_wait().ok().flatten())
        {
            panic!("a child process exited early with {exit}:\n{}", logs(&dir));
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    // Give a duplicate worker time to show itself before the final counts.
    tokio::time::sleep(Duration::from_millis(500)).await;
    let runs = Run::query(&db).count().await.unwrap();
    let events = Event::query(&db).count().await.unwrap();
    let requests = hits.load(Ordering::SeqCst);
    assert_eq!(runs, 10, "each agent ran exactly once:\n{}", logs(&dir));
    assert_eq!(events, 10, "each run stored one event:\n{}", logs(&dir));
    assert_eq!(
        requests,
        10,
        "each queued job fetched once:\n{}",
        logs(&dir)
    );
    assert_eq!(
        AgentClaim::query(&db).count().await.unwrap(),
        0,
        "all scheduler claims were released"
    );

    for id in scheduled_ids.iter().chain(queued_ids.iter()) {
        let agent_runs = Run::query(&db)
            .where_eq("agent_id", *id)
            .all()
            .await
            .unwrap();
        assert_eq!(agent_runs.len(), 1, "agent {id} has one run");
        assert_eq!(agent_runs[0].status, "succeeded");
        let agent_events = Event::query(&db)
            .where_eq("agent_id", *id)
            .count()
            .await
            .unwrap();
        assert_eq!(agent_events, 1, "agent {id} stored one event");
        assert!(Agent::find(&db, *id).await.unwrap().last_error.is_none());
    }

    for port in [port_one, port_two] {
        let status = client
            .get(format!("http://127.0.0.1:{port}/sessions/new"))
            .send()
            .await
            .unwrap()
            .status()
            .as_u16();
        assert_eq!(status, 200, "process on port {port} is still serving");
    }

    children.stop();
    drop(db);
    let queue = file_queue(queue_path.clone()).unwrap();
    assert_eq!(queue.len("agents"), 0, "the shared queue is empty");
    drop(queue);
    let _ = std::fs::remove_dir_all(&dir);
}
