# Testing

The app has 17 tests. Ten are unit tests close to the modules; seven drive the
real router, controllers, ORM, sessions, CSRF and views through
`Application::call` against an in-memory database. The tests do not use
mocks and make no network requests.

## Commands

From the workspace root:

```sh
cargo test --manifest-path lobsters/Cargo.toml
cargo fmt --manifest-path lobsters/Cargo.toml --check
cargo clippy --manifest-path lobsters/Cargo.toml --all-targets -- -D warnings
```

With a separate target folder:

```sh
export CARGO_TARGET_DIR=D:/huginn-target
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
cargo test --manifest-path lobsters/Cargo.toml
```

On Windows, stop a running `lobsters.exe` before a build or test; the running
file is locked.

Run one test or one file:

```sh
cargo test --manifest-path lobsters/Cargo.toml the_seeded_catalog_and_schema_are_ready
cargo test --manifest-path lobsters/Cargo.toml --test app
```

## Test counts

| Suite | Tests | Location |
|---|---:|---|
| Unit tests | 10 | `src/` modules |
| App tests | 7 | `tests/app.rs` |
| **Total** | **17** | |

Unit tests:

| Module | Test | What it proves |
|---|---|---|
| `models` | `stories_need_a_title_and_a_link_or_text` | Title limits, URL scheme, link-or-text rule |
| `models` | `tags_are_normalised_and_deduplicated` | Case fold, split, dedup, bad characters |
| `models` | `hotness_falls_as_a_story_ages` | Hotness formula falls with age |
| `models` | `deleted_comments_show_a_placeholder` | Soft-delete and moderator placeholders |
| `models` | `passwords_need_length_and_confirmation` | Password rules |
| `migrations` | `migrations_create_every_lobsters_table` | All nine tables exist |
| `migrations` | `the_schema_and_nullable_unique_indexes_work_on_sqlite` | Story and comment votes coexist on SQLite |
| `auth` | `hashes_verify_and_wrong_passwords_do_not` | Argon2 round trip and wrong-password rejection |
| `voting` | `vote_recounts_and_karma_follow_the_vote_rows` | Upvote, switch to downvote, karma, remove, recount |
| `routes` | `mutations_use_post_and_the_short_path_is_mounted` | POST mutations and generated story paths |

## What the app tests prove

`tests/app.rs` starts each test with a fresh in-memory app, runs the real
migrations and seeds the starter tags. It reads the CSRF token from rendered
HTML, keeps the session cookie and posts real forms. After sign-up or sign-in
the session regenerates, so the helper fetches a new token from a protected
page, as a browser would.

### 1. `sign_up_settings_and_sign_in_round_trip`

- The first account is admin and moderator; password hashing verifies.
- The empty hottest page renders with the layout and the user name.
- The profile shows karma and the settings link; the edit form shows email.
- Updating email, about, notifications and password redirects and persists;
  the new password verifies; the profile shows the new about text.
- Sign-out destroys the session; a protected page redirects to sign-in.
- A sign-in with the old password returns 422 with a generic message.
- Sign-in with the new email and password works.
- A duplicate sign-up returns 422 and names the taken fields.

### 2. `submit_story_vote_save_tags_search_and_edit`

- A link story with two tags submits, saves taggings and redirects to
  `/s/<short_id>`.
- The newest list shows title, author and tag links.
- The short URL and numeric story URL both render publicly; anonymous view
  shows a sign-in prompt instead of vote controls.
- A second user upvotes: score, upvotes, hotness and author karma change;
  the page shows **Unvote** and `1 point`.
- Save and unsave change the saved row count and the page label.
- A text-only story saves with no URL.
- Tag filter `?tag=rust` includes the first story and excludes the second;
  the tag page shows the story; `/tags` lists tags; an unknown tag shows the
  empty state with a clear link.
- Title search finds the first story only; a bad query shows the empty state.
- The author edits title, description and tags; taggings are replaced; the
  edit form shows saved values.
- A non-owner edit or delete returns 403.
- Empty title, bad URL scheme and bad tag name each return 422 with field
  messages and keep the form.
- The author deletes the second story; row count drops to one.

### 3. `threaded_comments_votes_edits_and_soft_delete`

- A top-level comment saves and bumps the story comment count.
- A reply with a parent id saves, bumps the count, and renders nested inside
  `comment-children` with both bodies.
- Upvoting a comment changes its score and its author's karma; the page shows
  **Unvote** and `1 point`; removing the vote resets both.
- The author edits the comment; the edit form renders the saved body.
- Deleting a comment keeps the row with `is_deleted`, renders `[deleted]`,
  and keeps the child reply visible.
- A blank body returns 422 with a `body` error and does not save a row.
- A parent id from no comment returns 422 naming `parent_comment_id`.
- After a comment vote and a comment flag on a visible reply, deleting the
  story clears stories, comments, votes (story and comment), flags (story and
  comment) and taggings.

### 4. `invitations_flags_and_moderator_queue`

- A signed-in user creates an invitation; the list shows the code and full
  sign-up path.
- Sign-up with the code works, sets `accepted_at`, and the new account has no
  admin or moderator flag.
- Flagging a story twice from one user leaves one flag; flagging a comment
  adds a second flag.
- A normal user opening the moderator queue gets 403.
- A moderator sees the queue with flag kind, title, comment body, reason,
  author, flagger, **Approve** and **Remove**.
- Approving a comment flag clears that flag; the comment stays visible.
- Removing a story flag sets `is_moderated`, clears flags, removes the title
  from newest, returns 404 on the public short URL, and shows the banner to
  the admin.
- The queue then shows the empty state.
- Reusing the invitation code returns 422 naming the unused-invitation rule.

### 5. `newest_news_pages_by_twenty_five_with_stable_order`

- 27 visible stories with identical timestamps and one moderated story are
  seeded directly.
- Page 1 shows 25 rows, newest ids first, hides the moderated row, hides the
  oldest page-2 rows, and has a `page=2` next link.
- Page 2 shows the remaining two rows, the page indicator, a previous link and
  no next link.

### 6. `public_pages_mount_and_protected_pages_ask_for_sign_in`

- `/`, `/stories`, `/stories/newest`, `/stories/recent`, `/tags`, `/search`,
  `/sessions/new` and `/signup` return 200 with the real layout.
- `/stories/new`, `/invitations` and `/moderator/moderations` redirect to
  `/sessions/new` when signed out.
- Missing story by id, missing short id and missing tag return 404 pages.
- The anonymous tag directory shows the five seeded tags.
- A signed-in user reaches profile, settings, new story, invitations,
  moderator queue, search and a tag page with 200.
- The empty queue state renders.

### 7. `the_seeded_catalog_and_schema_are_ready`

- The five starter tags exist in name order.
- A small JSON assertion confirms the test helpers and serde are wired.

## What is not proven

- **Browser behavior and styling.** The tests read HTML through the router.
  They do not run JavaScript, check CSS layout, hover/focus states, mobile
  widths or the `confirm()` dialogs. The new stylesheet and pages were not
  viewed in a browser during this milestone.
- **Live HTTP server.** The app suite calls `Application::call` directly. A
  manual start and a browser pass remain useful, but are not in the automated
  suite.
- **SQLite end to end.** SQLite is tested for schema creation and nullable
  unique vote indexes. The 7 app tests use the in-memory JSON adapter.
- **Concurrent votes or writes.** Recount and save are not locked across
  processes. No load or race test exists.
- **Large archives.** Title search and tag counting load rows and filter or
  count in Rust. Correctness is tested, scale is not.
- **E-mail and markdown.** No mail is sent and no Markdown renderer exists.
- **Invitation-only enforcement.** Sign-up works with a blank invitation code;
  the tests prove codes work and are single-use, not that sign-up is closed.
- **Roles beyond first user.** There is no UI to grant moderator or admin to
  another account. Tests cover the first user as staff and later users as
  normal accounts.
- **Token expiry and session persistence.** Session lifetime and cookie flags
  are framework defaults and are not tested here.

## Test design

- `build_in_memory(Environment::Test)` uses real migrations and real views
  from `lobsters/views`; only the database is in memory.
- `cookie_name` asks the framework's session store for the cookie name rather
  than hard-coding it.
- `token` reads the first `authenticity_token` field from rendered HTML.
- Forms post `application/x-www-form-urlencoded` bodies with URL-encoded
  values built by a small helper.
- DB assertions check rows after the HTTP response, so a passing test cannot
  hide a write failure behind a redirect.
- The paging fixture writes tied timestamps to prove the secondary `id` order
  keeps pages stable.

## Manual check

After a build:

```sh
PORT=3005 D:/huginn-target/debug/lobsters.exe
```

1. Open <http://127.0.0.1:3005/>.
2. Sign up the first account; check the header shows **Moderator**.
3. Submit a story with two tags; check `/`, `/stories/newest`, `/tags` and
   `/search`.
4. Open the story; post a comment and a reply; upvote both; check the score
   and your profile karma.
5. Create an invitation at `/invitations`, sign up with it in a private
   window, and flag the story as the second user.
6. Approve or remove the flag at `/moderator/moderations`.
7. Restart the app and confirm the data is still present.

Do not use a manual pass as a substitute for the automated suite. Use it to
see layout, spacing and real browser forms.

## Last verified

On 2026-12-18, with target folder `D:/huginn-target`:

- 17 tests passed: 10 unit and 7 app.
- `cargo fmt --check` passed.
- `cargo clippy --all-targets -- -D warnings` passed.
