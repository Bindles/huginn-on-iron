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

Last run on 2026-12-18: **233 tests passed**, `cargo fmt --check` passed and
`cargo clippy --all-targets -- -D warnings` passed.

## Unit coverage map

| Module | Tests | What the tests check |
|---|---:|---|
| `friendly_id` | 29 | Transliteration and Rails parameterization (including combining marks and multi-character separators), candidates, reserved words, numeric and taken conflicts (case-insensitive), UUID/sequential suffixes, scopes, history, localization, store finders, model config and compatibility helpers |
| `pagy` | 31 | Legacy metadata/series, Offset validation and overflow, Countish/Countless, request and query parsing, URL templates/hashes, headers and header order, keyset cursors, calendar units, render helpers and JSON:API options |
| `aasm` | 18 | Legacy transitions, guard failures and history; `MachineBuilder`/`Fsm` states, events, multiple transitions, guards/unless, targeted/payload events, ordered callbacks, error/ensure handling, whiny mode, timestamps, inspection and persistence adapters |
| `rack_attack` | 21 | Safelist/blocklist precedence, matchers and IP networks, throttles, tracks, Fail2Ban/Allow2Ban, cache stores, detailed request fields, responses, events/notifications and legacy `Policy` |
| `dentaku` | 24 | Precedence, unary signs, powers, percentages, variables, comparisons, boolean/bitwise logic, IF/CASE, loops, arrays/objects, strings, dates/durations, built-ins, custom functions, memory/cache, strict/lenient errors, dependency/identifier dedupe rules, dotted identifiers and bulk solving |
| `http_accept_language` | 19 | Ruby parsing and quality rules, tie order, malformed headers, exact/prefix/region matching, sanitizing, middleware `Env`, AutoLocale helpers and compatibility parser/best-match helpers |
| `marcel` | 32 | Embedded extension/alias/parent tables, magic rules, specificity, declared-type grammar, ZIP and XML refinement, runtime registration/reset, canonical types, Windows path scanner rules, non-ASCII case rules, child checks and file/reader helpers |
| `diff_lcs` | 17 | LCS (including long repeated sequences), `diff`, `sdiff`, context changes, hunks and context counts, old/unified/context rendering, forward/reverse patching and auto-discovery, out-of-range and very large patch positions, conflicts and traversal callbacks |
| `redcarpet` | 20 | Classic safe subset, optioned block/inline renderer, BOM stripping, wildcard/emphasis and escaped UTF-8, tables, fenced/indented code, autolinks, extra inline flags, footnotes, raw HTML filters, safe links, renderer options, TOC anchors, StripDown output including fence/paragraph/reference edges, HTML5 blocks and trailing newlines |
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
- Built-in `rust-anything fuzz` with 30 generator inputs per seed reported
  **1195/1195** exact for seed 1 and **1196/1196** exact for seed 2.
- A focused temporary generator reported **1131/1131** exact, including
  random diff, Accept-Language, Pagy, Redcarpet and audit-regression cases.
- A custom Dentaku generator reported **733/743** exact. The 10 remaining
  differences are known representation/environment differences: 6 Ruby
  `Duration::Value` inspect strings contain a process-random `0x...` object id;
  3 date values use this Windows machine's Ruby local `-05:00` offset where the
  port emits UTC `Z`; 1 same-day date subtraction is Ruby `Rational` `0/1`
  where the port returns numeric `0`.
- The temporary harness contains small adapters outside `gemports`: Rack
  request path/URI validation, Pagy query/request error ordering and the
  Active Support `max_length > i32::MAX` range guard.

The harness, generated crate, installed gems and recordings are not committed.
`gemports` remains dependency-free. The suites are evidence for the tested
behaviour, not an exhaustive proof of the full gem APIs.

## What is proven

- The public functions compile and pass 233 unit tests on this workspace
  toolchain.
- Formatting is clean and clippy reports no warnings with warnings denied.
- `cargo test` passes with no Ruby installation or network access.
- The 422 curated differential cases across 40 facade functions match the real
  Ruby gems exactly under `rust-anything`, as do 1195 and 1196 built-in fuzz
  cases for seeds 1 and 2, 1131 focused generated cases, and 733 of 743
  custom Dentaku cases (10 documented representation/environment differences).

## What is not proven

- **Not exhaustive parity.** The differential suites are curated or generated
  for the listed facade functions; they do not replay every upstream test or
  cover every public method. Unlisted encodings, Ruby object interop,
  local-timezone/Rational display and downstream Rails/ActiveRecord integration
  are not covered.
- **Fuzz runs are temporary evidence.** The two built-in fuzz runs and custom
  generators were run in the temporary harness and are not committed as
  repository tests. There is no committed property suite; malformed input
  floods, adversarial ZIP/XML files and very deep nesting are bounded by code
  limits but not exhaustively fuzzed.
- **Harness-only compatibility.** Rack URI/path validation, Pagy query/request
  error ordering and Active Support's `max_length` range guard are implemented
  in the temporary adapter, not in `gemports`.
- **No performance claims.** No benchmarks were run.
- **No browser or integration check.** The crate has no UI; HTML strings are
  checked directly in unit tests. No live web app consumes the crate yet.
- **No external ecosystem test.** There is no Rack, Rails, ActiveRecord or host
  application integration beyond the pure request/store models.
