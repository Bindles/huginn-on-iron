//! Sign up, profiles and account settings.

use std::collections::BTreeMap;

use iron::prelude::*;
use iron::time::time_ago_in_words;
use serde_json::{json, Map, Value};

use crate::models::{
    errors_to_value, push_error, validate_password, Comment, Invitation, Story, User,
};
use crate::{auth, presenter};

pub struct UsersController {
    ctx: Context,
}

#[async_trait]
impl Controller for UsersController {
    iron::controller_context!();

    fn filters(&self) -> Vec<Filter> {
        vec![Filter::new("require_login").only(&["edit", "update"])]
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

    async fn new_form(&mut self) -> Result<Response> {
        let _ = auth::load_user(&mut self.ctx).await?;
        let invite = self.ctx.params.string("invite");
        self.assign_form("", "", invite.trim(), Value::Object(Map::new()));
        self.ctx.render_template("users/new")
    }

    async fn create(&mut self) -> Result<Response> {
        let fields = match self.ctx.permit(
            "user",
            &["username", "email", "password", "password_confirmation"],
        ) {
            Ok(fields) => fields,
            Err(error) => {
                let mut errors = Map::new();
                push_error(&mut errors, "base", error.message());
                self.assign_form("", "", "", errors_to_value(&errors));
                self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
                return self.ctx.render_template("users/new");
            }
        };
        let username = fields.string("username").trim().to_string();
        let email = fields.string("email").trim().to_lowercase();
        let password = fields.string("password");
        let confirmation = fields.string("password_confirmation");
        let invite_code = self.ctx.params.string("invite_code").trim().to_string();

        let mut candidate = User {
            username: username.clone(),
            email: email.clone(),
            ..User::default()
        };
        let mut errors = Map::new();
        for (field, message) in candidate.validate_fields() {
            push_error(&mut errors, &field, message);
        }
        for (field, message) in validate_password(&password, &confirmation) {
            push_error(&mut errors, &field, message);
        }
        if !username.is_empty()
            && User::query(self.ctx.db())
                .where_eq("username", username.clone())
                .count()
                .await?
                > 0
        {
            push_error(&mut errors, "username", "has already been taken");
        }
        if !email.is_empty()
            && User::query(self.ctx.db())
                .where_eq("email", email.clone())
                .count()
                .await?
                > 0
        {
            push_error(&mut errors, "email", "has already been taken");
        }
        let mut invitation = None;
        if !invite_code.is_empty() {
            let found = Invitation::query(self.ctx.db())
                .where_eq("code", invite_code.to_uppercase())
                .first()
                .await?;
            match found {
                Some(row) if row.accepted_at.is_none() => invitation = Some(row),
                _ => push_error(
                    &mut errors,
                    "invite_code",
                    "is not a valid unused invitation",
                ),
            }
        }
        if !errors.is_empty() {
            self.assign_form(&username, &email, &invite_code, errors_to_value(&errors));
            self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
            return self.ctx.render_template("users/new");
        }

        let now = iron::time::now_rfc3339();
        let first_user = User::count(self.ctx.db()).await? == 0;
        candidate.password_digest = auth::hash_password(&password)?;
        candidate.is_admin = first_user;
        candidate.is_moderator = first_user;
        candidate.email_notifications = true;
        candidate.created_at = now.clone();
        candidate.updated_at = now.clone();
        candidate.save(self.ctx.db()).await?;
        if let Some(mut invitation) = invitation {
            invitation.accepted_at = Some(now);
            invitation.save(self.ctx.db()).await?;
        }

        self.ctx.session_mut().regenerate();
        self.ctx
            .session_mut()
            .set("user_id", candidate.id.unwrap_or_default().to_string());
        self.ctx
            .flash_mut()
            .notice(format!("Welcome, {}.", candidate.username));
        Ok(self.ctx.redirect_to("/"))
    }

    async fn show(&mut self) -> Result<Response> {
        let db = self.ctx.db().clone();
        let viewer = auth::load_user(&mut self.ctx).await?;
        let id = self.ctx.id()?;
        let profile = User::find(&db, id).await?;
        let stories: Vec<Story> = Story::query(&db)
            .where_eq("user_id", id)
            .where_eq("is_moderated", false)
            .order_desc("created_at")
            .order_desc("id")
            .limit(20)
            .all()
            .await?;
        let story_rows = presenter::story_rows(&db, &stories, viewer.as_ref()).await?;
        let comments: Vec<Comment> = Comment::query(&db)
            .where_eq("user_id", id)
            .order_desc("created_at")
            .order_desc("id")
            .limit(20)
            .all()
            .await?;
        let story_ids: Vec<i64> = comments.iter().map(|comment| comment.story_id).collect();
        let comment_stories: BTreeMap<i64, Story> =
            db.preload_belongs_to::<Story>(&story_ids).await?;
        let comment_rows: Vec<Value> = comments
            .iter()
            .map(|comment| {
                let story = comment_stories.get(&comment.story_id);
                json!({
                    "id": comment.id,
                    "story_title": story.map(|s| s.title.clone()).unwrap_or_else(|| "a deleted story".into()),
                    "story_path": story.map(Story::path).unwrap_or_else(|| "/stories".into()),
                    "body": comment.display_body(),
                    "score": comment.score,
                    "created_ago": time_ago_in_words(&comment.created_at),
                    "is_hidden": !comment.is_visible(),
                })
            })
            .collect();

        let tab = match self.ctx.params.string("tab").as_str() {
            "comments" => "comments",
            _ => "stories",
        };
        let is_self = viewer
            .as_ref()
            .map(|user| user.id == profile.id || user.is_admin)
            .unwrap_or(false);
        self.ctx.assign(
            "profile",
            json!({
                "id": id,
                "username": profile.username,
                "about": profile.about,
                "karma": profile.karma,
                "is_admin": profile.is_admin,
                "is_moderator": profile.is_moderator,
                "created_ago": time_ago_in_words(&profile.created_at),
            }),
        );
        self.ctx.assign("stories", json!(story_rows));
        self.ctx.assign("comments", json!(comment_rows));
        self.ctx.assign("tab", json!(tab));
        self.ctx.assign("is_self", json!(is_self));
        self.ctx.render_template("users/show")
    }

    async fn edit(&mut self) -> Result<Response> {
        let current = auth::require_user(&mut self.ctx).await?;
        let id = self.ctx.id()?;
        let user = User::find(self.ctx.db(), id).await?;
        let allowed = current.is_admin || current.id == user.id;
        if !allowed {
            return Err(Error::forbidden("You can only edit your own settings."));
        }
        self.assign_settings(&user, Value::Object(Map::new()));
        self.ctx.render_template("users/edit")
    }

    async fn update(&mut self) -> Result<Response> {
        let current = auth::require_user(&mut self.ctx).await?;
        let id = self.ctx.id()?;
        let mut user = User::find(self.ctx.db(), id).await?;
        let allowed = current.is_admin || current.id == user.id;
        if !allowed {
            return Err(Error::forbidden("You can only edit your own settings."));
        }
        let fields = self.ctx.permit(
            "user",
            &[
                "email",
                "about",
                "email_notifications",
                "password",
                "password_confirmation",
            ],
        )?;
        let email = fields.string("email").trim().to_lowercase();
        let about = fields.string("about").trim().to_string();
        let password = fields.string("password");
        let confirmation = fields.string("password_confirmation");

        let mut errors = Map::new();
        let candidate = User {
            username: user.username.clone(),
            email: email.clone(),
            about: about.clone(),
            ..User::default()
        };
        for (field, message) in candidate.validate_fields() {
            push_error(&mut errors, &field, message);
        }
        if !password.is_empty() {
            for (field, message) in validate_password(&password, &confirmation) {
                push_error(&mut errors, &field, message);
            }
        }
        if !email.is_empty()
            && User::query(self.ctx.db())
                .where_eq("email", email.clone())
                .where_not("id", id)
                .count()
                .await?
                > 0
        {
            push_error(&mut errors, "email", "has already been taken");
        }
        if !errors.is_empty() {
            let mut shown = user.clone();
            shown.email = email;
            shown.about = about;
            self.assign_settings(&shown, errors_to_value(&errors));
            self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
            return self.ctx.render_template("users/edit");
        }

        user.email = email;
        user.about = about;
        user.email_notifications = fields.bool("email_notifications");
        if !password.is_empty() {
            user.password_digest = auth::hash_password(&password)?;
        }
        user.updated_at = iron::time::now_rfc3339();
        user.save(self.ctx.db()).await?;
        self.ctx.flash_mut().notice("Settings updated.");
        Ok(self.ctx.redirect_to(format!("/users/{id}")))
    }
}

impl UsersController {
    fn assign_form(&mut self, username: &str, email: &str, invite_code: &str, errors: Value) {
        self.ctx.assign("username", json!(username));
        self.ctx.assign("email", json!(email));
        self.ctx.assign("invite_code", json!(invite_code));
        self.ctx.assign("errors", errors);
    }

    fn assign_settings(&mut self, user: &User, errors: Value) {
        self.ctx.assign(
            "profile",
            json!({
                "id": user.id,
                "username": user.username,
                "email": user.email,
                "about": user.about,
                "email_notifications": user.email_notifications,
            }),
        );
        self.ctx.assign("errors", errors);
    }
}
