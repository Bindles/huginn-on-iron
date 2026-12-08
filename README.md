# Iron ports and apps

This workspace holds clean-room ports of Ruby web apps to
[`iron`](https://github.com/Bindles/iron), the Rust web framework in
`vendor/iron`. The first completed app is **Huginn on iron**, a working
agent-automation app with a scheduler, event pipeline and browser UI.

## Start here

| I want to... | Open |
|---|---|
| Run the finished app | [`huginn/README.md`](huginn/README.md) |
| See every app, status and document | [`APPS.md`](APPS.md) |
| Read the build story | [`blog/2026-12-08-huginn-on-iron.md`](blog/2026-12-08-huginn-on-iron.md) |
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

```sh
cargo run --manifest-path huginn/Cargo.toml
```

Open <http://127.0.0.1:3000> and sign in with `admin@example.com` /
`password`.

Current verification:

- 34 tests pass.
- `cargo fmt --check` passes.
- `cargo clippy --all-targets -- -D warnings` passes.
- The app runs against the persisted development database and queue.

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
└── vendor/iron/              external iron clone (not part of this app's source)
```

`vendor/iron` is a separate Git repository. Do not edit it from this project.
The Huginn crate consumes it as a path dependency. Clone iron into
`vendor/iron` before building on a new machine.

## Documentation rules

- Every app has a README with a quick start, configuration, tests and limits.
- Every app links its architecture, operation and test documents.
- Every new app, contribution or document gets an entry in
  [`APPS.md`](APPS.md).
- Every release or meaningful milestone gets a post in [`blog/`](blog/).
- Links must point to files in this repository, not to temporary local paths.

## Source and licence status

Huginn is a clean-room Rust implementation of Huginn's public behaviour. The
original Huginn project is MIT licensed. `vendor/iron` keeps its own licence
and history. No third-party service credentials are stored by the app.

## Tests for this workspace

The app tests are in `huginn/`:

```sh
export CARGO_TARGET_DIR=D:/huginn-target
cargo test --manifest-path huginn/Cargo.toml
```

`CARGO_TARGET_DIR` is optional and useful when the system drive is low on
space. See the app's test guide for the exact coverage map.
