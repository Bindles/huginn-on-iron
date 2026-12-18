//! Password hashing, the session user and the authentication filters.

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use iron::prelude::*;
use rand::rngs::OsRng;

use crate::models::User;

pub fn hash_password(password: &str) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|error| Error::internal(format!("password hash: {error}")))
}

pub fn verify_password(password: &str, digest: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(digest) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub async fn current_user(ctx: &Context) -> Result<Option<User>> {
    let Some(id) = ctx.session().get("user_id") else {
        return Ok(None);
    };
    let Ok(id) = id.parse::<i64>() else {
        return Ok(None);
    };
    match User::find(ctx.db(), id).await {
        Ok(user) => Ok(Some(user)),
        Err(error) if error.kind() == "not_found" => Ok(None),
        Err(error) => Err(error),
    }
}

/// Load the session user, when present, and publish it to the layout.
pub async fn load_user(ctx: &mut Context) -> Result<Option<User>> {
    let user = current_user(ctx).await?;
    if let Some(user) = &user {
        ctx.assign_json("current_user", user)?;
    }
    Ok(user)
}

pub async fn require_user(ctx: &mut Context) -> Result<User> {
    let user = load_user(ctx)
        .await?
        .ok_or_else(|| Error::unauthorized("Please sign in to continue."))?;
    Ok(user)
}

/// Redirect an unauthorized request to sign-in; render 403 and 404 pages for
/// the other common client errors. Errors that are not client errors stay as
/// server errors for the framework.
pub fn rescue(ctx: &mut Context, error: Error) -> Result<Option<Response>> {
    match error.kind() {
        "unauthorized" => {
            ctx.flash_mut().alert(error.message());
            Ok(Some(ctx.redirect_to("/sessions/new")))
        }
        "forbidden" => {
            ctx.set_status(Status::FORBIDDEN);
            ctx.assign("error_message", serde_json::json!(error.message()));
            Ok(ctx.render_template("errors/forbidden").ok())
        }
        "not_found" => {
            ctx.set_status(Status::NOT_FOUND);
            ctx.assign("error_message", serde_json::json!(error.message()));
            Ok(ctx.render_template("errors/not_found").ok())
        }
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_verify_and_wrong_passwords_do_not() {
        let digest = hash_password("secret-password").unwrap();
        assert!(verify_password("secret-password", &digest));
        assert!(!verify_password("wrong", &digest));
        assert!(!verify_password("secret-password", "not-a-hash"));
    }
}
