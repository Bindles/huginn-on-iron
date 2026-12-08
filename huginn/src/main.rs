use std::time::Duration;

use iron::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    let app = huginn::build()?;

    println!("{}", app.routes_listing());

    if std::env::args().any(|argument| argument == "migrate") {
        let applied = app.migrate().await?;
        println!("{} migration(s) applied", applied.len());
        return Ok(());
    }

    huginn::prepare(&app).await?;
    let runtime = huginn::runtime::get()?;
    tokio::spawn(huginn::scheduler::run(
        runtime.db.clone(),
        runtime.queue.clone(),
        Duration::from_secs(5),
    ));
    app.run_default().await
}
