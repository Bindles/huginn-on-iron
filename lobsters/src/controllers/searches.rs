//! Title search across visible stories.

use iron::prelude::*;
use serde_json::json;

use crate::models::Story;
use crate::{auth, presenter};

pub struct SearchesController {
    ctx: Context,
}

#[async_trait]
impl Controller for SearchesController {
    iron::controller_context!();

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        auth::rescue(&mut self.ctx, error.clone()).ok().flatten()
    }

    async fn index(&mut self) -> Result<Response> {
        let db = self.ctx.db().clone();
        let viewer = auth::load_user(&mut self.ctx).await?;
        let query = self.ctx.params.string("q").trim().to_string();
        let page = presenter::page_param(&self.ctx.params);
        let matched: Vec<Story> = if query.is_empty() {
            Vec::new()
        } else {
            let needle = query.to_lowercase();
            let stories: Vec<Story> = Story::query(&db)
                .where_eq("is_moderated", false)
                .order_desc("created_at")
                .order_desc("id")
                .all()
                .await?;
            stories
                .into_iter()
                .filter(|story| story.title.to_lowercase().contains(&needle))
                .collect()
        };
        let total = matched.len();
        let start = (page as usize - 1).saturating_mul(presenter::PER_PAGE);
        let page_stories: Vec<Story> = matched
            .into_iter()
            .skip(start)
            .take(presenter::PER_PAGE)
            .collect();
        let rows = presenter::story_rows(&db, &page_stories, viewer.as_ref()).await?;
        let extra = vec![("q".to_string(), query.clone())];
        let total_pages = total.div_ceil(presenter::PER_PAGE).max(1) as u32;
        self.ctx.assign("query", json!(query));
        self.ctx.assign("stories", json!(rows));
        self.ctx.assign("story_count", json!(total));
        self.ctx.assign("page", json!(page));
        self.ctx.assign("total_pages", json!(total_pages));
        self.ctx.assign(
            "prev_url",
            json!(if page > 1 {
                Some(presenter::pager_url("/search", &extra, page - 1))
            } else {
                None
            }),
        );
        self.ctx.assign(
            "next_url",
            json!(if total > page as usize * presenter::PER_PAGE {
                Some(presenter::pager_url("/search", &extra, page + 1))
            } else {
                None
            }),
        );
        self.ctx.render_template("search/index")
    }
}
