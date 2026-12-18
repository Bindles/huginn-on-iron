# Huginn on iron: agents, schedules and a real event pipeline

**Date:** 2026-12-08  
**Status:** Complete first port, polished 2026-12-09.

**Code:** [`huginn/`](../huginn/)  
**Map entry:** [`APPS.md`](../APPS.md)

## What was built

Huginn is a long-running workload with a browser UI. Agents poll the web, create
events and pass those events through a graph. This port implements that loop on
`iron` without changing the framework.

The app includes five Huginn agents:

- **Website**: fetch a page and extract fields with CSS selectors.
- **RSS**: poll a feed, deduplicate entries and emit new items.
- **Post**: forward an event to another HTTP endpoint as JSON or a form.
- **Digest**: buffer events and emit one batch at a threshold or age.
- **Trigger**: pass an event only when a JSON path matches a comparison.

It also includes sign-in, agent CRUD, schedules, manual runs, a persistent job
queue, event history, links, propagation, scenarios, logs, event search and a
shared UI.

## Why it matters

Huginn is the strongest test of the framework's background-work story. A
request/response app can hide weak job support. Huginn cannot: every agent run
starts outside a request, and every event may start another run.

The port proves four things:

1. A durable scheduler can live in app code over `iron-jobs`.
2. Queue jobs can own the lifecycle of a long HTTP run.
3. A unique database claim can stop two workers from running the same agent.
4. Event propagation can survive source retention because the payload travels
   with the job.

## Design choices

### Claim before run

The scheduler writes an `agent_claims` row with a unique `agent_id`, a token and
a ten-minute lease. Only one process can hold the claim. The scheduler then
moves `next_run_at` forward and enqueues a job with that token.

A long job renews its lease. Before it runs, it checks that its token is still
current. A job that lost its lease does not start.

### Durable agent state

RSS dedupe keys and digest buffers do not live in event rows. They live in
`agent_memories`, independent of event retention. This avoids a subtle failure:
deleting old events used to make an RSS agent emit the same entry again, and a
digest buffer could disappear before its age threshold.

### Payload with the delivery job

A receiver job carries the event payload. It does not reload the event from the
database. Source retention can delete every source event, and the receiver still
gets the full payload with a hop count.

### Explicit Post format

The Post agent has a `format` option. `form` is the default. `json` sends a JSON
object even when all values came from strings. Whole-field placeholders keep
their JSON type.

### Bounded propagation

Each hop is a job. The payload carries `_hops`; the chain stops at ten hops and
writes a warning log. This prevents a cycle from running forever.

## What was checked

- 36 tests pass:
  - 24 unit tests
  - 1 action test
  - 4 app tests
  - 6 pipeline tests
  - 1 multi-process test (two real app processes on SQLite and a shared locked queue)
- `cargo fmt --check` passes.
- `cargo clippy --all-targets -- -D warnings` passes.
- The server starts and answers HTTP.
- Sign-in, agent creation, the scenario picker and the page set were checked.
- The existing development database migrated with its agents and scenario
  intact.
- The queued path was tested with a real source agent, a real receiver and a
  source `keep_events` value of zero.

## Final polish

A second pass on 2026-12-09 fixed the browser UI and first-run setup:

- Added styles for filters, tables, pagers, scenario pickers, action rows and
  event payloads at desktop and mobile widths.
- Replaced raw timestamps with readable schedule and run times, and filled
  empty states in every list.
- Added delete confirmations and a route from an empty Links page to agent
  creation.
- Added `HUGINN_ADMIN_EMAIL` and `HUGINN_ADMIN_PASSWORD` for new installs. A
  partial or bad pair stops startup.
- Checked custom credentials on a clean database, rejected the demo login
  there, and confirmed that a partial pair exits with an error.

## Update: two-process run

A third pass on 2026-12-18 added an OS file lock around the queue file and a
real two-process test. The test starts two `huginn` processes on one SQLite
database and one shared queue, with eight due agents behind a claim barrier,
six pre-queued jobs and a linked receiver. Both processes serve HTTP, load the
same due list behind a claim barrier and try to claim it; exactly 15 runs, 15
events and 14 HTTP requests are recorded, with one claim per agent and no
leftover claim. The linked receiver also exercises an enqueue from inside a
running job while the queue lock is held.

## Limits

- A multi-process deployment needs SQLite. `iron`'s JSON database adapter keeps
  state in memory and is single-process only. The queue file is locked across
  processes and only one job runs at a time across them.
- A late failure after an event is stored can still duplicate a retry. The
  claim lease and token check reduce the risk; full delivery idempotency needs
  another pass.
- JavaScript agents, third-party senders, full Liquid, OAuth credentials,
  dry-run previews and a graph UI are out of parity.
- The `agents` module is large. A future refactor should split handlers, state
  and lifecycle code.

## Read next

- [App README](../huginn/README.md)
- [Architecture](../huginn/docs/ARCHITECTURE.md)
- [Operations](../huginn/docs/OPERATIONS.md)
- [Agent options](../huginn/docs/AGENT-OPTIONS.md)
- [Testing](../huginn/docs/TESTING.md)
- [Huginn specification](../docs/port-specs/huginn.md)
- [App map](../APPS.md)
