# Ruby gem ports

Focused clean-room Rust ports of ten Ruby gems. Each module keeps the core
behaviour that is useful to the iron apps without pulling in a Ruby runtime or
copying Ruby source. The crate is a library with no binary, database, network
service or third-party dependencies.

**Status:** 10 focused ports. 48 tests pass; `cargo fmt --check` and
`cargo clippy --all-targets -- -D warnings` pass. See [Testing](docs/TESTING.md).
These are Rust library ports in this Rust workspace; no Go code is included.

The wider list of 40 candidate gems with GitHub links, licences and port notes
is in [the candidate registry](../docs/port-specs/ruby-gem-candidates.md) and
the [app map](../APPS.md).

## Modules

| Gem | Upstream | Original licence | Rust module | Ported surface |
|---|---|---|---|---|
| FriendlyId | [norman/friendly_id](https://github.com/norman/friendly_id) | MIT | [`friendly_id`](src/friendly_id.rs) | ASCII slug parameterization with common Latin transliteration and unique numeric suffixes |
| Pagy | [ddnexus/pagy](https://github.com/ddnexus/pagy) | MIT | [`pagy`](src/pagy.rs) | Page metadata, offsets, counters, next/previous page and compact page series |
| AASM | [aasm/aasm](https://github.com/aasm/aasm) | MIT | [`aasm`](src/aasm.rs) | Events, multiple source states, guards, history and allowed-event queries |
| Rack::Attack | [rack/rack-attack](https://github.com/rack/rack-attack) | MIT | [`rack_attack`](src/rack_attack.rs) | Safelists, blocklists and per-IP throttle windows with a caller-supplied clock |
| Dentaku | [rubysolo/dentaku](https://github.com/rubysolo/dentaku) | MIT | [`dentaku`](src/dentaku.rs) | Arithmetic, comparisons, boolean logic, variables and built-in functions |
| http_accept_language | [iain/http_accept_language](https://github.com/iain/http_accept_language) | MIT | [`http_accept_language`](src/http_accept_language.rs) | `Accept-Language` parsing, quality ordering and best-match selection |
| Marcel | [rails/marcel](https://github.com/rails/marcel) | Apache-2.0 | [`marcel`](src/marcel.rs) | MIME detection from magic bytes, filename extension, declared type and fallback |
| Diff::LCS | [halostatue/diff-lcs](https://github.com/halostatue/diff-lcs) | MIT / Artistic-1.0-Perl / GPL-2.0-or-later | [`diff_lcs`](src/diff_lcs.rs) | LCS length, element diff and unified diff hunks |
| Redcarpet | [vmg/redcarpet](https://github.com/vmg/redcarpet) | MIT | [`redcarpet`](src/redcarpet.rs) | Safe Markdown subset: headings, paragraphs, fenced code, blockquotes, simple lists, emphasis, code spans, links and images |
| Rinku | [vmg/rinku](https://github.com/vmg/rinku) | ISC | [`rinku`](src/rinku.rs) | HTML-preserving URL/email autolinking for trusted HTML, plus HTML-escaping plain-text functions |

## Quick start

```sh
cd gem-ports
cargo test
```

Use the crate as a path dependency:

```toml
[dependencies]
gemports = { path = "../gem-ports" }
```

```rust
use gemports::friendly_id::unique_slug;
use gemports::pagy::Pagy;

let slug = unique_slug("Hello, World!", &["hello-world".to_string()]);
assert_eq!(slug, "hello-world-2");

let page = Pagy::new(25, 2, 10).unwrap();
assert_eq!((page.from(), page.to()), (11, 20));
```

## Checks

```sh
cd gem-ports
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

On 2026-12-18: 48 tests passed, formatting is clean and clippy reports no
warnings. The tests are pure Rust unit tests; no Ruby runtime is required.

## Scope and gaps

This is a focused set of library ports, not a claim of full parity with each
gem:

- `friendly_id` transliterates common Latin letters only. It has no database
  history table, reserved words, slug scopes or per-model finders.
- `pagy` does not read requests, render HTML, use `overflow: :last_page` or
  support countless/array modes.
- `aasm` has no callbacks, ActiveRecord persistence, event payloads or
  after-commit hooks.
- `rack_attack` is a policy checker, not Rack middleware. It uses an in-memory
  bucket per rule and IP, and the caller passes the current time.
- `dentaku` has no strings, dates, custom functions, array operations or
  case-insensitive variables.
- `http_accept_language` has no Rails integration; matching uses its own
  documented exact, prefix and primary-language rules.
- `marcel` has a curated table instead of the full freedesktop shared-mime-info
  database.
- `diff_lcs` has no patch application, HTML diff output or file-mode handling.
- `redcarpet` always escapes raw HTML. It has no tables, footnotes, setext
  headings, nested lists, autolinks or definition lists. Link URLs allow
  balanced parentheses, underscores respect word boundaries, and nested
  inline or blockquote content is capped at 32 levels.
- `rinku` has two contracts. The HTML-preserving `auto_link`, `auto_link_all`
  and `auto_link_email_addresses` functions copy existing tags verbatim,
  including script tags, and assume trusted HTML. For untrusted plain text,
  use `auto_link_plain` or `auto_link_plain_all`; they escape all HTML. Link
  schemes are `http`, `https`, `www.` and email addresses.

See [Architecture](docs/ARCHITECTURE.md), [Operations](docs/OPERATIONS.md) and
[Testing](docs/TESTING.md) for the design, use and coverage details.

## Clean-room and licences

Every Rust line in this crate is new. The original gems were read for public
behaviour, documented APIs and test ideas only; no Ruby source is copied. The
original licences are listed in the table and in the
[candidate registry](../docs/port-specs/ruby-gem-candidates.md). The crate is
marked `publish = false` and stays inside this workspace.
