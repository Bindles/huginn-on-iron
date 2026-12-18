//! The Solidus storefront schema: one migration for the whole install.

use iron::prelude::*;

pub fn all() -> Vec<Migration> {
    vec![Migration::new(
        "20261218000002",
        "create_storefront",
        create_storefront,
    )]
}

fn create_storefront(schema: &mut Schema) {
    schema.create_table("users", |table| {
        table.timestamps();
        table.string("email", 255);
        table.string("password_digest", 255);
        table.string("first_name", 80);
        table.string("last_name", 80);
        table.boolean("admin");
    });
    schema.add_unique_index("users", &["email"]);

    schema.create_table("products", |table| {
        table.timestamps();
        table.string("name", 160);
        table.string("slug", 120);
        table.text("description");
        table.timestamp("available_on");
        table.timestamp("discontinue_on");
        table.string("status", 24);
    });
    schema.add_unique_index("products", &["slug"]);
    schema.add_index("products", &["status"]);

    schema.create_table("variants", |table| {
        table.timestamps();
        table.references("product");
        table.string("sku", 64);
        table.bigint("price_cents");
        table.string("currency", 8);
        table.boolean("track_inventory");
        table.integer("stock_count");
        table.boolean("is_master");
    });
    schema.add_unique_index("variants", &["sku"]);
    schema.add_index("variants", &["product_id"]);

    schema.create_table("option_types", |table| {
        table.string("name", 64);
        table.string("presentation", 64);
    });
    schema.add_unique_index("option_types", &["name"]);

    schema.create_table("option_values", |table| {
        table.references("option_type");
        table.string("name", 64);
        table.string("presentation", 64);
    });
    schema.add_unique_index("option_values", &["option_type_id", "name"]);

    schema.create_table("variant_option_values", |table| {
        table.references("variant");
        table.references("option_value");
    });
    schema.add_unique_index("variant_option_values", &["variant_id", "option_value_id"]);

    schema.create_table("taxons", |table| {
        table.string("name", 80);
        table.string("permalink", 120);
        table.bigint("parent_id");
        table.integer("position");
    });
    schema.add_unique_index("taxons", &["permalink"]);

    schema.create_table("product_taxons", |table| {
        table.references("product");
        table.references("taxon");
    });
    schema.add_unique_index("product_taxons", &["product_id", "taxon_id"]);

    schema.create_table("orders", |table| {
        table.timestamps();
        table.string("number", 32);
        table.bigint("user_id");
        table.string("email", 255);
        table.string("state", 24);
        table.bigint("item_total_cents");
        table.bigint("ship_total_cents");
        table.bigint("tax_total_cents");
        table.bigint("promo_total_cents");
        table.bigint("total_cents");
        table.string("currency", 8);
        table.string("session_token", 80);
        table.timestamp("completed_at");
    });
    schema.add_unique_index("orders", &["number"]);
    schema.add_index("orders", &["session_token"]);
    schema.add_index("orders", &["state"]);

    schema.create_table("line_items", |table| {
        table.timestamps();
        table.references("order");
        table.references("variant");
        table.integer("quantity");
        table.bigint("price_cents");
    });
    schema.add_unique_index("line_items", &["order_id", "variant_id"]);

    schema.create_table("addresses", |table| {
        table.references("order");
        table.string("kind", 16);
        table.string("first_name", 80);
        table.string("last_name", 80);
        table.string("address1", 160);
        table.string("address2", 160);
        table.string("city", 80);
        table.string("zipcode", 24);
        table.string("country", 8);
        table.string("state", 80);
        table.string("phone", 40);
    });
    schema.add_index("addresses", &["order_id"]);

    schema.create_table("shipping_methods", |table| {
        table.string("name", 80);
        table.string("code", 40);
        table.bigint("cost_cents");
        table.integer("estimated_days");
    });
    schema.add_unique_index("shipping_methods", &["code"]);

    schema.create_table("shipments", |table| {
        table.references("order");
        table.references("shipping_method");
        table.string("state", 24);
        table.bigint("cost_cents");
    });
    schema.add_index("shipments", &["order_id"]);

    schema.create_table("payments", |table| {
        table.references("order");
        table.string("state", 24);
        table.bigint("amount_cents");
        table.string("transaction_id", 80);
        table.string("last4", 8);
    });
    schema.add_index("payments", &["order_id"]);

    schema.create_table("promotions", |table| {
        table.string("code", 64);
        table.string("kind", 16);
        table.bigint("value");
        table.timestamp("starts_at");
        table.timestamp("expires_at");
        table.bigint("usage_limit");
        table.bigint("used_count");
    });
    schema.add_unique_index("promotions", &["code"]);

    schema.create_table("adjustments", |table| {
        table.references("order");
        table.references("promotion");
        table.string("label", 120);
        table.bigint("amount_cents");
    });
    schema.add_index("adjustments", &["order_id"]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn migrations_create_every_storefront_table() {
        let db = Database::memory();
        Migrator::new(all()).run(&db).await.unwrap();
        let tables = db.tables().await.unwrap();
        for table in [
            "users",
            "products",
            "variants",
            "option_types",
            "option_values",
            "variant_option_values",
            "taxons",
            "product_taxons",
            "orders",
            "line_items",
            "addresses",
            "shipping_methods",
            "shipments",
            "payments",
            "promotions",
            "adjustments",
        ] {
            assert!(tables.iter().any(|name| name == table), "missing {table}");
        }
    }

    #[tokio::test]
    async fn the_schema_works_on_sqlite() {
        let db = Database::sqlite_memory().unwrap();
        Migrator::new(all()).run(&db).await.unwrap();
        let tables = db.tables().await.unwrap();
        assert!(tables.iter().any(|name| name == "orders"));
        assert!(tables.iter().any(|name| name == "adjustments"));
    }
}
