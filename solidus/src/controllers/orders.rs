//! Customer order history and confirmation pages.

use std::collections::BTreeMap;

use iron::prelude::*;
use iron::time::time_ago_in_words;
use serde_json::{json, Value};

use crate::auth;
use crate::models::{
    format_money, Address, Adjustment, LineItem, OptionType, OptionValue, Order, OrderState,
    Payment, Product, Promotion, Shipment, ShippingMethod, Variant, VariantOptionValue,
};

/// Human labels for variants, such as "S" or "Natural", keyed by variant id.
pub(crate) async fn variant_labels(
    db: &Database,
    variant_ids: &[i64],
) -> Result<BTreeMap<i64, String>> {
    let mut labels = BTreeMap::new();
    if variant_ids.is_empty() {
        return Ok(labels);
    }
    let links: Vec<VariantOptionValue> = VariantOptionValue::query(db)
        .where_in("variant_id", variant_ids.to_vec())
        .all()
        .await?;
    let value_ids: Vec<i64> = links.iter().map(|link| link.option_value_id).collect();
    let values: Vec<OptionValue> = if value_ids.is_empty() {
        Vec::new()
    } else {
        OptionValue::query(db)
            .where_in("id", value_ids)
            .all()
            .await?
    };
    let type_ids: Vec<i64> = values.iter().map(|value| value.option_type_id).collect();
    let types: Vec<OptionType> = if type_ids.is_empty() {
        Vec::new()
    } else {
        OptionType::query(db).where_in("id", type_ids).all().await?
    };
    let type_names: BTreeMap<i64, String> = types
        .into_iter()
        .map(|row| (row.id.unwrap_or_default(), row.presentation))
        .collect();
    let value_map: BTreeMap<i64, (String, String)> = values
        .into_iter()
        .map(|value| {
            let type_name = type_names
                .get(&value.option_type_id)
                .cloned()
                .unwrap_or_default();
            (
                value.id.unwrap_or_default(),
                (type_name, value.presentation),
            )
        })
        .collect();
    let mut by_variant: BTreeMap<i64, Vec<(String, String)>> = BTreeMap::new();
    for link in links {
        if let Some((type_name, presentation)) = value_map.get(&link.option_value_id) {
            by_variant
                .entry(link.variant_id)
                .or_default()
                .push((type_name.clone(), presentation.clone()));
        }
    }
    for (variant_id, parts) in by_variant {
        by_variant_labels_insert(&mut labels, variant_id, parts);
    }
    for variant_id in variant_ids {
        labels
            .entry(*variant_id)
            .or_insert_with(|| "Default".to_string());
    }
    Ok(labels)
}

fn by_variant_labels_insert(
    labels: &mut BTreeMap<i64, String>,
    variant_id: i64,
    parts: Vec<(String, String)>,
) {
    let rendered: Vec<String> = parts
        .into_iter()
        .map(|(type_name, presentation)| {
            if type_name.is_empty() {
                presentation
            } else {
                format!("{type_name}: {presentation}")
            }
        })
        .collect();
    if !rendered.is_empty() {
        labels.insert(variant_id, rendered.join(", "));
    }
}

/// Line rows for an order (cart or completed), with product and variant data.
pub(crate) async fn line_rows(db: &Database, order_id: i64) -> Result<Vec<Value>> {
    let lines: Vec<LineItem> = LineItem::query(db)
        .where_eq("order_id", order_id)
        .order_asc("id")
        .all()
        .await?;
    let variant_ids: Vec<i64> = lines.iter().map(|line| line.variant_id).collect();
    let variants: Vec<Variant> = if variant_ids.is_empty() {
        Vec::new()
    } else {
        Variant::query(db)
            .where_in("id", variant_ids.clone())
            .all()
            .await?
    };
    let product_ids: Vec<i64> = variants
        .iter()
        .map(|variant| variant.product_id)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let products: BTreeMap<i64, Product> = if product_ids.is_empty() {
        BTreeMap::new()
    } else {
        db.preload_belongs_to::<Product>(&product_ids).await?
    };
    let variant_map: BTreeMap<i64, Variant> = variants
        .into_iter()
        .map(|variant| (variant.id.unwrap_or_default(), variant))
        .collect();
    let labels = variant_labels(db, &variant_ids).await?;
    let mut rows = Vec::new();
    for line in lines {
        let variant = variant_map.get(&line.variant_id);
        let product = variant.and_then(|variant| products.get(&variant.product_id));
        let line_total = line.price_cents * line.quantity;
        rows.push(json!({
            "id": line.id,
            "variant_id": line.variant_id,
            "product_id": product.and_then(|row| row.id),
            "product_name": product.map(|row| row.name.clone()).unwrap_or_else(|| "Unavailable product".into()),
            "product_path": product.map(|row| format!("/products/{}", row.id.unwrap_or_default())).unwrap_or_else(|| "/products".into()),
            "sku": variant.map(|row| row.sku.clone()).unwrap_or_default(),
            "variant_label": labels.get(&line.variant_id).cloned().unwrap_or_else(|| "Default".into()),
            "quantity": line.quantity,
            "unit_price_formatted": format_money(line.price_cents, "USD"),
            "line_total_formatted": format_money(line_total, "USD"),
        }));
    }
    Ok(rows)
}

pub(crate) fn totals_json(order: &Order) -> Value {
    json!({
        "item": format_money(order.item_total_cents, &order.currency),
        "ship": format_money(order.ship_total_cents, &order.currency),
        "tax": format_money(order.tax_total_cents, &order.currency),
        "promo": format_money(-order.promo_total_cents, &order.currency),
        "grand": format_money(order.total_cents, &order.currency),
    })
}

/// Complete order presentation used by checkout confirm, order history, order
/// confirmation and admin order show.
pub(crate) async fn order_view_json(db: &Database, order: &Order) -> Result<Value> {
    let order_id = order.id.unwrap_or_default();
    let lines = line_rows(db, order_id).await?;
    let addresses: Vec<Address> = Address::query(db)
        .where_eq("order_id", order_id)
        .all()
        .await?;
    let mut address_rows = Vec::new();
    for address in &addresses {
        address_rows.push(json!({
            "kind": address.kind,
            "kind_label": if address.kind == "shipping" { "Shipping address" } else { "Billing address" },
            "lines": address.formatted_lines(),
        }));
    }
    let shipment = Shipment::query(db)
        .where_eq("order_id", order_id)
        .order_desc("id")
        .first()
        .await?;
    let shipment_json = match shipment {
        Some(shipment) => {
            let method = ShippingMethod::find(db, shipment.shipping_method_id)
                .await
                .ok();
            json!({
                "method": method.as_ref().map(|row| row.name.clone()).unwrap_or_else(|| "Shipping".into()),
                "cost_formatted": format_money(shipment.cost_cents, &order.currency),
                "estimated_days": method.as_ref().map(|row| row.estimated_days).unwrap_or(0),
                "state": shipment.state,
            })
        }
        None => Value::Null,
    };
    let payments: Vec<Payment> = Payment::query(db)
        .where_eq("order_id", order_id)
        .order_asc("id")
        .all()
        .await?;
    let payment_rows: Vec<Value> = payments
        .iter()
        .map(|payment| {
            json!({
                "state": payment.state,
                "amount_formatted": format_money(payment.amount_cents, &order.currency),
                "last4": payment.last4,
                "transaction_id": payment.transaction_id,
            })
        })
        .collect();
    let adjustments: Vec<Adjustment> = Adjustment::query(db)
        .where_eq("order_id", order_id)
        .all()
        .await?;
    let mut promotion_json = Value::Null;
    let mut adjustment_rows = Vec::new();
    for adjustment in &adjustments {
        let code = Promotion::find(db, adjustment.promotion_id)
            .await
            .map(|promo| promo.code)
            .unwrap_or_default();
        promotion_json = json!({
            "code": code,
            "label": adjustment.label,
            "amount_formatted": format_money(-adjustment.amount_cents, &order.currency),
        });
        adjustment_rows.push(json!({
            "label": adjustment.label,
            "amount_formatted": format_money(-adjustment.amount_cents, &order.currency),
        }));
    }
    Ok(json!({
        "id": order.id,
        "number": order.number,
        "email": order.email,
        "state": order.state,
        "state_label": order.state_label(),
        "total_formatted": format_money(order.total_cents, &order.currency),
        "currency": order.currency,
        "created_ago": time_ago_in_words(&order.created_at),
        "completed_at": order.completed_at,
        "path": order.path(),
        "lines": lines,
        "line_count": lines.len(),
        "addresses": address_rows,
        "shipment": shipment_json,
        "payments": payment_rows,
        "adjustments": adjustment_rows,
        "promotion": promotion_json,
        "totals": totals_json(order),
    }))
}

pub struct OrdersController {
    ctx: Context,
}

#[async_trait]
impl Controller for OrdersController {
    iron::controller_context!();

    fn filters(&self) -> Vec<Filter> {
        vec![Filter::new("require_login").only(&["index"])]
    }

    async fn run_filter(&mut self, name: &str) -> Result<()> {
        match name {
            "require_login" => auth::require_user(&mut self.ctx).await.map(|_| ()),
            _ => Ok(()),
        }
    }

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        auth::rescue(&mut self.ctx, error.clone()).ok().flatten()
    }

    async fn index(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let orders: Vec<Order> = Order::query(&db)
            .where_eq("user_id", user.id.unwrap_or_default())
            .order_desc("created_at")
            .order_desc("id")
            .all()
            .await?
            .into_iter()
            .filter(|order| order.order_state() != OrderState::Cart)
            .collect();
        let rows: Vec<Value> = orders
            .iter()
            .map(|order| {
                json!({
                    "id": order.id,
                    "number": order.number,
                    "state": order.state,
                    "state_label": order.state_label(),
                    "total_formatted": format_money(order.total_cents, &order.currency),
                    "created_ago": time_ago_in_words(&order.created_at),
                    "path": order.path(),
                })
            })
            .collect();
        self.ctx.assign("orders", json!(rows));
        self.ctx.render_template("orders/index")
    }

    async fn show(&mut self) -> Result<Response> {
        let viewer = auth::load_user(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let id = self.ctx.id()?;
        let order = Order::find(&db, id).await?;
        let session_order = self
            .ctx
            .session()
            .get("last_order_id")
            .and_then(|value| value.parse::<i64>().ok());
        let number_param = self.ctx.params.string("number");
        let is_owner = viewer
            .as_ref()
            .and_then(|user| user.id)
            .map(|user_id| order.user_id == Some(user_id))
            .unwrap_or(false);
        let is_admin = viewer.as_ref().map(|user| user.admin).unwrap_or(false);
        let allowed = is_owner
            || is_admin
            || session_order == order.id
            || (!number_param.is_empty() && number_param == order.number);
        if !allowed {
            return Err(Error::forbidden("This order belongs to another account."));
        }
        let view = order_view_json(&db, &order).await?;
        self.ctx.assign("order", view);
        self.ctx.assign("is_admin_view", json!(false));
        self.ctx.assign("guest_number", json!(number_param));
        self.ctx.render_template("orders/show")
    }
}
