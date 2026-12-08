//! Huginn's core models: users, agents, events, links, logs, scenarios and runs.

use std::collections::BTreeMap;

use iron::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct User {
    pub id: Option<i64>,
    pub email: String,
    pub password_digest: String,
    pub admin: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// The typed options stored in `agents.options`.
///
/// The database column stays a JSON blob, as in Huginn; this enum is the
/// boundary that rejects an unknown kind before a scheduler tick sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AgentOptions {
    Website {
        url: String,
        selectors: BTreeMap<String, String>,
    },
    Rss {
        url: String,
        dedupe_on: String,
    },
    Post {
        url: String,
        method: String,
        payload: BTreeMap<String, String>,
        #[serde(default = "default_post_format")]
        format: String,
    },
    Digest {
        count: usize,
        max_age_hours: i64,
    },
    Trigger {
        path: String,
        op: String,
        value: String,
    },
}

fn default_post_format() -> String {
    "form".into()
}

impl AgentOptions {
    pub const KINDS: [&'static str; 5] = ["website", "rss", "post", "digest", "trigger"];

    pub fn kind(&self) -> &'static str {
        match self {
            AgentOptions::Website { .. } => "website",
            AgentOptions::Rss { .. } => "rss",
            AgentOptions::Post { .. } => "post",
            AgentOptions::Digest { .. } => "digest",
            AgentOptions::Trigger { .. } => "trigger",
        }
    }

    pub fn parse(value: &Value) -> Result<AgentOptions> {
        let kind = value
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !Self::KINDS.contains(&kind) {
            return Err(Error::unprocessable(format!(
                "unknown agent kind `{kind}`; supported: {}",
                Self::KINDS.join(", ")
            )));
        }
        serde_json::from_value(value.clone())
            .map_err(|error| Error::unprocessable(format!("options: {error}")))
    }

    pub fn validate(&self) -> Result<()> {
        match self {
            AgentOptions::Website { url, selectors } => {
                require_http_url(url)?;
                if selectors.is_empty() {
                    return Err(Error::unprocessable(
                        "options: website selectors cannot be empty",
                    ));
                }
                for (field, selector) in selectors {
                    if field.trim().is_empty() || selector.trim().is_empty() {
                        return Err(Error::unprocessable(
                            "options: selector names and values cannot be blank",
                        ));
                    }
                    scraper::Selector::parse(selector).map_err(|_| {
                        Error::unprocessable(format!(
                            "options: `{field}` has an invalid CSS selector"
                        ))
                    })?;
                }
            }
            AgentOptions::Rss { url, dedupe_on } => {
                require_http_url(url)?;
                if !["guid", "link"].contains(&dedupe_on.as_str()) {
                    return Err(Error::unprocessable(
                        "options: rss dedupe_on must be `guid` or `link`",
                    ));
                }
            }
            AgentOptions::Post {
                url,
                method,
                format,
                ..
            } => {
                require_http_url(url)?;
                if !["post", "put", "patch"].contains(&method.to_ascii_lowercase().as_str()) {
                    return Err(Error::unprocessable(
                        "options: post method must be post, put or patch",
                    ));
                }
                if !["form", "json"].contains(&format.to_ascii_lowercase().as_str()) {
                    return Err(Error::unprocessable(
                        "options: post format must be `form` or `json`",
                    ));
                }
            }
            AgentOptions::Digest {
                count,
                max_age_hours,
            } => {
                if *count == 0 {
                    return Err(Error::unprocessable(
                        "options: digest count must be positive",
                    ));
                }
                if *max_age_hours <= 0 {
                    return Err(Error::unprocessable(
                        "options: digest max_age_hours must be positive",
                    ));
                }
            }
            AgentOptions::Trigger { path, op, value } => {
                if path.trim().is_empty() {
                    return Err(Error::unprocessable(
                        "options: trigger path cannot be blank",
                    ));
                }
                if !["eq", "neq", "gt", "lt", "contains"].contains(&op.as_str()) {
                    return Err(Error::unprocessable(
                        "options: trigger op must be eq, neq, gt, lt or contains",
                    ));
                }
                if op == "contains" && value.is_empty() {
                    return Err(Error::unprocessable("options: contains needs a value"));
                }
            }
        }
        Ok(())
    }
}

fn require_http_url(url: &str) -> Result<()> {
    let parsed = url::Url::parse(url)
        .map_err(|_| Error::unprocessable("options: url must be a valid http(s) URL"))?;
    if !["http", "https"].contains(&parsed.scheme()) {
        return Err(Error::unprocessable(
            "options: url must be a valid http(s) URL",
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Agent {
    pub id: Option<i64>,
    pub user_id: i64,
    pub kind: String,
    pub name: String,
    pub options: Value,
    pub schedule: String,
    pub next_run_at: Option<String>,
    pub last_run_at: Option<String>,
    pub last_error: Option<String>,
    pub keep_events: i64,
    pub is_disabled: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl Agent {
    pub fn options(&self) -> Result<AgentOptions> {
        AgentOptions::parse(&self.options)
    }

    pub fn schedule_enum(&self) -> Result<crate::schedule::Schedule> {
        crate::schedule::Schedule::parse(&self.schedule)
    }

    /// The next due time after `now`, or `None` when the agent never polls or
    /// is disabled.
    pub fn next_run(&self, now: &str) -> Result<Option<String>> {
        if self.is_disabled {
            return Ok(None);
        }
        self.schedule_enum()?.next_after(now)
    }

    pub fn status(&self) -> &'static str {
        if self.is_disabled {
            "disabled"
        } else if self.last_error.is_some() {
            "error"
        } else {
            "ok"
        }
    }

    pub fn display_kind(&self) -> &str {
        if self.kind.is_empty() {
            "unknown"
        } else {
            &self.kind
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Event {
    pub id: Option<i64>,
    pub agent_id: i64,
    pub payload: Value,
    pub created_at: String,
    pub expires_at: Option<String>,
}

impl Event {
    /// A single-line preview: templates can print a string but cannot format
    /// JSON themselves.
    pub fn preview(&self) -> String {
        let text = serde_json::to_string(&self.payload).unwrap_or_else(|_| "{}".into());
        if text.chars().count() > 140 {
            format!("{}…", text.chars().take(139).collect::<String>())
        } else {
            text
        }
    }

    pub fn pretty_payload(&self) -> String {
        serde_json::to_string_pretty(&self.payload).unwrap_or_else(|_| "{}".into())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Link {
    pub id: Option<i64>,
    pub source_id: i64,
    pub receiver_id: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct AgentLog {
    pub id: Option<i64>,
    pub agent_id: i64,
    pub level: String,
    pub message: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct AgentClaim {
    pub id: Option<i64>,
    pub agent_id: i64,
    pub token: String,
    pub expires_at: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct AgentMemory {
    pub id: Option<i64>,
    pub agent_id: i64,
    pub key: String,
    pub value: Value,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Scenario {
    pub id: Option<i64>,
    pub name: String,
    pub description: Option<String>,
    pub is_public: bool,
}

impl Scenario {
    pub fn validate(&self) -> Validation {
        Validation::new()
            .presence("name", &self.name)
            .length_max("name", &self.name, 140)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct ScenarioAgent {
    pub id: Option<i64>,
    pub scenario_id: i64,
    pub agent_id: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Run {
    pub id: Option<i64>,
    pub agent_id: i64,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub status: String,
    pub events_count: i64,
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_kinds_name_the_five_types() {
        let error = AgentOptions::parse(&serde_json::json!({"kind": "javascript"}))
            .expect_err("javascript is out of parity");
        assert!(error
            .message()
            .contains("website, rss, post, digest, trigger"));
    }

    #[test]
    fn options_round_trip_through_the_json_column() {
        let options = AgentOptions::Website {
            url: "http://example.test/".into(),
            selectors: BTreeMap::from([("title".to_string(), "h1".to_string())]),
        };
        let value = serde_json::to_value(&options).unwrap();
        assert_eq!(AgentOptions::parse(&value).unwrap(), options);
    }

    #[test]
    fn schedules_and_disabled_agents_have_no_next_run() {
        let mut agent = Agent {
            schedule: "hourly".into(),
            ..Agent::default()
        };
        assert!(agent.next_run("2026-12-08T12:00:00Z").unwrap().is_some());
        agent.is_disabled = true;
        assert!(agent.next_run("2026-12-08T12:00:00Z").unwrap().is_none());
        agent.is_disabled = false;
        agent.schedule = "never".into();
        assert!(agent.next_run("2026-12-08T12:00:00Z").unwrap().is_none());
    }
}
