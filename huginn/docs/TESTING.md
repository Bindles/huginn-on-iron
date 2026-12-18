# Testing

The app has 35 tests. They cover model rules, HTTP pages, controller actions
and the local agent pipeline. They do not cover every browser interaction or a
two-process deployment.

## Commands

From the workspace root:

```sh
cargo test --manifest-path huginn/Cargo.toml
```

With a separate target folder:

```sh
export CARGO_TARGET_DIR=D:/huginn-target
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
cargo test --manifest-path huginn/Cargo.toml
```

Formatting and lints:

```sh
cargo fmt --manifest-path huginn/Cargo.toml --check
cargo clippy --manifest-path huginn/Cargo.toml --all-targets -- -D warnings
```

On Windows, stop the server before a test or build. A running `huginn.exe`
locks the binary and Cargo cannot replace it.

Run one test or one file:

```sh
cargo test --manifest-path huginn/Cargo.toml website_and_rss_fetch_store_and_dedupe
cargo test --manifest-path huginn/Cargo.toml --test pipeline
```

## Test counts

| Suite | Tests | File |
|---|---:|---|
| Unit tests | 24 | Modules in `src/` |
| Action tests | 1 | `tests/actions.rs` |
| App tests | 4 | `tests/app.rs` |
| Pipeline tests | 6 | `tests/pipeline.rs` |
| **Total** | **35** | |

The unit count includes tests in:

- `src/lib.rs` — first-run admin credentials need a valid pair.
- `src/auth.rs` — hash and verify.
- `src/migrations.rs` — all ten tables exist.
- `src/models.rs` — option kinds, round trip, schedule edge cases.
- `src/routes.rs` — custom mutations are POST.
- `src/schedule.rs` — interval math and invalid schedule.
- `src/jobs.rs` — file queue survives reopen.
- `src/scheduler.rs` — one claim per tick, second claim rejected, disabled and
  never agents skipped.
- `src/controllers/events.rs` — pager URLs keep search and filter.
- `src/agents/mod.rs` — Website, RSS, Post, Digest and Trigger logic.
- `src/propagation.rs` — receiver job and hop limit.

## What the tests prove

### App tests

`tests/app.rs` drives the real router, controller, session and views:

1. Sign-in reaches the empty agent list and the layout names the user.
2. Every mounted page renders with a real layout.
3. A valid agent is created; bad options return 422 with the five kinds.
4. Detail pages render with real rows for agents, events, logs, links and
   scenarios; event search finds a full-payload match. Empty states and delete
   confirmations are checked in the same suite.

### Action test

`tests/actions.rs` proves the custom POST routes and transitions:

- Run now enqueues one job.
- Toggle disables the agent.
- Update renames and changes schedule.
- Link create, duplicate rejection, update and delete.
- Scenario create with two checkbox members, run queues both, update replaces
  membership.
- Agent delete removes the agent.
- Sign-out clears the session and protected pages redirect.

### Pipeline tests

`tests/pipeline.rs` uses an in-process tokio HTTP listener:

1. Website fetch stores one event per item; RSS stores entries and dedupes.
2. A Trigger receives a source event and a Post forwards it.
3. The queued job path runs the agent and the receiver job.
4. Digest fires at the threshold and clears its buffer.
5. A digest buffers without propagating and does not feed its own output back.
6. A failed fetch writes a log and `last_error`.

The tests also assert the retention and memory cases:

- RSS keeps dedupe keys when `keep_events` is zero.
- Digest state survives event trimming.
- The queued receiver gets the payload after the source event is deleted.

## What is not proven

- **Two live processes.** The unique claim index is tested. Two separate app
  processes were not started against one database to watch a claim race.
- **Full retry idempotency.** A late failure can duplicate a delivery. The test
  suite does not prove exactly-once side effects.
- **Every browser interaction.** Pages and form posts are tested through the
  router. Pointer movement, JavaScript and every screen size are not.
- **Public network feeds.** Requests use a local listener. Remote DNS, TLS,
  redirects and slow servers are not part of the suite.
- **Public deployment.** TLS, reverse proxy, disk-full behaviour and process
  supervision are operations concerns, not test cases.
- **Large histories.** Event search is correct but loads and filters rows in
  Rust. No load test exists.

## Test design

### In-memory app

`build_in_memory(Environment::Test)` applies the real migrations to a memory
database and installs a memory queue. This keeps tests fast and isolated. The
same routes and controllers run as in production.

### Session and CSRF

The app tests parse the CSRF token from the rendered form and keep the session
cookie. Sign-in regenerates the session, so the test fetches a new token from a
protected page. This follows the real browser flow.

### HTTP peer

The pipeline server binds `127.0.0.1:0`, records the request and returns a page,
a feed or JSON. No test depends on a public host. The listener runs in the test
process.

### Database migrations

Pipeline tests run `Migrator::new(huginn::migrations::all())` before using the
database. This matters for the `agent_claims` unique index. A memory database
without migrations would not enforce the claim rule.

## Manual check

After a build:

```sh
PORT=3005 D:/huginn-target/debug/huginn.exe
```

1. Open <http://127.0.0.1:3005/sessions/new> and sign in.
2. Check `/agents` shows the current agents and no error page.
3. Open an agent and use **Run now**.
4. Check `/events` for the new event or `/logs` for the error.
5. Open `/scenarios/1/edit` and confirm saved members are checked.
6. Restart the app and confirm the data is still present.

Do not use a live check as a substitute for the automated suite. Use it to see
the UI and the real network path.

## Adding a test

- Put pure handler logic in a unit test next to the function.
- Put page and form behavior in `tests/app.rs`.
- Put queue, scheduler, propagation and HTTP behavior in `tests/pipeline.rs`.
- Run migrations before any test that relies on a unique index.
- Use a memory queue unless the test is about file persistence.
- Use a local HTTP listener, not a public URL.
- Assert the status **and** a meaningful body or database result.
- Keep the count in this document and in the README current when tests change.

## Last verified

On 2026-12-09:

- 35 tests passed.
- `cargo fmt --check` passed.
- `cargo clippy --all-targets -- -D warnings` passed.
- The server started and answered `/sessions/new` with HTTP 200.
- Sign-in reached `/agents` with HTTP 302 then 200.
- The app and blog pages were viewed in the browser at desktop and mobile
  widths. The forms, empty states, filters and agent picker were checked.
- A clean database with `HUGINN_ADMIN_EMAIL` and `HUGINN_ADMIN_PASSWORD` set
  accepted those credentials and rejected the demo login.
- A clean database with only one of the two admin variables set stopped
  startup with an error.
- The fresh Links empty state showed the route to create the first agent.

The target was `D:/huginn-target` to avoid low space on the system drive.
