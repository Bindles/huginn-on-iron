//! Sign in and sign out.

use iron::prelude::*;
use serde_json::json;

use crate::auth;
use crate::models::User;

pub struct SessionsController {
    ctx: Context,
}

#[async_trait]
impl Controller for SessionsController {
    iron::controller_context!();

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        auth::rescue(&mut self.ctx, error.clone()).ok().flatten()
    }

    async fn new_form(&mut self) -> Result<Response> {
        let _ = auth::load_user(&mut self.ctx).await?;
        self.ctx.assign("email", json!(""));
        self.ctx.assign("errors", json!({}));
        self.ctx.render_template("sessions/new")
    }

    async fn create(&mut self) -> Result<Response> {
        let fields = self.ctx.permit("session", &["email", "password"])?;
        let email = fields.string("email").trim().to_lowercase();
        let password = fields.string("password");
        let user = User::query(self.ctx.db())
            .where_eq("email", email.clone())
            .first()
            .await?;
        let Some(user) = user else {
            return self.invalid(&email, "Email or password is incorrect.");
        };
        if !auth::verify_password(&password, &user.password_digest) {
            return self.invalid(&email, "Email or password is incorrect.");
        }
        self.ctx.session_mut().regenerate();
        self.ctx
            .session_mut()
            .set("user_id", user.id.unwrap_or_default().to_string());
        self.ctx
            .flash_mut()
            .notice(format!("Signed in as {}.", user.username));
        Ok(self.ctx.redirect_to("/"))
    }

    async fn destroy(&mut self) -> Result<Response> {
        self.ctx.session_mut().destroy();
        self.ctx.flash_mut().notice("Signed out.");
        Ok(self.ctx.redirect_to("/"))
    }
}

impl SessionsController {
    fn invalid(&mut self, email: &str, message: &str) -> Result<Response> {
        self.ctx.assign("email", json!(email));
        self.ctx.assign("errors", json!({"base": [message]}));
        self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
        self.ctx.render_template("sessions/new")
    }
}
