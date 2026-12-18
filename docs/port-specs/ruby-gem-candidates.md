# Ruby gem port candidates

This is the research registry for 40 Ruby gems that were not on the app map.
Each repository was checked through the GitHub API on 2026-12-18 for its
canonical path, licence and activity. The first ten are ported as focused
library modules in [`gem-ports/`](../../gem-ports/README.md); the remaining 30
are planned candidates.

The existing map already covers Huginn, Lobsters and Solidus. None of those
repositories are repeated here.

## Method

1. Pick Ruby gems with distinct, useful behaviour for web apps, command-line
   tools or libraries.
2. Resolve the canonical GitHub repository path and read repository metadata.
3. Read the licence file or gemspec when GitHub reports `NOASSERTION` or no
   licence, and record the source licence accurately.
4. Prefer permissive licences. Non-permissive candidates stay in the list with
   a clear licence warning and are not ported.
5. Mark the ten focused ports that were built and tested in `gem-ports/`.

## Candidates

| # | Gem | GitHub repository | Licence | Area | Status and port note |
|---:|---|---|---|---|---|
| 1 | FriendlyId | [norman/friendly_id](https://github.com/norman/friendly_id) | MIT | Slugs and permalinks | **Ported** in [`gem-ports/src/friendly_id.rs`](../../gem-ports/src/friendly_id.rs): parameterization and unique suffixes |
| 2 | Pagy | [ddnexus/pagy](https://github.com/ddnexus/pagy) | MIT | Pagination | **Ported** in [`gem-ports/src/pagy.rs`](../../gem-ports/src/pagy.rs): metadata, counters and page series |
| 3 | AASM | [aasm/aasm](https://github.com/aasm/aasm) | MIT | State machines | **Ported** in [`gem-ports/src/aasm.rs`](../../gem-ports/src/aasm.rs): events, guards and history |
| 4 | Rack::Attack | [rack/rack-attack](https://github.com/rack/rack-attack) | MIT | Request blocking and throttling | **Ported** in [`gem-ports/src/rack_attack.rs`](../../gem-ports/src/rack_attack.rs): safelist, blocklist and throttles |
| 5 | Dentaku | [rubysolo/dentaku](https://github.com/rubysolo/dentaku) | MIT | Formula parser and evaluator | **Ported** in [`gem-ports/src/dentaku.rs`](../../gem-ports/src/dentaku.rs): arithmetic, logic, built-ins and finite-result errors |
| 6 | http_accept_language | [iain/http_accept_language](https://github.com/iain/http_accept_language) | MIT (gemspec) | Locale negotiation | **Ported** in [`gem-ports/src/http_accept_language.rs`](../../gem-ports/src/http_accept_language.rs): parse and best match |
| 7 | Marcel | [rails/marcel](https://github.com/rails/marcel) | Apache-2.0 | MIME detection | **Ported** in [`gem-ports/src/marcel.rs`](../../gem-ports/src/marcel.rs): magic, extension and declared type |
| 8 | Diff::LCS | [halostatue/diff-lcs](https://github.com/halostatue/diff-lcs) | MIT / Artistic-1.0-Perl / GPL-2.0-or-later | Sequence and text diff | **Ported** in [`gem-ports/src/diff_lcs.rs`](../../gem-ports/src/diff_lcs.rs): LCS, element diff and unified hunks |
| 9 | Redcarpet | [vmg/redcarpet](https://github.com/vmg/redcarpet) | MIT | Markdown | **Ported** in [`gem-ports/src/redcarpet.rs`](../../gem-ports/src/redcarpet.rs): safe Markdown subset with balanced link URLs and nesting cap |
| 10 | Rinku | [vmg/rinku](https://github.com/vmg/rinku) | ISC | Autolinking | **Ported** in [`gem-ports/src/rinku.rs`](../../gem-ports/src/rinku.rs): HTML-preserving and plain-text URL/email autolinks |
| 11 | Devise | [heartcombo/devise](https://github.com/heartcombo/devise) | MIT | Authentication | Candidate: auth workflows over iron sessions |
| 12 | Pundit | [varvet/pundit](https://github.com/varvet/pundit) | MIT | Authorization | Candidate: policy objects for iron controllers |
| 13 | CanCanCan | [coorasse/cancancan](https://github.com/coorasse/cancancan) | MIT | Authorization | Candidate: ability rules; GitHub redirects the old CanCanCommunity path here |
| 14 | Sidekiq | [sidekiq/sidekiq](https://github.com/sidekiq/sidekiq) | LGPL-3.0 | Background jobs | Candidate: job queues; review LGPL terms before any port |
| 15 | Resque | [resque/resque](https://github.com/resque/resque) | MIT | Background jobs | Candidate: Redis-backed job queues |
| 16 | Faraday | [lostisland/faraday](https://github.com/lostisland/faraday) | MIT | HTTP client | Candidate: middleware-based HTTP client |
| 17 | HTTParty | [jnunemaker/httparty](https://github.com/jnunemaker/httparty) | MIT | HTTP client | Candidate: small HTTP client helpers |
| 18 | Nokogiri | [sparklemotion/nokogiri](https://github.com/sparklemotion/nokogiri) | MIT | HTML/XML parsing | Candidate: DOM and selector layer |
| 19 | Kramdown | [gettalong/kramdown](https://github.com/gettalong/kramdown) | MIT | Markdown | Candidate: Markdown superset converter |
| 20 | Rouge | [rouge-ruby/rouge](https://github.com/rouge-ruby/rouge) | MIT | Syntax highlighting | Candidate: highlighter and lexers |
| 21 | Liquid | [Shopify/liquid](https://github.com/Shopify/liquid) | MIT | Templates | Candidate: safe template language |
| 22 | Slim | [slim-template/slim](https://github.com/slim-template/slim) | MIT | Templates | Candidate: compact HTML template syntax |
| 23 | Haml | [haml/haml](https://github.com/haml/haml) | MIT | Templates | Candidate: indented HTML template syntax |
| 24 | Minitest | [minitest/minitest](https://github.com/minitest/minitest) | MIT (README) | Testing | Candidate: small test framework |
| 25 | FactoryBot | [thoughtbot/factory_bot](https://github.com/thoughtbot/factory_bot) | MIT | Test data | Candidate: fixtures and sequences |
| 26 | RuboCop | [rubocop/rubocop](https://github.com/rubocop/rubocop) | MIT | Static analysis | Candidate: linter and formatter rules |
| 27 | Brakeman | [presidentbeef/brakeman](https://github.com/presidentbeef/brakeman) | Custom: Brakeman Public Use License | Security scanning | Candidate only: non-commercial licence; do not copy code |
| 28 | Puma | [puma/puma](https://github.com/puma/puma) | BSD-3-Clause | App server | Candidate: concurrent HTTP server features |
| 29 | Sinatra | [sinatra/sinatra](https://github.com/sinatra/sinatra) | MIT | Web framework | Candidate: minimal route DSL |
| 30 | Rack | [rack/rack](https://github.com/rack/rack) | MIT | Web server interface | Candidate: request/response middleware conventions |
| 31 | Roda | [jeremyevans/roda](https://github.com/jeremyevans/roda) | MIT | Routing toolkit | Candidate: routing tree and plugins |
| 32 | Hanami | [hanami/hanami](https://github.com/hanami/hanami) | MIT | Web framework | Candidate: full app framework conventions |
| 33 | Grape | [ruby-grape/grape](https://github.com/ruby-grape/grape) | MIT | REST APIs | Candidate: API DSL and parameter validation |
| 34 | Thor | [rails/thor](https://github.com/rails/thor) | MIT | CLI toolkit | Candidate: command and option parsing |
| 35 | Jekyll | [jekyll/jekyll](https://github.com/jekyll/jekyll) | MIT | Static site generator | Candidate: page and collection pipeline |
| 36 | Kaminari | [kaminari/kaminari](https://github.com/kaminari/kaminari) | MIT | Pagination | Candidate: scope-based pagination and helpers |
| 37 | Ransack | [activerecord-hackery/ransack](https://github.com/activerecord-hackery/ransack) | MIT | Search and sorting | Candidate: query parameter search builder |
| 38 | PaperTrail | [paper-trail-gem/paper_trail](https://github.com/paper-trail-gem/paper_trail) | MIT | Audit history | Candidate: model version tracking |
| 39 | Sequel | [jeremyevans/sequel](https://github.com/jeremyevans/sequel) | MIT | Database toolkit | Candidate: query builder and migrations |
| 40 | Money | [RubyMoney/money](https://github.com/RubyMoney/money) | MIT | Money and currency | Candidate: currency arithmetic and exchange |

## Licence notes

- `http_accept_language` has no standalone licence file in the repository; its
  gemspec declares `MIT`.
- `minitest` declares the MIT licence in its `README.rdoc`.
- `rack` ships the MIT licence in `MIT-LICENSE`; GitHub's detector reports
  "Other".
- `diff-lcs` is disjunctive tri-licensed; the MIT option is used for this
  workspace's reference.
- `marcel` is Apache-2.0; `rinku` is ISC; `puma` is BSD-3-Clause; `sidekiq` is
  LGPL-3.0.
- `brakeman` uses a custom Brakeman Public Use License (free for
  non-commercial use). It is listed as a candidate only and is not part of
  `gem-ports`.
- `cancancan` moved from the old CanCanCommunity path; the current repository
  is `coorasse/cancancan`.

## Next candidates

The 30 remaining candidates are larger frameworks, servers, databases, test
tools or parsers. They need their own specifications before implementation.
The ten ports in `gem-ports/` were chosen because each has a small pure
behaviour core that can be tested without a Ruby runtime and without copying
source.
