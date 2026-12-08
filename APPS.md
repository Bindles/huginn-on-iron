# App, project and contribution map

Last updated: 2026-12-08

This is the central index for every app, framework project, contribution and
document in this workspace. Add one row for each new item and link its README,
architecture notes, operations notes, tests and blog post.

## How to use this map

1. Add the app or project to the registry table.
2. Add its README and document links.
3. Add a contribution row when work is delivered.
4. Add a blog post for the release or milestone.
5. Record limits honestly. A known gap is part of the map.

## App registry

| App or project | Kind | Status | Source | Code | README | Docs | Blog |
|---|---|---|---|---|---|---|---|
| **Huginn on iron** | Agent automation web app | **Complete** — 34 tests pass | Huginn, MIT | [`huginn/`](huginn/) | [`README`](huginn/README.md) | [Architecture](huginn/docs/ARCHITECTURE.md) · [Operations](huginn/docs/OPERATIONS.md) · [Agents](huginn/docs/AGENT-OPTIONS.md) · [Tests](huginn/docs/TESTING.md) | [Build log](blog/2026-12-08-huginn-on-iron.md) |
| **API probe** | Framework verification harness | Reference implementation | iron | [`api-probe/`](api-probe/) | [`README`](api-probe/README.md) | [API probe notes](docs/port-specs/API-PROBE.md) | — |
| **iron** | Rust web framework | External dependency, not modified here | iron, MIT | [`vendor/iron/`](vendor/iron/) | [iron README](vendor/iron/README.md) | [Porting notes](vendor/iron/PORTING.md) | — |
| **Lobsters port** | Planned app | Specification ready | Lobsters, BSD-3 | — | — | [Spec](docs/port-specs/lobsters.md) | — |
| **Solidus port** | Planned app | Specification ready | Solidus, BSD-3 | — | — | [Spec](docs/port-specs/solidus.md) | — |

## Documentation registry

| Document | Purpose | Status |
|---|---|---|
| [`README.md`](README.md) | Workspace entry point | Current |
| [`docs/README.md`](docs/README.md) | Documentation index | Current |
| [`docs/port-specs/README.md`](docs/port-specs/README.md) | Port method and build order | Current |
| [`docs/port-specs/huginn.md`](docs/port-specs/huginn.md) | Huginn behaviour specification | Implemented |
| [`docs/port-specs/API-PROBE.md`](docs/port-specs/API-PROBE.md) | Framework API evidence | Reference |
| [`huginn/README.md`](huginn/README.md) | App quick start and overview | Current |
| [`huginn/docs/ARCHITECTURE.md`](huginn/docs/ARCHITECTURE.md) | Data flow and design | Current |
| [`huginn/docs/OPERATIONS.md`](huginn/docs/OPERATIONS.md) | Run, configure, recover | Current |
| [`huginn/docs/AGENT-OPTIONS.md`](huginn/docs/AGENT-OPTIONS.md) | Agent option reference | Current |
| [`huginn/docs/TESTING.md`](huginn/docs/TESTING.md) | Test coverage and commands | Current |
| [`blog/README.md`](blog/README.md) | Blog index | Current |

## Contribution log

| Date | Work | Where | Evidence |
|---|---|---|---|
| 2026-12-08 | Built the complete Huginn port: five agents, auth, scheduler, queue, propagation, scenarios, UI | [`huginn/`](huginn/) | 34 tests; fmt and clippy clean; live server check |
| 2026-12-08 | Added durable RSS dedupe and digest state, Post formats, durable scheduler claims and retries | [`huginn/src/`](huginn/src/) | Unit and pipeline tests |
| 2026-12-08 | Added the workspace README, app map, blog and full app documentation | [`README.md`](README.md), [`APPS.md`](APPS.md), [`blog/`](blog/), [`huginn/docs/`](huginn/docs/) | Documentation review |
| Earlier | Verified the framework API surface with a probe app | [`api-probe/`](api-probe/) | 17 probe tests at probe time |

## New app template

Copy this block into the registry when adding an app:

```markdown
| **App name** | App kind | Status | Source and licence | `path/` | `path/README.md` | Architecture · Operations · Tests | Blog post |
```

Minimum documentation for each new app:

- `README.md`: purpose, quick start, configuration, tests, limits.
- `docs/ARCHITECTURE.md`: components, data flow and data model.
- `docs/OPERATIONS.md`: environment, database, queue, reset and recovery.
- `docs/TESTING.md`: commands, coverage and what is not proven.
- One blog entry for the milestone.
- One row in this map.

## Known gaps across the workspace

- Lobsters and Solidus are specifications, not delivered apps.
- Huginn does not implement JavaScript agents, third-party senders, full
  Liquid, OAuth credentials, dry-run previews or a graph UI.
- Huginn has no multi-process end-to-end test. The unique claim index and lease
  are tested, but two live app processes were not run.
- A late retry failure can still duplicate a delivery in a rare case.
- `vendor/iron` is an external clone and is not tracked as app source here.
