//! The agent log, filterable by agent.

use std::collections::HashMap;

use iron::prelude::*;
use iron::time::time_ago_in_words;
use serde_json::{json, Value};

use crate::models::{Agent, AgentLog};

pub struct AgentLogsController {
    ctx: Context,
}

#[async_trait]
impl Controller for AgentLogsController {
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

    async fn index(&mut self) -> Result<Response> {
        let db = self.ctx.db();
        let filter = self.ctx.params.i64("agent_id").ok();
        let agents = Agent::query(db).order_asc("name").all().await?;

        let mut query = AgentLog::query(db);
        if let Some(agent_id) = filter {
            query = query.where_eq("agent_id", agent_id);
        }
        let logs = query
            .order_desc("created_at")
            .order_desc("id")
            .limit(50)
            .all()
            .await?;

        let names: HashMap<i64, String> = agents
            .iter()
            .filter_map(|agent| agent.id.map(|id| (id, agent.name.clone())))
            .collect();
        let rows: Vec<Value> = logs
            .iter()
            .map(|log| {
                json!({
                    "id": log.id,
                    "agent_id": log.agent_id,
                    "agent_name": names.get(&log.agent_id).cloned().unwrap_or_else(|| "Unknown agent".into()),
                    "level": log.level,
                    "message": log.message,
                    "created_ago": time_ago_in_words(&log.created_at),
                })
            })
            .collect();

        self.ctx.assign("logs", json!(rows));
        self.ctx.assign(
            "agents",
            json!(agents
                .iter()
                .map(|agent| json!({"id": agent.id, "name": agent.name}))
                .collect::<Vec<_>>()),
        );
        self.ctx.assign("filter_agent_id", json!(filter));
        self.ctx.render()
    }
}
