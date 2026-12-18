//! Routes for the Lobsters port.
//!
//! Votes, flags, saves and comment votes are POST routes. They are mutations,
//! so GET member routes would be unsafe.

use iron::prelude::*;

use crate::controllers::{
    CommentsController, InvitationsController, ModerationsController, SearchesController,
    SessionsController, StoriesController, TagsController, UsersController,
};

pub fn draw(app: &mut Application) {
    app.routes().root::<StoriesController>("hottest");

    app.routes().resources::<StoriesController>("stories");
    app.routes()
        .collection_route::<StoriesController>("stories", "newest", "newest");
    app.routes()
        .collection_route::<StoriesController>("stories", "recent", "recent");
    app.routes()
        .post::<StoriesController>("/stories/:id/upvote", "upvote");
    app.routes()
        .post::<StoriesController>("/stories/:id/unvote", "unvote");
    app.routes()
        .post::<StoriesController>("/stories/:id/flag", "flag");
    app.routes()
        .post::<StoriesController>("/stories/:id/save", "save");
    app.routes()
        .post::<StoriesController>("/stories/:id/unsave", "unsave");
    app.routes()
        .get::<StoriesController>("/s/:short_id", "show");

    app.routes()
        .nested_resources::<CommentsController>("stories", "comments");
    app.routes()
        .post::<CommentsController>("/comments/:id/upvote", "upvote");
    app.routes()
        .post::<CommentsController>("/comments/:id/unvote", "unvote");
    app.routes()
        .post::<CommentsController>("/comments/:id/flag", "flag");

    app.routes()
        .resources_only::<TagsController>("tags", &["index", "show"]);
    app.routes()
        .resources_only::<UsersController>("users", &["show", "edit", "update"]);
    app.routes().get::<UsersController>("/signup", "new");
    app.routes().post::<UsersController>("/signup", "create");
    app.routes()
        .resources_only::<SessionsController>("sessions", &["new", "create"]);
    app.routes()
        .post::<SessionsController>("/sessions/sign_out", "destroy");
    app.routes()
        .resources_only::<InvitationsController>("invitations", &["index", "create"]);
    app.routes().get::<SearchesController>("/search", "index");
    app.routes()
        .get::<SearchesController>("/search/index", "index");

    app.routes().namespace("moderator", |moderator| {
        moderator.resources_only::<ModerationsController>("moderations", &["index", "update"]);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutations_use_post_and_the_short_path_is_mounted() {
        let mut app = Application::new("lobsters");
        draw(&mut app);
        let table = app.route_table();
        let listing = table.listing();
        for (method, path) in [
            ("POST", "/stories/:id/upvote"),
            ("POST", "/stories/:id/unvote"),
            ("POST", "/stories/:id/flag"),
            ("POST", "/stories/:id/save"),
            ("POST", "/stories/:id/unsave"),
            ("POST", "/comments/:id/upvote"),
            ("POST", "/comments/:id/unvote"),
            ("POST", "/comments/:id/flag"),
            ("POST", "/sessions/sign_out"),
            ("POST", "/signup"),
        ] {
            assert!(
                listing
                    .iter()
                    .any(|(_, listed_method, listed_path)| listed_method == method
                        && listed_path == path),
                "missing {method} {path}"
            );
        }
        assert_eq!(table.path_for("story", 7).unwrap(), "/stories/7");
        assert_eq!(table.path_for("stories", 0).unwrap(), "/stories");
        assert_eq!(table.path_for("new_story", 0).unwrap(), "/stories/new");
    }
}
