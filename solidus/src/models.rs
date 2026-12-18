//! Storefront models, integer-cent money, order state and validators.

use chrono::{DateTime, Utc};
use iron::prelude::*;
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct User {
    pub id: Option<i64>,
    pub email: String,
    pub password_digest: String,
    pub first_name: String,
    pub last_name: String,
    pub admin: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl User {
    pub fn validate_fields(&self) -> Vec<(String, String)> {
        let mut errors = Vec::new();
        if !looks_like_email(self.email.trim()) {
            errors.push(("email".into(), "is not a valid address".into()));
        }
        if self.first_name.trim().is_empty() {
            errors.push(("first_name".into(), "can't be blank".into()));
        }
        if self.last_name.trim().is_empty() {
            errors.push(("last_name".into(), "can't be blank".into()));
        }
        errors
    }

    pub fn display_name(&self) -> String {
        let name = format!("{} {}", self.first_name.trim(), self.last_name.trim());
        if name.trim().is_empty() {
            self.email.clone()
        } else {
            name.trim().to_string()
        }
    }
}

pub fn validate_password(password: &str, confirmation: &str) -> Vec<(String, String)> {
    let mut errors = Vec::new();
    if password.chars().count() < 8 {
        errors.push((
            "password".into(),
            "is too short (minimum is 8 characters)".into(),
        ));
    }
    if password != confirmation {
        errors.push((
            "password_confirmation".into(),
            "does not match password".into(),
        ));
    }
    errors
}

pub fn looks_like_email(email: &str) -> bool {
    let mut parts = email.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && domain.contains('.')
        && !email.chars().any(char::is_whitespace)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Product {
    pub id: Option<i64>,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub available_on: Option<String>,
    pub discontinue_on: Option<String>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

impl Product {
    pub fn validate_fields(&self) -> Vec<(String, String)> {
        let mut errors = Vec::new();
        let name = self.name.trim();
        if name.is_empty() {
            errors.push(("name".into(), "can't be blank".into()));
        } else if name.chars().count() > 160 {
            errors.push(("name".into(), "is too long (maximum 160 characters)".into()));
        }
        let slug = self.slug.trim();
        if slug.is_empty() {
            errors.push(("slug".into(), "can't be blank".into()));
        } else if !valid_slug(slug) {
            errors.push((
                "slug".into(),
                "may use lower-case letters, numbers and hyphens only".into(),
            ));
        }
        if !["active", "draft", "archived"].contains(&self.status.as_str()) {
            errors.push(("status".into(), "must be active, draft or archived".into()));
        }
        for (field, value) in [
            ("available_on", self.available_on.as_deref()),
            ("discontinue_on", self.discontinue_on.as_deref()),
        ] {
            if let Some(raw) = value {
                if !raw.trim().is_empty() && parse_time(raw).is_none() {
                    errors.push((field.into(), "is not a valid date or timestamp".into()));
                }
            }
        }
        errors
    }

    pub fn is_public(&self, now: &str) -> bool {
        if self.status != "active" {
            return false;
        }
        let now = parse_time(now).unwrap_or_else(Utc::now);
        if let Some(start) = self.available_on.as_deref().and_then(parse_time) {
            if start > now {
                return false;
            }
        }
        if let Some(end) = self.discontinue_on.as_deref().and_then(parse_time) {
            if end <= now {
                return false;
            }
        }
        true
    }
}

pub fn slugify(value: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in value.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

pub fn valid_slug(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 120
        && value
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
        && !value.starts_with('-')
        && !value.ends_with('-')
        && !value.contains("--")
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

impl Variant {
    pub fn validate_fields(&self) -> Vec<(String, String)> {
        let mut errors = Vec::new();
        let sku = self.sku.trim();
        if sku.is_empty() {
            errors.push(("sku".into(), "can't be blank".into()));
        } else if sku.chars().count() > 64 {
            errors.push(("sku".into(), "is too long (maximum 64 characters)".into()));
        }
        if self.price_cents < 0 {
            errors.push(("price_cents".into(), "must be zero or more".into()));
        }
        if self.stock_count < 0 {
            errors.push(("stock_count".into(), "must be zero or more".into()));
        }
        let currency = self.currency.trim().to_uppercase();
        if currency.len() != 3 || !currency.chars().all(|ch| ch.is_ascii_uppercase()) {
            errors.push(("currency".into(), "must be a three-letter code".into()));
        }
        errors
    }

    pub fn in_stock(&self, wanted: i64) -> bool {
        !self.track_inventory || self.stock_count >= wanted
    }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderState {
    Cart,
    Address,
    Delivery,
    Payment,
    Confirm,
    Complete,
    Canceled,
}

impl OrderState {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "cart" => Some(Self::Cart),
            "address" => Some(Self::Address),
            "delivery" => Some(Self::Delivery),
            "payment" => Some(Self::Payment),
            "confirm" => Some(Self::Confirm),
            "complete" => Some(Self::Complete),
            "canceled" => Some(Self::Canceled),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cart => "cart",
            Self::Address => "address",
            Self::Delivery => "delivery",
            Self::Payment => "payment",
            Self::Confirm => "confirm",
            Self::Complete => "complete",
            Self::Canceled => "canceled",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Cart => "Cart",
            Self::Address => "Address",
            Self::Delivery => "Delivery",
            Self::Payment => "Payment",
            Self::Confirm => "Confirm",
            Self::Complete => "Complete",
            Self::Canceled => "Canceled",
        }
    }

    /// Explicit forward transition table. A state may not skip a step.
    pub fn can_advance_to(self, next: OrderState) -> bool {
        matches!(
            (self, next),
            (Self::Cart, Self::Address)
                | (Self::Address, Self::Delivery)
                | (Self::Delivery, Self::Payment)
                | (Self::Payment, Self::Confirm)
                | (Self::Confirm, Self::Complete)
        )
    }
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

impl Order {
    pub fn order_state(&self) -> OrderState {
        OrderState::parse(&self.state).unwrap_or(OrderState::Cart)
    }

    pub fn state_label(&self) -> &'static str {
        self.order_state().label()
    }

    pub fn path(&self) -> String {
        format!("/orders/{}", self.id.unwrap_or_default())
    }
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
    pub address2: String,
    pub city: String,
    pub zipcode: String,
    pub country: String,
    pub state: String,
    pub phone: String,
}

impl Address {
    pub fn validate_fields(&self) -> Vec<(String, String)> {
        let mut errors = Vec::new();
        for (field, value) in [
            ("first_name", self.first_name.as_str()),
            ("last_name", self.last_name.as_str()),
            ("address1", self.address1.as_str()),
            ("city", self.city.as_str()),
            ("zipcode", self.zipcode.as_str()),
            ("country", self.country.as_str()),
        ] {
            if value.trim().is_empty() {
                errors.push((field.into(), "can't be blank".into()));
            }
        }
        let country = self.country.trim();
        if !country.is_empty()
            && (country.len() != 2 || !country.chars().all(|c| c.is_ascii_uppercase()))
        {
            errors.push((
                "country".into(),
                "must be a two-letter code such as US or GB".into(),
            ));
        }
        errors
    }

    pub fn formatted_lines(&self) -> String {
        let mut lines = vec![
            format!("{} {}", self.first_name.trim(), self.last_name.trim()),
            self.address1.trim().to_string(),
        ];
        if !self.address2.trim().is_empty() {
            lines.push(self.address2.trim().to_string());
        }
        lines.push(format!(
            "{} {}, {}",
            self.city.trim(),
            self.state.trim(),
            self.zipcode.trim()
        ));
        if !self.country.trim().is_empty() {
            lines.push(self.country.trim().to_string());
        }
        if !self.phone.trim().is_empty() {
            lines.push(self.phone.trim().to_string());
        }
        lines.join("\n")
    }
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
    pub last4: String,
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

impl Promotion {
    pub fn validate_fields(&self) -> Vec<(String, String)> {
        let mut errors = Vec::new();
        if self.code.trim().is_empty() {
            errors.push(("code".into(), "can't be blank".into()));
        }
        match self.kind.as_str() {
            "percent" if self.value < 1 || self.value > 100 => {
                errors.push(("value".into(), "percent value must be 1 to 100".into()));
            }
            "amount" if self.value < 1 => {
                errors.push(("value".into(), "amount must be at least 1 cent".into()));
            }
            "percent" | "amount" => {}
            _ => errors.push(("kind".into(), "must be percent or amount".into())),
        }
        if let Some(limit) = self.usage_limit {
            if limit < 1 {
                errors.push(("usage_limit".into(), "must be blank or at least 1".into()));
            }
        }
        for (field, value) in [
            ("starts_at", self.starts_at.as_deref()),
            ("expires_at", self.expires_at.as_deref()),
        ] {
            if let Some(raw) = value {
                if !raw.trim().is_empty() && parse_time(raw).is_none() {
                    errors.push((field.into(), "is not a valid timestamp".into()));
                }
            }
        }
        if let (Some(start), Some(end)) = (
            self.starts_at.as_deref().and_then(parse_time),
            self.expires_at.as_deref().and_then(parse_time),
        ) {
            if end <= start {
                errors.push(("expires_at".into(), "must be after starts_at".into()));
            }
        }
        errors
    }

    /// Check whether the code can be used at `now`.
    pub fn check_usable(&self, now: &str) -> std::result::Result<(), String> {
        let now = parse_time(now).ok_or_else(|| "Current time is invalid.".to_string())?;
        if let Some(start) = self.starts_at.as_deref().and_then(parse_time) {
            if now < start {
                return Err("This promotion has not started yet.".into());
            }
        }
        if let Some(end) = self.expires_at.as_deref().and_then(parse_time) {
            if now >= end {
                return Err("This promotion has expired.".into());
            }
        }
        if let Some(limit) = self.usage_limit {
            if self.used_count >= limit {
                return Err("This promotion has reached its usage limit.".into());
            }
        }
        Ok(())
    }

    pub fn discount_for(&self, item_total_cents: i64) -> i64 {
        if item_total_cents <= 0 {
            return 0;
        }
        match self.kind.as_str() {
            "percent" => (item_total_cents * self.value.clamp(0, 100)) / 100,
            "amount" => self.value.clamp(0, item_total_cents),
            _ => 0,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct Adjustment {
    pub id: Option<i64>,
    pub order_id: i64,
    pub promotion_id: i64,
    pub label: String,
    pub amount_cents: i64,
}

/// Integer-cent money with one currency code. Never use floats for money.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Money {
    pub cents: i64,
    pub currency: String,
}

impl Money {
    pub fn new(cents: i64, currency: impl Into<String>) -> Self {
        Self {
            cents,
            currency: currency.into().to_uppercase(),
        }
    }

    pub fn format(&self) -> String {
        format_money(self.cents, &self.currency)
    }
}

pub fn format_money(cents: i64, currency: &str) -> String {
    let negative = cents < 0;
    let absolute = (cents as i128).abs();
    let units = absolute / 100;
    let fraction = absolute % 100;
    let amount = format!("{units}.{fraction:02}");
    let sign = if negative { "-" } else { "" };
    match currency.to_uppercase().as_str() {
        "USD" => format!("{sign}${amount}"),
        "GBP" => format!("{sign}£{amount}"),
        "EUR" => format!("{sign}€{amount}"),
        "" => format!("{sign}{amount}"),
        other => format!("{sign}{amount} {other}"),
    }
}

/// Flat per-country tax simplification: basis points of the discounted item
/// total. No zone tables or product tax classes.
pub fn flat_tax_bps(country: &str) -> i64 {
    match country.trim().to_uppercase().as_str() {
        "US" => 800,
        "CA" => 500,
        "GB" => 2000,
        _ => 0,
    }
}

pub fn tax_for(country: &str, discounted_item_total: i64) -> i64 {
    let base = discounted_item_total.max(0);
    (base * flat_tax_bps(country)) / 10_000
}

pub fn parse_time(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value.trim())
        .ok()
        .map(|time| time.with_timezone(&Utc))
}

pub fn push_error(errors: &mut Map<String, Value>, field: &str, message: impl Into<String>) {
    let entry = errors
        .entry(field.to_string())
        .or_insert_with(|| Value::Array(Vec::new()));
    if let Some(list) = entry.as_array_mut() {
        list.push(Value::String(message.into()));
    }
}

pub fn errors_to_value(errors: &Map<String, Value>) -> Value {
    Value::Object(errors.clone())
}

pub fn random_code(length: usize) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    (0..length)
        .map(|_| ALPHABET[rng.gen_range(0..ALPHABET.len())] as char)
        .collect()
}

pub fn generate_order_number() -> String {
    format!("ORD-{}", random_code(8))
}

pub fn generate_session_token() -> String {
    format!("guest-{}", random_code(24).to_lowercase())
}

pub fn generate_transaction_id() -> String {
    format!("fake-{}", random_code(12).to_lowercase())
}

pub fn parse_price_cents(raw: &str) -> std::result::Result<i64, String> {
    let text = raw.trim().trim_start_matches('$');
    if text.is_empty() {
        return Err("Price can't be blank. Enter an amount such as 19.95 or 1995 cents.".into());
    }
    if let Some((whole, fraction)) = text.split_once('.') {
        if fraction.is_empty()
            || fraction.len() > 2
            || !fraction.chars().all(|c| c.is_ascii_digit())
        {
            return Err("Price must have at most two decimal places.".into());
        }
        let whole: i64 = whole
            .parse()
            .map_err(|_| "Price must be a valid amount.".to_string())?;
        let mut frac = fraction.to_string();
        while frac.len() < 2 {
            frac.push('0');
        }
        let frac: i64 = frac.parse().unwrap_or(0);
        if whole < 0 {
            return Err("Price must be zero or more.".into());
        }
        Ok(whole * 100 + frac)
    } else {
        let whole: i64 = text
            .parse()
            .map_err(|_| "Price must be a valid amount.".to_string())?;
        if whole < 0 {
            return Err("Price must be zero or more.".into());
        }
        Ok(whole * 100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_formats_integer_cents_without_floats() {
        assert_eq!(Money::new(0, "USD").format(), "$0.00");
        assert_eq!(Money::new(1999, "usd").format(), "$19.99");
        assert_eq!(Money::new(500, "GBP").format(), "£5.00");
        assert_eq!(Money::new(1234, "EUR").format(), "€12.34");
        assert_eq!(Money::new(-250, "USD").format(), "-$2.50");
        assert_eq!(Money::new(1999, "CAD").format(), "19.99 CAD");
        assert_eq!(parse_price_cents("19.95").unwrap(), 1995);
        assert_eq!(parse_price_cents("20").unwrap(), 2000);
        assert_eq!(parse_price_cents("5.5").unwrap(), 550);
        assert!(parse_price_cents("1.234").is_err());
        assert!(parse_price_cents("-2").is_err());
    }

    #[test]
    fn order_state_only_moves_forward_one_step() {
        use OrderState::*;
        assert!(Cart.can_advance_to(Address));
        assert!(!Cart.can_advance_to(Delivery));
        assert!(!Cart.can_advance_to(Complete));
        assert!(Address.can_advance_to(Delivery));
        assert!(Delivery.can_advance_to(Payment));
        assert!(Payment.can_advance_to(Confirm));
        assert!(Confirm.can_advance_to(Complete));
        assert!(!Complete.can_advance_to(Cart));
        assert!(!Canceled.can_advance_to(Address));
        assert!(!Confirm.can_advance_to(Payment));
        assert!(!Complete.can_advance_to(Confirm));
    }

    #[test]
    fn promotion_checks_time_usage_and_discount() {
        let now = "2026-12-18T12:00:00Z";
        let mut promo = Promotion {
            code: "SAVE10".into(),
            kind: "percent".into(),
            value: 10,
            ..Promotion::default()
        };
        assert!(promo.check_usable(now).is_ok());
        assert_eq!(promo.discount_for(2500), 250);

        promo.starts_at = Some("2027-01-01T00:00:00Z".into());
        assert!(promo.check_usable(now).unwrap_err().contains("not started"));
        promo.starts_at = None;
        promo.expires_at = Some("2026-12-18T11:59:59Z".into());
        assert!(promo.check_usable(now).unwrap_err().contains("expired"));
        promo.expires_at = None;
        promo.usage_limit = Some(2);
        promo.used_count = 2;
        assert!(promo.check_usable(now).unwrap_err().contains("usage limit"));

        let fixed = Promotion {
            code: "FIVE".into(),
            kind: "amount".into(),
            value: 500,
            ..Promotion::default()
        };
        assert_eq!(fixed.discount_for(2500), 500);
        assert_eq!(fixed.discount_for(300), 300);
        assert!(fixed.validate_fields().is_empty());
    }

    #[test]
    fn slugs_and_tax_helpers_are_stable() {
        assert_eq!(slugify("Classic Cotton Tee!"), "classic-cotton-tee");
        assert_eq!(slugify("  --Hello  World-- "), "hello-world");
        assert!(valid_slug("classic-cotton-tee"));
        assert!(!valid_slug("Bad_Slug"));
        assert_eq!(tax_for("US", 2500), 200);
        assert_eq!(tax_for("GB", 2500), 500);
        assert_eq!(tax_for("FR", 2500), 0);
    }
}
