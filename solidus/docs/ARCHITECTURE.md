# Architecture

This document describes how Solidus on iron is built, how a cart becomes an
order, and which trade-offs this first core slice accepts.

## Goals and constraints

The slice covers Solidus's core storefront path:

1. Browse a seeded catalog, filter by taxon and search.
2. Add variants to a cart as a guest or a signed-in customer.
3. Change quantities, remove lines and apply one promotion code.
4. Check out through address, delivery, payment, confirm and complete.
5. Decrement stock, record payment and keep an order history.
6. Give admins product, variant, stock and open-order controls.

Framework pieces used directly: routes, migrations, ORM, sessions, CSRF, ERB
views, partials and helpers. App-level pieces:

- `src/auth.rs` — Argon2 hashing, session user, admin guard and error rescue.
- `src/models.rs` — sixteen models, `Money`, `OrderState`, validators.
- `src/services.rs` — cart lookup, guest adoption, totals, promotions and
  the `PaymentGateway` seam.
- `src/controllers/` — products, taxons, cart, checkout, orders, sessions,
  users and admin controllers.

`vendor/iron` is not modified.

## Components

| Component | File | Responsibility |
|---|---|---|
| Binary | `src/main.rs` | Build app, print routes, `migrate` mode or serve |
| App builder | `src/lib.rs` | Config, migrations, seed catalog |
| Routes | `src/routes.rs` | Explicit GET/POST routes and route test |
| Auth | `src/auth.rs` | Argon2id, current user, `require_admin`, error rescue |
| Models | `src/models.rs` | Models, integer-cent Money, state machine, validators |
| Migrations | `src/migrations.rs` | Sixteen tables and indexes |
| Services | `src/services.rs` | Cart, adoption, totals, promotions, gateway |
| Controllers | `src/controllers/` | Storefront and admin request handling |
| Views | `views/` | Layout, catalog, cart, checkout, orders and admin pages |
| Stylesheet | `public/app.css` | One responsive stylesheet |

## Boot sequence

```text
main
 ├─ build()                    Config::from_env("storefront")
 │   ├─ views  = solidus/views
 │   ├─ public = solidus/public
 │   └─ db     = solidus/db/development.json when unset
 ├─ print routes
 ├─ if arg "migrate": app.migrate(), print count, exit
 ├─ prepare()
 │   ├─ app.migrate()
 │   └─ seed_catalog()         only when products is empty
 └─ app.run_default()
```

`seed_catalog` creates the two taxons, two option types with values, three
products, six variants with option links, two shipping methods and the demo
promotion. Tests use `build_in_memory(Environment::Test)` and `prepare`.

## Request path

```text
request → router → controller action
  → auth::load_user / require_user / require_admin
  → permit + validate
  → service / model writes
  → recalculate order totals
  → assign JSON view-model
  → ERB template + layout
```

`auth::rescue` maps `unauthorized` to a redirect to `/sessions/new` with a
flash, `forbidden` to a 403 page and `not_found` to a 404 page. Every admin
action calls `auth::require_admin` directly, so a missing route guard cannot
expose an admin mutation.

## Accounts and cart adoption

- Sign-up permits email, first name, last name, password and confirmation.
  Email is lower-case and unique; password needs at least 8 characters and a
  match. Hashing uses Argon2id with an `OsRng` salt.
- The first account has `admin = true`; all later accounts are customers.
- Sign-in reads the guest `cart_token` from the session, calls
  `session.regenerate()`, stores `user_id`, then adopts the guest cart.
- `services::adopt_guest_cart` looks for any open guest order with that
  `session_token` (cart, address, delivery, payment or confirm). A guest cart
  in `cart` state merges into an existing account cart: lines move into it, a
  repeated variant's quantity increases, and the empty guest order and its
  adjustments/shipments are removed. With no account cart, or for a guest
  order already in checkout, the order gets `user_id`, the user's email and a
  null session token and keeps its lines and state. `current_open_order`
  prefers an in-checkout order over a separate open cart, so the adopted
  wizard continues at its current step.
- Sign-out destroys the session.

Guest cart tokens are random `guest-...` strings stored in the session; the
order row carries `session_token`. A signed-in user has `user_id` on the order
and no session token.

## Catalog

`ProductsController::index` pages public products 25 at a time. A product is
public when `status == "active"`, `available_on` is unset or not in the
future, and `discontinue_on` is unset or still in the future. An admin can
preview a non-public product from `/products/:id`; the public gets 404.

`ProductsController::show` loads variants by price, option values through
`variant_option_values` → `option_values` → `option_types`, taxon links and
the product card shape. Each variant row has label, options, formatted price,
`in_stock` and a stock note. When no option values are attached, the label is
`Default`.

`ProductsController::search` filters public products by lower-case substring
on name or description. Paging is in Rust after the load, so behaviour is the
same on JSON and SQL adapters.

`TaxonsController::show` loads the taxon, its product links, filters public
products and renders the same product-card grid with taxon navigation.

## Cart and totals

`services::current_cart` finds the open order in `state = cart` by `user_id`
for a signed-in user or by `session_token` for a guest. `cart_or_create` makes
one with a random `ORD-XXXXXXXX` number when absent.

Cart mutations:

- **Add:** validates variant and quantity, requires the product to be public,
  checks stock against existing quantity plus the new quantity, inserts or
  updates the line at the current variant price, sets the order currency and
  recalculates.
- **Update quantity:** requires an existing open cart, loads the line and
  rejects a line from another order with 404, requires a positive whole
  number, checks stock, updates price to the current variant price and
  recalculates.
- **Remove:** verifies ownership of the line, destroys it, clears adjustments
  and shipments when no lines remain, and recalculates.
- **Cart show:** if no `cart` order exists, falls back to the current open
  order so lines stay visible after checkout has started.

### Totals formula

`services::recalculate_order` reads rows and rewrites the order:

```text
item_total     = sum(price_cents * quantity) over lines
promo_total    = min(sum(adjustment.amount_cents), item_total)
discounted     = max(item_total - promo_total, 0)
ship_total     = latest shipment.cost_cents, or 0 before delivery
tax_total      = floor(discounted * flat_tax_bps(country) / 10_000)
total          = max(discounted + ship_total + tax_total, 0)
```

The flat country rate is US 800, CA 500, GB 2000, all others 0 basis points.
This replaces Solidus's zone/rate engine. Tax is applied to the discounted
item total once a shipping address exists.

All display strings are produced by `format_money` / `Money::format` from
integer cents. `Money` has no floating-point operations.

## Promotions

`services::apply_promotion`:

1. Recalculates the cart and requires `state = cart`.
2. Refuses if the order already has an adjustment (one code per order).
3. Finds the code upper-cased; validates `starts_at`, `expires_at` and
   `usage_limit` against now.
4. Computes a percent discount as `floor(item_total * value / 100)` (value
   clamped 0..=100) or a fixed discount clamped to item total.
5. Refuses a zero discount, writes an `adjustments` row and recalculates.

`remove_promotion` deletes adjustments only in cart state. Every
`recalculate_order` reads each adjustment's promotion row and recomputes its
amount from the current item total, saving the adjustment when it changes.
A percent discount therefore follows quantity and line changes in both
directions; a fixed discount keeps its value and is capped at the item total.
Removing and re-applying a code refreshes the same calculation.

`used_count` increments once inside `complete`. A promotion over its limit is
refused at complete as well as at apply, so an order cannot complete with an
exhausted code.

## Checkout state machine

`OrderState` is a Rust enum: `Cart`, `Address`, `Delivery`, `Payment`,
`Confirm`, `Complete`, `Canceled`. `can_advance_to` is an explicit table:

```text
Cart → Address → Delivery → Payment → Confirm → Complete
```

No state may skip a step. `Canceled` is terminal for checkout. `complete`
also allows `Payment → Complete` when an authorized payment row already
exists; that is the recovery path after a failure between payment and
completion.

Each step reloads the current open order for the viewer:

| Step | Guard | Work |
|---|---|---|
| `GET /checkout` | Open order with at least one line | Recalculates and renders the template for the current state |
| `POST /checkout/address` | `Cart → Address` | Permits address fields, validates required fields, two-letter upper-case country and e-mail; deletes old addresses, writes shipping and copied billing address, advances to `address`, recalculates |
| `POST /checkout/delivery` | `Address → Delivery` | Validates a shipping method id, replaces any shipment with a pending one at the method cost, advances to `delivery`, recalculates |
| `POST /checkout/payment` | `Delivery → Payment` | Validates card name/number, calls `FakeGateway::authorize` on the recalculated total, inserts an `authorized` payment row with transaction id and last four, advances to `payment` |
| `POST /checkout/confirm` | `Payment → Confirm` | Re-checks address, shipment and authorized payment, advances to `confirm` |
| `POST /checkout/complete` | `Confirm → Complete`, or `Payment → Complete` with an authorized payment | Re-checks lines, address, shipment, payment, stock and promotion usability; decrements tracked stock, increments promotion `used_count`, sets `complete`, `completed_at`, clears session token, stores `last_order_id`, removes the session cart token, redirects |

Every failed guard or precondition returns 422 and re-renders the template
for the current state (or the attempted step when state allows), preserving
the address form values and errors. A state `Complete` redirects to the order
path; `Canceled` redirects to `/orders` or `/cart`.

### Idempotency and recovery

- A second `POST /checkout/complete` finds no open order, looks up
  `last_order_id` in the session, sees `complete`, and redirects to the order
  confirmation without charging or decrementing again.
- The payment row is written in the payment step, before confirm and
  complete. If a precondition at complete fails (for example stock ran out),
  the order stays at its current state (`confirm`, or `payment` on the
  recovery path) with the authorized payment. After stock is replenished, a
  retry at `complete` sees the authorized payment, skips authorization (the
  payment route only runs from `delivery`), re-checks stock and completes.
- There is no transaction wrapping stock, promotion and order writes. The
  order writes are ordered so a failure leaves a recoverable state and the
  unique/precondition checks run before writes.

### Fake gateway

```rust
pub trait PaymentGateway {
    fn authorize(&self, amount_cents: i64, card_number: &str) -> Result<String>;
}
```

`FakeGateway` rejects negative amounts and card numbers under 12 digits, then
returns `fake-<random>`. A real gateway implements the same trait and returns
a transaction id or an error. The form never stores the full card number.

## Orders

- `/orders` requires sign-in and lists the user's non-cart orders newest
  first. Cart-state rows are hidden; orders in checkout are listed with their
  current state.
- `/orders/:id` allows the owner, an admin, the session that stored
  `last_order_id`, or a request with `?number=<order number>`.
- A guest who completes checkout is redirected to
  `/orders/:id?number=ORD-...`; the order view shows the same confirmation.
- `order_view_json` builds lines, variant labels, both addresses, shipment,
  payments, adjustments, promotion and formatted totals for checkout, order
  and admin pages.

## Admin

All admin actions call `require_admin`:

- **Products:** list, new/create (with first master variant price, SKU, stock
  and optional taxon), edit/update (including taxon replacement), delete.
  Delete refuses a product whose variants appear on any line item and
  otherwise clears option links, taxons and variants first.
- **Variants:** new/create, edit/update and destroy under a product. SKU
  uniqueness and price parsing are validated.
- **Stock:** list variants and update `stock_count`/`track_inventory`.
- **Orders:** list orders with totals and states, show full order detail, and
  cancel an open (non-complete) order. Complete orders cannot be canceled in
  this slice; there is no refund movement.

## Data model

Sixteen tables, one migration in `src/migrations.rs`:

| Table | Columns |
|---|---|
| `users` | `email`, `password_digest`, `first_name`, `last_name`, `admin`, timestamps; unique `email` |
| `products` | `name`, `slug`, `description`, `available_on`, `discontinue_on`, `status`, timestamps; unique `slug`, index `status` |
| `variants` | `product_id`, `sku`, `price_cents`, `currency`, `track_inventory`, `stock_count`, `is_master`, timestamps; unique `sku`, index `product_id` |
| `option_types` | `name`, `presentation`; unique `name` |
| `option_values` | `option_type_id`, `name`, `presentation`; unique pair |
| `variant_option_values` | `variant_id`, `option_value_id`; unique pair |
| `taxons` | `name`, `permalink`, `parent_id`, `position`; unique `permalink` |
| `product_taxons` | `product_id`, `taxon_id`; unique pair |
| `orders` | `number`, `user_id`, `email`, `state`, `item_total_cents`, `ship_total_cents`, `tax_total_cents`, `promo_total_cents`, `total_cents`, `currency`, `session_token`, `completed_at`, timestamps; unique `number`, index `session_token`, index `state` |
| `line_items` | `order_id`, `variant_id`, `quantity`, `price_cents`, timestamps; unique pair |
| `addresses` | `order_id`, `kind`, `first_name`, `last_name`, `address1`, `address2`, `city`, `zipcode`, `country`, `state`, `phone`; index `order_id` |
| `shipping_methods` | `name`, `code`, `cost_cents`, `estimated_days`; unique `code` |
| `shipments` | `order_id`, `shipping_method_id`, `state`, `cost_cents`; index `order_id` |
| `payments` | `order_id`, `state`, `amount_cents`, `transaction_id`, `last4`; index `order_id` |
| `promotions` | `code`, `kind`, `value`, `starts_at`, `expires_at`, `usage_limit`, `used_count`; unique `code` |
| `adjustments` | `order_id`, `promotion_id`, `label`, `amount_cents`; index `order_id` |

The SQLite migration test creates every table. JSON is the default adapter.

## Failure behaviour

| Failure | Result |
|---|---|
| Missing CSRF token or bad cookie | Framework rejects before the action |
| Normal user opens or posts to `/admin/*` | 403 page |
| Signed-out user opens `/orders` | Redirect to sign-in |
| User opens another user's order | 403 page |
| Guest opens an order without the number or session | 403 page |
| Unknown/archived/draft/future product for the public | 404 page |
| Add invalid variant, non-public product or too high quantity | Flash alert and redirect |
| Add/update quantity ≤ 0 or over stock | Flash alert or 422 in checkout |
| Promotion blank, unknown, expired, not started, over limit, second code | Error/flash; cart unchanged |
| Cart line from another cart | 404 |
| Checkout step out of order or missing precondition | 422 re-render with errors |
| Invalid address, missing shipping method, card under 12 digits | 422 re-render with errors |
| Stock becomes insufficient at complete | 422; order stays at `confirm` (or `payment`) with authorized payment; retry works after restock |
| Second complete POST | Redirect to the same order; no second decrement or charge |
| Invalid admin SKU/price/slug/date | 422 with field errors and form values |
| Delete product used on an order | Flash alert, product kept |

## Security model

- Argon2id password digests with random salts; no password is rendered.
- Sessions and CSRF come from iron; sign-in/up regenerate the session.
- Admin checks are in each admin action.
- Cart ownership and order ownership checks run in controllers, not only in
  views.
- External link values are not fetched by the app.
- The fake gateway is a placeholder; do not use real card numbers.
- No rate limits, lockout, password reset or e-mail verification.

## Known design trade-offs

| Trade-off | Result |
|---|---|
| No row locks | Stock and promotion counts are read-modify-write; concurrent checkouts can oversell or overuse a promotion |
| No multi-row transaction | Failure after one write can leave partial rows; payment-before-complete and state guards make the main path recoverable |
| Flat tax | One rate per country, no product tax classes |
| Fixed shipping | Two methods, cost copied into a shipment row; no weight or carrier matrix |
| Adjustments recomputed on every total pass | Percent discounts follow cart changes; fixed discounts stay fixed and cap at item total |
| Billing copies shipping | Simpler address form; both rows exist |
| USD on orders | `Money` formats several currencies, but checkout keeps the order in USD |
| Page slicing in Rust | Same behaviour across adapters; loads all public products |
| One admin screen for promotions absent | Seeded code and DB-created promotions are usable; admin UI is later work |
| No mail in this slice | Order stores email; no confirmation message is sent |
