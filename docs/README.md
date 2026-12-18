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
| [port-specs/lobsters.md](port-specs/lobsters.md) | Lobsters | Specification |
| [port-specs/solidus.md](port-specs/solidus.md) | Solidus | Specification |
| [port-specs/API-PROBE.md](port-specs/API-PROBE.md) | Framework API probe | Reference |

## App documentation

Huginn's detailed documents live with the app:

- [App README](../huginn/README.md)
- [Architecture](../huginn/docs/ARCHITECTURE.md)
- [API probe README](../api-probe/README.md) — tested iron reference harness
- [API probe notes](port-specs/API-PROBE.md) — framework corrections
- [Operations](../huginn/docs/OPERATIONS.md)
- [Agent options](../huginn/docs/AGENT-OPTIONS.md)
- [Testing](../huginn/docs/TESTING.md)

## Documentation rules

- Link documents to the app row in [`APPS.md`](../APPS.md).
- Keep the README focused on quick start and orientation.
- Keep architecture, operations and testing in separate app documents.
- Record known gaps. Do not describe an untested path as proven.
