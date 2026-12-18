# Solidus → iron

**Source:** [solidusio/solidus](https://github.com/solidusio/solidus) (BSD-3,
fork of Spree 2.x). **Method:** clean-room. **Second in build order** because it
is the only one of the three that needs money, order state and a multi-step
checkout — the three things a Rails developer will judge hardest.

**Status:** working core implemented in [`solidus/`](../../solidus) (package
`storefront`) with 17 tests (8 unit, 9 app). Catalog, cart, promotions,
checkout, orders and an admin skeleton work. Order confirmation e-mail,
separate billing entry, admin promotion management and option-value editing
for new variants are not built. See the [README](../../solidus/README.md),
[architecture](../../solidus/docs/ARCHITECTURE.md),
[operations](../../solidus/docs/OPERATIONS.md) and
[testing](../../solidus/docs/TESTING.md) notes.

## Parity target

Storefront catalog with taxons, product detail with variants and option types,
search, cart (guest in a server-side session, signed-in against a user), line
item quantity changes, single-code promotions (percentage or fixed amount),
a four-step checkout (address → delivery → payment → confirm), order
confirmation e-mail, order history, and a server-rendered admin for products,
variants, stock and order state.

**Not in parity, with reasons:**

| Out | Why |
|---|---|
| The promotion rule engine | Spree/Solidus model promotions as rules × actions × conditions; it is dozens of models and its own test suite. One code → one adjustment is the honest 90% |
| Tax calculation engine | No tax-rate tables per zone; a flat per-country rate column, stated as a simplification |
| Shipping rate calculator | Fixed rates per method; no weight/dimension matrix, no carrier APIs |
| Real payment gateways | `PaymentGateway` is a trait with one `FakeGateway` implementation that always authorises. A Stripe adapter is a later app-level addition |
| Returns, refunds, cancellations | A state transition to `canceled` exists; the money movement does not |
| Multi-store, multi-currency, i18n pricing | One store, one currency per order, stored with the order |
| Image variants / imaging | `iron-storage` has `Transformer`; no ImageMagick in this build, so one original per product |
| The React/Next admin and Storefront API | The port is server-rendered; JSON endpoints can be namespaced later |

## Data model

**Money is integer cents.** No adapter has a decimal column type, and floats
for money are the bug this port should not reproduce. The app has a
`Money(i64, Currency)` newtype with `format()`; the controller assigns formatted
strings because templates cannot call methods.

| Table | Columns | Indexes |
|---|---|---|
| `users` | `email`, `password_digest`, `first_name`, `last_name`, `admin`, timestamps | unique `email` |
| `products` | `name`, `slug`, `description` (text), `available_on`, `discontinue_on`, `status` (string), timestamps | unique `slug`, index `status` |
| `variants` | `product_id`, `sku`, `price_cents`, `currency`, `track_inventory`, `stock_count`, `is_master`, timestamps | unique `sku`, index `product_id` |
| `option_types` | `name`, `presentation` | unique `name` |
| `option_values` | `option_type_id`, `name`, `presentation` | unique (`option_type_id`, `name`) |
| `variant_option_values` | `variant_id`, `option_value_id` | unique pair |
| `taxons` | `name`, `permalink`, `parent_id`, `position` | unique `permalink` |
| `product_taxons` | `product_id`, `taxon_id` | unique pair |
| `orders` | `number`, `user_id` (nullable), `email`, `state`, `item_total_cents`, `ship_total_cents`, `tax_total_cents`, `promo_total_cents`, `total_cents`, `currency`, `session_token`, `completed_at`, timestamps | unique `number`, index `session_token`, index `state` |
| `line_items` | `order_id`, `variant_id`, `quantity`, `price_cents`, timestamps | unique (`order_id`, `variant_id`) |
| `addresses` | `order_id`, `kind` (`shipping`/`billing`), `first_name`, `last_name`, `address1`, `address2`, `city`, `zipcode`, `country`, `state`, `phone` | index `order_id` |
| `shipping_methods` | `name`, `code`, `cost_cents`, `estimated_days` | unique `code` |
| `shipments` | `order_id`, `shipping_method_id`, `state`, `cost_cents` | index `order_id` |
| `payments` | `order_id`, `state`, `amount_cents`, `transaction_id`, `last4` | index `order_id` |
| `promotions` | `code`, `kind` (`percent`/`amount`), `value`, `starts_at`, `expires_at`, `usage_limit`, `used_count` | unique `code` |
| `adjustments` | `order_id`, `promotion_id`, `label`, `amount_cents` | index `order_id` |

**Order state** is a Rust enum with explicit transitions, not an AASM string
column with macro-generated methods:

```rust
pub enum OrderState { Cart, Address, Delivery, Payment, Confirm, Complete, Canceled }

impl OrderState {
    pub fn can_advance_to(self, next: OrderState) -> bool { /* table-driven */ }
}
```

Every transition validates its preconditions in the controller (`Address`
requires a shipping address, `Delivery` requires a shipment, `Payment` requires
an authorised payment, `Complete` sets `completed_at` and decrements stock).
An invalid transition is a 422 that re-renders the step, never a silent skip.

**Guest cart.** The session holds `session_token`; the order row is created on
the first `add` and found by `tracked = Order::query(db).where_eq("session_token", token)`
on every later step. Signing in adopts the order by setting `user_id` and
clearing the token — the same "guest order adoption" Solidus does.

## Routes

```rust
pub fn draw(app: &mut Application) {
    app.routes().root::<ProductsController>("index");
    app.routes().resources_only::<ProductsController>("products", &["index", "show"]);
    app.routes().collection_route::<ProductsController>("products", "search", "search");
    app.routes().resources_only::<TaxonsController>("taxons", &["show"]);

    // Cart: one resource, member routes for the mutations the form posts.
    app.routes().resources_only::<CartController>("cart", &["show"]);
    app.routes().member_route::<CartController>("cart", "add", "add");
    app.routes().member_route::<CartController>("cart", "remove", "remove");
    app.routes().resources_only::<LineItemsController>("line_items", &["update", "destroy"]);
    app.routes().member_route::<CartController>("cart", "promo", "apply_promotion");
    app.routes().member_route::<CartController>("cart", "promo_remove", "remove_promotion");

    // Checkout is one controller with a member route per step.
    app.routes().resources_only::<CheckoutController>("checkout", &["show"]);
    app.routes().member_route::<CheckoutController>("checkout", "address", "address");
    app.routes().member_route::<CheckoutController>("checkout", "delivery", "delivery");
    app.routes().member_route::<CheckoutController>("checkout", "payment", "payment");
    app.routes().member_route::<CheckoutController>("checkout", "confirm", "confirm");
    app.routes().collection_route::<CheckoutController>("checkout", "complete", "complete");

    app.routes().resources_only::<OrdersController>("orders", &["index", "show"]);

    app.routes().namespace("admin", |admin| {
        admin.resources::<AdminProductsController>("products");
        admin.resources_only::<AdminVariantsController>("variants", &["create", "update", "destroy"]);
        admin.resources_only::<AdminOrdersController>("orders", &["index", "show", "update"]);
        admin.resources_only::<AdminStockController>("stock", &["index", "update"]);
    });
}
```

## The checkout wizard

`CheckoutController` is one controller whose step is derived from the action
name, not from a hidden field — a forged step field cannot skip a precondition.
Each step follows the same shape:

1. `current_order()` from the session; a missing or complete order redirects.
2. Guard: `if !order.state.can_advance_to(step) { flash.alert(...); redirect }`.
3. `permit` the step's form (`address[shipping][...]`, `order[shipping_method_id]`, …).
4. Validate into the step's own error view (422 + re-render), never a redirect.
5. Persist, advance `state`, redirect to the next step.

`complete` is POST: it re-checks every precondition, calls the gateway trait,
writes the payment row, sets `completed_at`, decrements stock for tracked
variants, sends the confirmation mail through `iron-mail` (`deliver_later` when
`iron-jobs` is configured, otherwise inline in tests), then clears the session
token and redirects to `orders/:id`. It is idempotent by order state: a second
POST on a complete order redirects to the order instead of charging twice.

**Transaction boundary.** iron's snapshot transaction copies the database, so
checkout does **not** wrap five writes in one transaction on the file adapter.
Instead each step is one row write. The payment row is written in the payment
step, before confirm and complete. A failed `complete` leaves the order in its
current state (`confirm`, or `payment` on the recovery path) with the
authorized payment row. Retrying `complete` skips the authorisation when an
authorized payment exists. This is stated in the app README as the port's one
deliberate consistency trade-off.

## Controllers and view-models

| Controller | View-model |
|---|---|
| `ProductsController#index` | `products` (with `price_formatted`, `thumbnail_url`, `taxon_names`), `taxons`, `page`/`next_page` |
| `ProductsController#show` | `product`, `variants` (each with `options` map and `price_formatted`), `option_types`, `in_stock` |
| `CartController#show` | `line_items` (`name`, `sku`, `quantity`, `unit_price_formatted`, `total_formatted`), `totals` (`item`, `ship`, `tax`, `promo`, `grand` all formatted), `promotion` |
| `CheckoutController#*` | step-specific: `addresses`, `shipping_methods` (formatted), `payment_methods`, `summary` |
| `OrdersController#show` | `order`, lines, totals, addresses, shipments, payments — all formatted |
| `Admin*` | tables of rows with formatted money and state badges |

The `Money::format` output goes through `assign`/`assign_json`; the
`number_to_currency` helper exists but takes the shape its own doc describes —
the spec does **not** rely on it for correctness, only as an optional
formatting path, because cents-to-string conversion is one line of Rust and a
helper whose semantics must be checked is a liability in a money path.

## Views

`layouts/store.html.erb`; `products/index`, `show`, `_product_card`,
`_variant_picker`; `cart/show`, `_line_item`, `_totals`; `checkout/address`,
`delivery`, `payment`, `confirm`, `_summary`; `orders/index`, `show`;
`admin/products/*`, `admin/variants/_form`, `admin/orders/index`, `show`;
`shared/_flash`, `_pager`; `mailer/order_confirmation.text` and `.html`.

## iron gaps and workarounds

| Gap | Workaround |
|---|---|
| No decimal type | integer cents + `Money` newtype in the app |
| No state machine | `OrderState` enum + transition table + per-step guards (this is the doctrine's "type system as the DSL" case — the port should make it look better than AASM, not equal) |
| No counter cache for stock | `stock_count` updated by `where_gt` guard + read-modify-write, single row, documented as not race-safe without a row lock |
| No nested-attribute forms for variants | `fields_for` + `Params::nested_rows` (exists, exercised by the blog's nested comment) |
| No payment gateway | `PaymentGateway` trait + `FakeGateway`; the trait is the seam |
| Product images | `iron-storage` `DiskService` + `attachments` (the blog's cover path, generalised) |
| Order confirmation mail | `iron-mail` mailer with text and html bodies; `deliver_later` in production, inline in tests |

## Phases

| Phase | Contents | Exit test |
|---|---|---|
| P0 | crate, `Config`, `Money`, migrations, seeds (3 products, 6 variants, 2 taxons) | `cargo check`; catalog renders from seeds |
| P1 | products index/show/search, taxon browse, variant picker | browse → filter by taxon → open product → pick a variant |
| P2 | cart: add/update/remove, totals, guest session cart, adoption on sign-in | add two variants, change quantity, see totals; sign in and keep the cart |
| P3 | promotions: code entry, percentage/amount adjustment, one-per-order | apply a valid code, see the discount; expired code → 422 |
| P4 | checkout: address → delivery → payment → confirm → complete, stock decrement | full checkout through `Application::call`, order row `complete`, stock reduced |
| P5 | order history, confirmation mail, admin CRUD + order state | admin edits a product, order mail captured by `TestTransport`, state change audited |

P0–P4 are implemented and covered by app tests. P5 is partial: order history,
admin product/variant/stock/order management and order cancel are implemented;
confirmation e-mail and a full audited order state history are not built. A
fresh install also seeds a demo promotion `WELCOME10` (10%, limit 100), which
the spec did not require.

Gate per phase: `fmt`, `clippy -D warnings`, `cargo test -p storefront`, and the
phase's end-to-end test through the real pipeline.

## Implementation notes

- **Crate:** `solidus/`, package and binary `storefront`. Commands:
  `cargo test --manifest-path solidus/Cargo.toml` (or `cargo test -p storefront`).
- **Routes:** the spec's `member_route` and `collection_route` helpers register
  GET only in iron, so cart, promotion, checkout and admin mutations use
  explicit `post` routes. Checkout step routes are
  `/checkout/address`, `/delivery`, `/payment`, `/confirm`, `/complete`.
- **Money:** integer cents, a `Money` type and `format_money`. Orders are
  stored and displayed in USD in this slice even though the formatter knows
  GBP, EUR and other codes.
- **Tax:** flat per-country basis points (US 8%, CA 5%, GB 20%, others 0%) on
  the discounted item total, applied once a shipping address exists.
- **Shipping:** two seeded fixed methods; the chosen cost is stored on a
  shipment row. No weight, zone or carrier matrix.
- **Payment:** `PaymentGateway` trait with `FakeGateway` authorizing card
  numbers of 12+ digits. It is a development placeholder, not a real
  processor.
- **Billing:** the billing address copies the shipping address; there is no
  separate billing form yet.
- **Guest adoption:** sign-in and sign-up adopt any open guest order. A guest
  cart merges into an existing account cart; a guest order already in checkout
  keeps its step and becomes the account's current checkout order.
- **Completion recovery:** the payment row is written in the payment step;
  complete can advance from `confirm` (normal) or from `payment` when an
  authorized payment exists. A failed complete leaves the order in its current
  state with its authorized payment and can be retried after the cause is
  fixed, without a second authorization.
- **Promotions:** percent or fixed code, date window, usage limit, one per
  order, capped at item total. Every total recalculation recomputes the
  adjustment from the promotion row and current lines, so percent discounts
  follow cart changes. `used_count` increments at complete. No admin promotion
  UI; promotions are seeded or created through the model.
- **Order history:** `/orders` lists the user's non-cart orders; open cart
  rows are hidden while in-checkout orders show with their current state.
- **Admin:** product CRUD with a first master variant, variant CRUD without
  option-value selection, stock updates, order list/show and cancel of open
  orders. Completed orders cannot be canceled; no refund row exists.
- **Not built from P5:** order confirmation e-mail via `iron-mail` and
  `TestTransport` (no mail is sent), full order state audit history, separate
  billing entry, admin promotion management, option values on newly created
  variants, refunds/returns.

## Verification status

On 2026-12-18, 17 tests pass (8 unit, 9 app). The app tests cover catalog,
search, taxon filter, 25-row paging with tied timestamps, draft hiding,
sign-up/in/out, guest cart with stock limits and removal, guest-cart adoption
and merge, promotion validation and application, full guest checkout with
stock decrement, payment row, promotion usage and idempotent complete,
out-of-step guards, stock-shortage recovery at complete, order ownership,
admin product/variant/stock/order flows with non-admin 403s, and 404s. SQLite
schema creation is unit-tested; the app tests use the in-memory adapter. The
pages were not viewed in a browser during this milestone.
