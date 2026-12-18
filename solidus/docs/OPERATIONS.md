# Operations

This guide covers install, configuration, daily shopping and admin use of the
Solidus core slice.

## Prerequisites

- Rust and Cargo, edition 2021.
- The iron submodule at `vendor/iron`, pinned to commit
  `f2644243e414bc86c9c1cccc822fa980d4de581d`:
  ```sh
  git submodule update --init --recursive
  ```
- No external service is needed. The app makes no outbound network or mail
  requests. Cargo downloads crate dependencies once.

## Build and run

From the workspace root:

```sh
cargo run --manifest-path solidus/Cargo.toml
```

Open <http://127.0.0.1:3000>. For a release build:

```sh
cargo build --release --manifest-path solidus/Cargo.toml
./solidus/target/release/storefront
```

On Windows the default binary path is
`solidus\target\debug\storefront.exe` or under `CARGO_TARGET_DIR`.

### Low disk space

```sh
export CARGO_TARGET_DIR=D:/huginn-target
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
```

The binary is then at `D:/huginn-target/debug/storefront.exe`.

### Stop and start on Windows

The running executable is locked. Stop it before a build, test or replace:

```sh
netstat -ano | grep 3000
taskkill //PID <pid> //F
```

Relative `IRON_DATABASE` paths depend on the current directory; run from the
workspace root or use absolute paths.

## First run

`storefront::prepare` applies migrations and seeds the catalog only when the
`products` table is empty:

1. Two taxons: Clothing, Accessories.
2. Option types and values: Size (S, M, L) and Color (Natural, Black).
3. Three products and six variants:
   - Classic Cotton Tee (`TEE-S` stock 10, `TEE-M` stock 8), $25.00 each.
   - Canvas Tote Bag (`TOTE-N` stock 12, `TOTE-B` stock 6), $18.00 each.
   - Everyday Hoodie (`HOOD-M` stock 7, `HOOD-L` stock 4), $48.00 each.
4. Two shipping methods: Standard $5.00 (3–5 days) and Express $12.00 (1–2
   days).
5. Demo promotion `WELCOME10`: 10% off, usage limit 100.

There is no seeded user. Open `/signup` and create the first account. It
becomes the admin automatically. Create that account yourself before exposing
the app to other people.

The `migrate` argument applies migrations and exits:

```sh
cargo run --manifest-path solidus/Cargo.toml -- migrate
```

Default files:

| Path | Contents |
|---|---|
| `solidus/db/development.json` | Database when no database variable is set |
| `solidus/db/development.sqlite3` | Database if you choose the SQLite URL |
| `solidus/storage/` | Configured storage root, unused by current features |
| `solidus/target/` | Cargo output with the default target folder |

Generated data folders are ignored by Git.

## Configuration

| Variable | Default | Notes |
|---|---|---|
| `PORT` | `3000` | HTTP port |
| `HOST` | framework default | Listen address |
| `IRON_DATABASE` | `solidus/db/development.json` | JSON path or `sqlite:<path>` |
| `IRON_ENV` | development | Framework environment |
| `CARGO_TARGET_DIR` | Cargo default | Build output |
| `RUST_LOG` | framework default | Framework logging, if used |

The package is named `storefront` (the folder is `solidus/`). Pick JSON or
SQLite before creating data; there is no automatic migration between them.

### SQLite

```sh
IRON_DATABASE=sqlite:solidus/db/development.sqlite3 \
  cargo run --manifest-path solidus/Cargo.toml
```

Schema creation and indexes are tested on SQLite. Run one app process: stock,
promotion usage and order completion are read-modify-write and are not locked
for multiple processes, and no multi-process checkout test exists.

### Another port

```sh
PORT=3005 cargo run --manifest-path solidus/Cargo.toml
```

Check startup output for the actual listen address.

## Daily use

### Shop as a guest

1. Open `/` or `/products`; use the taxon links or `/products/search?q=...`.
2. Open a product, choose a variant and quantity, and add it to the cart.
3. On `/cart`, change quantities, remove lines or enter `WELCOME10`.
4. Choose **Continue to checkout**.

The guest cart lives in an order row tied to a random session token. Keep
the same browser session so the cart is found.

### Create an account or sign in

Use `/signup` or `/sessions/new`. If you had a guest cart in the same session,
it is adopted: an existing account cart merges lines, increasing quantities
for repeated variants. The first account created on a fresh database is the
admin.

### Apply a promotion

The seeded code is `WELCOME10`. Codes are case-insensitive. Only one code is
allowed per order; remove the current code before trying another. Rejected
codes leave the cart unchanged and show an alert. An expired, not-yet-started
or used-up code is refused. Usage counts only when an order completes.

### Check out

The wizard has four data steps and a final place action:

1. **Address** — shipping fields and an e-mail for guests. Billing copies the
   shipping address. Country is a two-letter code: US, CA and GB get flat tax
   rates (8%, 5%, 20%); others are 0%. Invalid values return 422 with errors.
2. **Delivery** — choose Standard or Express. Shipping cost appears in
   totals.
3. **Payment** — enter a cardholder name and a test card number of at least
   12 digits (for example `4242424242424242`). Do **not** enter a real card.
   The fake gateway authorizes the order total and stores only the last four
   digits and a fake transaction id.
4. **Confirm** — review lines, addresses, shipment, payment, promotion and
   totals, then **Place order**.
5. **Complete** — the order state becomes complete, tracked stock decrements,
   the promotion use count increments once and the session cart token is
   cleared. You land on the order confirmation page.

For a guest, the confirmation URL includes `?number=ORD-...`. Bookmark that
link to view the order later without signing in.

If placing fails (for example stock ran out), the page returns 422 with the
reason. Payment is already authorized and the order stays at `confirm` (or
`payment` when recovering from that step). Replenish stock in admin and retry
**Place order**; the retry reuses the existing payment and does not authorize
again.

Submitting **Place order** twice does not charge or decrement stock twice;
the second request redirects to the already complete order.

### View orders

- Signed-in customers: **Orders** in the header opens `/orders` with their
  own orders.
- Order detail shows lines, addresses, shipment, payment, promotion and
  totals.
- A guest opens the order only with the matching `?number=` or from the
  session that completed it; otherwise 403.
- Another signed-in user's order returns 403.

### Admin

The first account sees **Admin** and **Orders admin** in the header.

- **Products** (`/admin/products`): list, create a product with a first
  master variant (SKU, price, stock, inventory tracking) and an optional
  taxon; edit product fields, dates and taxon; delete a product that has no
  order line items.
- **Variants**: from a product edit page, create, edit or delete variants.
  Create requires a product id and SKU; new variants do not get option values
  from the UI.
- **Stock** (`/admin/stock`): change `stock_count` and inventory tracking for
  any variant.
- **Orders** (`/admin/orders`): list orders with state and total, open detail,
  and cancel an open (not complete) order. Cancel changes state to canceled
  and nothing else; there is no refund record.

## Database operations

### Backup

Stop the app, then copy `solidus/db/development.json` (or the SQLite file and
its `-wal`/`-shm` files) to a backup folder. A live copy can be inconsistent.

### Restore

1. Stop the app.
2. Replace the database file with the backup.
3. Start the app and check the product list and an order.

### Reset

This deletes all accounts, products, carts, orders and payments:

```sh
rm solidus/db/development.json
cargo run --manifest-path solidus/Cargo.toml
```

For SQLite remove the `.sqlite3` file and sidecar files instead. On next
start migrations run and the catalog, shipping methods and `WELCOME10` are
seeded again. There is no seeded user: the next sign-up becomes admin.

## Deployment notes

This is a development storefront slice, not a payment-ready shop:

- Do not expose the fake payment form as a real checkout. Add a real
  `PaymentGateway` adapter and TLS first.
- Put the app behind a TLS reverse proxy and access control.
- Create the first account before opening access so a stranger does not become
  admin.
- Create real products and disable or change the demo promotion.
- Run one app process; multi-process writes are not locked or tested.
- Back up the database on a schedule.
- There is no confirmation e-mail in this slice; do not promise customers one.

`GET /sessions/new` is a simple liveness check. There is no health endpoint.

## Troubleshooting

| Symptom | Likely cause | Fix |
|---|---|---|
| `Address already in use` | Port busy | Stop the other process or set `PORT` |
| Added item but cart is empty in another browser | Guest cart is tied to the session cookie | Use the same browser session, or sign in |
| Sign-in mid-checkout | Open guest orders are adopted; a guest cart merges into an existing account cart, and a guest already in checkout keeps its step | Continue checkout after signing in |
| Promotion rejected | Unknown, expired, not started, over limit, or another code applied | Remove current code; check code and dates |
| Checkout returns 422 | Step out of order, missing field, bad country code, card under 12 digits, or out of stock | Read the error block and correct the step |
| Place order fails on stock | Stock fell after adding to cart | Update stock in admin and retry Place order |
| Can't delete product | Variants appear on an order line | Archive the product instead (status archived) or leave it |
| First account lacks Admin | Another account was created first | The first user row is admin; reset if data loss is acceptable |
| Build fails because `storefront.exe` is locked | Server running | Stop the server, then build |
| `clippy` fails in `vendor/iron` | Submodule wrong or edited | `git submodule update --init --recursive`; restore pin `f264424` |

## Logs

Startup prints the route table; HTTP/framework messages go to standard
output. Fatal config or migration errors stop startup with an error. 403/404/
422 responses are normal request results, not server errors.

## Manual smoke check

```sh
PORT=3005 D:/huginn-target/debug/storefront.exe
```

1. Open <http://127.0.0.1:3005/> and check the three seeded products.
2. As a guest, add a tee size S and a tote Natural; apply `WELCOME10`; check
   totals.
3. Check out: address `US`, Standard shipping, test card `4242424242424242`,
   confirm and place the order.
4. Confirm the order page shows Complete and stock for `TEE-S` dropped by the
   ordered quantity.
5. Sign up the first account (admin) and open `/admin/products` and
   `/admin/stock`.
6. Sign out, sign in as a customer, and check `/orders`.

Automated coverage is in [Testing](TESTING.md). A manual browser pass is
still needed to see layout and spacing; this slice was not viewed in a
browser when built.
