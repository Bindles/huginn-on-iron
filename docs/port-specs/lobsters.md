# Lobsters → iron

**Source:** [lobsters/lobsters](https://github.com/lobsters/lobsters) (Ruby on
Rails, BSD-3-Clause). **Method:** clean-room — behaviour and data shape read
from the running site and schema, Rust written fresh.

**Status:** implemented in [`lobsters/`](../../lobsters) with 17 tests
(10 unit, 7 app). The implementation and this file are kept in sync; the
current documentation entry points are the [README](../../lobsters/README.md),
[architecture](../../lobsters/docs/ARCHITECTURE.md),
[operations](../../lobsters/docs/OPERATIONS.md) and
[testing](../../lobsters/docs/TESTING.md) notes.

**Why this one first:** every feature maps onto an API iron already has.
Resources for stories, nested resources for comments, member routes for votes
and flags, sessions for sign-in, CSRF on every mutation, a fixed helper set that
covers the presentation, and `.page()` for pagination. Nothing here needs the
framework to grow.

## Parity target

Sign up, sign in, submit a link or text post, browse hottest/newest/recent,
filter by tag, read a story with threaded comments, vote on stories and
comments, flag, save a story, view a profile with karma, edit settings, browse
the tag directory, search titles, and a moderator queue for flagged content.

**Not in parity, with reasons:**

| Out | Why |
|---|---|
| Hat system | Cosmetic identity layer over users; no new behaviour, and it is a large amount of UI |
| Mailing-list digests / e-mail notifications | `iron-mail` exists, but a digest needs a scheduled job; deferred to the Huginn scheduler work, then wired back |
| Markdown in comments | iron has no Markdown renderer; comments render as escaped plain text with preserved newlines. Adding `pulldown-cmark` is a one-line app dependency later, and the spec keeps `body` as stored source so it can be turned on without a migration |
| Keyboard shortcuts, live comment preview | Client-side JS; out of scope for a server-rendered parity port |
| Sponsored stories, Twitter posting | Integrations with third parties, not app behaviour |
| Tag hotness moderation UI | Admin tuning of `hotness_mod`; the column exists, the UI does not |

## Data model

Money-free and decimal-free, so no type gaps. Counters are application-maintained.

```rust
#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct User {
    pub id: Option<i64>,
    pub username: String,        // unique index
    pub email: String,           // unique index
    pub password_digest: String, // argon2id, never rendered
    pub about: String,
    pub karma: i64,
    pub is_admin: bool,
    pub is_moderator: bool,
    pub email_notifications: bool,
    pub created_at: String,
    pub updated_at: String,
}
```

| Table | Columns | Indexes |
|---|---|---|
| `users` | as above | unique `username`, unique `email` |
| `stories` | `user_id`, `title`, `url`, `description`, `short_id`, `score`, `upvotes`, `downvotes`, `comments_count`, `hotness` (float), `is_expired`, `is_moderated`, `created_at`, `updated_at` | unique `short_id`, index `hotness`, index `created_at`, index `user_id` |
| `comments` | `story_id`, `parent_comment_id` (nullable), `user_id`, `body`, `score`, `upvotes`, `downvotes`, `is_deleted`, `is_moderated`, timestamps | index `story_id`, index `user_id` |
| `tags` | `name`, `description`, `is_privileged`, `hotness_mod` (integer) | unique `name` |
| `taggings` | `story_id`, `tag_id` | unique (`story_id`, `tag_id`), index `tag_id` |
| `votes` | `user_id`, `story_id` (nullable), `comment_id` (nullable), `vote` (integer, +1/-1), `reason`, `created_at` | unique (`user_id`, `story_id`), unique (`user_id`, `comment_id`) |
| `saved_stories` | `user_id`, `story_id`, `created_at` | unique (`user_id`, `story_id`) |
| `flags` | `user_id`, `story_id` (nullable), `comment_id` (nullable), `reason`, `created_at` | index `story_id`, index `comment_id` |
| `invitations` | `code`, `inviter_id`, `email`, `created_at`, `accepted_at` | unique `code` |

`short_id` is a short base-36-like string derived from the id after insert in
the original (Lobsters does the same). The implementation allocates a random
7-character code from a 36-character alphabet before insert, retries on a
collision, and keeps the unique index as the backstop. URLs look the same; the
code does not decode to the row id.

## Routes

```rust
pub fn draw(app: &mut Application) {
    app.routes().root::<StoriesController>("hottest");

    app.routes().resources_only::<StoriesController>("stories", &["index", "show", "new", "create", "edit", "update", "destroy"]);
    app.routes().collection_route::<StoriesController>("stories", "newest", "newest");
    app.routes().collection_route::<StoriesController>("stories", "recent", "recent");
    app.routes().member_route::<StoriesController>("stories", "upvote", "upvote");
    app.routes().member_route::<StoriesController>("stories", "unvote", "unvote");
    app.routes().member_route::<StoriesController>("stories", "flag", "flag");
    app.routes().member_route::<StoriesController>("stories", "save", "save");
    app.routes().member_route::<StoriesController>("stories", "unsave", "unsave");

    app.routes().nested_resources::<CommentsController>("stories", "comments");
    app.routes().member_route::<CommentsController>("comments", "upvote", "upvote");
    app.routes().member_route::<CommentsController>("comments", "unvote", "unvote");
    app.routes().member_route::<CommentsController>("comments", "flag", "flag");

    app.routes().namespace("s", |s| s.resources_only::<StoriesController>("stories", &["show"]));
    app.routes().resources_only::<TagsController>("tags", &["index", "show"]);
    app.routes().resources_only::<UsersController>("users", &["show", "edit", "update"]);
    app.routes().resources_only::<SessionsController>("sessions", &["new", "create", "destroy"]);
    app.routes().resources_only::<InvitationsController>("invitations", &["index", "create"]);
    app.routes().collection_route::<SearchesController>("search", "index", "index");
    app.routes().namespace("moderator", |m| m.resources_only::<ModerationsController>("moderations", &["index", "update"]));
}
```

Two shape decisions:

- Lobsters serves `/s/:short_id`, not `/stories/:id`. Iron has no
  `to_param`, so `StoriesController` is mounted twice: `resources` under
  `/stories` for the CRUD form paths, and a namespaced `s` scope for the public
  show path. The controller resolves a numeric id or a `short_id` in one place
  (`fn story_from_param`), and `rescue_from` maps a miss to 404. A single
  custom route would be cleaner, but `resources` + `constrain` gets the path
  helpers (`urls.story`, `urls.new_story`) that every view uses.
- Votes and flags are `member_route`s on POST (forms with `button_to`), not
  `GET`, so CSRF applies and a prefetcher cannot vote.

## Controllers and view-models

`StoriesController`

| Action | Work | View-model assigned |
|---|---|---|
| `hottest` / `index` | `order_desc("hotness")`, page 1 + 25 | `stories`, `page`, `has_next` |
| `newest` | `order_desc("created_at")`, paged | same |
| `recent` | `where_gte("created_at", now - 24h)`, paged | same |
| `show` | story + all comments in one `has_many`, tags via `has_many_through::<Tagging, Tag>`, the viewer's votes via `where_in("story_id", ..)` | `story`, `comment_tree`, `tags`, `voted`, `saved` |
| `create` | `permit("story", &["title","url","description","tags_string"])`, validate, save, then taggings | — |
| `upvote` / `unvote` | insert/delete a `votes` row, then recompute score, upvotes, downvotes, hotness on the story | — |
| `save` / `unsave` | `saved_stories` insert/delete | — |
| `flag` | `flags` insert, then redirect with flash | — |

`CommentsController` is nested, so the parent id arrives as `post_id`-style
params (`story_id`); `create` reads `parent_comment_id` from the form, validates,
saves, and bumps `stories.comments_count` in the same handler.

**The comment tree is the one page that must be a real view-model.** iron cannot
recurse in a template, so the controller:

1. loads every comment for the story in **one** query (`db.has_many("story_id", id)`);
2. assembles a tree in Rust keyed by `parent_comment_id` (a `BTreeMap<i64, Vec<Comment>>`
   walk, roots first, orphans dropped to root with a logged warning);
3. assigns an array of nodes `{ id, author, body, score, voted, created_at, children: [...] }`.

The template renders one level and includes a partial for `children`
recursively — the partial is included by name with the node's own key, so the
engine's one-level `each` is enough. Depth is capped at 8 in the builder to
bound render cost; deeper replies flatten into the last level, which is a
documented divergence (Lobsters renders unbounded depth).

**Voting and counters.** There is no `counter_cache`, so a vote is:

```
insert vote (unique index rejects a double vote → 422, not a 500)
recount: upvotes = count(vote = 1), downvotes = count(vote = -1),
         score = upvotes - downvotes,
         hotness = (score as f64) / ((age_hours + 2.0) as f64).powf(1.5)
save the story
```

The recount is `counts()` grouped by `vote` (one query) rather than
read-modify-write, so the numbers cannot drift from the rows. Hotness is only
recomputed when a story is voted on or commented on; a story with no activity
keeps its last value, and `hottest` therefore ages slightly slower than
Lobsters' periodic recompute. That divergence is named in the app README.

## Views

| Template | Notes |
|---|---|
| `layouts/application.html.erb` | nav, flash, `content_for :head` |
| `stories/index.html.erb` | list + pager partial |
| `stories/show.html.erb` | story, vote/save/flag buttons, tag list, comment form, `comments/_comment` recursive |
| `stories/new.html.erb`, `edit.html.erb` | `form_with_resource`, `fields_for` not needed |
| `comments/_comment.html.erb` | one node; includes itself for `children` |
| `sessions/new.html.erb` | sign-in form |
| `users/show.html.erb` | profile, karma, stories/comments tabs |
| `users/edit.html.erb` | settings (email, about, password with confirmation) |
| `tags/index.html.erb`, `show.html.erb` | directory, tagged stories |
| `moderations/index.html.erb` | flagged queue with approve/remove |
| `shared/_pager.html.erb` | prev/next from `page`/`has_next`; no helper needed |

**Pager.** `.page(n, per_page)` exists; a pager *helper* does not, and helpers
cannot be registered. So the controller assigns `page`, `prev_page`,
`next_page` and `total_pages` and the partial links with
`join_path(urls.stories, ...)`. One partial, included everywhere.

## iron gaps and workarounds

| Gap | Workaround | Status |
|---|---|---|
| No password hashing | app `auth` module over `argon2` (own dependency) | app-level |
| No current-user base controller | `src/auth.rs::current_user(&Context)` + an `authenticate` filter listed per controller | boilerplate cost, documented |
| No counter caches | `counts()` recount on vote/comment | app-level |
| Abilities/policies (Pundit) | `fn can_edit(user, story)` free functions in `src/policy.rs`, called from `rescue_from` and each mutation | app-level |
| Markdown | plain text with `<br>`-preserving CSS | out of parity |
| No `short_id` routing convention | dual mount + `story_from_param` | documented |

## Phases

| Phase | Contents | Exit test |
|---|---|---|
| P0 | crate, `Config`, migrations for all nine tables, `main` | `cargo check`; migration test creates every table |
| P1 | users + auth module + sessions + signup/signin/signout | sign-up → sign-in → session cookie → sign-out, through `Application::call` |
| P2 | stories CRUD, tags, taggings, `hottest`/`newest`/`recent`, pager | submit a story, see it on newest, filter by tag |
| P3 | comments (nested + tree builder), votes on both, counters | post a reply, vote, see score and hotness change; tree renders two levels |
| P4 | saved stories, flags, moderator queue, invitations | flag → appears in queue → approve/remove removes it |
| P5 | search, profile pages, settings, tag directory | search by title, edit settings, password change |

All phases P0 to P5 are implemented. `cargo test --manifest-path lobsters/Cargo.toml`
runs 10 unit tests and 7 app tests through `Application::call`; `cargo fmt
--check` and `cargo clippy --all-targets -- -D warnings` pass (2026-12-18).

Each phase ends with the framework's gate for its own crate:
`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test -p lobsters`,
and an end-to-end test that drives the real pipeline (no mocks), as
`examples/blog/tests/blog.rs` does.

## Implementation notes

- **Crate:** `lobsters/`, package `lobsters`. Commands: `cargo test --manifest-path lobsters/Cargo.toml`.
- **Routes:** votes, saves, flags and sign-out are explicit `post` routes; method
  override fields handle update and delete. `/s/:short_id` is a single GET route
  rather than a `namespace` (which would add a literal `stories` segment).
- **Views:** the story page renders the comment tree with a recursive partial;
  depth is capped at 8 levels and deeper replies flatten under the last level.
- **Hotness:** recomputed on story vote and on comment create; there is no
  periodic recompute job.
- **Moderation:** a removed story returns 404 to the public and stays viewable
  to moderators and admins with a banner. Removing a story clears flags for the
  story and its comments.
- **Invitations:** codes are optional at sign-up and single-use. Any signed-in
  user can create one; normal users see their own codes, admins see all.
- **Not built:** hats, mail digests, Markdown, keyboard shortcuts, live preview,
  sponsored stories, Twitter posting and the tag hotness moderation UI, as
  listed above.

## Verification status

On 2026-12-18, 17 tests pass (10 unit, 7 app). The app tests cover sign-up,
settings, sign-in/out, story submit/vote/save/tag/search/edit/delete, threaded
comments with votes and soft delete, invitations, flags, the moderator queue,
25-row paging with tied timestamps, public pages, redirects and 404s. SQLite
schema creation and nullable unique vote indexes are unit-tested; the app tests
use the in-memory adapter. The pages were not viewed in a browser during this
milestone.
