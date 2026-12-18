//! End-to-end checks through the real router, controllers, ORM and views.

use iron::prelude::*;
use iron::session::SessionStore;
use lobsters::models::{Comment, Flag, Invitation, SavedStory, Story, Tag, Tagging, User, Vote};
use serde_json::json;

async fn app() -> Application {
    let app = lobsters::build_in_memory(Environment::Test).unwrap();
    lobsters::prepare(&app).await.unwrap();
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

async fn get_page(app: &Application, cookie: &str, path: &str) -> Response {
    let name = cookie_name(app);
    app.call(Request::get(path).header("cookie", format!("{name}={cookie}")))
        .await
}

async fn submit(app: &Application, cookie: &str, csrf: &str, path: &str, body: &str) -> Response {
    let name = cookie_name(app);
    app.call(
        Request::post(path)
            .header("cookie", format!("{name}={cookie}"))
            .form(format!("authenticity_token={csrf}&{body}")),
    )
    .await
}

async fn sign_up(
    app: &Application,
    username: &str,
    email: &str,
    password: &str,
    invite: Option<&str>,
) -> (String, String, i64) {
    let name = cookie_name(app);
    let page = app.call(Request::get("/signup")).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let csrf = token(&page.body_string());
    let cookie = page
        .cookie(&name)
        .expect("signup sets a session")
        .to_string();
    let mut body = format!(
        "authenticity_token={csrf}&user[username]={}&user[email]={}&user[password]={}&user[password_confirmation]={}",
        url_encode(username),
        url_encode(email),
        url_encode(password),
        url_encode(password),
    );
    if let Some(code) = invite {
        body.push_str(&format!("&invite_code={}", url_encode(code)));
    }
    let response = app
        .call(
            Request::post("/signup")
                .header("cookie", format!("{name}={cookie}"))
                .form(body),
        )
        .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "sign up failed: {}",
        response.body_string()
    );
    assert_eq!(response.location(), Some("/"));
    let cookie = response.cookie(&name).unwrap_or(cookie).to_string();
    let page = get_page(app, &cookie, "/stories/new").await;
    assert_eq!(
        page.status,
        Status::OK,
        "signed-in page failed: {}",
        page.body_string()
    );
    let csrf = token(&page.body_string());
    let user = User::query(app.database())
        .where_eq("username", username)
        .first()
        .await
        .unwrap()
        .expect("the user was saved");
    (cookie, csrf, user.id.unwrap())
}

async fn sign_in(app: &Application, email: &str, password: &str) -> (String, String) {
    let name = cookie_name(app);
    let page = app.call(Request::get("/sessions/new")).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let csrf = token(&page.body_string());
    let cookie = page
        .cookie(&name)
        .expect("sign-in sets a session")
        .to_string();
    let response = app
        .call(
            Request::post("/sessions")
                .header("cookie", format!("{name}={cookie}"))
                .form(format!(
                    "authenticity_token={csrf}&session[email]={}&session[password]={}",
                    url_encode(email),
                    url_encode(password)
                )),
        )
        .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "sign in failed: {}",
        response.body_string()
    );
    let cookie = response.cookie(&name).unwrap_or(cookie).to_string();
    let page = get_page(app, &cookie, "/stories/new").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let csrf = token(&page.body_string());
    (cookie, csrf)
}

async fn create_story(
    app: &Application,
    cookie: &str,
    csrf: &str,
    title: &str,
    url: &str,
    description: &str,
    tags: &str,
) -> Response {
    submit(
        app,
        cookie,
        csrf,
        "/stories",
        &format!(
            "story[title]={}&story[url]={}&story[description]={}&story[tags_string]={}",
            url_encode(title),
            url_encode(url),
            url_encode(description),
            url_encode(tags),
        ),
    )
    .await
}

#[tokio::test]
async fn sign_up_settings_and_sign_in_round_trip() {
    let app = app().await;
    let (cookie, csrf, user_id) =
        sign_up(&app, "ada", "ada@example.com", "password123", None).await;
    let db = app.database();

    let profile = User::find(db, user_id).await.unwrap();
    assert!(profile.is_admin, "the first account is the admin");
    assert!(profile.is_moderator, "the first account moderates");
    assert!(lobsters::auth::verify_password(
        "password123",
        &profile.password_digest
    ));

    let page = get_page(&app, &cookie, "/").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Hottest stories"));
    assert!(body.contains("ada"));
    assert!(body.contains("No stories yet"));

    let page = get_page(&app, &cookie, &format!("/users/{user_id}")).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("ada"));
    assert!(body.contains("0 karma"));
    assert!(body.contains("Edit settings"));

    let page = get_page(&app, &cookie, &format!("/users/{user_id}/edit")).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    assert!(page.body_string().contains("ada@example.com"));

    let response = submit(
        &app,
        &cookie,
        &csrf,
        &format!("/users/{user_id}"),
        &format!(
            "_method=patch&user[email]={}&user[about]={}&user[email_notifications]=1&user[password]={}&user[password_confirmation]={}",
            url_encode("ada@new.example"),
            url_encode("Loves links and Rust"),
            url_encode("newpassword"),
            url_encode("newpassword"),
        ),
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "settings failed: {}",
        response.body_string()
    );
    let updated = User::find(db, user_id).await.unwrap();
    assert_eq!(updated.email, "ada@new.example");
    assert_eq!(updated.about, "Loves links and Rust");
    assert!(updated.email_notifications);

    let page = get_page(&app, &cookie, &format!("/users/{user_id}")).await;
    assert!(page.body_string().contains("Loves links and Rust"));

    let response = submit(&app, &cookie, &csrf, "/sessions/sign_out", "_method=delete").await;
    assert_eq!(response.status, Status::FOUND);
    let page = get_page(&app, &cookie, "/stories/new").await;
    assert_eq!(page.status, Status::FOUND);
    assert_eq!(page.location(), Some("/sessions/new"));

    // The old password is refused; the new one signs in.
    let name = cookie_name(&app);
    let page = app.call(Request::get("/sessions/new")).await;
    let login_csrf = token(&page.body_string());
    let login_cookie = page.cookie(&name).unwrap().to_string();
    let response = app
        .call(
            Request::post("/sessions")
                .header("cookie", format!("{name}={login_cookie}"))
                .form(format!(
                    "authenticity_token={login_csrf}&session[email]={}&session[password]={}",
                    url_encode("ada@new.example"),
                    url_encode("password123")
                )),
        )
        .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    assert!(response.body_string().contains("incorrect"));

    let (cookie, _) = sign_in(&app, "ada@new.example", "newpassword").await;
    let page = get_page(&app, &cookie, "/").await;
    assert!(page.body_string().contains("ada"));

    // A duplicate sign-up is a 422 that names the taken fields.
    let page = app.call(Request::get("/signup")).await;
    let signup_csrf = token(&page.body_string());
    let signup_cookie = page.cookie(&name).unwrap().to_string();
    let response = app
        .call(
            Request::post("/signup")
                .header("cookie", format!("{name}={signup_cookie}"))
                .form(format!(
                    "authenticity_token={signup_csrf}&user[username]=ada&user[email]=ada%40new.example&user[password]=password123&user[password_confirmation]=password123"
                )),
        )
        .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    let body = response.body_string();
    assert!(body.contains("has already been taken"), "{body}");
}

#[tokio::test]
async fn submit_story_vote_save_tags_search_and_edit() {
    let app = app().await;
    let db = app.database();
    let (alice_cookie, alice_csrf, alice_id) =
        sign_up(&app, "alice", "alice@example.com", "password123", None).await;
    let (bob_cookie, bob_csrf, _bob_id) =
        sign_up(&app, "bob", "bob@example.com", "password123", None).await;

    let response = create_story(
        &app,
        &alice_cookie,
        &alice_csrf,
        "Rust on iron",
        "https://example.com/rust",
        "A clean port.",
        "rust web",
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "submit failed: {}",
        response.body_string()
    );
    let story = Story::query(db)
        .where_eq("title", "Rust on iron")
        .first()
        .await
        .unwrap()
        .unwrap();
    let story_id = story.id.unwrap();
    assert!(!story.short_id.is_empty());
    assert_eq!(
        response.location(),
        Some(format!("/s/{}", story.short_id).as_str())
    );
    let tags: Vec<Tag> = db
        .has_many_through::<Tagging, Tag>("story_id", story_id, "tag_id")
        .await
        .unwrap();
    let mut tag_names: Vec<String> = tags.iter().map(|tag| tag.name.clone()).collect();
    tag_names.sort();
    assert_eq!(tag_names, vec!["rust", "web"]);

    let page = get_page(&app, &alice_cookie, "/stories/newest").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Rust on iron"));
    assert!(body.contains("alice"));
    assert!(body.contains("#rust"));
    assert!(body.contains("#web"));

    // The short path is public and has the story body.
    let page = app
        .call(Request::get(format!("/s/{}", story.short_id)))
        .await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Rust on iron"));
    assert!(body.contains("A clean port."));
    assert!(body.contains("Sign in to vote"));

    let page = app.call(Request::get(format!("/stories/{story_id}"))).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    assert!(page.body_string().contains("Rust on iron"));

    // Bob upvotes; score, hotness and alice's karma change.
    let response = submit(
        &app,
        &bob_cookie,
        &bob_csrf,
        &format!("/stories/{story_id}/upvote"),
        "",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(
        response.location(),
        Some(format!("/s/{}", story.short_id).as_str())
    );
    let voted = Story::find(db, story_id).await.unwrap();
    assert_eq!((voted.score, voted.upvotes, voted.downvotes), (1, 1, 0));
    assert!(voted.hotness > 0.0);
    assert_eq!(User::find(db, alice_id).await.unwrap().karma, 1);

    let page = get_page(&app, &bob_cookie, &format!("/s/{}", story.short_id)).await;
    let body = page.body_string();
    assert!(body.contains("Unvote"), "{body}");
    assert!(body.contains("1 point"), "{body}");

    let response = submit(
        &app,
        &bob_cookie,
        &bob_csrf,
        &format!("/stories/{story_id}/save"),
        "",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(SavedStory::count(db).await.unwrap(), 1);
    let page = get_page(&app, &bob_cookie, &format!("/s/{}", story.short_id)).await;
    assert!(page.body_string().contains("Unsave"));
    let response = submit(
        &app,
        &bob_cookie,
        &bob_csrf,
        &format!("/stories/{story_id}/unsave"),
        "",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(SavedStory::count(db).await.unwrap(), 0);

    let response = create_story(
        &app,
        &alice_cookie,
        &alice_csrf,
        "Ask about editors",
        "",
        "What do you use?",
        "ask",
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "text post failed: {}",
        response.body_string()
    );
    let second = Story::query(db)
        .where_eq("title", "Ask about editors")
        .first()
        .await
        .unwrap()
        .unwrap();
    assert!(second.url.is_none());

    let page = get_page(&app, &bob_cookie, "/stories?tag=rust").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Rust on iron"));
    assert!(!body.contains("Ask about editors"));

    let rust = Tag::query(db)
        .where_eq("name", "rust")
        .first()
        .await
        .unwrap()
        .unwrap();
    let page = get_page(&app, &bob_cookie, &format!("/tags/{}", rust.id.unwrap())).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    assert!(page.body_string().contains("Rust on iron"));

    let page = get_page(&app, &bob_cookie, "/tags").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("#rust"));
    assert!(body.contains("Tags"));

    let page = get_page(&app, &bob_cookie, "/stories?tag=nope").await;
    assert_eq!(page.status, Status::OK);
    assert!(page.body_string().contains("No stories with this tag"));

    let page = get_page(&app, &bob_cookie, "/search?q=iron").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Rust on iron"));
    assert!(!body.contains("Ask about editors"));

    let page = get_page(&app, &bob_cookie, "/search?q=zzzz").await;
    assert_eq!(page.status, Status::OK);
    assert!(page.body_string().contains("No matching stories"));

    // The author edits the story; tags are replaced. Bob cannot edit or delete.
    let response = submit(
        &app,
        &alice_cookie,
        &alice_csrf,
        &format!("/stories/{story_id}"),
        &format!(
            "_method=patch&story[title]={}&story[url]={}&story[description]={}&story[tags_string]={}",
            url_encode("Rust on iron updated"),
            url_encode("https://example.com/rust"),
            url_encode("A cleaner port."),
            url_encode("rust"),
        ),
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "edit failed: {}",
        response.body_string()
    );
    let updated = Story::find(db, story_id).await.unwrap();
    assert_eq!(updated.title, "Rust on iron updated");
    let tags: Vec<Tag> = db
        .has_many_through::<Tagging, Tag>("story_id", story_id, "tag_id")
        .await
        .unwrap();
    assert_eq!(tags.len(), 1);
    assert_eq!(tags[0].name, "rust");

    let page = get_page(&app, &alice_cookie, &format!("/stories/{story_id}/edit")).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Rust on iron updated"));
    assert!(body.contains("value=\"rust\""));

    let response = submit(
        &app,
        &bob_cookie,
        &bob_csrf,
        &format!("/stories/{story_id}"),
        &format!(
            "_method=patch&story[title]={}&story[url]=&story[description]=x&story[tags_string]=",
            url_encode("Hijacked")
        ),
    )
    .await;
    assert_eq!(response.status, Status::FORBIDDEN);
    assert!(response.body_string().contains("Not allowed"));
    let response = submit(
        &app,
        &bob_cookie,
        &bob_csrf,
        &format!("/stories/{story_id}"),
        "_method=delete",
    )
    .await;
    assert_eq!(response.status, Status::FORBIDDEN);

    // Empty and bad submissions return 422 with field messages.
    let response = create_story(&app, &alice_cookie, &alice_csrf, "", "", "", "").await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    let body = response.body_string();
    assert!(body.contains("title"));
    assert!(body.contains("Add a link"));

    let response = create_story(
        &app,
        &alice_cookie,
        &alice_csrf,
        "Bad URL",
        "ftp://example.com/file",
        "",
        "web",
    )
    .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    assert!(response.body_string().contains("http or https"));

    let response = create_story(
        &app,
        &alice_cookie,
        &alice_csrf,
        "Bad tag",
        "https://example.com/ok",
        "",
        "bad!tag",
    )
    .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    assert!(response.body_string().contains("not a valid tag"));

    let response = submit(
        &app,
        &alice_cookie,
        &alice_csrf,
        &format!("/stories/{}", second.id.unwrap()),
        "_method=delete",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(Story::count(db).await.unwrap(), 1);
}

#[tokio::test]
async fn threaded_comments_votes_edits_and_soft_delete() {
    let app = app().await;
    let db = app.database();
    let (alice_cookie, alice_csrf, _alice_id) =
        sign_up(&app, "alice", "alice@example.com", "password123", None).await;
    let (bob_cookie, bob_csrf, bob_id) =
        sign_up(&app, "bob", "bob@example.com", "password123", None).await;

    let response = create_story(
        &app,
        &alice_cookie,
        &alice_csrf,
        "Ask: best editor",
        "",
        "What do you use every day?",
        "ask",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let story = Story::query(db)
        .where_eq("title", "Ask: best editor")
        .first()
        .await
        .unwrap()
        .unwrap();
    let story_id = story.id.unwrap();

    let response = submit(
        &app,
        &bob_cookie,
        &bob_csrf,
        &format!("/stories/{story_id}/comments"),
        &format!(
            "comment[body]={}&comment[parent_comment_id]=",
            url_encode("Try helix")
        ),
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "comment failed: {}",
        response.body_string()
    );
    let first = Comment::query(db)
        .where_eq("story_id", story_id)
        .first()
        .await
        .unwrap()
        .unwrap();
    let first_id = first.id.unwrap();
    assert_eq!(first.body, "Try helix");
    assert_eq!(Story::find(db, story_id).await.unwrap().comments_count, 1);

    let response = submit(
        &app,
        &alice_cookie,
        &alice_csrf,
        &format!("/stories/{story_id}/comments"),
        &format!(
            "comment[body]={}&comment[parent_comment_id]={first_id}",
            url_encode("vim for me")
        ),
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "reply failed: {}",
        response.body_string()
    );
    assert_eq!(
        Comment::query(db)
            .where_eq("story_id", story_id)
            .count()
            .await
            .unwrap(),
        2
    );
    assert_eq!(Story::find(db, story_id).await.unwrap().comments_count, 2);

    let page = get_page(&app, &alice_cookie, &format!("/s/{}", story.short_id)).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Try helix"), "{body}");
    assert!(body.contains("vim for me"), "{body}");
    assert!(body.contains("Try helix"));
    assert!(
        body.contains("class=\"comment-children\""),
        "the reply is nested under its parent: {body}"
    );

    let response = submit(
        &app,
        &alice_cookie,
        &alice_csrf,
        &format!("/comments/{first_id}/upvote"),
        "",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let voted = Comment::find(db, first_id).await.unwrap();
    assert_eq!(voted.score, 1);
    assert_eq!(voted.upvotes, 1);
    assert_eq!(User::find(db, bob_id).await.unwrap().karma, 1);
    let page = get_page(&app, &alice_cookie, &format!("/s/{}", story.short_id)).await;
    let body = page.body_string();
    assert!(body.contains("Unvote"));
    assert!(body.contains("1 point"));

    let response = submit(
        &app,
        &alice_cookie,
        &alice_csrf,
        &format!("/comments/{first_id}/unvote"),
        "",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(Comment::find(db, first_id).await.unwrap().score, 0);
    assert_eq!(User::find(db, bob_id).await.unwrap().karma, 0);

    let response = submit(
        &app,
        &bob_cookie,
        &bob_csrf,
        &format!("/stories/{story_id}/comments/{first_id}"),
        &format!(
            "_method=patch&comment[body]={}",
            url_encode("Try helix now")
        ),
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "comment edit failed: {}",
        response.body_string()
    );
    assert_eq!(
        Comment::find(db, first_id).await.unwrap().body,
        "Try helix now"
    );

    let page = get_page(
        &app,
        &bob_cookie,
        &format!("/stories/{story_id}/comments/{first_id}/edit"),
    )
    .await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    assert!(page.body_string().contains("Try helix now"));

    let response = submit(
        &app,
        &bob_cookie,
        &bob_csrf,
        &format!("/stories/{story_id}/comments/{first_id}"),
        "_method=delete",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let deleted = Comment::find(db, first_id).await.unwrap();
    assert!(deleted.is_deleted);
    let page = get_page(&app, &alice_cookie, &format!("/s/{}", story.short_id)).await;
    let body = page.body_string();
    assert!(body.contains("[deleted]"), "{body}");
    assert!(
        body.contains("vim for me"),
        "the child stays visible: {body}"
    );

    let response = submit(
        &app,
        &bob_cookie,
        &bob_csrf,
        &format!("/stories/{story_id}/comments"),
        "comment[body]=&comment[parent_comment_id]=",
    )
    .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    let body = response.body_string();
    assert!(body.contains("can&#39;t be blank"), "{body}");

    let response = submit(
        &app,
        &bob_cookie,
        &bob_csrf,
        &format!("/stories/{story_id}/comments"),
        "comment[body]=orphan&comment[parent_comment_id]=99999",
    )
    .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    assert!(response.body_string().contains("parent_comment_id"));
    assert_eq!(
        Comment::count(db).await.unwrap(),
        2,
        "invalid comments were not saved"
    );

    // Deleting the story later clears comment votes and flags as well as the
    // story's own rows.
    let reply = Comment::query(db)
        .where_eq("body", "vim for me")
        .first()
        .await
        .unwrap()
        .unwrap();
    let reply_id = reply.id.unwrap();
    let response = submit(
        &app,
        &bob_cookie,
        &bob_csrf,
        &format!("/comments/{reply_id}/upvote"),
        "",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let response = submit(
        &app,
        &bob_cookie,
        &bob_csrf,
        &format!("/comments/{reply_id}/flag"),
        &format!("reason={}", url_encode("off topic")),
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(Vote::count(db).await.unwrap(), 1);
    assert_eq!(Flag::count(db).await.unwrap(), 1);

    let response = submit(
        &app,
        &alice_cookie,
        &alice_csrf,
        &format!("/stories/{story_id}"),
        "_method=delete",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(Story::count(db).await.unwrap(), 0);
    assert_eq!(Comment::count(db).await.unwrap(), 0);
    assert_eq!(Vote::count(db).await.unwrap(), 0);
    assert_eq!(Flag::count(db).await.unwrap(), 0);
    assert_eq!(Tagging::count(db).await.unwrap(), 0);
}

#[tokio::test]
async fn invitations_flags_and_moderator_queue() {
    let app = app().await;
    let db = app.database();
    let (alice_cookie, alice_csrf, _alice_id) =
        sign_up(&app, "alice", "alice@example.com", "password123", None).await;
    let (bob_cookie, bob_csrf, _bob_id) =
        sign_up(&app, "bob", "bob@example.com", "password123", None).await;

    let response = create_story(
        &app,
        &alice_cookie,
        &alice_csrf,
        "Flagged link",
        "https://example.com/flagged",
        "",
        "news",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let story = Story::query(db)
        .where_eq("title", "Flagged link")
        .first()
        .await
        .unwrap()
        .unwrap();
    let story_id = story.id.unwrap();

    let response = submit(
        &app,
        &bob_cookie,
        &bob_csrf,
        &format!("/stories/{story_id}/comments"),
        "comment[body]=rude+reply&comment[parent_comment_id]=",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let comment = Comment::query(db)
        .where_eq("story_id", story_id)
        .first()
        .await
        .unwrap()
        .unwrap();
    let comment_id = comment.id.unwrap();

    let response = submit(
        &app,
        &alice_cookie,
        &alice_csrf,
        "/invitations",
        "invitation[email]=carol%40example.com",
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "invitation failed: {}",
        response.body_string()
    );
    let invitation = Invitation::query(db).first().await.unwrap().unwrap();
    assert_eq!(invitation.email.as_deref(), Some("carol@example.com"));
    let code = invitation.code.clone();
    let page = get_page(&app, &alice_cookie, "/invitations").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains(&code));
    assert!(body.contains(&format!("/signup?invite={code}")));

    let (_carol_cookie, _carol_csrf, carol_id) = sign_up(
        &app,
        "carol",
        "carol@example.com",
        "password123",
        Some(&code),
    )
    .await;
    let carol = User::find(db, carol_id).await.unwrap();
    assert!(!carol.is_admin);
    assert!(!carol.is_moderator);
    let used = Invitation::query(db)
        .where_eq("code", code.clone())
        .first()
        .await
        .unwrap()
        .unwrap();
    assert!(used.accepted_at.is_some());

    let response = submit(
        &app,
        &bob_cookie,
        &bob_csrf,
        &format!("/stories/{story_id}/flag"),
        &format!("reason={}", url_encode("spam link")),
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let _ = submit(
        &app,
        &bob_cookie,
        &bob_csrf,
        &format!("/stories/{story_id}/flag"),
        &format!("reason={}", url_encode("spam link again")),
    )
    .await;
    let response = submit(
        &app,
        &bob_cookie,
        &bob_csrf,
        &format!("/comments/{comment_id}/flag"),
        &format!("reason={}", url_encode("rude")),
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(Flag::count(db).await.unwrap(), 2);

    let page = get_page(&app, &bob_cookie, "/moderator/moderations").await;
    assert_eq!(page.status, Status::FORBIDDEN);
    assert!(page.body_string().contains("Not allowed"));

    let page = get_page(&app, &alice_cookie, "/moderator/moderations").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Flagged link"));
    assert!(body.contains("spam link"));
    assert!(body.contains("rude"));
    assert!(body.contains("Approve"));
    assert!(body.contains("Remove"));

    let story_flag = Flag::query(db)
        .where_eq("story_id", story_id)
        .first()
        .await
        .unwrap()
        .unwrap();
    let comment_flag = Flag::query(db)
        .where_eq("comment_id", comment_id)
        .first()
        .await
        .unwrap()
        .unwrap();
    // Approve the comment flag first: the comment stays and one flag remains.
    let response = submit(
        &app,
        &alice_cookie,
        &alice_csrf,
        &format!("/moderator/moderations/{}", comment_flag.id.unwrap()),
        "_method=patch&decision=approve",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(Flag::count(db).await.unwrap(), 1);
    assert!(!Comment::find(db, comment_id).await.unwrap().is_deleted);

    // Remove the story: it leaves lists and public view, and its flags clear.
    let response = submit(
        &app,
        &alice_cookie,
        &alice_csrf,
        &format!("/moderator/moderations/{}", story_flag.id.unwrap()),
        "_method=patch&decision=remove",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert!(Story::find(db, story_id).await.unwrap().is_moderated);
    assert_eq!(
        Flag::query(db)
            .where_eq("story_id", story_id)
            .count()
            .await
            .unwrap(),
        0
    );
    assert_eq!(Flag::count(db).await.unwrap(), 0);

    let page = get_page(&app, &alice_cookie, "/stories/newest").await;
    assert_eq!(page.status, Status::OK);
    assert!(!page.body_string().contains("Flagged link"));
    let public_page = app
        .call(Request::get(format!("/s/{}", story.short_id)))
        .await;
    assert_eq!(public_page.status, Status::NOT_FOUND);
    let page = get_page(&app, &alice_cookie, &format!("/s/{}", story.short_id)).await;
    assert_eq!(page.status, Status::OK);
    assert!(page.body_string().contains("removed this story"));

    let page = get_page(&app, &alice_cookie, "/moderator/moderations").await;
    assert_eq!(page.status, Status::OK);
    assert!(page.body_string().contains("queue is clear"));

    // A used invitation code is rejected on sign-up.
    let name = cookie_name(&app);
    let page = app.call(Request::get("/signup")).await;
    let signup_csrf = token(&page.body_string());
    let signup_cookie = page.cookie(&name).unwrap().to_string();
    let response = app
        .call(
            Request::post("/signup")
                .header("cookie", format!("{name}={signup_cookie}"))
                .form(format!(
                    "authenticity_token={signup_csrf}&user[username]=dave&user[email]=dave%40example.com&user[password]=password123&user[password_confirmation]=password123&invite_code={code}"
                )),
        )
        .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    assert!(response.body_string().contains("unused invitation"));
}

#[tokio::test]
async fn newest_news_pages_by_twenty_five_with_stable_order() {
    let app = app().await;
    let db = app.database();
    let (_cookie, _csrf, user_id) =
        sign_up(&app, "pager", "pager@example.com", "password123", None).await;
    let now = iron::time::now_rfc3339();
    for number in 1..=27 {
        let mut story = Story {
            user_id,
            title: format!("Paged story {number:02}"),
            url: Some(format!("https://example.com/{number}")),
            short_id: format!("page{number:02}"),
            created_at: now.clone(),
            updated_at: now.clone(),
            ..Story::default()
        };
        story.save(db).await.unwrap();
    }
    let mut hidden = Story {
        user_id,
        title: "Hidden story".into(),
        url: Some("https://example.com/hidden".into()),
        short_id: "hidden1".into(),
        is_moderated: true,
        created_at: now.clone(),
        updated_at: now,
        ..Story::default()
    };
    hidden.save(db).await.unwrap();

    let page = app.call(Request::get("/stories/newest")).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("27 stories"), "{body}");
    assert!(body.contains("Paged story 27"));
    assert!(
        !body.contains("Paged story 02"),
        "page 1 holds the newest 25 rows"
    );
    assert!(!body.contains("Hidden story"));
    assert!(body.contains("page=2"), "the next link keeps the page URL");
    assert!(body.contains("Next →"));

    let page = app.call(Request::get("/stories/newest?page=2")).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Page 2 of 2"));
    assert!(body.contains("Paged story 02"));
    assert!(body.contains("Paged story 01"));
    assert!(!body.contains("Paged story 27"));
    assert!(body.contains("← Previous"));
    assert!(!body.contains("Next →"));
}

#[tokio::test]
async fn public_pages_mount_and_protected_pages_ask_for_sign_in() {
    let app = app().await;
    for path in [
        "/",
        "/stories",
        "/stories/newest",
        "/stories/recent",
        "/tags",
        "/search",
        "/sessions/new",
        "/signup",
    ] {
        let page = app.call(Request::get(path)).await;
        assert_eq!(page.status, Status::OK, "{path}: {}", page.body_string());
        let body = page.body_string();
        assert!(body.contains("Lobsters"), "{path} did not use the layout");
    }
    for path in ["/stories/new", "/invitations", "/moderator/moderations"] {
        let page = app.call(Request::get(path)).await;
        assert_eq!(page.status, Status::FOUND, "{path}");
        assert_eq!(page.location(), Some("/sessions/new"), "{path}");
    }
    for path in ["/stories/9999", "/s/missing", "/tags/9999"] {
        let page = app.call(Request::get(path)).await;
        assert_eq!(
            page.status,
            Status::NOT_FOUND,
            "{path}: {}",
            page.body_string()
        );
        assert!(page.body_string().contains("Not found"));
    }

    // Anonymous tag directory lists the seeded tags.
    let page = app.call(Request::get("/tags")).await;
    assert!(page.body_string().contains("#rust"));
    assert!(page.body_string().contains("5 tags"));

    let (cookie, _csrf, user_id) =
        sign_up(&app, "pages", "pages@example.com", "password123", None).await;
    let rust = Tag::query(app.database())
        .where_eq("name", "rust")
        .first()
        .await
        .unwrap()
        .unwrap();
    for path in [
        format!("/users/{user_id}"),
        format!("/users/{user_id}/edit"),
        "/stories/new".to_string(),
        "/invitations".to_string(),
        "/moderator/moderations".to_string(),
        "/search?q=rust".to_string(),
        format!("/tags/{}", rust.id.unwrap()),
    ] {
        let page = get_page(&app, &cookie, &path).await;
        assert_eq!(page.status, Status::OK, "{path}: {}", page.body_string());
    }

    let page = get_page(&app, &cookie, "/search?q=rust").await;
    assert!(page.body_string().contains("0 stories matching"));
    let page = get_page(&app, &cookie, "/moderator/moderations").await;
    assert!(page.body_string().contains("The queue is clear"));
}

#[tokio::test]
async fn the_seeded_catalog_and_schema_are_ready() {
    let app = app().await;
    assert_eq!(Tag::count(app.database()).await.unwrap(), 5);
    let tags = Tag::query(app.database())
        .order_asc("name")
        .all()
        .await
        .unwrap();
    let names: Vec<&str> = tags.iter().map(|tag| tag.name.as_str()).collect();
    assert_eq!(names, vec!["ask", "news", "programming", "rust", "web"]);
    let json = json!({"ok": true});
    assert_eq!(json["ok"], true);
}
