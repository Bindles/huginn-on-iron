# Testing

The crate uses pure Rust unit tests. There is no Ruby runtime, network access,
database or fixture data file. Tests live beside each module in `#[cfg(test)]`
blocks.

## Commands

```sh
export CARGO_TARGET_DIR=D:/huginn-target
cd gem-ports
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Last run on 2026-12-18: **48 tests passed**, `cargo fmt --check` passed and
`cargo clippy --all-targets -- -D warnings` passed.

## Coverage map

| Module | Tests | What the tests check |
|---|---:|---|
| `friendly_id` | 4 | Lowercase ASCII slugs, Latin transliteration, punctuation runs, unmapped scripts, case-insensitive uniqueness, numeric suffixes and `item` fallback |
| `pagy` | 4 | First/middle/last/empty metadata, offsets and counters, overflow and zero `per_page`, page series gaps, wide radius |
| `aasm` | 4 | Ordered transitions, history entries, invalid events leave state unchanged, guarded transitions, allowed events for several states |
| `rack_attack` | 5 | Safelist precedence, blocklist matchers, throttle limit and retry-after, window expiry, per-IP/per-rule buckets, zero limit and zero period |
| `dentaku` | 5 | Precedence, parentheses, right-associative powers, unary signs, variables, comparisons, boolean operators, built-in functions, arity errors, parse/type/division errors, overflow and non-finite round errors |
| `http_accept_language` | 5 | Quality ordering, tie stability, whitespace and bad entries, zero-quality filtering, exact/prefix/primary/wildcard matching, default fallback |
| `marcel` | 5 | Magic precedence over filename and declared type, common magic signatures, case-insensitive extensions, declared type normalization and validation, fallback |
| `diff_lcs` | 5 | Classic LCS length, element diff with equal/delete/insert, replacements with context, pure insertions and deletions at edges, hunk splitting and merging |
| `redcarpet` | 5 | Paragraphs, emphasis with underscore word boundaries, code spans, headings, rules, blockquotes, deep nesting cap, ordered/unordered lists with start numbers, links/images with balanced URL parentheses, unsafe URL blocking, fenced code, raw HTML escaping |
| `rinku` | 6 | URL autolinking and punctuation trimming, balanced parentheses, `www.` hrefs, query escaping, preserved anchors/tags/skipped elements, email modes, idempotence, HTML-escaping plain-text mode and angle-bracket URLs |

## What is proven

- The public functions compile and pass their unit tests on this workspace
  toolchain.
- Formatting is clean and clippy reports no warnings with warnings denied.
- `cargo test` passes with no Ruby installation or network access.

## What is not proven

- **No differential test against the Ruby gems.** The ports are clean-room
  behaviour implementations; the tests assert the documented subset, not
  byte-for-byte parity with each gem's full API.
- **No property or fuzz tests.** Edge cases outside the listed tests, such as
  malformed input floods or very deep emphasis nesting, are not covered.
- **No performance claims.** No benchmarks were run.
- **No browser or integration check.** The crate has no UI; HTML strings are
  checked directly in unit tests. No live web app consumes the crate yet.
- **No external ecosystem test.** There is no Rack, Rails, ActiveRecord or
  host application integration.
