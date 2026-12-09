//! Agent CRUD, manual run, toggle and the signed-in dashboard.

use std::collections::HashMap;

use iron::prelude::*;
use serde_json::{json, Map, Value};

use crate::models::{
    Agent, AgentClaim, AgentLog, AgentMemory, AgentOptions, Event, Link, Run, ScenarioAgent,
};
use crate::schedule::Schedule;

pub struct AgentsController {
    ctx: Context,
}

#[async_trait]
impl Controller for AgentsController {
    iron::controller_context!();

    fn filters(&self) -> Vec<Filter> {
        vec![Filter::new("require_login")]
    }

    async fn run_filter(&mut self, name: &str) -> Result<()> {
        match name {
            "require_login" => crate::auth::require_user(&mut self.ctx).await.map(|_| ()),
            _ => Ok(()),
        }
    }

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        crate::auth::rescue(&mut self.ctx, error.clone())
            .ok()
            .flatten()
    }

    async fn action(&mut self, name: &str) -> Result<Response> {
        match name {
            "run" => self.run().await,
            "toggle" => self.toggle().await,
            other => Err(self.unimplemented(other)),
        }
    }

    async fn index(&mut self) -> Result<Response> {
        let db = self.ctx.db();
        let agents = Agent::query(db).order_asc("name").all().await?;
        let all_events: Vec<Event> = Event::query(db).order_desc("created_at").all().await?;
        let mut event_counts: HashMap<i64, i64> = HashMap::new();
        let mut last_events: HashMap<i64, Event> = HashMap::new();
        for event in all_events {
            *event_counts.entry(event.agent_id).or_default() += 1;
            last_events.entry(event.agent_id).or_insert(event);
        }
        let mut rows = Vec::with_capacity(agents.len());
        for agent in &agents {
            let id = agent.id.unwrap_or_default();
            let event_count = event_counts.get(&id).copied().unwrap_or(0);
            let last_event = last_events.get(&id);
            let schedule = agent
                .schedule_enum()
                .map(|schedule| schedule.label())
                .unwrap_or("Invalid");
            rows.push(json!({
                "id": id,
                "name": agent.name,
                "kind": agent.display_kind(),
                "schedule": schedule,
                "status": agent.status(),
                "last_run_ago": agent.last_run_at.as_deref().map(iron::time::time_ago_in_words),
                "last_error": agent.last_error,
                "last_event_preview": last_event.map(Event::preview),
                "event_count": event_count,
                "is_disabled": agent.is_disabled,
            }));
        }
        self.ctx.assign("agents", json!(rows));
        self.ctx.assign("agent_count", json!(agents.len()));
        self.ctx.render()
    }

    async fn show(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let agent = Agent::find(self.ctx.db(), id).await?;
        let events: Vec<Event> = Event::query(self.ctx.db())
            .where_eq("agent_id", id)
            .order_desc("created_at")
            .limit(20)
            .all()
            .await?;
        let logs: Vec<AgentLog> = AgentLog::query(self.ctx.db())
            .where_eq("agent_id", id)
            .order_desc("created_at")
            .limit(20)
            .all()
            .await?;
        let schedule_label = agent
            .schedule_enum()
            .map(|schedule| schedule.label())
            .unwrap_or("Invalid schedule");
        let last_run_label = agent
            .last_run_at
            .as_deref()
            .map(iron::time::time_ago_in_words)
            .unwrap_or_else(|| "never".into());
        let next_run_label = agent
            .next_run_at
            .as_deref()
            .map(display_timestamp)
            .unwrap_or_else(|| "—".into());
        self.ctx.assign_json("agent", &agent)?;
        self.ctx.assign("status", json!(agent.status()));
        self.ctx.assign("schedule_label", json!(schedule_label));
        self.ctx.assign("last_run_label", json!(last_run_label));
        self.ctx.assign("next_run_label", json!(next_run_label));
        self.ctx.assign(
            "options_pretty",
            json!(serde_json::to_string_pretty(&agent.options).unwrap_or_else(|_| "{}".into())),
        );
        self.ctx.assign(
            "events",
            json!(events
                .iter()
                .map(|event| json!({
                    "id": event.id,
                    "preview": event.preview(),
                    "created_ago": iron::time::time_ago_in_words(&event.created_at),
                }))
                .collect::<Vec<_>>()),
        );
        self.ctx.assign(
            "logs",
            json!(logs
                .iter()
                .map(|log| json!({
                    "id": log.id,
                    "level": log.level,
                    "message": log.message,
                    "created_ago": iron::time::time_ago_in_words(&log.created_at),
                }))
                .collect::<Vec<_>>()),
        );
        self.ctx.render()
    }

    async fn new_form(&mut self) -> Result<Response> {
        self.assign_form(
            Agent {
                schedule: "hourly".into(),
                keep_events: 100,
                options: json!({
                    "kind": "website",
                    "url": "https://example.com/",
                    "selectors": {"item": "article", "title": "h2"}
                }),
                ..Agent::default()
            },
            json!({}),
        );
        self.ctx.render()
    }

    async fn create(&mut self) -> Result<Response> {
        let user = match crate::auth::current_user(&self.ctx).await? {
            Some(user) => user,
            None => return Err(Error::unauthorized("Please sign in to continue.")),
        };
        let mut agent = Agent {
            user_id: user.id.unwrap_or_default(),
            options: Value::Null,
            schedule: "never".into(),
            keep_events: 100,
            ..Agent::default()
        };
        if let Some(response) = self.fill_from_form(&mut agent)? {
            return Ok(response);
        }
        agent.save(self.ctx.db()).await?;
        let id = agent.id.unwrap_or_default();
        self.ctx
            .flash_mut()
            .notice("Agent was successfully created.");
        Ok(self.ctx.redirect_to(format!("/agents/{id}")))
    }

    async fn edit(&mut self) -> Result<Response> {
        let agent = Agent::find(self.ctx.db(), self.ctx.id()?).await?;
        self.assign_form(agent, json!({}));
        self.ctx.render()
    }

    async fn update(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let mut agent = Agent::find(self.ctx.db(), id).await?;
        if let Some(response) = self.fill_from_form(&mut agent)? {
            return Ok(response);
        }
        agent.save(self.ctx.db()).await?;
        self.ctx
            .flash_mut()
            .notice("Agent was successfully updated.");
        Ok(self.ctx.redirect_to(format!("/agents/{id}")))
    }

    async fn destroy(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let db = self.ctx.db();
        Event::query(db)
            .where_eq("agent_id", id)
            .delete_all()
            .await?;
        AgentLog::query(db)
            .where_eq("agent_id", id)
            .delete_all()
            .await?;
        AgentMemory::query(db)
            .where_eq("agent_id", id)
            .delete_all()
            .await?;
        AgentClaim::query(db)
            .where_eq("agent_id", id)
            .delete_all()
            .await?;
        Run::query(db).where_eq("agent_id", id).delete_all().await?;
        ScenarioAgent::query(db)
            .where_eq("agent_id", id)
            .delete_all()
            .await?;
        for link in Link::query(db).where_eq("source_id", id).all().await? {
            let mut link = link;
            link.destroy(db).await?;
        }
        for link in Link::query(db).where_eq("receiver_id", id).all().await? {
            let mut link = link;
            link.destroy(db).await?;
        }
        let mut agent = Agent::find(db, id).await?;
        agent.destroy(db).await?;
        self.ctx.flash_mut().notice("Agent was deleted.");
        Ok(self.ctx.redirect_to("/agents"))
    }
}

impl AgentsController {
    async fn run(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let agent = Agent::find(self.ctx.db(), id).await?;
        if agent.options().is_err() {
            self.ctx
                .flash_mut()
                .alert("Fix this agent's options before running it.");
            return Ok(self.ctx.redirect_to(format!("/agents/{id}")));
        }
        let queue = crate::runtime::queue()?;
        crate::jobs::enqueue_run(&queue, id)?;
        self.ctx
            .flash_mut()
            .notice("Agent run was queued on the agents queue.");
        Ok(self.ctx.redirect_to(format!("/agents/{id}")))
    }

    async fn toggle(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let mut agent = Agent::find(self.ctx.db(), id).await?;
        agent.is_disabled = !agent.is_disabled;
        agent.next_run_at = agent.next_run(&iron::time::now_rfc3339())?;
        agent.save(self.ctx.db()).await?;
        self.ctx.flash_mut().notice(if agent.is_disabled {
            "Agent was disabled."
        } else {
            "Agent was enabled."
        });
        Ok(self.ctx.redirect_to(format!("/agents/{id}")))
    }

    fn assign_form(&mut self, agent: Agent, errors: Value) {
        let options = serde_json::to_string_pretty(&agent.options).unwrap_or_else(|_| {
            "{\"kind\":\"website\",\"url\":\"https://example.com/\",\"selectors\":{}}".into()
        });
        self.ctx.assign_json("agent", &agent).ok();
        self.ctx.assign("options_json", json!(options));
        self.ctx.assign("errors", errors);
        self.ctx.assign(
            "schedule_options",
            json!([
                ["never", "Never"],
                ["every_5m", "Every 5 minutes"],
                ["hourly", "Hourly"],
                ["daily", "Daily"]
            ]),
        );
    }

    /// Read the form into `agent`; on failure assign the re-render and return
    /// the response the caller should return immediately.
    fn fill_from_form(&mut self, agent: &mut Agent) -> Result<Option<Response>> {
        let fields = match self.ctx.permit(
            "agent",
            &[
                "name",
                "kind",
                "options",
                "schedule",
                "keep_events",
                "is_disabled",
            ],
        ) {
            Ok(fields) => fields,
            Err(error) => {
                self.assign_form(agent.clone(), json!({"base": [error.message()]}));
                self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
                return Ok(Some(self.ctx.render_template("agents/new")?));
            }
        };
        let mut errors = Map::new();
        let name = fields.string("name").trim().to_string();
        let selected_kind = fields.string("kind").trim().to_string();
        let raw_options = fields.string("options");
        let raw_schedule = fields.string("schedule");
        let keep = fields.string("keep_events").trim().to_string();

        if name.is_empty() {
            errors.insert("name".into(), json!(["can't be blank"]));
        }
        let options = match serde_json::from_str::<Value>(&raw_options)
            .map_err(|error| format!("options is not valid JSON: {error}"))
            .and_then(|value| {
                AgentOptions::parse(&value).map_err(|error| error.message().to_string())
            })
            .and_then(|options| {
                options
                    .validate()
                    .map(|_| options)
                    .map_err(|error| error.message().to_string())
            }) {
            Ok(options) => Some(options),
            Err(message) => {
                errors.insert("options".into(), json!([message]));
                None
            }
        };
        if Schedule::parse(&raw_schedule).is_err() {
            errors.insert("schedule".into(), json!(["is not a supported schedule"]));
        }
        let keep_events = keep.parse::<i64>().unwrap_or(-1);
        if keep_events < 0 {
            errors.insert("keep_events".into(), json!(["must be a positive number"]));
        }

        agent.name = name;
        agent.schedule = raw_schedule;
        if keep_events >= 0 {
            agent.keep_events = keep_events;
        }
        agent.is_disabled = fields.bool("is_disabled");
        if let Some(options) = &options {
            if !selected_kind.is_empty() && selected_kind != options.kind() {
                errors.insert(
                    "kind".into(),
                    json!(["the type and the options kind must match"]),
                );
            }
            agent.kind = options.kind().to_string();
            agent.options = serde_json::to_value(options).unwrap_or(Value::Null);
        }
        agent.next_run_at = if errors.is_empty() {
            agent.next_run(&iron::time::now_rfc3339())?
        } else {
            None
        };

        if !errors.is_empty() {
            self.assign_form(agent.clone(), Value::Object(errors));
            self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
            let template = if agent.id.is_some() {
                "agents/edit"
            } else {
                "agents/new"
            };
            return Ok(Some(self.ctx.render_template(template)?));
        }
        Ok(None)
    }
}

fn display_timestamp(value: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(value)
        .map(|time| time.format("%Y-%m-%d %H:%M UTC").to_string())
        .unwrap_or_else(|_| value.to_string())
}
