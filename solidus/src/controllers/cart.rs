//! Cart: view, add, update quantity, remove, promotion apply/remove.

use iron::prelude::*;
use serde_json::{json, Value};

use crate::controllers::orders::{line_rows, totals_json};
use crate::models::{format_money, Adjustment, LineItem, Order, Promotion, User, Variant};
use crate::{auth, services};

pub(crate) async fn viewer_and_token(ctx: &mut Context) -> Result<(Option<User>, Option<String>)> {
    let user = auth::load_user(ctx).await?;
    let token = ctx
        .session()
        .get("cart_token")
        .map(|value| value.to_string());
    Ok((user, token))
}

pub(crate) async fn assign_cart(
    ctx: &mut Context,
    cart: Option<&Order>,
    errors: Value,
) -> Result<()> {
    let db = ctx.db().clone();
    let (cart_json, promotion_json) = match cart {
        Some(order) => {
            let order_id = order.id.unwrap_or_default();
            let lines = line_rows(&db, order_id).await?;
            let adjustment: Option<Adjustment> = Adjustment::query(&db)
                .where_eq("order_id", order_id)
                .first()
                .await?;
            let promotion = match adjustment {
                Some(adjustment) => {
                    let code = Promotion::find(&db, adjustment.promotion_id)
                        .await
                        .map(|promo| promo.code)
                        .unwrap_or_default();
                    Some(json!({
                        "code": code,
                        "label": adjustment.label,
                        "amount_formatted": format_money(-adjustment.amount_cents, &order.currency),
                    }))
                }
                None => None,
            };
            let item_count: i64 = lines
                .iter()
                .filter_map(|line| line.get("quantity").and_then(|value| value.as_i64()))
                .sum();
            let value = json!({
                "id": order.id,
                "number": order.number,
                "state": order.state,
                "state_label": order.state_label(),
                "lines": lines,
                "empty": lines.is_empty(),
                "item_count": item_count,
                "totals": totals_json(order),
                "currency": order.currency,
            });
            (value, promotion)
        }
        None => {
            let totals = totals_json(&Order {
                currency: "USD".into(),
                ..Order::default()
            });
            (
                json!({
                    "lines": [],
                    "empty": true,
                    "item_count": 0,
                    "totals": totals,
                    "currency": "USD",
                }),
                None,
            )
        }
    };
    ctx.assign("cart", cart_json);
    ctx.assign("promotion", json!(promotion_json));
    ctx.assign("errors", errors);
    Ok(())
}

pub struct CartController {
    ctx: Context,
}

#[async_trait]
impl Controller for CartController {
    iron::controller_context!();

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        auth::rescue(&mut self.ctx, error.clone()).ok().flatten()
    }

    async fn action(&mut self, name: &str) -> Result<Response> {
        match name {
            "add" => self.add().await,
            "update_item" => self.update_item().await,
            "remove_item" => self.remove_item().await,
            "apply_promotion" => self.apply_promotion().await,
            "remove_promotion" => self.remove_promotion().await,
            other => Err(self.unimplemented(other)),
        }
    }

    async fn show(&mut self) -> Result<Response> {
        let (user, token) = viewer_and_token(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let mut cart = services::current_cart(&db, user.as_ref(), token.as_deref()).await?;
        if cart.is_none() {
            // Keep lines visible if the order has already moved into checkout.
            cart = services::current_open_order(&db, user.as_ref(), token.as_deref()).await?;
        }
        let cart = match cart {
            Some(order) => {
                Some(services::recalculate_order(&db, order.id.unwrap_or_default()).await?)
            }
            None => None,
        };
        assign_cart(&mut self.ctx, cart.as_ref(), json!({})).await?;
        self.ctx.render_template("cart/show")
    }
}

impl CartController {
    async fn add(&mut self) -> Result<Response> {
        let (user, mut token) = viewer_and_token(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let variant_id = match self.ctx.params.string("variant_id").trim().parse::<i64>() {
            Ok(id) if id > 0 => id,
            _ => {
                self.ctx
                    .flash_mut()
                    .alert("Choose a valid variant before adding to cart.");
                return Ok(self.ctx.redirect_to("/products"));
            }
        };
        let quantity = match self.ctx.params.string("quantity").trim() {
            "" => 1,
            raw => match raw.parse::<i64>() {
                Ok(value) if value > 0 => value,
                _ => {
                    self.ctx
                        .flash_mut()
                        .alert("Quantity must be a whole number of at least 1.");
                    return Ok(self.ctx.redirect_to("/cart"));
                }
            },
        };
        let variant = Variant::find(&db, variant_id).await;
        let Ok(variant) = variant else {
            self.ctx.flash_mut().alert("That variant is not available.");
            return Ok(self.ctx.redirect_to("/products"));
        };
        let Ok(product) = crate::models::Product::find(&db, variant.product_id).await else {
            self.ctx.flash_mut().alert("That product is not available.");
            return Ok(self.ctx.redirect_to("/products"));
        };
        let now = iron::time::now_rfc3339();
        if !product.is_public(&now) {
            self.ctx
                .flash_mut()
                .alert("That product is not available for sale.");
            return Ok(self.ctx.redirect_to("/products"));
        }
        if user.is_none() && token.is_none() {
            let fresh = services::new_session_token();
            self.ctx.session_mut().set("cart_token", fresh.clone());
            token = Some(fresh);
        }
        let cart = services::cart_or_create(&db, user.as_ref(), token.as_deref()).await?;
        let cart_id = cart.id.unwrap_or_default();
        let existing = LineItem::query(&db)
            .where_eq("order_id", cart_id)
            .where_eq("variant_id", variant_id)
            .first()
            .await?;
        let desired = existing.as_ref().map(|line| line.quantity).unwrap_or(0) + quantity;
        if let Err(error) = services::ensure_stock(&variant, desired) {
            self.ctx.flash_mut().alert(error.message());
            return Ok(self
                .ctx
                .redirect_to(format!("/products/{}", variant.product_id)));
        }
        match existing {
            Some(mut line) => {
                line.quantity = desired;
                line.price_cents = variant.price_cents;
                line.updated_at = now;
                line.save(&db).await?;
            }
            None => {
                LineItem {
                    order_id: cart_id,
                    variant_id,
                    quantity,
                    price_cents: variant.price_cents,
                    created_at: now.clone(),
                    updated_at: now,
                    ..LineItem::default()
                }
                .save(&db)
                .await?;
            }
        }
        let mut order = cart;
        order.currency = variant.currency.clone();
        order.updated_at = iron::time::now_rfc3339();
        order.save(&db).await?;
        services::recalculate_order(&db, cart_id).await?;
        self.ctx
            .flash_mut()
            .notice(format!("Added {} to your cart.", product.name));
        Ok(self.ctx.redirect_to("/cart"))
    }

    async fn update_item(&mut self) -> Result<Response> {
        let (user, token) = viewer_and_token(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let Some(cart) = services::current_cart(&db, user.as_ref(), token.as_deref()).await? else {
            self.ctx.flash_mut().alert("Your cart is empty.");
            return Ok(self.ctx.redirect_to("/cart"));
        };
        let cart_id = cart.id.unwrap_or_default();
        let id = self.ctx.id()?;
        let line = LineItem::find(&db, id).await?;
        if line.order_id != cart_id {
            return Err(Error::not_found("Cart line not found."));
        }
        let quantity = match self.ctx.params.string("quantity").trim().parse::<i64>() {
            Ok(value) if value > 0 => value,
            _ => {
                self.ctx
                    .flash_mut()
                    .alert("Quantity must be a whole number of at least 1.");
                return Ok(self.ctx.redirect_to("/cart"));
            }
        };
        let variant = Variant::find(&db, line.variant_id).await?;
        if let Err(error) = services::ensure_stock(&variant, quantity) {
            self.ctx.flash_mut().alert(error.message());
            return Ok(self.ctx.redirect_to("/cart"));
        }
        let mut line = line;
        line.quantity = quantity;
        line.price_cents = variant.price_cents;
        line.updated_at = iron::time::now_rfc3339();
        line.save(&db).await?;
        services::recalculate_order(&db, cart_id).await?;
        self.ctx.flash_mut().notice("Cart updated.");
        Ok(self.ctx.redirect_to("/cart"))
    }

    async fn remove_item(&mut self) -> Result<Response> {
        let (user, token) = viewer_and_token(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let Some(cart) = services::current_cart(&db, user.as_ref(), token.as_deref()).await? else {
            self.ctx.flash_mut().alert("Your cart is empty.");
            return Ok(self.ctx.redirect_to("/cart"));
        };
        let cart_id = cart.id.unwrap_or_default();
        let id = self.ctx.id()?;
        let mut line = LineItem::find(&db, id).await?;
        if line.order_id != cart_id {
            return Err(Error::not_found("Cart line not found."));
        }
        line.destroy(&db).await?;
        let lines_left = LineItem::query(&db)
            .where_eq("order_id", cart_id)
            .count()
            .await?;
        if lines_left == 0 {
            Adjustment::query(&db)
                .where_eq("order_id", cart_id)
                .delete_all()
                .await?;
            crate::models::Shipment::query(&db)
                .where_eq("order_id", cart_id)
                .delete_all()
                .await?;
        }
        services::recalculate_order(&db, cart_id).await?;
        self.ctx.flash_mut().notice("Item removed from cart.");
        Ok(self.ctx.redirect_to("/cart"))
    }

    async fn apply_promotion(&mut self) -> Result<Response> {
        let (user, token) = viewer_and_token(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let Some(cart) = services::current_cart(&db, user.as_ref(), token.as_deref()).await? else {
            self.ctx
                .flash_mut()
                .alert("Add an item to your cart before applying a promotion.");
            return Ok(self.ctx.redirect_to("/cart"));
        };
        let code = self.ctx.params.string("code");
        match services::apply_promotion(&db, cart.id.unwrap_or_default(), &code).await {
            Ok(_) => {
                self.ctx.flash_mut().notice("Promotion applied.");
                Ok(self.ctx.redirect_to("/cart"))
            }
            Err(error) => {
                self.ctx.flash_mut().alert(error.message());
                Ok(self.ctx.redirect_to("/cart"))
            }
        }
    }

    async fn remove_promotion(&mut self) -> Result<Response> {
        let (user, token) = viewer_and_token(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let Some(cart) = services::current_cart(&db, user.as_ref(), token.as_deref()).await? else {
            self.ctx.flash_mut().alert("Your cart is empty.");
            return Ok(self.ctx.redirect_to("/cart"));
        };
        match services::remove_promotion(&db, cart.id.unwrap_or_default()).await {
            Ok(_) => {
                self.ctx.flash_mut().notice("Promotion removed.");
                Ok(self.ctx.redirect_to("/cart"))
            }
            Err(error) => {
                self.ctx.flash_mut().alert(error.message());
                Ok(self.ctx.redirect_to("/cart"))
            }
        }
    }
}
