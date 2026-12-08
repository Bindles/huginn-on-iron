//! Password hashing and the sign-in filter shared by the app controllers.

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

/// The `require_login` filter body. It also publishes the user to the layout.
pub async fn require_user(ctx: &mut Context) -> Result<User> {
    let user = current_user(ctx)
        .await?
        .ok_or_else(|| Error::unauthorized("Please sign in to continue."))?;
    ctx.assign_json("current_user", &user)?;
    Ok(user)
}

/// Turn an unauthorized action into the sign-in page, keeping other errors.
pub fn rescue(ctx: &mut Context, error: Error) -> Result<Option<Response>> {
    if error.kind() == "unauthorized" {
        ctx.flash_mut().alert(error.message());
        return Ok(Some(ctx.redirect_to("/sessions/new")));
    }
    Ok(None)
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
