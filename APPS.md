# App, project and contribution map

Last updated: 2026-12-18

This is the central tracker for every app, framework project, contribution and
document in this workspace. Add one row for each new item and link its README,
architecture notes, operations notes, tests and blog post.

## How to use this map

1. Add the app or project to the registry table.
2. Add its README and document links.
3. Add a contribution row when work is delivered. Include the commit id.
4. Add a blog post for the release or milestone.
5. Set **Last checked** to the date you last ran the app's checks.
6. Record limits honestly. A known gap is part of the map.

## App registry

| App or project | Kind | Status | Source | Code | README | Docs | Blog | Last checked |
|---|---|---|---|---|---|---|---|---|
| **Huginn on iron** | Agent automation web app | **Complete** — 36 tests incl. two live processes; see [Testing](huginn/docs/TESTING.md) | Huginn, MIT | [`huginn/`](huginn/) | [`README`](huginn/README.md) | [Architecture](huginn/docs/ARCHITECTURE.md) · [Operations](huginn/docs/OPERATIONS.md) · [Agents](huginn/docs/AGENT-OPTIONS.md) · [Tests](huginn/docs/TESTING.md) | [Post](blog/huginn-on-iron.html) · [Source](blog/2026-12-08-huginn-on-iron.md) | 2026-12-18 |
| **API probe** | iron reference harness | **Verified** — 17 tests, fmt and clippy clean; see [README](api-probe/README.md) | iron | [`api-probe/`](api-probe/) | [`README`](api-probe/README.md) | [API probe notes](docs/port-specs/API-PROBE.md) | [Post](blog/iron-api-probe.html) · [Source](blog/2026-12-09-iron-api-probe.md) | 2026-12-09 |
| **iron** | Rust web framework | Pinned submodule, not modified here | iron, MIT | `vendor/iron` | [iron README](https://github.com/Bindles/iron/blob/f2644243e414bc86c9c1cccc822fa980d4de581d/README.md) | [Porting notes](https://github.com/Bindles/iron/blob/f2644243e414bc86c9c1cccc822fa980d4de581d/PORTING.md) | — | 2026-12-08 |
| **Lobsters port** | Link aggregator web app | **Complete first port** — 17 tests (10 unit, 7 app); see [Testing](lobsters/docs/TESTING.md) | Lobsters, BSD-3 | [`lobsters/`](lobsters/) | [`README`](lobsters/README.md) | [Architecture](lobsters/docs/ARCHITECTURE.md) · [Operations](lobsters/docs/OPERATIONS.md) · [Tests](lobsters/docs/TESTING.md) · [Spec](docs/port-specs/lobsters.md) | [Post](blog/lobsters-on-iron.html) · [Source](blog/2026-12-18-lobsters-on-iron.md) | 2026-12-18 |
| **Solidus port** | Storefront web app | **Working core** — catalog, cart, promotions, checkout, orders, admin skeleton; 17 tests (8 unit, 9 app); mail and admin gaps listed | Solidus, BSD-3 | [`solidus/`](solidus/) | [`README`](solidus/README.md) | [Architecture](solidus/docs/ARCHITECTURE.md) · [Operations](solidus/docs/OPERATIONS.md) · [Tests](solidus/docs/TESTING.md) · [Spec](docs/port-specs/solidus.md) | [Post](blog/solidus-on-iron.html) · [Source](blog/2026-12-18-solidus-on-iron.md) | 2026-12-18 |
| **Ruby gem ports** | Ten expanded Rust library gem ports | **Expanded ports** — 233 tests; 422/422 curated differential cases plus 4,255/4,265 generated cases match (10 documented Dentaku representation/timezone limits); see [Testing](gem-ports/docs/TESTING.md) | 10 Ruby gems, see [gem map](#ruby-gem-port-map) | [`gem-ports/`](gem-ports/) | [`README`](gem-ports/README.md) | [Architecture](gem-ports/docs/ARCHITECTURE.md) · [Operations](gem-ports/docs/OPERATIONS.md) · [Tests](gem-ports/docs/TESTING.md) · [Candidates](docs/port-specs/ruby-gem-candidates.md) | [Post](blog/ruby-gem-ports.html) · [Source](blog/2026-12-18-ruby-gem-ports.md) | 2026-12-18 |

## Repository and dependency state

- The workspace is a Git repository on branch `main`, tracking `origin/main`
  at <https://github.com/Bindles/huginn-on-iron> (public).
- First commit: `254f294` (93 files: app, tests, docs, map and blog).
- Release tag: `v0.1.0` marks the earlier Huginn + API probe release. It is
  pushed to `origin` and is not moved by later work.
- `vendor/iron` is a Git submodule at
  [`f2644243e414bc86c9c1cccc822fa980d4de581d`](https://github.com/Bindles/iron/tree/f2644243e414bc86c9c1cccc822fa980d4de581d).
- A fresh checkout needs:
  ```sh
  git submodule update --init --recursive
  ```
- Runtime data is not committed: `huginn/db/`, `huginn/storage/`,
  `api-probe/tmp/`, every `target/` folder and `.freebuff/`.
- Each app crate commits its `Cargo.lock` (`huginn/`, `lobsters/`, `solidus/`,
  `gem-ports/`, `api-probe/`) so the dependency graph is reproducible.

## Documentation registry

| Document | Purpose | Status |
|---|---|---|
| [`README.md`](README.md) | Workspace entry point | Current |
| [`docs/README.md`](docs/README.md) | Documentation index | Current |
| [`docs/port-specs/README.md`](docs/port-specs/README.md) | Port method and build order | Current |
| [`docs/port-specs/huginn.md`](docs/port-specs/huginn.md) | Huginn behaviour specification | Implemented |
| [`docs/port-specs/lobsters.md`](docs/port-specs/lobsters.md) | Lobsters behaviour specification | Implemented |
| [`docs/port-specs/solidus.md`](docs/port-specs/solidus.md) | Solidus behaviour specification | Working core |
| [`docs/port-specs/ruby-gem-candidates.md`](docs/port-specs/ruby-gem-candidates.md) | 40 Ruby gem port candidates and licence notes | Current |
| [`docs/port-specs/API-PROBE.md`](docs/port-specs/API-PROBE.md) | Framework API evidence | Reference |
| [`api-probe/README.md`](api-probe/README.md) | iron API reference harness, coverage and limits | Current |
| [`huginn/README.md`](huginn/README.md) | App quick start and overview | Current |
| [`huginn/docs/ARCHITECTURE.md`](huginn/docs/ARCHITECTURE.md) | Data flow and design | Current |
| [`huginn/docs/OPERATIONS.md`](huginn/docs/OPERATIONS.md) | Run, configure, recover | Current |
| [`huginn/docs/AGENT-OPTIONS.md`](huginn/docs/AGENT-OPTIONS.md) | Agent option reference | Current |
| [`huginn/docs/TESTING.md`](huginn/docs/TESTING.md) | Test coverage and commands | Current |
| [`lobsters/README.md`](lobsters/README.md) | Lobsters quick start and overview | Current |
| [`lobsters/docs/ARCHITECTURE.md`](lobsters/docs/ARCHITECTURE.md) | Lobsters data flow and design | Current |
| [`lobsters/docs/OPERATIONS.md`](lobsters/docs/OPERATIONS.md) | Lobsters run, configure, recover | Current |
| [`lobsters/docs/TESTING.md`](lobsters/docs/TESTING.md) | Lobsters test coverage and commands | Current |
| [`solidus/README.md`](solidus/README.md) | Solidus quick start, routes and limits | Current |
| [`solidus/docs/ARCHITECTURE.md`](solidus/docs/ARCHITECTURE.md) | Solidus state, totals and data model | Current |
| [`solidus/docs/OPERATIONS.md`](solidus/docs/OPERATIONS.md) | Solidus run, shop, admin, recover | Current |
| [`solidus/docs/TESTING.md`](solidus/docs/TESTING.md) | Solidus test coverage and commands | Current |
| [`gem-ports/README.md`](gem-ports/README.md) | Ten Ruby gem ports: modules and limits | Current |
| [`gem-ports/docs/ARCHITECTURE.md`](gem-ports/docs/ARCHITECTURE.md) | Gem port module design and data flow | Current |
| [`gem-ports/docs/OPERATIONS.md`](gem-ports/docs/OPERATIONS.md) | Gem port build, use and state limits | Current |
| [`gem-ports/docs/TESTING.md`](gem-ports/docs/TESTING.md) | Gem port test coverage and gaps | Current |
| [`blog/index.html`](blog/index.html) | Browsable build log | Current |
| [`blog/README.md`](blog/README.md) | Blog source index and format | Current |

## Ruby gem port map

Forty Ruby gems not already in this map, verified on GitHub on 2026-12-18.
The first ten have expanded clean-room Rust ports in
[`gem-ports/`](gem-ports/README.md): 233 unit tests pass, 422 of 422 curated
differential cases and 4,255 of 4,265 generated differential cases match the
real Ruby gems (10 documented Dentaku representation/timezone limits). The
other 30 are candidates; see the
[candidate registry](docs/port-specs/ruby-gem-candidates.md) for methods and
licence notes.

| # | Gem | Licence | Area | Status |
|---:|---|---|---|---|
| 1 | [FriendlyId](https://github.com/norman/friendly_id) | MIT | Slugs and permalinks | [Ported](gem-ports/src/friendly_id.rs) |
| 2 | [Pagy](https://github.com/ddnexus/pagy) | MIT | Pagination | [Ported](gem-ports/src/pagy.rs) |
| 3 | [AASM](https://github.com/aasm/aasm) | MIT | State machines | [Ported](gem-ports/src/aasm.rs) |
| 4 | [Rack::Attack](https://github.com/rack/rack-attack) | MIT | Request blocking and throttling | [Ported](gem-ports/src/rack_attack.rs) |
| 5 | [Dentaku](https://github.com/rubysolo/dentaku) | MIT | Formula parser and evaluator | [Ported](gem-ports/src/dentaku.rs) |
| 6 | [http_accept_language](https://github.com/iain/http_accept_language) | MIT (gemspec) | Locale negotiation | [Ported](gem-ports/src/http_accept_language.rs) |
| 7 | [Marcel](https://github.com/rails/marcel) | Apache-2.0 | MIME detection | [Ported](gem-ports/src/marcel.rs) |
| 8 | [Diff::LCS](https://github.com/halostatue/diff-lcs) | MIT / Artistic-1.0-Perl / GPL-2.0-or-later | Sequence and text diff | [Ported](gem-ports/src/diff_lcs.rs) |
| 9 | [Redcarpet](https://github.com/vmg/redcarpet) | MIT | Markdown | [Ported](gem-ports/src/redcarpet.rs) |
| 10 | [Rinku](https://github.com/vmg/rinku) | ISC | Autolinking | [Ported](gem-ports/src/rinku.rs) |
| 11 | [Devise](https://github.com/heartcombo/devise) | MIT | Authentication | Candidate |
| 12 | [Pundit](https://github.com/varvet/pundit) | MIT | Authorization | Candidate |
| 13 | [CanCanCan](https://github.com/coorasse/cancancan) | MIT | Authorization | Candidate |
| 14 | [Sidekiq](https://github.com/sidekiq/sidekiq) | LGPL-3.0 | Background jobs | Candidate |
| 15 | [Resque](https://github.com/resque/resque) | MIT | Background jobs | Candidate |
| 16 | [Faraday](https://github.com/lostisland/faraday) | MIT | HTTP client | Candidate |
| 17 | [HTTParty](https://github.com/jnunemaker/httparty) | MIT | HTTP client | Candidate |
| 18 | [Nokogiri](https://github.com/sparklemotion/nokogiri) | MIT | HTML/XML parsing | Candidate |
| 19 | [Kramdown](https://github.com/gettalong/kramdown) | MIT | Markdown | Candidate |
| 20 | [Rouge](https://github.com/rouge-ruby/rouge) | MIT | Syntax highlighting | Candidate |
| 21 | [Liquid](https://github.com/Shopify/liquid) | MIT | Templates | Candidate |
| 22 | [Slim](https://github.com/slim-template/slim) | MIT | Templates | Candidate |
| 23 | [Haml](https://github.com/haml/haml) | MIT | Templates | Candidate |
| 24 | [Minitest](https://github.com/minitest/minitest) | MIT (README) | Testing | Candidate |
| 25 | [FactoryBot](https://github.com/thoughtbot/factory_bot) | MIT | Test data | Candidate |
| 26 | [RuboCop](https://github.com/rubocop/rubocop) | MIT | Static analysis | Candidate |
| 27 | [Brakeman](https://github.com/presidentbeef/brakeman) | Custom: Brakeman Public Use License | Security scanning | Candidate (non-commercial licence) |
| 28 | [Puma](https://github.com/puma/puma) | BSD-3-Clause | App server | Candidate |
| 29 | [Sinatra](https://github.com/sinatra/sinatra) | MIT | Web framework | Candidate |
| 30 | [Rack](https://github.com/rack/rack) | MIT | Web server interface | Candidate |
| 31 | [Roda](https://github.com/jeremyevans/roda) | MIT | Routing toolkit | Candidate |
| 32 | [Hanami](https://github.com/hanami/hanami) | MIT | Web framework | Candidate |
| 33 | [Grape](https://github.com/ruby-grape/grape) | MIT | REST APIs | Candidate |
| 34 | [Thor](https://github.com/rails/thor) | MIT | CLI toolkit | Candidate |
| 35 | [Jekyll](https://github.com/jekyll/jekyll) | MIT | Static site generator | Candidate |
| 36 | [Kaminari](https://github.com/kaminari/kaminari) | MIT | Pagination | Candidate |
| 37 | [Ransack](https://github.com/activerecord-hackery/ransack) | MIT | Search and sorting | Candidate |
| 38 | [PaperTrail](https://github.com/paper-trail-gem/paper_trail) | MIT | Audit history | Candidate |
| 39 | [Sequel](https://github.com/jeremyevans/sequel) | MIT | Database toolkit | Candidate |
| 40 | [Money](https://github.com/RubyMoney/money) | MIT | Money and currency | Candidate |

## Contribution log

| Date | Work | Where | Commit | Evidence |
|---|---|---|---|---|
| 2026-12-08 | Built the complete Huginn port: five agents, auth, scheduler, queue, propagation, scenarios, UI | [`huginn/`](huginn/) | `254f294` | App test suite passed; fmt and clippy clean; live server check |
| 2026-12-08 | Added durable RSS dedupe and digest state, Post formats, durable scheduler claims and retries | [`huginn/src/`](huginn/src/) | `254f294` | Unit and pipeline tests |
| 2026-12-08 | Added the workspace README, app map, browsable blog and full app documentation | [`README.md`](README.md), [`APPS.md`](APPS.md), [`blog/`](blog/), [`huginn/docs/`](huginn/docs/) | `v0.1.0` | Local-link check passed in the committed archive; docs review |
| 2026-12-09 | Polished the Huginn UI: responsive filters, tables and forms; readable run times; empty states; delete guards; validated first-run admin config | [`huginn/`](huginn/), [`blog/`](blog/) | `9ccb919`, `55828ae` | 35 tests; fmt and clippy clean; clean-database admin env checks; browser checks |
| 2026-12-09 | Published the workspace to GitHub with `main` and tag `v0.1.0` | [`README.md`](README.md), [`APPS.md`](APPS.md) | `af43b1e` | Remote refs match local HEAD and tag |
| 2026-12-09 | Finalized the iron API probe reference: README, coverage table, corrections, blog post, served docs and mobile blog header | [`api-probe/`](api-probe/), [`docs/`](docs/), [`blog/`](blog/), [`README.md`](README.md) | `55828ae` | 17 probe tests; 35 app tests; 202 local links; blog pages and probe examples served with HTTP 200 |
| 2026-12-18 | Added the cross-process queue lock and a real two-process scheduler and queue test; documented SQLite multi-process operation | [`huginn/`](huginn/), [`APPS.md`](APPS.md), [`docs/`](docs/), [`blog/`](blog/) | `9e1ed26`, `6a59e56` | 36 tests pass; fmt and clippy clean; two live processes produced 15 runs, 15 events and 14 HTTP requests once |
| 2026-12-18 | Polished and optimized Huginn list queries, job runtimes and filtered empty states; extended paging and delete-cleanup coverage | [`huginn/`](huginn/), [`docs/`](docs/) | `68c6f9e` | 36 tests pass; fmt and clippy clean; filtered paging with tied timestamps and link cleanup verified |
| 2026-12-18 | Built the complete first Lobsters port: stories, tags, threaded comments, votes, moderation, invitations, profiles, docs, blog post and workspace updates | [`lobsters/`](lobsters/), [`docs/port-specs/lobsters.md`](docs/port-specs/lobsters.md), [`blog/`](blog/) | `07b92a7` | 17 tests pass (10 unit, 7 app); fmt and clippy clean; local links checked; browser UI not viewed |
| 2026-12-18 | Built the Solidus storefront working core: catalog, cart, promotions, checkout, orders, admin skeleton, docs, blog post and workspace updates | [`solidus/`](solidus/), [`docs/port-specs/solidus.md`](docs/port-specs/solidus.md), [`blog/`](blog/) | `07b92a7` | 17 tests pass (8 unit, 9 app); fmt and clippy clean; local links checked; browser UI not viewed |
| 2026-12-18 | Researched 40 Ruby gems through GitHub and added the candidate registry and 40-row gem map | [`docs/port-specs/ruby-gem-candidates.md`](docs/port-specs/ruby-gem-candidates.md), [`APPS.md`](APPS.md) | `cf98bb2` | GitHub repository and licence metadata checked 2026-12-18; local links verified |
| 2026-12-18 | Ported ten Ruby gems into the `gemports` Rust library with tests, docs, blog post and workspace updates | [`gem-ports/`](gem-ports/), [`blog/`](blog/) | `cf98bb2` | 48 tests pass; fmt and clippy clean; 495 local links checked; focused library ports, no Go code and no browser check |
| 2026-12-18 | Expanded all ten Ruby gem ports with broad tested parity; updated README, architecture, operations, testing, candidate notes, blog post and map | [`gem-ports/`](gem-ports/), [`docs/port-specs/`](docs/port-specs/), [`blog/`](blog/), [`APPS.md`](APPS.md) | `c13e611` | 228 tests pass; fmt and clippy clean; `rust-anything` exact 422/422 cases across 40 functions; 11 edited docs link-checked; no browser check |
| 2026-12-18 | Matched remaining gem-port audit findings and recorded honest generated parity checks: Dentaku dependency/static validation, multi-character parameter separators, Redcarpet wildcard emphasis, regression tests and doc limits | [`gem-ports/`](gem-ports/), [`docs/port-specs/`](docs/port-specs/), [`blog/`](blog/), [`APPS.md`](APPS.md) | `b88df19` | 233 tests pass; fmt and clippy clean; 422/422 curated, 1195/1195 and 1196/1196 fuzz, 1131/1131 focused and 733/743 Dentaku cases (10 documented representation/timezone limits); 277 local links exist; no browser check |
| 2026-12-18 | Reviewed the final gem port changes: removed dead helpers and fields, shared Redcarpet fence and escape helpers, fixed StripDown fence/paragraph/reference and escaped UTF-8 edges; corrected map and doc wording | [`gem-ports/`](gem-ports/), [`docs/port-specs/`](docs/port-specs/), [`APPS.md`](APPS.md) | `5b69e05` | 233 tests pass; fmt and clippy clean; 422/422 curated, 1195/1195 and 1196/1196 fuzz, 1131/1131 focused and 733/743 Dentaku cases match again (10 documented limits); local links checked; no browser check |
| Earlier | Verified the framework API surface with a probe app | [`api-probe/`](api-probe/) | pre-repository | 17 probe tests at probe time |

## New app template

Copy this block into the registry when adding an app:

```markdown
| **App name** | App kind | Status | Source and licence | `path/` | `path/README.md` | Architecture · Operations · Tests | Post · Source | YYYY-MM-DD |
```

Minimum documentation for each new app:

- `README.md`: purpose, quick start, configuration, tests, limits.
- `docs/ARCHITECTURE.md`: components, data flow and data model.
- `docs/OPERATIONS.md`: environment, database, queue, reset and recovery.
- `docs/TESTING.md`: commands, coverage and what is not proven.
- One blog entry for the milestone (HTML page plus Markdown source).
- One row in this map with a commit id and a last-checked date.

## Known gaps across the workspace

- The Ruby gem ports are expanded pure-Rust ports with 233 unit tests, 422/422
  curated differential cases and 4,255/4,265 generated differential cases
  matching the real Ruby gems. The 10 gaps are Dentaku Ruby object-id inspect
  strings, local-timezone vs UTC date output and Rational vs numeric display.
  Some Rack/Pagy/Active Support edge adaptations live in the temporary harness,
  not the crate. They remain library ports: no ActiveRecord, Rails or Rack
  runtime, no Ruby object bridge and no exhaustive upstream test replay. Each
  module documents its gaps in [`gem-ports/README.md`](gem-ports/README.md).
  The other 30 candidates in the
  [candidate registry](docs/port-specs/ruby-gem-candidates.md) have no code.
  Brakeman is listed as a candidate only because its licence is non-commercial.
- Solidus is a working core, not full parity yet: no order confirmation
  e-mail, billing copies shipping, no admin promotion UI, new variants get no
  option values, order state changes only cancel open orders, no refunds or
  returns, fixed tax/shipping, USD orders, fake payment gateway only. App tests
  use the in-memory adapter; SQLite schema creation is tested.
- Lobsters is a complete first port with documented divergences: no hats, mail
  digests, Markdown, shortcuts, sponsored stories, Twitter posting or tag
  hotness UI; random short ids, hotness refreshed on activity only, comment
  tree depth capped at 8, optional invitation codes. Comment edit has a route
  and form but no Edit link in the comment partial. App tests use the in-memory
  adapter; SQLite schema and unique vote indexes are tested.
- Neither new app was viewed in a browser during the 2026-12-18 milestone;
  coverage is through rendered HTML, statuses and database rows. Neither has a
  multi-process SQLite test.
- The API probe is a reference harness, not a published crate. It has no binary
  and does not test network database adapters.
- Huginn does not implement JavaScript agents, third-party senders, full
  Liquid, OAuth credentials, dry-run previews or a graph UI.
- Huginn's two-process deployment requires SQLite. Two live app processes and
  the shared queue lock are tested, but `iron`'s JSON database adapter keeps
  state in memory and remains single-process only.
- A late retry failure can still duplicate a delivery in a rare case.
- `vendor/iron` is a pinned submodule. A build needs it initialized; the
  repository does not copy the framework source into the app.
- The blog stores each post as Markdown source and rendered HTML. Update both
  when the evidence changes, or add a generator in a later pass.
