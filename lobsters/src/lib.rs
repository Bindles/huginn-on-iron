//! Lobsters on iron: stories, comments, tags, votes and moderation.

pub mod auth;
pub mod controllers;
pub mod migrations;
pub mod models;
pub mod policy;
pub mod presenter;
pub mod routes;
pub mod voting;

use std::path::PathBuf;

use iron::prelude::*;

use crate::models::Tag;

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn build() -> Result<Application> {
    let config = Config::from_env("lobsters")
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
    let config = Config::new("lobsters")
        .with_environment(environment)
        .with_views(root().join("views"))
        .with_public(root().join("public"));
    build_with(config)
}

pub fn build_with(config: Config) -> Result<Application> {
    let mut app = Application::with_config(config)?;
    app.add_migrations(migrations::all());
    routes::draw(&mut app);
    Ok(app)
}

/// Apply migrations and seed the starter tags. There is no seeded account:
/// the first sign-up becomes the admin and moderator.
pub async fn prepare(app: &Application) -> Result<()> {
    app.migrate().await?;
    seed_tags(app).await
}

pub async fn seed_tags(app: &Application) -> Result<()> {
    if Tag::count(app.database()).await? > 0 {
        return Ok(());
    }
    for (name, description, hotness_mod) in [
        ("rust", "The Rust language and its tools", 1_i64),
        ("programming", "Code, design and engineering", 1),
        ("web", "Browsers, servers and the open web", 1),
        ("news", "Current events and releases", 1),
        ("ask", "Questions for the community", 1),
    ] {
        let mut tag = Tag {
            name: name.into(),
            description: Some(description.into()),
            hotness_mod,
            ..Tag::default()
        };
        tag.save(app.database()).await?;
    }
    Ok(())
}
