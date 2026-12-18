# Iron ports and apps

This workspace holds clean-room ports of Ruby web apps to
[`iron`](https://github.com/Bindles/iron), the Rust web framework in
`vendor/iron`, plus expanded clean-room Rust library ports of Ruby gems. It
has five code projects:

- **Huginn on iron** — a working agent-automation app with a scheduler, event
  pipeline and browser UI.
- **Lobsters on iron** — a complete first port of the link aggregator: stories,
  tags, threaded comments, votes, moderation and profiles.
- **Solidus on iron** — a working storefront core: catalog, cart, promotions,
  checkout, orders and admin. Order mail and some admin features are still
  open.
- **Ruby gem ports** — ten expanded clean-room Rust library ports of Ruby
  gems: FriendlyId, Pagy, AASM, Rack::Attack, Dentaku, http_accept_language,
  Marcel, Diff::LCS, Redcarpet and Rinku. The 233 unit tests pass, and 422 of
  422 curated differential cases match the real Ruby gems, with additional
  generated checks and documented limits. A candidate registry lists 40 gems
  checked on GitHub.
- **iron API probe** — a tested reference harness for Rust developers who build
  on `iron`, with the framework corrections the ports depend on.

## Start here

| I want to... | Open |
|---|---|
| View, clone or back up the repository | <https://github.com/Bindles/huginn-on-iron> (public, `main` and tag `v0.1.0`) |
| Run the finished Huginn app | [`huginn/README.md`](huginn/README.md) |
| Run the Lobsters port | [`lobsters/README.md`](lobsters/README.md) |
| Run the Solidus storefront core | [`solidus/README.md`](solidus/README.md) |
| Inspect the Ruby gem ports | [`gem-ports/README.md`](gem-ports/README.md) |
| See 40 Ruby gem port candidates | [`docs/port-specs/ruby-gem-candidates.md`](docs/port-specs/ruby-gem-candidates.md) |
| Use the iron API reference | [`api-probe/README.md`](api-probe/README.md) |
| See every app, status and document | [`APPS.md`](APPS.md) |
| Read the build story | [`blog/index.html`](blog/index.html) (open it directly, or run `bun blog/serve.js`; Bun is optional) |
| Read the port specifications | [`docs/port-specs/README.md`](docs/port-specs/README.md) |
| Understand the Huginn architecture | [`huginn/docs/ARCHITECTURE.md`](huginn/docs/ARCHITECTURE.md) |
| Operate or reset Huginn | [`huginn/docs/OPERATIONS.md`](huginn/docs/OPERATIONS.md) |
| Configure a Huginn agent | [`huginn/docs/AGENT-OPTIONS.md`](huginn/docs/AGENT-OPTIONS.md) |
| Check what Huginn tests prove | [`huginn/docs/TESTING.md`](huginn/docs/TESTING.md) |
| Lobsters architecture, operations and tests | [`lobsters/docs/ARCHITECTURE.md`](lobsters/docs/ARCHITECTURE.md) · [Operations](lobsters/docs/OPERATIONS.md) · [Testing](lobsters/docs/TESTING.md) |
| Solidus architecture, operations and tests | [`solidus/docs/ARCHITECTURE.md`](solidus/docs/ARCHITECTURE.md) · [Operations](solidus/docs/OPERATIONS.md) · [Testing](solidus/docs/TESTING.md) |
| Ruby gem ports architecture, operations and tests | [`gem-ports/docs/ARCHITECTURE.md`](gem-ports/docs/ARCHITECTURE.md) · [Operations](gem-ports/docs/OPERATIONS.md) · [Testing](gem-ports/docs/TESTING.md) |

## The apps

**Huginn on iron** implements five Huginn agent types: Website, RSS, Post,
Digest and Trigger. It includes agent CRUD, sign-in, schedules, a durable job
queue, event propagation, scenarios, logs, event search and a server-rendered
UI.

The public repository is
<https://github.com/Bindles/huginn-on-iron>. Clone it with its submodule:

```sh
git clone --recurse-submodules https://github.com/Bindles/huginn-on-iron.git
```

This repository uses a Git submodule for iron. On an existing checkout, run:

```sh
git submodule update --init --recursive
```

The submodule is pinned to iron commit
`f2644243e414bc86c9c1cccc822fa980d4de581d`.

```sh
cargo run --manifest-path huginn/Cargo.toml
```

Open <http://127.0.0.1:3000> and sign in with `admin@example.com` /
`password`.

**Lobsters on iron** (`lobsters/`) covers sign-up and sign-in, link and text
stories with tags, hottest/newest/recent lists, threaded comments, story and
comment votes, saves, flags, invitations, profiles, title search and a
moderator queue. The first sign-up becomes admin and moderator; five starter
tags are seeded. Run it with:

```sh
cargo run --manifest-path lobsters/Cargo.toml
```

The default database is `lobsters/db/development.json`. Read
[`lobsters/README.md`](lobsters/README.md) for routes and limits.

**Solidus on iron** (`solidus/`, package `storefront`) is a working storefront
core: seeded catalog with three products and six variants, guest and signed-in
cart with adoption, one-code percent/fixed promotions, a guarded five-step
checkout with a fake payment gateway, stock decrement, order history and an
admin skeleton for products, variants, stock and open-order cancel. Order
confirmation mail, separate billing entry and some admin features are not
built yet. Run it with:

```sh
cargo run --manifest-path solidus/Cargo.toml
```

The default database is `solidus/db/development.json`. Read
[`solidus/README.md`](solidus/README.md) for routes, the demo promotion and
known gaps.

**Ruby gem ports** (`gem-ports/`, library `gemports`) are ten expanded
clean-room ports of Ruby gem behaviour in pure Rust with no third-party
dependencies: FriendlyId slugs/scopes/history, Pagy pagination/counters/URLs,
AASM state machines/callbacks, Rack::Attack rules/caches, Dentaku formulas,
Accept-Language parsing/middleware, Marcel MIME detection, Diff::LCS
diffs/patches, an optioned Redcarpet Markdown engine and Rinku autolinking.
Each module lists its limits. Run the tests with:

```sh
cargo test --manifest-path gem-ports/Cargo.toml
```

The [Ruby gem candidate registry](docs/port-specs/ruby-gem-candidates.md) has
40 gems checked through GitHub on 2026-12-18, with links and licences. Ten are
ported; 30 remain candidates.

Current verification (2026-12-18):

- Huginn: 36 tests pass, including a real two-process scheduler and queue run
  on SQLite and a shared locked queue; `cargo fmt --check` and
  `cargo clippy --all-targets -- -D warnings` pass.
- Lobsters: 17 tests pass (10 unit, 7 app); `cargo fmt --check` and
  `cargo clippy --all-targets -- -D warnings` pass.
- Solidus: 17 tests pass (8 unit, 9 app); `cargo fmt --check` and
  `cargo clippy --all-targets -- -D warnings` pass.
- Ruby gem ports: 233 unit tests pass; `cargo fmt --check` and
  `cargo clippy --all-targets -- -D warnings` pass; 422/422 curated differential
  cases match the real Ruby gems, plus 1195/1195 and 1196/1196 built-in fuzz
  cases, 1131/1131 focused generated cases and 733/743 custom Dentaku cases
  (10 known representation/timezone differences). Known limits and harness-only
  adapters are in [`gem-ports/docs/TESTING.md`](gem-ports/docs/TESTING.md).
- API probe: 17 tests pass; `cargo fmt --check` and
  `cargo clippy --all-targets -- -D warnings` pass (last checked 2026-12-09).
- The blog and its linked documents serve from the workspace root.

Huginn and the API probe were not re-run for the 2026-12-18 Lobsters, Solidus
and gem port additions. The test guides are the canonical coverage records;
this is a dated snapshot.

## The reference harness

The **iron API probe** compiles every framework shape the port specifications
use and tests the claims a compiler cannot see. It documents where the
specifications were wrong and gives Rust developers checked examples for
routes, models, migrations, queries, controllers, views and the layer-5 crates.

```sh
cargo test --manifest-path api-probe/Cargo.toml
```

Read [`api-probe/README.md`](api-probe/README.md) for the coverage table,
limits and how to use it as a reference. Read
[`docs/port-specs/API-PROBE.md`](docs/port-specs/API-PROBE.md) for the
corrections. The probe is a harness, not a published crate: it has no binary,
publishes nothing, and stays pinned to the same `vendor/iron` commit as Huginn.

## Workspace layout

```text
.
├── README.md                 this entry point
├── APPS.md                   app, documentation and contribution map
├── blog/                     build logs and release notes
├── docs/
│   ├── README.md             documentation index
│   └── port-specs/           clean-room specs and gem candidate registry
├── huginn/                   completed Huginn port
├── lobsters/                 completed first Lobsters port
├── solidus/                  working Solidus storefront core
├── gem-ports/                ten expanded Ruby gem ports (library)
├── api-probe/                framework API verification harness
└── vendor/iron/              iron submodule, pinned to one commit
```

`vendor/iron` is a Git submodule, not app source. Do not edit it from this
project. Huginn consumes `vendor/iron/crates/iron` and `iron-jobs`; Lobsters
and Solidus consume `vendor/iron/crates/iron` as path dependencies. The
submodule URL is
<https://github.com/Bindles/iron> and the pin is
[`f264424`](https://github.com/Bindles/iron/tree/f2644243e414bc86c9c1cccc822fa980d4de581d).

If the submodule is missing:

```sh
git submodule update --init --recursive
```

## Documentation rules

- Every app has a README with a quick start, configuration, tests and limits.
- Every app links its architecture, operation and test documents.
- Every new app, contribution or document gets an entry in
  [`APPS.md`](APPS.md).
- Every release or meaningful milestone gets a post in [`blog/`](blog/).
- Links must point to tracked files or pinned external URLs, not temporary
  local paths. Vendor links use a GitHub URL at the pinned commit.

## Source and licence status

Huginn, Lobsters and Solidus are clean-room Rust implementations of the
original apps' public behaviour. Huginn is MIT licensed; Lobsters and Solidus
are BSD-3-Clause; `vendor/iron` keeps its own licence and history. The
`gem-ports/` modules are clean-room implementations of documented gem
behaviour; their original gem licences are listed in
[`gem-ports/README.md`](gem-ports/README.md) and the
[candidate registry](docs/port-specs/ruby-gem-candidates.md). No third-party
service credentials are stored by these projects.

## Tests for this workspace

The app tests are in `huginn/`, `lobsters/` and `solidus/`, the gem port tests
are in `gem-ports/`, and the API probe tests are in `api-probe/`:

```sh
export CARGO_TARGET_DIR=D:/huginn-target
cargo test --manifest-path huginn/Cargo.toml
cargo test --manifest-path lobsters/Cargo.toml
cargo test --manifest-path solidus/Cargo.toml
cargo test --manifest-path gem-ports/Cargo.toml
cargo test --manifest-path api-probe/Cargo.toml
```

`CARGO_TARGET_DIR` is optional and useful when the system drive is low on
space. See the app's test guide for the exact coverage map.
