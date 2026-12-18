# Testing

The storefront core has 17 tests: 8 unit tests and 9 app tests through
`Application::call` with real views, sessions, CSRF tokens and an in-memory
database. Tests use no mocks, make no network requests and send no e-mail.

## Commands

From the workspace root:

```sh
cargo test --manifest-path solidus/Cargo.toml
cargo fmt --manifest-path solidus/Cargo.toml --check
cargo clippy --manifest-path solidus/Cargo.toml --all-targets -- -D warnings
```

`cargo test -p storefront` also works from inside `solidus/` because the
package is named `storefront`.

Low-disk target settings:

```sh
export CARGO_TARGET_DIR=D:/huginn-target
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
cargo test --manifest-path solidus/Cargo.toml
```

On Windows stop a running `storefront.exe` before building or testing.

Run one test or one file:

```sh
cargo test --manifest-path solidus/Cargo.toml promotions_apply_validate_replace_and_remove
cargo test --manifest-path solidus/Cargo.toml --test app
```

## Test counts

| Suite | Tests | Location |
|---|---:|---|
| Unit tests | 8 | `src/` modules |
| App tests | 9 | `tests/app.rs` |
| **Total** | **17** | |

Unit tests:

| Module | Test | What it proves |
|---|---|---|
| `models` | `money_formats_integer_cents_without_floats` | USD/GBP/EUR/other formatting, negatives, price parsing |
| `models` | `order_state_only_moves_forward_one_step` | Transition table and skip rejection |
| `models` | `promotion_checks_time_usage_and_discount` | Not-started, expired, usage limit, percent/fixed, caps |
| `models` | `slugs_and_tax_helpers_are_stable` | Slugify, slug validation, flat tax by country |
| `migrations` | `migrations_create_every_storefront_table` | All 16 tables exist |
| `migrations` | `the_schema_works_on_sqlite` | Schema creates on SQLite |
| `routes` | `mutations_use_post_and_storefront_paths_are_mounted` | Key GET/POST paths are mounted |
| `auth` | `hashes_verify_and_wrong_passwords_do_not` | Argon2 round trip and wrong-password rejection |

## What the app tests prove

`tests/app.rs` helper code starts a fresh in-memory app, runs `prepare` (the
seed catalog), gets a guest session and CSRF token from rendered pages, keeps
session cookies across requests and posts real URL-encoded forms. Sign-in and
sign-up regenerate sessions, so the helpers re-fetch a token after auth.

The nine tests cover:

### 1. `catalog_taxons_search_paging_and_visibility`

- The seeded catalog renders with three products, prices, stock notes and
  variant options.
- Taxon pages show the right products.
- Search matches names/descriptions, handles no matches and shows a clear
  link.
- The index pages by 25 with tied timestamps (27 active rows give two pages)
  and keeps page links.
- A draft product stays out of the index and search and its public detail
  page returns 404. The same visibility filter also checks archived status and
  availability dates; those two branches are unit logic, not separate app tests.

### 2. `signup_signin_signout_validation_and_public_mounts`

- Public pages return 200 with the layout.
- First sign-up becomes admin; later accounts do not.
- Duplicate email, blank names, short password and mismatched confirmation
  return 422 with field errors.
- Sign-in works with the right password and rejects a wrong one with 422.
- Sign-out clears the session; protected pages redirect to sign-in.
- Unknown products, taxons and pages return 404.

### 3. `guest_cart_stock_updates_remove_and_adoption`

- A guest adds variants, sees lines and totals, and the cart survives later
  requests in the same session.
- Adding beyond tracked stock is refused; quantity updates validate positive
  quantities and stock; removing the last line clears the cart.
- Adding another cart's line id or updating it returns 404.
- Signing in (or signing up) adopts the guest cart into the account; a
  second guest cart merges with an existing account cart, combining repeated
  variants.
- Sign-in and sign-up mid-checkout adopt an open guest order in its current
  step; `/checkout` continues at that step, and `/orders` hides the open cart
  but lists the in-checkout order.
- Totals recalculate after quantity changes.

### 4. `promotions_apply_validate_replace_and_remove`

- The seeded `WELCOME10` applies to a cart and reduces the total by 10%.
- Codes are case-insensitive; unknown/blank codes are rejected.
- A second code is refused while one is applied; removing lets a different
  code apply.
- Percent and fixed promotions are tested; fixed discount caps at item total.
- Future start, past expiry and exhausted usage limit are rejected, leaving
  the cart total unchanged.
- A percent discount follows line changes: adding a variant raises the
  discount and removing it lowers it; the stored adjustment row matches each
  recalculation. Fixed discounts stay fixed and cap at the item total.
- The discount totals update on the cart page and after removal.

### 5. `full_guest_checkout_complete_idempotent_and_limits`

- A guest cart with items and a promotion goes through address, delivery,
  payment, confirm and complete.
- Address validation (required fields, country code, email) and shipping
  method validation return 422 on bad input.
- Payment with a short card number is refused; a valid test card creates an
  authorized payment with last four digits and transaction id.
- Complete sets `state = complete`, `completed_at`, a payment row and
  decrements tracked stock by the ordered quantity.
- Promotion `used_count` increments once; the cart session token is cleared;
  the guest confirmation URL includes `?number=ORD-...`.
- A second complete POST redirects to the same order without a second charge
  or stock decrement.
- Order detail shows lines, addresses, shipment, payment, promotion and
  formatted totals.

### 6. `checkout_validation_recovery_and_guards`

- Missing address fields and a bad country return 422, create no address and
  keep the order in `cart`.
- Invalid shipping method returns 422, creates no shipment and stays at
  `address`; empty payment fields return 422, create no payment row and stay
  at `delivery`.
- Valid payment authorizes and advances to `payment`.
- From `payment`, complete uses the recovery path: it succeeds without a
  second authorization, creates no second payment row, decrements stock once
  and redirects to the confirmation; a second complete is idempotent.
- A canceled open order cannot complete: complete redirects to the session's
  last completed order and leaves the canceled order and stock unchanged.

### 7. `signed_in_order_history_and_admin_management`

- A signed-in customer checks out and sees the order in `/orders`; another
  customer gets 403 on that order.
- A non-admin gets 403 on admin product, variant, stock and order actions.
- Admin creates a product with a first master variant and taxon, edits it,
  validates duplicate slug/SKU and bad price, and creates/edits a variant.
- Stock update changes `stock_count` and inventory tracking.
- Admin orders list and detail render; canceling an open order sets
  `canceled`; a complete order cannot be canceled.
- Product delete is refused when a variant is on an order line and works for
  an unused product, clearing its variants and taxons.

### 8. `insufficient_stock_at_complete_keeps_order_and_payment_retry_succeeds`

- An order reaches `confirm` with an authorized payment.
- Stock is reduced behind the order's back (as admin) so the ordered quantity
  cannot be filled.
- Complete returns 422 naming stock, the order remains `confirm`, no stock is
  decremented and promotion use does not increment.
- After stock is restored, retry complete succeeds, decrements stock once,
  increments promotion use once and redirects to the confirmation.
- The authorized payment row is reused; no second payment row is created.
- The separate `Payment → Complete` recovery path with an authorized payment
  is covered in test 6 (`checkout_validation_recovery_and_guards`).

### 9. `seeded_fixtures_and_helpers_match_expectations`

- Seed counts: 2 taxons, 3 products, 6 variants, 2 option types and values,
  2 shipping methods, `WELCOME10` with limit 100.
- Helper formatting and fixture lookup sanity checks.

## What is not proven

- **Browser and CSS.** Tests inspect HTML and statuses through the router.
  JavaScript, layout, mobile widths, focus states and visual spacing were not
  viewed in a browser for this slice.
- **Live HTTP server.** No automated test starts the `storefront` binary.
- **SQLite app flows.** SQLite is tested for schema creation only. All 9 app
  tests use the in-memory JSON adapter.
- **Concurrent checkouts.** Stock decrement, promotion count and totals are
  read-modify-write without row locks. No race or load test exists.
- **Real payments.** `FakeGateway` only. No external gateway, webhook or 3-D
  Secure path exists or is tested.
- **E-mail.** No confirmation message is sent or asserted; `iron-mail` is not
  wired into this slice.
- **Large catalogs.** Catalog, search and taxon pages load public products
  and slice/paginate in Rust. Correctness is tested, scale is not.
- **Admin edge cases.** Option value assignment for new variants, promotion
  administration, full refunds/returns and multi-store are not built.
- **Multi-currency checkout.** Money unit tests format GBP/EUR/other codes,
  but orders are created and displayed in USD.
- **Session lifetime and cookie flags.** These are framework defaults and not
  tested here.

## Test design

- `build_in_memory(Environment::Test)` runs real migrations and views; only
  the database is in memory.
- `guest_start` reads the session cookie from the framework's session store
  and the CSRF token from the rendered sign-in form.
- `submit` posts URL-encoded forms with `authenticity_token`.
- Helpers look up seeded products/variants by slug/SKU to avoid hard-coded
  ids.
- Tests assert both HTTP status/location and database rows (orders, lines,
  payments, stock, promotions) so a redirect cannot hide a failed write.
- Tests that change stock or promotions create their own rows in the test
  database; they do not share state between tests.

## Manual check

After a build:

```sh
PORT=3005 D:/huginn-target/debug/storefront.exe
```

1. Open <http://127.0.0.1:3005/>.
2. Add Classic Cotton Tee (S) and Canvas Tote Bag (Natural) as a guest; apply
   `WELCOME10`; check totals.
3. Check out with address country `US`, Standard shipping, test card
   `4242424242424242`, confirm, place.
4. Check the confirmation shows Complete and stock dropped.
5. Sign up the first account and open `/admin/products`, `/admin/stock`,
   `/admin/orders`.
6. Sign out, create a customer account, place or view an order.

Do not use a manual pass as a substitute for the suite. Use it for layout
and real browser behaviour.

## Last verified

On 2026-12-18, with target folder `D:/huginn-target`:

- 17 tests passed: 8 unit and 9 app.
- `cargo fmt --check` passed.
- `cargo clippy --all-targets -- -D warnings` passed.
