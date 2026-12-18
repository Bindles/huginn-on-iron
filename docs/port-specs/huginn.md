# Huginn → iron

**Source:** [huginn/huginn](https://github.com/huginn/huginn) (MIT).
**Method:** clean-room. **Status:** implemented in [`huginn/`](../../huginn)
with 36 tests. This document is the current behaviour specification; the
implementation and this file are kept in sync.

## Why this one is different

Lobsters and Solidus are request/response apps. Huginn is a **long-running
workload with a UI**: agents poll, produce events, and pass them along a graph.
iron already ships the pieces — `iron-jobs` has a `Job`/`JobCodec`/`Queue` with
a persistent `FileAdapter`, retries and `perform_all` — but nothing schedules
them. There is no cron, interval loop or supervisor.

The port therefore adds **app-level modules**:

- `src/scheduler.rs`: a tokio interval loop that claims due agents and enqueues
  one `RunAgentJob` per agent.
- `src/runtime.rs`: one process-wide database, queue and HTTP client for jobs.
- `src/propagation.rs`: one receiver job per link per event.

Nothing in the framework changes. If the loop later needs a tool the framework
should own, that becomes a card in `PORTING.md` with this app as its falsifier.

## Parity target

Agents CRUD with a kind and typed options, a schedule per agent, "run now",
event history with retention, agent log with errors, links that pass events from
one agent to another, scenarios that group agents, and users with sign-in.

Agent types in parity (five of Huginn's 73, counted as
`app/models/agents/*_agent.rb` in the source):

| Agent | Behaviour |
|---|---|
| `WebsiteAgent` | Fetch a URL, extract fields with CSS selectors, emit one event per match |
| `RssAgent` | Fetch a feed, emit one event per new entry (dedupe on guid/link) |
| `PostAgent` | Send an event's payload to a URL as JSON or form-encoded |
| `DigestAgent` | Buffer events and emit one event containing them all |
| `TriggerAgent` | Pass an event only when a JSON path satisfies a comparison |

**Not in parity, with reasons:**

| Out | Why |
|---|---|
| `JavaScriptAgent` | Requires an embedded JS engine; that is a runtime dependency decision, not a port |
| Twitter/Slack/email *sending* agents | Third-party integrations; `iron-mail` covers e-mail later |
| Liquid templating in options | Full Liquid is a language; the port supports `{{path}}` interpolation only, documented |
| Service credentials / OAuth | Huginn encrypts service secrets at rest; iron has no encryption primitive, so the port stores no third-party credentials at all |
| Agent "dry run" preview, graph visualisation | UI work over the same data; deferred, not blocked |
| Multi-user isolation | One install, users share the agent list (Huginn's own default is a shared instance too) |
| The other 68 agent types | Each needs its own integration; the five above prove the runtime and graph |

## Actual data model

| Table | Columns | Indexes |
|---|---|---|
| `users` | `email`, `password_digest`, `admin`, timestamps | unique `email` |
| `agents` | `user_id`, `kind`, `name`, `options` (**json**), `schedule` (string: `never`/`hourly`/`daily`/`every_5m`), `next_run_at`, `last_run_at`, `last_error`, `keep_events`, `is_disabled`, timestamps | index `next_run_at`, index `kind` |
| `events` | `agent_id`, `payload` (**json**), `created_at`, `expires_at` | index `agent_id`, index `created_at` |
| `links` | `source_id`, `receiver_id` | unique pair |
| `agent_logs` | `agent_id`, `level`, `message`, `created_at` | index `agent_id` |
| `agent_memories` | `agent_id`, `key`, `value` (**json**), timestamps | unique `(agent_id, key)` |
| `agent_claims` | `agent_id`, `token`, `expires_at`, `created_at` | unique `agent_id` |
| `scenarios` | `name`, `description`, `is_public` | — |
| `scenario_agents` | `scenario_id`, `agent_id` | unique pair |
| `runs` | `agent_id`, `started_at`, `finished_at`, `status`, `events_count`, `error` | index `agent_id` |

The column is **`kind`**, not Rails' `type`. `options` and `payload` are `json`
columns, so the typed-per-agent options are a `serde` enum in Rust while the
column stays flexible:

```rust
#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AgentOptions {
    Website { url: String, selectors: BTreeMap<String, String> },
    Rss { url: String, dedupe_on: String },
    Post {
        url: String,
        method: String,
        payload: BTreeMap<String, String>,
        #[serde(default = "default_post_format")]
        format: String,
    },
    Digest { count: usize, max_age_hours: i64 },
    Trigger { path: String, op: String, value: String },
}
```

An unknown `kind` is a validation error on save, with the message naming the
five supported types — not a 500 on the next tick.

## Routes

The probe found that custom member routes are GET-only in the resource helper,
and a browser form cannot send DELETE. The implemented table uses explicit POST
routes and method overrides:

```rust
pub fn draw(app: &mut Application) {
    app.routes().root::<AgentsController>("index");
    app.routes().resources::<AgentsController>("agents");
    app.routes().post::<AgentsController>("/agents/:id/run", "run");
    app.routes().post::<AgentsController>("/agents/:id/toggle", "toggle");

    app.routes().resources_only::<EventsController>("events", &["index", "show", "destroy"]);
    app.routes().resources_only::<AgentLogsController>("logs", &["index"]);
    app.routes().resources::<LinksController>("links");
    app.routes().resources::<ScenariosController>("scenarios");
    app.routes().post::<ScenariosController>("/scenarios/:id/run", "run");
    app.routes().resources_only::<SessionsController>("sessions", &["new", "create"]);
    app.routes().post::<SessionsController>("/sessions/sign_out", "destroy");
}
```

The route table test asserts that run, toggle and scenario-run are mounted as
POST actions, and that the generated agent paths are `/agents` and
`/agents/:id`. It does not enumerate every other HTTP method.

## The scheduler and claims

The implementation is stronger than "move `next_run_at` and hope":

1. A tick finds up to 50 enabled agents whose `next_run_at` is due.
2. It inserts an `agent_claims` row with a unique `agent_id`, a token and a
   ten-minute lease.
3. A duplicate or unexpired claim means another worker owns the agent; skip it.
4. It moves `next_run_at` forward.
5. It enqueues `RunAgentJob { agent_id, claim_token }`.
6. The job checks the token before it starts.
7. A long job renews the lease every two minutes.
8. The job releases the claim only if its token still matches.

A crashed process leaves a claim until the lease expires. A second process
cannot insert a claim for the same agent because of the unique index. The
in-process tokio mutex is only a fast path; the database row is the guard.

```rust
// src/scheduler.rs — app code, not framework code
pub async fn run(db: Database, queue: Arc<Queue>, tick: Duration) -> Result<()> {
    let mut interval = tokio::time::interval(tick);
    loop {
        interval.tick().await;
        if let Err(error) = tick_once(&db, &queue).await {
            eprintln!("scheduler tick failed: {error}");
        }
        for outcome in queue.perform_all("agents").await {
            // log a failed or discarded job
        }
    }
}
```

`RunAgentJob` and `ReceiveEventJob` use `max_attempts = 2`. The queue is a
`FileAdapter` in production at `db/queue.json`; tests use a memory adapter.
Every job is serialisable with a registered codec, so pending work survives a
restart.

## The run pipeline

`src/agents/mod.rs` has one `run_agent` path for scheduled, manual and
propagated runs:

```text
validate options → start run → execute handler → store events
→ update agent memory → trim retention → clear last_error
→ finish run (succeeded/failed) → enqueue receivers
```

Any fetch, parse, Post or persistence error writes an `agent_logs` row, sets
`last_error`, finishes the run as failed and stops the hop.

### Durable agent memory

`agent_memories` is not event history. It holds:

- `rss_dedupe:guid` / `rss_dedupe:link`: a JSON array of seen keys.
- `digest_buffer`: a JSON array of `{created_at, payload}` entries.

This makes retention safe. `keep_events = 0` deletes every event row, but RSS
does not repeat and a digest keeps its buffer. A fired digest clears its buffer
only after the digest event is stored.

### Post format

`format` is part of the Post options. The default is `form`; `json` sends the
object with source types. A whole-field placeholder keeps its type. A mixed
string stringifies the value. The parser validates `post`, `put` or `patch`
and `form` or `json`.

## Event propagation

For each stored event, the app loads links whose `source_id` is the producer.
If the hop count is already ten, it writes a warning log and stops. Otherwise it
enqueues one `ReceiveEventJob` per link with:

- `link_id`
- `source_id`
- `event_id`
- the complete event payload

The receiver increments `_hops` and calls `run_agent` with the payload. The job
does not reload the event row, so source retention or deletion cannot break a
pending delivery. The event id remains for tracing.

## Controllers and view-models

| Controller | Work | View-model |
|---|---|---|
| `AgentsController#index` | agents + events grouped in one pass | status, schedule label, last-run age, event count, last preview |
| `AgentsController#show` | agent + last 20 events + last 20 logs | pretty options, previews, elapsed times |
| `AgentsController#create/update` | permit, parse options, validate URL/schedule | form re-render with per-field errors |
| `AgentsController#run` | enqueue `RunAgentJob` + flash | — |
| `AgentsController#toggle` | flip `is_disabled`, recompute `next_run_at` | — |
| `AgentsController#destroy` | remove agent-owned rows | — |
| `EventsController#index` | full-payload search, agent filter, 25-row pages; no-search pages ask the ORM for a count and one page | previews, names, encoded pager URLs, filter reset state |
| `LinksController` | source/receiver selects, unique pair, no self-link | select options |
| `ScenariosController` | checkbox membership, replace on update, run members | agent rows with `checked` |
| `SessionsController` | sign in, regenerate session, sign out | current user |

Templates cannot format JSON or call helpers that do not exist. The controllers
therefore pre-format every preview, label and pager link.

## Views

`layouts/application`; `agents/index` (table + status badges + delete), `show`
(three panels: config, events, logs), `new`/`edit` (`form_with_resource` + a
JSON textarea), `_form`, `_event_row`, `_log_row`; `events/index`, `show`;
`links/_form`; `scenarios/index`, `show`, `_form` with agent checkboxes;
`sessions/new`; the events page renders its pager inline.

The options editor is a `<textarea name="agent[options]">` holding JSON, parsed
into `AgentOptions` on save. A structured per-type form would need conditional
fields the ERB subset can do, but it triples the template count for five types;
the textarea plus a server-side schema error is the parity-preserving minimum
and is named in the README as a UX divergence.

## iron gaps and workarounds

| Gap | Workaround |
|---|---|
| No scheduler | app `scheduler.rs` over `iron-jobs` |
| No cross-process lock | `agent_claims` with a unique `agent_id` and lease; app-level OS file lock on the queue |
| No HTTP client | `reqwest` as an app dependency |
| No HTML parser | `scraper` for CSS selectors |
| No feed parser | `feed-rs` for RSS/Atom |
| No JSON-path query | a small `Value::pointer` walker |
| No `has_many :through` proxy | `has_many_through::<ScenarioAgent, Agent>` |
| No encryption for secrets | none stored; the port has no third-party credentials |
| No live job progress | run rows, logs and `last_error` cover observability |

## Phases

| Phase | Contents | Exit test | Status |
|---|---|---|---|
| P0 | crate, config, migrations, users + sessions | sign in; empty agent list renders | Done |
| P1 | agents CRUD + `AgentOptions` + schedule parsing | bad options → 422 naming the field; valid → row saved | Done |
| P2 | `RunAgentJob`, Website + RSS, events + retention | local HTTP run stores events; second run dedupes | Done |
| P3 | scheduler loop + claim semantics | one tick claims once and moves the row; a second claim is rejected | Done |
| P4 | links + propagation + Post/Digest/Trigger | A→B produces B's event; a cycle stops at the hop limit | Done |
| P5 | scenarios, logs, event search, disabled toggle | scenario run queues members; an error writes a log and `last_error` | Done |

Gate per phase: `fmt`, `clippy -D warnings`, `cargo test -p huginn`. P2's test
uses an in-process tokio listener, not a public network dependency.

## Verification status

36 tests pass:

- 24 unit tests.
- 1 action test.
- 4 app tests.
- 6 pipeline tests.
- 1 multi-process test: two live `huginn` processes share one SQLite database
  and one locked queue file. Eight scheduled agents behind a claim barrier, six
  pre-queued jobs and a linked receiver produce exactly 15 runs, 15 events and
  14 HTTP requests.

`cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` pass. The app starts against the persisted development database. The README and
detailed documents are in [`huginn/docs/`](../../huginn/docs), and the
[browsable build log](../../blog/huginn-on-iron.html) records the delivery.

Known limits are recorded in the README and the app map: a multi-process
deployment needs SQLite because the JSON database adapter is single-process,
full delivery idempotency is not guaranteed, and JSON payload search is not
indexed at large scale. Event pages without a search ask the ORM for a count
and one page; SQL adapters page in the query, while the default JSON adapter
still scans in memory.
