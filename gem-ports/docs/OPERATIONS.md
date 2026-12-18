# Operations

`gem-ports` is a pure Rust library crate. It has no server, database, queue,
network call, background process or runtime configuration. `cargo` builds it
and callers link it as a path dependency. The only filesystem helpers are the
explicit `marcel::mime_type_from_path` and `marcel::mime_type_from_reader`
convenience functions.

## Toolchain and build

Use a stable Rust toolchain with Cargo. The workspace convention is to keep the
build folder outside the repository when disk space on the system drive is
tight:

```sh
export CARGO_TARGET_DIR=D:/huginn-target
cargo build --manifest-path gem-ports/Cargo.toml
```

For local development from the crate directory:

```sh
cd gem-ports
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

There are no features, environment variables, configuration files or optional
dependencies.

## Using the library

Add a path dependency in the consumer crate:

```toml
[dependencies]
gemports = { path = "../gem-ports" }
```

Import only the modules needed:

```rust
use gemports::dentaku::{evaluate_number, Value};
use gemports::http_accept_language::best_match_or;
use gemports::marcel::mime_type;
use std::collections::HashMap;

let mut vars = HashMap::new();
vars.insert("x".to_string(), Value::Number(4.0));
assert_eq!(evaluate_number("x * 2 + 1", &vars).unwrap(), 9.0);

let locale = best_match_or("fr-CA,fr;q=0.8", &["en", "fr"], "en");
assert_eq!(locale, "fr");

assert_eq!(
    mime_type("photo.png", Some(b"\x89PNG\r\n\x1a\n"), None),
    "image/png"
);
```

The expanded APIs sit beside the compatibility helpers:

- `pagy::Offset::new(OffsetOptions::new(count, page, limit))` for metadata,
  URLs, headers and series; `Countish` and `Countless`; `KeysetPlan` and
  calendar types for cursor and time units.
- `aasm::MachineBuilder` + `Fsm::new` for callbacks, guards, payloads and
  persistence adapters.
- `rack_attack::Configuration` + `DetailedRequest` + `evaluate` for full rules
  and match data.
- `friendly_id::FriendlyIdStore` with `FriendlyIdConfig` for scopes, history,
  localized slugs and finders.
- `redcarpet::Markdown::with_options` for extension flags and renderer
  options, plus `toc_markdown` and `strip_markdown`.
- `dentaku::Calculator` for memory, formulas, custom functions, strict or
  lenient evaluation and bulk solving.
- `marcel::Magic` and `magic_add`/`magic_remove`/`mime_type_extend` for runtime
  MIME rules.

For untrusted text, use `rinku::auto_link_plain` or
`rinku::auto_link_plain_all`; they escape all HTML. The HTML-preserving
`auto_link` functions copy existing tags verbatim and assume trusted HTML.

## State and lifetime

- `friendly_id::FriendlyIdStore` holds records, slug history and scopes in
  memory. Persist the records and slugs in your own storage if they must survive
  a restart.
- `aasm::StateMachine` and `aasm::Fsm` hold state, callbacks and history in
  memory. Persist the state through the `Persistence` trait or your own model.
- `rack_attack::Configuration` keeps throttle, track and ban counters in its
  store. The bundled `MemoryStore` is per configuration and per process; the
  caller supplies `now` in seconds, so use one consistent time source. Cleanup
  happens lazily during matching checks. Custom `CacheStore` implementations can
  share state outside the process.
- `marcel` has a process-wide runtime rule registry behind a lock. It starts
  from the embedded static database; `magic_add`, `magic_remove`,
  `magic_canonicalize` and `mime_type_extend` modify runtime overrides until
  `reset_registry` or process exit. Concurrent readers are safe.
- `rinku::set_skip_tags` sets optional default skip tags for the current
  thread. Pass `None` to clear them or use `AutoLinkOptions::with_skip_tags`
  for per-call choices.
- `pagy`, `dentaku`, `diff_lcs`, `redcarpet`, `http_accept_language` and
  `marcel` detection keep no per-call global state and are safe to call from
  concurrent tasks with independent inputs.

## Limits and recovery

- `rack_attack` memory buckets grow with the number of matching rules and
  client keys. Recreate the configuration or store to clear all counters; there
  is no persistence unless you supply a shared `CacheStore`.
- `redcarpet` and `rinku` process input in memory and do not enforce input
  size limits; apply request-size limits in the web layer for untrusted
  Markdown or HTML. Redcarpet block nesting is capped at 32 levels and inline
  nesting at 64; deeper content falls back safely.
- `diff_lcs::diff` allocates an `(n + 1) x (m + 1)` LCS table. Very large
  sequences need a lot of memory; use it on lines or modest lists. Patch
  conflicts are returned explicitly rather than partially applied.
- `dentaku` does not enforce expression or input size limits; callers must
  apply limits to untrusted formulas. Basic arithmetic can overflow to
  non-finite floats, while some built-in functions reject non-finite results
  with a type error. Bulk solving reports cyclic or failed formulas explicitly
  (or as `Value::Undefined` in lenient mode). Date/time values are normalized
  to UTC, and durations are typed values; Ruby's local-timezone output,
  Rational display and random object-id inspect strings are not reproduced.
  Rack request path/URI validation is the caller's job when building
  `DetailedRequest`; the temporary differential harness adds an adapter for
  some such edge cases.
- `marcel` magic/XML/ZIP scans use bounded reads for deeply nested or large
  ZIP/XML content, so crafted files may fall back to a less specific type
  instead of unbounded scanning.
- `pagy` validates page, limit, count and calendar bounds with typed errors;
  keyset cursor decoding rejects malformed base64/JSON data explicitly.
- There is no reset, migration or database recovery step for the pure modules
  because they store nothing outside the values above.

## Publishing

The crate has `publish = false` and is not published to crates.io. Keep it as a
workspace path dependency. If it is reused outside this repository, update the
licence and attribution review for the original gem licences listed in
[`../README.md`](../README.md) and the
[candidate registry](../../docs/port-specs/ruby-gem-candidates.md). Marcel's
embedded MIME data comes from the Apache-2.0 upstream database; keep the
attribution and licence notice when redistributing.
