//! Admin: products, variants, stock and order state.

use std::collections::BTreeMap;

use iron::prelude::*;
use iron::time::time_ago_in_words;
use serde_json::{json, Map, Value};

use crate::auth;
use crate::controllers::orders::order_view_json;
use crate::controllers::products::taxon_rows;
use crate::models::{
    errors_to_value, format_money, parse_price_cents, push_error, LineItem, Order, OrderState,
    Product, ProductTaxon, Taxon, Variant, VariantOptionValue,
};

fn product_form_json(product: &Product) -> Value {
    json!({
        "name": product.name,
        "slug": product.slug,
        "description": product.description,
        "status": if product.status.is_empty() { "active" } else { product.status.as_str() },
        "available_on": product.available_on.clone().unwrap_or_default(),
        "discontinue_on": product.discontinue_on.clone().unwrap_or_default(),
    })
}

pub struct AdminProductsController {
    ctx: Context,
}

#[async_trait]
impl Controller for AdminProductsController {
    iron::controller_context!();

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        auth::rescue(&mut self.ctx, error.clone()).ok().flatten()
    }

    async fn index(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let products: Vec<Product> = Product::query(&db)
            .order_desc("created_at")
            .order_desc("id")
            .all()
            .await?;
        let mut rows = Vec::new();
        for product in &products {
            let id = product.id.unwrap_or_default();
            let variants: Vec<Variant> =
                Variant::query(&db).where_eq("product_id", id).all().await?;
            let first = variants.first();
            rows.push(json!({
                "id": id,
                "name": product.name,
                "slug": product.slug,
                "status": product.status,
                "status_label": product.status,
                "variant_count": variants.len(),
                "price_formatted": first.map(|variant| format_money(variant.price_cents, &variant.currency)).unwrap_or_else(|| format_money(0, "USD")),
                "edit_path": format!("/admin/products/{id}/edit"),
            }));
        }
        self.ctx.assign("products", json!(rows));
        self.ctx.render_template("admin/products/index")
    }

    async fn show(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        let id = self.ctx.id()?;
        let _ = Product::find(self.ctx.db(), id).await?;
        Ok(self.ctx.redirect_to(format!("/admin/products/{id}/edit")))
    }

    async fn new_form(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        self.ctx
            .assign("taxons", json!(taxon_rows(self.ctx.db()).await?));
        self.ctx.assign("taxon_id", json!(""));
        self.ctx.assign(
            "form_product",
            json!({"name": "", "slug": "", "description": "", "status": "active", "available_on": "", "discontinue_on": ""}),
        );
        self.ctx.assign(
            "form_variant",
            json!({"sku": "", "price": "", "stock_count": "10", "track_inventory": true}),
        );
        self.ctx.assign("errors", json!({}));
        self.ctx.render_template("admin/products/new")
    }

    async fn create(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let fields = match self.ctx.permit(
            "product",
            &[
                "name",
                "slug",
                "description",
                "status",
                "available_on",
                "discontinue_on",
            ],
        ) {
            Ok(fields) => fields,
            Err(error) => {
                let mut errors = Map::new();
                push_error(&mut errors, "base", error.message());
                return self.rerender_new(errors, None, None, None).await;
            }
        };
        let name = fields.string("name").trim().to_string();
        let raw_slug = fields.string("slug").trim().to_lowercase();
        let slug = if raw_slug.is_empty() {
            crate::models::slugify(&name)
        } else {
            raw_slug
        };
        let description = fields.string("description").trim().to_string();
        let status = {
            let raw = fields.string("status").trim().to_lowercase();
            if raw.is_empty() {
                "active".into()
            } else {
                raw
            }
        };
        let available_on = crate::services::safe_timestamp_or_none(&fields.string("available_on"));
        let discontinue_on =
            crate::services::safe_timestamp_or_none(&fields.string("discontinue_on"));
        let now = iron::time::now_rfc3339();
        let product = Product {
            name,
            slug: slug.clone(),
            description,
            status,
            available_on,
            discontinue_on,
            created_at: now.clone(),
            updated_at: now.clone(),
            ..Product::default()
        };
        let sku = self.ctx.params.string("variant_sku").trim().to_string();
        let price_raw = self.ctx.params.string("variant_price").trim().to_string();
        let stock_raw = self
            .ctx
            .params
            .string("variant_stock_count")
            .trim()
            .to_string();
        let track_inventory = self.ctx.params.bool("variant_track_inventory");
        let stock_count: i64 = if stock_raw.is_empty() {
            0
        } else {
            match stock_raw.parse::<i64>() {
                Ok(value) if value >= 0 => value,
                _ => -1,
            }
        };
        let mut errors = Map::new();
        for (field, message) in product.validate_fields() {
            push_error(&mut errors, &field, message);
        }
        if !slug.is_empty()
            && Product::query(&db)
                .where_eq("slug", slug.clone())
                .count()
                .await?
                > 0
        {
            push_error(&mut errors, "slug", "has already been taken");
        }
        if sku.is_empty() {
            push_error(&mut errors, "sku", "can't be blank");
        } else if sku.chars().count() > 64 {
            push_error(&mut errors, "sku", "is too long (maximum 64 characters)");
        } else if Variant::query(&db)
            .where_eq("sku", sku.clone())
            .count()
            .await?
            > 0
        {
            push_error(&mut errors, "sku", "has already been taken");
        }
        let price_cents = match parse_price_cents(&price_raw) {
            Ok(cents) => cents,
            Err(message) => {
                push_error(&mut errors, "price", message);
                0
            }
        };
        if stock_count < 0 {
            push_error(&mut errors, "stock_count", "must be zero or more");
        }
        let taxon_id_raw = self.ctx.params.string("taxon_id").trim().to_string();
        if !taxon_id_raw.is_empty() && taxon_id_raw.parse::<i64>().is_err() {
            push_error(&mut errors, "taxon_id", "Choose a valid taxon.");
        }
        if !errors.is_empty() {
            let mut product_form = product_form_json(&product);
            if let Some(object) = product_form.as_object_mut() {
                object.insert(
                    "available_on".into(),
                    json!(self.ctx.params.string("available_on").trim()),
                );
                object.insert(
                    "discontinue_on".into(),
                    json!(self.ctx.params.string("discontinue_on").trim()),
                );
            }
            let variant_form = json!({
                "sku": sku,
                "price": price_raw,
                "stock_count": stock_raw,
                "track_inventory": track_inventory,
            });
            return self
                .rerender_new(
                    errors,
                    Some(product_form),
                    Some(variant_form),
                    Some(taxon_id_raw),
                )
                .await;
        }
        let mut product = product;
        product.save(&db).await?;
        let product_id = product.id.unwrap_or_default();
        Variant {
            product_id,
            sku,
            price_cents,
            currency: "USD".into(),
            track_inventory,
            stock_count,
            is_master: true,
            created_at: now.clone(),
            updated_at: now,
            ..Variant::default()
        }
        .save(&db)
        .await?;
        if let Ok(taxon_id) = taxon_id_raw.parse::<i64>() {
            if taxon_id > 0 && Taxon::find(&db, taxon_id).await.is_ok() {
                ProductTaxon {
                    product_id,
                    taxon_id,
                    ..ProductTaxon::default()
                }
                .save(&db)
                .await?;
            }
        }
        self.ctx.flash_mut().notice("Product created.");
        Ok(self.ctx.redirect_to("/admin/products"))
    }

    async fn edit(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let id = self.ctx.id()?;
        let product = Product::find(&db, id).await?;
        let links: Vec<ProductTaxon> = ProductTaxon::query(&db)
            .where_eq("product_id", id)
            .all()
            .await?;
        let taxon_id = links
            .first()
            .map(|row| row.taxon_id.to_string())
            .unwrap_or_default();
        self.ctx.assign("taxons", json!(taxon_rows(&db).await?));
        self.ctx.assign("taxon_id", json!(taxon_id));
        self.ctx.assign("form_product", product_form_json(&product));
        self.ctx.assign("product_id", json!(id));
        self.ctx.assign("errors", json!({}));
        let variants: Vec<Variant> = Variant::query(&db)
            .where_eq("product_id", id)
            .order_asc("id")
            .all()
            .await?;
        let variant_rows: Vec<Value> = variants
            .iter()
            .map(|variant| {
                json!({
                    "id": variant.id,
                    "sku": variant.sku,
                    "price_formatted": format_money(variant.price_cents, &variant.currency),
                    "stock_count": variant.stock_count,
                    "track_inventory": variant.track_inventory,
                    "edit_path": format!("/admin/variants/{}/edit", variant.id.unwrap_or_default()),
                })
            })
            .collect();
        self.ctx.assign("variants", json!(variant_rows));
        self.ctx.render_template("admin/products/edit")
    }

    async fn update(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let id = self.ctx.id()?;
        let mut product = Product::find(&db, id).await?;
        let fields = match self.ctx.permit(
            "product",
            &[
                "name",
                "slug",
                "description",
                "status",
                "available_on",
                "discontinue_on",
            ],
        ) {
            Ok(fields) => fields,
            Err(error) => {
                let mut errors = Map::new();
                push_error(&mut errors, "base", error.message());
                return self.rerender_edit(id, &product, errors, None).await;
            }
        };
        let name = fields.string("name").trim().to_string();
        let raw_slug = fields.string("slug").trim().to_lowercase();
        let slug = if raw_slug.is_empty() {
            crate::models::slugify(&name)
        } else {
            raw_slug
        };
        let description = fields.string("description").trim().to_string();
        let status = fields.string("status").trim().to_lowercase();
        let available_raw = fields.string("available_on");
        let discontinue_raw = fields.string("discontinue_on");
        let available_on = crate::services::safe_timestamp_or_none(&available_raw);
        let discontinue_on = crate::services::safe_timestamp_or_none(&discontinue_raw);
        product.name = name;
        product.slug = slug.clone();
        product.description = description;
        product.status = status;
        product.available_on = available_on;
        product.discontinue_on = discontinue_on;
        let mut errors = Map::new();
        for (field, message) in product.validate_fields() {
            push_error(&mut errors, &field, message);
        }
        if !slug.is_empty()
            && Product::query(&db)
                .where_eq("slug", slug.clone())
                .where_not("id", id)
                .count()
                .await?
                > 0
        {
            push_error(&mut errors, "slug", "has already been taken");
        }
        if !errors.is_empty() {
            return self.rerender_edit(id, &product, errors, None).await;
        }
        let taxon_id_raw = self.ctx.params.string("taxon_id").trim().to_string();
        product.updated_at = iron::time::now_rfc3339();
        product.save(&db).await?;
        ProductTaxon::query(&db)
            .where_eq("product_id", id)
            .delete_all()
            .await?;
        if let Ok(taxon_id) = taxon_id_raw.parse::<i64>() {
            if taxon_id > 0 && Taxon::find(&db, taxon_id).await.is_ok() {
                ProductTaxon {
                    product_id: id,
                    taxon_id,
                    ..ProductTaxon::default()
                }
                .save(&db)
                .await?;
            }
        }
        self.ctx.flash_mut().notice("Product updated.");
        Ok(self.ctx.redirect_to(format!("/admin/products/{id}/edit")))
    }

    async fn destroy(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let id = self.ctx.id()?;
        let product = Product::find(&db, id).await?;
        let variants: Vec<Variant> = Variant::query(&db).where_eq("product_id", id).all().await?;
        let variant_ids: Vec<i64> = variants.iter().filter_map(|variant| variant.id).collect();
        let used = if variant_ids.is_empty() {
            0
        } else {
            LineItem::query(&db)
                .where_in("variant_id", variant_ids.clone())
                .count()
                .await?
        };
        if used > 0 {
            self.ctx
                .flash_mut()
                .alert("Cannot delete a product that has order line items.");
            return Ok(self.ctx.redirect_to("/admin/products"));
        }
        if !variant_ids.is_empty() {
            VariantOptionValue::query(&db)
                .where_in("variant_id", variant_ids)
                .delete_all()
                .await?;
        }
        ProductTaxon::query(&db)
            .where_eq("product_id", id)
            .delete_all()
            .await?;
        Variant::query(&db)
            .where_eq("product_id", id)
            .delete_all()
            .await?;
        let mut product = product;
        product.destroy(&db).await?;
        self.ctx.flash_mut().notice("Product deleted.");
        Ok(self.ctx.redirect_to("/admin/products"))
    }
}

impl AdminProductsController {
    async fn rerender_new(
        &mut self,
        errors: Map<String, Value>,
        product_form: Option<Value>,
        variant_form: Option<Value>,
        taxon_id: Option<String>,
    ) -> Result<Response> {
        self.ctx
            .assign("taxons", json!(taxon_rows(self.ctx.db()).await?));
        self.ctx.assign(
            "taxon_id",
            json!(taxon_id.unwrap_or_else(|| self.ctx.params.string("taxon_id"))),
        );
        self.ctx.assign(
            "form_product",
            product_form.unwrap_or_else(|| {
                json!({
                    "name": self.ctx.params.string("product[name]"),
                    "slug": "",
                    "description": "",
                    "status": "active",
                    "available_on": "",
                    "discontinue_on": "",
                })
            }),
        );
        self.ctx.assign(
            "form_variant",
            variant_form.unwrap_or_else(
                || json!({"sku": "", "price": "", "stock_count": "10", "track_inventory": true}),
            ),
        );
        self.ctx.assign("errors", errors_to_value(&errors));
        self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
        self.ctx.render_template("admin/products/new")
    }

    async fn rerender_edit(
        &mut self,
        id: i64,
        product: &Product,
        errors: Map<String, Value>,
        taxon_id: Option<String>,
    ) -> Result<Response> {
        let db = self.ctx.db().clone();
        let links: Vec<ProductTaxon> = ProductTaxon::query(&db)
            .where_eq("product_id", id)
            .all()
            .await?;
        let taxon = taxon_id.unwrap_or_else(|| {
            links
                .first()
                .map(|row| row.taxon_id.to_string())
                .unwrap_or_default()
        });
        self.ctx.assign("taxons", json!(taxon_rows(&db).await?));
        self.ctx.assign("taxon_id", json!(taxon));
        self.ctx.assign("form_product", product_form_json(product));
        self.ctx.assign("product_id", json!(id));
        self.ctx.assign("errors", errors_to_value(&errors));
        let variants: Vec<Variant> = Variant::query(&db)
            .where_eq("product_id", id)
            .order_asc("id")
            .all()
            .await?;
        let variant_rows: Vec<Value> = variants
            .iter()
            .map(|variant| {
                json!({
                    "id": variant.id,
                    "sku": variant.sku,
                    "price_formatted": format_money(variant.price_cents, &variant.currency),
                    "stock_count": variant.stock_count,
                    "track_inventory": variant.track_inventory,
                    "edit_path": format!("/admin/variants/{}/edit", variant.id.unwrap_or_default()),
                })
            })
            .collect();
        self.ctx.assign("variants", json!(variant_rows));
        self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
        self.ctx.render_template("admin/products/edit")
    }
}

pub struct AdminVariantsController {
    ctx: Context,
}

#[async_trait]
impl Controller for AdminVariantsController {
    iron::controller_context!();

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        auth::rescue(&mut self.ctx, error.clone()).ok().flatten()
    }

    async fn new_form(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        let product_id = self.ctx.params.string("product_id").trim().to_string();
        self.assign_form("", &product_id, Value::Object(Map::new()));
        self.ctx.render_template("admin/variants/new")
    }

    async fn create(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let fields = match self.ctx.permit(
            "variant",
            &[
                "product_id",
                "sku",
                "price",
                "stock_count",
                "track_inventory",
            ],
        ) {
            Ok(fields) => fields,
            Err(error) => {
                let mut errors = Map::new();
                push_error(&mut errors, "base", error.message());
                self.assign_form("", "", errors_to_value(&errors));
                self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
                return self.ctx.render_template("admin/variants/new");
            }
        };
        let product_id_raw = fields.string("product_id").trim().to_string();
        let product_id = product_id_raw.parse::<i64>().unwrap_or(0);
        let sku = fields.string("sku").trim().to_string();
        let price_raw = fields.string("price").trim().to_string();
        let stock_raw = fields.string("stock_count").trim().to_string();
        let track_inventory = fields.bool("track_inventory");
        let stock_count = match stock_raw.trim() {
            "" => 0,
            raw => raw.parse::<i64>().unwrap_or(-1),
        };
        let mut errors = Map::new();
        if product_id <= 0 || Product::find(&db, product_id).await.is_err() {
            push_error(&mut errors, "product_id", "Choose a valid product.");
        }
        let now = iron::time::now_rfc3339();
        let variant = Variant {
            product_id,
            sku: sku.clone(),
            price_cents: 0,
            currency: "USD".into(),
            track_inventory,
            stock_count,
            is_master: false,
            created_at: now.clone(),
            updated_at: now,
            ..Variant::default()
        };
        for (field, message) in variant.validate_fields() {
            if field == "sku" || field == "stock_count" {
                push_error(&mut errors, &field, message);
            }
        }
        let price_cents = match parse_price_cents(&price_raw) {
            Ok(cents) => cents,
            Err(message) => {
                push_error(&mut errors, "price", message);
                0
            }
        };
        if !sku.is_empty()
            && Variant::query(&db)
                .where_eq("sku", sku.clone())
                .count()
                .await?
                > 0
        {
            push_error(&mut errors, "sku", "has already been taken");
        }
        if !errors.is_empty() {
            let form = json!({
                "product_id": product_id_raw,
                "sku": sku,
                "price": price_raw,
                "stock_count": stock_raw,
                "track_inventory": track_inventory,
            });
            self.ctx.assign("taxons", json!([]));
            self.ctx
                .assign("products", json!(self.product_options().await?));
            self.ctx.assign("form_variant", form);
            self.ctx.assign("errors", errors_to_value(&errors));
            self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
            return self.ctx.render_template("admin/variants/new");
        }
        let mut variant = variant;
        variant.price_cents = price_cents;
        variant.save(&db).await?;
        self.ctx.flash_mut().notice("Variant created.");
        Ok(self
            .ctx
            .redirect_to(format!("/admin/products/{product_id}/edit")))
    }

    async fn edit(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let id = self.ctx.id()?;
        let variant = Variant::find(&db, id).await?;
        let form = json!({
            "id": id,
            "product_id": variant.product_id.to_string(),
            "sku": variant.sku,
            "price": format!("{}.{:02}", variant.price_cents / 100, variant.price_cents % 100),
            "stock_count": variant.stock_count,
            "track_inventory": variant.track_inventory,
        });
        self.ctx
            .assign("products", json!(self.product_options().await?));
        self.ctx.assign("form_variant", form);
        self.ctx.assign("errors", json!({}));
        self.ctx.render_template("admin/variants/edit")
    }

    async fn update(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let id = self.ctx.id()?;
        let mut variant = Variant::find(&db, id).await?;
        let fields = match self.ctx.permit(
            "variant",
            &["sku", "price", "stock_count", "track_inventory"],
        ) {
            Ok(fields) => fields,
            Err(error) => {
                let mut errors = Map::new();
                push_error(&mut errors, "base", error.message());
                return self.rerender_edit(&variant, errors).await;
            }
        };
        let sku = fields.string("sku").trim().to_string();
        let price_raw = fields.string("price").trim().to_string();
        let stock_raw = fields.string("stock_count").trim().to_string();
        let track_inventory = fields.bool("track_inventory");
        let stock_count = match stock_raw.trim() {
            "" => 0,
            raw => raw.parse::<i64>().unwrap_or(-1),
        };
        let mut errors = Map::new();
        let mut candidate = variant.clone();
        candidate.sku = sku.clone();
        candidate.track_inventory = track_inventory;
        candidate.stock_count = stock_count;
        for (field, message) in candidate.validate_fields() {
            if field == "price_cents" {
                continue;
            }
            push_error(&mut errors, &field, message);
        }
        let price_cents = match parse_price_cents(&price_raw) {
            Ok(cents) => cents,
            Err(message) => {
                push_error(&mut errors, "price", message);
                0
            }
        };
        if !sku.is_empty()
            && Variant::query(&db)
                .where_eq("sku", sku.clone())
                .where_not("id", id)
                .count()
                .await?
                > 0
        {
            push_error(&mut errors, "sku", "has already been taken");
        }
        if !errors.is_empty() {
            candidate.price_cents = price_cents;
            return self.rerender_edit(&candidate, errors).await;
        }
        variant.sku = sku;
        variant.price_cents = price_cents;
        variant.stock_count = stock_count;
        variant.track_inventory = track_inventory;
        variant.updated_at = iron::time::now_rfc3339();
        variant.save(&db).await?;
        self.ctx.flash_mut().notice("Variant updated.");
        Ok(self.ctx.redirect_to(format!("/admin/variants/{id}/edit")))
    }

    async fn destroy(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let id = self.ctx.id()?;
        let mut variant = Variant::find(&db, id).await?;
        let product_id = variant.product_id;
        let used = LineItem::query(&db)
            .where_eq("variant_id", id)
            .count()
            .await?;
        if used > 0 {
            self.ctx
                .flash_mut()
                .alert("Cannot delete a variant that has order line items.");
            return Ok(self
                .ctx
                .redirect_to(format!("/admin/products/{product_id}/edit")));
        }
        VariantOptionValue::query(&db)
            .where_eq("variant_id", id)
            .delete_all()
            .await?;
        variant.destroy(&db).await?;
        self.ctx.flash_mut().notice("Variant deleted.");
        Ok(self
            .ctx
            .redirect_to(format!("/admin/products/{product_id}/edit")))
    }
}

impl AdminVariantsController {
    async fn product_options(&self) -> Result<Vec<Value>> {
        let products: Vec<Product> = Product::query(self.ctx.db())
            .order_asc("name")
            .all()
            .await?;
        Ok(products
            .iter()
            .map(|product| {
                json!({
                    "id": product.id.unwrap_or_default().to_string(),
                    "name": product.name,
                })
            })
            .collect())
    }

    fn assign_form(&mut self, sku: &str, product_id: &str, errors: Value) {
        self.ctx.assign("products", json!([]));
        self.ctx.assign(
            "form_variant",
            json!({
                "product_id": product_id,
                "sku": sku,
                "price": "",
                "stock_count": "0",
                "track_inventory": true,
            }),
        );
        self.ctx.assign("errors", errors);
    }

    async fn rerender_edit(
        &mut self,
        variant: &Variant,
        errors: Map<String, Value>,
    ) -> Result<Response> {
        let form = json!({
            "id": variant.id,
            "product_id": variant.product_id.to_string(),
            "sku": variant.sku,
            "price": format!("{}.{:02}", variant.price_cents.max(0) / 100, variant.price_cents.max(0) % 100),
            "stock_count": variant.stock_count,
            "track_inventory": variant.track_inventory,
        });
        self.ctx
            .assign("products", json!(self.product_options().await?));
        self.ctx.assign("form_variant", form);
        self.ctx.assign("errors", errors_to_value(&errors));
        self.ctx.set_status(Status::UNPROCESSABLE_ENTITY);
        self.ctx.render_template("admin/variants/edit")
    }
}

pub struct AdminStockController {
    ctx: Context,
}

#[async_trait]
impl Controller for AdminStockController {
    iron::controller_context!();

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        auth::rescue(&mut self.ctx, error.clone()).ok().flatten()
    }

    async fn index(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let variants: Vec<Variant> = Variant::query(&db)
            .order_asc("product_id")
            .order_asc("id")
            .all()
            .await?;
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
        let rows: Vec<Value> = variants
            .iter()
            .map(|variant| {
                let product = products.get(&variant.product_id);
                json!({
                    "id": variant.id,
                    "sku": variant.sku,
                    "product_name": product.map(|row| row.name.clone()).unwrap_or_else(|| "Unknown product".into()),
                    "product_id": variant.product_id,
                    "stock_count": variant.stock_count,
                    "track_inventory": variant.track_inventory,
                    "tracked_label": if variant.track_inventory { "Tracked" } else { "Untracked" },
                    "price_formatted": format_money(variant.price_cents, &variant.currency),
                })
            })
            .collect();
        self.ctx.assign("variants", json!(rows));
        self.ctx.assign("errors", json!({}));
        self.ctx.render_template("admin/stock/index")
    }

    async fn update(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let id = self.ctx.id()?;
        let mut variant = Variant::find(&db, id).await?;
        let raw = self.ctx.params.string("stock_count").trim().to_string();
        match raw.parse::<i64>() {
            Ok(value) if value >= 0 => {
                variant.stock_count = value;
                variant.updated_at = iron::time::now_rfc3339();
                variant.save(&db).await?;
                self.ctx
                    .flash_mut()
                    .notice(format!("Stock for {} set to {}.", variant.sku, value));
                Ok(self.ctx.redirect_to("/admin/stock"))
            }
            _ => {
                self.ctx
                    .flash_mut()
                    .alert("Stock count must be a whole number of zero or more.");
                Ok(self.ctx.redirect_to("/admin/stock"))
            }
        }
    }
}

pub struct AdminOrdersController {
    ctx: Context,
}

#[async_trait]
impl Controller for AdminOrdersController {
    iron::controller_context!();

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        auth::rescue(&mut self.ctx, error.clone()).ok().flatten()
    }

    async fn index(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let orders: Vec<Order> = Order::query(&db)
            .order_desc("created_at")
            .order_desc("id")
            .all()
            .await?;
        let rows: Vec<Value> = orders
            .iter()
            .map(|order| {
                json!({
                    "id": order.id,
                    "number": order.number,
                    "email": order.email,
                    "state": order.state,
                    "state_label": order.state_label(),
                    "total_formatted": format_money(order.total_cents, &order.currency),
                    "created_ago": time_ago_in_words(&order.created_at),
                    "path": format!("/admin/orders/{}", order.id.unwrap_or_default()),
                })
            })
            .collect();
        self.ctx.assign("orders", json!(rows));
        self.ctx.render_template("admin/orders/index")
    }

    async fn show(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let id = self.ctx.id()?;
        let order = Order::find(&db, id).await?;
        let can_cancel = !matches!(
            order.order_state(),
            OrderState::Complete | OrderState::Canceled
        );
        let view = order_view_json(&db, &order).await?;
        self.ctx.assign("order", view);
        self.ctx.assign("is_admin_view", json!(true));
        self.ctx.assign("can_cancel", json!(can_cancel));
        self.ctx.assign("errors", json!({}));
        self.ctx.render_template("admin/orders/show")
    }

    async fn update(&mut self) -> Result<Response> {
        let _ = auth::require_admin(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let id = self.ctx.id()?;
        let mut order = Order::find(&db, id).await?;
        let decision = self.ctx.params.string("decision").trim().to_lowercase();
        if decision != "cancel" {
            self.ctx
                .flash_mut()
                .alert("Unknown order decision. The only supported state change is cancel.");
            return Ok(self.ctx.redirect_to(format!("/admin/orders/{id}")));
        }
        let state = order.order_state();
        if matches!(state, OrderState::Complete | OrderState::Canceled) {
            self.ctx
                .flash_mut()
                .alert("Completed or canceled orders cannot be canceled.");
            return Ok(self.ctx.redirect_to(format!("/admin/orders/{id}")));
        }
        order.state = OrderState::Canceled.as_str().into();
        order.updated_at = iron::time::now_rfc3339();
        order.save(&db).await?;
        self.ctx.flash_mut().notice("Order canceled.");
        Ok(self.ctx.redirect_to(format!("/admin/orders/{id}")))
    }
}
