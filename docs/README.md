# Documentation index

This folder holds the clean-room specifications and shared project notes.

## Start here

- [Workspace README](../README.md) — project entry point.
- [App map](../APPS.md) — every app, document and contribution.
- [Build log](../blog/index.html) — browsable milestones and release notes.
- [Blog source](../blog/README.md) — post list and writing rules.

## Port specifications

| Document | App | Status |
|---|---|---|
| [port-specs/README.md](port-specs/README.md) | Method, framework evidence and build order | Current |
| [port-specs/huginn.md](port-specs/huginn.md) | Huginn | Implemented |
| [port-specs/lobsters.md](port-specs/lobsters.md) | Lobsters | Implemented |
| [port-specs/solidus.md](port-specs/solidus.md) | Solidus | Working core |
| [port-specs/ruby-gem-candidates.md](port-specs/ruby-gem-candidates.md) | 40 Ruby gem port candidates | Current |
| [port-specs/API-PROBE.md](port-specs/API-PROBE.md) | Framework API probe | Reference |

## App documentation

Detailed documents live with each app.

**Huginn:**

- [App README](../huginn/README.md)
- [Architecture](../huginn/docs/ARCHITECTURE.md)
- [Operations](../huginn/docs/OPERATIONS.md)
- [Agent options](../huginn/docs/AGENT-OPTIONS.md)
- [Testing](../huginn/docs/TESTING.md)

**Lobsters:**

- [App README](../lobsters/README.md)
- [Architecture](../lobsters/docs/ARCHITECTURE.md)
- [Operations](../lobsters/docs/OPERATIONS.md)
- [Testing](../lobsters/docs/TESTING.md)

**Solidus:**

- [App README](../solidus/README.md)
- [Architecture](../solidus/docs/ARCHITECTURE.md)
- [Operations](../solidus/docs/OPERATIONS.md)
- [Testing](../solidus/docs/TESTING.md)

**Ruby gem ports:**

- [Gem ports README](../gem-ports/README.md)
- [Architecture](../gem-ports/docs/ARCHITECTURE.md)
- [Operations](../gem-ports/docs/OPERATIONS.md)
- [Testing](../gem-ports/docs/TESTING.md)
- [Candidate registry](port-specs/ruby-gem-candidates.md)

**Reference:**

- [API probe README](../api-probe/README.md) — tested iron reference harness
- [API probe notes](port-specs/API-PROBE.md) — framework corrections

## Documentation rules

- Link documents to the app row in [`APPS.md`](../APPS.md).
- Keep the README focused on quick start and orientation.
- Keep architecture, operations and testing in separate app documents.
- Record known gaps. Do not describe an untested path as proven.
