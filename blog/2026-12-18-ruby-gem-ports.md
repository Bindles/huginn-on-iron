# Ruby gem ports: ten focused ports from forty candidates

**Date:** 2026-12-18  
**Status:** 10 focused ports · 48 tests · 40-gem registry  
**Code:** [`gem-ports/`](../gem-ports/)  
**Docs:** [README](../gem-ports/README.md) · [Architecture](../gem-ports/docs/ARCHITECTURE.md) · [Operations](../gem-ports/docs/OPERATIONS.md) · [Testing](../gem-ports/docs/TESTING.md)  
**Map entry:** [`APPS.md`](../APPS.md)

## What was built

The workspace map had three Ruby web apps: Huginn, Lobsters and Solidus. This
milestone adds a fourth track: Ruby gems. The new
[`docs/port-specs/ruby-gem-candidates.md`](../docs/port-specs/ruby-gem-candidates.md)
registry lists 40 gems that were not on the map. Each GitHub repository was
checked through the GitHub API on 2026-12-18 for its canonical path, licence
and area. The same 40 rows are in the
[app map](../APPS.md#ruby-gem-port-map).

Ten of those gems now have focused clean-room Rust ports in the new
`gem-ports/` crate (library name `gemports`). The crate has no dependencies,
no binary, no database and no network code.

## The ten ports

- **FriendlyId** (`friendly_id`): ASCII slug parameterization, common Latin
  transliteration, case-insensitive uniqueness and numeric suffixes.
- **Pagy** (`pagy`): validated page metadata, offsets, counters, next and
  previous pages, overflow errors and compact page series with gap slots.
- **AASM** (`aasm`): named events, multiple source states, guarded
  transitions, history entries and allowed-event queries.
- **Rack::Attack** (`rack_attack`): safelist, blocklist and per-IP fixed-window
  throttles with a caller-supplied clock and `retry_after_secs`.
- **Dentaku** (`dentaku`): arithmetic, comparisons, boolean logic, variables,
  unary operators and built-in math functions with typed errors.
- **http_accept_language**: `Accept-Language` parsing, quality sorting and
  exact, prefix, primary-language and wildcard matching.
- **Marcel** (`marcel`): MIME detection from magic bytes, filename extension,
  declared type and `application/octet-stream` fallback.
- **Diff::LCS** (`diff_lcs`): LCS length, element-level change scripts and
  unified diff hunks with context.
- **Redcarpet** (`redcarpet`): a safe Markdown subset with headings,
  paragraphs, fenced code, blockquotes, simple lists, emphasis, code spans,
  links and images. Raw HTML is escaped and unsafe URL schemes are rejected.
- **Rinku** (`rinku`): URL and email autolinking in trusted HTML, preserving
  existing tags and skipping anchors, code, pre, script, style, textarea, kbd
  and tt content, plus HTML-escaping `auto_link_plain` functions for
  untrusted plain text.

The registry marks the other 30 gems as candidates. They cover authentication,
authorization, background jobs, HTTP clients, HTML parsing, templates,
testing, static analysis, web frameworks, servers, search and database tools.
Brakeman is listed as a candidate only: its Brakeman Public Use License is
non-commercial. Sidekiq is LGPL-3.0.

## What the checks show

On 2026-12-18, with target folder `D:/huginn-target`:

- **48 tests pass** in `gem-ports/`: between four and six unit tests for each
  of the ten modules.
- `cargo fmt --check` passes.
- `cargo clippy --all-targets -- -D warnings` passes.
- The tests use only pure Rust inputs. They need no Ruby runtime, network
  access or fixture files.

## Limits and unproven items

- These are focused library ports, not full parity with the original gems.
  Each module's README section, architecture note and test guide list what is
  missing.
- There is no differential test against the Ruby gems, no fuzz or property
  testing and no performance benchmark.
- `redcarpet` has no tables, footnotes, setext headings, nested lists,
  reference links or autolinks. Its HTML output is always escaped, link URLs
  allow balanced parentheses, underscores respect word boundaries, and nested
  inline or blockquote content is capped at 32 levels.
- `rinku` has two contracts. The HTML-preserving `auto_link`, `auto_link_all`
  and `auto_link_email_addresses` functions copy existing tags verbatim,
  including script tags, and assume trusted HTML. Use `auto_link_plain` or
  `auto_link_plain_all` for untrusted plain text; those escape all HTML.
- `rack_attack` keeps throttle buckets in memory only; it is not Rack
  middleware and has no shared store.
- No web app consumes the crate yet. No browser check applies because the
  crate renders no UI.
- The 30 candidate gems have no code. The registry is a researched plan, not
  an implementation claim.

## Read next

- [Gem ports README](../gem-ports/README.md)
- [Architecture](../gem-ports/docs/ARCHITECTURE.md)
- [Operations](../gem-ports/docs/OPERATIONS.md)
- [Testing](../gem-ports/docs/TESTING.md)
- [Ruby gem candidate registry](../docs/port-specs/ruby-gem-candidates.md)
- [App and contribution map](../APPS.md)
