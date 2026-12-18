# Architecture

`gemports` is one Rust library crate with ten independent modules. Each module
ports the public behaviour of one Ruby gem and owns its own types and errors.
Modules do not depend on each other, on `iron`, or on third-party crates. The
crate has `#![forbid(unsafe_code)]`.

## Layout

```text
gem-ports/
├── Cargo.toml
├── src/
│   ├── lib.rs                    exports the ten modules
│   ├── html.rs                   shared escaping helpers
│   ├── friendly_id.rs            slugging, scopes, history and in-memory store
│   ├── pagy.rs + pagy/           offset, counters, request, URL, keyset, calendar, render
│   ├── aasm.rs                   legacy state machine, Fsm builder and callbacks
│   ├── rack_attack.rs + rack_attack/  rules, matchers, cache, engine and evaluation
│   ├── dentaku.rs + dentaku/     lexer, parser, types, evaluator, functions
│   ├── http_accept_language.rs   parser, middleware Env and AutoLocale
│   ├── marcel.rs + marcel/       embedded MIME tables, rules, XML and ZIP refinement
│   ├── diff_lcs.rs + diff_lcs/   LCS, changes, hunks, patching and rendering
│   ├── redcarpet.rs + redcarpet/ optioned Markdown engine, TOC and StripDown
│   └── rinku.rs                  HTML-preserving and plain-text autolinking
└── docs/
    ├── ARCHITECTURE.md
    ├── OPERATIONS.md
    └── TESTING.md
```

## Design rules

- **Pure computation at the core.** Modules accept strings, slices, requests,
  options and a caller-supplied time and return values. No network, database,
  filesystem or clock is used except the explicit convenience helpers
  `marcel::mime_type_from_path` and `marcel::mime_type_from_reader`.
- **Errors are explicit.** Parsing, validation, guards, cache limits, patch
  conflicts and arithmetic return typed `Result` values or documented optional
  results. The classic helper APIs keep their earlier signatures for backward
  compatibility.
- **Deterministic ordering.** Diff ties prefer deletes before inserts; page
  slots are ordered; language quality ordering reproduces the Windows UCRT
  `qsort` tie order observed in the recorded Ruby 4.0 oracle (Ruby does not
  define tie order); Redcarpet and StripDown renderers end non-empty blocks
  with the same trailing newline as Redcarpet.
- **Safe output.** The classic `redcarpet::markdown` helper escapes raw HTML
  and blocks unsafe URL schemes. The optioned `Markdown` engine follows
  configured Redcarpet renderer options, blocks dangerous URL schemes, and uses
  `RenderOptions::default()` (escape HTML) unless `redcarpet_defaults()` or
  individual flags are chosen. Rinku's HTML-preserving functions assume
  trusted HTML; its plain-text helpers escape all literal HTML.
- **No unsafe code.** `lib.rs` has `#![forbid(unsafe_code)]`.
- **Explicit shared state.** `marcel` keeps a process-wide runtime rule
  registry behind `OnceLock<RwLock<...>>` with `reset_registry`; `rinku` keeps
  optional global skip tags in a thread-local cell. Other modules keep state
  in caller-owned values.

## Module data flow

### `friendly_id`

Active Support-style transliteration and parameterization handles Latin
accents and punctuation runs. Configuration selects modules, reserved words,
numeric conflicts, sequence separator, slug limit, scope, locale and conflict
mode. Candidate evaluation builds normalized slugs, filters reserved words and
checks conflicts case-insensitively. UUID or sequential suffixes resolve
exhaustion. `FriendlyIdStore` keeps records, slug history and scopes in memory
and exposes finders, conflict checks, localized columns and
`normalize_friendly_id`/`should_generate_new_friendly_id` helpers.

### `pagy`

The legacy `Pagy` type keeps strict counters and page slots. The expanded core
is `Offset` with `OffsetOptions`: validation, overflow modes, offset/from/to/
previous/next counters, compact series, Countish and Countless page parameters,
request and query parsing, URL templates and hashes, response headers with
Pagy's default header order, keyset cursor encoding/decoding and calendar
units. Render helpers format navigation, info and series output from the same
data. No framework or asset pipeline is included.

### `aasm`

`StateMachine<S>` is the small legacy runtime with rules, guards and history.
`Fsm<S, C>` built through `MachineBuilder` adds named states and events,
multiple transitions, guards and `unless` guards, targeted and payload events,
ordered callbacks for event, state, transition and global phases, error and
ensure handling, whiny mode, namespaces, timestamps, inspection helpers and a
`Persistence` trait. Persistence is an adapter supplied by the caller.

### `rack_attack`

`Configuration` stores safelists, blocklists, fixed-window throttles, tracks,
Fail2Ban/Allow2Ban rules and notification/event hooks. Requests are represented
by the legacy `Request` or full `DetailedRequest` (method, path, IP, query,
headers, params). Evaluation checks safelists first, then blocklists, then
throttles and tracks, using a caller-supplied time and a `CacheStore`. The
bundled `MemoryStore` tracks counters and expiry in memory; callers can supply
another store. Result data includes the decision, rule name, match type,
discriminator, throttle data and response details.

### `dentaku`

A hand-written lexer and recursive-descent parser build an AST with operator
precedence and validation. The evaluator supports numbers, strings, booleans,
null, arrays, objects, dates/durations, arithmetic, comparisons, boolean and
bitwise operators, CASE/IF, loops, collection/string/math functions and custom
Rust functions. `Calculator` adds memory, formulas, AST cache, strict and
lenient evaluation, dependency and identifier analysis, case-sensitive mode and
bulk solving. Errors distinguish parse, unknown/unbound variables, arity,
type/argument, division by zero and cyclic dependencies.

### `http_accept_language`

`Parser` mirrors the upstream all-or-nothing parser: it strips ASCII
whitespace, splits comma entries, validates locale shapes, normalizes region
case, parses qualities with Ruby `to_f` prefix rules, drops only an exact `*`
wildcard and orders by quality descending. Equal-quality groups follow the
recorded Windows UCRT `qsort` tie order. Matching supports exact intersection,
primary-language compatibility
and region-preferring selection with locale sanitization. `Env` and
`call_middleware` model the Rack hook; `set_locale` and `auto_locale` model the
AutoLocale concern.

### `marcel`

The full MIME database is embedded as static tables: extensions, type-extension
sets, aliases, parents, XML-root mappings and magic entries/rules. Detection
considers content magic first, including ZIP central-directory and XML-root
refinement, then declared type validation, then name/extension and a final
`application/octet-stream` fallback. Parent/child specificity resolves
competing types. Runtime calls can add, extend, canonicalize and remove rules
through the process-wide registry. File and reader helpers are thin wrappers
around byte detection.

### `diff_lcs`

`lcs` computes longest common subsequences. Classic `diff`/`Change` build a
minimal script; `sdiff` and `ContextChange` expose Ruby-style actions.
`diff_hunks` and `Hunk` split changed areas with context and render old,
unified or context format. Patching applies hunks forward or in reverse with
optional auto-discovery and returns conflicts explicitly. Traversal callbacks
allow event-driven sequence and balanced traversal.

### `redcarpet`

The classic `markdown` helper keeps the original safe subset. `Markdown` with
`Extensions` and `RenderOptions` parses blocks and inline content with
Redcarpet-compatible flags: tables, fenced code, autolinks, strikethrough,
underline, highlight, quote, superscript, footnotes, setext headings,
reference links, nested lists, lax spacing, space-after-headers and disabled
indented code. Renderer options cover escaping/filtering HTML, images, links,
styles, safe links, TOC data, hard wraps, prettify, XHTML and link attributes.
`toc_markdown` builds a nested table of contents and `strip_markdown` models
StripDown plain-text output. Block nesting is capped at 32 levels and inline
nesting at 64.

### `rinku`

The trusted-HTML entry points scan tags and text: valid tags are copied, skipped
tags suppress linking until their closing tag, and text outside skipped tags is
scanned for safe URL schemes, `www.` hosts and email addresses. Options select
URL, email or all modes, append raw link attributes, replace skip tags, allow
short domains and invoke callback links. `set_skip_tags` overrides defaults for
the current thread. The plain-text helpers escape all literal HTML and run the
same scanner for untrusted input.

## Verification boundary

A temporary Ruby oracle and `rust-anything` bridge outside this repository
compare 40 facade functions against the real gems. The 422 curated cases,
built-in fuzz seeds 1 and 2 (1195 and 1196 cases), the 1131 focused generated
cases and 733 of 743 custom Dentaku cases match exactly; see
[Testing](TESTING.md) for coverage and the 10 documented Dentaku
representation/timezone differences. Some harness-only adapters handle Rack
URI errors, Pagy query/request error ordering and the `max_length` range guard;
they are not part of the crate. The Rust code is new; static data tables follow
the public upstream data (Marcel's Apache-2.0 MIME database and Active
Support's MIT Latin transliteration table). No Ruby source is copied into the
crate.

## Clean-room boundary

The Ruby gems were used only as behaviour references and for public API names
and data. The Rust implementation, tests, errors and view models are original.
No Ruby source, test fixture or documentation text is copied into the crate.
