# API probe

A small test app that verified the iron API surface before the Huginn port was
written. It contains probes for routing, controllers, views, sessions, jobs,
mail, cable and storage.

**Status:** reference implementation, not a product app. It is kept because its
tests and notes support the claims in
[`docs/port-specs/API-PROBE.md`](../docs/port-specs/API-PROBE.md).

## Run the tests

From the workspace root:

```sh
cargo test --manifest-path api-probe/Cargo.toml
```

The probe used the local iron clone in `vendor/iron`. See the port-spec index
for the list of API changes that the probe proved.

## Relationship to Huginn

Huginn uses the APIs the probe exercised: resource routes and explicit POST
actions, `params.nested_rows` and checkbox arrays, JSON columns, session
regeneration, `Tracked::update_columns`, file and memory job adapters, and the
view helper subset. The completed app is in [`huginn/`](../huginn).
