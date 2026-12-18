//! Huginn's five core agents, scheduler and UI, on iron.

pub mod agents;
pub mod auth;
pub mod controllers;
pub mod jobs;
pub mod migrations;
pub mod models;
pub mod propagation;
mod queue;
pub mod routes;
pub mod runtime;
pub mod schedule;
pub mod scheduler;

use std::path::PathBuf;

use iron::prelude::*;

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn build() -> Result<Application> {
    let config = Config::from_env("huginn")
        .with_views(root().join("views"))
        .with_public(root().join("public"))
        .with_storage_path(root().join("storage"));
    let config = if config.sqlite_path.is_none() && config.database_path.is_none() {
        config.with_database(root().join("db/development.json"))
    } else {
        config
    };
    build_with(config)
}

pub fn build_in_memory(environment: Environment) -> Result<Application> {
    let config = Config::new("huginn")
        .with_environment(environment)
        .with_views(root().join("views"))
        .with_public(root().join("public"))
        .with_storage_path(temporary_storage_root());
    build_with(config)
}

fn temporary_storage_root() -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    std::env::temp_dir().join(format!("huginn-iron-{}-{nanos}", std::process::id()))
}

pub fn build_with(config: Config) -> Result<Application> {
    let mut app = Application::with_config(config)?;
    app.add_migrations(migrations::all());
    routes::draw(&mut app);
    Ok(app)
}

/// Migrate, seed the sign-in user and install the background runtime.
pub async fn prepare(app: &Application) -> Result<()> {
    app.migrate().await?;
    seed(app).await?;
    let queue = if app.config().environment.is_test() {
        jobs::memory_queue()
    } else {
        let queue_path = std::env::var_os("HUGINN_QUEUE_PATH")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| root().join("db/queue.json"));
        jobs::file_queue(queue_path)?
    };
    runtime::install(app.database().clone(), queue)
}

/// One shared admin account. The workspace is single-user, like Huginn's
/// default install, so there is no sign-up route.
///
/// A new production install can set `HUGINN_ADMIN_EMAIL` and
/// `HUGINN_ADMIN_PASSWORD` before the first start. Tests keep the fixed demo
/// credentials so they never depend on the shell environment.
pub async fn seed(app: &Application) -> Result<()> {
    if models::User::count(app.database()).await? > 0 {
        return Ok(());
    }
    let (email, password) = if app.config().environment.is_test() {
        ("admin@example.com".to_string(), "password".to_string())
    } else {
        admin_credentials_from(
            std::env::var("HUGINN_ADMIN_EMAIL").ok().as_deref(),
            std::env::var("HUGINN_ADMIN_PASSWORD").ok().as_deref(),
        )
        .map_err(Error::internal)?
    };
    let mut user = models::User {
        email,
        password_digest: auth::hash_password(&password)?,
        admin: true,
        ..models::User::default()
    };
    user.save(app.database()).await?;
    if !app.config().environment.is_test() {
        eprintln!(
            "huginn: seeded the shared admin. Set HUGINN_ADMIN_EMAIL and HUGINN_ADMIN_PASSWORD before the first start to use your own account."
        );
    }
    Ok(())
}

/// Resolve the first-run admin account. Both variables must be set to a valid
/// pair; a partial or malformed pair stops startup instead of quietly creating
/// an install with the public demo password.
fn admin_credentials_from(
    email: Option<&str>,
    password: Option<&str>,
) -> std::result::Result<(String, String), String> {
    match (email, password) {
        (None, None) => Ok(("admin@example.com".into(), "password".into())),
        (Some(email), Some(password)) => {
            let email = email.trim();
            if email.is_empty() || !email.contains('@') || email.chars().any(char::is_whitespace) {
                return Err(
                    "HUGINN_ADMIN_EMAIL must be a valid address with @ and no spaces".into(),
                );
            }
            if password.trim().is_empty() {
                return Err("HUGINN_ADMIN_PASSWORD must not be empty".into());
            }
            Ok((email.to_string(), password.to_string()))
        }
        _ => Err("set both HUGINN_ADMIN_EMAIL and HUGINN_ADMIN_PASSWORD, or neither".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::admin_credentials_from;

    #[test]
    fn admin_credentials_require_a_valid_pair() {
        assert_eq!(
            admin_credentials_from(None, None).unwrap(),
            ("admin@example.com".into(), "password".into())
        );
        assert_eq!(
            admin_credentials_from(Some(" ops@example.com "), Some("secret")).unwrap(),
            ("ops@example.com".into(), "secret".into())
        );
        assert!(admin_credentials_from(Some("ops@example.com"), None).is_err());
        assert!(admin_credentials_from(None, Some("secret")).is_err());
        assert!(admin_credentials_from(Some("not-an-email"), Some("secret")).is_err());
        assert!(admin_credentials_from(Some("ops @example.com"), Some("secret")).is_err());
        assert!(admin_credentials_from(Some("ops@example.com"), Some("  ")).is_err());
    }
}
