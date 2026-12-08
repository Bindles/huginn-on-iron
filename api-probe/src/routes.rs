//! Every route shape the three specs draw, against real controllers.
//!
//! Two shapes matter here and are easy to get wrong in prose:
//!
//! * `scope`, `namespace`, `shallow` and `constrain` take `FnOnce(&mut Router)`
//!   and return `()`, so the closure body needs a semicolon.
//! * `member_route` and `collection_route` register `GET` only. A vote, a
//!   checkout step or a `complete` action is a POST and must be registered
//!   with `post`, not `member_route`.

use iron::prelude::*;

use crate::controllers::{
    AdminProductsController, CartController, CheckoutController, CommentsController,
    StoriesController,
};

pub fn draw(app: &mut Application) {
    // root "hottest"
    app.routes().root::<StoriesController>("hottest");
    // One page that renders the helper set the probe names.
    app.routes()
        .get::<StoriesController>("/probe/helpers", "helpers");

    // resources :stories
    app.routes().resources::<StoriesController>("stories");
    // resources :stories, only: [:index, :show]
    app.routes()
        .resources_only::<StoriesController>("stories_ro", &["index", "show"]);
    // resources :stories, except: [:destroy]
    app.routes()
        .resources_except::<StoriesController>("stories_x", &["destroy"]);
    // get :newest, on: :collection
    app.routes()
        .collection_route::<StoriesController>("stories", "newest", "newest");
    app.routes()
        .collection_route::<StoriesController>("stories", "recent", "recent");
    // get :flag, on: :member — GET is what this method registers.
    app.routes()
        .member_route::<StoriesController>("stories", "flag", "flag");
    // A vote is a mutation: POST, not the GET-only member route.
    app.routes()
        .post::<StoriesController>("/stories/:id/upvote", "upvote");
    app.routes()
        .post::<StoriesController>("/stories/:id/unvote", "unvote");

    // resources :stories do resources :comments end
    app.routes()
        .nested_resources::<CommentsController>("stories", "comments");

    // namespace "s" do resources :stories, only: [:show] end
    app.routes().namespace("s", |routes| {
        routes.resources_only::<StoriesController>("stories", &["show"]);
    });

    // Solidus' search: `collection_route` appends its path.
    app.routes()
        .collection_route::<StoriesController>("search", "index", "index");

    // scope "/api" do get "/health" end
    app.routes().scope("/api", |routes| {
        routes.get::<StoriesController>("/health", "index");
    });

    // shallow do resources :stories do resources :comments end end
    app.routes().shallow(|routes| {
        routes.nested_resources::<CommentsController>("shallow_stories", "comments");
    });

    // constraints(id: /\d+/) do resources :stories end
    app.routes()
        .constrain(&[("id", Constraint::Integer)], |routes| {
            routes.resources::<StoriesController>("constrained_stories");
        });

    // resources :stories, defaults: { format: "json" }
    app.routes()
        .resources_with_defaults::<StoriesController>("stories_json", &[("format", "json")]);
    // get "/legacy/stories/:id", to: "stories#show", defaults: { format: "json" }
    app.routes().get_with_defaults::<StoriesController>(
        "/legacy/stories/:id",
        "show",
        &[("format", "json")],
    );

    // Solidus models the cart as one resource with member mutations.
    app.routes()
        .resources_only::<CartController>("cart", &["show"]);
    app.routes()
        .member_route::<CartController>("cart", "add", "add");
    app.routes()
        .member_route::<CartController>("cart", "remove", "remove");

    // A multi-step checkout: GET steps are member routes, `complete` is POST.
    app.routes()
        .resources_only::<CheckoutController>("checkout", &["show"]);
    app.routes()
        .member_route::<CheckoutController>("checkout", "address", "address");
    app.routes()
        .member_route::<CheckoutController>("checkout", "delivery", "delivery");
    app.routes()
        .member_route::<CheckoutController>("checkout", "payment", "payment");
    app.routes()
        .member_route::<CheckoutController>("checkout", "confirm", "confirm");
    // The spec's collection route registers GET; the mutation needs `post`,
    // so the probe registers both to show the difference.
    app.routes()
        .collection_route::<CheckoutController>("checkout", "complete", "complete");
    app.routes()
        .post::<CheckoutController>("/checkout/complete", "complete");

    // namespace :admin do resources :products end
    app.routes().namespace("admin", |routes| {
        // The probe only implements the index; mount only that action rather
        // than advertising new/create/edit/update/destroy dead ends.
        routes.resources_only::<AdminProductsController>("products", &["index"]);
    });
}
