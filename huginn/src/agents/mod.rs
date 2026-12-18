//! The five parity agents and the run pipeline that stores their events.
//!
//! `execute` is pure with respect to the agent row: it fetches, buffers or
//! filters and returns the payloads that belong in `events`. `run_agent`
//! owns the observability and durability around it: the run row, the log on
//! failure, `last_error`, event retention and propagation.

use std::collections::BTreeMap;

use chrono::{DateTime, Duration};
use iron::prelude::*;
use iron_jobs::Queue;
use scraper::{Html, Selector};
use serde_json::{json, Map, Value};

use crate::models::{Agent, AgentLog, AgentMemory, AgentOptions, Event, Run};

/// What a handler produced and whether the new events should propagate.
pub struct AgentOutput {
    pub events: Vec<Value>,
    pub propagate: bool,
    /// A fired digest has consumed its durable buffer.
    pub clear_digest: bool,
}

impl AgentOutput {
    fn emitted(events: Vec<Value>) -> Self {
        Self {
            events,
            propagate: true,
            clear_digest: false,
        }
    }
}

const RSS_MEMORY_PREFIX: &str = "rss_dedupe:";
const DIGEST_MEMORY_KEY: &str = "digest_buffer";

/// Run one agent, store its output and hand each new event to propagation.
pub async fn run_agent(
    db: &Database,
    queue: &Queue,
    http: &reqwest::Client,
    agent_id: i64,
    inbound: Option<Value>,
) -> Result<()> {
    let mut agent = Agent::find(db, agent_id).await?;
    let options = match agent.options().and_then(|options| {
        options.validate()?;
        Ok(options)
    }) {
        Ok(options) => options,
        Err(error) => {
            let run = start_run(db, agent_id).await?;
            fail_run(db, &mut agent, run, error.message()).await;
            return Err(error);
        }
    };

    let hops = inbound
        .as_ref()
        .and_then(|payload| payload.get("_hops"))
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let run = start_run(db, agent_id).await?;
    let output = match execute(db, http, &agent, &options, inbound.as_ref()).await {
        Ok(output) => output,
        Err(error) => {
            fail_run(db, &mut agent, run, error.message()).await;
            return Err(error);
        }
    };
    let propagate = output.propagate;
    let clear_digest = output.clear_digest;
    let payloads = output.events;

    let now = iron::time::now_rfc3339();
    let expires_at = plus_days(&now, 1)?;
    // Persist every event and finish the digest/retention work as one unit.
    // A failure here must fail the run too; leaving a `running` row forever
    // would make the UI lie about the agent's last attempt.
    let persistence: Result<Vec<(i64, Value)>> = async {
        let mut stored = Vec::new();
        for payload in payloads {
            let mut payload = payload;
            if let Value::Object(object) = &mut payload {
                object.insert("_hops".into(), json!(hops));
            }
            let job_payload = payload.clone();
            let mut event = Event {
                agent_id,
                payload,
                created_at: now.clone(),
                expires_at: Some(expires_at.clone()),
                ..Event::default()
            };
            event.save(db).await?;
            stored.push((event.id.unwrap_or_default(), job_payload));
        }

        if let AgentOptions::Rss { dedupe_on, .. } = &options {
            remember_rss_keys(db, agent_id, dedupe_on, &stored).await?;
        }
        // A fired digest consumed its durable buffer. Clear it only after the
        // digest event is safely written.
        if clear_digest {
            clear_digest_memory(db, agent_id).await?;
        }
        trim_events(db, agent_id, agent.keep_events).await?;
        Ok(stored)
    }
    .await;
    let stored = match persistence {
        Ok(stored) => stored,
        Err(error) => {
            fail_run(db, &mut agent, run, error.message()).await;
            return Err(error);
        }
    };

    agent.last_run_at = Some(now.clone());
    agent.last_error = None;
    if let Err(error) = agent.save(db).await {
        fail_run(db, &mut agent, run, error.message()).await;
        return Err(error);
    }

    let mut run = run;
    run.finished_at = Some(now);
    run.status = "succeeded".into();
    run.events_count = stored.len() as i64;
    if let Err(error) = run.save(db).await {
        fail_run(db, &mut agent, run, error.message()).await;
        return Err(error);
    }

    if propagate {
        for (event_id, payload) in stored {
            crate::propagation::enqueue_for_event(db, queue, agent_id, event_id, hops, payload)
                .await?;
        }
    }
    Ok(())
}

/// Fetch, parse or filter. Website/Rss poll; Post/Trigger need an event;
/// Digest buffers and emits one event when its threshold is reached.
pub async fn execute(
    db: &Database,
    http: &reqwest::Client,
    agent: &Agent,
    options: &AgentOptions,
    inbound: Option<&Value>,
) -> Result<AgentOutput> {
    match options {
        AgentOptions::Website { url, selectors } => {
            let response = http.get(url).send().await.map_err(http_error)?;
            let response = response.error_for_status().map_err(http_error)?;
            let body = response.text().await.map_err(http_error)?;
            website_events(&body, selectors).map(AgentOutput::emitted)
        }
        AgentOptions::Rss { url, dedupe_on } => {
            let response = http.get(url).send().await.map_err(http_error)?;
            let response = response.error_for_status().map_err(http_error)?;
            let body = response.bytes().await.map_err(http_error)?;
            let payloads = rss_payloads(&body, dedupe_on)?;
            let existing = rss_seen_keys(db, agent.id.unwrap_or_default(), dedupe_on).await?;
            Ok(AgentOutput::emitted(
                payloads
                    .into_iter()
                    .filter(|payload| {
                        payload
                            .get(dedupe_on.as_str())
                            .and_then(Value::as_str)
                            .map(|key| !existing.contains(key))
                            .unwrap_or(true)
                    })
                    .collect(),
            ))
        }
        AgentOptions::Post {
            url,
            method,
            payload,
            format,
        } => {
            let inbound = require_inbound(inbound, "post")?;
            let body = interpolate_payload(payload, inbound);
            let request = match method.to_ascii_lowercase().as_str() {
                "post" => http.post(url),
                "put" => http.put(url),
                "patch" => http.patch(url),
                _ => {
                    return Err(Error::unprocessable(
                        "post method must be post, put or patch",
                    ))
                }
            };
            let request = if format.eq_ignore_ascii_case("json") {
                request.json(&body)
            } else {
                let form: BTreeMap<String, String> = body
                    .into_iter()
                    .map(|(key, value)| {
                        let text = match value {
                            Value::String(text) => text,
                            other => other.to_string(),
                        };
                        (key, text)
                    })
                    .collect();
                request.form(&form)
            };
            let response = request.send().await.map_err(http_error)?;
            if !response.status().is_success() {
                return Err(Error::internal(format!(
                    "post agent got HTTP {} from {url}",
                    response.status().as_u16()
                )));
            }
            Ok(AgentOutput::emitted(Vec::new()))
        }
        AgentOptions::Digest {
            count,
            max_age_hours,
        } => {
            digest_events(
                db,
                agent.id.unwrap_or_default(),
                inbound,
                *count,
                *max_age_hours,
            )
            .await
        }
        AgentOptions::Trigger { path, op, value } => {
            let inbound = require_inbound(inbound, "trigger")?;
            if trigger_matches(inbound, path, op, value) {
                Ok(AgentOutput::emitted(vec![inbound.clone()]))
            } else {
                Ok(AgentOutput::emitted(Vec::new()))
            }
        }
    }
}

async fn start_run(db: &Database, agent_id: i64) -> Result<Run> {
    let mut run = Run {
        agent_id,
        started_at: iron::time::now_rfc3339(),
        status: "running".into(),
        ..Run::default()
    };
    run.save(db).await?;
    Ok(run)
}

async fn fail_run(db: &Database, agent: &mut Agent, mut run: Run, message: &str) {
    let now = iron::time::now_rfc3339();
    agent.last_run_at = Some(now.clone());
    agent.last_error = Some(message.to_string());
    if let Err(error) = agent.save(db).await {
        eprintln!(
            "huginn: could not record agent {} error: {error}",
            agent.id.unwrap_or_default()
        );
    }
    let mut log = AgentLog {
        agent_id: agent.id.unwrap_or_default(),
        level: "error".into(),
        message: message.to_string(),
        created_at: now.clone(),
        ..AgentLog::default()
    };
    if let Err(error) = log.save(db).await {
        eprintln!("huginn: could not write agent log: {error}");
    }
    run.finished_at = Some(now);
    run.status = "failed".into();
    run.error = Some(message.to_string());
    if let Err(error) = run.save(db).await {
        eprintln!("huginn: could not finish run: {error}");
    }
}

async fn trim_events(db: &Database, agent_id: i64, keep_events: i64) -> Result<()> {
    if keep_events < 0 {
        return Ok(());
    }
    let events: Vec<Event> = Event::query(db)
        .where_eq("agent_id", agent_id)
        .order_desc("created_at")
        .order_desc("id")
        .all()
        .await?;
    let keep = keep_events as usize;
    for mut event in events.into_iter().skip(keep) {
        event.destroy(db).await?;
    }
    Ok(())
}

fn plus_days(now: &str, days: i64) -> Result<String> {
    let now = DateTime::parse_from_rfc3339(now)
        .map_err(|_| Error::internal("the event timestamp was not RFC 3339"))?;
    Ok((now + Duration::days(days)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}

fn http_error(error: reqwest::Error) -> Error {
    Error::internal(format!("agent request failed: {error}"))
}

fn require_inbound<'a>(inbound: Option<&'a Value>, kind: &str) -> Result<&'a Value> {
    inbound.ok_or_else(|| {
        Error::unprocessable(format!(
            "a {kind} agent needs an inbound event; link another agent to it"
        ))
    })
}

// ----- Website -------------------------------------------------------------

/// Extract events using a named `item` selector.
///
/// `selectors["item"]` is the repeating element; every other key is a field
/// read inside each item. Without an `item` key the whole document is one
/// item. The key is named rather than positional because a JSON object has no
/// order to rely on.
fn website_events(html: &str, selectors: &BTreeMap<String, String>) -> Result<Vec<Value>> {
    let document = Html::parse_document(html);
    let mut parsed: BTreeMap<&str, Selector> = BTreeMap::new();
    for (field, selector) in selectors {
        let selector = Selector::parse(selector)
            .map_err(|_| Error::unprocessable(format!("invalid CSS selector for `{field}`")))?;
        parsed.insert(field.as_str(), selector);
    }
    let item = parsed.remove("item");

    if let Some(item_selector) = item {
        let mut events = Vec::new();
        for item in document.select(&item_selector) {
            let mut object = Map::new();
            for (field, selector) in &parsed {
                let text = item
                    .select(selector)
                    .next()
                    .map(|element| element.text().collect::<String>().trim().to_string())
                    .unwrap_or_default();
                object.insert((*field).to_string(), Value::String(text));
            }
            events.push(Value::Object(object));
        }
        return Ok(events);
    }

    let mut object = Map::new();
    for (field, selector) in &parsed {
        let text = document
            .select(selector)
            .next()
            .map(|element| element.text().collect::<String>().trim().to_string())
            .unwrap_or_default();
        object.insert((*field).to_string(), Value::String(text));
    }
    Ok(vec![Value::Object(object)])
}

// ----- Rss -----------------------------------------------------------------

fn rss_payloads(body: &[u8], dedupe_on: &str) -> Result<Vec<Value>> {
    let feed = feed_rs::parser::parse(body)
        .map_err(|error| Error::internal(format!("rss parse failed: {error}")))?;
    let mut seen = std::collections::BTreeSet::new();
    let mut payloads = Vec::new();
    for entry in feed.entries {
        let link = entry.links.first().map(|link| link.href.clone());
        let guid = entry.id.clone();
        let key = match dedupe_on {
            "guid" => guid.clone(),
            "link" => link.clone().unwrap_or_default(),
            _ => guid.clone(),
        };
        if key.is_empty() || !seen.insert(key) {
            continue;
        }
        let title = entry.title.map(|title| title.content).unwrap_or_default();
        let summary = entry
            .summary
            .map(|summary| summary.content)
            .unwrap_or_default();
        let published = entry
            .published
            .or(entry.updated)
            .map(|time| time.to_rfc3339())
            .unwrap_or_default();
        payloads.push(json!({
            "guid": guid,
            "link": link.unwrap_or_default(),
            "title": title,
            "summary": summary,
            "published": published,
        }));
    }
    Ok(payloads)
}

async fn existing_dedupe_keys(
    db: &Database,
    agent_id: i64,
    dedupe_on: &str,
) -> Result<std::collections::BTreeSet<String>> {
    let events: Vec<Event> = Event::query(db)
        .where_eq("agent_id", agent_id)
        .all()
        .await?;
    Ok(events
        .into_iter()
        .filter_map(|event| {
            event
                .payload
                .get(dedupe_on)
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .collect())
}

async fn find_memory(db: &Database, agent_id: i64, key: &str) -> Result<Option<AgentMemory>> {
    AgentMemory::query(db)
        .where_eq("agent_id", agent_id)
        .where_eq("key", key)
        .first()
        .await
}

async fn save_memory(db: &Database, agent_id: i64, key: &str, value: Value) -> Result<()> {
    let mut memory = match find_memory(db, agent_id, key).await? {
        Some(memory) => memory,
        None => AgentMemory {
            agent_id,
            key: key.to_string(),
            ..AgentMemory::default()
        },
    };
    memory.value = value;
    memory.save(db).await?;
    Ok(())
}

fn rss_memory_key(dedupe_on: &str) -> String {
    format!("{RSS_MEMORY_PREFIX}{dedupe_on}")
}

async fn rss_seen_keys(
    db: &Database,
    agent_id: i64,
    dedupe_on: &str,
) -> Result<std::collections::BTreeSet<String>> {
    let key = rss_memory_key(dedupe_on);
    if let Some(memory) = find_memory(db, agent_id, &key).await? {
        return Ok(memory
            .value
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default());
    }
    // One-time fallback for installs that polled before agent memories existed.
    existing_dedupe_keys(db, agent_id, dedupe_on).await
}

async fn remember_rss_keys(
    db: &Database,
    agent_id: i64,
    dedupe_on: &str,
    stored: &[(i64, Value)],
) -> Result<()> {
    let mut seen = rss_seen_keys(db, agent_id, dedupe_on).await?;
    for (_, payload) in stored {
        if let Some(key) = payload.get(dedupe_on).and_then(Value::as_str) {
            if !key.is_empty() {
                seen.insert(key.to_string());
            }
        }
    }
    save_memory(
        db,
        agent_id,
        &rss_memory_key(dedupe_on),
        json!(seen.into_iter().collect::<Vec<_>>()),
    )
    .await
}

async fn digest_entries(db: &Database, agent_id: i64) -> Result<Vec<(String, Value)>> {
    let Some(memory) = find_memory(db, agent_id, DIGEST_MEMORY_KEY).await? else {
        return Ok(Vec::new());
    };
    Ok(memory
        .value
        .as_array()
        .map(|entries| {
            entries
                .iter()
                .filter_map(|entry| {
                    Some((
                        entry.get("created_at")?.as_str()?.to_string(),
                        entry.get("payload")?.clone(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default())
}

async fn save_digest_entries(
    db: &Database,
    agent_id: i64,
    entries: &[(String, Value)],
) -> Result<()> {
    let value = json!(entries
        .iter()
        .map(|(created_at, payload)| json!({ "created_at": created_at, "payload": payload }))
        .collect::<Vec<_>>());
    save_memory(db, agent_id, DIGEST_MEMORY_KEY, value).await
}

async fn clear_digest_memory(db: &Database, agent_id: i64) -> Result<()> {
    if let Some(mut memory) = find_memory(db, agent_id, DIGEST_MEMORY_KEY).await? {
        memory.destroy(db).await?;
    }
    Ok(())
}

// ----- Post ----------------------------------------------------------------

fn interpolate_payload(
    template: &BTreeMap<String, String>,
    inbound: &Value,
) -> BTreeMap<String, Value> {
    template
        .iter()
        .map(|(key, value)| (key.clone(), interpolate(value, inbound)))
        .collect()
}

fn interpolate(template: &str, inbound: &Value) -> Value {
    // A whole-field placeholder keeps the JSON type, so a numeric or object
    // value selects the JSON request branch instead of being stringified.
    if let Some(path) = template
        .trim()
        .strip_prefix("{{")
        .and_then(|rest| rest.strip_suffix("}}"))
    {
        if let Some(value) = pointer(inbound, path) {
            return value.clone();
        }
    }
    let mut output = String::new();
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        output.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            output.push_str(&rest[start..]);
            return Value::String(output);
        };
        let path = after[..end].trim();
        let value = pointer(inbound, path);
        match value {
            Some(Value::String(text)) => output.push_str(text),
            Some(other) => output.push_str(&other.to_string()),
            None => {
                output.push_str("{{");
                output.push_str(path);
                output.push_str("}}");
            }
        }
        rest = &after[end + 2..];
    }
    output.push_str(rest);
    Value::String(output)
}

fn pointer<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    let path = path.trim();
    if path.is_empty() {
        return None;
    }
    if path.starts_with('/') {
        value.pointer(path)
    } else {
        value.pointer(&format!("/{}", path.replace('.', "/")))
    }
}

// ----- Digest --------------------------------------------------------------

async fn digest_events(
    db: &Database,
    agent_id: i64,
    inbound: Option<&Value>,
    count: usize,
    max_age_hours: i64,
) -> Result<AgentOutput> {
    let mut entries = digest_entries(db, agent_id).await?;
    let now = iron::time::now_rfc3339();
    if let Some(inbound) = inbound {
        entries.push((now.clone(), inbound.clone()));
    }
    let enough = entries.len() >= count;
    let old = entries
        .first()
        .and_then(|(created, _)| DateTime::parse_from_rfc3339(created).ok())
        .and_then(|created| {
            DateTime::parse_from_rfc3339(&now)
                .ok()
                .map(|now| now - created >= Duration::hours(max_age_hours))
        })
        .unwrap_or(false);

    if enough || old {
        let buffer: Vec<Value> = entries.into_iter().map(|(_, payload)| payload).collect();
        Ok(AgentOutput {
            events: vec![json!({
                "kind": "digest",
                "events": buffer,
                "count": buffer.len(),
            })],
            propagate: true,
            clear_digest: true,
        })
    } else if inbound.is_some() {
        save_digest_entries(db, agent_id, &entries).await?;
        Ok(AgentOutput {
            events: Vec::new(),
            propagate: false,
            clear_digest: false,
        })
    } else {
        Ok(AgentOutput {
            events: Vec::new(),
            propagate: false,
            clear_digest: false,
        })
    }
}

// ----- Trigger -------------------------------------------------------------

fn trigger_matches(inbound: &Value, path: &str, op: &str, expected: &str) -> bool {
    let Some(actual) = pointer(inbound, path) else {
        return false;
    };
    match op {
        "eq" => json_matches(actual, expected),
        "neq" => !json_matches(actual, expected),
        "contains" => match actual {
            Value::String(text) => text.contains(expected),
            Value::Array(items) => items.iter().any(|item| json_matches(item, expected)),
            _ => false,
        },
        "gt" | "lt" => {
            let Some(actual) = as_number(actual) else {
                return false;
            };
            let Ok(expected) = expected.parse::<f64>() else {
                return false;
            };
            if op == "gt" {
                actual > expected
            } else {
                actual < expected
            }
        }
        _ => false,
    }
}

fn json_matches(actual: &Value, expected: &str) -> bool {
    match actual {
        Value::String(text) => text == expected,
        Value::Number(number) => number
            .as_f64()
            .zip(expected.parse::<f64>().ok())
            .map(|(actual, expected)| (actual - expected).abs() < f64::EPSILON)
            .unwrap_or(false),
        Value::Bool(boolean) => expected
            .parse::<bool>()
            .map(|value| value == *boolean)
            .unwrap_or(false),
        Value::Null => expected.is_empty() || expected == "null",
        other => serde_json::to_string(other)
            .map(|text| text == expected)
            .unwrap_or(false),
    }
}

fn as_number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text.parse().ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn website_emits_one_event_per_item() {
        let html = r#"
            <div class="item"><h2>One</h2><a href="/1">first</a></div>
            <div class="item"><h2>Two</h2><a href="/2">second</a></div>
        "#;
        let selectors = BTreeMap::from([
            ("item".to_string(), ".item".to_string()),
            ("title".to_string(), "h2".to_string()),
            ("link".to_string(), "a".to_string()),
        ]);
        let events = website_events(html, &selectors).unwrap();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0]["title"], "One");
        assert_eq!(events[1]["link"], "second");
    }

    #[test]
    fn website_without_an_item_reads_the_document_once() {
        let selectors = BTreeMap::from([
            ("title".to_string(), "h1".to_string()),
            ("byline".to_string(), ".byline".to_string()),
        ]);
        let events = website_events("<h1>Hello</h1><p class='byline'>Ada</p>", &selectors).unwrap();
        assert_eq!(events, vec![json!({"title": "Hello", "byline": "Ada"})]);
    }

    #[test]
    fn rss_dedupes_within_one_feed() {
        let body = br#"<?xml version="1.0"?>
            <rss version="2.0"><channel><title>T</title><link>http://x/</link>
            <item><title>One</title><link>http://x/1</link><guid>one</guid></item>
            <item><title>One again</title><link>http://x/1</link><guid>one</guid></item>
            <item><title>Two</title><link>http://x/2</link><guid>two</guid></item>
            </channel></rss>"#;
        let payloads = rss_payloads(body, "guid").unwrap();
        assert_eq!(payloads.len(), 2);
        assert_eq!(payloads[1]["title"], "Two");
    }

    #[test]
    fn post_interpolates_dot_and_pointer_paths() {
        let inbound = json!({"title": "Hello", "user": {"name": "Ada"}});
        let template = BTreeMap::from([
            ("title".to_string(), "{{title}}".to_string()),
            ("name".to_string(), "{{user.name}}".to_string()),
            ("name2".to_string(), "{{/user/name}}".to_string()),
        ]);
        let body = interpolate_payload(&template, &inbound);
        assert_eq!(body["name"], "Ada");
        assert_eq!(body["name2"], "Ada");
        assert_eq!(body["title"], "Hello");
    }

    #[test]
    fn post_keeps_whole_placeholder_json_types() {
        let inbound = json!({"score": 7, "user": {"name": "Ada"}});
        let template = BTreeMap::from([
            ("score".to_string(), "{{score}}".to_string()),
            ("user".to_string(), "{{user}}".to_string()),
            ("label".to_string(), "score={{score}}".to_string()),
        ]);
        let body = interpolate_payload(&template, &inbound);
        assert_eq!(body["score"], json!(7));
        assert_eq!(body["user"], json!({"name": "Ada"}));
        assert_eq!(body["label"], json!("score=7"));
    }

    #[test]
    fn trigger_comparisons_cover_each_operator() {
        let event = json!({"score": 7, "tag": "rust", "list": ["a", "b"]});
        assert!(trigger_matches(&event, "score", "gt", "5"));
        assert!(!trigger_matches(&event, "score", "lt", "5"));
        assert!(trigger_matches(&event, "tag", "eq", "rust"));
        assert!(trigger_matches(&event, "tag", "contains", "us"));
        assert!(trigger_matches(&event, "list", "contains", "b"));
        assert!(!trigger_matches(&event, "missing", "eq", "x"));
    }

    #[test]
    fn post_format_defaults_to_form_and_rejects_unknown_values() {
        let form = AgentOptions::parse(&json!({
            "kind": "post",
            "url": "http://example.test/hook",
            "method": "post",
            "payload": {}
        }))
        .unwrap();
        match form {
            AgentOptions::Post { format, .. } => assert_eq!(format, "form"),
            _ => panic!("expected a post agent"),
        }
        let invalid = AgentOptions::parse(&json!({
            "kind": "post",
            "url": "http://example.test/hook",
            "method": "post",
            "payload": {},
            "format": "xml"
        }))
        .unwrap();
        assert!(invalid.validate().is_err());
    }

    #[tokio::test]
    async fn digest_age_uses_durable_memory_not_event_expiry() {
        let db = Database::memory();
        Migrator::new(crate::migrations::all())
            .run(&db)
            .await
            .unwrap();
        save_digest_entries(&db, 1, &[("2020-01-01T00:00:00Z".into(), json!({"n": 1}))])
            .await
            .unwrap();
        let digest = digest_events(&db, 1, None, 5, 24).await.unwrap();
        assert!(digest.propagate);
        assert!(digest.clear_digest);
        assert_eq!(digest.events[0]["count"], json!(1));
    }

    #[test]
    fn digest_fires_at_the_count_threshold() {
        let db = Database::memory();
        // The helper only queries events; an unmigrated memory database has
        // the table created by the model's first query in this test harness.
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            Migrator::new(crate::migrations::all())
                .run(&db)
                .await
                .unwrap();
            // An inbound event below the threshold goes into durable memory
            // and is not propagated yet.
            let first = digest_events(&db, 1, Some(&json!({"n": 1})), 2, 24)
                .await
                .unwrap();
            assert!(first.events.is_empty());
            assert!(!first.propagate);
            assert_eq!(digest_entries(&db, 1).await.unwrap().len(), 1);
            // The second event reaches the count and produces one digest with
            // both payloads; the caller clears the buffer after storing it.
            let digest = digest_events(&db, 1, Some(&json!({"n": 2})), 2, 24)
                .await
                .unwrap();
            assert!(digest.propagate);
            assert!(digest.clear_digest);
            assert_eq!(digest.events.len(), 1);
            assert_eq!(digest.events[0]["count"], json!(2));
            assert_eq!(digest.events[0]["events"][0]["n"], json!(1));
        });
    }
}
