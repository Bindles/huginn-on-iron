//! Event history: the shared, paged view of what agents produced.

use std::collections::HashMap;

use iron::prelude::*;
use iron::time::time_ago_in_words;
use serde_json::{json, Value};

use crate::models::{Agent, Event};

const PER_PAGE: usize = 25;

pub struct EventsController {
    ctx: Context,
}

#[async_trait]
impl Controller for EventsController {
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
        let max_page = i64::from(u32::MAX) / PER_PAGE as i64 + 1;
        let page = self.ctx.params.i64("page").unwrap_or(1).clamp(1, max_page) as u32;
        let filter = self.ctx.params.i64("agent_id").ok();
        let search = self.ctx.params.string("q").trim().to_string();
        let agents = Agent::query(db).order_asc("name").all().await?;

        let mut query = Event::query(db);
        if let Some(agent_id) = filter {
            query = query.where_eq("agent_id", agent_id);
        }
        let query = query.order_desc("created_at").order_desc("id");
        let (total, events): (usize, Vec<Event>) = if search.is_empty() {
            let (total, events) = query.page(page, PER_PAGE as u32).count_and_all().await?;
            (total as usize, events)
        } else {
            // A JSON column is an object on the in-memory adapter, so SQL
            // `LIKE` would compare it as a non-string and find nothing. Search
            // the whole serialised payload in Rust, then paginate the matches.
            let mut matched = query.all().await?;
            let needle = search.to_lowercase();
            matched.retain(|event| {
                serde_json::to_string(&event.payload)
                    .unwrap_or_default()
                    .to_lowercase()
                    .contains(&needle)
            });
            let total = matched.len();
            let start = (page as usize - 1).saturating_mul(PER_PAGE);
            let events = matched.into_iter().skip(start).take(PER_PAGE).collect();
            (total, events)
        };
        let has_filters = filter.is_some() || !search.is_empty();

        let names: HashMap<i64, String> = agents
            .iter()
            .filter_map(|agent| agent.id.map(|id| (id, agent.name.clone())))
            .collect();
        let rows: Vec<Value> = events
            .iter()
            .map(|event| {
                json!({
                    "id": event.id,
                    "agent_id": event.agent_id,
                    "agent_name": names.get(&event.agent_id).cloned().unwrap_or_else(|| "Unknown agent".into()),
                    "preview": event.preview(),
                    "created_ago": time_ago_in_words(&event.created_at),
                })
            })
            .collect();

        self.ctx.assign("events", json!(rows));
        self.ctx.assign(
            "agents",
            json!(agents
                .iter()
                .map(|agent| json!({"id": agent.id, "name": agent.name}))
                .collect::<Vec<_>>()),
        );
        self.ctx.assign("event_count", json!(total));
        self.ctx.assign("filter_agent_id", json!(filter));
        self.ctx.assign("query", json!(search));
        self.ctx.assign("has_filters", json!(has_filters));
        self.ctx.assign("page", json!(page));
        self.ctx.assign(
            "prev_url",
            json!(if page > 1 {
                Some(page_url(page - 1, filter, &search))
            } else {
                None
            }),
        );
        self.ctx.assign(
            "next_url",
            json!(if total > (page as usize).saturating_mul(PER_PAGE) {
                Some(page_url(page + 1, filter, &search))
            } else {
                None
            }),
        );
        self.ctx.render()
    }

    async fn show(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let event = Event::find(self.ctx.db(), id).await?;
        let agent = Agent::find(self.ctx.db(), event.agent_id).await?;
        self.ctx.assign_json("event", &event)?;
        self.ctx
            .assign("created_ago", json!(time_ago_in_words(&event.created_at)));
        self.ctx.assign(
            "agent",
            json!({"id": agent.id, "name": agent.name, "kind": agent.kind}),
        );
        self.ctx
            .assign("payload_pretty", json!(event.pretty_payload()));
        self.ctx.render()
    }

    async fn destroy(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let mut event = Event::find(self.ctx.db(), id).await?;
        event.destroy(self.ctx.db()).await?;
        self.ctx.flash_mut().notice("Event was deleted.");
        Ok(self.ctx.redirect_to("/events"))
    }
}

/// Build a pager link with every value percent-encoded, so a search that
/// contains `&`, `=`, spaces or non-ASCII text survives the next page.
fn page_url(page: u32, agent_id: Option<i64>, query: &str) -> String {
    let mut serializer = url::form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("page", &page.to_string());
    if let Some(agent_id) = agent_id {
        serializer.append_pair("agent_id", &agent_id.to_string());
    }
    if !query.is_empty() {
        serializer.append_pair("q", query);
    }
    format!("/events?{}", serializer.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pager_links_encode_the_search_and_keep_the_filter() {
        let url = page_url(2, Some(3), "a&b=c x");
        assert!(url.starts_with("/events?page=2&agent_id=3&q="));
        assert!(url.contains("a%26b%3Dc+x"), "{url}");
    }
}
