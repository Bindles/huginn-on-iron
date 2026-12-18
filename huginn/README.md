# Huginn on iron

Huginn is a long-running agent automation app. Agents poll the web, make events
and pass them to other agents. This is a working clean-room port of Huginn's
five core agents to [`iron`](https://github.com/Bindles/iron/tree/f2644243e414bc86c9c1cccc822fa980d4de581d), with a browser UI.

**Status:** complete first port. 36 tests pass, including two live processes.
The app runs on a persisted JSON database and a persisted job queue by default;
two processes need a SQLite database.

## Quick start

From the workspace root:

```sh
git submodule update --init --recursive
cargo run --manifest-path huginn/Cargo.toml
```

Open <http://127.0.0.1:3000>. Sign in with:

```text
admin@example.com
password
```

The first run creates:

- `huginn/db/development.json` — the database.
- `huginn/db/queue.json` — the durable job queue.

The app configures `huginn/storage/` as its storage root. That folder stays
absent until a storage feature writes a file.

A new install can set `HUGINN_ADMIN_EMAIL` and `HUGINN_ADMIN_PASSWORD` before
the first start. If they are unset, the demo account above is seeded. The
values are used only when the user table is empty.

Use another port:

```sh
PORT=3005 cargo run --manifest-path huginn/Cargo.toml
```

Use SQLite:

```sh
IRON_DATABASE=sqlite:huginn/db/development.sqlite3 \
  cargo run --manifest-path huginn/Cargo.toml
```

Build once, then run two processes on one SQLite database and one shared queue:

```sh
cargo build --manifest-path huginn/Cargo.toml
IRON_DATABASE=sqlite:huginn/db/development.sqlite3 \
HUGINN_QUEUE_PATH=huginn/db/queue.json PORT=3005 \
  ./huginn/target/debug/huginn &
IRON_DATABASE=sqlite:huginn/db/development.sqlite3 \
HUGINN_QUEUE_PATH=huginn/db/queue.json PORT=3006 \
  ./huginn/target/debug/huginn &
```

On Windows use `huginn\target\debug\huginn.exe`. Start one process once on a
fresh database so migrations and the admin seed finish, then start the rest.
The queue file is protected by an OS lock. The default JSON database is
single-process only; use SQLite for more than one app process.

## What it does

- **Website agent** fetches a page and extracts fields with CSS selectors.
- **RSS agent** polls a feed and emits each new entry once.
- **Post agent** forwards an inbound event to an HTTP endpoint.
- **Digest agent** buffers events and emits one batch.
- **Trigger agent** filters events with a JSON path and a comparison.

The app also has:

- One shared admin sign-in with Argon2 password hashing and CSRF protection.
- Agent CRUD, schedules, enable/disable, manual runs and event retention.
- Durable scheduler claims, lease renewal and two attempts per job.
- A persistent file queue and one job per propagation hop.
- Links between agents, with a ten-hop cycle limit.
- Scenarios with an agent checkbox picker and a run action.
- Event history with full-payload search, filters and pagination.
- Agent logs, last error, run rows and a last-event preview.
- A server-rendered UI with layouts, forms, flashes and a pager.

## Architecture at a glance

```text
browser
  │
  ▼
controllers ── enqueue ──► file queue (db/queue.json)
  │                            │
  │                            ▼
  ├── read/write ───────► scheduler / jobs
  │                            │
  │                            ├── claim row (agent_claims)
  │                            └── run_agent
  │                                  ├── fetch / parse / filter
  │                                  ├── store events
  │                                  ├── update agent memory
  │                                  └── enqueue one job per link
  ▼
views (ERB subset)
```

The scheduler runs every five seconds. It claims due agents, moves
`next_run_at` forward, and enqueues `RunAgentJob`. A claim is a row with a
unique `agent_id`, a unique token and a ten-minute lease. A long job renews the
lease every two minutes. A job that no longer owns its token does not start.

See [Architecture](docs/ARCHITECTURE.md) for the full data flow.

## Agent options

The form stores options as a JSON object. `kind` is required and must be one of
`website`, `rss`, `post`, `digest` or `trigger`.

```json
{"kind":"website","url":"https://example.com/","selectors":{"item":"article","title":"h2","link":"a"}}
{"kind":"rss","url":"https://example.com/feed.xml","dedupe_on":"guid"}
{"kind":"post","url":"https://example.com/hook","method":"post","format":"json","payload":{"title":"{{title}}"}}
{"kind":"digest","count":5,"max_age_hours":24}
{"kind":"trigger","path":"score","op":"gt","value":"10"}
```

| Kind | Required fields | Output |
|---|---|---|
| `website` | `url`, `selectors` | One event per `item` match, or one event for the document |
| `rss` | `url`, `dedupe_on` (`guid` or `link`) | One event per new feed entry |
| `post` | `url`, `method` (`post`, `put`, `patch`), `payload` | No event; forwards the request |
| `digest` | `count`, `max_age_hours` | One event with `kind`, `events`, `count` |
| `trigger` | `path`, `op`, `value` | The inbound event when it matches |

See [Agent options](docs/AGENT-OPTIONS.md) for every field, example and
validation rule.

## Schedules and retention

Schedules are `never`, `every_5m`, `hourly` and `daily`. **Run now** uses the
same job path as the scheduler. A disabled agent is not claimed.

`keep_events` is the number of newest events kept for an agent. A value of `0`
keeps no event rows. A negative value keeps all rows. Retention does not stop
propagation: receiver jobs copy the payload at enqueue time.

`expires_at` is set to one day after creation for display and future use. The
app does not delete events by expiry. `keep_events` is the only retention
control.

## Data model

| Table | Purpose |
|---|---|
| `users` | Shared admin account and password digest |
| `agents` | Kind, options, schedule, next run, last error, retention |
| `events` | JSON payload, created time and display expiry |
| `links` | Source and receiver agent pair, unique |
| `agent_logs` | Error and warning messages |
| `agent_memories` | Durable RSS dedupe keys and digest buffers |
| `agent_claims` | Scheduler lease with unique agent id and token |
| `scenarios` | Name, description and public flag |
| `scenario_agents` | Scenario membership, unique pair |
| `runs` | Started, finished, status, event count and error |

The `agents.kind` column is a string, not Huginn's Rails `type` column. The
options and event payloads are JSON columns. See
[Architecture](docs/ARCHITECTURE.md#data-model) for columns and indexes.

## Routes

All routes except the sign-in page and sign-in POST need a session.

| Method | Path | Action |
|---|---|---|
| GET | `/` | Agent index |
| GET/POST | `/agents` | List and create |
| GET | `/agents/new` | New form |
| GET/POST | `/agents/:id` | Show and update (`_method=patch`) |
| GET | `/agents/:id/edit` | Edit form |
| POST | `/agents/:id` | Delete (`_method=delete`) |
| POST | `/agents/:id/run` | Queue a manual run |
| POST | `/agents/:id/toggle` | Enable or disable |
| GET | `/events` | Search, filter and page events |
| GET | `/events/:id` | Full payload |
| POST | `/events/:id` | Delete (`_method=delete`) |
| GET | `/logs` | Log index |
| GET/POST | `/links` and `/links/:id` | Link CRUD |
| GET/POST | `/scenarios` and `/scenarios/:id` | Scenario CRUD |
| POST | `/scenarios/:id/run` | Queue all members |
| GET/POST | `/sessions/new`, `/sessions` | Sign in |
| POST | `/sessions/sign_out` | Sign out (`_method=delete`) |

Run/toggle/scenario-run/sign-out are POST routes. An HTML form cannot send
DELETE, so update and delete use the method override field.

## Configuration

| Variable | Default | Effect |
|---|---|---|
| `PORT` | `3000` | HTTP listen port |
| `IRON_DATABASE` | `huginn/db/development.json` | Database path or adapter URL |
| `IRON_ENV` | development | Framework environment |
| `HUGINN_ADMIN_EMAIL` | `admin@example.com` | First-run admin email |
| `HUGINN_ADMIN_PASSWORD` | `password` | First-run admin password |
| `HUGINN_QUEUE_PATH` | `huginn/db/queue.json` | Shared job queue file |
| `CARGO_TARGET_DIR` | Cargo default | Build output folder |

The database is chosen by `Config::from_env("huginn")`. JSON is the default
when no database or SQLite URL is given. A SQLite URL needs the adapter feature
that the workspace iron build provides.

## Build and test

```sh
cargo fmt --manifest-path huginn/Cargo.toml --check
cargo clippy --manifest-path huginn/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path huginn/Cargo.toml
```

The test suite has 36 tests: 24 unit, 1 action, 4 app, 6 pipeline and 1
multi-process. The pipeline tests use an in-process HTTP listener, not the
public network. The multi-process test starts two real `huginn` binaries on a
temporary SQLite database and queue file.

On a machine with little space on the system drive:

```sh
export CARGO_TARGET_DIR=D:/huginn-target
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
```

Stop the running server before a test or build on Windows. The executable is
locked while it runs.

## Documentation

- [Architecture](docs/ARCHITECTURE.md) — components, lifecycle, data model and
  failure behaviour.
- [Operations](docs/OPERATIONS.md) — run, configure, back up, reset and
  troubleshoot.
- [Agent options](docs/AGENT-OPTIONS.md) — complete options reference.
- [Testing](docs/TESTING.md) — coverage map and what is not proven.
- [Huginn specification](../docs/port-specs/huginn.md) — source behaviour and
  parity boundary.
- [Build log](../blog/huginn-on-iron.html) — the port story.
- [App map](../APPS.md) — every app and document in the workspace.

## Project layout

```text
huginn/
├── Cargo.toml
├── README.md
├── docs/                  architecture, operations, options, testing
├── db/                    runtime JSON database and queue (generated)
├── public/app.css
├── src/
│   ├── main.rs            binary; migrations, runtime, scheduler, HTTP
│   ├── lib.rs             app build, migrate, seed, runtime install
│   ├── routes.rs          route table
│   ├── auth.rs            password hashing and sign-in filter
│   ├── models.rs          models and agent option validation
│   ├── migrations.rs      ten tables and indexes
│   ├── schedule.rs        schedule parsing and next run
│   ├── scheduler.rs       claim, renew, release, tick loop
│   ├── jobs.rs            run and receive jobs, enqueue helpers
│   ├── queue.rs           cross-process file queue lock and adapter
│   ├── propagation.rs     hop limit and receiver dispatch
│   ├── runtime.rs         process-wide database and queue handles
│   ├── agents/mod.rs      five handlers and the run pipeline
│   └── controllers/       agents, events, logs, links, scenarios, sessions
├── views/                 layouts, pages and partials
└── tests/                 app, action, pipeline and multi-process tests
```

## Parity boundary

In parity:

- Users, sessions and one shared install.
- Agents CRUD, four schedules, run now, disable, retention and errors.
- Website and RSS polling with durable dedupe.
- Post, Digest and Trigger consumers.
- Links, propagation and a ten-hop cycle limit.
- Scenarios, event search, logs and every listed page.

Not in parity, with reasons:

| Out | Why |
|---|---|
| JavaScript agent | Needs an embedded JS runtime; a separate project |
| Third-party senders | Need service credentials and integrations |
| Full Liquid | A language; this port supports `{{path}}` only |
| OAuth credentials | The app stores no third-party secrets |
| Dry-run preview and graph UI | UI work over existing data, deferred |
| Multi-user isolation | One install with a shared agent list |
| Full Huginn agent catalogue | Five core agents; the other 68 are out |

## Security notes

- The install seeds one admin account. There is no sign-up page.
- A new install should set `HUGINN_ADMIN_EMAIL` and `HUGINN_ADMIN_PASSWORD`
  before the first start. The demo password is public knowledge.
- Passwords use Argon2id. Session cookies and CSRF tokens come from iron.
- The agent form accepts arbitrary HTTP URLs. A trusted user can make the
  server fetch internal addresses. Run the app on a trusted network or add an
  egress policy.
- The app stores no third-party secrets.
- This is a development app, not a hardened public service. Put it behind TLS
  and access control before exposing it.

## Known limits

- The default JSON database is single-process only. Two live processes are
tested with SQLite and a shared locked queue file.
- A late retry failure can duplicate a delivery in a rare case.
- Event payload search loads and filters rows in Rust. It is correct but not
  indexed for large histories. Event pages without a search ask the ORM for a
  count and one page; SQL adapters page in the query, while the default JSON
  adapter still scans in memory.
- The scheduler and worker run in the web process. A crash can leave a claim
  until its ten-minute lease expires.
- The `agents` module is large and should be split in a later refactor.

## Source

Original Huginn: <https://github.com/huginn/huginn> (MIT). This is a clean-room
Rust implementation. The framework is [iron](https://github.com/Bindles/iron)
(MIT).
