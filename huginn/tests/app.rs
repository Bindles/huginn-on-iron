//! End-to-end checks through the real router, controller, session and views.

use huginn::models::{Agent, AgentLog, Event, Link, Scenario, ScenarioAgent, User};
use iron::prelude::*;
use iron::session::SessionStore;
use serde_json::json;

async fn app() -> Application {
    let app = huginn::build_in_memory(Environment::Test).unwrap();
    huginn::prepare(&app).await.unwrap();
    app
}

fn cookie_name(app: &Application) -> String {
    SessionStore::from_config(app.config())
        .cookie_name()
        .to_string()
}

fn token(html: &str) -> String {
    let marker = "name=\"authenticity_token\"";
    let start = html.find(marker).expect("page has a csrf token") + marker.len();
    let rest = &html[start..];
    let value = rest.find("value=\"").expect("token has a value") + 7;
    let rest = &rest[value..];
    let end = rest.find('"').expect("token value ends");
    rest[..end].to_string()
}

async fn sign_in(app: &Application) -> (String, String) {
    let name = cookie_name(app);
    let page = app.call(Request::get("/sessions/new")).await;
    assert_eq!(page.status, Status::OK, "sign-in page renders");
    assert!(
        page.body_string().contains("name=\"session[email]\""),
        "the form posts the controller's nested session fields"
    );
    let csrf = token(&page.body_string());
    let cookie = page
        .cookie(&name)
        .expect("sign-in page sets a session cookie")
        .to_string();
    let response = app
        .call(
            Request::post("/sessions")
                .header("cookie", format!("{name}={cookie}"))
                .form(format!(
                    "authenticity_token={csrf}&session[email]=admin%40example.com&session[password]=password"
                )),
        )
        .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "sign in failed: {}",
        response.body_string()
    );
    assert_eq!(response.location(), Some("/agents"));
    let cookie = response.cookie(&name).unwrap_or(cookie).to_string();
    // Sign-in regenerates the session id, so the pre-login token is dead.
    let page = app
        .call(Request::get("/agents/new").header("cookie", format!("{name}={cookie}")))
        .await;
    assert_eq!(
        page.status,
        Status::OK,
        "agent form renders: {}",
        page.body_string()
    );
    let csrf = token(&page.body_string());
    (csrf, cookie)
}

#[tokio::test]
async fn sign_in_reaches_the_empty_agent_list() {
    let app = app().await;
    assert_eq!(User::count(app.database()).await.unwrap(), 1);
    let (_, cookie) = sign_in(&app).await;
    let name = cookie_name(&app);
    let page = app
        .call(Request::get("/agents").header("cookie", format!("{name}={cookie}")))
        .await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("No agents yet"), "empty state rendered");
    assert!(body.contains("admin@example.com"), "layout names the user");
}

#[tokio::test]
async fn every_mounted_page_renders_with_a_real_layout() {
    let app = app().await;
    let (_, cookie) = sign_in(&app).await;
    let name = cookie_name(&app);
    for path in [
        "/agents",
        "/agents/new",
        "/events",
        "/logs",
        "/links",
        "/links/new",
        "/scenarios",
        "/scenarios/new",
    ] {
        let page = app
            .call(Request::get(path).header("cookie", format!("{name}={cookie}")))
            .await;
        assert_eq!(
            page.status,
            Status::OK,
            "{path} failed: {}",
            page.body_string()
        );
        let body = page.body_string();
        assert!(body.contains("Huginn"), "{path} did not use the layout");
        let empty_marker = match path {
            "/events" => Some("No events yet"),
            "/logs" => Some("No log lines yet"),
            "/links" => Some("No links yet"),
            "/scenarios" => Some("No scenarios yet"),
            _ => None,
        };
        if let Some(marker) = empty_marker {
            assert!(body.contains(marker), "{path} has no empty state: {body}");
        }
        if path == "/links" {
            assert!(
                body.contains("Create the first agent"),
                "a fresh install needs a route to its first agent: {body}"
            );
        }
    }
}

#[tokio::test]
async fn an_agent_is_created_and_bad_options_are_a_422() {
    let app = app().await;
    let (csrf, cookie) = sign_in(&app).await;
    let name = cookie_name(&app);
    let post = |body: String| {
        let cookie = cookie.clone();
        let name = name.clone();
        let app = &app;
        async move {
            app.call(
                Request::post("/agents")
                    .header("cookie", format!("{name}={cookie}"))
                    .form(body),
            )
            .await
        }
    };

    let valid_options = json!({
        "kind": "website",
        "url": "https://example.com/",
        "selectors": {"title": "h1"}
    })
    .to_string();
    let response = post(format!(
        "authenticity_token={csrf}&agent[name]=Example&agent[schedule]=hourly&agent[keep_events]=25&agent[options]={}",
        url_encode(&valid_options)
    ))
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "create failed: {}",
        response.body_string()
    );
    let saved = Agent::query(app.database())
        .where_eq("name", "Example")
        .first()
        .await
        .unwrap()
        .expect("agent was saved");
    assert_eq!(saved.kind, "website");
    assert_eq!(saved.schedule, "hourly");
    assert!(saved.next_run_at.is_some());

    let page = app
        .call(
            Request::get(format!("/agents/{}", saved.id.unwrap()))
                .header("cookie", format!("{name}={cookie}")),
        )
        .await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Example"));
    assert!(
        body.contains("Next run:"),
        "scheduled copy is missing: {body}"
    );
    assert!(
        body.contains("confirm('Delete this agent"),
        "delete needs a confirmation: {body}"
    );

    let response = post(format!(
        "authenticity_token={csrf}&agent[name]=Bad&agent[schedule]=hourly&agent[keep_events]=25&agent[options]={}",
        url_encode(r#"{"kind":"javascript"}"#)
    ))
    .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    assert!(response
        .body_string()
        .contains("website, rss, post, digest, trigger"));
}

#[tokio::test]
async fn every_detail_page_renders_with_rows() {
    let app = app().await;
    let (_, cookie) = sign_in(&app).await;
    let name = cookie_name(&app);
    let db = app.database();

    let mut source = Agent {
        user_id: 1,
        kind: "website".into(),
        name: "Watcher".into(),
        options: json!({"kind":"website","url":"https://example.com/","selectors":{"title":"h1"}}),
        schedule: "hourly".into(),
        keep_events: 10,
        ..Agent::default()
    };
    source.save(db).await.unwrap();
    let source_id = source.id.unwrap();
    let mut receiver = Agent {
        user_id: 1,
        kind: "trigger".into(),
        name: "Filter".into(),
        options: json!({"kind":"trigger","path":"title","op":"contains","value":"A"}),
        schedule: "never".into(),
        keep_events: 10,
        ..Agent::default()
    };
    receiver.save(db).await.unwrap();
    let receiver_id = receiver.id.unwrap();

    let mut event = Event {
        agent_id: source_id,
        payload: json!({"title":"A headline"}),
        created_at: iron::time::now_rfc3339(),
        ..Event::default()
    };
    event.save(db).await.unwrap();
    let event_id = event.id.unwrap();

    AgentLog {
        agent_id: source_id,
        level: "error".into(),
        message: "a sample failure".into(),
        created_at: iron::time::now_rfc3339(),
        ..AgentLog::default()
    }
    .save(db)
    .await
    .unwrap();

    let mut link = Link {
        source_id,
        receiver_id,
        ..Link::default()
    };
    link.save(db).await.unwrap();
    let link_id = link.id.unwrap();

    let mut scenario = Scenario {
        name: "Morning run".into(),
        description: Some("Two agents".into()),
        is_public: true,
        ..Scenario::default()
    };
    scenario.save(db).await.unwrap();
    let scenario_id = scenario.id.unwrap();
    ScenarioAgent {
        scenario_id,
        agent_id: source_id,
        ..ScenarioAgent::default()
    }
    .save(db)
    .await
    .unwrap();

    for path in [
        format!("/agents/{source_id}"),
        format!("/agents/{source_id}/edit"),
        format!("/agents/{receiver_id}"),
        format!("/events/{event_id}"),
        "/events?q=headline".to_string(),
        format!("/logs?agent_id={source_id}"),
        format!("/links/{link_id}"),
        format!("/links/{link_id}/edit"),
        format!("/scenarios/{scenario_id}"),
        format!("/scenarios/{scenario_id}/edit"),
    ] {
        let page = app
            .call(Request::get(&path).header("cookie", format!("{name}={cookie}")))
            .await;
        assert_eq!(
            page.status,
            Status::OK,
            "{path} failed: {}",
            page.body_string()
        );
        assert!(!page.body_string().is_empty());
        if path == format!("/agents/{source_id}") {
            assert!(
                page.body_string().contains("confirm('Delete this agent"),
                "agent delete needs a confirmation"
            );
        }
        if path == format!("/agents/{receiver_id}") {
            assert!(
                page.body_string()
                    .contains("Schedule: <strong>Never</strong>."),
                "never schedule copy is wrong: {}",
                page.body_string()
            );
            assert!(page.body_string().contains("Manual runs only."));
        }
        if path == format!("/events/{event_id}") {
            assert!(
                page.body_string().contains("confirm('Delete this event"),
                "event delete needs a confirmation"
            );
        }
        if path == format!("/links/{link_id}") {
            assert!(
                page.body_string().contains("confirm('Delete this link"),
                "link delete needs a confirmation"
            );
        }
        if path == format!("/scenarios/{scenario_id}") {
            assert!(
                page.body_string().contains("confirm('Delete this scenario"),
                "scenario delete needs a confirmation"
            );
            assert!(page.body_string().contains("Run scenario"));
        }
        if path == "/events?q=headline" {
            assert!(
                page.body_string().contains("A headline"),
                "search filtered to the match"
            );
        }
    }
}

fn url_encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            b' ' => "+".to_string(),
            other => format!("%{other:02X}"),
        })
        .collect()
}
