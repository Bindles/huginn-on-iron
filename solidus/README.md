# Solidus on iron

Solidus is a Rails storefront and commerce platform (a fork of Spree 2.x). This
crate is a clean-room port of its core storefront workflow to
[`iron`](https://github.com/Bindles/iron/tree/f2644243e414bc86c9c1cccc822fa980d4de581d),
with server-rendered pages.

**Status:** working core. 17 tests pass (8 unit, 9 app). Catalog, cart,
promotions, the five-step checkout wizard, orders and an admin skeleton work.
Order confirmation e-mail and a few admin polish items are not built yet; see
[Known limits](#known-limits) and the [specification](../docs/port-specs/solidus.md).

## Quick start

From the workspace root:

```sh
git submodule update --init --recursive
cargo run --manifest-path solidus/Cargo.toml
```

Open <http://127.0.0.1:3000>. There is no seeded user. The first account that
signs up becomes the store admin. The catalog is seeded on first start:

- 2 taxons: Clothing and Accessories.
- 3 products with 6 variants total:
  - Classic Cotton Tee — sizes S and M, $25.00, stock 10 and 8.
  - Canvas Tote Bag — colors Natural and Black, $18.00, stock 12 and 6.
  - Everyday Hoodie — sizes M and L, $48.00, stock 7 and 4.
- 2 shipping methods: Standard ($5.00, 3–5 days) and Express ($12.00, 1–2 days).
- 1 demo promotion: `WELCOME10`, 10% off, usage limit 100.

The default database is `solidus/db/development.json`. Use another port or a
SQLite file:

```sh
PORT=3005 cargo run --manifest-path solidus/Cargo.toml
IRON_DATABASE=sqlite:solidus/db/development.sqlite3 \
  cargo run --manifest-path solidus/Cargo.toml
```

## What it does

- **Accounts:** sign up, sign in and sign out with Argon2id password hashing,
  CSRF tokens and session regeneration. The first account is the admin.
- **Catalog:** product index with 25-row paging, title and description search,
  taxon browse and product detail with variants, option labels, prices and
  stock notes.
- **Guest and signed-in cart:** a guest cart is tied to a session token; the
  session cookie holds the token. Signing in or signing up adopts the guest
  cart and merges duplicate lines into an existing account cart.
- **Cart totals:** item, shipping, tax, promotion and grand totals in integer
  cents, formatted in Rust. Quantity updates and removals recalculate totals.
  Stock limits apply when a tracked variant is added or changed.
- **Promotions:** one code per order. Codes are case-insensitive; a code may
  be a percent or fixed amount, with an optional start/end time and usage
  limit. The discount is capped at the item total. A second code is refused
  until the current code is removed.
- **Checkout wizard:** Address → Delivery → Payment → Confirm → Complete.
  The step comes from the action route and the order state, not a hidden
  field. Invalid transitions return 422 and re-render the current step.
- **Payments:** a `PaymentGateway` trait with one `FakeGateway` that accepts
  any card number of at least 12 digits and returns a fake transaction id.
  A payment row stores the amount, state, transaction id and last four digits.
- **Completion:** idempotent by order state. When all preconditions hold it
  decrements tracked stock, increments promotion usage once, sets
  `completed_at`, clears the session cart token and redirects to the order.
- **Orders:** signed-in order history, owner/admin order pages, and a guest
  confirmation link with the order number in the query string.
- **Admin:** product list, create, edit and delete; variant create/edit/delete;
  stock update; order list/detail and cancel for open orders. All admin actions
  require an admin account.

## Routes

| Method | Path | Action |
|---|---|---|
| GET | `/` | Product index |
| GET | `/products`, `/products/search?q=...`, `/products/:id` | Catalog, search, detail |
| GET | `/taxons/:id` | Products in a taxon |
| GET | `/cart` | Cart page |
| POST | `/cart/add` | Add a variant (`variant_id`, `quantity`) |
| POST | `/cart/items/:id` | Update line quantity |
| POST | `/cart/items/:id/remove` | Remove line |
| POST | `/cart/promo`, `/cart/promo_remove` | Apply or remove a promotion |
| GET | `/checkout` | Current checkout step |
| POST | `/checkout/address` | Save shipping address (billing copies it) |
| POST | `/checkout/delivery` | Choose a shipping method |
| POST | `/checkout/payment` | Authorize a fake card payment |
| POST | `/checkout/confirm` | Review and lock the order for completion |
| POST | `/checkout/complete` | Place the order |
| GET | `/orders`, `/orders/:id` | Order history and order detail |
| GET/POST | `/signup` | Sign-up form and create |
| GET/POST | `/sessions/new`, `/sessions` | Sign-in form and create |
| POST | `/sessions/sign_out` | Sign out (`_method=delete`) |
| GET/POST | `/admin/products`, `/admin/products/new` | Admin product list and create |
| GET/POST | `/admin/products/:id`, `/admin/products/:id/edit` | Admin product detail, update, delete |
| GET/POST | `/admin/variants/new`, `/admin/variants/:id/edit`, `/admin/variants/:id` | Admin variant CRUD |
| GET, POST | `/admin/stock`, `/admin/stock/:id` | Stock list and update |
| GET/POST | `/admin/orders`, `/admin/orders/:id` | Admin orders and cancel (`_method=patch`) |

Mutations are explicit POST routes with CSRF tokens. HTML forms use the
`_method` override field for PATCH and DELETE.

## Configuration

| Variable | Default | Effect |
|---|---|---|
| `PORT` | `3000` | HTTP listen port |
| `HOST` | framework default | Bind address |
| `IRON_DATABASE` | `solidus/db/development.json` | JSON path or `sqlite:<path>` |
| `IRON_ENV` | development | Framework environment |
| `CARGO_TARGET_DIR` | Cargo default | Build output folder |

The crate package is `storefront` and the binary is `storefront`; the folder
is `solidus/`. `Config::from_env("storefront")` reads the framework variables,
then the app sets its views, public folder and default database path.

## Build and test

```sh
cargo fmt --manifest-path solidus/Cargo.toml --check
cargo clippy --manifest-path solidus/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path solidus/Cargo.toml
```

The suite has 17 tests: 8 unit tests and 9 app tests through
`Application::call` with real views, cookies and CSRF tokens. See
[Testing](docs/TESTING.md) for details.

Low-disk settings used for the checks:

```sh
export CARGO_TARGET_DIR=D:/huginn-target
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
```

## Documentation

- [Architecture](docs/ARCHITECTURE.md) — components, totals, state machine,
  data model and trade-offs.
- [Operations](docs/OPERATIONS.md) — run, configure, shop, back up and reset.
- [Testing](docs/TESTING.md) — coverage map and what is not proven.
- [Solidus specification](../docs/port-specs/solidus.md) — source behaviour
  and parity target.
- [Build log](../blog/solidus-on-iron.html) — the port story.
- [App map](../APPS.md) — every app and document in the workspace.

## Project layout

```text
solidus/
├── Cargo.toml
├── README.md
├── docs/                  architecture, operations, testing
├── public/app.css
├── src/
│   ├── main.rs            binary; migrate or serve
│   ├── lib.rs             build, migrations, catalog seed
│   ├── routes.rs          route table and route test
│   ├── auth.rs            Argon2, session user, admin guards
│   ├── models.rs          models, Money, OrderState, validators
│   ├── migrations.rs      sixteen tables and indexes
│   ├── services.rs        cart, totals, promotions, checkout helpers
│   └── controllers/       products, taxons, cart, checkout, orders,
│                          sessions, users, admin
├── views/                 layout, storefront, checkout and admin pages
└── tests/app.rs           end-to-end tests through Application::call
```

## Parity boundary

In parity:

- Guest and signed-in catalog browsing, taxon pages and search.
- Variant selection, price and stock display.
- Guest cart, line quantity updates and removal, cart adoption on sign-in.
- One-code promotions: percent or fixed amount, dates, usage limit.
- Address, delivery, payment, confirm and complete checkout steps.
- Fake payment authorization through a gateway trait.
- Order history, order detail and guest confirmation link.
- Admin product, variant, stock and order cancel actions.

Not in parity yet, with reasons:

| Out or partial | Why / status |
|---|---|
| Order confirmation e-mail | `iron-mail` is not wired into this slice. The order stores its e-mail address and a later hook can send from the complete action |
| Separate billing address form | Billing copies the shipping address. The `addresses` table already stores both kinds |
| Admin option type/value editor | Seed data has option types and values; new admin variants are created without option values. The tables exist |
| Admin promotion UI | Promotions are seeded or created through the model/DB. The promotion engine handles the rest |
| Full promotion rule engine | One code gives one adjustment. Solidus's rules × actions × conditions is its own subsystem |
| Tax and shipping engines | Flat per-country rate (US 8%, CA 5%, GB 20%, others 0%) and two fixed shipping methods. No zone, weight or carrier tables |
| Real payment gateways | `FakeGateway` only. `PaymentGateway` is the seam for a real adapter |
| Refunds, returns, money movement on cancel | Admin cancel marks an open order canceled; no refund row is written |
| Multi-store, multi-currency, i18n | One store; orders store and display USD. `Money` formats USD, GBP, EUR and other codes |
| Product images | No image upload or variant images |
| React/Next admin and Storefront API | Server-rendered only |

### Documented behaviour

- **Money:** all amounts are integer cents. `Money::format` and
  `format_money` format without floats.
- **Tax:** a flat basis-point rate is applied to the discounted item total
  once a shipping address exists. The seeded countries are examples; any
  other country is 0%.
- **Stock:** tracked variants are checked at add/update and again at complete.
  Stock is decremented only on complete. No row lock is used; concurrent
  checkouts can oversell in a race.
- **Promotion usage:** `usage_limit` is checked when the code is applied and
  again at complete; `used_count` increments on complete. A promotion whose
  limit is reached before another cart completes is refused at complete.
- **Payment recovery:** the payment row is written at the payment step. If
  completing later fails (for example stock ran out), an order at `confirm`
  stays at `confirm` with its authorized payment; after restock, retrying
  `complete` reuses the payment. An order still at `payment` can also complete
  when an authorized payment exists, so no second authorization is needed.
- **Cart adoption:** sign-in and sign-up adopt any open guest order, not only
  a `cart`-state cart. A guest cart merges into an existing account cart; a
  guest already in checkout moves to the account in its current step and
  becomes the current checkout order.
- **Promotion changes:** every cart recalculation reads the promotion row and
  updates the adjustment amount. Percent discounts follow item changes in
  both directions; fixed discounts keep their value and cap at item total.
- **Order history:** `/orders` lists non-cart orders only. An open cart is
  hidden; an order in checkout is listed with its current state.
- **Completion errors:** failed preconditions return 422 and render the
  current step with field errors; they do not reset the order.

## Security notes

- Passwords use Argon2id with an OS random salt and are never rendered.
- Session cookies and CSRF tokens come from iron; every mutation form has a
  token, and sign-in/sign-up regenerate the session.
- Admin actions call `auth::require_admin` in every action, not only in the
  view.
- Cart line updates and removals verify that the line belongs to the current
  cart. Order pages allow the owner, an admin, the session that placed the
  order, or a request carrying the order's random number.
- The fake gateway is not a real payment processor. Do not send real card
  data: the app only keeps the last four digits and a fake transaction id,
  and the form is a development placeholder.
- No rate limit, password reset, e-mail verification or account lockout.
- Link and image fields are not fetched by the server; there is no outbound
  request path.

## Known limits

- The default JSON database is single-process. SQLite schema creation is
  tested, but the app tests use the in-memory adapter and there is no
  multi-process test.
- Stock, promotion usage and totals use read-modify-write without row locks.
  This is safe for one process and documented as a race under multiple
  processes.
- Product catalog and search load public products and page in Rust. Fine for
  the seeded catalog and small stores, not indexed for scale.
- The promo `WELCOME10` is seeded only on a fresh catalog (when `products` is
  empty). Resetting products without resetting promotions can change what is
  seeded.
- No browser pass was run. The tests check HTML, status codes and database
  rows through `Application::call`, not pixels or JavaScript.
- Admin product create requires a first master variant; new variants do not
  get option values assigned through the UI.

## Source

Original Solidus: <https://github.com/solidusio/solidus> (BSD-3-Clause). This
is a clean-room Rust implementation. The framework is
[iron](https://github.com/Bindles/iron) (MIT).
