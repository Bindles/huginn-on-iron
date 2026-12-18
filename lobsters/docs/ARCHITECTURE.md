# Architecture

This document describes how Lobsters on iron is built, how a request moves
through it, and which trade-offs the first port accepts.

## Goals and constraints

The goal is Lobsters' public workflow:

1. People sign up, sign in and manage a profile.
2. They submit links or text posts with tags.
3. Readers browse hottest, newest and recent lists, filter by tag and search
   titles.
4. Readers open a story, read threaded comments, vote, save and flag.
5. Moderators review flags and approve or remove content.
6. Signed-in users invite others with a single-use code.

The framework supplies routing, the ORM, migrations, sessions, CSRF, views and
helpers. Everything domain-specific lives in this crate:

- `src/auth.rs` adds Argon2 hashing and the session-user lookup.
- `src/policy.rs` holds ownership and moderator rules.
- `src/presenter.rs` builds every list row, pager URL and the comment tree.
- `src/voting.rs` owns recounts, hotness and karma.

`vendor/iron` is not modified.

## Components

| Component | File | Responsibility |
|---|---|---|
| Binary | `src/main.rs` | Build app, print routes, `migrate` mode or serve |
| App builder | `src/lib.rs` | Config, migrations, routes, starter tag seed |
| Routes | `src/routes.rs` | Resource, nested and explicit POST routes |
| Auth | `src/auth.rs` | Argon2id, current user, login filter, error rescue |
| Models | `src/models.rs` | Nine models, validation, tags, hotness |
| Migrations | `src/migrations.rs` | Tables, indexes and unique constraints |
| Policy | `src/policy.rs` | Story/comment ownership and moderator check |
| Presenter | `src/presenter.rs` | Story rows, pager URLs, comment tree view-model |
| Voting | `src/voting.rs` | Vote rows, recount, hotness and karma |
| Controllers | `src/controllers/` | Eight controllers and their filters/actions |
| Views | `views/` | Layout, pages and partials in the ERB subset |
| Stylesheet | `public/app.css` | One responsive, self-contained stylesheet |

## Boot sequence

```text
main
 ├─ build()                    Config::from_env("lobsters")
 │   ├─ views  = lobsters/views
 │   ├─ public = lobsters/public
 │   └─ db     = lobsters/db/development.json when unset
 ├─ print app.routes_listing()
 ├─ if arg "migrate": app.migrate(), print count, exit
 ├─ prepare()
 │   ├─ app.migrate()
 │   └─ seed_tags()            five starter tags when tags is empty
 └─ app.run_default()
```

Tests use `build_in_memory(Environment::Test)` and `prepare`. That runs the
same migrations and seed against an in-memory database with no files.

## Request path

```text
request
  → router
  → controller filter: require_login (except public actions)
  → action
      → auth::require_user (when the action needs the user)
      → policy check
      → model query / permit / validate
      → write rows (and recount/karma where needed)
      → build view-model with presenter
  → ERB template + layout
  → response
```

`auth::rescue` converts common client errors:

| Error kind | Result |
|---|---|
| `unauthorized` | Redirect to `/sessions/new` with an alert flash |
| `forbidden` | 403 `errors/forbidden` |
| `not_found` | 404 `errors/not_found` |

Other errors stay server errors. A missing model from `Model::find` returns a
`not_found` error and becomes a 404 page.

Every mutating form is a POST with the `authenticity_token` field. Update and
delete forms add `_method=patch` or `_method=delete`.

## Authentication and accounts

- Sign-up permits `username`, `email`, `password` and
  `password_confirmation`. Username and email are checked for uniqueness;
  email is stored lower-case.
- Passwords need at least 8 characters and a matching confirmation.
- `Auth::hash_password` uses `argon2` with a fresh `SaltString` from `OsRng`.
  `verify_password` checks a login without revealing whether the email or the
  password was wrong.
- The first user is marked `is_admin` and `is_moderator`. Later users get
  neither flag.
- Sign-in and sign-up call `session.regenerate()` before storing `user_id`.
  The session layer rotates the cookie and CSRF token.
- Sign-out destroys the session and redirects to `/`.
- The invitation code is optional at sign-up. When present it must match an
  unused code. On success its `accepted_at` is set in the same request.
- Settings allow changing email, about, email-notification preference and
  password. A user can edit their own settings; an admin can edit any account.
  A blank password keeps the current digest.
- A signed-in user can create invitations. A normal user sees only codes they
  created; an admin sees every code. Removed or expired invitation states are
  not modelled beyond `accepted_at`.

## Stories

### Submission and validation

A story needs:

- a title (1 to 140 characters),
- either a link URL or text, and not neither,
- a link that parses as `http` or `https` when present,
- at most 5 valid tag names when tags are given.

Tag names are trimmed, lower-cased and deduplicated. A valid name is 1 to 24
characters from letters, digits, `_`, `-` or `.`. Names are looked up or
created in `tags`; taggings are replaced on each edit.

The short id is a random 7-character code from a 36-character lower-case
alphanumeric alphabet. `ensure_short_id` retries 20 times until the code is
unused, then saves; the unique index on `stories.short_id` is the backstop.

`/s/:short_id` and `/stories/:id` both resolve through `story_from_param`:
a numeric id uses `Story::find`; a non-numeric id looks up `short_id`.
`/s/:short_id` is a single GET route instead of an iron `namespace`, because
`namespace("s")` with `resources_only` adds a literal `stories` segment.

### Lists and paging

Every list uses `PER_PAGE = 25` and `page_param`:

- `page` below 1 becomes 1; an invalid or missing value becomes 1.
- A page above the maximum `u32`-safe page is clamped.

`StoriesController::listing` handles hottest, newest and recent:

| Sort | Query |
|---|---|
| Hottest | `is_moderated = false`, order `hotness desc, id desc` |
| Newest | `is_moderated = false`, order `created_at desc, id desc` |
| Recent | same plus `created_at >= now - 24h` |

Tag filtering builds the story-id list from `taggings` for the tag. An unknown
tag or a tag with no tagged stories sets `id = -1`, yielding an empty page
with the "No stories with this tag" state.

`count_and_all` gives the total and one page. `prev_url` and `next_url` are
built by `pager_url`, which encodes `page` and extra query parameters. The
`shared/_pager` partial renders them.

### Edit and delete

The owner or an admin can edit or delete a story. Delete explicitly removes
the story's votes, saved rows, flags, taggings and comments first, then the
story row. It also removes votes and flags whose `comment_id` belongs to the
story's comments, because comment votes and flags have a null `story_id`.
There are no database cascades because the framework has none.

### Moderation visibility

A story with `is_moderated = true`:

- is excluded from every list, tag directory count, tag page and search,
- returns 404 on `/s/:short_id` and `/stories/:id` for anonymous users and
  normal users,
- still opens for a moderator or admin with a removal banner,
- rejects new comments and story votes.

Authors can still delete their own moderated story. A moderator removal sets
`is_moderated` and `is_expired` and clears story flags plus flags for comments
on that story.

## Voting, hotness and karma

Vote rows in `votes` are the source of truth. A story vote row sets
`story_id` and leaves `comment_id` null; a comment vote row is the reverse.
SQLite unique indexes allow many nulls, so one nullable pair of unique indexes
covers both shapes (there is a SQLite migration test for this).

`cast_story_vote` / `cast_comment_vote`:

1. Load the target and reject a moderated story or hidden comment.
2. Find this voter's existing row for that target.
3. If the value is already the requested value, return without writing.
4. Insert or update the row.
5. `recount_story` / `recount_comment`: read all vote rows for the target,
   count `vote > 0` and `vote < 0`, set `upvotes`, `downvotes` and
   `score = upvotes - downvotes`.
6. For a story, count comments for `comments_count` and set
   `hotness = score / ((age_hours + 2)^1.5)`. `age_hours` comes from
   `created_at` versus current UTC time, floored at zero.
7. Add `value - old_value` to the target author's `karma`.

`remove_*_vote` deletes the row, recounts and subtracts the old vote from
karma. The tests cover upvote, switching to downvote, and removing a vote.
Only the upvote routes are mounted in the UI; the voting module already
accepts `-1` and the unit test exercises it, so a downvote route is a small
later addition.

`recount_story` is also called after a comment is created, so a comment bumps
`comments_count` and refreshes hotness in the same request. Soft-deleted
comments still count in `comments_count` and appear in `comment_count` because
their placeholder stays in the thread.

## Comments and the comment tree

`CommentsController` is nested under stories:

- `create` reads `comment[body]` and optional `comment[parent_comment_id]`.
  A parent must exist and belong to the same story. A bad parent is a 422
  field error, not a 500. The comment is saved, then `recount_story` runs.
- `edit` and `update` verify the comment belongs to the `:story_id` in the
  URL, belongs to the user (or the user is admin), and is still visible.
- `destroy` allows the author, an admin or a moderator. It sets
  `is_deleted = true` and clears the body. A deleted comment keeps its
  children and renders `[deleted]`.
- A moderator removal sets `is_moderated = true` and `is_deleted = true`;
  `display_body` returns `[removed by a moderator]`. Hidden comments cannot be
  voted on, flagged or edited.

### View-model

`presenter::assign_story_page` loads all comments for the story in one
`db.has_many("story_id", id)` call, sorts them by `(created_at, id)`, and
loads authors and the viewer's votes/save in batches.

It then builds a tree keyed by parent id:

- roots are comments with no parent or with a parent not in the loaded set
  (orphans become roots, so no comment disappears),
- children are ordered by the same `(created_at, id)` order,
- `build_level` recurses to depth 7 (8 rendered levels),
- at depth 7, descendants are flattened into siblings under the last level
  with their own children kept flat.

Each node is JSON with `id`, `author`, `author_id`, `body`, `score`,
`upvotes`, `downvotes`, `created_ago`, `voted`, `is_hidden`, `can_delete` and
`children`. The `comments/_comment` partial renders one node and includes
itself with `comment: child` for `children`. The engine supports recursive
partial includes; the tests assert the nested `comment-children` wrapper and
both comment texts render.

## Tags and search

- `TagsController::index` lists tags sorted by name and counts taggings whose
  story is not moderated. A story removed by a moderator therefore does not
  inflate a tag count.
- `TagsController::show` loads story ids for the tag, filters
  `is_moderated = false`, orders newest first and pages like the main lists.
  Previous/next links keep `/tags/:id`.
- `SearchesController::index` loads visible stories newest first and keeps
  titles whose lower-case form contains the lower-case query. This is
  adapter-independent and correct, but loads all visible stories into memory.
  Paging and pager URLs preserve `q`.

## Presenter and templates

Templates cannot call model methods, register helpers, or format money-like
values; `presenter.rs` prepares JSON objects for every page:

- `story_rows` preloads authors, tags, viewer votes and saves in batches and
  emits title, url, domain, description, scores, comment count, hotness,
  author, relative time, tags, `voted` and `saved`.
- `assign_story_page` adds `can_edit` and the comment tree plus story fields.
- `page_param` and `pager_url` normalize paging.
- Each controller builds its own small rows for tags, invitations, profiles
  and the moderator queue.

The layout reads `@current_user`, `flash.notice`, `flash.alert` and
`csrf_token`. The current-user object is assigned by `auth::load_user`.

## Data model

Nine tables, created by one migration in `src/migrations.rs`:

| Table | Columns | Indexes |
|---|---|---|
| `users` | `username`, `email`, `password_digest`, `about`, `karma`, `is_admin`, `is_moderator`, `email_notifications`, timestamps | unique `username`, unique `email` |
| `stories` | `user_id`, `title`, `url`, `description`, `short_id`, `score`, `upvotes`, `downvotes`, `comments_count`, `hotness`, `is_expired`, `is_moderated`, timestamps | unique `short_id`, `hotness`, `created_at`, `user_id` |
| `comments` | `story_id`, `parent_comment_id`, `user_id`, `body`, `score`, `upvotes`, `downvotes`, `is_deleted`, `is_moderated`, timestamps | `story_id`, `user_id` |
| `tags` | `name`, `description`, `is_privileged`, `hotness_mod` | unique `name` |
| `taggings` | `story_id`, `tag_id` | unique `(story_id, tag_id)`, `tag_id` |
| `votes` | `user_id`, `story_id`, `comment_id`, `vote`, `reason`, `created_at` | unique `(user_id, story_id)`, unique `(user_id, comment_id)` |
| `saved_stories` | `user_id`, `story_id`, `created_at` | unique `(user_id, story_id)` |
| `flags` | `user_id`, `story_id`, `comment_id`, `reason`, `created_at` | `story_id`, `comment_id` |
| `invitations` | `code`, `inviter_id`, `email`, `created_at`, `accepted_at` | unique `code` |

JSON is the default adapter; SQLite is supported. `tags.is_privileged` and
`hotness_mod` are stored and seeded but no UI edits them.

## Failure behaviour

| Failure | Result |
|---|---|
| Missing CSRF token or cookie | Framework rejects the request before the action |
| Not signed in on a protected action | Redirect to `/sessions/new` with flash |
| Editing or deleting someone else's story/comment | 403 page |
| Normal user opens moderator queue or submits a decision | 403 page |
| Missing story, tag, user or comment | 404 page |
| Story edited through another story's comment URL | 404 page |
| Story with empty title, bad URL, no body or bad tag | 422 with field errors and form values kept |
| Comment with blank body or wrong parent | 422 with field errors |
| Sign-up with taken username/email or bad invite | 422 with field errors |
| Bad login | 422 with a generic message |
| Repeated flag from one user | No second row; notice flash |
| Vote by the same value again | No change; notice flash |
| Public request to a moderated story | 404 page |

## Security model

- Argon2id password digests, never rendered or logged.
- Session and CSRF from iron; session regenerated on sign-in and sign-up.
- Ownership and moderator checks in `src/policy.rs`, called by every
  mutation.
- Link URLs restricted to `http`/`https`; external anchors use
  `rel="nofollow noopener"`.
- Story and comment text is escaped by the template engine; newlines are
  preserved with CSS `white-space: pre-wrap`.
- No egress fetches, no third-party secrets and no stored credentials.
- No rate limit, lockout, e-mail verification or password reset.

### Consistency trade-offs

Checkout-style multi-row transactions do not exist here. Story delete runs
several sequential deletes; a failure halfway can leave orphan rows. Voting
is read-modify-write on counters after the vote row write. In one process this
is ordered; across processes, concurrent votes can interleave the recount and
save so until the next recount the counter can lag, while the unique vote row
remains authoritative. SQLite is single-process for this port; the JSON
adapter keeps state in memory and is also single-process. A future multi-process
deployment should wrap recount plus vote write in the adapter's transaction and
retest on SQLite.

### Deliberate divergences

| Divergence | Reason |
|---|---|
| Random 7-character short id | No post-insert id update step; same URL shape with a pre-insert uniqueness check |
| Hotness recomputed on vote/comment only | No background scheduler in this app; bounded ageing difference |
| Tree depth capped at 8 levels | Bounds render recursion cost |
| Moderated story is 404 to the public | Removed content leaves public view; staff still inspect |
| One flag per user per target | Keeps the queue small without a flag-weight model |
| Title search in Rust | Same behaviour on JSON and SQL adapters without `LIKE` case semantics |
| Optional invitation code | Sign-up works on a fresh install without an invite; invites add normal Lobsters gating when shared |
