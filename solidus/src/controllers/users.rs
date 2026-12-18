//! Customer sign-up.

use iron::prelude::*;
use serde_json::{json, Map, Value};

use crate::models::{errors_to_value, push_error, validate_password, User};
use crate::{auth, services};

pub struct UsersController {
    ctx: Context,
}

#[async_trait]
impl Controller for UsersController {
    iron::controller_context!();

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        auth::rescue(&mut self.ctx, error.clone()).ok().flatten()
    }

    async fn new_form(&mut self) -> Result<Response> {
        let _ = auth::load_user(&mut self.ctx).await?;
        self.assign_form("", "", "", Value::Object(Map::new()));
        self.ctx.render_template("users/new")
    }

    async fn create(&mut self) -> Result<Response> {
        let fields = match self.ctx.permit(
            "user",
            &[
                "email",
                "first_name",
                "last_name",
                "password",
                "password_confirmation",
            ],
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
        let email = fields.string("email").trim().to_lowercase();
        let first_name = fields.string("first_name").trim().to_string();
        let last_name = fields.string("last_name").trim().to_string();
        let password = fields.string("password");
        let confirmation = fields.string("password_confirmation");

        let candidate = User {
            email: email.clone(),
            first_name: first_name.clone(),
            last_name: last_name.clone(),
            ..User::default()
        };
        let mut errors = Map::new();
        for (field, message) in candidate.validate_fields() {
            push_error(&mut errors, &field, message);
        }
        for (field, message) in validate_password(&password, &confirmation) {
            push_error(&mut errors, &field, message);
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
        if !errors.is_empty() {
            self.assign_form(&email, &first_name, &last_name, errors_to_value(&errors));
            self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
            return self.ctx.render_template("users/new");
        }

        let now = iron::time::now_rfc3339();
        let first_user = User::count(self.ctx.db()).await? == 0;
        let mut user = candidate;
        user.password_digest = auth::hash_password(&password)?;
        user.admin = first_user;
        user.created_at = now.clone();
        user.updated_at = now;
        user.save(self.ctx.db()).await?;

        let cart_token = self
            .ctx
            .session()
            .get("cart_token")
            .map(|token| token.to_string());
        self.ctx.session_mut().regenerate();
        self.ctx
            .session_mut()
            .set("user_id", user.id.unwrap_or_default().to_string());
        if let Some(token) = cart_token.filter(|token| !token.is_empty()) {
            services::adopt_guest_cart(self.ctx.db(), &token, &user).await?;
            self.ctx.session_mut().remove("cart_token");
        }
        self.ctx
            .flash_mut()
            .notice("Welcome! Your account is ready.");
        Ok(self.ctx.redirect_to("/"))
    }
}

impl UsersController {
    fn assign_form(&mut self, email: &str, first_name: &str, last_name: &str, errors: Value) {
        self.ctx.assign("email", json!(email));
        self.ctx.assign("first_name", json!(first_name));
        self.ctx.assign("last_name", json!(last_name));
        self.ctx.assign("errors", errors);
    }
}
