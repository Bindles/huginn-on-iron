# Operations

This guide covers install, configuration, daily use, backup, recovery and
troubleshooting.

## Prerequisites

- Rust and Cargo. The workspace uses edition 2021.
- The iron submodule at `vendor/iron`, pinned to commit
  `f2644243e414bc86c9c1cccc822fa980d4de581d`. Run
  `git submodule update --init --recursive` after a fresh clone. The app uses
  path dependencies `vendor/iron/crates/iron` and
  `vendor/iron/crates/iron-jobs`.
- Network access only if an agent fetches a remote URL. The app itself builds
  offline after dependencies are cached.

The app serves HTTP, runs the scheduler and performs queued jobs. It can run as
one process, or as several processes against one SQLite database and one shared
queue file. The default JSON database is single-process only.

## Build and run

From the workspace root:

```sh
cargo run --manifest-path huginn/Cargo.toml
```

For a release binary:

```sh
cargo build --release --manifest-path huginn/Cargo.toml
./huginn/target/release/huginn
```

Open <http://127.0.0.1:3000>.

### Low disk space

The Cargo target folder can be large. Put it on another drive:

```sh
export CARGO_TARGET_DIR=D:/huginn-target
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
```

Then run the same Cargo commands. The binary is at
`D:/huginn-target/debug/huginn.exe` on Windows.

### Stop and start on Windows

The binary file is locked while the server runs. Stop the process before a
build, test or replace:

```sh
# Find the process
netstat -ano | grep 3000
# Stop it by PID from Task Manager, or:
taskkill //PID <pid> //F
```

Start it again with:

```sh
PORT=3000 D:/huginn-target/debug/huginn.exe
```

Run from the `huginn/` directory. Relative config paths depend on the working
directory. Absolute paths avoid that dependency.

## First run

`prepare` runs these steps:

1. Apply migrations. Ten tables are created if missing.
2. Seed one admin if the `users` table is empty. The defaults are
   `admin@example.com` / `password`; `HUGINN_ADMIN_EMAIL` and
   `HUGINN_ADMIN_PASSWORD` replace them before the first start.
3. Install the runtime with the selected database and queue.

The account is seeded **only** when the `users` table is empty. It is not
recreated if you delete the account or change the password outside the app.
There is no sign-up page and no password reset page. Set the two admin
variables before the first start; they do not change an existing account.

The default files:

| Path | Contents |
|---|---|
| `huginn/db/development.json` | Database |
| `huginn/db/queue.json` | Pending jobs |
| `huginn/storage/` | Configured storage root; created when a storage feature writes a file |
| `huginn/target/` | Cargo output when the default target is used |
| `api-probe/target/` | Probe output when that crate is built in place |

The root `.gitignore` ignores every `target/` folder, `huginn/db/`,
`huginn/storage/`, `api-probe/tmp/` and `.freebuff/`. Runtime data must not be
committed.

## Configuration

| Variable | Default | Notes |
|---|---|---|
| `PORT` | `3000` | HTTP port |
| `IRON_DATABASE` | `huginn/db/development.json` | JSON file or `sqlite:<path>` |
| `IRON_ENV` | development | Set by iron's config |
| `HUGINN_ADMIN_EMAIL` | `admin@example.com` | First-run admin email |
| `HUGINN_ADMIN_PASSWORD` | `password` | First-run admin password |
| `HUGINN_QUEUE_PATH` | `huginn/db/queue.json` | Shared job queue file |
| `CARGO_TARGET_DIR` | Cargo default | Build output |
| `RUST_LOG` | framework default | Framework logging, if used |

The app calls `Config::from_env("huginn")`. An explicit `IRON_DATABASE` wins
over the default JSON path. Unit and pipeline tests use an in-memory database
and queue. The multi-process test uses a temporary SQLite database and queue
file, so workspace environment values and data are not affected.

### SQLite

```sh
IRON_DATABASE=sqlite:huginn/db/development.sqlite3 \
  cargo run --manifest-path huginn/Cargo.toml
```

The SQLite adapter must be enabled in the iron build used by this workspace. Do
not switch from JSON to SQLite and expect the data to move. Choose one database
before you create data, or export and re-import it yourself.

### Multi-process deployment

Use SQLite and one shared queue when two or more app processes serve the same
data directory. Give each process its own port:

```sh
IRON_DATABASE=sqlite:huginn/db/development.sqlite3 \
HUGINN_QUEUE_PATH=huginn/db/queue.json PORT=3005 \
  D:/huginn-target/debug/huginn.exe &
IRON_DATABASE=sqlite:huginn/db/development.sqlite3 \
HUGINN_QUEUE_PATH=huginn/db/queue.json PORT=3006 \
  D:/huginn-target/debug/huginn.exe &
```

Each process serves HTTP and runs the scheduler and queue worker. The unique
`agent_claims` index prevents a double scheduled claim. The queue uses an OS
lock on `<HUGINN_QUEUE_PATH>.lock`, so only one process opens and changes the
queue file at a time. Jobs that enqueue follow-up work reuse the active adapter.
The lock is held while a job runs, so an enqueue in another process (for example
**Run now**) waits for the current job to finish. Only one job runs at a time
across all processes sharing the queue.

For a fresh database, start one process first so migrations and the first admin
seed complete, then start the extra processes. Stop every process before a
backup, restore or reset.

### Port in use

If the port is busy, start on another port:

```sh
PORT=3005 cargo run --manifest-path huginn/Cargo.toml
```

Check the log line for the actual listen address. A second process may share
the same SQLite database and queue, but each process needs its own port. Do not
share the JSON database between processes; it keeps state in memory.

## Daily use

### Create an agent

1. Open **Agents** and choose **New agent**.
2. Enter a name and choose a schedule.
3. Enter JSON options. The first key must be `kind`.
4. Set `keep_events`.
5. Save. A bad option returns 422 and names the problem.

### Run an agent

Use **Run now** on the agent page. The controller enqueues one job. The
scheduler also runs every five seconds and claims due agents. Both paths reach
the same run pipeline.

### Read the result

The agent page shows:

- Last run time and status.
- Last error.
- The newest 20 events with previews.
- The newest 20 log rows.

The **Events** page shows all events. Search matches the full JSON payload, not
only the preview. Filter by agent and use the pager links.

### Disable an agent

Use **Disable**. A disabled agent is not claimed. Its `next_run_at` is cleared.
Enable it again to schedule it from the next tick.

### Delete an agent

Delete from the index or the agent page. The controller removes its events,
logs, links, scenario memberships, claims, memories and runs. If a cleanup step
fails, the response reports the database error instead of claiming success.

### Retention

`keep_events` is applied after each successful run:

- `25` keeps the newest 25 rows.
- `0` keeps no event rows.
- `-1` keeps all rows.

Retention does not cancel propagation. Receiver jobs carry a copy of the
payload. Retention also does not clear RSS dedupe keys or digest buffers; those
live in `agent_memories`.

## Database operations

### Migrations

Migrations run at startup. To apply and exit without serving:

```sh
cargo run --manifest-path huginn/Cargo.toml -- migrate
```

The command prints the number of applied migrations. An already current
database applies zero.

### Backup

Stop every app process first. Copy the database file and the queue file
together:

```sh
cp huginn/db/development.json backup/development.json
cp huginn/db/queue.json backup/queue.json
```

For SQLite, copy the `.sqlite3` file while all app processes are stopped. A
live copy can be inconsistent.

### Restore

1. Stop every app process.
2. Replace the database and queue with the backup.
3. Start the app.
4. Check the agent list and run a manual test.

A queue from another database can reference old ids. If you restore only the
database, remove or restore the matching queue too.

### Reset the demo

This deletes all app data. Do it only when you want a fresh install:

```sh
# Stop every app process first
rm huginn/db/development.json
rm huginn/db/queue.json
rm -f huginn/db/queue.json.lock
cargo run --manifest-path huginn/Cargo.toml
```

The next start creates empty tables and seeds the first-run admin. It uses
`HUGINN_ADMIN_EMAIL` / `HUGINN_ADMIN_PASSWORD` when both are set, otherwise
`admin@example.com` / `password`. The SQLite equivalent also deletes the
`.sqlite3` file and the shared queue path set in `HUGINN_QUEUE_PATH`.

### Move the data

Stop every app process, copy the database file and queue, and configure the new
paths with `IRON_DATABASE` and `HUGINN_QUEUE_PATH`. Keep the queue with the
database that its ids refer to. The JSON store has no external service
dependency.

## Queue operations

The queue is `iron-jobs` with a cross-process `SharedFileAdapter` wrapper around
`FileAdapter`. Its file is `huginn/db/queue.json` unless `HUGINN_QUEUE_PATH` is
set.

- `RunAgentJob` has two attempts.
- `ReceiveEventJob` has two attempts.
- Jobs are serialised with a registered codec.
- The scheduler calls `perform_all("agents")` on each tick.
- An OS lock on `<queue path>.lock` serialises operations across processes.
- Each operation opens a fresh adapter under the lock, so no process acts on a
  stale in-memory copy.
- A job that enqueues follow-up work uses the active adapter, so it does not
  deadlock on the lock.
- A restart reopens the file and keeps pending jobs.

Only one job runs at a time across all app processes that share the queue
file, and the lock is held for the whole job. An enqueue in another process
waits for that job to finish. To inspect pending work, stop every process and
read the JSON queue. Do
not edit it by hand. To clear a corrupt queue, stop every process, move the
file and its `.lock` file aside, and start again. Pending propagation is lost;
stored events remain.

## Scheduler operations

- Tick interval: five seconds.
- Due limit per tick: 50.
- Claim lease: ten minutes.
- Heartbeat: two minutes.
- Cycle limit: ten hops.

If a process crashes after a claim, the claim blocks that agent until the lease
expires. The next tick after expiry deletes the stale claim and claims again.

To stop all automatic work, disable agents in the UI. Stopping the process stops
both the scheduler and workers.

## Deployment notes

This app is suitable for a trusted local network or a single-user server. For a
public deployment:

- Put it behind a TLS reverse proxy.
- Add network access control.
- Restrict outbound network access from the app. Agent URLs can reach internal
  services.
- Back up the database and queue on a schedule.
- Monitor process health, disk space and the app log.
- Use SQLite and a shared `HUGINN_QUEUE_PATH` for more than one app process
  against a data directory; keep the default JSON database to one process.
- Run builds on a machine with enough disk for the Cargo target folder.

The app has no health endpoint. A request to `/sessions/new` is a simple
liveness check because it does not need a session.

## Troubleshooting

| Symptom | Likely cause | Fix |
|---|---|---|
| `Address already in use` | Another process owns the port | Stop it or set `PORT` |
| Sign-in page loads, sign-in fails | Demo account changed or missing | Check the `users` row; reset only if data loss is acceptable |
| Agent says `background runtime is not installed` | Tests or a caller used the app without `prepare` | Call `huginn::prepare(&app)` before serving or enqueuing |
| Manual run queues but does nothing | Scheduler/worker not running, or job failed | Check the app log and the agent log |
| Agent never runs on schedule | Disabled, `never`, or `next_run_at` in the future | Enable it, choose a schedule, save |
| RSS repeats old entries | Memory missing after a manual database edit | Do not edit `agent_memories`; reset the agent only if resending is acceptable |
| Digest never fires | Buffer below count and age | Lower `count`, lower `max_age_hours`, or send more events |
| Post fails | URL, method, status or format problem | Read the run error and agent log; test the endpoint |
| Queue file corrupt | Partial write or manual edit | Stop, move the file aside, restart; pending jobs are lost |
| Build fails because `huginn.exe` is locked | Server is running | Stop the server, then build |
| `clippy` fails in `vendor/iron` | Submodule is at the wrong commit or was edited | Run `git submodule update --init --recursive`; restore the pin `f264424` |

## Logs

The app writes HTTP and job messages to standard output. The log shows:

- Route and controller for each request.
- HTTP status and duration.
- Scheduler tick failures.
- Job failures and discarded jobs.

Run the server in a terminal or capture its output with your process manager.
The **Logs** page shows agent-level errors and warnings, not HTTP access logs.
