//! Layer 5 in the shape the specs use it: a job on a queue, a mailer on a
//! transport, a channel on a server, and a blob on a storage service.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use iron::prelude::*;
use iron_jobs::{FileAdapter, Job, JobCodec, MemoryAdapter, Queue};
use iron_mail::{Mail, Mailer, SmtpTransport, TestTransport};
use iron_storage::{attachments, Blob, DiskService, MemoryService, Service, Transformer, Variant};
use serde_json::{json, Value};

// ----- jobs ----------------------------------------------------------------

pub struct RunAgentJob {
    pub agent_id: i64,
}

static RAN_AGENT_JOBS: AtomicUsize = AtomicUsize::new(0);

impl Job for RunAgentJob {
    fn queue(&self) -> &'static str {
        "agents"
    }

    fn max_attempts(&self) -> u32 {
        3
    }

    fn discard_on(&self, _error: &Error) -> bool {
        false
    }

    fn perform(&mut self) -> Result<()> {
        let _ = self.agent_id;
        let _ = iron::time::now_rfc3339();
        RAN_AGENT_JOBS.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

impl JobCodec for RunAgentJob {
    fn kind() -> &'static str {
        "run_agent"
    }

    fn encode(&self) -> Value {
        json!({ "agent_id": self.agent_id })
    }

    fn decode(payload: &Value) -> Result<Self> {
        Ok(RunAgentJob {
            agent_id: payload["agent_id"].as_i64().unwrap_or_default(),
        })
    }
}

pub async fn jobs() -> Result<()> {
    let queue = Queue::new(MemoryAdapter::new());
    queue.enqueue(RunAgentJob { agent_id: 1 })?;
    let one = queue.perform_one("agents").await;
    assert!(matches!(one, Some(iron_jobs::Outcome::Succeeded { .. })));
    let all = queue.perform_all("agents").await;
    assert!(all.is_empty());
    Ok(())
}

/// The Huginn scheduler's persistent path: `FileAdapter` rejects a plain
/// `enqueue` (the job is not serialisable) and requires `register` before a
/// serialised job can be decoded and performed.
pub async fn persistent_jobs() -> Result<usize> {
    let path = format!("tmp/api-probe-scheduler-{}.json", std::process::id());
    let _ = std::fs::remove_file(&path);
    let file = FileAdapter::open(path)?;
    file.register::<RunAgentJob>();
    let queue = Queue::new(file);

    assert!(
        queue.enqueue(RunAgentJob { agent_id: 9 }).is_err(),
        "FileAdapter refuses a non-serialised job"
    );
    queue.enqueue_serialized(RunAgentJob { agent_id: 9 })?;
    let outcomes = queue.perform_all("agents").await;
    assert_eq!(outcomes.len(), 1, "one job was waiting");
    assert!(matches!(outcomes[0], iron_jobs::Outcome::Succeeded { .. }));
    Ok(RAN_AGENT_JOBS.load(Ordering::SeqCst))
}

// ----- mail ----------------------------------------------------------------

pub struct OrderConfirmation {
    pub email: String,
}

impl Mailer for OrderConfirmation {
    fn action(&self) -> &'static str {
        "order_confirmation"
    }

    fn from(&self) -> String {
        "orders@example.com".into()
    }

    fn to(&self) -> Vec<String> {
        vec![self.email.clone()]
    }

    fn subject(&self) -> String {
        "Your order".into()
    }

    fn mailer_name() -> String {
        // The spec puts its templates under `views/mailer/`; the default
        // would be `views/order_confirmation/order_confirmation.*`.
        "mailer".into()
    }

    fn assigns(&self) -> iron::view::Assigns {
        let mut assigns = iron::view::Assigns::new();
        assigns.insert("email".into(), json!(self.email));
        assigns
    }

    fn headers(&self) -> Vec<(String, String)> {
        vec![("X-Probe".to_string(), "1".to_string())]
    }
}

pub async fn mail(views: &iron::view::ViewEngine, queue: &Queue) -> Result<Vec<Mail>> {
    let mailer = OrderConfirmation {
        email: "buyer@example.com".into(),
    };
    let captured = TestTransport::new();
    mailer.deliver(views, &captured).await?;
    let deliveries: Vec<Mail> = captured.deliveries();
    assert_eq!(deliveries.len(), 1, "the test transport captured one mail");
    assert_eq!(deliveries[0].subject(), "Your order");
    assert!(
        deliveries[0]
            .text()
            .unwrap_or_default()
            .contains("buyer@example.com"),
        "the text template rendered with its assigns"
    );

    let smtp = SmtpTransport::new("127.0.0.1:2525")
        .with_credentials("user", "pass")
        .starttls();
    let _implicit = SmtpTransport::new("127.0.0.1:2465").implicit_tls();
    mailer.deliver_later(views, queue, &smtp)?;

    let _built: Mail = mailer.mail(views)?;
    Ok(deliveries)
}

// ----- cable ---------------------------------------------------------------

pub struct ChatChannel {
    pub stream: String,
}

#[iron::async_trait]
impl iron_cable::Channel for ChatChannel {
    fn stream(&self) -> &str {
        &self.stream
    }

    async fn subscribed(&mut self) {}

    async fn received(&mut self, _data: &str) {}

    async fn unsubscribed(&mut self) {}
}

pub fn cable() -> Result<()> {
    let server = iron_cable::Server::new()
        .authenticate(|handshake| handshake.cookie("session").is_some())
        .with_bus(Arc::new(iron_cable::FileBus::new(
            "tmp/api-probe-cable.jsonl",
        )));
    server.channel("ChatChannel", |identifier| {
        let room = identifier.params.get("room")?.as_str()?.to_string();
        Some(ChatChannel {
            stream: format!("chat:{room}"),
        })
    });
    server.broadcast("chat:1", &json!({ "body": "hello" }));
    Ok(())
}

// ----- storage -------------------------------------------------------------

struct Uppercase;

impl Transformer for Uppercase {
    fn transform(&self, bytes: &[u8]) -> iron_storage::Result<Vec<u8>> {
        Ok(bytes.to_ascii_uppercase())
    }
}

pub async fn storage() -> Result<()> {
    let disk = DiskService::new("tmp/api-probe-storage")?;
    let memory = MemoryService::new();
    let blob = Blob::new("avatar.png", "image/png", b"png");

    disk.upload(&blob, b"png").await?;
    assert_eq!(disk.download(&blob.key).await?, b"png");
    assert!(disk.exists(&blob.key).await?);
    let variant = disk
        .variant(&blob, &Variant::new("thumb"), &Uppercase)
        .await?;
    assert!(variant.key.contains("thumb"));

    let db = Database::memory();
    db.migrate(&[attachments::migration()]).await?;
    attachments::attach_one(&db, &memory, "User", 7, "avatar", &blob, b"png").await?;
    let row = attachments::one(&db, "User", 7, "avatar").await?;
    assert!(row.is_some(), "the attachment row was written");
    attachments::detach(&db, &memory, "User", 7, "avatar").await?;
    assert!(
        attachments::one(&db, "User", 7, "avatar").await?.is_none(),
        "detach removed the attachment row"
    );

    disk.delete(&blob.key).await?;
    Ok(())
}
