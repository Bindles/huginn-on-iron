//! One migration with every schema operation the specs use.
//!
//! The table names come from `Model::table_name()`, so the migration and the
//! models cannot disagree about a plural. The operation probe at the end
//! (`add_column` → `change_column` → `rename_column` → `remove_column` →
//! `drop_table`) is valid in that order, so the runtime test can apply it.

use iron::orm::ColumnType;
use iron::prelude::*;

use crate::models::*;

pub fn all() -> Vec<Migration> {
    vec![
        Migration::new("20261208000001", "create_probe_schema", create_schema),
        // The attachment table ships with the crate, so the probe exercises
        // the layer-5 integration rather than retyping its row.
        iron_storage::attachments::migration(),
    ]
}

fn create_schema(schema: &mut Schema) {
    // ----- Lobsters --------------------------------------------------------
    schema.create_table(&User::table_name(), |table| {
        table.timestamps();
        table.string("username", 32);
        table.string("email", 255);
        table.string("password_digest", 255);
        table.text("about");
        table.integer("karma");
        table.boolean("is_admin");
        table.boolean("is_moderator");
        table.boolean("email_notifications");
    });
    schema.create_table(&Story::table_name(), |table| {
        table.timestamps();
        table.references("user");
        table.string("title", 140);
        table.text("url");
        table.text("description");
        table.string("short_id", 16);
        table.integer("score");
        table.integer("upvotes");
        table.integer("downvotes");
        table.integer("comments_count");
        table.float("hotness");
        table.boolean("is_expired");
        table.boolean("is_moderated");
    });
    schema.create_table(&Comment::table_name(), |table| {
        table.timestamps();
        table.references("story");
        table.bigint("parent_comment_id");
        table.references("user");
        table.text("body");
        table.integer("score");
        table.integer("upvotes");
        table.integer("downvotes");
        table.boolean("is_deleted");
        table.boolean("is_moderated");
    });
    schema.create_table(&Tag::table_name(), |table| {
        table.string("name", 64);
        table.text("description");
        table.boolean("is_privileged");
        table.integer("hotness_mod");
    });
    schema.create_table(&Tagging::table_name(), |table| {
        table.references("story");
        table.references("tag");
    });
    schema.create_table(&Vote::table_name(), |table| {
        table.references("user");
        table.bigint("story_id");
        table.bigint("comment_id");
        table.integer("vote");
        table.text("reason");
        table.timestamp("created_at");
    });
    schema.create_table(&SavedStory::table_name(), |table| {
        table.references("user");
        table.references("story");
        table.timestamp("created_at");
    });
    schema.create_table(&Flag::table_name(), |table| {
        table.references("user");
        table.bigint("story_id");
        table.bigint("comment_id");
        table.text("reason");
        table.timestamp("created_at");
    });
    schema.create_table(&Invitation::table_name(), |table| {
        table.string("code", 32);
        table.references("inviter");
        table.string("email", 255);
        table.timestamp("created_at");
        table.timestamp("accepted_at");
    });

    // ----- Solidus ---------------------------------------------------------
    schema.create_table(&Product::table_name(), |table| {
        table.timestamps();
        table.string("name", 255);
        table.string("slug", 255);
        table.text("description");
        table.timestamp("available_on");
        table.timestamp("discontinue_on");
        table.string("status", 32);
    });
    schema.create_table(&Variant::table_name(), |table| {
        table.timestamps();
        table.references("product");
        table.string("sku", 64);
        table.bigint("price_cents");
        table.string("currency", 3);
        table.boolean("track_inventory");
        table.integer("stock_count");
        table.boolean("is_master");
    });
    schema.create_table(&OptionType::table_name(), |table| {
        table.string("name", 64);
        table.string("presentation", 64);
    });
    schema.create_table(&OptionValue::table_name(), |table| {
        table.references("option_type");
        table.string("name", 64);
        table.string("presentation", 64);
    });
    schema.create_table(&VariantOptionValue::table_name(), |table| {
        table.references("variant");
        table.references("option_value");
    });
    schema.create_table(&Taxon::table_name(), |table| {
        table.string("name", 64);
        table.string("permalink", 128);
        table.bigint("parent_id");
        table.integer("position");
    });
    schema.create_table(&ProductTaxon::table_name(), |table| {
        table.references("product");
        table.references("taxon");
    });
    schema.create_table(&Order::table_name(), |table| {
        table.timestamps();
        table.string("number", 32);
        table.bigint("user_id");
        table.string("email", 255);
        table.string("state", 32);
        table.bigint("item_total_cents");
        table.bigint("ship_total_cents");
        table.bigint("tax_total_cents");
        table.bigint("promo_total_cents");
        table.bigint("total_cents");
        table.string("currency", 3);
        table.string("session_token", 64);
        table.timestamp("completed_at");
    });
    schema.create_table(&LineItem::table_name(), |table| {
        table.timestamps();
        table.references("order");
        table.references("variant");
        table.integer("quantity");
        table.bigint("price_cents");
    });
    schema.create_table(&Address::table_name(), |table| {
        table.references("order");
        table.string("kind", 16);
        table.string("first_name", 64);
        table.string("last_name", 64);
        table.string("address1", 255);
        table.string("address2", 255);
        table.string("city", 64);
        table.string("zipcode", 32);
        table.string("country", 64);
        table.string("state", 64);
        table.string("phone", 32);
    });
    schema.create_table(&ShippingMethod::table_name(), |table| {
        table.string("name", 64);
        table.string("code", 32);
        table.bigint("cost_cents");
        table.integer("estimated_days");
    });
    schema.create_table(&Shipment::table_name(), |table| {
        table.references("order");
        table.references("shipping_method");
        table.string("state", 32);
        table.bigint("cost_cents");
    });
    schema.create_table(&Payment::table_name(), |table| {
        table.references("order");
        table.string("state", 32);
        table.bigint("amount_cents");
        table.string("transaction_id", 64);
        table.string("last4", 4);
    });
    schema.create_table(&Promotion::table_name(), |table| {
        table.string("code", 64);
        table.string("kind", 16);
        table.integer("value");
        table.timestamp("starts_at");
        table.timestamp("expires_at");
        table.integer("usage_limit");
        table.integer("used_count");
    });
    schema.create_table(&Adjustment::table_name(), |table| {
        table.references("order");
        table.bigint("promotion_id");
        table.string("label", 64);
        table.bigint("amount_cents");
    });

    // ----- Huginn ----------------------------------------------------------
    schema.create_table(&Agent::table_name(), |table| {
        table.timestamps();
        table.references("user");
        table.string("kind", 32);
        table.string("name", 128);
        table.json("options");
        table.string("schedule", 32);
        table.timestamp("next_run_at");
        table.timestamp("last_run_at");
        table.text("last_error");
        table.integer("keep_events");
        table.boolean("is_disabled");
    });
    schema.create_table(&Event::table_name(), |table| {
        table.references("agent");
        table.json("payload");
        table.timestamp("created_at");
        table.timestamp("expires_at");
    });
    schema.create_table(&Link::table_name(), |table| {
        table.references("source");
        table.references("receiver");
    });
    schema.create_table(&AgentLog::table_name(), |table| {
        table.references("agent");
        table.string("level", 16);
        table.text("message");
        table.timestamp("created_at");
    });
    schema.create_table(&Scenario::table_name(), |table| {
        table.string("name", 128);
        table.text("description");
        table.boolean("is_public");
    });
    schema.create_table(&ScenarioAgent::table_name(), |table| {
        table.references("scenario");
        table.references("agent");
    });
    schema.create_table(&Run::table_name(), |table| {
        table.references("agent");
        table.timestamp("started_at");
        table.timestamp("finished_at");
        table.string("status", 16);
        table.integer("events_count");
        table.text("error");
    });

    // ----- indexes ---------------------------------------------------------
    schema.add_unique_index(&User::table_name(), &["username"]);
    schema.add_unique_index(&User::table_name(), &["email"]);
    schema.add_unique_index(&Story::table_name(), &["short_id"]);
    schema.add_index(&Story::table_name(), &["hotness"]);
    schema.add_index(&Story::table_name(), &["created_at"]);
    schema.add_index(&Story::table_name(), &["user_id"]);
    schema.add_index(&Comment::table_name(), &["story_id"]);
    schema.add_unique_index(&Tag::table_name(), &["name"]);
    schema.add_unique_index(&Tagging::table_name(), &["story_id", "tag_id"]);
    schema.add_unique_index(&Vote::table_name(), &["user_id", "story_id"]);
    schema.add_unique_index(&Vote::table_name(), &["user_id", "comment_id"]);
    schema.add_unique_index(&SavedStory::table_name(), &["user_id", "story_id"]);
    schema.add_unique_index(&Product::table_name(), &["slug"]);
    schema.add_unique_index(&Variant::table_name(), &["sku"]);
    schema.add_unique_index(&Order::table_name(), &["number"]);
    schema.add_unique_index(&Promotion::table_name(), &["code"]);
    schema.add_unique_index(&Agent::table_name(), &["name"]);
    schema.add_unique_index(&ScenarioAgent::table_name(), &["scenario_id", "agent_id"]);

    // ----- every schema operation the specs name ---------------------------
    schema.create_table("probe_ops", |table| {
        table.text("name");
    });
    schema.add_index("probe_ops", &["name"]);
    schema.add_column("probe_ops", "count", ColumnType::Integer);
    schema.change_column("probe_ops", "count", ColumnType::BigInt);
    schema.rename_column("probe_ops", "count", "total");
    schema.remove_column("probe_ops", "total");
    schema.drop_table("probe_ops");

    // The operation list is what the migrator applies; read it once so the
    // accessor is part of the compiled surface.
    let _ = schema.operations().len();
}
