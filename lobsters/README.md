# Lobsters on iron

Lobsters is a link aggregator and threaded discussion site. This is a
clean-room port of its public workflow to
[`iron`](https://github.com/Bindles/iron/tree/f2644243e414bc86c9c1cccc822fa980d4de581d),
with a server-rendered browser UI.

**Status:** complete first port. 17 tests pass (10 unit, 7 app). The path in
the specification is covered: sign-up, stories, tags, threaded comments,
votes, saves, flags, invitations, search, profiles, settings and a moderator
queue. The default store is a JSON database; SQLite works through the same
migrations.

## Quick start

From the workspace root:

```sh
git submodule update --init --recursive
cargo run --manifest-path lobsters/Cargo.toml
```

Open <http://127.0.0.1:3000>. There is **no seeded account**. The first
account that signs up becomes the admin and moderator. The next accounts are
normal users.

The first sign-up also seeds five starter tags: `rust`, `programming`, `web`,
`news` and `ask`.

The first run creates `lobsters/db/development.json`. Use another port or a
SQLite file:

```sh
PORT=3005 cargo run --manifest-path lobsters/Cargo.toml
IRON_DATABASE=sqlite:lobsters/db/development.sqlite3 \
  cargo run --manifest-path lobsters/Cargo.toml
```

## What it does

- **Accounts:** sign up, sign in, sign out, Argon2id password hashing,
  email/about/password settings with confirmation.
- **Stories:** submit a link or a text post with up to five tags; edit and
  delete your own stories. An admin can also edit or delete any story.
- **Lists:** hottest, newest and recent (last 24 hours), 25 per page, with
  stable tie order and a tag filter. Moderated stories stay out of lists and
  public view.
- **Story page:** title, link or text, tags, score, save and flag controls,
  and a threaded comment form.
- **Comments:** post replies at any depth, soft-delete your own comments from
  the page, and view `[deleted]` or `[removed by a moderator]` placeholders
  with children kept in place. Comment editing has a mounted form and route
  (`/stories/:story_id/comments/:id/edit`) but no Edit link in the comment
  partial yet.
- **Votes:** upvote and remove a vote on stories and comments. Vote rows are
  the source of truth; each change recounts counters, recomputes story
  hotness and adjusts the author's karma.
- **Saves and flags:** save or unsave a story. Flag a story or comment with an
  optional reason. A repeated flag from the same account does not create a
  second row.
- **Tags and search:** seed and browse the tag directory, list stories by tag
  or query string, and search story titles (case-insensitive).
- **Invitations:** signed-in users create codes; a code can be entered at
  sign-up once. An optional email address is stored with the code.
- **Moderation:** moderators and admins see flagged content. **Approve**
  clears a flag; **Remove** hides a story or comment and clears related flags.
- **Profiles:** karma, join age, about text, recent stories and a comments tab.

## Routes

| Method | Path | Action |
|---|---|---|
| GET | `/` | Hottest stories |
| GET | `/stories` | Hottest stories; `?tag=name` filters |
| GET | `/stories/newest`, `/stories/recent` | Newest and last-24h lists |
| GET/POST | `/stories/new`, `/stories` | New story form and create |
| GET | `/stories/:id` | Story page by numeric id |
| GET | `/s/:short_id` | Public story path by short id |
| GET | `/stories/:id/edit` | Edit form (owner or admin) |
| POST | `/stories/:id` | Update (`_method=patch`) or delete (`_method=delete`) |
| POST | `/stories/:id/upvote`, `/unvote`, `/save`, `/unsave`, `/flag` | Story mutations |
| POST | `/stories/:story_id/comments` | Create a comment or reply |
| GET | `/stories/:story_id/comments/:id/edit` | Edit form |
| POST | `/stories/:story_id/comments/:id` | Update or delete comment |
| POST | `/comments/:id/upvote`, `/unvote`, `/flag` | Comment mutations |
| GET | `/tags`, `/tags/:id` | Tag directory and tagged stories |
| GET | `/search?q=...` | Title search |
| GET | `/users/:id`, `/users/:id/edit` | Profile and settings |
| POST | `/users/:id` | Update settings (`_method=patch`) |
| GET/POST | `/signup` | Sign-up form and create |
| GET/POST | `/sessions/new`, `/sessions` | Sign-in form and create |
| POST | `/sessions/sign_out` | Sign out (`_method=delete`) |
| GET/POST | `/invitations` | Invitation list and create |
| GET | `/moderator/moderations` | Flagged content queue |
| POST | `/moderator/moderations/:id` | Approve or remove a flag (`_method=patch`) |

Every mutation is a POST route with a CSRF token. An HTML form cannot send
DELETE or PATCH, so those forms use the `_method` override field.

## Configuration

| Variable | Default | Effect |
|---|---|---|
| `PORT` | `3000` | HTTP listen port |
| `HOST` | framework default | Bind address |
| `IRON_DATABASE` | `lobsters/db/development.json` | JSON path or `sqlite:<path>` |
| `IRON_ENV` | development | Framework environment |
| `CARGO_TARGET_DIR` | Cargo default | Build output folder |

`Config::from_env("lobsters")` reads the framework variables. The app then
sets the views root to `lobsters/views` and public root to `lobsters/public`,
and picks `lobsters/db/development.json` only when no database variable is
set. A new install should pick JSON or SQLite before creating data; data does
not move between adapters.

## Build and test

```sh
cargo fmt --manifest-path lobsters/Cargo.toml --check
cargo clippy --manifest-path lobsters/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path lobsters/Cargo.toml
```

The suite has 17 tests: 10 unit tests and 7 app tests. The app tests drive the
real router, controllers, ORM, sessions, CSRF and templates through
`Application::call` on an in-memory database. See [Testing](docs/TESTING.md)
for the coverage map.

On a machine with little space on the system drive:

```sh
export CARGO_TARGET_DIR=D:/huginn-target
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
```

## Documentation

- [Architecture](docs/ARCHITECTURE.md) — components, flows, data model and
  trade-offs.
- [Operations](docs/OPERATIONS.md) — run, configure, back up, reset and
  troubleshoot.
- [Testing](docs/TESTING.md) — commands, coverage and what is not proven.
- [Lobsters specification](../docs/port-specs/lobsters.md) — source
  behaviour, wire format and parity boundary.
- [Build log](../blog/lobsters-on-iron.html) — the port story.
- [App map](../APPS.md) — every app and document in the workspace.

## Project layout

```text
lobsters/
├── Cargo.toml
├── README.md
├── docs/                  architecture, operations, testing
├── public/app.css
├── src/
│   ├── main.rs            binary; migrate or serve
│   ├── lib.rs             build, migrations, starter tag seed
│   ├── routes.rs          route table and route test
│   ├── auth.rs            Argon2, session user, error rescue
│   ├── models.rs          nine models, validation, hotness
│   ├── migrations.rs      tables, indexes, SQLite unique test
│   ├── policy.rs          ownership and moderator rules
│   ├── presenter.rs       story rows, pager URLs, comment tree
│   ├── voting.rs          votes, recounts, karma
│   └── controllers/       stories, comments, sessions, users, tags,
│                          searches, invitations, moderations
├── views/                 layout, pages and partials (ERB subset)
└── tests/app.rs           end-to-end tests through Application::call
```

## Parity boundary

In parity:

- Accounts, sessions, profiles, settings and password change.
- Link and text stories with tags, edit and delete.
- Hottest, newest, recent lists with paging and tag filter.
- Threaded comments with soft delete, plus story and comment votes.
- Saves, flags and the moderator queue.
- Tag directory, title search and invitations.

Not in parity, with reasons:

| Out | Why |
|---|---|
| Hat system | Cosmetic identity layer over users; large UI, no new behaviour |
| Mailing-list digests and e-mail notifications | No scheduled mail job. The `email_notifications` setting is stored on the user only |
| Markdown in comments and story text | No Markdown renderer in iron. Text renders escaped with newlines kept; `body` stays source so a renderer can be added later without a migration |
| Keyboard shortcuts and live comment preview | Client-side JavaScript; out of scope for a server-rendered port |
| Sponsored stories and Twitter posting | Third-party integrations, not app behaviour |
| Tag hotness moderation UI | The `hotness_mod` column exists and is seeded, but there is no admin UI to edit it |

### Documented divergences

- **Short ids:** Lobsters derives a short id from the numeric id with base 36.
  This port allocates a random 7-character code from a 36-character alphabet,
  checks uniqueness before insert, and keeps the unique index as the backstop.
  URLs look the same, but a code does not decode to the row id.
- **Hotness time:** hotness is `score / (age_hours + 2)^1.5`, recomputed when
  a story is voted on or receives a comment. There is no periodic recompute
  job, so a story with no activity keeps its last value and ages more slowly
  in the hottest list. The bounded error is small for an active page.
- **Comment tree depth:** the tree builder renders up to 8 levels. Deeper
  replies flatten under the last rendered level instead of indenting forever.
  This bounds render cost and recursion.
- **Moderated stories:** a removed story leaves lists and returns 404 to the
  public. A moderator or admin can still open it and sees a removal banner.
  A deleted story by its author is gone from the database.
- **Flags:** one flag per user per story or comment. Removing a story clears
  flags on that story and on its comments, so the queue has no dead rows.

## Security notes

- Passwords use Argon2id with an OS random salt and are never rendered.
- Session cookies and CSRF tokens come from iron. Every mutation form carries
  a token.
- Ownership checks live in `src/policy.rs` and run in each mutation, not only
  in the view.
- Link URLs accept `http` and `https` only and open with `rel="nofollow
  noopener"`.
- The first sign-up becomes admin and moderator. Create it yourself before
  exposing the app; there is no separate install command.
- There is no rate limit, account lockout, e-mail verification or password
  reset. There is no egress fetch or third-party credential.
- This is a development app, not a hardened public service. Put it behind TLS
  and access control before exposing it.

## Known limits

- The default JSON database is for one process. SQLite is available through
  `IRON_DATABASE`, but no multi-process test exists for this app yet.
- Title search loads visible stories and filters in Rust. It is
  case-insensitive on every adapter, but not indexed for large archives.
- Tags are created automatically when a story uses a new valid name. There is
  no tag merge, rename or delete UI.
- Vote and stock-style updates are read-then-write, not row-locked. Concurrent
  votes on one story from two processes can race on SQLite or JSON; the vote
  rows and recount keep the score correct after the next vote or comment, and
  the JSON adapter is single-process.
- E-mail notification preferences are stored but no e-mail is sent.
- The UI uses `confirm()` on delete and remove forms. It was not viewed in a
  real browser during this milestone; checks drove the HTML through the
  router.

## Source

Original Lobsters: <https://github.com/lobsters/lobsters> (BSD-3-Clause). This
is a clean-room Rust implementation. The framework is
[iron](https://github.com/Bindles/iron) (MIT).
