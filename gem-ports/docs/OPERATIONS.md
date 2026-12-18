# Operations

`gem-ports` is a pure Rust library crate. It has no server, database, queue,
network call, background process or runtime configuration. `cargo` builds it
and callers link it as a path dependency.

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

For untrusted text, use `rinku::auto_link_plain` or
`rinku::auto_link_plain_all`; they escape all HTML. The HTML-preserving
`auto_link` functions copy existing tags verbatim and assume trusted HTML.

## State and lifetime

- `aasm::StateMachine` holds state and history in memory. Persist the state
  string or enum in your own model if it must survive a restart.
- `rack_attack::Policy` keeps throttle buckets in memory. The caller supplies
  `now` in seconds, so use a monotonic or wall-clock source consistently.
  Buckets are per `Policy` and per `(rule name, IP)`. They are not shared
  between processes and are not persisted. Cleanup happens lazily when a
  matching request is checked.
- `pagy::Pagy`, `friendly_id`, `diff_lcs`, `redcarpet`, `rinku`, `marcel`,
  `dentaku` and `http_accept_language` keep no global state and are safe to
  call from concurrent tasks with independent inputs.

## Limits and recovery

- `rack_attack` grows one bucket per matching rule and IP for the life of the
  policy. Recreate the policy or process to clear all throttles; there is no
  persistence or distributed store.
- `redcarpet` and `rinku` process input in memory. They do not enforce size
  limits; apply request-size limits in the web layer for untrusted Markdown or
  HTML. Markdown inline and blockquote nesting is capped at 32 levels.
- `diff_lcs::diff` allocates an `(n + 1) x (m + 1)` LCS table. Very large
  sequences need a lot of memory; use it on lines or modest lists.
- `dentaku` evaluates eagerly, including both branches of `if`; non-finite
  results return `TypeError`. Apply expression and input size limits in the
  calling layer for untrusted formulas.
- There is no reset, migration or database recovery step because the crate
  stores nothing.

## Publishing

The crate has `publish = false` and is not published to crates.io. Keep it as a
workspace path dependency. If it is reused outside this repository, update the
licence and attribution review for the original gem licences listed in
[`../README.md`](../README.md) and the
[candidate registry](../../docs/port-specs/ruby-gem-candidates.md).
