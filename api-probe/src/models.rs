//! Every table the three specs model, in the shape the spec gives it.
//!
//! The point is the column types: string with a limit, text, integer, bigint,
//! float, boolean, json, references and timestamps. If a type the specs name
//! has no `TableBuilder` method, the migration module fails to compile.

use iron::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

// ----- Lobsters ------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct User {
    pub id: Option<i64>,
    pub username: String,
    pub email: String,
    pub password_digest: String,
    pub about: Option<String>,
    pub karma: i64,
    pub is_admin: bool,
    pub is_moderator: bool,
    pub email_notifications: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Story {
    pub id: Option<i64>,
    pub user_id: i64,
    pub title: String,
    pub url: Option<String>,
    pub description: Option<String>,
    pub short_id: String,
    pub score: i64,
    pub upvotes: i64,
    pub downvotes: i64,
    pub comments_count: i64,
    pub hotness: f64,
    pub is_expired: bool,
    pub is_moderated: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// `accepts_nested_attributes_for :comments`, as the blog example declares it.
impl NestedAttributes for Story {
    type Child = Comment;

    fn foreign_key() -> &'static str {
        "story_id"
    }

    fn validate_child(child: &Comment) -> Validation {
        child.validate()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Comment {
    pub id: Option<i64>,
    pub story_id: i64,
    pub parent_comment_id: Option<i64>,
    pub user_id: i64,
    pub body: String,
    pub score: i64,
    pub upvotes: i64,
    pub downvotes: i64,
    pub is_deleted: bool,
    pub is_moderated: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl Comment {
    pub fn validate(&self) -> Validation {
        Validation::new()
            .presence("body", &self.body)
            .length_max("body", &self.body, 2_000)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Tag {
    pub id: Option<i64>,
    pub name: String,
    pub description: Option<String>,
    pub is_privileged: bool,
    pub hotness_mod: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Tagging {
    pub id: Option<i64>,
    pub story_id: i64,
    pub tag_id: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Vote {
    pub id: Option<i64>,
    pub user_id: i64,
    pub story_id: Option<i64>,
    pub comment_id: Option<i64>,
    pub vote: i64,
    pub reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct SavedStory {
    pub id: Option<i64>,
    pub user_id: i64,
    pub story_id: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Flag {
    pub id: Option<i64>,
    pub user_id: i64,
    pub story_id: Option<i64>,
    pub comment_id: Option<i64>,
    pub reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Invitation {
    pub id: Option<i64>,
    pub code: String,
    pub inviter_id: i64,
    pub email: Option<String>,
    pub created_at: String,
    pub accepted_at: Option<String>,
}

// ----- Solidus -------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Product {
    pub id: Option<i64>,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub available_on: Option<String>,
    pub discontinue_on: Option<String>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Variant {
    pub id: Option<i64>,
    pub product_id: i64,
    pub sku: String,
    pub price_cents: i64,
    pub currency: String,
    pub track_inventory: bool,
    pub stock_count: i64,
    pub is_master: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct OptionType {
    pub id: Option<i64>,
    pub name: String,
    pub presentation: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct OptionValue {
    pub id: Option<i64>,
    pub option_type_id: i64,
    pub name: String,
    pub presentation: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct VariantOptionValue {
    pub id: Option<i64>,
    pub variant_id: i64,
    pub option_value_id: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Taxon {
    pub id: Option<i64>,
    pub name: String,
    pub permalink: String,
    pub parent_id: Option<i64>,
    pub position: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct ProductTaxon {
    pub id: Option<i64>,
    pub product_id: i64,
    pub taxon_id: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Order {
    pub id: Option<i64>,
    pub number: String,
    pub user_id: Option<i64>,
    pub email: String,
    pub state: String,
    pub item_total_cents: i64,
    pub ship_total_cents: i64,
    pub tax_total_cents: i64,
    pub promo_total_cents: i64,
    pub total_cents: i64,
    pub currency: String,
    pub session_token: Option<String>,
    pub completed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct LineItem {
    pub id: Option<i64>,
    pub order_id: i64,
    pub variant_id: i64,
    pub quantity: i64,
    pub price_cents: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Address {
    pub id: Option<i64>,
    pub order_id: i64,
    pub kind: String,
    pub first_name: String,
    pub last_name: String,
    pub address1: String,
    pub address2: Option<String>,
    pub city: String,
    pub zipcode: String,
    pub country: String,
    pub state: String,
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct ShippingMethod {
    pub id: Option<i64>,
    pub name: String,
    pub code: String,
    pub cost_cents: i64,
    pub estimated_days: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Shipment {
    pub id: Option<i64>,
    pub order_id: i64,
    pub shipping_method_id: i64,
    pub state: String,
    pub cost_cents: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Payment {
    pub id: Option<i64>,
    pub order_id: i64,
    pub state: String,
    pub amount_cents: i64,
    pub transaction_id: Option<String>,
    pub last4: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Promotion {
    pub id: Option<i64>,
    pub code: String,
    pub kind: String,
    pub value: i64,
    pub starts_at: Option<String>,
    pub expires_at: Option<String>,
    pub usage_limit: Option<i64>,
    pub used_count: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Adjustment {
    pub id: Option<i64>,
    pub order_id: i64,
    pub promotion_id: Option<i64>,
    pub label: String,
    pub amount_cents: i64,
}

// ----- Huginn --------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Agent {
    pub id: Option<i64>,
    pub user_id: i64,
    pub kind: String,
    pub name: String,
    pub options: Value,
    pub schedule: String,
    pub next_run_at: Option<String>,
    pub last_run_at: Option<String>,
    pub last_error: Option<String>,
    pub keep_events: i64,
    pub is_disabled: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Event {
    pub id: Option<i64>,
    pub agent_id: i64,
    pub payload: Value,
    pub created_at: String,
    pub expires_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Link {
    pub id: Option<i64>,
    pub source_id: i64,
    pub receiver_id: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct AgentLog {
    pub id: Option<i64>,
    pub agent_id: i64,
    pub level: String,
    pub message: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Scenario {
    pub id: Option<i64>,
    pub name: String,
    pub description: Option<String>,
    pub is_public: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct ScenarioAgent {
    pub id: Option<i64>,
    pub scenario_id: i64,
    pub agent_id: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Run {
    pub id: Option<i64>,
    pub agent_id: i64,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub status: String,
    pub events_count: i64,
    pub error: Option<String>,
}
