//! Controllers in the shape the three specs describe.
//!
//! `StoriesController` is the dense one: filters, `rescue_from`, all seven
//! RESTful actions, the custom `action` hook, strong params, nested rows,
//! multipart, assigns, flash, session, redirects and template rendering.
//! The other controllers exist so the router can mount a namespace, a nested
//! resource and a checkout member route against real types.

use iron::prelude::*;

use crate::models::{Comment, Story};

pub struct StoriesController {
    ctx: Context,
}

#[async_trait]
impl Controller for StoriesController {
    iron::controller_context!();

    fn filters(&self) -> Vec<Filter> {
        vec![
            Filter::new("set_story").only(&["show", "edit", "update", "destroy"]),
            Filter::new("require_login").except(&["index", "show"]),
        ]
    }

    async fn run_filter(&mut self, name: &str) -> Result<()> {
        match name {
            "set_story" => {
                let id = self.ctx.id()?;
                let story = Story::find(self.ctx.db(), id).await?;
                self.ctx.assign_json("story", &story)?;
                Ok(())
            }
            "require_login" => {
                // The session is where a real app stores the user id; reading
                // it mutably is the shape the specs use for guest-cart
                // adoption in Solidus.
                let session = self.ctx.session_mut();
                session.set("probe_seen", "1");
                let _ = session.get("probe_seen");
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        if error.status() == Status::NOT_FOUND {
            self.ctx.render_template("errors/not_found").ok()
        } else {
            None
        }
    }

    async fn action(&mut self, name: &str) -> Result<Response> {
        match name {
            "helpers" => crate::helpers_view::render_helpers(&mut self.ctx).await,
            "hottest" | "newest" | "recent" => self.index().await,
            "upvote" | "unvote" | "flag" | "save" | "unsave" => {
                let id = self.ctx.id()?;
                let _ = Story::find(self.ctx.db(), id).await?;
                self.ctx.flash_mut().notice("Recorded.");
                Ok(self.ctx.redirect_to(format!("/stories/{id}")))
            }
            other => Err(self.unimplemented(other)),
        }
    }

    async fn index(&mut self) -> Result<Response> {
        let stories: Vec<Story> = Story::query(self.ctx.db())
            .order_desc("hotness")
            .page(1, 25)
            .all()
            .await?;
        self.ctx.assign_json("stories", &stories)?;
        self.ctx.assign("title", json!("Stories"));
        self.ctx.assign("page", json!(1));
        // `hottest` is a custom action on the root route; `render()` would
        // derive `stories/hottest`, so the shared view is named explicitly.
        self.ctx.render_template("stories/index")
    }

    async fn show(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let story = Story::find(self.ctx.db(), id).await?;
        let comments: Vec<Comment> = self.ctx.db().has_many("story_id", id).await?;
        let tags = self
            .ctx
            .db()
            .has_many_through::<crate::models::Tagging, crate::models::Tag>(
                "story_id", id, "tag_id",
            )
            .await?;
        let url = self.ctx.routes().path_for("story", id)?;
        self.ctx.assign_json("story", &story)?;
        self.ctx.assign_json("comments", &comments)?;
        self.ctx.assign_json("tags", &tags)?;
        self.ctx.assign("canonical_url", json!(url));
        self.ctx.render()
    }

    async fn new_form(&mut self) -> Result<Response> {
        self.ctx.assign_json("story", &Story::default())?;
        self.ctx.assign("errors", json!({}));
        self.ctx.render_template("stories/new")
    }

    async fn create(&mut self) -> Result<Response> {
        let fields = self
            .ctx
            .permit("story", &["title", "url", "description", "tags"])?;
        let _page = self.ctx.params.i64("page");
        let _published = self.ctx.params.bool("published");
        let _title = self.ctx.params.dig(&["story", "title"]);
        let _story_params = self.ctx.params.require("story")?;
        let _shipping = fields.nested("shipping");
        let children = self
            .ctx
            .params
            .nested_rows("comments_attributes", &["body"]);
        let mut story = Story {
            title: fields.string("title"),
            url: Some(fields.string("url")),
            description: Some(fields.string("description")),
            ..Story::default()
        };
        let errors = Validation::new().presence("title", &story.title);
        if !errors.is_empty() {
            self.ctx.assign("errors", errors.to_json());
            self.ctx.assign_json("story", &story)?;
            self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
            return self.ctx.render_template("stories/new");
        }
        let _written = self.ctx.db().save_with_nested(&mut story, children).await?;
        self.ctx.flash_mut().notice("Story was created.");
        Ok(self.ctx.redirect_to("/stories"))
    }

    async fn edit(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let story = Story::find(self.ctx.db(), id).await?;
        self.ctx.assign_json("story", &story)?;
        self.ctx.render_template("stories/edit")
    }

    async fn update(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let fields = self.ctx.permit("story", &["title", "url", "description"])?;
        let mut story = Story::find(self.ctx.db(), id).await?;
        story.title = fields.string("title");
        story.url = Some(fields.string("url"));
        story.save(self.ctx.db()).await?;
        self.ctx.flash_mut().notice("Story was updated.");
        Ok(self.ctx.redirect_to(format!("/stories/{id}")))
    }

    async fn destroy(&mut self) -> Result<Response> {
        let id = self.ctx.id()?;
        let mut story = Story::find(self.ctx.db(), id).await?;
        self.ctx
            .db()
            .has_many_dependent::<Comment>("story_id", id)
            .await?;
        story.destroy(self.ctx.db()).await?;
        self.ctx.flash_mut().notice("Story was deleted.");
        Ok(self.ctx.redirect_to("/stories"))
    }
}

impl StoriesController {
    /// The multipart path a cover upload takes, as both Lobsters and Solidus
    /// use it.
    fn uploaded_cover(&self) -> Result<Option<Vec<u8>>> {
        if !self.ctx.request().is_multipart() {
            return Ok(None);
        }
        let form = self.ctx.multipart()?;
        let Some(part) = form.file("story[cover]") else {
            return Ok(None);
        };
        let _filename = part.filename();
        let _content_type = part.content_type();
        let _text_fields = form.text("story[title]");
        Ok(Some(part.data().to_vec()))
    }

    /// The `update_columns` shape the Huginn scheduler uses: a tracked row and
    /// a map of columns, not a list of names.
    async fn claim_agent(&self, id: i64) -> Result<()> {
        let mut tracked = Tracked::<crate::models::Agent>::load(self.ctx.db(), id).await?;
        tracked.model_mut().next_run_at = Some(iron::time::now_rfc3339());
        let mut columns = serde_json::Map::new();
        columns.insert(
            "next_run_at".to_string(),
            serde_json::json!(tracked.model().next_run_at),
        );
        tracked.update_columns(self.ctx.db(), columns).await?;
        Ok(())
    }
}

/// A nested controller: `resources :stories do resources :comments end`.
pub struct CommentsController {
    ctx: Context,
}

#[async_trait]
impl Controller for CommentsController {
    iron::controller_context!();

    async fn create(&mut self) -> Result<Response> {
        let story_id: i64 = self.ctx.params.string("story_id").parse().unwrap_or(0);
        let fields = self.ctx.permit("comment", &["body", "parent_comment_id"])?;
        let mut comment = Comment {
            story_id,
            body: fields.string("body"),
            ..Comment::default()
        };
        let errors = comment.validate();
        if !errors.is_empty() {
            self.ctx.assign("errors", errors.to_json());
            self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
            return self.ctx.render_template("comments/new");
        }
        comment.save(self.ctx.db()).await?;
        Ok(self.ctx.redirect_to(format!("/stories/{story_id}")))
    }
}

/// The cart as the spec models it: one resource with member mutations.
pub struct CartController {
    ctx: Context,
}

#[async_trait]
impl Controller for CartController {
    iron::controller_context!();

    async fn show(&mut self) -> Result<Response> {
        self.ctx.assign("lines", json!([]));
        self.ctx.render()
    }

    async fn action(&mut self, name: &str) -> Result<Response> {
        match name {
            "add" | "remove" => Ok(self.ctx.redirect_to("/cart")),
            other => Err(self.unimplemented(other)),
        }
    }
}

/// A checkout controller with one member action per step.
pub struct CheckoutController {
    ctx: Context,
}

#[async_trait]
impl Controller for CheckoutController {
    iron::controller_context!();

    async fn show(&mut self) -> Result<Response> {
        self.ctx.assign("step", json!("address"));
        self.ctx.render()
    }

    async fn action(&mut self, name: &str) -> Result<Response> {
        match name {
            "address" | "delivery" | "payment" | "confirm" | "complete" => {
                self.ctx.flash_mut().notice("Step saved.");
                Ok(self.ctx.redirect_to("/checkout"))
            }
            other => Err(self.unimplemented(other)),
        }
    }
}

/// An admin controller, mounted under a namespace.
pub struct AdminProductsController {
    ctx: Context,
}

#[async_trait]
impl Controller for AdminProductsController {
    iron::controller_context!();

    async fn index(&mut self) -> Result<Response> {
        let products: Vec<crate::models::Product> =
            crate::models::Product::query(self.ctx.db()).all().await?;
        self.ctx.assign_json("products", &products)?;
        self.ctx.render()
    }
}
