//! The handful of claims `cargo check` cannot settle: what HTTP method a route
//! actually registers, what `page` puts in `offset`, that `update_columns`
//! takes a column map, that a failed transaction rolls back, and that the
//! assembled app answers a request through the real router and template.

use std::collections::BTreeMap;

use api_probe::{app, models::*, queries};
use iron::orm::migrations::SchemaOp;
use iron::prelude::*;
use iron::session::SessionStore;
use serde_json::json;

async fn migrated() -> Application {
    let app = app::build().expect("the probe app builds");
    app.migrate().await.expect("migrations apply");
    app
}

#[tokio::test]
async fn the_route_table_registers_the_methods_the_specs_assume() {
    let app = app::build().unwrap();
    let table = app.route_table();
    let routes = table.routes();

    let upvote = routes
        .iter()
        .find(|route| route.pattern == "/stories/:id/upvote")
        .expect("the vote route is registered");
    assert_eq!(
        upvote.method,
        Method::Post,
        "a vote is a POST, not a member_route GET"
    );

    let flag = routes
        .iter()
        .find(|route| route.pattern == "/stories/:id/flag")
        .expect("the member route is registered");
    assert_eq!(
        flag.method,
        Method::Get,
        "member_route registers GET only; anything else needs post"
    );

    assert_eq!(table.path_for("story", 7).unwrap(), "/stories/7");
    assert_eq!(table.path_for("new_story", 0).unwrap(), "/stories/new");
    assert_eq!(table.path_for("edit_story", 7).unwrap(), "/stories/7/edit");
    assert_eq!(
        table
            .path_with("story_comments", &[("story_id", "7")])
            .unwrap(),
        "/stories/7/comments"
    );
    assert_eq!(table.path_for("flag_story", 7).unwrap(), "/stories/7/flag");
    assert_eq!(
        table.path_for("newest_stories", 0).unwrap(),
        "/stories/newest",
        "a collection route takes no id"
    );
}

#[tokio::test]
async fn the_spec_route_shapes_land_on_these_paths() {
    let app = app::build().unwrap();
    let table = app.route_table();

    // Lobsters mounts `resources :stories` inside `namespace "s"` for the
    // public short-id path. The DSL prefixes the resource name as well.
    assert_eq!(table.path_for("s_story", 7).unwrap(), "/s/stories/7");

    // Solidus asks for a singular cart and a session-scoped checkout, but
    // `resources_only` always registers the member path with an id.
    assert_eq!(table.path_for("cart", 7).unwrap(), "/cart/7");
    assert_eq!(table.path_for("add_cart", 7).unwrap(), "/cart/7/add");
    assert_eq!(table.path_for("checkout", 7).unwrap(), "/checkout/7");

    // A collection route appends its path, so `search#index` is /search/index.
    assert_eq!(table.path_for("index_search", 0).unwrap(), "/search/index");

    // `complete` is a collection route, which is GET, although the spec's
    // prose says POST. The probe registers both shapes on the same path, so
    // the table holds one of each method.
    let complete: Vec<Method> = app
        .route_table()
        .routes()
        .iter()
        .filter(|route| route.pattern == "/checkout/complete")
        .map(|route| route.method)
        .collect();
    assert!(complete.contains(&Method::Get), "collection_route is GET");
    assert!(complete.contains(&Method::Post), "the correction is a POST");

    assert_eq!(
        table.path_for("admin_products", 0).unwrap(),
        "/admin/products"
    );
}

#[tokio::test]
async fn page_two_starts_at_the_second_page() {
    let db = Database::memory();
    let builder = Story::query(&db).page(2, 25);
    let query = builder.query();
    assert_eq!(query.offset, Some(25));
    assert_eq!(query.limit, Some(25));
}

#[tokio::test]
async fn update_columns_takes_a_column_map_and_persists_it() {
    let db = Database::memory();
    db.migrate(&api_probe::schema::all()).await.unwrap();

    let mut user = User {
        username: "map".into(),
        ..User::default()
    };
    user.save(&db).await.unwrap();
    let mut story = Story {
        user_id: user.id.unwrap(),
        title: "Tracked".into(),
        ..Story::default()
    };
    story.save(&db).await.unwrap();
    let id = story.id.unwrap();

    let mut tracked = Tracked::<Story>::load(&db, id).await.unwrap();
    tracked.model_mut().score = 3;
    let mut columns = serde_json::Map::new();
    columns.insert("score".to_string(), json!(3));
    tracked.update_columns(&db, columns).await.unwrap();

    let reloaded = Story::find(&db, id).await.unwrap();
    assert_eq!(reloaded.score, 3);
}

#[tokio::test]
async fn a_failed_transaction_rolls_back() {
    let db = Database::memory();
    db.migrate(&api_probe::schema::all()).await.unwrap();

    let before = User::count(&db).await.unwrap();
    let outcome: Result<()> = db
        .transaction(|tx| async move {
            let mut user = User {
                username: "rolled-back".into(),
                ..User::default()
            };
            user.save(&tx).await?;
            Err(Error::internal("changed my mind"))
        })
        .await;
    assert!(outcome.is_err(), "the transaction reports the failure");
    assert_eq!(
        User::count(&db).await.unwrap(),
        before,
        "the inserted row was rolled back"
    );
}

#[tokio::test]
async fn a_request_reaches_the_controller_the_orm_and_the_template() {
    let app = migrated().await;

    // The root route names a custom action; it is dispatched through
    // `Controller::action`, not a trait method.
    let root = app.call(Request::get("/")).await;
    assert_eq!(root.status, Status::OK, "{}", root.body_string());
    assert!(root.body_string().contains("<h1>Stories</h1>"));

    let response = app.call(Request::get("/stories")).await;
    assert_eq!(
        response.status,
        Status::OK,
        "GET /stories failed: {}",
        response.body_string()
    );
    let body = response.body_string();
    assert!(body.contains("<h1>Stories</h1>"), "{body}");
    assert!(body.contains("0 stories"), "{body}");
}

#[tokio::test]
async fn the_mounted_views_render_and_a_member_action_redirects() {
    let app = migrated().await;
    let mut story = Story {
        user_id: 1,
        title: "Mounted".into(),
        short_id: "mounted".into(),
        ..Story::default()
    };
    story.save(app.database()).await.unwrap();
    let id = story.id.unwrap();

    for path in [
        format!("/stories/{id}"),
        format!("/stories/{id}/edit"),
        format!("/s/stories/{id}"),
        "/stories/newest".to_string(),
        "/stories/recent".to_string(),
        "/cart/1".to_string(),
        "/checkout/1".to_string(),
        "/admin/products".to_string(),
    ] {
        let response = app.call(Request::get(&path)).await;
        assert_eq!(
            response.status,
            Status::OK,
            "GET {path} failed: {}",
            response.body_string()
        );
    }

    // `member_route` is a GET, so this mutation-shaped action runs through
    // the GET route; the point here is the filter, redirect and flash path.
    let flag = app.call(Request::get(format!("/stories/{id}/flag"))).await;
    assert_eq!(flag.status, Status::FOUND, "{}", flag.body_string());
    let location = format!("/stories/{id}");
    assert_eq!(flag.location(), Some(location.as_str()));
}

fn csrf_token(html: &str) -> String {
    let marker = "class=\"csrf\">";
    let start = html.find(marker).expect("the helper page has a token") + marker.len();
    let rest = &html[start..];
    let end = rest.find('<').expect("the token is in a paragraph");
    rest[..end].to_string()
}

async fn submit(
    app: &Application,
    cookie_name: &str,
    cookie: &str,
    token: &str,
    path: &str,
    fields: &str,
) -> Response {
    app.call(
        Request::post(path)
            .header("cookie", format!("{cookie_name}={cookie}"))
            .form(format!("authenticity_token={token}&{fields}")),
    )
    .await
}

#[tokio::test]
async fn a_controller_mutation_round_trips_through_csrf_filters_and_redirects() {
    let app = migrated().await;
    let cookie_name = SessionStore::from_config(app.config())
        .cookie_name()
        .to_string();
    let page = app.call(Request::get("/probe/helpers")).await;
    assert_eq!(page.status, Status::OK);
    let cookie = page
        .cookie(&cookie_name)
        .expect("the helper page set a session cookie")
        .to_string();
    let token = csrf_token(&page.body_string());

    let created = submit(
        &app,
        &cookie_name,
        &cookie,
        &token,
        "/stories",
        "story[title]=Created%20by%20test&story[url]=",
    )
    .await;
    assert_eq!(
        created.status,
        Status::FOUND,
        "create failed: {}",
        created.body_string()
    );
    assert_eq!(created.location(), Some("/stories"));

    let saved = Story::query(app.database())
        .where_eq("title", "Created by test")
        .all()
        .await
        .unwrap();
    assert_eq!(saved.len(), 1, "create persisted the story");
    let id = saved[0].id.expect("the story has an id");

    let updated = submit(
        &app,
        &cookie_name,
        &cookie,
        &token,
        &format!("/stories/{id}"),
        "_method=patch&story[title]=Updated%20by%20test&story[url]=",
    )
    .await;
    assert_eq!(
        updated.status,
        Status::FOUND,
        "update failed: {}",
        updated.body_string()
    );
    assert_eq!(
        Story::find(app.database(), id).await.unwrap().title,
        "Updated by test"
    );

    let destroyed = submit(
        &app,
        &cookie_name,
        &cookie,
        &token,
        &format!("/stories/{id}"),
        "_method=delete",
    )
    .await;
    assert_eq!(
        destroyed.status,
        Status::FOUND,
        "destroy failed: {}",
        destroyed.body_string()
    );
    assert_eq!(Story::count(app.database()).await.unwrap(), 0);
}

fn assert_model_columns<M: Model>(tables: &BTreeMap<String, Vec<String>>) {
    let table = M::table_name();
    let columns = tables
        .get(&table)
        .unwrap_or_else(|| panic!("the schema has no table {table}"));
    for column in M::COLUMNS {
        assert!(
            columns.iter().any(|name| name == column),
            "{table} has no column {column}"
        );
    }
}

#[test]
fn every_model_column_exists_in_the_migration() {
    let mut schema = Schema::new();
    for migration in api_probe::schema::all() {
        (migration.run)(&mut schema);
    }
    let mut tables: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for operation in schema.operations() {
        if let SchemaOp::CreateTable(table) = operation {
            tables.insert(
                table.name.clone(),
                table
                    .columns
                    .iter()
                    .map(|column| column.name.clone())
                    .collect(),
            );
        }
    }

    macro_rules! check {
        ($($model:ty),* $(,)?) => {
            $(assert_model_columns::<$model>(&tables);)*
        };
    }
    check!(
        User,
        Story,
        Comment,
        Tag,
        Tagging,
        Vote,
        SavedStory,
        Flag,
        Invitation,
        Product,
        Variant,
        OptionType,
        OptionValue,
        VariantOptionValue,
        Taxon,
        ProductTaxon,
        Order,
        LineItem,
        Address,
        ShippingMethod,
        Shipment,
        Payment,
        Promotion,
        Adjustment,
        Agent,
        Event,
        Link,
        AgentLog,
        Scenario,
        ScenarioAgent,
        Run,
    );
}

#[tokio::test]
async fn query_and_association_shapes_run_against_the_memory_adapter() {
    let db = Database::memory();
    db.migrate(&api_probe::schema::all()).await.unwrap();
    queries::exercise(&db)
        .await
        .expect("every query shape runs");
}

#[tokio::test]
async fn the_claimed_view_helpers_render() {
    let app = migrated().await;
    let response = app.call(Request::get("/probe/helpers")).await;
    assert_eq!(
        response.status,
        Status::OK,
        "GET /probe/helpers failed: {}",
        response.body_string()
    );
    let html = response.body_string();

    assert!(
        html.contains("<meta name=\"probe\" content=\"1\">"),
        "{html}"
    );
    assert!(html.contains("2 stories"), "{html}");
    assert!(html.contains("$1,234.50"), "{html}");
    assert!(html.contains("/stories/1"), "{html}");
    assert!(html.contains("class=\"item\">One"), "the partial rendered");
    assert!(html.contains("name=\"story[title]\""), "{html}");
    assert!(html.contains("name=\"story[status]\""), "{html}");
    assert!(html.contains("type=\"file\""), "{html}");
    assert!(
        html.contains("name=\"story[comments_attributes][0][body]\""),
        "fields_for wrote the nested name: {html}"
    );
    assert!(
        html.contains("name=\"_method\" value=\"delete\""),
        "button_to wrote the method override: {html}"
    );
}

#[tokio::test]
async fn deliver_later_needs_an_in_process_queue() {
    use iron_mail::{Mailer, SmtpTransport};

    let views = iron::view::ViewEngine::new(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("views"),
        false,
    );
    let queue = iron_jobs::Queue::new(
        iron_jobs::FileAdapter::open("tmp/api-probe-mail-queue.json").unwrap(),
    );
    let mailer = api_probe::services::OrderConfirmation {
        email: "buyer@example.com".into(),
    };
    let result = mailer.deliver_later(&views, &queue, &SmtpTransport::new("127.0.0.1:2525"));
    assert!(
        result.is_err(),
        "the file adapter cannot store a DeliverLater job; the spec's \
         `deliver_later` in production needs a serialisable app job or inline send"
    );
}

#[tokio::test]
async fn the_layer_five_shapes_run() {
    let views = iron::view::ViewEngine::new(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("views"),
        false,
    );
    let queue = iron_jobs::Queue::new(iron_jobs::MemoryAdapter::new());

    api_probe::services::jobs().await.expect("jobs run");
    let deliveries = api_probe::services::mail(&views, &queue)
        .await
        .expect("mail runs");
    assert_eq!(deliveries.len(), 1);
    api_probe::services::cable().expect("cable builds");
    api_probe::services::storage().await.expect("storage runs");
}

#[tokio::test]
async fn the_persistent_job_queue_registers_and_runs() {
    let ran = api_probe::services::persistent_jobs()
        .await
        .expect("the file queue registers, decodes and performs a job");
    assert!(ran >= 1, "the decoded job actually ran");
}

#[test]
fn nested_params_and_confirmation_validation_work() {
    let params = Params::parse_query(
        "order[shipping][city]=Berlin&order[shipping][zip]=10115&page=2&published=1",
    );
    let order = params.require("order").expect("the nested order");
    let shipping = order.require("shipping").expect("the nested shipping");
    assert_eq!(shipping.string("city"), "Berlin");
    assert_eq!(params.i64("page").unwrap(), 2);
    assert!(params.bool("published"));
    assert_eq!(params.dig(&["order", "shipping", "city"]), Some("Berlin"));

    let validation = Validation::new()
        .presence("title", "Story")
        .confirmation("password", "secret", "secret");
    assert!(
        validation.is_empty(),
        "{} ",
        validation.full_messages().join(", ")
    );
}

#[tokio::test]
async fn sqlite_round_trips_a_timestamped_model_and_json() {
    let db = Database::sqlite_memory().expect("sqlite memory");
    db.migrate(&api_probe::schema::all())
        .await
        .expect("the schema applies to SQLite");

    let mut vote = Vote {
        user_id: 1,
        story_id: Some(1),
        vote: 1,
        ..Vote::default()
    };
    vote.save(&db).await.expect("a timestamped vote inserts");
    assert_eq!(Vote::count(&db).await.unwrap(), 1);

    let mut agent = Agent {
        user_id: 1,
        kind: "WebsiteAgent".into(),
        name: "sqlite".into(),
        options: json!({ "url": "https://example.com" }),
        schedule: "never".into(),
        keep_events: 10,
        ..Agent::default()
    };
    agent.save(&db).await.expect("a json column inserts");
    let found = Agent::query(&db)
        .find_by("name", "sqlite")
        .await
        .unwrap()
        .expect("the agent row");
    assert_eq!(found.options["url"], "https://example.com");
}

#[tokio::test]
async fn model_table_names_are_the_rails_plurals() {
    assert_eq!(Story::table_name(), "stories");
    assert_eq!(SavedStory::table_name(), "saved_stories");
    assert_eq!(VariantOptionValue::table_name(), "variant_option_values");
    assert_eq!(Run::table_name(), "runs");
    assert_eq!(AgentLog::table_name(), "agent_logs");
}
