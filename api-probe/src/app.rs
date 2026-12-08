//! The assembled application: configuration, migrations and routes.

use std::path::PathBuf;

use iron::prelude::*;

use crate::{routes, schema};

pub fn build() -> Result<Application> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let config = Config::new("api-probe")
        .with_environment(Environment::Test)
        .with_views(root.join("views"))
        .with_public(root.join("public"))
        .with_storage_path(root.join("storage"));
    let mut app = Application::with_config(config)?;
    app.add_migrations(schema::all());
    routes::draw(&mut app);
    Ok(app)
}
