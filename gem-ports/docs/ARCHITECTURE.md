# Architecture

`gemports` is one Rust library crate with ten independent modules. Each module
ports the useful public behaviour of one Ruby gem and owns its own state and
error type. Modules do not depend on each other, on `iron`, or on third-party
crates.

## Layout

```text
gem-ports/
├── Cargo.toml
├── src/
│   ├── lib.rs                 exports the ten modules
│   ├── friendly_id.rs         slugging and uniqueness
│   ├── pagy.rs                pagination metadata and series
│   ├── aasm.rs                guarded state machine
│   ├── rack_attack.rs         request policy and throttles
│   ├── dentaku.rs             formula parser and evaluator
│   ├── http_accept_language.rs  language header negotiation
│   ├── marcel.rs              MIME detection
│   ├── diff_lcs.rs            sequence and text diff
│   ├── redcarpet.rs           safe Markdown subset
│   └── rinku.rs               auto-linking in HTML text
└── docs/
    ├── ARCHITECTURE.md
    ├── OPERATIONS.md
    └── TESTING.md
```

## Design rules

- **No I/O at import or construction.** Modules accept strings, slices,
  requests or a caller-provided time and return values. There are no files,
  sockets, threads, environment reads or global mutable state.
- **Errors are explicit.** Parsing, validation, guards and arithmetic return
  `Result` values with typed error enums. Markdown inline and blockquote
  recursion is capped at 32 levels, and deep content falls back to escaped
  text.
- **Determinism.** Ordering is stable: quality ties in `http_accept_language`
  keep header order, diff tie-breaking prefers deletes before inserts, and
  page series slots are ordered.
- **Safe output.** `redcarpet` escapes raw HTML and rejects unsafe URL schemes.
  Shared `html` helpers escape text and attributes for both renderers. `rinku`
  escapes generated links; its HTML-preserving functions keep existing tags by
  design and assume trusted HTML, while its plain-text functions escape all
  HTML.
- **No unsafe code.** `lib.rs` has `#![forbid(unsafe_code)]`.

## Module data flow

### `friendly_id`

`parameterize` lowercases ASCII letters and digits, maps a table of common
Latin characters (`é` to `e`, `ß` to `ss`, `æ` to `ae`, and similar) and
turns each run of other characters into one dash. `unique_slug` calls
`parameterize`, uses `item` when the result is empty, and checks a case-
insensitive `taken` slice. Collisions get `-2`, `-3`, and so on.

Gaps: no non-Latin transliteration, no slug history table, no scopes or
reserved-word list.

### `pagy`

`Pagy::new(count, page, per_page)` validates `per_page >= 1`, treats page 0 as
page 1 and returns `PageOverflow` when the page is past `last_page`. It stores
only `count`, `page` and `per_page`; all counters are derived.

`series(radius)` always includes page 1 and the last page and inserts `Gap`
where interior page numbers are omitted. An empty result still has one page
slot (`Page(1)`) so templates do not need a separate empty case.

Gaps: no HTML renderer, request parsing, overflow modes or search-param
handling.

### `aasm`

A `StateMachine<S>` stores the current state, a list of rules and a history
vector. Each rule has an event name, a list of source states, a target state
and an optional guard closure `Fn(&S) -> bool`. `fire(event)` finds the first
matching rule, checks its guard, then updates state and history atomically from
the caller's view. A missing rule returns `InvalidTransition`; a false guard
returns `GuardFailed`; both leave state and history untouched. `allowed_events`
lists fireable events in rule order.

Gaps: no callbacks, persistence, payloads or async hooks.

### `rack_attack`

`Policy` holds safelist matchers, named blocklist rules and named throttle
rules. `check(&Request, now)` applies rules in this order:

1. A safelist match returns `Allow` and skips all other checks.
2. A blocklist match returns `Blocked { rule }`.
3. Matching throttles clean hits older than `period_secs` from a bucket keyed
   by `(rule name, request ip)`. If any bucket is already at its limit, the
   request returns `Throttled { rule, retry_after_secs }` and no bucket is
   changed. Otherwise each matching bucket records `now` and the request is
   allowed.

A zero period acts as one second. A zero limit throttles every matching
request. `retry_after_secs` is at least 1.

Gaps: no HTTP middleware, Redis/memcached backend, response body or headers.
Buckets are in memory and disappear when the `Policy` is dropped.

### `dentaku`

The evaluator has a hand-written tokenizer and recursive-descent parser.
Precedence from lowest to highest is `or`, `and`, `not`, comparisons (`=`,
`==`, `!=`, `<>`, `<`, `<=`, `>`, `>=`), `+`/`-`, `*`/`/`/`%`, unary `+`/`-`,
and right-associative `^`. Parentheses and function calls are supported.

`Value` is `Number(f64)` or `Bool(bool)`. Token numbers and every arithmetic
or function result must be finite. Overflow such as `1e308 * 10`, invalid
rounding such as `round(1, 400)`, and other non-finite results return
`TypeError`. Division and modulo by zero return `DivisionByZero`. Built-ins
are `abs`, `floor`, `ceil`, `sqrt`, `trunc`, `round` (one or two arguments),
`min`, `max`, `pow` and `if`. Numeric equality uses a `1e-9` tolerance.

Gaps: no strings, dates, arrays, custom functions, case-insensitive variables
or symbolic solving.

### `http_accept_language`

`parse(header)` splits on commas, validates tag characters, reads the `q`
parameter (default 1.0, clamped 0..1, invalid becomes 0.0) and sorts stably by
quality descending. `preferred_languages` drops zero-quality entries.

`best_match` walks preferences in order for positive quality entries. It tries
exact case-insensitive matching, then a dash prefix in either direction, then
the same primary language (`en-US` to `en-GB`), and `*` picks the first
available locale. `best_match_or` returns a default when there is no match.

Gaps: no Rails helper layer, cookie persistence or region-specific fallback
tables.

### `marcel`

`mime_type(filename, content, declared)` applies this precedence:

1. Non-empty content magic bytes from a built-in signature table.
2. Filename extension, case-insensitive, after stripping directory parts.
3. A valid declared type with parameters removed and lowercased.
4. `application/octet-stream`.

Magic detection covers PNG, JPEG, GIF, PDF, WebP, WAV, AVIF, HEIC, MP4, ZIP,
gzip, MP3, Ogg, WebAssembly, ICO and SVG text. Extension mapping covers common
web, image, archive, audio, video, document and source text types.

Gaps: no full shared-mime-info database, no glob matching or XML MIME files.

### `diff_lcs`

`lcs_length` uses a rolling one-dimensional dynamic-programming table.
`diff(old, new)` builds the full LCS table and backtracks to a minimal change
script; ties prefer deleting from the old sequence before inserting from the
new sequence. `Change<T>` records equal, delete and insert items with indexes.

`unified_diff(old, new, ctx)` splits texts into lines, builds operations with
old/new line numbers, groups changed areas with `ctx` context lines, merges
adjacent hunks and prints `@@ -old +new @@` headers with ` `, `-` and `+`
lines. It returns an empty string for equal texts.

Gaps: no patch parser or applier, HTML output, file modes or binary detection.

### `redcarpet`

`markdown` normalizes line endings and parses blocks in one pass:
fenced code blocks (backtick or tilde), ATX headings (levels 1 to 6),
horizontal rules, blockquotes (recursive), single-line unordered and ordered
lists, and paragraphs. A block construct ends a paragraph. Ordered lists with
a first number other than 1 emit `<ol start="N">`.

Inline parsing is a recursive scanner. It handles backslash escapes, code
spans, images, links, `**`/`__` strong text, `*`/`_` emphasis, HTML escaping
and soft line breaks. Link destinations allow balanced parentheses, so URLs
such as Wikipedia's `Rust_(programming_language)` stay intact. Single
underscore emphasis only closes at a non-word boundary, so `_foo_bar_` wraps
`foo_bar` and `snake_case_name` stays literal. Link and image URLs are trimmed
and must be `http`, `https`, `mailto`, a relative path or an in-page fragment;
other schemes drop the link and keep the label text. Raw HTML is escaped,
never passed through. Inline and blockquote recursion is capped at 32 levels.

Gaps: no tables, footnotes, setext headings, reference links, nested or
multi-line lists, autolinks, task lists or definition lists.

### `rinku`

The HTML-preserving entry points (`auto_link`, `auto_link_email_addresses`,
`auto_link_all`) call `process_html`, which scans text and tags. A valid tag
must start with an ASCII letter and is copied as-is. Opening tags in the skip
set (`a`, `code`, `pre`, `script`, `style`, `textarea`, `kbd`, `tt`) suppress
linking until their matching closing tag. Angle-bracket URLs such as
`<https://example.com>` become links. Text outside skipped tags goes through
`link_text`, which finds URL prefixes (`http://`, `https://`, `www.`) and
optionally email addresses at word boundaries.

URL detection stops at whitespace and HTML delimiters, trims sentence
punctuation and unmatched closing brackets, adds `http://` to `www.` links
and escapes the href and display text. Email detection requires a valid local
part, an `@`, a dotted domain and an alphabetic TLD of at least two letters.
Three entry points select URLs, emails, or both. These functions copy raw HTML
tags, including script tags, and assume the input is trusted.

The plain-text entry points (`auto_link_plain`, `auto_link_plain_all`) skip tag
parsing, escape all HTML text characters and run the same URL/email scanner.
Use them for untrusted user text; raw `<script>` input becomes escaped text
and URLs inside angle brackets are still linked.

Gaps: no scheme allowlist configuration, HTML sanitization for the
HTML-preserving mode, CSS/JS URL handling or Ruby/Rails integration.

## Clean-room boundary

The Ruby gems were used only as behaviour references and for public API names.
The Rust implementation, tests, errors and view models are original. No Ruby
source, test fixture or documentation text is copied into the crate.
