//! Moderator queue for flagged stories and comments.

use iron::prelude::*;
use iron::time::time_ago_in_words;
use serde_json::json;

use crate::models::{Comment, Flag, Story, User};
use crate::{auth, policy};

pub struct ModerationsController {
    ctx: Context,
}

#[async_trait]
impl Controller for ModerationsController {
    iron::controller_context!();

    fn filters(&self) -> Vec<Filter> {
        vec![Filter::new("require_login")]
    }

    async fn run_filter(&mut self, name: &str) -> Result<()> {
        match name {
            "require_login" => auth::require_user(&mut self.ctx).await.map(|_| ()),
            _ => Ok(()),
        }
    }

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        auth::rescue(&mut self.ctx, error.clone()).ok().flatten()
    }

    async fn index(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        policy::require_moderator(&user)?;
        let db = self.ctx.db().clone();
        let flags: Vec<Flag> = Flag::query(&db)
            .order_desc("created_at")
            .order_desc("id")
            .all()
            .await?;
        let mut rows = Vec::new();
        for flag in &flags {
            let flagged_by = User::find(&db, flag.user_id)
                .await
                .map(|row| row.username)
                .unwrap_or_else(|_| "unknown".into());
            let reason = flag
                .reason
                .clone()
                .filter(|text| !text.trim().is_empty())
                .unwrap_or_else(|| "No reason given".into());
            if let Some(story_id) = flag.story_id {
                let Ok(story) = Story::find(&db, story_id).await else {
                    continue;
                };
                if story.is_moderated {
                    continue;
                }
                let author = User::find(&db, story.user_id)
                    .await
                    .map(|row| row.username)
                    .unwrap_or_else(|_| "unknown".into());
                rows.push(json!({
                    "flag_id": flag.id,
                    "kind": "story",
                    "title": story.title,
                    "body": story.description.clone().unwrap_or_default(),
                    "author": author,
                    "path": story.path(),
                    "reason": reason,
                    "flagged_by": flagged_by,
                    "created_ago": time_ago_in_words(&flag.created_at),
                }));
            } else if let Some(comment_id) = flag.comment_id {
                let Ok(comment) = Comment::find(&db, comment_id).await else {
                    continue;
                };
                if !comment.is_visible() {
                    continue;
                }
                let Ok(story) = Story::find(&db, comment.story_id).await else {
                    continue;
                };
                let author = User::find(&db, comment.user_id)
                    .await
                    .map(|row| row.username)
                    .unwrap_or_else(|_| "unknown".into());
                rows.push(json!({
                    "flag_id": flag.id,
                    "kind": "comment",
                    "title": format!("Comment on {}", story.title),
                    "body": comment.display_body(),
                    "author": author,
                    "path": story.path(),
                    "reason": reason,
                    "flagged_by": flagged_by,
                    "created_ago": time_ago_in_words(&flag.created_at),
                }));
            }
        }
        self.ctx.assign("flags", json!(rows));
        self.ctx.render_template("moderator/moderations/index")
    }

    async fn update(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        policy::require_moderator(&user)?;
        let id = self.ctx.id()?;
        let decision = self.ctx.params.string("decision").trim().to_lowercase();
        if decision != "approve" && decision != "remove" {
            self.ctx
                .flash_mut()
                .alert("Choose approve or remove for this flag.");
            return Ok(self.ctx.redirect_to("/moderator/moderations"));
        }
        let db = self.ctx.db().clone();
        let flag = Flag::find(&db, id).await?;
        let now = iron::time::now_rfc3339();
        if let Some(story_id) = flag.story_id {
            if decision == "remove" {
                let mut story = Story::find(&db, story_id).await?;
                story.is_moderated = true;
                story.is_expired = true;
                story.touch(&now);
                story.save(&db).await?;
            }
            Flag::query(&db)
                .where_eq("story_id", story_id)
                .delete_all()
                .await?;
            let comment_ids: Vec<i64> = Comment::query(&db)
                .where_eq("story_id", story_id)
                .all()
                .await?
                .into_iter()
                .filter_map(|comment| comment.id)
                .collect();
            if !comment_ids.is_empty() {
                Flag::query(&db)
                    .where_in("comment_id", comment_ids)
                    .delete_all()
                    .await?;
            }
        } else if let Some(comment_id) = flag.comment_id {
            if decision == "remove" {
                let mut comment = Comment::find(&db, comment_id).await?;
                comment.is_moderated = true;
                comment.is_deleted = true;
                comment.updated_at = now;
                comment.save(&db).await?;
            }
            Flag::query(&db)
                .where_eq("comment_id", comment_id)
                .delete_all()
                .await?;
        } else {
            let mut flag = flag;
            flag.destroy(&db).await?;
        }
        self.ctx.flash_mut().notice(if decision == "remove" {
            "Content removed and flags cleared."
        } else {
            "Flag approved and cleared."
        });
        Ok(self.ctx.redirect_to("/moderator/moderations"))
    }
}
