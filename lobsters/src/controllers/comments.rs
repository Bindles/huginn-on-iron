//! Comments: create, edit, soft delete, vote and flag.

use iron::prelude::*;
use serde_json::{json, Map, Value};

use crate::models::{errors_to_value, push_error, Comment, Flag, Story};
use crate::{auth, policy, presenter, voting};

pub struct CommentsController {
    ctx: Context,
}

#[async_trait]
impl Controller for CommentsController {
    iron::controller_context!();

    fn filters(&self) -> Vec<Filter> {
        vec![Filter::new("require_login").except(&["index", "show"])]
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

    async fn action(&mut self, name: &str) -> Result<Response> {
        match name {
            "upvote" => self.upvote().await,
            "unvote" => self.unvote().await,
            "flag" => self.flag().await,
            other => Err(self.unimplemented(other)),
        }
    }

    async fn index(&mut self) -> Result<Response> {
        let story = self.story_from_parent().await?;
        Ok(self.ctx.redirect_to(story.path()))
    }

    async fn new_form(&mut self) -> Result<Response> {
        let story = self.story_from_parent().await?;
        Ok(self.ctx.redirect_to(story.path()))
    }

    async fn show(&mut self) -> Result<Response> {
        let story = self.story_from_parent().await?;
        Ok(self.ctx.redirect_to(story.path()))
    }

    async fn create(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let story_id = self.ctx.params.i64("story_id")?;
        let story = Story::find(&db, story_id).await?;
        if story.is_moderated {
            return Err(Error::not_found("Story not found."));
        }
        let fields = match self.ctx.permit("comment", &["body", "parent_comment_id"]) {
            Ok(fields) => fields,
            Err(error) => {
                let mut errors = Map::new();
                push_error(&mut errors, "base", error.message());
                presenter::assign_story_page(&mut self.ctx, &story, errors_to_value(&errors))
                    .await?;
                self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
                return self.ctx.render_template("stories/show");
            }
        };
        let body = fields.string("body").trim().to_string();
        let parent_raw = fields.string("parent_comment_id").trim().to_string();
        let mut errors = Map::new();
        let mut parent_comment_id = None;
        if !parent_raw.is_empty() {
            match parent_raw.parse::<i64>() {
                Ok(parent_id) if parent_id > 0 => {
                    let parent = Comment::find(&db, parent_id).await;
                    match parent {
                        Ok(parent) if parent.story_id == story_id => {
                            parent_comment_id = Some(parent_id);
                        }
                        _ => push_error(
                            &mut errors,
                            "parent_comment_id",
                            "is not a comment on this story",
                        ),
                    }
                }
                _ => push_error(&mut errors, "parent_comment_id", "is not a comment id"),
            }
        }
        let now = iron::time::now_rfc3339();
        let mut comment = Comment {
            story_id,
            parent_comment_id,
            user_id: user.id.unwrap_or_default(),
            body,
            created_at: now.clone(),
            updated_at: now,
            ..Comment::default()
        };
        for (field, message) in comment.validate_body() {
            push_error(&mut errors, &field, message);
        }
        if !errors.is_empty() {
            presenter::assign_story_page(&mut self.ctx, &story, errors_to_value(&errors)).await?;
            self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
            return self.ctx.render_template("stories/show");
        }
        comment.save(&db).await?;
        voting::recount_story(&db, story_id).await?;
        self.ctx.flash_mut().notice("Comment posted.");
        Ok(self.ctx.redirect_to(story.path()))
    }

    async fn edit(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let id = self.ctx.id()?;
        let story_id = self.ctx.params.i64("story_id")?;
        let db = self.ctx.db().clone();
        let comment = self.comment_in_story(id, story_id).await?;
        if !policy::can_edit_comment(&user, &comment) {
            return Err(Error::forbidden("You can only edit your own comment."));
        }
        if !comment.is_visible() {
            return Err(Error::forbidden("This comment can no longer be edited."));
        }
        let story = Story::find(&db, comment.story_id).await?;
        self.assign_form(&comment, &story, Value::Object(Map::new()));
        self.ctx.render_template("comments/edit")
    }

    async fn update(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let id = self.ctx.id()?;
        let story_id = self.ctx.params.i64("story_id")?;
        let db = self.ctx.db().clone();
        let mut comment = self.comment_in_story(id, story_id).await?;
        if !policy::can_edit_comment(&user, &comment) {
            return Err(Error::forbidden("You can only edit your own comment."));
        }
        if !comment.is_visible() {
            return Err(Error::forbidden("This comment can no longer be edited."));
        }
        let story = Story::find(&db, comment.story_id).await?;
        let fields = match self.ctx.permit("comment", &["body"]) {
            Ok(fields) => fields,
            Err(error) => {
                let mut errors = Map::new();
                push_error(&mut errors, "base", error.message());
                self.assign_form(&comment, &story, errors_to_value(&errors));
                self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
                return self.ctx.render_template("comments/edit");
            }
        };
        comment.body = fields.string("body").trim().to_string();
        let mut errors = Map::new();
        for (field, message) in comment.validate_body() {
            push_error(&mut errors, &field, message);
        }
        if !errors.is_empty() {
            self.assign_form(&comment, &story, errors_to_value(&errors));
            self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
            return self.ctx.render_template("comments/edit");
        }
        comment.updated_at = iron::time::now_rfc3339();
        comment.save(&db).await?;
        self.ctx.flash_mut().notice("Comment updated.");
        Ok(self.ctx.redirect_to(story.path()))
    }

    async fn destroy(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let id = self.ctx.id()?;
        let story_id = self.ctx.params.i64("story_id")?;
        let db = self.ctx.db().clone();
        let mut comment = self.comment_in_story(id, story_id).await?;
        let allowed = policy::can_edit_comment(&user, &comment) || policy::can_moderate(&user);
        if !allowed {
            return Err(Error::forbidden("You can only delete your own comment."));
        }
        let story = Story::find(&db, comment.story_id).await?;
        comment.is_deleted = true;
        comment.body.clear();
        comment.updated_at = iron::time::now_rfc3339();
        comment.save(&db).await?;
        self.ctx.flash_mut().notice("Comment deleted.");
        Ok(self.ctx.redirect_to(story.path()))
    }
}

impl CommentsController {
    async fn comment_in_story(&self, id: i64, story_id: i64) -> Result<Comment> {
        let comment = Comment::find(self.ctx.db(), id).await?;
        if comment.story_id != story_id {
            return Err(Error::not_found("Comment not found."));
        }
        Ok(comment)
    }

    async fn story_from_parent(&self) -> Result<Story> {
        let story_id = self.ctx.params.i64("story_id")?;
        Story::find(self.ctx.db(), story_id).await
    }

    fn assign_form(&mut self, comment: &Comment, story: &Story, errors: Value) {
        self.ctx.assign(
            "form_comment",
            json!({
                "id": comment.id,
                "story_id": comment.story_id,
                "body": comment.body,
            }),
        );
        self.ctx.assign("story_title", json!(story.title));
        self.ctx.assign("story_path", json!(story.path()));
        self.ctx.assign("errors", errors);
    }

    async fn story_for_comment(&self, comment: &Comment) -> Result<Story> {
        Story::find(self.ctx.db(), comment.story_id).await
    }

    async fn upvote(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let id = self.ctx.id()?;
        let comment = Comment::find(&db, id).await?;
        let story = self.story_for_comment(&comment).await?;
        let message = voting::cast_comment_vote(&db, &user, id, 1).await?;
        self.ctx.flash_mut().notice(message);
        Ok(self.ctx.redirect_to(story.path()))
    }

    async fn unvote(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let id = self.ctx.id()?;
        let comment = Comment::find(&db, id).await?;
        let story = self.story_for_comment(&comment).await?;
        let message = voting::remove_comment_vote(&db, &user, id).await?;
        self.ctx.flash_mut().notice(message);
        Ok(self.ctx.redirect_to(story.path()))
    }

    async fn flag(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let id = self.ctx.id()?;
        let comment = Comment::find(&db, id).await?;
        if !comment.is_visible() {
            return Err(Error::not_found("Comment not found."));
        }
        let story = self.story_for_comment(&comment).await?;
        let user_id = user.id.unwrap_or_default();
        let reason = self.ctx.params.string("reason").trim().to_string();
        let existing = Flag::query(&db)
            .where_eq("user_id", user_id)
            .where_eq("comment_id", id)
            .first()
            .await?;
        if existing.is_some() {
            self.ctx
                .flash_mut()
                .notice("You already flagged this comment.");
        } else {
            Flag {
                user_id,
                story_id: None,
                comment_id: Some(id),
                reason: if reason.is_empty() {
                    None
                } else {
                    Some(reason)
                },
                created_at: iron::time::now_rfc3339(),
                ..Flag::default()
            }
            .save(&db)
            .await?;
            self.ctx.flash_mut().notice("Flagged for moderator review.");
        }
        Ok(self.ctx.redirect_to(story.path()))
    }
}
