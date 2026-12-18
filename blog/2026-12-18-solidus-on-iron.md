# Solidus on iron: catalog, cart, promotions and checkout

**Date:** 2026-12-18  
**Status:** Working core · 17 tests · mail and admin gaps listed  
**Code:** [`solidus/`](../solidus/)  
**Docs:** [README](../solidus/README.md) · [Architecture](../solidus/docs/ARCHITECTURE.md) · [Operations](../solidus/docs/OPERATIONS.md) · [Testing](../solidus/docs/TESTING.md)  
**Map entry:** [`APPS.md`](../APPS.md)

## What was built

Solidus is a Rails storefront and commerce platform, a fork of Spree 2.x. It
was the second planned app on the workspace map. The new `solidus/` crate
(package and binary `storefront`) now has a working core: catalog, guest and
signed-in cart, single-code promotions, a guarded checkout wizard, orders and
an admin skeleton.

On a fresh database the app seeds two taxons (Clothing, Accessories), three
products with six variants total, option types and values, two shipping
methods (Standard $5.00 and Express $12.00) and a demo promotion `WELCOME10`
(10% off, limit 100). There is no seeded user: the first sign-up becomes the
admin.

The core includes:

- Products index with 25-row paging, title/description search, taxon pages and
  product detail with variants, option labels, prices and stock notes.
- Guest cart tied to a random session token; sign-in and sign-up adopt the
  guest cart and merge duplicate lines into an existing account cart.
- Quantity updates, line removal, stock limits, and formatted item, shipping,
  tax, promotion and grand totals from integer cents.
- Promotions: percent or fixed amount, starts/expires window, usage limit, one
  code per order, discount capped at item total, case-insensitive codes.
- Checkout wizard: address → delivery → payment → confirm → complete. Steps
  come from routes and order state, not hidden fields. Out-of-order posts
  return 422 and re-render.
- `PaymentGateway` trait with a `FakeGateway` placeholder that accepts card
  numbers of 12+ digits and stores only a fake transaction id and the last
  four digits.
- Idempotent complete: second POST redirects to the order without charging or
  decrementing stock again. Complete decrements tracked stock, increments
  promotion use once, sets `completed_at` and clears the cart token.
- Order history, owner/admin/guest confirmation views, and a guest link with
  the order number.
- Admin product CRUD (with a first master variant), variant CRUD, stock
  updates, order list/detail and cancel for open orders. Non-admins get 403.

## Money, tax and state

Money is integer cents everywhere, with a `Money` newtype and `format_money`.
No floats touch a total. Tax is a flat per-country rate on the discounted item
total (US 8%, CA 5%, GB 20%, others 0%). Two fixed shipping methods replace the
carrier calculator. Order state is a Rust enum with an explicit transition
table; there is no state-machine macro.

The payment row is written at the payment step. If completing later fails,
for example stock runs out at complete, an order at `confirm` stays at
`confirm` with its authorized payment. After restock, retrying complete reuses
that payment instead of authorizing twice. An order still at `payment` with
an authorized payment can also complete directly.

## What the checks show

On 2026-12-18, with target folder `D:/huginn-target`:

- **17 tests pass:** 8 unit and 9 app tests.
- `cargo fmt --check` passes.
- `cargo clippy --all-targets -- -D warnings` passes.
- Unit tests cover money formatting and price parsing, the order state table,
  promotion timing/usage/discount, slugs and flat tax, all 16 tables, SQLite
  schema creation, Argon2 and the route table.
- App tests drive the real router, controllers, ORM, sessions, CSRF and views
  through `Application::call` with an in-memory database.

The nine app tests cover catalog/taxon/search/paging with tied timestamps and
draft hiding; sign-up, sign-in, sign-out and validation; guest cart stock
limits, updates, removal, cart adoption and merge; promotion apply, reject,
replace and remove; full guest checkout with stock decrement, payment row,
promotion use, idempotent complete and access checks; checkout guards and
validation; signed-in order history and admin product/variant/stock/order
management with non-admin 403s; insufficient stock at complete keeping the
payment for a successful retry; and seed counts.

## Limits and unfinished work

This is a working core, not full parity yet:

- **No order confirmation e-mail.** `iron-mail` is not wired in; the order
  stores its email address and no message is sent.
- **Billing copies shipping.** Both address rows exist, but there is no
  separate billing form.
- **Admin gaps.** No promotion management UI (codes are seeded or created
  through the model), no option-value assignment when creating a variant, and
  order state change only cancels open orders. Completed orders cannot be
  canceled and there is no refund or return money movement.
- **Fixed tax and shipping.** No zone/rate engine, product tax classes,
  weight matrix or carrier API. Orders are stored and shown in USD even though
  the money formatter handles other currency codes.
- **Fake payments only.** No real processor or 3-D Secure.
- **Concurrency and persistence.** Stock, promotion use and totals use
  read-modify-write without row locks. SQLite schema creation is tested; all
  app tests use the in-memory adapter and there is no multi-process test.
- **Catalog scale.** Catalog, search and taxon pages load public products and
  slice them in Rust.
- **Unviewed UI.** Pages were checked through rendered HTML and the router,
  not viewed in a browser. Layout, spacing and mobile width need a manual
  pass.

## Read next

- [Solidus README](../solidus/README.md)
- [Architecture](../solidus/docs/ARCHITECTURE.md)
- [Operations](../solidus/docs/OPERATIONS.md)
- [Testing](../solidus/docs/TESTING.md)
- [Solidus specification](../docs/port-specs/solidus.md)
- [Lobsters on iron](lobsters-on-iron.html)
- [App and contribution map](../APPS.md)
