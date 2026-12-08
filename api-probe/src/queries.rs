//! Query, association and transaction shapes, compiled and (in `queries_*`
//! tests) run against the in-memory adapter.

use std::collections::BTreeMap;

use iron::orm::{Reload, Tracked, Where, WhereOp};
use iron::prelude::*;
use serde_json::{json, Map as JsonMap, Value as Json};

use crate::models::*;

pub async fn exercise(db: &Database) -> Result<()> {
    let mut user = User {
        username: "probe".into(),
        email: "probe@example.com".into(),
        password_digest: "not-a-real-hash".into(),
        ..User::default()
    };
    user.save(db).await?;
    let user_id = user.id.unwrap_or(1);

    let mut story = Story {
        user_id,
        title: "A story".into(),
        short_id: "abc123".into(),
        ..Story::default()
    };
    story.save(db).await?;
    let story_id = story.id.unwrap_or(1);

    let mut rust = Tag {
        name: "rust".into(),
        ..Tag::default()
    };
    rust.save(db).await?;
    let mut web = Tag {
        name: "web".into(),
        ..Tag::default()
    };
    web.save(db).await?;
    for tag_id in [rust.id.unwrap_or_default(), web.id.unwrap_or_default()] {
        let mut tagging = Tagging {
            story_id,
            tag_id,
            ..Tagging::default()
        };
        tagging.save(db).await?;
    }
    let mut first_comment = Comment {
        story_id,
        user_id,
        body: "first".into(),
        ..Comment::default()
    };
    first_comment.save(db).await?;
    let first_comment_id = first_comment.id.unwrap_or_default();
    let mut reply = Comment {
        story_id,
        user_id,
        parent_comment_id: Some(first_comment_id),
        body: "second".into(),
        ..Comment::default()
    };
    reply.save(db).await?;

    // ----- the query builder ----------------------------------------------
    let _rows: Vec<Story> = Story::query(db)
        .where_eq("score", 0)
        .where_not("score", -1)
        .where_gt("score", -2)
        .where_gte("score", -1)
        .where_lt("score", 10)
        .where_lte("score", 10)
        .where_like("title", "%story%")
        .where_in("id", [story_id])
        .where_not_in("id", [story_id + 1000])
        .where_null("url")
        .where_not_null("description")
        .order_asc("id")
        .order_desc("created_at")
        .limit(10)
        .offset(0)
        .all()
        .await?;

    let _ored: Vec<Story> = Story::query(db)
        .where_eq("score", 0)
        .or(Story::query(db).where_eq("score", 1))?
        .all()
        .await?;

    let joined: Vec<Story> = Story::query(db)
        .joins::<Comment>("id", "story_id")
        .all()
        .await?;
    assert!(!joined.is_empty(), "the story/comment join returned rows");

    let _paged: Vec<Story> = Story::query(db).page(2, 25).all().await?;
    let _found: Option<Story> = Story::query(db).find_by("short_id", "abc123").await?;
    let _created: Story = Story::query(db)
        .find_or_create_by("short_id", "def456", Story::default)
        .await?;
    let _count: u64 = Story::query(db).count().await?;
    let _exists: bool = Story::query(db).exists().await?;
    let _total_and_page: (u64, Vec<Story>) = Story::query(db).count_and_all().await?;
    let _titles: Vec<Json> = Story::query(db).pluck("title").await?;
    let _sum: Json = Story::query(db).sum("score").await?;
    let _average: Option<f64> = Story::query(db).average("score").await?;
    let _minimum: Option<Json> = Story::query(db).minimum("score").await?;
    let _maximum: Option<Json> = Story::query(db).maximum("score").await?;
    let _groups: BTreeMap<String, u64> = Story::query(db)
        .group_by("is_expired")
        .having(WhereOp::Gt, 0)
        .counts()
        .await?;
    let _deleted: u64 = Story::query(db)
        .where_eq("short_id", "def456")
        .delete_all()
        .await?;

    let mut changes = JsonMap::new();
    changes.insert("score".to_string(), json!(1));
    let _updated: u64 = Story::query(db)
        .where_eq("id", story_id)
        .update_all(changes)
        .await?;

    // ----- associations ----------------------------------------------------
    let comments: Vec<Comment> = db.has_many("story_id", story_id).await?;
    assert_eq!(comments.len(), 2, "has_many returned both comments");
    let published: Vec<Comment> = db
        .has_many_where::<Comment>(
            "story_id",
            story_id,
            &[Where::new("is_deleted", WhereOp::Eq, json!(false))],
        )
        .await?;
    assert_eq!(published.len(), 2, "has_many_where filtered on is_deleted");
    let visible: Vec<Comment> = db
        .has_many_where_eq::<Comment>("story_id", story_id, "is_deleted", false)
        .await?;
    assert_eq!(visible.len(), 2, "has_many_where_eq took the value");
    let profile: Option<Story> = db.has_one("user_id", user_id).await?;
    assert_eq!(profile.map(|story| story.id), Some(Some(story_id)));
    let parent: Option<User> = db.belongs_to(Some(user_id)).await?;
    assert_eq!(parent.map(|user| user.id), Some(Some(user_id)));
    let count: u64 = db.has_many_count::<Comment>("story_id", story_id).await?;
    assert_eq!(count, 2);
    let by_parent: BTreeMap<i64, Vec<Comment>> =
        db.preload::<Comment>("story_id", &[story_id]).await?;
    assert_eq!(
        by_parent.get(&story_id).map(Vec::len),
        Some(2),
        "preload grouped both comments under the story"
    );
    let parents: BTreeMap<i64, User> = db.preload_belongs_to::<User>(&[user_id]).await?;
    assert!(parents.contains_key(&user_id));
    let through: BTreeMap<i64, Vec<Tag>> = db
        .preload_through::<Tagging, Tag>("story_id", &[story_id], "tag_id")
        .await?;
    assert_eq!(through.get(&story_id).map(Vec::len), Some(2));
    let through_where: BTreeMap<i64, Vec<Tag>> = db
        .preload_through_where::<Tagging, Tag>(
            "story_id",
            &[story_id],
            "tag_id",
            &[Where::new("name", WhereOp::Eq, json!("rust"))],
        )
        .await?;
    assert_eq!(
        through_where
            .get(&story_id)
            .and_then(|tags| tags.first())
            .map(|tag| tag.name.as_str()),
        Some("rust")
    );
    let nested: BTreeMap<i64, Vec<(Comment, Vec<Comment>)>> = db
        .preload_nested::<Comment, Comment>("story_id", &[story_id], "parent_comment_id")
        .await?;
    let roots = nested
        .get(&story_id)
        .expect("the nested preload groups by story");
    assert_eq!(roots.len(), 2, "both comments are under the story");
    let first = roots
        .iter()
        .find(|(comment, _)| comment.id == Some(first_comment_id))
        .expect("the first comment is a root");
    assert_eq!(first.1.len(), 1, "the reply is grouped under its parent");
    let tags: Vec<Tag> = db
        .has_many_through::<Tagging, Tag>("story_id", story_id, "tag_id")
        .await?;
    assert_eq!(tags.len(), 2, "has_many_through returned both tags");
    let habtm: Vec<Tag> = db
        .has_and_belongs_to_many::<Tag>("taggings", "story_id", story_id, "tag_id")
        .await?;
    assert_eq!(habtm.len(), 2, "has_and_belongs_to_many used taggings");

    // `accepts_nested_attributes_for :comments`
    let mut nested = Story {
        user_id,
        title: "nested".into(),
        short_id: "nested".into(),
        ..Story::default()
    };
    let written = db
        .save_with_nested(
            &mut nested,
            vec![json!({ "body": "one" }), json!({ "body": "two" })],
        )
        .await?;
    assert_eq!(written, 2, "save_with_nested wrote both children");
    let nested_id = nested.id.unwrap_or_default();

    // ----- dirty tracking --------------------------------------------------
    let mut tracked = Tracked::<Story>::load(db, story_id).await?;
    tracked.model_mut().score = 2;
    let _changed: Vec<String> = tracked.changed()?;
    let _changes = tracked.changes()?;
    let _saved_changes = tracked.saved_changes();
    let mut columns = JsonMap::new();
    columns.insert("score".to_string(), json!(3));
    tracked.update_columns(db, columns).await?;
    tracked.save(db).await?;
    tracked.reload(db, Reload::DiscardChanges).await?;
    tracked.reload(db, Reload::KeepChanges).await?;

    // ----- snapshot transactions ------------------------------------------
    db.transaction(|tx| async move {
        let _ = User::count(&tx).await?;
        Ok(())
    })
    .await?;

    // Deleting children last, so the preloads above saw them.
    let removed: u64 = db
        .has_many_dependent::<Comment>("story_id", nested_id)
        .await?;
    assert_eq!(removed, 2, "has_many_dependent deleted both comments");

    Ok(())
}

/// The exact turbofish `huginn.md:118` uses. Compile-only: the row does not
/// exist in a fresh database.
pub async fn spec_tracked_turbofish(db: &Database) -> Result<()> {
    // The spec writes `Tracked::load::<Agent>`; `load` itself takes no
    // generics, so the type goes on `Tracked` instead.
    let _tracked: Tracked<Agent> = Tracked::<Agent>::load(db, 1).await?;
    Ok(())
}

/// Adapter and configuration constructors the specs rely on. Compile-only:
/// the file adapter would create a directory, and a server would bind a port.
pub fn constructors() -> Result<()> {
    let _memory = Database::memory();
    let _sqlite_memory = Database::sqlite_memory()?;
    let _sqlite = Database::sqlite("probe.sqlite3")?;
    let _file = Database::file("probe.json")?;

    let config = Config::new("probe")
        .with_environment(Environment::Test)
        .with_views("views")
        .with_public("public")
        .with_storage_path("storage")
        .with_database("probe.json")
        .with_sqlite_database("probe.sqlite3")
        .with_in_memory_database()
        .with_layout(Some("application"))
        .with_max_body_bytes(1024)
        .with_secure_cookies(true);
    let _from_env = Config::from_env("probe");

    let _app = Application::with_config(config)?;
    let _app = Application::from_env("probe")?;
    let services = AppServices::new(Config::new("probe"))?;
    let _app = Application::from_services(services);
    Ok(())
}
