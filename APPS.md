# App, project and contribution map

Last updated: 2026-12-18

This is the central tracker for every app, framework project, contribution and
document in this workspace. Add one row for each new item and link its README,
architecture notes, operations notes, tests and blog post.

## How to use this map

1. Add the app or project to the registry table.
2. Add its README and document links.
3. Add a contribution row when work is delivered. Include the commit id.
4. Add a blog post for the release or milestone.
5. Set **Last checked** to the date you last ran the app's checks.
6. Record limits honestly. A known gap is part of the map.

## App registry

| App or project | Kind | Status | Source | Code | README | Docs | Blog | Last checked |
|---|---|---|---|---|---|---|---|---|
| **Huginn on iron** | Agent automation web app | **Complete** — 36 tests incl. two live processes; see [Testing](huginn/docs/TESTING.md) | Huginn, MIT | [`huginn/`](huginn/) | [`README`](huginn/README.md) | [Architecture](huginn/docs/ARCHITECTURE.md) · [Operations](huginn/docs/OPERATIONS.md) · [Agents](huginn/docs/AGENT-OPTIONS.md) · [Tests](huginn/docs/TESTING.md) | [Post](blog/huginn-on-iron.html) · [Source](blog/2026-12-08-huginn-on-iron.md) | 2026-12-18 |
| **API probe** | iron reference harness | **Verified** — 17 tests, fmt and clippy clean; see [README](api-probe/README.md) | iron | [`api-probe/`](api-probe/) | [`README`](api-probe/README.md) | [API probe notes](docs/port-specs/API-PROBE.md) | [Post](blog/iron-api-probe.html) · [Source](blog/2026-12-09-iron-api-probe.md) | 2026-12-09 |
| **iron** | Rust web framework | Pinned submodule, not modified here | iron, MIT | `vendor/iron` | [iron README](https://github.com/Bindles/iron/blob/f2644243e414bc86c9c1cccc822fa980d4de581d/README.md) | [Porting notes](https://github.com/Bindles/iron/blob/f2644243e414bc86c9c1cccc822fa980d4de581d/PORTING.md) | — | 2026-12-08 |
| **Lobsters port** | Planned app | Specification ready | Lobsters, BSD-3 | — | — | [Spec](docs/port-specs/lobsters.md) | — | — |
| **Solidus port** | Planned app | Specification ready | Solidus, BSD-3 | — | — | [Spec](docs/port-specs/solidus.md) | — | — |

## Repository and dependency state

- The workspace is a Git repository on branch `main`, tracking `origin/main`
  at <https://github.com/Bindles/huginn-on-iron> (public).
- First commit: `254f294` (93 files: app, tests, docs, map and blog).
- Release tag: `v0.1.0` marks the final polished commit with both code
  projects, tests, documentation, blog and map. It is pushed to `origin`.
- `vendor/iron` is a Git submodule at
  [`f2644243e414bc86c9c1cccc822fa980d4de581d`](https://github.com/Bindles/iron/tree/f2644243e414bc86c9c1cccc822fa980d4de581d).
- A fresh checkout needs:
  ```sh
  git submodule update --init --recursive
  ```
- Runtime data is not committed: `huginn/db/`, `huginn/storage/`,
  `api-probe/tmp/`, every `target/` folder and `.freebuff/`.
- The root commit includes `huginn/Cargo.lock` and `api-probe/Cargo.lock` so the
  dependency graph is reproducible.

## Documentation registry

| Document | Purpose | Status |
|---|---|---|
| [`README.md`](README.md) | Workspace entry point | Current |
| [`docs/README.md`](docs/README.md) | Documentation index | Current |
| [`docs/port-specs/README.md`](docs/port-specs/README.md) | Port method and build order | Current |
| [`docs/port-specs/huginn.md`](docs/port-specs/huginn.md) | Huginn behaviour specification | Implemented |
| [`docs/port-specs/API-PROBE.md`](docs/port-specs/API-PROBE.md) | Framework API evidence | Reference |
| [`api-probe/README.md`](api-probe/README.md) | iron API reference harness, coverage and limits | Current |
| [`huginn/README.md`](huginn/README.md) | App quick start and overview | Current |
| [`huginn/docs/ARCHITECTURE.md`](huginn/docs/ARCHITECTURE.md) | Data flow and design | Current |
| [`huginn/docs/OPERATIONS.md`](huginn/docs/OPERATIONS.md) | Run, configure, recover | Current |
| [`huginn/docs/AGENT-OPTIONS.md`](huginn/docs/AGENT-OPTIONS.md) | Agent option reference | Current |
| [`huginn/docs/TESTING.md`](huginn/docs/TESTING.md) | Test coverage and commands | Current |
| [`blog/index.html`](blog/index.html) | Browsable build log | Current |
| [`blog/README.md`](blog/README.md) | Blog source index and format | Current |

## Contribution log

| Date | Work | Where | Commit | Evidence |
|---|---|---|---|---|
| 2026-12-08 | Built the complete Huginn port: five agents, auth, scheduler, queue, propagation, scenarios, UI | [`huginn/`](huginn/) | `254f294` | App test suite passed; fmt and clippy clean; live server check |
| 2026-12-08 | Added durable RSS dedupe and digest state, Post formats, durable scheduler claims and retries | [`huginn/src/`](huginn/src/) | `254f294` | Unit and pipeline tests |
| 2026-12-08 | Added the workspace README, app map, browsable blog and full app documentation | [`README.md`](README.md), [`APPS.md`](APPS.md), [`blog/`](blog/), [`huginn/docs/`](huginn/docs/) | `v0.1.0` | Local-link check passed in the committed archive; docs review |
| 2026-12-09 | Polished the Huginn UI: responsive filters, tables and forms; readable run times; empty states; delete guards; validated first-run admin config | [`huginn/`](huginn/), [`blog/`](blog/) | `9ccb919`, `55828ae` | 35 tests; fmt and clippy clean; clean-database admin env checks; browser checks |
| 2026-12-09 | Published the workspace to GitHub with `main` and tag `v0.1.0` | [`README.md`](README.md), [`APPS.md`](APPS.md) | `af43b1e` | Remote refs match local HEAD and tag |
| 2026-12-09 | Finalized the iron API probe reference: README, coverage table, corrections, blog post, served docs and mobile blog header | [`api-probe/`](api-probe/), [`docs/`](docs/), [`blog/`](blog/), [`README.md`](README.md) | `55828ae` | 17 probe tests; 35 app tests; 202 local links; blog pages and probe examples served with HTTP 200 |
| 2026-12-18 | Added the cross-process queue lock and a real two-process scheduler and queue test; documented SQLite multi-process operation | [`huginn/`](huginn/), [`APPS.md`](APPS.md), [`docs/`](docs/), [`blog/`](blog/) | `9e1ed26`, `6a59e56` | 36 tests pass; fmt and clippy clean; two live processes produced 15 runs, 15 events and 14 HTTP requests once |
| 2026-12-18 | Polished and optimized Huginn list queries, job runtimes and filtered empty states; extended paging and delete-cleanup coverage | [`huginn/`](huginn/), [`docs/`](docs/) | `68c6f9e` | 36 tests pass; fmt and clippy clean; filtered paging with tied timestamps and link cleanup verified |
| Earlier | Verified the framework API surface with a probe app | [`api-probe/`](api-probe/) | pre-repository | 17 probe tests at probe time |

## New app template

Copy this block into the registry when adding an app:

```markdown
| **App name** | App kind | Status | Source and licence | `path/` | `path/README.md` | Architecture · Operations · Tests | Post · Source | YYYY-MM-DD |
```

Minimum documentation for each new app:

- `README.md`: purpose, quick start, configuration, tests, limits.
- `docs/ARCHITECTURE.md`: components, data flow and data model.
- `docs/OPERATIONS.md`: environment, database, queue, reset and recovery.
- `docs/TESTING.md`: commands, coverage and what is not proven.
- One blog entry for the milestone (HTML page plus Markdown source).
- One row in this map with a commit id and a last-checked date.

## Known gaps across the workspace

- Lobsters and Solidus are specifications, not delivered apps.
- The API probe is a reference harness, not a published crate. It has no binary
  and does not test network database adapters.
- Huginn does not implement JavaScript agents, third-party senders, full
  Liquid, OAuth credentials, dry-run previews or a graph UI.
- Huginn's two-process deployment requires SQLite. Two live app processes and
  the shared queue lock are tested, but `iron`'s JSON database adapter keeps
  state in memory and remains single-process only.
- A late retry failure can still duplicate a delivery in a rare case.
- `vendor/iron` is a pinned submodule. A build needs it initialized; the
  repository does not copy the framework source into the app.
- The blog stores each post as Markdown source and rendered HTML. Update both
  when the evidence changes, or add a generator in a later pass.
