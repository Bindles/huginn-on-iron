# The iron API probe behind the ports

**Date:** 2026-12-09  
**Status:** Reference harness verified  
**Code:** [`api-probe/`](../api-probe/)  
**Docs:** [API probe notes](../docs/port-specs/API-PROBE.md)  
**Map entry:** [`APPS.md`](../APPS.md)

## What was built

`api-probe` is a small Rust crate that compiles and tests the `iron` API surface
used by the Lobsters, Solidus and Huginn port specifications. It is not a
product app. It is the evidence base for developers who build on `iron`.

The crate covers:

- resource, nested, namespace, scope, member and collection routes;
- models and migrations for the tables in all three specifications;
- queries, associations, paging, grouping and transactions;
- controllers, filters, strong parameters, CSRF and redirects;
- layouts, partials, forms, URLs and helper calls;
- jobs, mail, cable and storage crates at runtime.

## Why it matters

The port specifications were written from the framework source. A signature or
a path can still be wrong in prose. The probe checks the claims before app code
depends on them.

It found corrections that shaped the Huginn port:

- `member_route` and `collection_route` register GET only. Mutations such as
  agent `run` and `toggle` need the explicit `post` route.
- `scope`, `namespace`, `shallow` and `constrain` take a closure that returns
  `()`, so the body ends with a semicolon.
- There is no singular `resource`; `resources_only` still adds `:id`.
- `page()` offsets and `update_columns` argument shapes needed exact tests, not
  guesses.

The full list with replacements is in
[API-PROBE.md](../docs/port-specs/API-PROBE.md).

## What was checked

On 2026-12-09:

- 17 tests pass.
- `cargo fmt --check` passes.
- `cargo clippy --all-targets -- -D warnings` passes.
- The runtime tests cover route methods and paths, pager offsets, transaction
  rollback, a create/update/delete request round trip, template rendering and
  the jobs, mail, cable and storage crates.
- The tests use the memory adapter and SQLite and make no network requests.

Huginn is the working app built on these APIs. Its 36 tests cover the full
scheduler, agent and propagation loop, including a two-process run on SQLite.

## Limits

- The probe is a reference harness, not a published crate. It combines models
  from three domains and allows dead code so every API shape can be checked.
- It does not test network database adapters. Huginn tests the JSON adapter
  for single-process use and SQLite for its two-process suite.
- Asset and translation helpers are not covered by the helper page.
- Compiling a signature and testing listed behaviours does not prove every
  endpoint or edge case of a future port.

## Read next

- [API probe README](../api-probe/README.md)
- [API probe claims and corrections](../docs/port-specs/API-PROBE.md)
- [Port specification index](../docs/port-specs/README.md)
- [Huginn on iron](../blog/huginn-on-iron.html)
- [Huginn README](../huginn/README.md)
- [App and contribution map](../APPS.md)
