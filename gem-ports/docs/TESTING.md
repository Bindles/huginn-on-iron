# Testing

The crate uses pure Rust unit tests. There is no Ruby runtime, network access,
database or fixture data file needed for `cargo test`. Tests live beside each
module in `#[cfg(test)]` blocks and submodules.

## Commands

```sh
export CARGO_TARGET_DIR=D:/huginn-target
cd gem-ports
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Last run on 2026-12-18: **228 tests passed**, `cargo fmt --check` passed and
`cargo clippy --all-targets -- -D warnings` passed.

## Unit coverage map

| Module | Tests | What the tests check |
|---|---:|---|
| `friendly_id` | 28 | Transliteration and Rails parameterization, candidates, reserved words, numeric and taken conflicts (case-insensitive), UUID/sequential suffixes, scopes, history, localization, store finders, model config and compatibility helpers |
| `pagy` | 31 | Legacy metadata/series, Offset validation and overflow, Countish/Countless, request and query parsing, URL templates/hashes, headers and header order, keyset cursors, calendar units, render helpers and JSON:API options |
| `aasm` | 18 | Legacy transitions, guard failures and history; `MachineBuilder`/`Fsm` states, events, multiple transitions, guards/unless, targeted/payload events, ordered callbacks, error/ensure handling, whiny mode, timestamps, inspection and persistence adapters |
| `rack_attack` | 21 | Safelist/blocklist precedence, matchers and IP networks, throttles, tracks, Fail2Ban/Allow2Ban, cache stores, detailed request fields, responses, events/notifications and legacy `Policy` |
| `dentaku` | 23 | Precedence, unary signs, powers, percentages, variables, comparisons, boolean/bitwise logic, IF/CASE, loops, arrays/objects, strings, dates/durations, built-ins, custom functions, memory/cache, strict/lenient errors, dependencies/identifiers and bulk solving |
| `http_accept_language` | 19 | Ruby parsing and quality rules, tie order, malformed headers, exact/prefix/region matching, sanitizing, middleware `Env`, AutoLocale helpers and compatibility parser/best-match helpers |
| `marcel` | 31 | Embedded extension/alias/parent tables, magic rules, specificity, declared-type grammar, ZIP and XML refinement, runtime registration/reset, canonical types, child checks and file/reader helpers |
| `diff_lcs` | 16 | LCS, `diff`, `sdiff`, context changes, hunks and context counts, old/unified/context rendering, forward/reverse patching and auto-discovery, conflicts and traversal callbacks |
| `redcarpet` | 19 | Classic safe subset, optioned block/inline renderer, tables, fenced/indented code, autolinks, extra inline flags, footnotes, raw HTML filters, safe links, renderer options, TOC anchors, StripDown output, HTML5 blocks and trailing newlines |
| `rinku` | 22 | URL/email modes, punctuation and brackets, `www.`, attributes, custom/global skip tags, short domains, callback links, entity and quote handling, HTML-preserving vs plain-text mechanics, idempotence and edge cases |

## Differential verification

A temporary harness outside the repository checked the Rust modules against the
real Ruby gems on 2026-12-18:

- A Ruby oracle facade wraps **40 module functions** across all ten gems. It
  returns `["ok", value]` or `["err", exception_class]`; Rust adapters return
  the same shape by calling the real `gemports` modules.
- The real gem sources, Rack and Active Support support files, and compiled
  native extensions for Rinku and Redcarpet were installed in a temporary
  folder.
- A generated `rust-anything` 6.1.0 bridge built the adapters against Ruby 4.0.
- The input set has **422 curated cases** covering normal, boundary and
  malformed inputs for all ten modules.
- `rust-anything diff` used exact value comparison and reported
  **422/422 cases match** on 2026-12-18.

The harness, generated crate, installed gems and recordings are not committed.
`gemports` remains dependency-free. The curated suite is evidence for the tested
behaviour, not an exhaustive proof of the full gem APIs.

## What is proven

- The public functions compile and pass 228 unit tests on this workspace
  toolchain.
- Formatting is clean and clippy reports no warnings with warnings denied.
- `cargo test` passes with no Ruby installation or network access.
- The 422 curated differential cases across 40 facade functions match the real
  Ruby gems exactly under `rust-anything`.

## What is not proven

- **Not exhaustive parity.** The differential suite is curated, not generated
  from every upstream test or every public method. Unlisted encodings, Ruby
  object interop and downstream Rails/ActiveRecord integration are not covered.
- **No property or fuzz tests.** Edge cases outside the listed tests, such as
  malformed input floods, adversarial ZIP/XML files or very deep nesting, are
  bounded by code limits but not fuzzed.
- **No performance claims.** No benchmarks were run.
- **No browser or integration check.** The crate has no UI; HTML strings are
  checked directly in unit tests. No live web app consumes the crate yet.
- **No external ecosystem test.** There is no Rack, Rails, ActiveRecord or host
  application integration beyond the pure request/store models.
