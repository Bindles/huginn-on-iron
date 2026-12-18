//! Tag directory and tagged story lists.

use std::collections::HashMap;

use iron::prelude::*;
use serde_json::json;

use crate::models::{Story, Tag, Tagging};
use crate::{auth, presenter};

pub struct TagsController {
    ctx: Context,
}

#[async_trait]
impl Controller for TagsController {
    iron::controller_context!();

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        auth::rescue(&mut self.ctx, error.clone()).ok().flatten()
    }

    async fn index(&mut self) -> Result<Response> {
        let _ = auth::load_user(&mut self.ctx).await?;
        let db = self.ctx.db();
        let tags = Tag::query(db).order_asc("name").all().await?;
        let visible_ids: std::collections::HashSet<i64> = Story::query(db)
            .where_eq("is_moderated", false)
            .all()
            .await?
            .into_iter()
            .filter_map(|story| story.id)
            .collect();
        let mut counts: HashMap<i64, u64> = HashMap::new();
        for tagging in Tagging::query(db).all().await? {
            if visible_ids.contains(&tagging.story_id) {
                *counts.entry(tagging.tag_id).or_default() += 1;
            }
        }
        let rows: Vec<_> = tags
            .iter()
            .map(|tag| {
                let id = tag.id.unwrap_or_default();
                json!({
                    "id": id,
                    "name": tag.name,
                    "description": tag.description,
                    "story_count": counts.get(&id).copied().unwrap_or(0),
                    "path": format!("/tags/{id}"),
                    "stories_path": format!("/stories?tag={}", tag.name),
                })
            })
            .collect();
        self.ctx.assign("tags", json!(rows));
        self.ctx.assign("tag_count", json!(tags.len()));
        self.ctx.render_template("tags/index")
    }

    async fn show(&mut self) -> Result<Response> {
        let db = self.ctx.db().clone();
        let viewer = auth::load_user(&mut self.ctx).await?;
        let id = self.ctx.id()?;
        let tag = Tag::find(&db, id).await?;
        let page = presenter::page_param(&self.ctx.params);
        let story_ids: Vec<i64> = Tagging::query(&db)
            .where_eq("tag_id", id)
            .all()
            .await?
            .into_iter()
            .map(|tagging| tagging.story_id)
            .collect();
        let (total, stories) = if story_ids.is_empty() {
            (0_u64, Vec::new())
        } else {
            Story::query(&db)
                .where_in("id", story_ids)
                .where_eq("is_moderated", false)
                .order_desc("created_at")
                .order_desc("id")
                .page(page, presenter::PER_PAGE as u32)
                .count_and_all()
                .await?
        };
        let rows = presenter::story_rows(&db, &stories, viewer.as_ref()).await?;
        let base = format!("/tags/{id}");
        let total_pages = (total as usize).div_ceil(presenter::PER_PAGE).max(1) as u32;
        self.ctx.assign(
            "tag",
            json!({
                "id": id,
                "name": tag.name,
                "description": tag.description,
            }),
        );
        self.ctx.assign("stories", json!(rows));
        self.ctx.assign("story_count", json!(total));
        self.ctx.assign("page", json!(page));
        self.ctx.assign("total_pages", json!(total_pages));
        self.ctx.assign(
            "prev_url",
            json!(if page > 1 {
                Some(presenter::pager_url(&base, &[], page - 1))
            } else {
                None
            }),
        );
        self.ctx.assign(
            "next_url",
            json!(if total as usize > page as usize * presenter::PER_PAGE {
                Some(presenter::pager_url(&base, &[], page + 1))
            } else {
                None
            }),
        );
        self.ctx.render_template("tags/show")
    }
}
