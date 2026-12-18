//! Solidus storefront on iron: catalog, cart, promotions, checkout and admin.

pub mod auth;
pub mod controllers;
pub mod migrations;
pub mod models;
pub mod routes;
pub mod services;

use std::path::PathBuf;

use iron::prelude::*;

use crate::models::{
    OptionType, OptionValue, Product, ProductTaxon, Promotion, ShippingMethod, Taxon, Variant,
    VariantOptionValue,
};

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn build() -> Result<Application> {
    let config = Config::from_env("storefront")
        .with_views(root().join("views"))
        .with_public(root().join("public"))
        .with_storage_path(root().join("storage"));
    let config = if config.sqlite_path.is_none() && config.database_path.is_none() {
        config.with_database(root().join("db/development.json"))
    } else {
        config
    };
    build_with(config)
}

pub fn build_in_memory(environment: Environment) -> Result<Application> {
    let config = Config::new("storefront")
        .with_environment(environment)
        .with_views(root().join("views"))
        .with_public(root().join("public"));
    build_with(config)
}

pub fn build_with(config: Config) -> Result<Application> {
    let mut app = Application::with_config(config)?;
    app.add_migrations(migrations::all());
    routes::draw(&mut app);
    Ok(app)
}

/// Apply migrations and seed the starter catalog when products is empty.
/// There is no seeded user: the first sign-up becomes the admin.
pub async fn prepare(app: &Application) -> Result<()> {
    app.migrate().await?;
    seed_catalog(app).await
}

pub async fn seed_catalog(app: &Application) -> Result<()> {
    let db = app.database();
    if Product::count(db).await? > 0 {
        return Ok(());
    }
    let now = iron::time::now_rfc3339();

    let mut clothing = Taxon {
        name: "Clothing".into(),
        permalink: "clothing".into(),
        parent_id: None,
        position: 1,
        ..Taxon::default()
    };
    clothing.save(db).await?;
    let mut accessories = Taxon {
        name: "Accessories".into(),
        permalink: "accessories".into(),
        parent_id: None,
        position: 2,
        ..Taxon::default()
    };
    accessories.save(db).await?;

    let mut size = OptionType {
        name: "size".into(),
        presentation: "Size".into(),
        ..OptionType::default()
    };
    size.save(db).await?;
    let mut color = OptionType {
        name: "color".into(),
        presentation: "Color".into(),
        ..OptionType::default()
    };
    color.save(db).await?;

    let size_type = size.id.unwrap_or_default();
    let color_type = color.id.unwrap_or_default();
    let mut size_values = Vec::new();
    for name in ["s", "m", "l"] {
        let mut value = OptionValue {
            option_type_id: size_type,
            name: name.into(),
            presentation: name.to_uppercase(),
            ..OptionValue::default()
        };
        value.save(db).await?;
        size_values.push(value);
    }
    let mut color_values = Vec::new();
    for name in ["natural", "black"] {
        let mut value = OptionValue {
            option_type_id: color_type,
            name: name.into(),
            presentation: {
                let mut chars = name.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                    None => String::new(),
                }
            },
            ..OptionValue::default()
        };
        value.save(db).await?;
        color_values.push(value);
    }

    let clothing_id = clothing.id.unwrap_or_default();
    let accessories_id = accessories.id.unwrap_or_default();

    // Product 1: three size variants.
    let mut tee = Product {
        name: "Classic Cotton Tee".into(),
        slug: "classic-cotton-tee".into(),
        description: "A soft 100% cotton T-shirt cut for everyday wear.".into(),
        status: "active".into(),
        created_at: now.clone(),
        updated_at: now.clone(),
        ..Product::default()
    };
    tee.save(db).await?;
    let tee_id = tee.id.unwrap_or_default();
    ProductTaxon {
        product_id: tee_id,
        taxon_id: clothing_id,
        ..ProductTaxon::default()
    }
    .save(db)
    .await?;
    for (size_value, sku) in [(0_usize, "TEE-S"), (1, "TEE-M")] {
        let mut variant = Variant {
            product_id: tee_id,
            sku: sku.into(),
            price_cents: 2500,
            currency: "USD".into(),
            track_inventory: true,
            stock_count: [10, 8][size_value],
            is_master: size_value == 0,
            created_at: now.clone(),
            updated_at: now.clone(),
            ..Variant::default()
        };
        variant.save(db).await?;
        VariantOptionValue {
            variant_id: variant.id.unwrap_or_default(),
            option_value_id: size_values[size_value].id.unwrap_or_default(),
            ..VariantOptionValue::default()
        }
        .save(db)
        .await?;
    }

    // Product 2: two color variants.
    let mut tote = Product {
        name: "Canvas Tote Bag".into(),
        slug: "canvas-tote-bag".into(),
        description: "A sturdy canvas bag for groceries, books and laptops.".into(),
        status: "active".into(),
        created_at: now.clone(),
        updated_at: now.clone(),
        ..Product::default()
    };
    tote.save(db).await?;
    let tote_id = tote.id.unwrap_or_default();
    ProductTaxon {
        product_id: tote_id,
        taxon_id: accessories_id,
        ..ProductTaxon::default()
    }
    .save(db)
    .await?;
    for (index, (sku, color_value)) in [("TOTE-N", 0), ("TOTE-B", 1)].into_iter().enumerate() {
        let _ = index;
        let mut variant = Variant {
            product_id: tote_id,
            sku: sku.into(),
            price_cents: 1800,
            currency: "USD".into(),
            track_inventory: true,
            stock_count: [12, 6][color_value],
            is_master: color_value == 0,
            created_at: now.clone(),
            updated_at: now.clone(),
            ..Variant::default()
        };
        variant.save(db).await?;
        VariantOptionValue {
            variant_id: variant.id.unwrap_or_default(),
            option_value_id: color_values[color_value].id.unwrap_or_default(),
            ..VariantOptionValue::default()
        }
        .save(db)
        .await?;
    }

    // Product 3: two size variants, in clothing.
    let mut hoodie = Product {
        name: "Everyday Hoodie".into(),
        slug: "everyday-hoodie".into(),
        description: "A midweight fleece hoodie with a roomy front pocket.".into(),
        status: "active".into(),
        created_at: now.clone(),
        updated_at: now.clone(),
        ..Product::default()
    };
    hoodie.save(db).await?;
    let hoodie_id = hoodie.id.unwrap_or_default();
    ProductTaxon {
        product_id: hoodie_id,
        taxon_id: clothing_id,
        ..ProductTaxon::default()
    }
    .save(db)
    .await?;
    for (index, (sku, size_value)) in [("HOOD-M", 1), ("HOOD-L", 2)].into_iter().enumerate() {
        let _ = index;
        let mut variant = Variant {
            product_id: hoodie_id,
            sku: sku.into(),
            price_cents: 4800,
            currency: "USD".into(),
            track_inventory: true,
            stock_count: [7, 4][index],
            is_master: index == 0,
            created_at: now.clone(),
            updated_at: now.clone(),
            ..Variant::default()
        };
        variant.save(db).await?;
        VariantOptionValue {
            variant_id: variant.id.unwrap_or_default(),
            option_value_id: size_values[size_value].id.unwrap_or_default(),
            ..VariantOptionValue::default()
        }
        .save(db)
        .await?;
    }

    for (name, code, cost, days) in [
        ("Standard shipping (3-5 days)", "standard", 500_i64, 5_i64),
        ("Express shipping (1-2 days)", "express", 1200, 2),
    ] {
        ShippingMethod {
            name: name.into(),
            code: code.into(),
            cost_cents: cost,
            estimated_days: days,
            ..ShippingMethod::default()
        }
        .save(db)
        .await?;
    }

    // A demo code so a fresh storefront can try promotions at once.
    Promotion {
        code: "WELCOME10".into(),
        kind: "percent".into(),
        value: 10,
        usage_limit: Some(100),
        ..Promotion::default()
    }
    .save(db)
    .await?;
    Ok(())
}
