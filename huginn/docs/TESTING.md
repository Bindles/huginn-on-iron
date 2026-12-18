# Testing

The app has 36 tests. They cover model rules, HTTP pages, controller actions,
the local agent pipeline and a real two-process scheduler and queue run. They
do not cover every browser interaction.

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
cargo test --manifest-path huginn/Cargo.toml --test multi_process
```

## Test counts

| Suite | Tests | File |
|---|---:|---|
| Unit tests | 24 | Modules in `src/` |
| Action tests | 1 | `tests/actions.rs` |
| App tests | 4 | `tests/app.rs` |
| Pipeline tests | 6 | `tests/pipeline.rs` |
| Multi-process tests | 1 | `tests/multi_process.rs` |
| **Total** | **36** | |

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
4. Detail and index pages render with real rows for agents, events, logs, links
   and scenarios; event search finds a full-payload match, and an agent filter
   covers two pages with tied timestamps. Index totals, agent counts, filtered
   empty states with clear links, link cleanup on delete, and delete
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

### Multi-process test

`tests/multi_process.rs` starts two real `huginn` processes on different ports
against one SQLite database and one queue file:

1. The test seeds eight due `hourly` website agents, six `never` website agents
   and a trigger receiver linked to one scheduled source.
2. It writes six manual run jobs to the shared queue before either process
   starts.
3. Both processes must serve `/sessions/new` with HTTP 200.
4. In debug builds the test sets `HUGINN_TEST_CLAIM_BARRIER`. Both processes
   load the due-agent list, write a ready marker and wait for a gate file.
   After both are HTTP-ready, the test opens the gate so both schedulers start
   claiming from the same due list.
5. A local HTTP peer delays each response by 80 ms and counts requests.
6. The test waits for 15 runs, 15 events and 14 requests, then checks:
   - eight live claims exist while the jobs run, one per scheduled agent;
   - exactly 15 runs, 15 events and 14 HTTP requests in total (the trigger
     receiver makes no HTTP request);
   - each of the 14 polling agents and the receiver has one succeeded run and
     one event;
   - no scheduler claim is left behind;
   - both processes still serve HTTP 200;
   - after both processes stop, the shared queue is empty.

The barrier makes both schedulers load the same due agents before either
claims. Both then attempt the claims; the unique `agent_claims` index leaves
one live claim per agent and no duplicate job. The six pre-queued jobs prove
the queue lock: without it,
both processes would load the same jobs and run them twice. The linked source
enqueues its `ReceiveEventJob` while its `RunAgentJob` holds the active file
queue adapter and OS lock, so the test also covers reentrant enqueue. The test
uses SQLite because the JSON database adapter is single-process.

## What is not proven

- **Multi-process with the JSON database.** Two live processes are tested
  with SQLite and the locked queue. `iron`'s JSON database adapter keeps state
  in memory and is for one process, so a two-process deployment on the default
  JSON database is not supported.
- **Full retry idempotency.** A late failure can duplicate a delivery. The test
  suite does not prove exactly-once side effects.
- **Every browser interaction.** Pages and form posts are tested through the
  router. Pointer movement, JavaScript and every screen size are not.
- **Public network feeds.** Requests use a local listener. Remote DNS, TLS,
  redirects and slow servers are not part of the suite.
- **Public deployment.** TLS, reverse proxy, disk-full behaviour and process
  supervision are operations concerns, not test cases.
- **Large histories.** Event search is correct but loads and filters rows in
  Rust. Event pages without a search ask the ORM for a count and one page; the
  JSON adapter still scans in memory. No load test exists.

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

### Multi-process fixture

`tests/multi_process.rs` starts `CARGO_BIN_EXE_huginn` twice. It puts the SQLite
database, queue file, lock file, barrier files and process logs in a unique
folder under the system temp directory. The test seeds a user before startup so
the processes do not race the first-run admin seed. A guard kills and waits on
both children, including when an assertion fails.

The `HUGINN_TEST_CLAIM_BARRIER` gate is compiled into debug builds only. It
pauses `tick_once` after the due query until the parent writes the gate file;
release builds ignore the variable.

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
- Use a memory queue unless the test is about file persistence or cross-process
  behavior.
- Put a two-process test in `tests/multi_process.rs`, share SQLite through
  `IRON_DATABASE`, and set `HUGINN_QUEUE_PATH` to a temp file. Do not use the
  workspace `huginn/db/` files.
- Use a local HTTP listener, not a public URL.
- Assert the status **and** a meaningful body or database result.
- Keep the count in this document and in the README current when tests change.

## Last verified

On 2026-12-18:

- 36 tests passed: 24 unit, 1 action, 4 app, 6 pipeline and 1 multi-process.
- `cargo fmt --check` passed.
- `cargo clippy --all-targets -- -D warnings` passed.
- The multi-process test ran two live `huginn` processes on one SQLite database
  and one shared queue. Eight scheduled agents behind the claim barrier, six
  pre-queued jobs and a linked receiver produced exactly 15 runs, 15 events and
  14 HTTP requests, with one claim per agent and no duplicate run.

Earlier checks on 2026-12-09:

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
