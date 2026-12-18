//! Links pass an event from one agent to another.

use std::collections::HashMap;

use iron::prelude::*;
use serde_json::{json, Map, Value};

use crate::models::{Agent, Link};

pub struct LinksController {
    ctx: Context,
}

#[async_trait]
impl Controller for LinksController {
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
        let links = Link::query(db).order_asc("id").all().await?;
        let agents = Agent::query(db).order_asc("name").all().await?;
        let names: HashMap<i64, String> = agents
            .iter()
            .filter_map(|agent| agent.id.map(|id| (id, agent.name.clone())))
            .collect();

        let rows: Vec<Value> = links
            .iter()
            .map(|link| {
                json!({
                    "id": link.id,
                    "source_id": link.source_id,
                    "source_name": names.get(&link.source_id).cloned().unwrap_or_else(|| "Unknown agent".into()),
                    "receiver_id": link.receiver_id,
                    "receiver_name": names.get(&link.receiver_id).cloned().unwrap_or_else(|| "Unknown agent".into()),
                })
            })
            .collect();
        self.ctx.assign("links", json!(rows));
        self.ctx.assign("agent_count", json!(agents.len()));
        self.ctx.render()
    }

    async fn show(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let link = Link::find(self.ctx.db(), id).await?;
        let source = Agent::find(self.ctx.db(), link.source_id).await?;
        let receiver = Agent::find(self.ctx.db(), link.receiver_id).await?;
        self.ctx.assign_json("link", &link)?;
        self.ctx.assign(
            "source",
            json!({"id": source.id, "name": source.name, "kind": source.kind}),
        );
        self.ctx.assign(
            "receiver",
            json!({"id": receiver.id, "name": receiver.name, "kind": receiver.kind}),
        );
        self.ctx.render()
    }

    async fn new_form(&mut self) -> Result<Response> {
        self.assign_form(Link::default(), Map::new()).await?;
        self.ctx.render()
    }

    async fn create(&mut self) -> Result<Response> {
        let fields = self.ctx.permit("link", &["source_id", "receiver_id"])?;
        let source_id = parse_id(&fields.string("source_id"));
        let receiver_id = parse_id(&fields.string("receiver_id"));
        let mut link = Link {
            source_id: source_id.unwrap_or_default(),
            receiver_id: receiver_id.unwrap_or_default(),
            ..Link::default()
        };

        let mut errors = Map::new();
        if source_id.is_none() {
            errors.insert("source_id".into(), json!(["must be an agent"]));
        }
        if receiver_id.is_none() {
            errors.insert("receiver_id".into(), json!(["must be an agent"]));
        }
        if let (Some(source), Some(receiver)) = (source_id, receiver_id) {
            if source == receiver {
                errors.insert(
                    "receiver_id".into(),
                    json!(["cannot be the same agent as the source"]),
                );
            } else if Agent::find(self.ctx.db(), source).await.is_err()
                || Agent::find(self.ctx.db(), receiver).await.is_err()
            {
                errors.insert("base".into(), json!(["both agents must exist"]));
            } else if Link::query(self.ctx.db())
                .where_eq("source_id", source)
                .where_eq("receiver_id", receiver)
                .count()
                .await?
                > 0
            {
                errors.insert("base".into(), json!(["this link already exists"]));
            }
        }
        if !errors.is_empty() {
            self.assign_form(link, errors).await?;
            self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
            return self.ctx.render_template("links/new");
        }

        link.save(self.ctx.db()).await?;
        self.ctx.flash_mut().notice("Link was created.");
        Ok(self.ctx.redirect_to("/links"))
    }

    async fn edit(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let link = Link::find(self.ctx.db(), id).await?;
        self.assign_form(link, Map::new()).await?;
        self.ctx.render()
    }

    async fn update(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let mut link = Link::find(self.ctx.db(), id).await?;
        let fields = self.ctx.permit("link", &["source_id", "receiver_id"])?;
        let source_id = parse_id(&fields.string("source_id"));
        let receiver_id = parse_id(&fields.string("receiver_id"));
        link.source_id = source_id.unwrap_or_default();
        link.receiver_id = receiver_id.unwrap_or_default();

        let mut errors = Map::new();
        if source_id.is_none() {
            errors.insert("source_id".into(), json!(["must be an agent"]));
        }
        if receiver_id.is_none() {
            errors.insert("receiver_id".into(), json!(["must be an agent"]));
        }
        if let (Some(source), Some(receiver)) = (source_id, receiver_id) {
            if source == receiver {
                errors.insert(
                    "receiver_id".into(),
                    json!(["cannot be the same agent as the source"]),
                );
            } else if Agent::find(self.ctx.db(), source).await.is_err()
                || Agent::find(self.ctx.db(), receiver).await.is_err()
            {
                errors.insert("base".into(), json!(["both agents must exist"]));
            } else if Link::query(self.ctx.db())
                .where_eq("source_id", source)
                .where_eq("receiver_id", receiver)
                .where_not("id", id)
                .count()
                .await?
                > 0
            {
                errors.insert("base".into(), json!(["this link already exists"]));
            }
        }
        if !errors.is_empty() {
            self.assign_form(link, errors).await?;
            self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
            return self.ctx.render_template("links/edit");
        }

        link.save(self.ctx.db()).await?;
        self.ctx.flash_mut().notice("Link was updated.");
        Ok(self.ctx.redirect_to("/links"))
    }

    async fn destroy(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let mut link = Link::find(self.ctx.db(), id).await?;
        link.destroy(self.ctx.db()).await?;
        self.ctx.flash_mut().notice("Link was deleted.");
        Ok(self.ctx.redirect_to("/links"))
    }
}

impl LinksController {
    async fn assign_form(&mut self, link: Link, errors: Map<String, Value>) -> Result<()> {
        let agents = Agent::query(self.ctx.db()).order_asc("name").all().await?;
        self.ctx.assign_json("link", &link)?;
        self.ctx.assign("errors", Value::Object(errors));
        self.ctx.assign(
            "agents",
            json!(agents
                .iter()
                .map(|agent| json!({"id": agent.id, "name": agent.name, "kind": agent.kind}))
                .collect::<Vec<_>>()),
        );
        Ok(())
    }
}

fn parse_id(value: &str) -> Option<i64> {
    value.trim().parse::<i64>().ok().filter(|id| *id > 0)
}
