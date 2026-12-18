//! View-model builders. Templates cannot call model methods or format rows, so
//! every list, story page and comment tree is prepared here.

use std::collections::{BTreeMap, HashSet};

use iron::prelude::*;
use iron::time::time_ago_in_words;
use serde_json::{json, Value};

use crate::models::{Comment, SavedStory, Story, Tag, Tagging, User, Vote};
use crate::{auth, policy};

pub const PER_PAGE: usize = 25;
const MAX_TREE_DEPTH: usize = 7;

pub fn page_param(params: &Params) -> u32 {
    let max_page = i64::from(u32::MAX) / PER_PAGE as i64 + 1;
    params.i64("page").unwrap_or(1).clamp(1, max_page) as u32
}

pub fn pager_url(base: &str, extra: &[(String, String)], page: u32) -> String {
    let mut serializer = url::form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("page", &page.to_string());
    for (key, value) in extra {
        serializer.append_pair(key, value);
    }
    format!("{base}?{}", serializer.finish())
}

pub fn hours_ago_rfc3339(hours: i64) -> String {
    (chrono::Utc::now() - chrono::Duration::hours(hours))
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// Turn a story into the row shape used by every story list.
pub async fn story_rows(
    db: &Database,
    stories: &[Story],
    viewer: Option<&User>,
) -> Result<Vec<Value>> {
    if stories.is_empty() {
        return Ok(Vec::new());
    }
    let story_ids: Vec<i64> = stories.iter().filter_map(|story| story.id).collect();
    let mut user_ids: Vec<i64> = stories.iter().map(|story| story.user_id).collect();
    user_ids.sort_unstable();
    user_ids.dedup();
    let authors: BTreeMap<i64, User> = db.preload_belongs_to::<User>(&user_ids).await?;
    let tag_map: BTreeMap<i64, Vec<Tag>> = db
        .preload_through::<Tagging, Tag>("story_id", &story_ids, "tag_id")
        .await?;

    let viewer_id = viewer.and_then(|user| user.id);
    let mut voted: HashSet<i64> = HashSet::new();
    let mut saved: HashSet<i64> = HashSet::new();
    if let Some(user_id) = viewer_id {
        for vote in Vote::query(db)
            .where_eq("user_id", user_id)
            .where_in("story_id", story_ids.clone())
            .all()
            .await?
        {
            if vote.vote > 0 {
                if let Some(story_id) = vote.story_id {
                    voted.insert(story_id);
                }
            }
        }
        for saved_row in SavedStory::query(db)
            .where_eq("user_id", user_id)
            .where_in("story_id", story_ids.clone())
            .all()
            .await?
        {
            saved.insert(saved_row.story_id);
        }
    }

    let rows = stories
        .iter()
        .map(|story| {
            let id = story.id.unwrap_or_default();
            let author = authors
                .get(&story.user_id)
                .map(|user| user.username.clone())
                .unwrap_or_else(|| "unknown".into());
            let mut tags = tag_map.get(&id).cloned().unwrap_or_default();
            tags.sort_by(|left, right| left.name.cmp(&right.name));
            let has_url = story
                .url
                .as_deref()
                .map(|url| !url.trim().is_empty())
                .unwrap_or(false);
            json!({
                "id": id,
                "short_id": story.short_id,
                "path": story.path(),
                "title": story.title,
                "url": story.url,
                "has_url": has_url,
                "domain": story.domain(),
                "description": story.description,
                "score": story.score,
                "upvotes": story.upvotes,
                "downvotes": story.downvotes,
                "comments_count": story.comments_count,
                "hotness": story.hotness,
                "is_moderated": story.is_moderated,
                "author": author,
                "author_id": story.user_id,
                "created_ago": time_ago_in_words(&story.created_at),
                "tags": tags
                    .iter()
                    .map(|tag| json!({"id": tag.id, "name": tag.name}))
                    .collect::<Vec<_>>(),
                "voted": voted.contains(&id),
                "saved": saved.contains(&id),
            })
        })
        .collect();
    Ok(rows)
}

/// Load the tags and comment tree for one story and assign the page variables.
pub async fn assign_story_page(ctx: &mut Context, story: &Story, errors: Value) -> Result<()> {
    let db = ctx.db().clone();
    let viewer = auth::load_user(ctx).await?;
    let viewer_id = viewer.as_ref().and_then(|user| user.id);
    let story_id = story.id.unwrap_or_default();

    let mut comments: Vec<Comment> = db.has_many("story_id", story_id).await?;
    comments.sort_by(|left, right| {
        (left.created_at.as_str(), left.id).cmp(&(right.created_at.as_str(), right.id))
    });
    let comment_ids: Vec<i64> = comments.iter().filter_map(|comment| comment.id).collect();

    let mut author_ids = vec![story.user_id];
    author_ids.extend(comments.iter().map(|comment| comment.user_id));
    author_ids.sort_unstable();
    author_ids.dedup();
    let authors: BTreeMap<i64, User> = db.preload_belongs_to::<User>(&author_ids).await?;

    let mut voted: HashSet<i64> = HashSet::new();
    let mut saved = false;
    if let Some(user_id) = viewer_id {
        for vote in Vote::query(&db)
            .where_eq("user_id", user_id)
            .where_in("comment_id", comment_ids.clone())
            .all()
            .await?
        {
            if vote.vote > 0 {
                if let Some(comment_id) = vote.comment_id {
                    voted.insert(comment_id);
                }
            }
        }
        saved = SavedStory::query(&db)
            .where_eq("user_id", user_id)
            .where_eq("story_id", story_id)
            .count()
            .await?
            > 0;
    }

    let known_ids: HashSet<i64> = comment_ids.iter().copied().collect();
    let mut by_parent: BTreeMap<Option<i64>, Vec<Comment>> = BTreeMap::new();
    for comment in &comments {
        let parent = comment
            .parent_comment_id
            .filter(|parent_id| known_ids.contains(parent_id));
        by_parent.entry(parent).or_default().push(comment.clone());
    }
    let tree = build_level(None, 0, &by_parent, &authors, &voted, viewer.as_ref());

    let rows = story_rows(&db, std::slice::from_ref(story), viewer.as_ref()).await?;
    let mut story_json = rows.into_iter().next().unwrap_or_else(|| json!({}));
    if let Some(object) = story_json.as_object_mut() {
        object.insert(
            "can_edit".into(),
            json!(viewer
                .as_ref()
                .map(|user| policy::can_edit_story(user, story))
                .unwrap_or(false)),
        );
        object.insert("saved".into(), json!(saved));
        object.insert("description".into(), json!(story.description));
    }
    ctx.assign("story", story_json);
    ctx.assign("comment_tree", json!(tree));
    ctx.assign("comment_count", json!(comments.len()));
    ctx.assign("errors", errors);
    Ok(())
}

fn build_level(
    parent: Option<i64>,
    depth: usize,
    by_parent: &BTreeMap<Option<i64>, Vec<Comment>>,
    authors: &BTreeMap<i64, User>,
    voted: &HashSet<i64>,
    viewer: Option<&User>,
) -> Vec<Value> {
    let Some(children) = by_parent.get(&parent) else {
        return Vec::new();
    };
    let mut nodes = Vec::new();
    for comment in children {
        let id = comment.id.unwrap_or_default();
        if depth < MAX_TREE_DEPTH {
            let kids = build_level(Some(id), depth + 1, by_parent, authors, voted, viewer);
            nodes.push(comment_node(comment, kids, authors, voted, viewer));
        } else {
            nodes.push(comment_node(comment, Vec::new(), authors, voted, viewer));
            if let Some(deeper) = by_parent.get(&Some(id)) {
                flatten_descendants(deeper, by_parent, authors, voted, viewer, &mut nodes);
            }
        }
    }
    nodes
}

fn flatten_descendants(
    comments: &[Comment],
    by_parent: &BTreeMap<Option<i64>, Vec<Comment>>,
    authors: &BTreeMap<i64, User>,
    voted: &HashSet<i64>,
    viewer: Option<&User>,
    out: &mut Vec<Value>,
) {
    for comment in comments {
        let id = comment.id.unwrap_or_default();
        let mut kids = Vec::new();
        if let Some(deeper) = by_parent.get(&Some(id)) {
            flatten_descendants(deeper, by_parent, authors, voted, viewer, &mut kids);
        }
        out.push(comment_node(comment, kids, authors, voted, viewer));
    }
}

fn comment_node(
    comment: &Comment,
    children: Vec<Value>,
    authors: &BTreeMap<i64, User>,
    voted: &HashSet<i64>,
    viewer: Option<&User>,
) -> Value {
    let id = comment.id.unwrap_or_default();
    let author = authors
        .get(&comment.user_id)
        .map(|user| user.username.clone())
        .unwrap_or_else(|| "unknown".into());
    let can_delete = viewer
        .map(|user| {
            comment.is_visible()
                && (user.is_admin
                    || user.is_moderator
                    || comment.user_id == user.id.unwrap_or_default())
        })
        .unwrap_or(false);
    json!({
        "id": id,
        "author": author,
        "author_id": comment.user_id,
        "body": comment.display_body(),
        "score": comment.score,
        "upvotes": comment.upvotes,
        "downvotes": comment.downvotes,
        "created_ago": time_ago_in_words(&comment.created_at),
        "voted": voted.contains(&id),
        "is_hidden": !comment.is_visible(),
        "can_delete": can_delete,
        "children": children,
    })
}
