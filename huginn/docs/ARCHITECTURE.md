# Architecture

This document describes how Huginn on iron is built, how a run moves through
the system, and which failure cases the design accepts.

## Goals and constraints

The goal is Huginn's public workflow, not its internal Ruby classes:

1. A user creates agents with typed options.
2. Agents poll on a schedule or receive an event from a linked agent.
3. Each run records a result, errors and events.
4. Events flow through links with a bounded number of hops.
5. The UI shows agents, events, logs and scenarios.

The framework has no cron, no background supervisor and no HTML or feed parser.
Those pieces live in the app:

- `scheduler.rs` supplies the recurring loop.
- `reqwest`, `scraper` and `feed-rs` supply network and parsing.
- `iron-jobs` supplies the persistent queue and job retries; `SharedFileAdapter`
  in `jobs.rs` adds the cross-process file lock.
- `agent_claims` supplies the cross-process lease.

## Components

| Component | File | Responsibility |
|---|---|---|
| Binary | `src/main.rs` | Build, migrate, seed, install runtime, start scheduler and HTTP server |
| App builder | `src/lib.rs` | Config, migrations, routes, seed account, queue selection |
| Routes | `src/routes.rs` | Resource and custom POST routes |
| Auth | `src/auth.rs` | Argon2 hashing, current user, login filter |
| Models | `src/models.rs` | Ten models and typed option validation |
| Migrations | `src/migrations.rs` | Tables, indexes and unique constraints |
| Schedules | `src/schedule.rs` | Parse intervals and compute the next run |
| Scheduler | `src/scheduler.rs` | Due query, claims, lease renewal, tick loop |
| Jobs | `src/jobs.rs` | `RunAgentJob`, `ReceiveEventJob`, enqueue helpers |
| Queue | `src/queue.rs` | Cross-process file lock and `SharedFileAdapter` |
| Runtime | `src/runtime.rs` | One process-wide database, queue and HTTP client |
| Agents | `src/agents/mod.rs` | Five handlers, run pipeline, memory and retention |
| Propagation | `src/propagation.rs` | Link lookup, payload carry and hop limit |
| Controllers | `src/controllers/` | Six controllers and view models |
| Views | `views/` | Layout, pages and partials in the ERB subset |

## Boot sequence

```text
main
 ├─ build()                    config, views, public, storage
 ├─ migrate (if "migrate")     apply migrations and exit
 ├─ prepare()
 │   ├─ app.migrate()
 │   ├─ seed()                 one admin if users is empty
 │   └─ runtime::install()     database + queue + HTTP client
 ├─ tokio::spawn(scheduler)    five-second tick
 └─ app.run_default()          HTTP server
```

The test build uses `build_in_memory(Environment::Test)`. It installs a memory
queue and a temporary storage root. The production build uses
`db/development.json` and `db/queue.json` unless the config selects another
database or `HUGINN_QUEUE_PATH` sets another queue path.

## Request path

A normal page request goes through:

```text
route → controller filter (require_login) → action → model query
      → assign view model → render ERB → layout
```

The controllers do not put raw models in templates when a value needs
formatting. They compute previews, labels, status, elapsed time and pagination
URLs in Rust and assign JSON. Examples:

- Agent index: status, schedule label, event count, last event preview. Each
  agent asks for its own count and newest event instead of loading all events.
- Agent show: pretty options, event previews, log levels.
- Events index: agent names, previews, encoded pager URLs. Without a search,
  the ORM counts and returns one page; SQL adapters page in the query while
  the JSON adapter still scans in memory. Payload search still loads matching
  rows and filters them in Rust.
- Scenarios: member rows for the checkbox picker. The index counts all
  membership rows once.

An unauthorized error is turned into a redirect to `/sessions/new` with a
flash. Other errors keep their status.

## Run lifecycle

### Scheduled run

```text
tick every 5s
  query agents
    is_disabled = false
    next_run_at <= now
    limit 50
  for each agent:
    compute next_run_at
    insert agent_claims(agent_id unique, token, expires_at = now + 10m)
      if duplicate or unexpired claim: skip
    update agents.next_run_at
    enqueue RunAgentJob { agent_id, claim_token }
  perform_all("agents")
```

The unique index on `agent_claims.agent_id` is the cross-process guard. A
second process cannot insert a second live claim. The tokio mutex only
serialises ticks inside one process. Two processes must use SQLite; the JSON
database adapter keeps its state in memory. The queue file has its own OS lock,
described under [Queue storage](#queue-storage).

### Manual run

`POST /agents/:id/run` enqueues `RunAgentJob` with an empty claim token. It
uses the same agent pipeline but does not take or release a scheduler claim.
A manual run and a scheduled run can overlap. This is the same trade-off as
Huginn's manual action and is listed as a known limit.

### Job execution

`RunAgentJob` performs these steps:

1. If a claim token is present, check that the token still owns the claim.
2. Start a heartbeat that renews the lease every two minutes.
3. Run `agents::run_agent` on a dedicated current-thread runtime.
4. Abort the heartbeat.
5. Release the claim only if the token still matches.

`RunAgentJob` has `max_attempts = 2`. A job that fails can be retried. A retry
with a stale token is rejected at step 1.

## Agent execution

`run_agent` separates pure output from persistence:

```text
run_agent
 ├─ find agent
 ├─ parse and validate options
 │    └─ on error: start run, write log, set last_error, fail run
 ├─ parse inbound hops (default 0)
 ├─ start run (status = running)
 ├─ execute handler
 │    └─ on error: fail run, log, set last_error
 ├─ persist events
 │    ├─ add _hops to each object payload
 │    ├─ store event with expires_at = now + 1 day
 │    ├─ update RSS memory or clear a fired digest
 │    └─ trim to keep_events
 ├─ clear last_error, set last_run_at
 ├─ finish run as succeeded and set events_count
 └─ if propagate: enqueue one receiver job per link per event
```

The run row is finished even when event persistence fails. It is not left as
`running`.

## Handler behaviour

### Website

`scraper::Html` parses the response. Every selector is parsed and checked when
the agent is saved and again before use.

- `selectors.item` is removed from the field list and used as the repeating
  element.
- Each other key reads the first match inside that item.
- Missing elements produce an empty string.
- No `item` key means one event for the whole document.
- No item matches means no events.

### RSS

`feed-rs` parses RSS or Atom. Each entry becomes:

```json
{
  "guid": "...",
  "link": "...",
  "title": "...",
  "summary": "...",
  "published": "..."
}
```

`dedupe_on` selects `guid` or `link`. Duplicate keys inside one feed are
dropped. Keys already in `agent_memories` under `rss_dedupe:<field>` are also
dropped. The memory is updated only after events are stored.

The first run after an older install falls back to the keys present in existing
event rows. After that, the durable memory is authoritative. This is why
`keep_events = 0` does not resend old entries.

### Post

Post needs an inbound event. It builds a body from `payload`, interpolating
`{{path}}` placeholders with dot paths (`user.name`) or JSON pointers
(`/user/name`).

- A whole-field placeholder keeps the JSON type.
- A mixed string (`score={{score}}`) becomes a string.
- An unknown placeholder is left as written.
- `format: "json"` sends a JSON object.
- `format: "form"` sends a form body and stringifies non-string values.
- `method` is `post`, `put` or `patch`.
- A non-2xx response fails the run.
- Post stores no output event; its run row records success.

### Digest

Digest reads its buffer from `agent_memories["digest_buffer"]`. With an inbound
event it appends `(now, payload)`.

It emits when either condition is true:

- Buffer length >= `count`.
- The oldest entry is at least `max_age_hours` old.

The output is:

```json
{"kind":"digest","events":[...],"count":3}
```

A fired digest sets `clear_digest`; the memory is cleared only after the digest
event is stored. A scheduled run with no inbound event can still flush an old
buffer. A buffered event does not propagate, so the digest does not feed its
own output back into its buffer.

### Trigger

Trigger needs an inbound event. It resolves `path` and applies `op`:

| Op | Match |
|---|---|
| `eq` | String equality, numeric equality, boolean or null equality |
| `neq` | Negation of `eq` |
| `gt` | Numeric greater-than; strings that parse as numbers are accepted |
| `lt` | Numeric less-than |
| `contains` | Substring for a string, member match for an array |

A missing path does not match. A pass emits the inbound payload with its hop
count. A fail emits no event.

## Propagation

After a run stores events, `enqueue_for_event` loads all links whose
`source_id` is the agent.

- At `hops >= 10`, a warning log is written and no job is created.
- Otherwise one `ReceiveEventJob` is created per link per event.
- The job carries `link_id`, `source_id`, `event_id` and the complete payload.

When the job runs, it checks the link and source, increments `_hops`, then calls
the receiver's `run_agent` with the payload. The receiver's output can start
another hop.

Carrying the payload is deliberate. If source retention deletes the event
before the receiver runs, the delivery still succeeds. The `event_id` remains
for tracing, but the job does not reload the row.

## Data model

### `users`

`id`, `email`, `password_digest`, `admin`, timestamps. Unique index on
`email`.

### `agents`

`id`, `user_id`, `kind`, `name`, `options` (JSON), `schedule`,
`next_run_at`, `last_run_at`, `last_error`, `keep_events`, `is_disabled`,
timestamps. Indexes on `next_run_at` and `kind`.

### `events`

`id`, `agent_id`, `payload` (JSON), `created_at`, `expires_at`. Indexes on
`agent_id` and `created_at`.

### `links`

`id`, `source_id`, `receiver_id`. Unique index on the pair. The database does
not reject a self-link; the links controller rejects it and renders a field
error.

### `agent_logs`

`id`, `agent_id`, `level`, `message`, `created_at`. Index on `agent_id`.

### `agent_memories`

`id`, `agent_id`, `key`, `value` (JSON), timestamps. Unique index on
`(agent_id, key)`. This table holds durable state that must outlive event
retention.

### `agent_claims`

`id`, `agent_id`, `token`, `expires_at`, `created_at`. Unique index on
`agent_id`. A live claim blocks a second scheduler. An expired claim is deleted
and re-created.

### `scenarios` and `scenario_agents`

A scenario has a name, description and public flag. Membership is a join row
with a unique `(scenario_id, agent_id)` pair. Updating a scenario replaces the
membership in one pass.

### `runs`

`id`, `agent_id`, `started_at`, `finished_at`, `status`, `events_count`,
`error`. Index on `agent_id`. Status is `running`, `succeeded` or `failed`.

## Retention and expiry

`keep_events` is the retention rule. After a successful store, the app loads
the agent's events newest first and deletes all rows after the first
`keep_events`.

- `0`: keep no rows; propagation still works because jobs carry payloads.
- Positive: keep that many.
- Negative: keep all rows.

`expires_at` is set to one day after creation. It is shown in the UI and can
support a future purge task. The app does not run an expiry purge. This avoids
the earlier failure where purging expired events broke propagation and RSS
dedupe.

## Queue storage

`iron_jobs::FileAdapter` is single-process only: it keeps the job list in
memory and has no file lock. `queue.rs` wraps it in `SharedFileAdapter`:

1. Every queue operation takes an exclusive OS lock on `<queue path>.lock`.
2. Under the lock it opens a fresh `FileAdapter`, registers both job codecs and
   performs one enqueue, read or job.
3. While a job runs, the active adapter stays available. An enqueue from inside
   that job reuses it instead of taking the lock again.
4. Before the lock is released, the active adapter is cleared and concurrent
   readers finish. The next process opens the file fresh and sees the new state.

The lock is released when the file handle closes or the process exits. A crash
during a job can still run that job again after restart: delivery is at least
once. Only one job runs at a time across processes sharing the file.

## Durability choices

| State | Store | Why |
|---|---|---|
| Agents, events, links, runs | Main database | The UI and history need them |
| RSS dedupe keys | `agent_memories` | Must survive event trimming |
| Digest buffer | `agent_memories` | Must survive event trimming and restarts |
| Scheduler leases | `agent_claims` | Must be visible to other processes |
| Pending jobs | `db/queue.json` with `.lock` | Must survive a restart and be shared by processes |
| Login session | iron session store | Framework default |

## Security model

- One shared admin account, seeded only when the user table is empty.
  `HUGINN_ADMIN_EMAIL` and `HUGINN_ADMIN_PASSWORD` set the first-run account;
  otherwise the demo account is used.
- Argon2id hashes with an OS random salt.
- Session and CSRF handling come from iron.
- No third-party credentials, so there is no secret encryption requirement.
- The URL fields accept any HTTP or HTTPS address. There is no egress allowlist.
  A trusted user can target internal services. This is an accepted SSRF risk for
  a local install.
- The app does not add rate limits, account lockout or password reset.

## Failure behaviour

| Failure | Result |
|---|---|
| Invalid options on save | 422 with a field message |
| Invalid options at run time | Failed run, error log, `last_error` |
| Fetch or parse error | Failed run, error log, `last_error` |
| Post non-2xx | Failed run, error log |
| Event save failure | Failed run; no success report |
| Claim insert conflict | Scheduler skips the agent |
| Stale claim token at job start | Job errors; no run starts |
| Scheduler crash after claim | Lease expires after ten minutes |
| Queue write failure | Tick fails and logs; it retries on a later tick |
| Queue lock or open failure | Job attempt stops; the scheduler logs and retries on a later tick |
| Propagation cycle | Warning log at ten hops |
| Event row deleted before receiver | Delivery still uses the copied payload |

## Design trade-offs

- **Scheduler in the web process.** The scheduler and worker live in each web
  process. Multiple app processes with SQLite and the locked queue are tested;
  there is no separate worker role. The JSON database remains single-process.
- **Serialized file queue.** The OS lock is held while a job runs, so jobs run
  one at a time across all processes sharing the queue. An enqueue in another
  process waits for that job to finish.
- **Application scheduler.** The framework has no cron. Keeping the loop in app
  code avoids a framework change.
- **JSON options.** A typed enum validates and serialises the JSON column. A
  per-kind form is deferred to keep the five-type UI small.
- **Rust-side search.** Payload search serialises each event and filters in
  Rust. This is correct across JSON adapters and slow on very large histories.
- **At-least-once delivery.** Retries can duplicate a receiver run. Full
  idempotency would need a delivery record with a unique key and a check before
  side effects.
