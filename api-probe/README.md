# iron API probe

A compile-and-run reference for the `iron` APIs that the Lobsters, Solidus and
Huginn port specifications rely on. It is the evidence base for
[`docs/port-specs/API-PROBE.md`](../docs/port-specs/API-PROBE.md) and a worked
example for Rust developers who build on `iron`.

**Status:** reference harness, checks pass on 2026-12-09. It is not a product
app and has no binary or deployment. The completed app that consumes these APIs
is [Huginn on iron](../huginn/README.md).

## Why it exists

The three port specifications were written from the framework source. Prose can
be wrong about a signature or a path. This crate compiles every shape the specs
use and tests the claims a compiler cannot check. The corrections it found are
listed in [API-PROBE.md](../docs/port-specs/API-PROBE.md).

## Run the checks

From the workspace root:

```sh
git submodule update --init --recursive
cargo fmt --manifest-path api-probe/Cargo.toml --check
cargo clippy --manifest-path api-probe/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path api-probe/Cargo.toml
```

Current result: 17 tests pass, with clean formatting and clippy checks. The
tests use in-memory and SQLite storage and make no network requests.

On a machine with little space on the system drive:

```sh
export CARGO_TARGET_DIR=D:/huginn-target
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
```

## What it covers

| Area | File | Proof |
|---|---|---|
| Routes | [`src/routes.rs`](src/routes.rs) | Resource, nested, namespace, scope and member/collection routes; POST mutations |
| Models | [`src/models.rs`](src/models.rs) | All three specs' tables with string limits, text, integers, floats, booleans, JSON and timestamps |
| Schema | [`src/schema.rs`](src/schema.rs) | Creation plus add, change, rename, remove and drop operations |
| Queries | [`src/queries.rs`](src/queries.rs) | Filters, ordering, paging, groups and associations against the memory adapter |
| Controllers | [`src/controllers.rs`](src/controllers.rs) | Filters, strong params, nested rows, CSRF, redirects and flashes |
| Views | [`src/helpers_view.rs`](src/helpers_view.rs), [`views/`](views/) | Layouts, partials, forms, URLs and the formatting helpers |
| Services | [`src/services.rs`](src/services.rs) | Jobs, mail, cable and storage crates, including their adapter limits |
| Session surface | [`src/session_surface.rs`](src/session_surface.rs) | Session and CSRF shapes used by the ports |
| Tests | [`tests/probe.rs`](tests/probe.rs) | Runtime route methods, pager offsets, rollback, a request round trip, templates and the layer-5 crates |

## Use it as a reference

Read [`src/routes.rs`](src/routes.rs) for route shapes, [`src/controllers.rs`](src/controllers.rs)
for controller and parameter handling, and [`src/schema.rs`](src/schema.rs)
with [`src/models.rs`](src/models.rs) for the ORM. Each file keeps the
specification shape beside the code that compiles. For a complete application
that uses these pieces in a real workflow, read the
[Huginn architecture](../huginn/docs/ARCHITECTURE.md).

The framework itself is a pinned Git submodule at `vendor/iron`. This workspace
does not modify it. The probe follows the pinned commit
`f2644243e414bc86c9c1cccc822fa980d4de581d`; update it only with the submodule.

## Limits

- It is a harness, not a reusable library or binary. `publish = false` is
  intentional: it combines models from three domains and allows dead code so
  every API shape can be checked.
- It uses the memory adapter and SQLite. Network database adapters are not
  exercised here; Huginn tests the JSON adapter.
- Asset and translation helpers are not covered by the helper page.
- The compile proves signatures and the tests prove listed behaviours. They do
  not prove every endpoint or edge case of a future port.

## Related documents

- [API probe claims and corrections](../docs/port-specs/API-PROBE.md)
- [Port specification index](../docs/port-specs/README.md)
- [Huginn on iron](../huginn/README.md)
- [Workspace README](../README.md)
- [App and contribution map](../APPS.md)
- [Blog: the API probe behind the ports](../blog/iron-api-probe.html)
