//! Stories: browsing, submission, editing, voting, saving and flagging.

use iron::prelude::*;
use serde_json::{json, Map, Value};

use crate::models::{
    errors_to_value, parse_tag_names, push_error, Comment, Flag, SavedStory, Story, Tag, Tagging,
    Vote,
};
use crate::{auth, policy, presenter, voting};

#[derive(Clone, Copy)]
enum StorySort {
    Hottest,
    Newest,
    Recent,
}

pub struct StoriesController {
    ctx: Context,
}

#[async_trait]
impl Controller for StoriesController {
    iron::controller_context!();

    fn filters(&self) -> Vec<Filter> {
        vec![Filter::new("require_login").except(&["index", "show", "hottest", "newest", "recent"])]
    }

    async fn run_filter(&mut self, name: &str) -> Result<()> {
        match name {
            "require_login" => auth::require_user(&mut self.ctx).await.map(|_| ()),
            _ => Ok(()),
        }
    }

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        auth::rescue(&mut self.ctx, error.clone()).ok().flatten()
    }

    async fn action(&mut self, name: &str) -> Result<Response> {
        match name {
            "hottest" => self.listing(StorySort::Hottest).await,
            "newest" => self.listing(StorySort::Newest).await,
            "recent" => self.listing(StorySort::Recent).await,
            "upvote" => self.upvote().await,
            "unvote" => self.unvote().await,
            "flag" => self.flag().await,
            "save" => self.toggle_save(true).await,
            "unsave" => self.toggle_save(false).await,
            other => Err(self.unimplemented(other)),
        }
    }

    async fn index(&mut self) -> Result<Response> {
        self.listing(StorySort::Hottest).await
    }

    async fn show(&mut self) -> Result<Response> {
        let viewer = auth::load_user(&mut self.ctx).await?;
        let story = self.story_from_param().await?;
        // A moderated story leaves public view. Moderators and admins can
        // still open it to inspect the removed content and banner.
        if story.is_moderated && !viewer.as_ref().map(policy::can_moderate).unwrap_or(false) {
            return Err(Error::not_found("Story not found."));
        }
        presenter::assign_story_page(&mut self.ctx, &story, json!({})).await?;
        self.ctx.render_template("stories/show")
    }

    async fn new_form(&mut self) -> Result<Response> {
        let _ = auth::require_user(&mut self.ctx).await?;
        let story = Story::default();
        self.assign_form(&story, "", Value::Object(Map::new()));
        self.ctx.render_template("stories/new")
    }

    async fn create(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let fields = match self
            .ctx
            .permit("story", &["title", "url", "description", "tags_string"])
        {
            Ok(fields) => fields,
            Err(error) => {
                let mut errors = Map::new();
                push_error(&mut errors, "base", error.message());
                self.assign_form(&Story::default(), "", errors_to_value(&errors));
                self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
                return self.ctx.render_template("stories/new");
            }
        };
        let title = fields.string("title").trim().to_string();
        let raw_url = fields.string("url").trim().to_string();
        let raw_description = fields.string("description").trim().to_string();
        let tags_string = fields.string("tags_string");
        let now = iron::time::now_rfc3339();
        let mut story = Story {
            user_id: user.id.unwrap_or_default(),
            title,
            url: if raw_url.is_empty() {
                None
            } else {
                Some(raw_url)
            },
            description: if raw_description.is_empty() {
                None
            } else {
                Some(raw_description)
            },
            created_at: now.clone(),
            updated_at: now,
            ..Story::default()
        };
        let mut errors = Map::new();
        for (field, message) in story.validate_fields() {
            push_error(&mut errors, &field, message);
        }
        let tags = match parse_tag_names(&tags_string) {
            Ok(tags) => tags,
            Err(message) => {
                push_error(&mut errors, "tags_string", message);
                Vec::new()
            }
        };
        if !errors.is_empty() {
            self.assign_form(&story, &tags_string, errors_to_value(&errors));
            self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
            return self.ctx.render_template("stories/new");
        }
        story.ensure_short_id(self.ctx.db()).await?;
        story.save(self.ctx.db()).await?;
        let id = story.id.unwrap_or_default();
        self.sync_tags(id, &tags).await?;
        self.ctx.flash_mut().notice("Story submitted.");
        Ok(self.ctx.redirect_to(story.path()))
    }

    async fn edit(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let id = self.ctx.id()?;
        let story = Story::find(self.ctx.db(), id).await?;
        if !policy::can_edit_story(&user, &story) {
            return Err(Error::forbidden("You can only edit your own story."));
        }
        let tags = self.load_tag_names(id).await?;
        self.assign_form(&story, &tags.join(" "), Value::Object(Map::new()));
        self.ctx.render_template("stories/edit")
    }

    async fn update(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let id = self.ctx.id()?;
        let mut story = Story::find(self.ctx.db(), id).await?;
        if !policy::can_edit_story(&user, &story) {
            return Err(Error::forbidden("You can only edit your own story."));
        }
        let fields = match self
            .ctx
            .permit("story", &["title", "url", "description", "tags_string"])
        {
            Ok(fields) => fields,
            Err(error) => {
                let mut errors = Map::new();
                push_error(&mut errors, "base", error.message());
                let tags = self.load_tag_names(id).await?;
                self.assign_form(&story, &tags.join(" "), errors_to_value(&errors));
                self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
                return self.ctx.render_template("stories/edit");
            }
        };
        let title = fields.string("title").trim().to_string();
        let raw_url = fields.string("url").trim().to_string();
        let raw_description = fields.string("description").trim().to_string();
        let tags_string = fields.string("tags_string");
        story.title = title;
        story.url = if raw_url.is_empty() {
            None
        } else {
            Some(raw_url)
        };
        story.description = if raw_description.is_empty() {
            None
        } else {
            Some(raw_description)
        };
        let mut errors = Map::new();
        for (field, message) in story.validate_fields() {
            push_error(&mut errors, &field, message);
        }
        let tags = match parse_tag_names(&tags_string) {
            Ok(tags) => tags,
            Err(message) => {
                push_error(&mut errors, "tags_string", message);
                Vec::new()
            }
        };
        if !errors.is_empty() {
            self.assign_form(&story, &tags_string, errors_to_value(&errors));
            self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
            return self.ctx.render_template("stories/edit");
        }
        story.touch(&iron::time::now_rfc3339());
        story.save(self.ctx.db()).await?;
        self.sync_tags(id, &tags).await?;
        self.ctx.flash_mut().notice("Story updated.");
        Ok(self.ctx.redirect_to(story.path()))
    }

    async fn destroy(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let id = self.ctx.id()?;
        let db = self.ctx.db().clone();
        let mut story = Story::find(&db, id).await?;
        if !policy::can_edit_story(&user, &story) {
            return Err(Error::forbidden("You can only delete your own story."));
        }
        let comment_ids: Vec<i64> = Comment::query(&db)
            .where_eq("story_id", id)
            .all()
            .await?
            .into_iter()
            .filter_map(|comment| comment.id)
            .collect();
        Vote::query(&db)
            .where_eq("story_id", id)
            .delete_all()
            .await?;
        SavedStory::query(&db)
            .where_eq("story_id", id)
            .delete_all()
            .await?;
        Flag::query(&db)
            .where_eq("story_id", id)
            .delete_all()
            .await?;
        if !comment_ids.is_empty() {
            Vote::query(&db)
                .where_in("comment_id", comment_ids.clone())
                .delete_all()
                .await?;
            Flag::query(&db)
                .where_in("comment_id", comment_ids)
                .delete_all()
                .await?;
        }
        Tagging::query(&db)
            .where_eq("story_id", id)
            .delete_all()
            .await?;
        Comment::query(&db)
            .where_eq("story_id", id)
            .delete_all()
            .await?;
        story.destroy(&db).await?;
        self.ctx.flash_mut().notice("Story deleted.");
        Ok(self.ctx.redirect_to("/stories"))
    }
}

impl StoriesController {
    async fn listing(&mut self, sort: StorySort) -> Result<Response> {
        let db = self.ctx.db().clone();
        let viewer = auth::load_user(&mut self.ctx).await?;
        let page = presenter::page_param(&self.ctx.params);
        let raw_tag = self.ctx.params.string("tag").trim().to_lowercase();
        let mut query = Story::query(&db).where_eq("is_moderated", false);
        let mut filter_tag: Option<String> = None;
        if !raw_tag.is_empty() {
            let tag = Tag::query(&db)
                .where_eq("name", raw_tag.clone())
                .first()
                .await?;
            match tag {
                Some(tag) => {
                    let story_ids: Vec<i64> = Tagging::query(&db)
                        .where_eq("tag_id", tag.id.unwrap_or_default())
                        .all()
                        .await?
                        .into_iter()
                        .map(|tagging| tagging.story_id)
                        .collect();
                    if story_ids.is_empty() {
                        query = query.where_eq("id", -1_i64);
                    } else {
                        query = query.where_in("id", story_ids);
                    }
                }
                None => {
                    query = query.where_eq("id", -1_i64);
                }
            }
            filter_tag = Some(raw_tag);
        }
        let (heading, lede) = match sort {
            StorySort::Hottest => ("Hottest stories", "Active stories ranked by votes and age."),
            StorySort::Newest => ("Newest stories", "Every visible story, newest first."),
            StorySort::Recent => ("Recent stories", "Stories submitted in the last 24 hours."),
        };
        query = match sort {
            StorySort::Hottest => query.order_desc("hotness").order_desc("id"),
            StorySort::Newest => query.order_desc("created_at").order_desc("id"),
            StorySort::Recent => {
                let cutoff = presenter::hours_ago_rfc3339(24);
                query
                    .where_gte("created_at", cutoff)
                    .order_desc("created_at")
                    .order_desc("id")
            }
        };
        let (total, stories) = query
            .page(page, presenter::PER_PAGE as u32)
            .count_and_all()
            .await?;
        let rows = presenter::story_rows(&db, &stories, viewer.as_ref()).await?;
        let extra: Vec<(String, String)> = filter_tag
            .as_ref()
            .map(|tag| vec![("tag".to_string(), tag.clone())])
            .unwrap_or_default();
        let total_pages = (total as usize).div_ceil(presenter::PER_PAGE).max(1) as u32;
        self.ctx.assign("stories", json!(rows));
        self.ctx.assign("story_count", json!(total));
        self.ctx.assign("page", json!(page));
        self.ctx.assign("total_pages", json!(total_pages));
        self.ctx.assign("heading", json!(heading));
        self.ctx.assign("lede", json!(lede));
        self.ctx.assign("filter_tag", json!(filter_tag));
        self.ctx.assign(
            "prev_url",
            json!(if page > 1 {
                Some(presenter::pager_url("/stories", &extra, page - 1))
            } else {
                None
            }),
        );
        self.ctx.assign(
            "next_url",
            json!(if total as usize > page as usize * presenter::PER_PAGE {
                Some(presenter::pager_url("/stories", &extra, page + 1))
            } else {
                None
            }),
        );
        self.ctx.render_template("stories/index")
    }

    async fn story_from_param(&self) -> Result<Story> {
        let db = self.ctx.db();
        let raw_id = self.ctx.params.string("id");
        let raw_id = raw_id.trim();
        if !raw_id.is_empty() {
            if let Ok(id) = raw_id.parse::<i64>() {
                return Story::find(db, id).await;
            }
            if let Some(story) = Story::query(db).find_by("short_id", raw_id).await? {
                return Ok(story);
            }
        }
        let short = self.ctx.params.string("short_id");
        let short = short.trim();
        if !short.is_empty() {
            if let Some(story) = Story::query(db).find_by("short_id", short).await? {
                return Ok(story);
            }
        }
        Err(Error::not_found("Story not found."))
    }

    fn assign_form(&mut self, story: &Story, tags_string: &str, errors: Value) {
        self.ctx.assign(
            "form_story",
            json!({
                "id": story.id,
                "short_id": story.short_id,
                "title": story.title,
                "url": story.url.clone().unwrap_or_default(),
                "description": story.description.clone().unwrap_or_default(),
            }),
        );
        self.ctx.assign("form_tags", json!(tags_string));
        self.ctx.assign("errors", errors);
    }

    async fn load_tag_names(&self, story_id: i64) -> Result<Vec<String>> {
        let tags: Vec<Tag> = self
            .ctx
            .db()
            .has_many_through::<Tagging, Tag>("story_id", story_id, "tag_id")
            .await?;
        let mut names: Vec<String> = tags.into_iter().map(|tag| tag.name).collect();
        names.sort();
        Ok(names)
    }

    async fn sync_tags(&self, story_id: i64, names: &[String]) -> Result<()> {
        let db = self.ctx.db();
        Tagging::query(db)
            .where_eq("story_id", story_id)
            .delete_all()
            .await?;
        for name in names {
            let existing = Tag::query(db)
                .where_eq("name", name.clone())
                .first()
                .await?;
            let tag = match existing {
                Some(tag) => tag,
                None => {
                    let mut tag = Tag {
                        name: name.clone(),
                        description: None,
                        is_privileged: false,
                        hotness_mod: 1,
                        ..Tag::default()
                    };
                    tag.save(db).await?;
                    tag
                }
            };
            Tagging {
                story_id,
                tag_id: tag.id.unwrap_or_default(),
                ..Tagging::default()
            }
            .save(db)
            .await?;
        }
        Ok(())
    }

    async fn upvote(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let story = self.story_from_param().await?;
        let db = self.ctx.db().clone();
        let message = voting::cast_story_vote(&db, &user, story.id.unwrap_or_default(), 1).await?;
        self.ctx.flash_mut().notice(message);
        Ok(self.ctx.redirect_to(story.path()))
    }

    async fn unvote(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let story = self.story_from_param().await?;
        let db = self.ctx.db().clone();
        let message = voting::remove_story_vote(&db, &user, story.id.unwrap_or_default()).await?;
        self.ctx.flash_mut().notice(message);
        Ok(self.ctx.redirect_to(story.path()))
    }

    async fn toggle_save(&mut self, save: bool) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let story = self.story_from_param().await?;
        let db = self.ctx.db().clone();
        let user_id = user.id.unwrap_or_default();
        let story_id = story.id.unwrap_or_default();
        let existing = SavedStory::query(&db)
            .where_eq("user_id", user_id)
            .where_eq("story_id", story_id)
            .first()
            .await?;
        if save {
            if existing.is_none() {
                SavedStory {
                    user_id,
                    story_id,
                    created_at: iron::time::now_rfc3339(),
                    ..SavedStory::default()
                }
                .save(&db)
                .await?;
                self.ctx.flash_mut().notice("Story saved.");
            } else {
                self.ctx.flash_mut().notice("Story is already saved.");
            }
        } else if existing.is_some() {
            SavedStory::query(&db)
                .where_eq("user_id", user_id)
                .where_eq("story_id", story_id)
                .delete_all()
                .await?;
            self.ctx.flash_mut().notice("Removed from saved stories.");
        } else {
            self.ctx.flash_mut().notice("Story was not saved.");
        }
        Ok(self.ctx.redirect_to(story.path()))
    }

    async fn flag(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let story = self.story_from_param().await?;
        let db = self.ctx.db().clone();
        let user_id = user.id.unwrap_or_default();
        let story_id = story.id.unwrap_or_default();
        let reason = self.ctx.params.string("reason").trim().to_string();
        let existing = Flag::query(&db)
            .where_eq("user_id", user_id)
            .where_eq("story_id", story_id)
            .first()
            .await?;
        if existing.is_some() {
            self.ctx
                .flash_mut()
                .notice("You already flagged this story.");
        } else {
            Flag {
                user_id,
                story_id: Some(story_id),
                comment_id: None,
                reason: if reason.is_empty() {
                    None
                } else {
                    Some(reason)
                },
                created_at: iron::time::now_rfc3339(),
                ..Flag::default()
            }
            .save(&db)
            .await?;
            self.ctx.flash_mut().notice("Flagged for moderator review.");
        }
        Ok(self.ctx.redirect_to(story.path()))
    }
}
