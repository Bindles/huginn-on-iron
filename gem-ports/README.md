# Ruby gem ports

Clean-room Rust ports of ten Ruby gems. Each module covers the useful public
behaviour of its gem without a Ruby runtime, copied Ruby source or third-party
Rust dependencies. The crate is a library with no binary, database or network
service, and it keeps `#![forbid(unsafe_code)]`.

**Status (2026-12-18):** 10 expanded ports. **233 unit tests pass**;
`cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` pass. A
differential suite run with `rust-anything` against the real Ruby gems matches
**422 of 422** curated cases across 40 module functions, plus **1195/1195** and
**1196/1196** built-in fuzz cases (seeds 1 and 2), **1131/1131** focused
generated cases and **733/743** custom Dentaku cases. The 10 Dentaku
differences are object-inspect, local-timezone and Rational-format differences
listed in [Testing](docs/TESTING.md). These results show broad tested
behaviour, not exhaustive parity. See [Testing](docs/TESTING.md) for the exact
commands and limits.

The wider list of 40 candidate gems with GitHub links, licences and port notes
is in [the candidate registry](../docs/port-specs/ruby-gem-candidates.md) and
the [app map](../APPS.md).

## Modules

| Gem | Upstream | Original licence | Rust module | Ported surface |
|---|---|---|---|---|
| FriendlyId | [norman/friendly_id](https://github.com/norman/friendly_id) | MIT | [`friendly_id`](src/friendly_id.rs) | Active Support-style transliteration and parameterization, candidate selection, reserved words, numeric conflicts, UUID and sequential suffixes, scoped slugs, history, localized slugs, in-memory store, finders and model configuration |
| Pagy | [ddnexus/pagy](https://github.com/ddnexus/pagy) | MIT | [`pagy`](src/pagy.rs) | Offset metadata and overflow modes, Countish and Countless counters, request/query parsing, URL templates and hashes, response headers, page series, keyset cursors, calendar units and render helpers |
| AASM | [aasm/aasm](https://github.com/aasm/aasm) | MIT | [`aasm`](src/aasm.rs) | States, events, multiple guarded transitions, targeted and payload events, ordered event/state/transition/global callbacks, error and ensure hooks, history, inspection, whiny/namespace/timestamp options and a persistence trait |
| Rack::Attack | [rack/rack-attack](https://github.com/rack/rack-attack) | MIT | [`rack_attack`](src/rack_attack.rs) | Safelists, blocklists, fixed-window throttles, tracks, Fail2Ban/Allow2Ban, matcher types, injectable cache stores, response/event hooks, detailed and legacy request models |
| Dentaku | [rubysolo/dentaku](https://github.com/rubysolo/dentaku) | MIT | [`dentaku`](src/dentaku.rs) | Numbers, strings, booleans, null, arrays, objects, dates and durations; arithmetic, comparison, logical and bitwise operators; CASE/IF, loops, collection and string functions; custom functions, calculator memory, cache, dependency analysis and bulk solving |
| http_accept_language | [iain/http_accept_language](https://github.com/iain/http_accept_language) | MIT (gemspec) | [`http_accept_language`](src/http_accept_language.rs) | Upstream `Parser`, quality ordering with Ruby tie order, exact/prefix/region matching, locale sanitizing, Rack-style `Env` middleware and AutoLocale helpers |
| Marcel | [rails/marcel](https://github.com/rails/marcel) | Apache-2.0 | [`marcel`](src/marcel.rs) | Embedded MIME database, extension/alias/parent tables, magic-byte rules, ZIP central-directory and XML-root refinement, declared-type validation, runtime registration and file/reader helpers |
| Diff::LCS | [halostatue/diff-lcs](https://github.com/halostatue/diff-lcs) | MIT / Artistic-1.0-Perl / GPL-2.0-or-later | [`diff_lcs`](src/diff_lcs.rs) | LCS, classic and context changes, hunks, `sdiff`, forward and reverse patching with auto-discovery, traversal callbacks and old/unified/context hunk rendering |
| Redcarpet | [vmg/redcarpet](https://github.com/vmg/redcarpet) | MIT | [`redcarpet`](src/redcarpet.rs) | Optioned Markdown engine: tables, fenced code, autolinks, strikethrough, underline, highlight, quotes, superscript, footnotes, setext headings, reference links, nested lists, renderer options, TOC renderer and StripDown renderer |
| Rinku | [vmg/rinku](https://github.com/vmg/rinku) | ISC | [`rinku`](src/rinku.rs) | URL/email modes, link attributes, custom and global skip tags, short domains, callback links, HTML-preserving autolinking and HTML-escaping plain-text helpers |

## Differential verification

During the port, the real gems were installed in a temporary folder outside the
repository and exposed through one Ruby oracle facade. The facade wraps 40
public calls across the ten gems. Each call returns `["ok", value]` or
`["err", exception_class]`, and small Rust adapters call the real `gemports`
modules with the same shape.

- Tool: `rust-anything` 6.1.0, with the Ruby bridge built against Ruby 4.0.
- Inputs: **422 curated cases** in a temporary JSONL file, covering normal,
  boundary and malformed inputs for all ten modules; plus generated `fuzz`
  runs and custom generators in the temporary harness.
- Comparison: exact value comparison. Results on 2026-12-18: curated
  **422/422**; built-in fuzz seed 1 **1195/1195**; seed 2 **1196/1196**;
  focused generator **1131/1131**; custom Dentaku generator **733/743**.
- Known Dentaku differences in those 10 cases: 6 Ruby `Duration::Value`
  `#<...:0x...>` inspect strings contain process-random object ids; 3 date
  outputs use the Windows Ruby local `-05:00` offset where the port emits UTC
  `Z`; 1 same-day date subtraction is Ruby `Rational` `0/1` where the port
  returns numeric `0`.
- The harness, installed gems and generated bridge live outside the repository
  in a temporary folder and are not committed. The crate stays
  dependency-free. A small amount of harness code outside the crate adapts
  Rack request path/URI errors, Pagy query/request error ordering and the
  Active Support `max_length` range guard; those helpers are not public
  `gemports` APIs.

The suite checks documented behaviour and curated and generated edge cases;
it is not an exhaustive proof of every public method, Ruby object/encoding path
or upstream test. See [Testing](docs/TESTING.md) for what remains unproven.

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

The expanded APIs are exported beside the original helpers. For example,
`pagy::Offset`, `pagy::OffsetOptions`, `aasm::Fsm`/`MachineBuilder`,
`rack_attack::Configuration`, `friendly_id::FriendlyIdStore` and
`redcarpet::Markdown` cover the broader surfaces.

## Checks

```sh
cd gem-ports
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

On 2026-12-18: 233 tests passed, formatting is clean and clippy reports no
warnings. The tests are pure Rust unit tests; no Ruby runtime is required.

## Scope and gaps

This is a broad pure-behaviour port, not an Active Record, Rack, Rails or Ruby
runtime replacement:

- `friendly_id` replaces database persistence with an in-memory
  `FriendlyIdStore` and value types. It has no ActiveRecord callbacks,
  migrations or SQL queries; callers persist the returned records and slugs.
- `pagy` covers the Pagy 43 pagination core (offset, countish, countless,
  keyset, calendar, URLs, headers and render helpers) but has no framework
  glue, JavaScript/CSS assets or database adapters.
- `aasm` models callbacks and persistence through Rust closures and a
  `Persistence` trait. It has no ORM callbacks or asynchronous runtime hooks.
- `rack_attack` is a rule engine with an in-memory `MemoryStore` and an
  injectable `CacheStore` trait, not Rack middleware. No Redis or Memcached
  client is bundled.
- `dentaku` supports the calculator language and Rust callbacks. It has no
  Ruby object bridge or arbitrary Ruby method dispatch inside formulas.
  Dates use UTC `Z` output where this machine's Ruby uses the local offset, and
  durations are typed values rather than Ruby `#<...:0x...>` inspect strings.
- `http_accept_language` models Rack-style middleware over its `Env` type and
  AutoLocale helpers; it has no Rails controller or cookie integration.
- `marcel` embeds static MIME tables and runtime rule registration. It has no
  Ruby `IO`/`Pathname` object bridge, and ZIP/XML refinement is bounded by
  documented scan limits.
- `diff_lcs` ports the diff, hunk, patch and callback model. It has no Ruby
  encoding/object identity bridge or HTML side-by-side renderer.
- `redcarpet` ports the optioned Markdown engine, TOC and StripDown renderers
  with common extension flags and renderer options. It does not expose
  Redcarpet's custom Ruby renderer callback class API or every obscure C
  extension. Block nesting is capped at 32 levels and inline nesting at 64.
- `rinku` ports the autolinking options, callbacks, global skip tags and
  plain-text helpers. It processes UTF-8 Rust strings and has no Ruby encoding
  bridge. The HTML-preserving functions still assume trusted HTML; use
  `auto_link_plain` or `auto_link_plain_all` for untrusted text.

See [Architecture](docs/ARCHITECTURE.md), [Operations](docs/OPERATIONS.md) and
[Testing](docs/TESTING.md) for the design, use and coverage details.

## Clean-room and licences

Every Rust implementation line is new. The original gems were used as public
behaviour references and for differential checks; no Ruby source is copied.
Static data tables follow the public upstream data (notably the Marcel
Apache-2.0 MIME database and the Active Support/MIT Latin transliteration
table). The original licences are listed in the table and in the
[candidate registry](../docs/port-specs/ruby-gem-candidates.md). The crate is
marked `publish = false` and stays inside this workspace.
