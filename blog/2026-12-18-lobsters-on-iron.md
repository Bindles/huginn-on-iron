# Lobsters on iron: links, votes, comments and moderation

**Date:** 2026-12-18  
**Status:** Complete first port · 17 tests  
**Code:** [`lobsters/`](../lobsters/)  
**Docs:** [README](../lobsters/README.md) · [Architecture](../lobsters/docs/ARCHITECTURE.md) · [Operations](../lobsters/docs/OPERATIONS.md) · [Testing](../lobsters/docs/TESTING.md)  
**Map entry:** [`APPS.md`](../APPS.md)

## What was built

Lobsters is a link aggregator and threaded discussion site. The two apps left
on the workspace map were Lobsters and Solidus, both specifications only. This
post covers Lobsters; the [Solidus post](solidus-on-iron.html) covers the
second.

`lobsters/` is a new Rust crate on `iron`. It has nine tables, a single
migration, eight controllers, one layout and a self-contained stylesheet. It
covers the whole public workflow named in the
[port specification](../docs/port-specs/lobsters.md):

- Sign up, sign in, sign out, Argon2id password hashing and account settings
  with password confirmation.
- Submit link or text stories with up to five tags; edit and delete your own
  stories.
- Hottest, newest and recent (24 hours) lists, 25 per page, with stable tie
  order and a tag filter.
- A story page with save, flag, edit, delete and vote controls.
- Threaded comments with reply, edit, author soft delete and comment votes.
- A tag directory with visible story counts, tag pages and title search.
- Invitations with single-use codes.
- Profiles with karma, about text, recent stories and a comments tab.
- A moderator queue with **Approve** and **Remove** decisions.

The first account created on a fresh database becomes admin and moderator. Five
starter tags are seeded: `rust`, `programming`, `web`, `news` and `ask`.

## How it works

iron's session, CSRF, router, ORM, migrations and ERB subset cover the frame.
The app adds what the framework does not have:

- `auth.rs` hashes and verifies passwords with Argon2id and rescues
  unauthorized, forbidden and not-found errors into a redirect or the right
  error page.
- `policy.rs` keeps ownership and moderator checks in one place, called from
  every mutation and not only hidden in the view.
- `presenter.rs` builds story rows, pager URLs and the comment tree. Templates
  cannot call model methods, so every formatted value arrives as JSON.
- `voting.rs` treats vote rows as the source of truth. After each change it
  recounts `upvotes`, `downvotes`, `score`, `comments_count`, story hotness
  and the author's karma. Hotness is `score / (age_hours + 2)^1.5`.
- The comment tree is built from one comment query plus batched author and
  vote loads. It renders through a recursive partial up to eight levels;
  deeper replies flatten under the last level to bound cost.

## What the checks show

On 2026-12-18, with target folder `D:/huginn-target`:

- **17 tests pass:** 10 unit and 7 app tests.
- `cargo fmt --check` passes.
- `cargo clippy --all-targets -- -D warnings` passes.
- The unit tests cover story, tag and password validation, hotness ageing,
  comment placeholders, all nine tables, SQLite nullable unique vote indexes,
  Argon2 round trips, vote recount and karma, and the POST route table.
- The app tests call the real router, controllers, ORM, sessions, CSRF and
  templates through `Application::call` with an in-memory database. They post
  real forms and check rows after each response.

The seven app tests cover:

1. Sign-up, first-user admin/mod flags, profile, settings update, sign-out,
   wrong-password rejection, sign-in with the new password, duplicate sign-up.
2. Story submission, tags, newest list, public short URL, upvote changing
   score/hotness/karma, save and unsave, text post, tag filter, tag page,
   title search, edit with tag replacement, non-owner 403s, field validation,
   and delete.
3. Top-level comment, nested reply, nested HTML rendering, comment vote and
   karma, vote removal, comment edit, soft delete keeping the child reply, and
   blank/parent validation.
4. Invitation creation and use, single-use rejection, duplicate flag
   suppression, non-moderator 403, moderator queue, comment flag approval,
   story removal with public 404 and staff banner, and the empty queue.
5. 27 tied-timestamp stories and a moderated story across two pages of 25,
   checking stable order, counts and pager links.
6. Public pages, protected redirects, missing id/short-id/tag 404s, seeded
   tags and signed-in page mounts.
7. Seed counts and test helper sanity.

The existing workspace checks were not re-run as part of this milestone; the
Lobsters crate is a separate Cargo manifest and does not change Huginn or the
API probe.

## Limits and divergences

These are documented in the [README](../lobsters/README.md) and
[architecture notes](../lobsters/docs/ARCHITECTURE.md):

- **Not in parity:** hats, mail digests and notification e-mail, Markdown
  rendering, keyboard shortcuts, live comment preview, sponsored stories,
  Twitter posting and the tag hotness moderation UI. The
  `email_notifications` preference is stored, but no mail is sent.
- **Short ids:** the port allocates a random 7-character code and checks
  uniqueness before insert. Lobsters derives a base-36 code from the row id.
  URLs look the same, but the code does not decode to an id.
- **Hotness time:** hotness refreshes on story votes and new comments. There
  is no periodic recompute job, so idle stories age slightly slower in the
  hottest list.
- **Moderation:** a moderated story leaves lists, search and tag counts and
  returns 404 to the public. Moderators and admins can still open it and see a
  removal banner. Removing a story clears flags for the story and its comments.
- **Invitations:** any signed-in user can create a code and sign-up accepts a
  blank code. Codes are single-use and upper-case; they are not required to
  join on a fresh install.
- **Flags:** one flag per user per story or comment.
- **Search and paging:** title search and tag counting load rows and filter or
  count in Rust. Correct on JSON and SQLite, not indexed for large archives.
- **Database scope:** the default JSON store is single-process. SQLite schema
  creation and nullable unique vote indexes are tested, but the app tests use
  the in-memory adapter. Recount and save are not row-locked across processes.
- **Unviewed UI:** pages and forms were checked through rendered HTML and the
  router. The stylesheet and layout were not viewed in a browser during this
  milestone; confirm spacing and mobile layout with a manual pass.
- **No comment edit link:** the edit route and form are mounted and tested, but
  the comment partial does not show an Edit link yet.

## Read next

- [Lobsters README](../lobsters/README.md)
- [Architecture](../lobsters/docs/ARCHITECTURE.md)
- [Operations](../lobsters/docs/OPERATIONS.md)
- [Testing](../lobsters/docs/TESTING.md)
- [Lobsters specification](../docs/port-specs/lobsters.md)
- [Solidus on iron](solidus-on-iron.html)
- [App and contribution map](../APPS.md)
