//! Cart, order totals, promotions, guest adoption and the payment seam.

use iron::prelude::*;

use crate::models::{
    format_money, generate_order_number, generate_session_token, generate_transaction_id,
    parse_time, tax_for, Adjustment, LineItem, Order, OrderState, Product, Promotion, Shipment,
    User, Variant,
};

/// Payment seam. The port ships one fake gateway that always authorises; a
/// real processor is a later implementation of this trait.
pub trait PaymentGateway {
    fn authorize(&self, amount_cents: i64, card_number: &str) -> Result<String>;
}

pub struct FakeGateway;

impl PaymentGateway for FakeGateway {
    fn authorize(&self, amount_cents: i64, card_number: &str) -> Result<String> {
        if amount_cents < 0 {
            return Err(Error::unprocessable("Payment amount cannot be negative."));
        }
        let digits: String = card_number
            .chars()
            .filter(|ch| !ch.is_whitespace() && *ch != '-')
            .collect();
        if digits.len() < 12 || !digits.chars().all(|ch| ch.is_ascii_digit()) {
            return Err(Error::unprocessable(
                "Enter a card number of at least 12 digits.",
            ));
        }
        Ok(generate_transaction_id())
    }
}

pub fn card_last4(card_number: &str) -> String {
    let digits: String = card_number
        .chars()
        .filter(|ch| ch.is_ascii_digit())
        .collect();
    if digits.len() >= 4 {
        digits[digits.len() - 4..].to_string()
    } else {
        "0000".into()
    }
}

pub fn new_session_token() -> String {
    generate_session_token()
}

pub async fn allocate_order_number(db: &Database) -> Result<String> {
    for _ in 0..20 {
        let candidate = generate_order_number();
        let taken = Order::query(db)
            .where_eq("number", candidate.clone())
            .count()
            .await?
            > 0;
        if !taken {
            return Ok(candidate);
        }
    }
    Err(Error::internal("could not allocate an order number"))
}

/// Any open order (cart through confirm) for checkout. Unlike the cart query,
/// this keeps finding the order after checkout advances past the cart step.
pub async fn current_open_order(
    db: &Database,
    user: Option<&User>,
    session_token: Option<&str>,
) -> Result<Option<Order>> {
    let mut candidates: Vec<Order> = if let Some(user) = user {
        Order::query(db)
            .where_eq("user_id", user.id.unwrap_or_default())
            .order_desc("id")
            .all()
            .await?
    } else {
        let Some(token) = session_token.filter(|token| !token.is_empty()) else {
            return Ok(None);
        };
        Order::query(db)
            .where_eq("session_token", token.to_string())
            .order_desc("id")
            .all()
            .await?
    };
    candidates.retain(|row| {
        !matches!(
            row.order_state(),
            OrderState::Complete | OrderState::Canceled
        )
    });
    // A cart that has moved into checkout takes priority over a separate open
    // cart, for example when a guest mid-checkout order is attached to an
    // account that already had a cart.
    if let Some(index) = candidates
        .iter()
        .position(|row| row.order_state() != OrderState::Cart)
    {
        return Ok(Some(candidates.remove(index)));
    }
    Ok(candidates.into_iter().next())
}

/// The current open cart for a signed-in user or a guest session token.
pub async fn current_cart(
    db: &Database,
    user: Option<&User>,
    session_token: Option<&str>,
) -> Result<Option<Order>> {
    if let Some(user) = user {
        let user_id = user.id.unwrap_or_default();
        return Order::query(db)
            .where_eq("user_id", user_id)
            .where_eq("state", "cart")
            .order_desc("id")
            .first()
            .await;
    }
    let Some(token) = session_token.filter(|token| !token.is_empty()) else {
        return Ok(None);
    };
    Order::query(db)
        .where_eq("session_token", token.to_string())
        .where_eq("state", "cart")
        .order_desc("id")
        .first()
        .await
}

/// Find the open cart or create one for the current user/guest.
pub async fn cart_or_create(
    db: &Database,
    user: Option<&User>,
    session_token: Option<&str>,
) -> Result<Order> {
    if let Some(order) = current_cart(db, user, session_token).await? {
        return Ok(order);
    }
    let now = iron::time::now_rfc3339();
    let number = allocate_order_number(db).await?;
    let order = Order {
        number,
        user_id: user.and_then(|row| row.id),
        email: user.map(|row| row.email.clone()).unwrap_or_default(),
        state: OrderState::Cart.as_str().into(),
        currency: "USD".into(),
        session_token: if user.is_some() {
            None
        } else {
            session_token.map(|token| token.to_string())
        },
        created_at: now.clone(),
        updated_at: now,
        ..Order::default()
    };
    let mut order = order;
    order.save(db).await?;
    Ok(order)
}

/// Attach a guest order to the account that just signed in or signed up. A
/// guest cart in `cart` state merges into an existing account cart; a guest
/// order already in checkout keeps its lines and step and becomes the open
/// order of the account.
pub async fn adopt_guest_cart(db: &Database, token: &str, user: &User) -> Result<()> {
    if token.is_empty() {
        return Ok(());
    }
    let guests: Vec<Order> = Order::query(db)
        .where_eq("session_token", token.to_string())
        .order_desc("id")
        .all()
        .await?;
    let Some(mut guest) = guests.into_iter().find(|row| {
        row.user_id.is_none()
            && !matches!(
                row.order_state(),
                OrderState::Complete | OrderState::Canceled
            )
    }) else {
        return Ok(());
    };
    let user_id = user.id.unwrap_or_default();
    let guest_state = guest.order_state();
    if guest_state != OrderState::Cart {
        guest.user_id = Some(user_id);
        guest.email = user.email.clone();
        guest.session_token = None;
        guest.updated_at = iron::time::now_rfc3339();
        guest.save(db).await?;
        recalculate_order(db, guest.id.unwrap_or_default()).await?;
        return Ok(());
    }
    let existing = Order::query(db)
        .where_eq("user_id", user_id)
        .where_eq("state", "cart")
        .order_desc("id")
        .first()
        .await?;
    match existing {
        Some(mut cart) if cart.id != guest.id => {
            let cart_id = cart.id.unwrap_or_default();
            let guest_id = guest.id.unwrap_or_default();
            let guest_lines: Vec<LineItem> = LineItem::query(db)
                .where_eq("order_id", guest_id)
                .all()
                .await?;
            for mut line in guest_lines {
                let existing_line = LineItem::query(db)
                    .where_eq("order_id", cart_id)
                    .where_eq("variant_id", line.variant_id)
                    .first()
                    .await?;
                if let Some(mut row) = existing_line {
                    row.quantity += line.quantity;
                    row.updated_at = iron::time::now_rfc3339();
                    row.save(db).await?;
                    line.destroy(db).await?;
                } else {
                    let mut moved = line;
                    moved.order_id = cart_id;
                    moved.updated_at = iron::time::now_rfc3339();
                    moved.save(db).await?;
                }
            }
            Adjustment::query(db)
                .where_eq("order_id", guest_id)
                .delete_all()
                .await?;
            Shipment::query(db)
                .where_eq("order_id", guest_id)
                .delete_all()
                .await?;
            guest.destroy(db).await?;
            cart.email = user.email.clone();
            recalculate_order(db, cart_id).await?;
        }
        _ => {
            guest.user_id = Some(user_id);
            guest.email = user.email.clone();
            guest.session_token = None;
            guest.updated_at = iron::time::now_rfc3339();
            guest.save(db).await?;
            recalculate_order(db, guest.id.unwrap_or_default()).await?;
        }
    }
    Ok(())
}

/// Recompute item, promo, shipping, tax and grand totals from rows, then save
/// the order. Integer cents only; totals never go below zero.
pub async fn recalculate_order(db: &Database, order_id: i64) -> Result<Order> {
    let mut order = Order::find(db, order_id).await?;
    let lines: Vec<LineItem> = LineItem::query(db)
        .where_eq("order_id", order_id)
        .all()
        .await?;
    let item_total: i64 = lines
        .iter()
        .map(|line| line.price_cents.max(0) * line.quantity.max(0))
        .sum();
    let mut adjustments: Vec<Adjustment> = Adjustment::query(db)
        .where_eq("order_id", order_id)
        .all()
        .await?;
    let mut promo_total: i64 = 0;
    for adjustment in &mut adjustments {
        let amount = match Promotion::find(db, adjustment.promotion_id).await {
            Ok(promotion) => promotion.discount_for(item_total),
            Err(_) => adjustment.amount_cents,
        };
        if adjustment.amount_cents != amount {
            adjustment.amount_cents = amount;
            adjustment.save(db).await?;
        }
        promo_total += amount;
    }
    let promo_total = if item_total > 0 {
        promo_total.clamp(0, item_total)
    } else {
        0
    };
    let shipment = Shipment::query(db)
        .where_eq("order_id", order_id)
        .order_desc("id")
        .first()
        .await?;
    let ship_total = shipment.as_ref().map(|row| row.cost_cents).unwrap_or(0);
    let shipping_address = crate::models::Address::query(db)
        .where_eq("order_id", order_id)
        .where_eq("kind", "shipping")
        .first()
        .await?;
    let country = shipping_address
        .as_ref()
        .map(|address| address.country.as_str())
        .unwrap_or("");
    let discounted = (item_total - promo_total).max(0);
    let tax_total = tax_for(country, discounted);
    order.item_total_cents = item_total;
    order.promo_total_cents = promo_total;
    order.ship_total_cents = ship_total;
    order.tax_total_cents = tax_total;
    order.total_cents = (discounted + ship_total + tax_total).max(0);
    order.updated_at = iron::time::now_rfc3339();
    order.save(db).await?;
    Ok(order)
}

/// Find an active promotion by code (case-insensitive).
pub async fn find_promotion(db: &Database, code: &str) -> Result<Option<Promotion>> {
    let normalized = code.trim().to_uppercase();
    if normalized.is_empty() {
        return Ok(None);
    }
    Promotion::query(db)
        .where_eq("code", normalized)
        .first()
        .await
}

/// Validate and apply a promotion code to the cart. One promotion per order:
/// a second code is refused until the current one is removed.
pub async fn apply_promotion(db: &Database, order_id: i64, code: &str) -> Result<Order> {
    let order = recalculate_order(db, order_id).await?;
    let code = code.trim().to_uppercase();
    if code.is_empty() {
        return Err(Error::unprocessable("Enter a promotion code."));
    }
    if order.order_state() != OrderState::Cart {
        return Err(Error::unprocessable(
            "Promotions can only be changed while the order is in the cart.",
        ));
    }
    let existing = Adjustment::query(db)
        .where_eq("order_id", order_id)
        .first()
        .await?;
    if existing.is_some() {
        return Err(Error::unprocessable(
            "This order already has a promotion. Remove it before applying another.",
        ));
    }
    let Some(promotion) = find_promotion(db, &code).await? else {
        return Err(Error::unprocessable("That promotion code is not valid."));
    };
    let now = iron::time::now_rfc3339();
    promotion.check_usable(&now).map_err(Error::unprocessable)?;
    let discount = promotion.discount_for(order.item_total_cents);
    if discount <= 0 {
        return Err(Error::unprocessable(
            "This promotion does not reduce the current cart total.",
        ));
    }
    Adjustment {
        order_id,
        promotion_id: promotion.id.unwrap_or_default(),
        label: format!("Promotion {}", promotion.code),
        amount_cents: discount,
        ..Adjustment::default()
    }
    .save(db)
    .await?;
    recalculate_order(db, order_id).await
}

pub async fn remove_promotion(db: &Database, order_id: i64) -> Result<Order> {
    let order = Order::find(db, order_id).await?;
    if order.order_state() != OrderState::Cart {
        return Err(Error::unprocessable(
            "Promotions can only be changed while the order is in the cart.",
        ));
    }
    Adjustment::query(db)
        .where_eq("order_id", order_id)
        .delete_all()
        .await?;
    recalculate_order(db, order_id).await
}

/// Stock check shared by cart adds, quantity updates and checkout.
pub fn ensure_stock(variant: &Variant, wanted: i64) -> Result<()> {
    if wanted <= 0 {
        return Err(Error::unprocessable("Quantity must be at least 1."));
    }
    if variant.track_inventory && variant.stock_count < wanted {
        return Err(Error::unprocessable(format!(
            "Only {} left in stock for {}.",
            variant.stock_count.max(0),
            variant.sku
        )));
    }
    Ok(())
}

/// A view row for a product card, with the lowest active variant price.
pub async fn product_card(db: &Database, product: &Product) -> Result<serde_json::Value> {
    let variants: Vec<Variant> = Variant::query(db)
        .where_eq("product_id", product.id.unwrap_or_default())
        .order_asc("price_cents")
        .all()
        .await?;
    let first = variants.first();
    let price = first
        .map(|variant| format_money(variant.price_cents, &variant.currency))
        .unwrap_or_else(|| format_money(0, "USD"));
    let currency = first
        .map(|variant| variant.currency.clone())
        .unwrap_or_default();
    let in_stock = variants
        .iter()
        .any(|variant| !variant.track_inventory || variant.stock_count > 0);
    Ok(serde_json::json!({
        "id": product.id,
        "name": product.name,
        "slug": product.slug,
        "description": product.description,
        "status": product.status,
        "price_formatted": price,
        "currency": currency,
        "in_stock": in_stock,
        "path": format!("/products/{}", product.id.unwrap_or_default()),
        "variant_count": variants.len(),
    }))
}

pub fn safe_timestamp_or_none(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || parse_time(trimmed).is_none() {
        None
    } else {
        Some(trimmed.to_string())
    }
}
