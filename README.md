# Iron ports and apps

This workspace holds clean-room ports of Ruby web apps to
[`iron`](https://github.com/Bindles/iron), the Rust web framework in
`vendor/iron`. It has two finished code projects:

- **Huginn on iron** — a working agent-automation app with a scheduler, event
  pipeline and browser UI.
- **iron API probe** — a tested reference harness for Rust developers who build
  on `iron`, with the framework corrections the ports depend on.

## Start here

| I want to... | Open |
|---|---|
| View, clone or back up the repository | <https://github.com/Bindles/huginn-on-iron> (public, `main` and tag `v0.1.0`) |
| Run the finished app | [`huginn/README.md`](huginn/README.md) |
| Use the iron API reference | [`api-probe/README.md`](api-probe/README.md) |
| See every app, status and document | [`APPS.md`](APPS.md) |
| Read the build story | [`blog/index.html`](blog/index.html) (open it directly, or run `bun blog/serve.js`; Bun is optional) |
| Read the port specifications | [`docs/port-specs/README.md`](docs/port-specs/README.md) |
| Understand the architecture | [`huginn/docs/ARCHITECTURE.md`](huginn/docs/ARCHITECTURE.md) |
| Operate or reset the app | [`huginn/docs/OPERATIONS.md`](huginn/docs/OPERATIONS.md) |
| Configure an agent | [`huginn/docs/AGENT-OPTIONS.md`](huginn/docs/AGENT-OPTIONS.md) |
| Check what the tests prove | [`huginn/docs/TESTING.md`](huginn/docs/TESTING.md) |

## The completed app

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

Current verification (2026-12-18):

- Huginn: 36 tests pass, including a real two-process scheduler and queue run
  on SQLite and a shared locked queue; `cargo fmt --check` and
  `cargo clippy --all-targets -- -D warnings` pass. The default app runs
  against the persisted development database and queue.
- API probe: 17 tests pass; `cargo fmt --check` and
  `cargo clippy --all-targets -- -D warnings` pass (last checked 2026-12-09).
- The blog and its linked documents serve from the workspace root.

The test guides are the canonical coverage records; this is a dated snapshot.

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
│   └── port-specs/           clean-room specs for Lobsters, Solidus, Huginn
├── huginn/                   completed Huginn port
├── api-probe/                framework API verification harness
└── vendor/iron/              iron submodule, pinned to one commit
```

`vendor/iron` is a Git submodule, not app source. Do not edit it from this
project. The Huginn crate consumes `vendor/iron/crates/iron` and
`vendor/iron/crates/iron-jobs` as path dependencies. The submodule URL is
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

Huginn is a clean-room Rust implementation of Huginn's public behaviour. The
original Huginn project is MIT licensed. `vendor/iron` keeps its own licence
and history. No third-party service credentials are stored by the app.

## Tests for this workspace

The app tests are in `huginn/` and the API probe tests are in `api-probe/`:

```sh
export CARGO_TARGET_DIR=D:/huginn-target
cargo test --manifest-path huginn/Cargo.toml
cargo test --manifest-path api-probe/Cargo.toml
```

`CARGO_TARGET_DIR` is optional and useful when the system drive is low on
space. See the app's test guide for the exact coverage map.
