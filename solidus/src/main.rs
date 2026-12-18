use iron::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    let app = storefront::build()?;

    println!("{}", app.routes_listing());

    if std::env::args().any(|argument| argument == "migrate") {
        let applied = app.migrate().await?;
        println!("{} migration(s) applied", applied.len());
        return Ok(());
    }

    storefront::prepare(&app).await?;
    app.run_default().await
}
