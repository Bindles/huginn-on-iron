//! Controller actions that enqueue work and change session state.

use huginn::models::{Agent, Link, Scenario, ScenarioAgent};
use iron::prelude::*;
use iron::session::SessionStore;
use serde_json::json;

fn cookie_name(app: &Application) -> String {
    SessionStore::from_config(app.config())
        .cookie_name()
        .to_string()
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
    let csrf = token(&page.body_string());
    let cookie = page.cookie(&name).unwrap().to_string();
    let response = app
        .call(
            Request::post("/sessions")
                .header("cookie", format!("{name}={cookie}"))
                .form(format!(
                    "authenticity_token={csrf}&session[email]=admin%40example.com&session[password]=password"
                )),
        )
        .await;
    assert_eq!(response.status, Status::FOUND);
    let cookie = response.cookie(&name).unwrap_or(cookie).to_string();
    let page = app
        .call(Request::get("/agents/new").header("cookie", format!("{name}={cookie}")))
        .await;
    let csrf = token(&page.body_string());
    (csrf, cookie)
}

async fn post(app: &Application, path: &str, cookie: &str, csrf: &str, body: &str) -> Response {
    let name = cookie_name(app);
    app.call(
        Request::post(path)
            .header("cookie", format!("{name}={cookie}"))
            .form(format!("authenticity_token={csrf}&{body}")),
    )
    .await
}

#[tokio::test]
async fn run_toggle_scenario_and_sign_out_use_the_real_routes() {
    let app = huginn::build_in_memory(Environment::Test).unwrap();
    huginn::prepare(&app).await.unwrap();
    let (csrf, cookie) = sign_in(&app).await;

    let mut agent = Agent {
        user_id: 1,
        kind: "website".into(),
        name: "Action test".into(),
        options: json!({"kind":"website","url":"https://example.com/","selectors":{"title":"h1"}}),
        schedule: "hourly".into(),
        next_run_at: Some(iron::time::now_rfc3339()),
        keep_events: 10,
        ..Agent::default()
    };
    agent.save(app.database()).await.unwrap();
    let agent_id = agent.id.unwrap();

    let response = post(&app, &format!("/agents/{agent_id}/run"), &cookie, &csrf, "").await;
    assert_eq!(response.status, Status::FOUND, "{}", response.body_string());
    let queue = huginn::runtime::queue().unwrap();
    assert_eq!(queue.len("agents"), 1, "run now enqueued one job");

    let response = post(
        &app,
        &format!("/agents/{agent_id}/toggle"),
        &cookie,
        &csrf,
        "",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert!(
        Agent::find(app.database(), agent_id)
            .await
            .unwrap()
            .is_disabled
    );

    let response = post(
        &app,
        &format!("/agents/{agent_id}"),
        &cookie,
        &csrf,
        &format!("_method=patch&agent[name]=Renamed&agent[schedule]=daily&agent[keep_events]=10&agent[options]={}",
            url_encode(&json!({"kind":"website","url":"https://example.com/","selectors":{"title":"h1"}}).to_string())),
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(
        Agent::find(app.database(), agent_id).await.unwrap().name,
        "Renamed"
    );

    let mut receiver = Agent {
        user_id: 1,
        kind: "trigger".into(),
        name: "Action receiver".into(),
        options: json!({"kind":"trigger","path":"title","op":"eq","value":"x"}),
        schedule: "never".into(),
        keep_events: 10,
        ..Agent::default()
    };
    receiver.save(app.database()).await.unwrap();
    let receiver_id = receiver.id.unwrap();

    let link_body = format!("link[source_id]={agent_id}&link[receiver_id]={receiver_id}");
    let response = post(&app, "/links", &cookie, &csrf, &link_body).await;
    assert_eq!(response.status, Status::FOUND, "{}", response.body_string());
    let links = Link::query(app.database()).all().await.unwrap();
    assert_eq!(links.len(), 1);
    let link_id = links[0].id.unwrap();
    let duplicate = post(&app, "/links", &cookie, &csrf, &link_body).await;
    assert_eq!(duplicate.status, Status::UNPROCESSABLE_ENTITY);

    let response = post(
        &app,
        &format!("/links/{link_id}"),
        &cookie,
        &csrf,
        &format!("_method=patch&{link_body}"),
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "link update: {}",
        response.body_string()
    );
    let response = post(
        &app,
        &format!("/links/{link_id}"),
        &cookie,
        &csrf,
        "_method=delete",
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "link delete: {}",
        response.body_string()
    );
    assert_eq!(Link::count(app.database()).await.unwrap(), 0);

    let response = post(
        &app,
        "/scenarios",
        &cookie,
        &csrf,
        &format!("scenario[name]=Action scenario&scenario[description]=two&scenario[is_public]=1&scenario[agent_ids][]={agent_id}&scenario[agent_ids][]={receiver_id}"),
    )
    .await;
    assert_eq!(response.status, Status::FOUND, "{}", response.body_string());
    let scenario = Scenario::query(app.database())
        .first()
        .await
        .unwrap()
        .unwrap();
    let scenario_id = scenario.id.unwrap();
    let members = ScenarioAgent::query(app.database()).all().await.unwrap();
    assert_eq!(members.len(), 2);
    let response = post(
        &app,
        &format!("/scenarios/{scenario_id}/run"),
        &cookie,
        &csrf,
        "",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(queue.len("agents"), 3, "scenario run queued both members");

    let response = post(
        &app,
        &format!("/scenarios/{scenario_id}"),
        &cookie,
        &csrf,
        &format!("_method=patch&scenario[name]=Updated scenario&scenario[description]=one&scenario[is_public]=1&scenario[agent_ids][]={receiver_id}"),
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "scenario update: {}",
        response.body_string()
    );
    let members = ScenarioAgent::query(app.database()).all().await.unwrap();
    assert_eq!(members.len(), 1, "update replaced the membership");
    assert_eq!(members[0].agent_id, receiver_id);

    for (source_id, receiver_id) in [(agent_id, receiver_id), (receiver_id, agent_id)] {
        Link {
            source_id,
            receiver_id,
            ..Link::default()
        }
        .save(app.database())
        .await
        .unwrap();
    }
    assert_eq!(Link::count(app.database()).await.unwrap(), 2);

    let response = post(
        &app,
        &format!("/agents/{agent_id}"),
        &cookie,
        &csrf,
        "_method=delete",
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "delete: {}",
        response.body_string()
    );
    assert!(Agent::find(app.database(), agent_id).await.is_err());
    assert_eq!(
        Link::count(app.database()).await.unwrap(),
        0,
        "agent delete removes links on both ends"
    );

    let response = app
        .call(
            Request::post("/sessions/sign_out")
                .header("cookie", format!("{}={cookie}", cookie_name(&app)))
                .form(format!("authenticity_token={csrf}&_method=delete")),
        )
        .await;
    assert_eq!(response.status, Status::FOUND);
    let page = app
        .call(Request::get("/agents").header("cookie", format!("{}={cookie}", cookie_name(&app))))
        .await;
    assert_eq!(page.status, Status::FOUND);
    assert_eq!(page.location(), Some("/sessions/new"));
}
