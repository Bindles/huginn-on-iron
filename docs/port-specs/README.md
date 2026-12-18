# Porting three Ruby apps onto iron

Three clean-room port specifications: **Lobsters**, **Solidus** and **Huginn**.
Each is an app built on [`iron`](https://github.com/Bindles/iron) — Rails'
conventions on tokio and axum, server-rendered through iron's ERB subset.

- [lobsters.md](lobsters.md) — link aggregator and threaded discussion (BSD-3 source)
- [solidus.md](solidus.md) — storefront: catalog, cart, checkout (BSD-3 source)
- [huginn.md](huginn.md) — agents that poll the web and act (MIT source)
- [API-PROBE.md](API-PROBE.md) — what the framework actually has, and where these specs diverge

All three are **clean-room**: the Ruby app is read for behaviour and data shape,
every line of Rust is written fresh. That keeps the GPL/AGPL sources
(Discourse, Redmine, Mastodon) usable as references later without a licensing
question.

## What "feature parity" means here

Parity with the **public surface a user or admin actually touches**, plus the
data model it implies. Not parity with every internal subsystem: Spree's
promotion rule engine, Lobsters' hat system and Huginn's JavaScript agent are
each their own project. Every spec ends with an explicit *not in parity* list
and the reason, so the boundary is a decision rather than an omission.

## The iron API these specs are written against

Read from the framework at `vendor/iron`, pinned at commit
`f2644243e414bc86c9c1cccc822fa980d4de581d` (2026-12-08), not from its README:

| Need | API that exists |
|---|---|
| Resource routes | `resources::<C>`, `resources_only`, `resources_except`, `nested_resources`, `member_route` (GET only), `collection_route` (GET only), `get`/`post`/`put`/`patch`/`delete`, `namespace`, `scope`, `shallow`, `constrain`, `root` |
| Queries | `where_eq/not/gt/gte/lt/lte/like/in/not_in/null/not_null`, `or`, `joins`, `order_*`, `limit`, `offset`, **`page(page, per_page)`**, `find_by`, `pluck`, `sum`, `average`, `minimum`, `maximum`, `group_by`/`having`/`counts`, `find_or_create_by`, `delete_all` |
| Associations | `has_many`, `has_many_where`, `has_many_where_eq`, `has_one`, `belongs_to`, `has_many_count`, `has_many_dependent`, `has_many_through`, `has_and_belongs_to_many`, `preload`, `preload_belongs_to`, `preload_through`, `preload_nested` |
| Schema | `create_table`, `drop_table`, `string(name, max)`, `text`, `integer`, `bigint`, `float`, `boolean`, `json`, `references`, `timestamps`, `timestamp(name)`, `add_column`, `change_column`, `remove_column`, `rename_column`, `add_index`, `add_unique_index` |
| Controllers | `Controller` trait, `iron::controller_context!()`, `filters()` + `run_filter`, `ctx.permit`, `Params::nested_rows`, `ctx.assign`/`assign_json`, `ctx.render`, `render_template`, `ctx.redirect_to`, `ctx.flash_mut()`, `ctx.session_mut()`, `ctx.multipart()`, `rescue_from` |
| Data access | `Model::find/query/count/save/destroy`, `db.has_many`, `db.save_with_nested`, `Database::transaction` (snapshot), five adapters |
| Layer 5 | `iron-jobs` (Job, JobCodec, Queue, enqueue/perform_all, memory/inline/file adapters), `iron-mail` (Mailer, Mail, SmtpTransport, deliver_later), `iron-cable` (Channel, Server, FileBus), `iron-storage` (DiskService, attachments, Blob) |
| Views | ERB subset, layouts, partials, `content_for`, `form_with`/`form_with_resource`/`fields_for`, `form_tag`, field helpers, `button_to`, `asset_path`, `t()`, `pluralize`, `truncate`, `time_ago`, `number_to_currency`, `urls.*`, `join_path` |

## Four constraints that shape every port

1. **There is no helper registration.** `view::helpers::call` is a fixed
   `match` table. App-specific formatting cannot be added as a helper; it must
   be computed in Rust and assigned as JSON, or expressed with the helpers that
   exist.
2. **Templates cannot call methods.** The grammar reads JSON paths
   (`post.title`), iterates (`@posts.each do |post|`), and calls the fixed
   helper set with positional arguments. So a threaded comment tree, a formatted
   money total or a "did I vote on this" flag is **built as a view-model in the
   controller** and `assign_json`-ed. Every spec below lists the view-models its
   pages need.
3. **There is no password hashing in iron.** Sessions, CSRF and the
   `password_confirmation` validation exist; hashing does not. All three apps
   need users, so each app crate gains an `auth` module over `argon2` (its own
   dependency, justified in the app, not the framework).
4. **There are no counter caches and no DB-level cascades.** `score`,
   `comments_count` and `stock_count` are maintained by application code;
   deleting a parent removes children explicitly (`has_many_dependent` or a
   query). Transactions are snapshot copies, so hot paths (a vote, a cart
   update) are single writes rather than wrapped transactions.

## Build order

Lobsters → Solidus → Huginn. Lobsters uses only APIs that already exist and
proves the resource DSL on a real domain; Solidus adds money, state and
checkout; Huginn is the only one that needs a scheduler loop, which is app code
over `iron-jobs` rather than a framework change. Building in this order means
each app's shared pieces (auth module, pager partial, presenter pattern) land
once and get reused.

## Verification status

These specs were written against the framework source (router, ORM, migrations,
controller, view engine, helpers, jobs, mail, cable, storage). The API surface
has since been compiled and exercised in [`api-probe/`](../../api-probe) (17
tests, fmt and clippy clean); see [API-PROBE.md](API-PROBE.md) for the claims
that had to change before app code. **Huginn is now implemented** in
[`huginn/`](../../huginn) with 36 tests, including the scheduler, a two-process
scheduler and queue run, HTTP agents, propagation and every page. Its
[README](../../huginn/README.md), [architecture notes](../../huginn/docs/ARCHITECTURE.md),
[build log](../../blog/huginn-on-iron.html) and [app map](../../APPS.md)
are the current documentation entry points. **Lobsters is now implemented** in
[`lobsters/`](../../lobsters) with 17 tests (10 unit, 7 app), fmt and clippy
clean; see its [README](../../lobsters/README.md) and
[testing guide](../../lobsters/docs/TESTING.md). **Solidus now has a working
core** in [`solidus/`](../../solidus) (package `storefront`) with 17 tests
(8 unit, 9 app), fmt and clippy clean, covering catalog, cart, promotions,
checkout, orders and an admin skeleton; order confirmation mail and some admin
features remain open. See the [Solidus README](../../solidus/README.md) and
[Solidus spec](solidus.md).

## Ruby gem ports

A second, smaller track ports Ruby gem behaviour as the dependency-free
`gemports` library in [`gem-ports/`](../../gem-ports/README.md). The research
registry of 40 gems with GitHub links, licences and port notes is
[`ruby-gem-candidates.md`](ruby-gem-candidates.md). Ten gems have expanded
clean-room ports with 233 unit tests, fmt and clippy clean, and 422/422 curated
differential cases matching the real Ruby gems (verified with `rust-anything`
in a temporary harness), plus generated checks: 1195/1195 and 1196/1196 built-in
fuzz cases, 1131/1131 focused generated cases and 733/743 custom Dentaku cases
with 10 documented object-inspect/timezone/Rational differences. These are
broad tested results, not exhaustive Ruby parity; see the
[testing limits](../../gem-ports/docs/TESTING.md). 30 remain candidates;
Brakeman is listed as a non-commercial-licence candidate only.
