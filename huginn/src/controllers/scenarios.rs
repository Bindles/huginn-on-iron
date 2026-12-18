//! Scenarios group agents and run every member through the same job path.

use std::collections::{BTreeSet, HashMap, HashSet};

use iron::prelude::*;
use serde_json::{json, Map, Value};

use crate::models::{Agent, Scenario, ScenarioAgent};

pub struct ScenariosController {
    ctx: Context,
}

#[async_trait]
impl Controller for ScenariosController {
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
            other => Err(self.unimplemented(other)),
        }
    }

    async fn index(&mut self) -> Result<Response> {
        let db = self.ctx.db();
        let scenarios = Scenario::query(db).order_asc("name").all().await?;
        let mut counts: HashMap<i64, usize> = HashMap::new();
        for member in ScenarioAgent::query(db).all().await? {
            *counts.entry(member.scenario_id).or_default() += 1;
        }
        let mut rows = Vec::with_capacity(scenarios.len());
        for scenario in &scenarios {
            let count = scenario
                .id
                .and_then(|id| counts.get(&id).copied())
                .unwrap_or(0);
            rows.push(json!({
                "id": scenario.id,
                "name": scenario.name,
                "description": scenario.description,
                "is_public": scenario.is_public,
                "agent_count": count,
            }));
        }
        self.ctx.assign("scenarios", json!(rows));
        self.ctx.assign("scenario_count", json!(scenarios.len()));
        self.ctx.render()
    }

    async fn show(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let scenario = Scenario::find(self.ctx.db(), id).await?;
        let agents: Vec<Agent> = self
            .ctx
            .db()
            .has_many_through::<ScenarioAgent, Agent>("scenario_id", id, "agent_id")
            .await?;
        self.ctx.assign_json("scenario", &scenario)?;
        self.ctx.assign(
            "agents",
            json!(agents
                .iter()
                .map(|agent| json!({"id": agent.id, "name": agent.name, "kind": agent.kind}))
                .collect::<Vec<_>>()),
        );
        self.ctx.render()
    }

    async fn new_form(&mut self) -> Result<Response> {
        self.assign_form(Scenario::default(), &[], Map::new())
            .await?;
        self.ctx.render()
    }

    async fn create(&mut self) -> Result<Response> {
        let fields = self.ctx.permit(
            "scenario",
            &["name", "description", "is_public", "agent_ids"],
        )?;
        let raw_ids = fields.strings("agent_ids");
        let mut scenario = Scenario {
            name: fields.string("name").trim().to_string(),
            description: optional(&fields.string("description")),
            is_public: fields.bool("is_public"),
            ..Scenario::default()
        };
        let mut errors = Map::new();
        for message in scenario.validate().full_messages() {
            errors.insert("base".into(), json!([message]));
        }
        let ids = match parse_ids(&raw_ids) {
            Ok(ids) => ids,
            Err(message) => {
                errors.insert("agent_ids".into(), json!([message]));
                Vec::new()
            }
        };
        if let Some(message) = self.check_agents(&ids).await? {
            errors.insert("agent_ids".into(), json!([message]));
        }
        if !errors.is_empty() {
            self.assign_form(scenario, &ids, errors).await?;
            self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
            return self.ctx.render_template("scenarios/new");
        }

        scenario.save(self.ctx.db()).await?;
        let id = scenario.id.unwrap_or_default();
        self.sync_agents(id, &ids).await?;
        self.ctx.flash_mut().notice("Scenario was created.");
        Ok(self.ctx.redirect_to(format!("/scenarios/{id}")))
    }

    async fn edit(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let scenario = Scenario::find(self.ctx.db(), id).await?;
        let members: Vec<ScenarioAgent> = ScenarioAgent::query(self.ctx.db())
            .where_eq("scenario_id", id)
            .order_asc("agent_id")
            .all()
            .await?;
        let ids = members
            .iter()
            .map(|member| member.agent_id)
            .collect::<Vec<_>>();
        self.assign_form(scenario, &ids, Map::new()).await?;
        self.ctx.render()
    }

    async fn update(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let mut scenario = Scenario::find(self.ctx.db(), id).await?;
        let fields = self.ctx.permit(
            "scenario",
            &["name", "description", "is_public", "agent_ids"],
        )?;
        let raw_ids = fields.strings("agent_ids");
        scenario.name = fields.string("name").trim().to_string();
        scenario.description = optional(&fields.string("description"));
        scenario.is_public = fields.bool("is_public");

        let mut errors = Map::new();
        for message in scenario.validate().full_messages() {
            errors.insert("base".into(), json!([message]));
        }
        let ids = match parse_ids(&raw_ids) {
            Ok(ids) => ids,
            Err(message) => {
                errors.insert("agent_ids".into(), json!([message]));
                Vec::new()
            }
        };
        if let Some(message) = self.check_agents(&ids).await? {
            errors.insert("agent_ids".into(), json!([message]));
        }
        if !errors.is_empty() {
            self.assign_form(scenario, &ids, errors).await?;
            self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
            return self.ctx.render_template("scenarios/edit");
        }

        scenario.save(self.ctx.db()).await?;
        self.sync_agents(id, &ids).await?;
        self.ctx.flash_mut().notice("Scenario was updated.");
        Ok(self.ctx.redirect_to(format!("/scenarios/{id}")))
    }

    async fn destroy(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        ScenarioAgent::query(self.ctx.db())
            .where_eq("scenario_id", id)
            .delete_all()
            .await?;
        let mut scenario = Scenario::find(self.ctx.db(), id).await?;
        scenario.destroy(self.ctx.db()).await?;
        self.ctx.flash_mut().notice("Scenario was deleted.");
        Ok(self.ctx.redirect_to("/scenarios"))
    }
}

impl ScenariosController {
    async fn run(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let agents: Vec<Agent> = self
            .ctx
            .db()
            .has_many_through::<ScenarioAgent, Agent>("scenario_id", id, "agent_id")
            .await?;
        if agents.is_empty() {
            self.ctx
                .flash_mut()
                .alert("This scenario has no agents to run.");
            return Ok(self.ctx.redirect_to(format!("/scenarios/{id}")));
        }
        let queue = crate::runtime::queue()?;
        for agent in &agents {
            crate::jobs::enqueue_run(&queue, agent.id.unwrap_or_default())?;
        }
        self.ctx
            .flash_mut()
            .notice(format!("Queued {} agent(s).", agents.len()));
        Ok(self.ctx.redirect_to(format!("/scenarios/{id}")))
    }

    async fn assign_form(
        &mut self,
        scenario: Scenario,
        ids: &[i64],
        errors: Map<String, Value>,
    ) -> Result<()> {
        let agents = Agent::query(self.ctx.db()).order_asc("name").all().await?;
        self.ctx.assign_json("scenario", &scenario)?;
        self.ctx.assign("errors", Value::Object(errors));
        self.ctx.assign(
            "agents",
            json!(agents
                .iter()
                .map(|agent| json!({
                    "id": agent.id,
                    "name": agent.name,
                    "kind": agent.kind,
                    "selected": agent.id.map(|id| ids.contains(&id)).unwrap_or(false),
                }))
                .collect::<Vec<_>>()),
        );
        Ok(())
    }

    async fn check_agents(&self, ids: &[i64]) -> Result<Option<String>> {
        if ids.is_empty() {
            return Ok(None);
        }
        let existing: HashSet<i64> = Agent::query(self.ctx.db())
            .where_in("id", ids.to_vec())
            .pluck("id")
            .await?
            .into_iter()
            .filter_map(|value| value.as_i64())
            .collect();
        for id in ids {
            if !existing.contains(id) {
                return Ok(Some(format!("agent {id} does not exist")));
            }
        }
        Ok(None)
    }

    async fn sync_agents(&self, scenario_id: i64, ids: &[i64]) -> Result<()> {
        ScenarioAgent::query(self.ctx.db())
            .where_eq("scenario_id", scenario_id)
            .delete_all()
            .await?;
        for agent_id in ids {
            ScenarioAgent {
                scenario_id,
                agent_id: *agent_id,
                ..ScenarioAgent::default()
            }
            .save(self.ctx.db())
            .await?;
        }
        Ok(())
    }
}

fn optional(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

/// Accept repeated checkbox values and the older comma-separated value.
fn parse_ids(raw: &[String]) -> std::result::Result<Vec<i64>, String> {
    let mut ids = BTreeSet::new();
    for value in raw {
        for part in value.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let id = part
                .parse::<i64>()
                .map_err(|_| format!("`{part}` is not an agent id"))?;
            if id <= 0 {
                return Err(format!("`{part}` is not an agent id"));
            }
            ids.insert(id);
        }
    }
    Ok(ids.into_iter().collect())
}
