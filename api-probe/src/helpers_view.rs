//! The action behind `GET /probe/helpers`: one page that names every view
//! helper the specs rely on, so the engine checks them at render time.

use iron::prelude::*;

use crate::models::Story;

pub async fn render_helpers(ctx: &mut Context) -> Result<Response> {
    let story = Story {
        id: Some(1),
        title: "Helpers".into(),
        description: Some("A long description that truncates".into()),
        short_id: "helpers".into(),
        ..Story::default()
    };
    ctx.assign_json("story", &story)?;
    ctx.assign(
        "items",
        serde_json::json!([{ "name": "One" }, { "name": "Two" }]),
    );
    ctx.assign("first_item", serde_json::json!({ "name": "One" }));
    ctx.assign(
        "status_options",
        serde_json::json!([["draft", "Draft"], ["published", "Published"]]),
    );
    ctx.assign(
        "nested_comment",
        serde_json::json!({ "author": "Ada", "body": "First" }),
    );
    ctx.assign("n", serde_json::json!(2));
    ctx.assign("when", serde_json::json!(iron::time::now_rfc3339()));
    ctx.assign("price", serde_json::json!(1234.5));
    ctx.render_template("probe/helpers")
}
