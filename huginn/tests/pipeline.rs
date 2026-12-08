//! The work that does not fit in a request: fetch, dedupe, propagate, digest
//! and fail visibly. The HTTP peer is an in-process tokio listener.

use std::sync::{Arc, Mutex};

use huginn::models::{Agent, AgentClaim, AgentLog, AgentMemory, Event, Link, Run};
use iron::prelude::*;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

async fn database() -> Database {
    let db = Database::memory();
    Migrator::new(huginn::migrations::all())
        .run(&db)
        .await
        .unwrap();
    db
}

struct TestServer {
    url: String,
    requests: Arc<Mutex<Vec<String>>>,
}

async fn server() -> TestServer {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let recorded = requests.clone();
    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                break;
            };
            let recorded = recorded.clone();
            tokio::spawn(async move {
                let mut buffer = vec![0u8; 16 * 1024];
                let read = socket.read(&mut buffer).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&buffer[..read]).to_string();
                let path = request
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("/")
                    .to_string();
                recorded.lock().unwrap().push(request);
                let (content_type, body) = match path.as_str() {
                    "/page" => (
                        "text/html",
                        r#"<div class="item"><h2>One</h2></div><div class="item"><h2>Two</h2></div>"#,
                    ),
                    "/feed" => (
                        "application/rss+xml",
                        r#"<?xml version="1.0"?><rss version="2.0"><channel><title>Test</title><link>http://localhost/</link>
                        <item><title>First</title><link>http://localhost/1</link><guid>first</guid></item>
                        <item><title>Second</title><link>http://localhost/2</link><guid>second</guid></item>
                        </channel></rss>"#,
                    ),
                    _ => ("application/json", "{}"),
                };
                let response = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: {content_type}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = socket.write_all(response.as_bytes()).await;
            });
        }
    });
    TestServer {
        url: format!("http://{address}"),
        requests,
    }
}

fn website(name: &str, url: String) -> Agent {
    Agent {
        user_id: 1,
        kind: "website".into(),
        name: name.into(),
        options: json!({
            "kind": "website",
            "url": url,
            "selectors": {"item": ".item", "title": "h2"}
        }),
        schedule: "never".into(),
        keep_events: 10,
        ..Agent::default()
    }
}

fn trigger(name: &str, path: &str, op: &str, value: &str) -> Agent {
    Agent {
        user_id: 1,
        kind: "trigger".into(),
        name: name.into(),
        options: json!({"kind": "trigger", "path": path, "op": op, "value": value}),
        schedule: "never".into(),
        keep_events: 10,
        ..Agent::default()
    }
}

async fn events(db: &Database, agent_id: i64) -> Vec<Event> {
    Event::query(db)
        .where_eq("agent_id", agent_id)
        .order_desc("created_at")
        .all()
        .await
        .unwrap()
}

#[tokio::test]
async fn website_and_rss_fetch_store_and_dedupe() {
    let server = server().await;
    let db = database().await;
    let queue = huginn::jobs::memory_queue();
    let client = reqwest::Client::new();

    let mut page = website("Page", format!("{}/page", server.url));
    page.save(&db).await.unwrap();
    huginn::agents::run_agent(&db, &queue, &client, page.id.unwrap(), None)
        .await
        .unwrap();
    let page_events = events(&db, page.id.unwrap()).await;
    assert_eq!(page_events.len(), 2, "one event per matching item");
    assert_eq!(page_events[0].payload["title"], "One");

    let mut feed = Agent {
        user_id: 1,
        kind: "rss".into(),
        name: "Feed".into(),
        options: json!({"kind": "rss", "url": format!("{}/feed", server.url), "dedupe_on": "guid"}),
        schedule: "never".into(),
        // Retention deletes every event. Dedupe keys live in agent memory, so
        // the second poll must still remember the first feed.
        keep_events: 0,
        ..Agent::default()
    };
    feed.save(&db).await.unwrap();
    huginn::agents::run_agent(&db, &queue, &client, feed.id.unwrap(), None)
        .await
        .unwrap();
    assert_eq!(events(&db, feed.id.unwrap()).await.len(), 0);

    // A second poll sees the same guids and stores nothing new.
    huginn::agents::run_agent(&db, &queue, &client, feed.id.unwrap(), None)
        .await
        .unwrap();
    assert_eq!(events(&db, feed.id.unwrap()).await.len(), 0);
    assert_eq!(
        AgentMemory::query(&db)
            .where_eq("agent_id", feed.id.unwrap())
            .count()
            .await
            .unwrap(),
        1,
        "the durable dedupe memory survived event retention"
    );
    let runs = Run::query(&db)
        .where_eq("agent_id", feed.id.unwrap())
        .order_desc("id")
        .all()
        .await
        .unwrap();
    assert_eq!(runs[0].status, "succeeded");
    assert_eq!(runs[0].events_count, 0, "the second poll stored nothing");
    assert_eq!(
        runs[1].events_count, 2,
        "the first poll emitted both entries"
    );
}

#[tokio::test]
async fn a_trigger_receiver_gets_the_source_event_and_post_forwards_it() {
    let server = server().await;
    let db = database().await;
    let queue = huginn::jobs::memory_queue();
    let client = reqwest::Client::new();

    let mut source = website("Source", format!("{}/page", server.url));
    source.save(&db).await.unwrap();
    let source_id = source.id.unwrap();

    let mut receiver = trigger("Only One", "title", "eq", "One");
    receiver.save(&db).await.unwrap();
    let receiver_id = receiver.id.unwrap();
    let mut link = Link {
        source_id,
        receiver_id,
        ..Link::default()
    };
    link.save(&db).await.unwrap();
    let link_id = link.id.unwrap();

    huginn::agents::run_agent(&db, &queue, &client, source_id, None)
        .await
        .unwrap();
    assert_eq!(events(&db, source_id).await.len(), 2);
    // The source's propagation has queued one receiver job per event. Run the
    // first one directly with the link, which is what that job does.
    let source_event = events(&db, source_id)
        .await
        .into_iter()
        .find(|event| event.payload["title"] == "One")
        .unwrap();
    huginn::propagation::receive_with(&db, &queue, &client, link_id, source_event.id.unwrap())
        .await
        .unwrap();
    let received = events(&db, receiver_id).await;
    assert_eq!(received.len(), 1, "the trigger passed one event");
    assert_eq!(received[0].payload["title"], "One");
    assert_eq!(received[0].payload["_hops"], 1);

    let mut post = Agent {
        user_id: 1,
        kind: "post".into(),
        name: "Webhook".into(),
        options: json!({
            "kind": "post",
            "url": format!("{}/post", server.url),
            "method": "post",
            "format": "json",
            "payload": {"title": "{{title}}", "source": "huginn"}
        }),
        schedule: "never".into(),
        keep_events: 10,
        ..Agent::default()
    };
    post.save(&db).await.unwrap();
    let post_id = post.id.unwrap();
    let mut post_link = Link {
        source_id,
        receiver_id: post_id,
        ..Link::default()
    };
    post_link.save(&db).await.unwrap();
    huginn::propagation::receive_with(
        &db,
        &queue,
        &client,
        post_link.id.unwrap(),
        source_event.id.unwrap(),
    )
    .await
    .unwrap();
    let sent = {
        let requests = server.requests.lock().unwrap();
        requests.iter().any(|request| {
            request.starts_with("POST /post")
                && request
                    .to_ascii_lowercase()
                    .contains("content-type: application/json")
                && request.contains("\"title\":\"One\"")
        })
    };
    assert!(sent, "the post agent sent the interpolated payload");
    assert!(events(&db, post_id).await.is_empty(), "Post emits no event");

    // An explicit form format must stay a form even when a whole-field
    // placeholder resolves to a number.
    let mut form_post = Agent {
        user_id: 1,
        kind: "post".into(),
        name: "Form webhook".into(),
        options: json!({
            "kind": "post",
            "url": format!("{}/post", server.url),
            "method": "post",
            "format": "form",
            "payload": {"score": "{{score}}", "source": "huginn"}
        }),
        schedule: "never".into(),
        keep_events: 10,
        ..Agent::default()
    };
    form_post.save(&db).await.unwrap();
    huginn::agents::run_agent(
        &db,
        &queue,
        &client,
        form_post.id.unwrap(),
        Some(json!({"score": 7})),
    )
    .await
    .unwrap();
    let form_sent = {
        let requests = server.requests.lock().unwrap();
        requests.iter().any(|request| {
            request.starts_with("POST /post")
                && request
                    .to_ascii_lowercase()
                    .contains("content-type: application/x-www-form-urlencoded")
                && request.contains("score=7")
        })
    };
    assert!(
        form_sent,
        "explicit form format stayed form-encoded: {:?}",
        server.requests.lock().unwrap()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_queued_job_path_runs_the_agent_and_the_receiver_job() {
    let server = server().await;
    let db = database().await;
    let queue = huginn::jobs::memory_queue();
    huginn::runtime::install(db.clone(), queue.clone()).unwrap();

    let mut source = website("Queue source", format!("{}/page", server.url));
    // Deliberately delete every source event before the receiver job runs. The
    // job must carry its own payload instead of reloading the deleted row.
    source.keep_events = 0;
    source.save(&db).await.unwrap();
    let source_id = source.id.unwrap();
    let mut receiver = trigger("Queue receiver", "title", "eq", "One");
    receiver.save(&db).await.unwrap();
    let receiver_id = receiver.id.unwrap();
    Link {
        source_id,
        receiver_id,
        ..Link::default()
    }
    .save(&db)
    .await
    .unwrap();

    huginn::jobs::enqueue_run(&queue, source_id).unwrap();
    let mut outcomes = queue.perform_all("agents").await;
    // The run job enqueues ReceiveEventJob while perform_all is draining, so
    // a second drain proves both serialised decoders and the runtime global.
    for _ in 0..4 {
        if queue.is_empty("agents") {
            break;
        }
        outcomes.extend(queue.perform_all("agents").await);
    }
    assert!(
        outcomes
            .iter()
            .all(|outcome| !matches!(outcome, iron_jobs::Outcome::Failed { .. })),
        "no queued job failed: {outcomes:?}"
    );
    assert_eq!(
        events(&db, source_id).await.len(),
        0,
        "retention deleted the source"
    );
    let received = events(&db, receiver_id).await;
    assert_eq!(received.len(), 1, "the queued receiver job ran");
    assert_eq!(received[0].payload["title"], "One");
    assert_eq!(received[0].payload["_hops"], 1);

    // A genuine failure gets one retry and leaves its claim in place for the
    // lease, so another worker cannot start the same run.
    let mut broken = website("Broken queue agent", "http://127.0.0.1:9/fail".into());
    broken.save(&db).await.unwrap();
    let broken_id = broken.id.unwrap();
    AgentClaim {
        agent_id: broken_id,
        token: "broken-claim".into(),
        expires_at: "2999-01-01T00:00:00Z".into(),
        created_at: iron::time::now_rfc3339(),
        ..AgentClaim::default()
    }
    .save(&db)
    .await
    .unwrap();
    huginn::jobs::enqueue_run_claim(&queue, broken_id, "broken-claim").unwrap();
    let failed = queue.perform_all("agents").await;
    assert!(matches!(
        failed.first(),
        Some(iron_jobs::Outcome::Failed { attempts: 2, .. })
    ));
    assert_eq!(
        AgentClaim::query(&db)
            .where_eq("agent_id", broken_id)
            .count()
            .await
            .unwrap(),
        1,
        "a failed job did not release the claim"
    );
}

#[tokio::test]
async fn digest_fires_at_the_threshold_and_consumes_its_buffer() {
    let db = database().await;
    let queue = huginn::jobs::memory_queue();
    let client = reqwest::Client::new();
    let mut digest = Agent {
        user_id: 1,
        kind: "digest".into(),
        name: "Digest".into(),
        options: json!({"kind": "digest", "count": 2, "max_age_hours": 24}),
        schedule: "never".into(),
        keep_events: 10,
        ..Agent::default()
    };
    digest.save(&db).await.unwrap();
    let id = digest.id.unwrap();
    AgentMemory {
        agent_id: id,
        key: "digest_buffer".into(),
        value: json!([{
            "created_at": iron::time::now_rfc3339(),
            "payload": {"n": 1}
        }]),
        ..AgentMemory::default()
    }
    .save(&db)
    .await
    .unwrap();

    huginn::agents::run_agent(&db, &queue, &client, id, Some(json!({"n": 2, "_hops": 1})))
        .await
        .unwrap();
    let stored = events(&db, id).await;
    assert_eq!(stored.len(), 1, "old buffer was consumed into the digest");
    assert_eq!(stored[0].payload["kind"], "digest");
    assert_eq!(stored[0].payload["count"], 2);
}

#[tokio::test]
async fn a_digest_buffers_without_propagating_and_does_not_feed_its_own_output_back() {
    let db = database().await;
    let queue = huginn::jobs::memory_queue();
    let client = reqwest::Client::new();
    let mut digest = Agent {
        user_id: 1,
        kind: "digest".into(),
        name: "Buffered digest".into(),
        options: json!({"kind": "digest", "count": 2, "max_age_hours": 24}),
        schedule: "never".into(),
        keep_events: 10,
        ..Agent::default()
    };
    digest.save(&db).await.unwrap();
    let digest_id = digest.id.unwrap();
    let mut receiver = trigger("Digest receiver", "kind", "eq", "digest");
    receiver.save(&db).await.unwrap();
    Link {
        source_id: digest_id,
        receiver_id: receiver.id.unwrap(),
        ..Link::default()
    }
    .save(&db)
    .await
    .unwrap();

    huginn::agents::run_agent(&db, &queue, &client, digest_id, Some(json!({"n": 1})))
        .await
        .unwrap();
    assert!(
        queue.is_empty("agents"),
        "a below-threshold digest did not propagate"
    );
    assert_eq!(
        events(&db, digest_id).await.len(),
        0,
        "buffer is not an event"
    );
    assert_eq!(
        AgentMemory::query(&db)
            .where_eq("agent_id", digest_id)
            .count()
            .await
            .unwrap(),
        1,
        "the buffer lives in durable agent memory"
    );

    huginn::agents::run_agent(&db, &queue, &client, digest_id, Some(json!({"n": 2})))
        .await
        .unwrap();
    assert_eq!(queue.len("agents"), 1, "the fired digest propagated once");
    let stored = events(&db, digest_id).await;
    assert_eq!(stored.len(), 1, "the digest output is the only event");
    assert_eq!(
        AgentMemory::query(&db)
            .where_eq("agent_id", digest_id)
            .count()
            .await
            .unwrap(),
        0,
        "the consumed buffer was cleared"
    );
    assert_eq!(stored[0].payload["kind"], "digest");
    assert_eq!(stored[0].payload["count"], 2);

    // Start a second cycle. The previous digest output must not be counted as
    // input; only n=3 and n=4 belong in the next digest.
    huginn::agents::run_agent(&db, &queue, &client, digest_id, Some(json!({"n": 3})))
        .await
        .unwrap();
    assert_eq!(
        queue.len("agents"),
        1,
        "the second buffer did not propagate"
    );
    huginn::agents::run_agent(&db, &queue, &client, digest_id, Some(json!({"n": 4})))
        .await
        .unwrap();
    assert_eq!(queue.len("agents"), 2, "the second digest propagated once");
    let stored = events(&db, digest_id).await;
    assert_eq!(stored.len(), 2, "two digest outputs, no buffer events");
    let latest = stored
        .iter()
        .find(|event| event.payload["kind"] == "digest" && event.payload["events"][1]["n"] == 4)
        .expect("second digest output");
    assert_eq!(latest.payload["count"], 2);
    assert_eq!(latest.payload["events"].as_array().unwrap().len(), 2);
    assert!(latest.payload["events"]
        .as_array()
        .unwrap()
        .iter()
        .all(|event| event.get("kind").is_none()));
}

#[tokio::test]
async fn a_failed_fetch_writes_a_log_and_last_error() {
    let db = database().await;
    let queue = huginn::jobs::memory_queue();
    let client = reqwest::Client::new();
    let mut agent = website("Broken", "http://127.0.0.1:9/nope".into());
    agent.save(&db).await.unwrap();
    let id = agent.id.unwrap();

    let error = huginn::agents::run_agent(&db, &queue, &client, id, None)
        .await
        .expect_err("connection refused");
    assert!(error.message().contains("agent request failed"));
    let saved = Agent::find(&db, id).await.unwrap();
    assert!(saved.last_error.is_some());
    assert!(saved.last_run_at.is_some());
    let logs = AgentLog::query(&db)
        .where_eq("agent_id", id)
        .all()
        .await
        .unwrap();
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].level, "error");
    let runs = Run::query(&db)
        .where_eq("agent_id", id)
        .all()
        .await
        .unwrap();
    assert_eq!(runs[0].status, "failed");
}
