//! Four-step checkout wizard: address, delivery, payment, confirm, complete.

use iron::prelude::*;
use serde_json::{json, Map, Value};

use crate::auth;
use crate::controllers::cart::viewer_and_token;
use crate::controllers::orders::order_view_json;
use crate::models::{
    errors_to_value, format_money, looks_like_email, push_error, Address, Adjustment, LineItem,
    Order, OrderState, Payment, Promotion, Shipment, ShippingMethod, User, Variant,
};
use crate::services::{self, FakeGateway, PaymentGateway};

pub struct CheckoutController {
    ctx: Context,
}

#[async_trait]
impl Controller for CheckoutController {
    iron::controller_context!();

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        auth::rescue(&mut self.ctx, error.clone()).ok().flatten()
    }

    async fn action(&mut self, name: &str) -> Result<Response> {
        match name {
            "address" => self.address().await,
            "delivery" => self.delivery().await,
            "payment" => self.payment().await,
            "confirm" => self.confirm().await,
            "complete" => self.complete().await,
            other => Err(self.unimplemented(other)),
        }
    }

    async fn show(&mut self) -> Result<Response> {
        let (user, token) = viewer_and_token(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let Some(order) =
            services::current_open_order(&db, user.as_ref(), token.as_deref()).await?
        else {
            self.ctx
                .flash_mut()
                .alert("Your cart is empty. Add a product first.");
            return Ok(self.ctx.redirect_to("/cart"));
        };
        let state = order.order_state();
        if state == OrderState::Complete {
            return Ok(self
                .ctx
                .redirect_to(confirmation_path(&order, user.is_some())));
        }
        if state == OrderState::Canceled {
            self.ctx.flash_mut().alert("This order was canceled.");
            return Ok(self.ctx.redirect_to("/cart"));
        }
        let line_count = LineItem::query(&db)
            .where_eq("order_id", order.id.unwrap_or_default())
            .count()
            .await?;
        if line_count == 0 {
            self.ctx
                .flash_mut()
                .alert("Your cart is empty. Add a product first.");
            return Ok(self.ctx.redirect_to("/cart"));
        }
        self.render_state(&order, None, json!({}), None, None).await
    }
}

impl CheckoutController {
    async fn load_open_order(&mut self) -> Result<Option<(Option<User>, Order)>> {
        let (user, token) = viewer_and_token(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let cart = services::current_open_order(&db, user.as_ref(), token.as_deref()).await?;
        Ok(cart.map(|order| (user, order)))
    }

    async fn render_state(
        &mut self,
        order: &Order,
        status: Option<Status>,
        errors: Value,
        form_address: Option<Value>,
        form_email: Option<String>,
    ) -> Result<Response> {
        let db = self.ctx.db().clone();
        let order_id = order.id.unwrap_or_default();
        let order = services::recalculate_order(&db, order_id).await?;
        let state = order.order_state();
        if state == OrderState::Canceled {
            return Ok(self.ctx.redirect_to("/orders"));
        }
        if state == OrderState::Complete {
            return Ok(self.ctx.redirect_to(order.path()));
        }
        let summary = order_view_json(&db, &order).await?;
        let steps = step_rows(state);
        let shipping_address: Option<Address> = Address::query(&db)
            .where_eq("order_id", order_id)
            .where_eq("kind", "shipping")
            .first()
            .await?;
        let address_json = match form_address {
            Some(value) => value,
            None => match &shipping_address {
                Some(address) => json!({
                    "first_name": address.first_name,
                    "last_name": address.last_name,
                    "address1": address.address1,
                    "address2": address.address2,
                    "city": address.city,
                    "zipcode": address.zipcode,
                    "country": address.country,
                    "state": address.state,
                    "phone": address.phone,
                }),
                None => json!({
                    "first_name": "", "last_name": "", "address1": "", "address2": "",
                    "city": "", "zipcode": "", "country": "US", "state": "", "phone": "",
                }),
            },
        };
        let email = form_email.unwrap_or_else(|| order.email.clone());
        let shipment = Shipment::query(&db)
            .where_eq("order_id", order_id)
            .order_desc("id")
            .first()
            .await?;
        let selected_method = shipment
            .as_ref()
            .map(|row| row.shipping_method_id)
            .unwrap_or(0);
        let methods: Vec<ShippingMethod> = ShippingMethod::query(&db)
            .order_asc("cost_cents")
            .order_asc("id")
            .all()
            .await?;
        let method_rows: Vec<Value> = methods
            .iter()
            .map(|method| {
                json!({
                    "id": method.id,
                    "name": method.name,
                    "cost_formatted": format_money(method.cost_cents, &order.currency),
                    "estimated_days": method.estimated_days,
                    "selected": method.id.unwrap_or_default() == selected_method,
                })
            })
            .collect();
        let card_name = shipping_address
            .as_ref()
            .map(|address| {
                format!("{} {}", address.first_name, address.last_name)
                    .trim()
                    .to_string()
            })
            .unwrap_or_default();
        let step_label = match state {
            OrderState::Cart => "Address",
            OrderState::Address => "Delivery",
            OrderState::Delivery => "Payment",
            OrderState::Payment | OrderState::Confirm => "Confirm",
            _ => "",
        };
        let is_final = state == OrderState::Confirm;
        let template = match state {
            OrderState::Cart => "checkout/address",
            OrderState::Address => "checkout/delivery",
            OrderState::Delivery => "checkout/payment",
            OrderState::Payment | OrderState::Confirm => "checkout/confirm",
            _ => "checkout/address",
        };
        if let Some(status) = status {
            self.ctx.set_status(status);
        }
        self.ctx.assign("order_summary", summary);
        self.ctx.assign("steps", json!(steps));
        self.ctx.assign("step_label", json!(step_label));
        self.ctx.assign("form_address", address_json);
        self.ctx.assign("form_email", json!(email));
        self.ctx.assign("shipping_methods", json!(method_rows));
        self.ctx.assign("card_name", json!(card_name));
        self.ctx.assign("is_final", json!(is_final));
        self.ctx.assign("errors", errors);
        self.ctx.render_template(template)
    }

    async fn address(&mut self) -> Result<Response> {
        let Some((_, order)) = self.load_open_order().await? else {
            self.ctx.flash_mut().alert("Your cart is empty.");
            return Ok(self.ctx.redirect_to("/cart"));
        };
        if !order.order_state().can_advance_to(OrderState::Address) {
            let mut errors = Map::new();
            push_error(
                &mut errors,
                "base",
                "Order cannot move to address from its current step.",
            );
            return self
                .render_state(
                    &order,
                    Some(Status::UNPROCESSABLE_ENTITY),
                    errors_to_value(&errors),
                    None,
                    None,
                )
                .await;
        }
        let db = self.ctx.db().clone();
        let order_id = order.id.unwrap_or_default();
        let fields = match self.ctx.permit(
            "address",
            &[
                "first_name",
                "last_name",
                "address1",
                "address2",
                "city",
                "zipcode",
                "country",
                "state",
                "phone",
            ],
        ) {
            Ok(fields) => fields,
            Err(error) => {
                let mut errors = Map::new();
                push_error(&mut errors, "base", error.message());
                return self
                    .render_state(
                        &order,
                        Some(Status::UNPROCESSABLE_ENTITY),
                        errors_to_value(&errors),
                        None,
                        None,
                    )
                    .await;
            }
        };
        let email = self.ctx.params.string("email").trim().to_lowercase();
        let shipping = Address {
            order_id,
            kind: "shipping".into(),
            first_name: fields.string("first_name").trim().to_string(),
            last_name: fields.string("last_name").trim().to_string(),
            address1: fields.string("address1").trim().to_string(),
            address2: fields.string("address2").trim().to_string(),
            city: fields.string("city").trim().to_string(),
            zipcode: fields.string("zipcode").trim().to_string(),
            country: fields.string("country").trim().to_uppercase(),
            state: fields.string("state").trim().to_string(),
            phone: fields.string("phone").trim().to_string(),
            ..Address::default()
        };
        let mut errors = Map::new();
        for (field, message) in shipping.validate_fields() {
            push_error(&mut errors, &field, message);
        }
        if email.is_empty() && order.email.trim().is_empty() {
            push_error(&mut errors, "email", "can't be blank");
        } else if !email.is_empty() && !looks_like_email(&email) {
            push_error(&mut errors, "email", "is not a valid address");
        }
        let form_address = json!({
            "first_name": shipping.first_name,
            "last_name": shipping.last_name,
            "address1": shipping.address1,
            "address2": shipping.address2,
            "city": shipping.city,
            "zipcode": shipping.zipcode,
            "country": shipping.country,
            "state": shipping.state,
            "phone": shipping.phone,
        });
        let form_email = if email.is_empty() {
            order.email.clone()
        } else {
            email.clone()
        };
        if !errors.is_empty() {
            return self
                .render_state(
                    &order,
                    Some(Status::UNPROCESSABLE_ENTITY),
                    errors_to_value(&errors),
                    Some(form_address),
                    Some(form_email),
                )
                .await;
        }
        Address::query(&db)
            .where_eq("order_id", order_id)
            .delete_all()
            .await?;
        let mut shipping = shipping;
        shipping.save(&db).await?;
        let mut billing = Address {
            id: None,
            kind: "billing".into(),
            ..shipping
        };
        billing.save(&db).await?;
        let mut order = Order::find(&db, order_id).await?;
        order.email = if email.is_empty() {
            order.email.clone()
        } else {
            email
        };
        order.state = OrderState::Address.as_str().into();
        order.updated_at = iron::time::now_rfc3339();
        order.save(&db).await?;
        services::recalculate_order(&db, order_id).await?;
        self.ctx.flash_mut().notice("Shipping address saved.");
        Ok(self.ctx.redirect_to("/checkout"))
    }

    async fn delivery(&mut self) -> Result<Response> {
        let Some((_, order)) = self.load_open_order().await? else {
            self.ctx.flash_mut().alert("Your cart is empty.");
            return Ok(self.ctx.redirect_to("/cart"));
        };
        if !order.order_state().can_advance_to(OrderState::Delivery) {
            let mut errors = Map::new();
            push_error(
                &mut errors,
                "base",
                "Order cannot move to delivery from its current step.",
            );
            return self
                .render_state(
                    &order,
                    Some(Status::UNPROCESSABLE_ENTITY),
                    errors_to_value(&errors),
                    None,
                    None,
                )
                .await;
        }
        let db = self.ctx.db().clone();
        let order_id = order.id.unwrap_or_default();
        let method_id = match self
            .ctx
            .params
            .string("shipping_method_id")
            .trim()
            .parse::<i64>()
        {
            Ok(id) if id > 0 => id,
            _ => {
                let mut errors = Map::new();
                push_error(
                    &mut errors,
                    "shipping_method_id",
                    "Choose a shipping method.",
                );
                return self
                    .render_state(
                        &order,
                        Some(Status::UNPROCESSABLE_ENTITY),
                        errors_to_value(&errors),
                        None,
                        None,
                    )
                    .await;
            }
        };
        let Ok(method) = ShippingMethod::find(&db, method_id).await else {
            let mut errors = Map::new();
            push_error(
                &mut errors,
                "shipping_method_id",
                "Choose a valid shipping method.",
            );
            return self
                .render_state(
                    &order,
                    Some(Status::UNPROCESSABLE_ENTITY),
                    errors_to_value(&errors),
                    None,
                    None,
                )
                .await;
        };
        Shipment::query(&db)
            .where_eq("order_id", order_id)
            .delete_all()
            .await?;
        Shipment {
            order_id,
            shipping_method_id: method_id,
            state: "pending".into(),
            cost_cents: method.cost_cents,
            ..Shipment::default()
        }
        .save(&db)
        .await?;
        let mut order = Order::find(&db, order_id).await?;
        order.state = OrderState::Delivery.as_str().into();
        order.updated_at = iron::time::now_rfc3339();
        order.save(&db).await?;
        services::recalculate_order(&db, order_id).await?;
        self.ctx.flash_mut().notice("Shipping method saved.");
        Ok(self.ctx.redirect_to("/checkout"))
    }

    async fn payment(&mut self) -> Result<Response> {
        let Some((_, order)) = self.load_open_order().await? else {
            self.ctx.flash_mut().alert("Your cart is empty.");
            return Ok(self.ctx.redirect_to("/cart"));
        };
        if !order.order_state().can_advance_to(OrderState::Payment) {
            let mut errors = Map::new();
            push_error(
                &mut errors,
                "base",
                "Order cannot move to payment from its current step.",
            );
            return self
                .render_state(
                    &order,
                    Some(Status::UNPROCESSABLE_ENTITY),
                    errors_to_value(&errors),
                    None,
                    None,
                )
                .await;
        }
        let db = self.ctx.db().clone();
        let order_id = order.id.unwrap_or_default();
        let order = services::recalculate_order(&db, order_id).await?;
        let fields = match self.ctx.permit("payment", &["card_name", "card_number"]) {
            Ok(fields) => fields,
            Err(error) => {
                let mut errors = Map::new();
                push_error(&mut errors, "base", error.message());
                return self
                    .render_state(
                        &order,
                        Some(Status::UNPROCESSABLE_ENTITY),
                        errors_to_value(&errors),
                        None,
                        None,
                    )
                    .await;
            }
        };
        let card_name = fields.string("card_name").trim().to_string();
        let card_number = fields.string("card_number").trim().to_string();
        let mut errors = Map::new();
        if card_name.is_empty() {
            push_error(&mut errors, "card_name", "can't be blank");
        }
        if card_number.is_empty() {
            push_error(&mut errors, "card_number", "can't be blank");
        }
        if errors.is_empty() {
            let gateway = FakeGateway;
            match gateway.authorize(order.total_cents, &card_number) {
                Ok(transaction_id) => {
                    Payment {
                        order_id,
                        state: "authorized".into(),
                        amount_cents: order.total_cents,
                        transaction_id: Some(transaction_id),
                        last4: services::card_last4(&card_number),
                        ..Payment::default()
                    }
                    .save(&db)
                    .await?;
                    let mut order = Order::find(&db, order_id).await?;
                    order.state = OrderState::Payment.as_str().into();
                    order.updated_at = iron::time::now_rfc3339();
                    order.save(&db).await?;
                    self.ctx.flash_mut().notice("Payment authorized.");
                    return Ok(self.ctx.redirect_to("/checkout"));
                }
                Err(error) => push_error(&mut errors, "card_number", error.message()),
            }
        }
        self.render_state(
            &order,
            Some(Status::UNPROCESSABLE_ENTITY),
            errors_to_value(&errors),
            None,
            None,
        )
        .await
    }

    async fn confirm(&mut self) -> Result<Response> {
        let Some((_, order)) = self.load_open_order().await? else {
            self.ctx.flash_mut().alert("Your cart is empty.");
            return Ok(self.ctx.redirect_to("/cart"));
        };
        let db = self.ctx.db().clone();
        let order_id = order.id.unwrap_or_default();
        if !order.order_state().can_advance_to(OrderState::Confirm) {
            let mut errors = Map::new();
            push_error(
                &mut errors,
                "base",
                "Order cannot move to confirmation from its current step.",
            );
            return self
                .render_state(
                    &order,
                    Some(Status::UNPROCESSABLE_ENTITY),
                    errors_to_value(&errors),
                    None,
                    None,
                )
                .await;
        }
        let mut errors = Map::new();
        if Address::query(&db)
            .where_eq("order_id", order_id)
            .where_eq("kind", "shipping")
            .count()
            .await?
            == 0
        {
            push_error(
                &mut errors,
                "base",
                "Add a shipping address before confirming.",
            );
        }
        if Shipment::query(&db)
            .where_eq("order_id", order_id)
            .count()
            .await?
            == 0
        {
            push_error(
                &mut errors,
                "base",
                "Choose a shipping method before confirming.",
            );
        }
        let payments: Vec<Payment> = Payment::query(&db)
            .where_eq("order_id", order_id)
            .all()
            .await?;
        if !payments.iter().any(|payment| payment.state == "authorized") {
            push_error(
                &mut errors,
                "base",
                "Authorize a payment before confirming.",
            );
        }
        if !errors.is_empty() {
            return self
                .render_state(
                    &order,
                    Some(Status::UNPROCESSABLE_ENTITY),
                    errors_to_value(&errors),
                    None,
                    None,
                )
                .await;
        }
        let mut order = Order::find(&db, order_id).await?;
        order.state = OrderState::Confirm.as_str().into();
        order.updated_at = iron::time::now_rfc3339();
        order.save(&db).await?;
        self.ctx
            .flash_mut()
            .notice("Review your order and place it.");
        Ok(self.ctx.redirect_to("/checkout"))
    }

    async fn complete(&mut self) -> Result<Response> {
        let (user, token) = viewer_and_token(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let maybe_order =
            services::current_open_order(&db, user.as_ref(), token.as_deref()).await?;
        let order = match maybe_order {
            Some(order) => order,
            None => {
                let last_id = self
                    .ctx
                    .session()
                    .get("last_order_id")
                    .and_then(|value| value.parse::<i64>().ok());
                if let Some(order) = match last_id {
                    Some(id) => Order::find(&db, id).await.ok(),
                    None => None,
                } {
                    if order.order_state() == OrderState::Complete {
                        return Ok(self
                            .ctx
                            .redirect_to(confirmation_path(&order, user.is_some())));
                    }
                }
                self.ctx
                    .flash_mut()
                    .alert("Your cart is empty. Nothing to complete.");
                return Ok(self.ctx.redirect_to("/cart"));
            }
        };
        let order_id = order.id.unwrap_or_default();
        if order.order_state() == OrderState::Complete {
            return Ok(self
                .ctx
                .redirect_to(confirmation_path(&order, user.is_some())));
        }
        let payments: Vec<Payment> = Payment::query(&db)
            .where_eq("order_id", order_id)
            .order_asc("id")
            .all()
            .await?;
        let has_payment = payments.iter().any(|payment| payment.state == "authorized");
        let state = order.order_state();
        let allowed = state.can_advance_to(OrderState::Complete)
            || (state == OrderState::Payment && has_payment);
        if !allowed {
            let mut errors = Map::new();
            push_error(
                &mut errors,
                "base",
                "Order cannot be completed from its current step.",
            );
            return self
                .render_state(
                    &order,
                    Some(Status::UNPROCESSABLE_ENTITY),
                    errors_to_value(&errors),
                    None,
                    None,
                )
                .await;
        }
        let order = services::recalculate_order(&db, order_id).await?;
        let lines: Vec<LineItem> = LineItem::query(&db)
            .where_eq("order_id", order_id)
            .all()
            .await?;
        let mut errors = Map::new();
        if lines.is_empty() {
            push_error(&mut errors, "base", "The cart is empty.");
        }
        if Address::query(&db)
            .where_eq("order_id", order_id)
            .where_eq("kind", "shipping")
            .count()
            .await?
            == 0
        {
            push_error(&mut errors, "base", "A shipping address is required.");
        }
        if Shipment::query(&db)
            .where_eq("order_id", order_id)
            .count()
            .await?
            == 0
        {
            push_error(&mut errors, "base", "A shipping method is required.");
        }
        if !has_payment {
            push_error(&mut errors, "base", "An authorized payment is required.");
        }
        let mut variant_rows: Vec<(Variant, LineItem)> = Vec::new();
        for line in &lines {
            match Variant::find(&db, line.variant_id).await {
                Ok(variant) => {
                    if let Err(error) = services::ensure_stock(&variant, line.quantity) {
                        push_error(&mut errors, "base", error.message());
                    } else {
                        variant_rows.push((variant, line.clone()));
                    }
                }
                Err(_) => push_error(&mut errors, "base", "A cart variant no longer exists."),
            }
        }
        let adjustments: Vec<Adjustment> = Adjustment::query(&db)
            .where_eq("order_id", order_id)
            .all()
            .await?;
        let mut promotion_rows: Vec<Promotion> = Vec::new();
        let now = iron::time::now_rfc3339();
        for adjustment in &adjustments {
            match Promotion::find(&db, adjustment.promotion_id).await {
                Ok(promotion) => {
                    if let Err(message) = promotion.check_usable(&now) {
                        push_error(&mut errors, "base", message);
                    } else {
                        promotion_rows.push(promotion);
                    }
                }
                Err(_) => push_error(
                    &mut errors,
                    "base",
                    "The applied promotion no longer exists.",
                ),
            }
        }
        if !errors.is_empty() {
            return self
                .render_state(
                    &order,
                    Some(Status::UNPROCESSABLE_ENTITY),
                    errors_to_value(&errors),
                    None,
                    None,
                )
                .await;
        }

        // All preconditions hold. Decrement tracked stock, count promotion use
        // once, then mark complete. Payment was authorised in the payment step.
        for (mut variant, line) in variant_rows {
            if variant.track_inventory {
                variant.stock_count -= line.quantity;
                variant.updated_at = now.clone();
                variant.save(&db).await?;
            }
        }
        for mut promotion in promotion_rows {
            promotion.used_count += 1;
            promotion.save(&db).await?;
        }
        let mut order = Order::find(&db, order_id).await?;
        if order.email.trim().is_empty() {
            if let Some(user) = &user {
                order.email = user.email.clone();
            }
        }
        order.state = OrderState::Complete.as_str().into();
        order.completed_at = Some(now.clone());
        order.session_token = None;
        order.updated_at = now;
        order.save(&db).await?;
        self.ctx.session_mut().remove("cart_token");
        self.ctx
            .session_mut()
            .set("last_order_id", order_id.to_string());
        self.ctx
            .flash_mut()
            .notice(format!("Order {} placed. Thank you!", order.number));
        Ok(self
            .ctx
            .redirect_to(confirmation_path(&order, user.is_some())))
    }
}

fn step_rows(state: OrderState) -> Vec<Value> {
    let rank = |value: OrderState| match value {
        OrderState::Cart => 0,
        OrderState::Address => 1,
        OrderState::Delivery => 2,
        OrderState::Payment => 3,
        OrderState::Confirm => 4,
        OrderState::Complete => 5,
        OrderState::Canceled => 6,
    };
    [
        ("Address", OrderState::Address),
        ("Delivery", OrderState::Delivery),
        ("Payment", OrderState::Payment),
        ("Confirm", OrderState::Confirm),
    ]
    .into_iter()
    .map(|(label, target)| {
        let target_rank = rank(target);
        let done = rank(state) > target_rank || state == OrderState::Complete;
        let active = if state == OrderState::Confirm {
            target == OrderState::Confirm
        } else {
            target_rank == rank(state) + 1
        };
        json!({"label": label, "done": done, "active": active})
    })
    .collect()
}

fn confirmation_path(order: &Order, signed_in: bool) -> String {
    if signed_in {
        order.path()
    } else {
        format!("{}?number={}", order.path(), order.number)
    }
}
