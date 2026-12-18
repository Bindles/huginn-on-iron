# Ruby gem ports: ten expanded ports verified against Ruby

**Date:** 2026-12-18  
**Status:** 10 expanded ports · 233 tests · 422/422 curated differential cases plus generated checks · 40-gem registry  
**Code:** [`gem-ports/`](../gem-ports/)  
**Docs:** [README](../gem-ports/README.md) · [Architecture](../gem-ports/docs/ARCHITECTURE.md) · [Operations](../gem-ports/docs/OPERATIONS.md) · [Testing](../gem-ports/docs/TESTING.md)  
**Map entry:** [`APPS.md`](../APPS.md)

## What was built

The workspace map had three Ruby web apps: Huginn, Lobsters and Solidus. The
Ruby gem track adds ten clean-room Rust library ports in the `gemports` crate
(library name `gemports`). The crate has no third-party dependencies, no
binary, no database and no network code, and keeps
`#![forbid(unsafe_code)]`.

The [candidate registry](../docs/port-specs/ruby-gem-candidates.md) lists 40
gems checked through GitHub on 2026-12-18 for canonical path, licence and area.
Ten are ported; 30 remain candidates in the [app map](../APPS.md#ruby-gem-port-map).

## The ten expanded ports

- **FriendlyId** (`friendly_id`): Active Support-style transliteration and
  parameterization, candidate selection, reserved words, numeric conflicts,
  UUID and sequential suffixes, scoped slugs, history, localized slugs,
  in-memory store, finders and model configuration.
- **Pagy** (`pagy`): legacy metadata and series plus the Pagy 43 core:
  Offset validation/overflow, Countish and Countless, request/query parsing,
  URL templates and hashes, response headers, keyset cursors, calendar units
  and render helpers.
- **AASM** (`aasm`): the legacy state machine plus a builder-driven `Fsm` with
  guarded and `unless` transitions, targeted and payload events, ordered
  callbacks, error/ensure hooks, history, inspection, whiny/namespace/timestamp
  options and a persistence trait.
- **Rack::Attack** (`rack_attack`): safelists, blocklists, throttles, tracks,
  Fail2Ban/Allow2Ban, matcher types, injectable cache stores, responses,
  events, detailed requests and the legacy policy API.
- **Dentaku** (`dentaku`): numbers, strings, booleans, null, arrays, objects,
  dates and durations; arithmetic, comparisons, boolean and bitwise logic;
  CASE/IF, loops, collection/string/math functions; custom Rust functions,
  memory, cache, dependencies, identifiers and bulk solving.
- **http_accept_language**: the upstream parser, Ruby quality and tie rules,
  exact/prefix/region matching, locale sanitizing, Rack-style middleware `Env`
  and AutoLocale helpers.
- **Marcel** (`marcel`): embedded upstream MIME tables for extensions, aliases,
  parents and magic rules, ZIP central-directory and XML-root refinement,
  declared-type validation, runtime rule registration and file/reader helpers.
- **Diff::LCS** (`diff_lcs`): LCS, classic and context changes, hunks,
  `sdiff`, forward and reverse patching with auto-discovery, traversal
  callbacks and old/unified/context rendering.
- **Redcarpet** (`redcarpet`): an optioned Markdown engine with tables, fenced
  code, autolinks, strikethrough, underline, highlight, quotes, superscript,
  footnotes, setext headings, reference links, nested lists, renderer options,
  TOC rendering and StripDown rendering, plus the classic safe helper.
- **Rinku** (`rinku`): URL and email modes, link attributes, custom and global
  skip tags, short domains, callback links, HTML-preserving autolinking and
  HTML-escaping plain-text helpers.

The registry marks the other 30 gems as candidates. They cover authentication,
authorization, background jobs, HTTP clients, HTML parsing, templates,
testing, static analysis, web frameworks, servers, search and database tools.
Brakeman is listed as a candidate only because its Brakeman Public Use License
is non-commercial; Sidekiq is LGPL-3.0.

## How it was checked

On 2026-12-18, with target folder `D:/huginn-target`:

- **233 unit tests pass** in `gem-ports/`. The crate is pure Rust, with no Ruby
  runtime needed for `cargo test`.
- `cargo fmt --check` passes.
- `cargo clippy --all-targets -- -D warnings` passes.
- **Differential verification:** the real gems were installed in a temporary
  folder, exposed through a 40-function Ruby oracle facade, and compared with
  the real Rust modules through a generated `rust-anything` 6.1.0 bridge on
  Ruby 4.0. Exact comparison of **422 curated cases** gave **422/422 match**.
  Built-in fuzz gave **1195/1195** (seed 1) and **1196/1196** (seed 2); a
  focused generator gave **1131/1131**; a custom Dentaku generator gave
  **733/743**. The harness and installed gems live outside the repository and
  are not committed.
- **Known Dentaku differences:** the 10 remaining custom cases are Ruby
  object-id inspect strings (6), local Windows Ruby timezone offset `-05:00`
  versus UTC `Z` (3), and Ruby `Rational` `0/1` versus numeric `0` (1).

The tests cover normal, boundary and malformed inputs across all ten modules.
The differential suites are a strong parity check for those cases, not proof of
every method or Ruby encoding path.

## Limits and unproven items

- **Tested parity, not exhaustive parity.** The 422 curated cases and generated
  runs cover the facade functions, not every upstream test, public method,
  Ruby object/encoding path or Rails/ActiveRecord/Rack integration.
- **No database or framework runtime.** FriendlyId uses an in-memory store;
  Pagy has no framework glue or frontend assets; Rack::Attack is a rule engine
  with an in-memory default store and an injectable cache trait, not Rack
  middleware; AASM persistence is a trait; http_accept_language models Rack
  middleware over its own `Env`.
- **Data and bounds.** Marcel embeds static Apache-2.0 MIME data and bounded
  ZIP/XML scans. Redcarpet block nesting is capped at 32 levels and inline
  nesting at 64. Rinku's HTML-preserving functions still assume trusted HTML;
  use the plain-text helpers for untrusted text.
- **No committed property tests, benchmarks or consumer app.** The fuzz and
  custom generator runs used the temporary harness and are not repository
  tests. Some compatibility adapters (Rack URI/path errors, Pagy query/request
  error ordering and the `max_length` range guard) live only in that harness.
  No live web app uses the crate yet. No browser check applies because the
  crate renders no UI.
- **Candidates are unbuilt.** The 30 candidate gems have no code; the registry
  is a researched plan, not an implementation claim.

## Read next

- [Gem ports README](../gem-ports/README.md)
- [Architecture](../gem-ports/docs/ARCHITECTURE.md)
- [Operations](../gem-ports/docs/OPERATIONS.md)
- [Testing](../gem-ports/docs/TESTING.md)
- [Ruby gem candidate registry](../docs/port-specs/ruby-gem-candidates.md)
- [App and contribution map](../APPS.md)
