//! Public catalog: products index, search and detail.

use std::collections::BTreeMap;

use iron::prelude::*;
use serde_json::json;

use crate::models::{
    format_money, OptionType, OptionValue, Product, ProductTaxon, Taxon, Variant,
    VariantOptionValue,
};
use crate::{auth, services};

pub const PER_PAGE: usize = 25;

pub fn page_param(params: &Params) -> u32 {
    let max_page = i64::from(u32::MAX) / PER_PAGE as i64 + 1;
    params.i64("page").unwrap_or(1).clamp(1, max_page) as u32
}

pub fn pager_url(base: &str, extra: &[(String, String)], page: u32) -> String {
    let mut serializer = url::form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("page", &page.to_string());
    for (key, value) in extra {
        serializer.append_pair(key, value);
    }
    format!("{base}?{}", serializer.finish())
}

pub async fn public_products(db: &Database) -> Result<Vec<Product>> {
    let now = iron::time::now_rfc3339();
    let mut products: Vec<Product> = Product::query(db)
        .order_desc("created_at")
        .order_desc("id")
        .all()
        .await?
        .into_iter()
        .filter(|product| product.is_public(&now))
        .collect();
    products.sort_by(|left, right| {
        (right.created_at.as_str(), right.id).cmp(&(left.created_at.as_str(), left.id))
    });
    Ok(products)
}

pub async fn taxon_rows(db: &Database) -> Result<Vec<serde_json::Value>> {
    let taxons = Taxon::query(db)
        .order_asc("position")
        .order_asc("name")
        .all()
        .await?;
    Ok(taxons
        .iter()
        .map(|taxon| {
            json!({
                "id": taxon.id.unwrap_or_default().to_string(),
                "name": taxon.name,
                "permalink": taxon.permalink,
                "path": format!("/taxons/{}", taxon.id.unwrap_or_default()),
            })
        })
        .collect())
}

pub async fn assign_listing(
    ctx: &mut Context,
    heading: &str,
    lede: &str,
    products: &[Product],
    page: u32,
    base_url: &str,
    extra: &[(String, String)],
) -> Result<()> {
    let db = ctx.db();
    let total = products.len();
    let start = (page as usize - 1).saturating_mul(PER_PAGE);
    let slice = if start >= total {
        &[][..]
    } else {
        &products[start..(start + PER_PAGE).min(total)]
    };
    let mut cards = Vec::new();
    for product in slice {
        cards.push(services::product_card(db, product).await?);
    }
    let taxons = taxon_rows(db).await?;
    let total_pages = total.div_ceil(PER_PAGE).max(1) as u32;
    ctx.assign("heading", json!(heading));
    ctx.assign("lede", json!(lede));
    ctx.assign("products", json!(cards));
    ctx.assign("product_count", json!(total));
    ctx.assign("taxons", json!(taxons));
    ctx.assign("page", json!(page));
    ctx.assign("total_pages", json!(total_pages));
    ctx.assign(
        "prev_url",
        json!(if page > 1 {
            Some(pager_url(base_url, extra, page - 1))
        } else {
            None
        }),
    );
    ctx.assign(
        "next_url",
        json!(if total > page as usize * PER_PAGE {
            Some(pager_url(base_url, extra, page + 1))
        } else {
            None
        }),
    );
    ctx.assign("show_clear_search", json!(false));
    Ok(())
}

pub struct ProductsController {
    ctx: Context,
}

#[async_trait]
impl Controller for ProductsController {
    iron::controller_context!();

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        auth::rescue(&mut self.ctx, error.clone()).ok().flatten()
    }

    async fn action(&mut self, name: &str) -> Result<Response> {
        match name {
            "search" => self.search().await,
            other => Err(self.unimplemented(other)),
        }
    }

    async fn index(&mut self) -> Result<Response> {
        let _ = auth::load_user(&mut self.ctx).await?;
        let page = page_param(&self.ctx.params);
        let products = public_products(self.ctx.db()).await?;
        self.ctx.assign("query", json!(""));
        assign_listing(
            &mut self.ctx,
            "Shop the catalog",
            "Clothing and accessories from the seeded Solidus storefront.",
            &products,
            page,
            "/products",
            &[],
        )
        .await?;
        self.ctx.render_template("products/index")
    }

    async fn show(&mut self) -> Result<Response> {
        let viewer = auth::load_user(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let id = self.ctx.id()?;
        let product = Product::find(&db, id).await?;
        let now = iron::time::now_rfc3339();
        let is_admin = viewer.as_ref().map(|user| user.admin).unwrap_or(false);
        if !product.is_public(&now) && !is_admin {
            return Err(Error::not_found("Product not found."));
        }
        let variants: Vec<Variant> = Variant::query(&db)
            .where_eq("product_id", id)
            .order_asc("price_cents")
            .order_asc("id")
            .all()
            .await?;
        let variant_ids: Vec<i64> = variants.iter().filter_map(|variant| variant.id).collect();
        let links: Vec<VariantOptionValue> = if variant_ids.is_empty() {
            Vec::new()
        } else {
            VariantOptionValue::query(&db)
                .where_in("variant_id", variant_ids.clone())
                .all()
                .await?
        };
        let value_ids: Vec<i64> = links.iter().map(|link| link.option_value_id).collect();
        let values: Vec<OptionValue> = if value_ids.is_empty() {
            Vec::new()
        } else {
            OptionValue::query(&db)
                .where_in("id", value_ids)
                .all()
                .await?
        };
        let type_ids: Vec<i64> = values.iter().map(|value| value.option_type_id).collect();
        let types: Vec<OptionType> = if type_ids.is_empty() {
            Vec::new()
        } else {
            OptionType::query(&db)
                .where_in("id", type_ids)
                .all()
                .await?
        };
        let type_names: BTreeMap<i64, String> = types
            .into_iter()
            .map(|row| (row.id.unwrap_or_default(), row.presentation))
            .collect();
        let value_map: BTreeMap<i64, (OptionValue, String)> = values
            .into_iter()
            .map(|value| {
                let type_name = type_names
                    .get(&value.option_type_id)
                    .cloned()
                    .unwrap_or_default();
                (value.id.unwrap_or_default(), (value, type_name))
            })
            .collect();
        let mut variant_options: BTreeMap<i64, Vec<serde_json::Value>> = BTreeMap::new();
        for link in links {
            if let Some((value, type_name)) = value_map.get(&link.option_value_id) {
                variant_options
                    .entry(link.variant_id)
                    .or_default()
                    .push(json!({
                        "type": type_name,
                        "value": value.presentation,
                    }));
            }
        }

        let mut variant_rows = Vec::new();
        for variant in &variants {
            let vid = variant.id.unwrap_or_default();
            let options = variant_options.get(&vid).cloned().unwrap_or_default();
            let labels: Vec<String> = options
                .iter()
                .filter_map(|option| option.get("value").and_then(|value| value.as_str()))
                .map(|value| value.to_string())
                .collect();
            let label = if labels.is_empty() {
                "Default".to_string()
            } else {
                labels.join(" / ")
            };
            let in_stock = variant.in_stock(1);
            let stock_note = if !variant.track_inventory {
                "In stock".to_string()
            } else if in_stock {
                format!("{} left in stock", variant.stock_count)
            } else {
                "Out of stock".to_string()
            };
            variant_rows.push(json!({
                "id": vid,
                "sku": variant.sku,
                "label": label,
                "options": options,
                "price_formatted": format_money(variant.price_cents, &variant.currency),
                "in_stock": in_stock,
                "stock_note": stock_note,
            }));
        }
        let taxon_links: Vec<ProductTaxon> = ProductTaxon::query(&db)
            .where_eq("product_id", id)
            .all()
            .await?;
        let taxon_ids: Vec<i64> = taxon_links.iter().map(|row| row.taxon_id).collect();
        let taxons: Vec<Taxon> = if taxon_ids.is_empty() {
            Vec::new()
        } else {
            Taxon::query(&db).where_in("id", taxon_ids).all().await?
        };
        let product_taxon_rows: Vec<_> = taxons
            .iter()
            .map(|taxon| {
                json!({
                    "id": taxon.id,
                    "name": taxon.name,
                    "path": format!("/taxons/{}", taxon.id.unwrap_or_default()),
                })
            })
            .collect();
        let first_price = variants
            .first()
            .map(|variant| format_money(variant.price_cents, &variant.currency))
            .unwrap_or_else(|| format_money(0, "USD"));
        self.ctx.assign(
            "product",
            json!({
                "id": product.id,
                "name": product.name,
                "slug": product.slug,
                "description": product.description,
                "status": product.status,
                "status_label": product.status,
                "price_formatted": first_price,
                "is_admin": is_admin,
            }),
        );
        self.ctx.assign("variants", json!(variant_rows));
        self.ctx.assign("taxons", json!(product_taxon_rows));
        self.ctx.assign("paths", json!(taxon_rows(&db).await?));
        self.ctx.assign("errors", json!({}));
        self.ctx.render_template("products/show")
    }
}

impl ProductsController {
    async fn search(&mut self) -> Result<Response> {
        let _ = auth::load_user(&mut self.ctx).await?;
        let page = page_param(&self.ctx.params);
        let query = self.ctx.params.string("q").trim().to_string();
        let needle = query.to_lowercase();
        let products: Vec<Product> = if needle.is_empty() {
            Vec::new()
        } else {
            public_products(self.ctx.db())
                .await?
                .into_iter()
                .filter(|product| {
                    product.name.to_lowercase().contains(&needle)
                        || product.description.to_lowercase().contains(&needle)
                })
                .collect()
        };
        let lede = if query.is_empty() {
            "Search product names and descriptions.".to_string()
        } else {
            format!("Results for \"{query}\".")
        };
        assign_listing(
            &mut self.ctx,
            "Search products",
            &lede,
            &products,
            page,
            "/products/search",
            &[("q".to_string(), query.clone())],
        )
        .await?;
        self.ctx.assign("query", json!(query));
        self.ctx.assign("show_clear_search", json!(true));
        self.ctx.render_template("products/index")
    }
}
