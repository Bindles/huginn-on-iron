//! Lobsters models: users, stories, comments, tags, votes, saves, flags and
//! invitations.
//!
//! Counters and hotness are application-maintained. The rules live here so a
//! vote, comment and moderation action all update the same columns the same
//! way.

use iron::prelude::*;
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

#[derive(Debug, Clone, Default, Serialize, Deserialize, Model)]
pub struct User {
    pub id: Option<i64>,
    pub username: String,
    pub email: String,
    pub password_digest: String,
    pub about: String,
    pub karma: i64,
    pub is_admin: bool,
    pub is_moderator: bool,
    pub email_notifications: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl User {
    pub fn validate_fields(&self) -> Vec<(String, String)> {
        let mut errors = Vec::new();
        let username = self.username.trim();
        if username.is_empty() {
            errors.push(("username".into(), "can't be blank".into()));
        } else if username.chars().count() < 3 || username.chars().count() > 32 {
            errors.push(("username".into(), "must be 3 to 32 characters".into()));
        } else if !username
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            errors.push((
                "username".into(),
                "may use letters, numbers, _ and - only".into(),
            ));
        }
        let email = self.email.trim();
        if email.is_empty() {
            errors.push(("email".into(), "can't be blank".into()));
        } else if !looks_like_email(email) {
            errors.push(("email".into(), "is not a valid address".into()));
        }
        if self.about.chars().count() > 2000 {
            errors.push((
                "about".into(),
                "is too long (maximum is 2000 characters)".into(),
            ));
        }
        errors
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
    let Some(local) = parts.next() else {
        return false;
    };
    let Some(domain) = parts.next() else {
        return false;
    };
    parts.next().is_none()
        && !local.is_empty()
        && !domain.is_empty()
        && domain.contains('.')
        && !email.chars().any(char::is_whitespace)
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

impl Story {
    pub const MAX_TITLE: usize = 140;

    pub fn validate_fields(&self) -> Vec<(String, String)> {
        let mut errors = Vec::new();
        let title = self.title.trim();
        if title.is_empty() {
            errors.push(("title".into(), "can't be blank".into()));
        } else if title.chars().count() > Self::MAX_TITLE {
            errors.push((
                "title".into(),
                format!("is too long (maximum is {} characters)", Self::MAX_TITLE),
            ));
        }
        let url = self.url.as_deref().unwrap_or("").trim();
        let description = self.description.as_deref().unwrap_or("").trim();
        if url.is_empty() && description.is_empty() {
            errors.push((
                "base".into(),
                "Add a link or write some text for the post.".into(),
            ));
        }
        if !url.is_empty() && !is_http_url(url) {
            errors.push(("url".into(), "must be a valid http or https URL".into()));
        }
        if description.chars().count() > 5000 {
            errors.push((
                "description".into(),
                "is too long (maximum is 5000 characters)".into(),
            ));
        }
        errors
    }

    pub fn touch(&mut self, now: &str) {
        self.updated_at = now.to_string();
    }

    pub fn path(&self) -> String {
        format!("/s/{}", self.short_id)
    }

    pub fn domain(&self) -> Option<String> {
        let url = self.url.as_deref()?.trim();
        if url.is_empty() {
            return None;
        }
        let parsed = url::Url::parse(url).ok()?;
        let host = parsed.host_str()?.trim_start_matches("www.");
        Some(host.to_string())
    }

    /// Generate a random short id that is not in the stories table yet.
    pub async fn ensure_short_id(&mut self, db: &Database) -> Result<()> {
        if !self.short_id.is_empty() {
            return Ok(());
        }
        for _ in 0..20 {
            let candidate = generate_short_id();
            let taken = Story::query(db)
                .where_eq("short_id", candidate.clone())
                .count()
                .await?
                > 0;
            if !taken {
                self.short_id = candidate;
                return Ok(());
            }
        }
        Err(Error::internal("could not allocate a unique short id"))
    }
}

pub fn is_http_url(value: &str) -> bool {
    let Ok(parsed) = url::Url::parse(value) else {
        return false;
    };
    matches!(parsed.scheme(), "http" | "https") && parsed.host_str().is_some()
}

fn generate_short_id() -> String {
    // Omit look-alike characters so a spoken short link is easy to type.
    const ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
    let mut rng = rand::thread_rng();
    (0..7)
        .map(|_| ALPHABET[rng.gen_range(0..ALPHABET.len())] as char)
        .collect()
}

/// Story hotness: score divided by age in hours plus two, raised to 1.5.
pub fn hotness_for(score: i64, created_at: &str) -> f64 {
    let now = chrono::Utc::now().timestamp() as f64;
    let created = chrono::DateTime::parse_from_rfc3339(created_at)
        .map(|time| time.timestamp() as f64)
        .unwrap_or(now);
    let age_hours = ((now - created) / 3600.0).max(0.0);
    (score as f64) / (age_hours + 2.0).powf(1.5)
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
    pub const MAX_BODY: usize = 2000;

    pub fn validate_body(&self) -> Vec<(String, String)> {
        let mut errors = Vec::new();
        let body = self.body.trim();
        if body.is_empty() {
            errors.push(("body".into(), "can't be blank".into()));
        } else if body.chars().count() > Self::MAX_BODY {
            errors.push((
                "body".into(),
                format!("is too long (maximum is {} characters)", Self::MAX_BODY),
            ));
        }
        errors
    }

    pub fn is_visible(&self) -> bool {
        !self.is_deleted && !self.is_moderated
    }

    pub fn display_body(&self) -> &str {
        if self.is_moderated {
            "[removed by a moderator]"
        } else if self.is_deleted {
            "[deleted]"
        } else {
            &self.body
        }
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

/// Add one field error to a JSON error object whose values are arrays.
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

/// Normalise one tag name. Returns `None` for an empty value.
pub fn normalize_tag_name(raw: &str) -> std::result::Result<Option<String>, String> {
    let trimmed = raw.trim().trim_start_matches('#');
    if trimmed.is_empty() {
        return Ok(None);
    }
    let name = trimmed.to_lowercase();
    if name.chars().count() > 24 {
        return Err(format!("`{trimmed}` is longer than 24 characters"));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    {
        return Err(format!(
            "`{trimmed}` is not a valid tag; use letters, numbers, - or _"
        ));
    }
    Ok(Some(name))
}

/// Accept tags separated by spaces or commas. Blank input yields no tags.
pub fn parse_tag_names(raw: &str) -> std::result::Result<Vec<String>, String> {
    let mut names: Vec<String> = Vec::new();
    for part in raw.split(|c: char| c == ',' || c.is_whitespace()) {
        if let Some(name) = normalize_tag_name(part)? {
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    if names.len() > 5 {
        return Err("use at most 5 tags".into());
    }
    Ok(names)
}

/// Turn a model's field errors into the JSON shape the shared error partial.
pub fn validation_errors(pairs: Vec<(String, String)>) -> Value {
    let mut map = Map::new();
    for (field, message) in pairs {
        push_error(&mut map, &field, message);
    }
    errors_to_value(&map)
}

pub fn empty_errors() -> Value {
    json!({})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_are_normalised_and_deduplicated() {
        let tags = parse_tag_names("Rust, rust  web #news").unwrap();
        assert_eq!(tags, vec!["rust", "web", "news"]);
        assert!(parse_tag_names("bad!tag").is_err());
        assert_eq!(parse_tag_names("  , ").unwrap(), Vec::<String>::new());
    }

    #[test]
    fn stories_need_a_title_and_a_link_or_text() {
        let mut story = Story {
            title: "Hello".into(),
            ..Story::default()
        };
        assert!(story
            .validate_fields()
            .iter()
            .any(|(field, _)| field == "base"));
        story.url = Some("https://example.com/a".into());
        assert!(story.validate_fields().is_empty());
        story.url = Some("ftp://example.com/a".into());
        assert!(story
            .validate_fields()
            .iter()
            .any(|(field, _)| field == "url"));
    }

    #[test]
    fn hotness_falls_as_a_story_ages() {
        let now = iron::time::now_rfc3339();
        let fresh = hotness_for(10, &now);
        let old_time = (chrono::Utc::now() - chrono::Duration::hours(12)).to_rfc3339();
        let old = hotness_for(10, &old_time);
        assert!(fresh > 0.0);
        assert!(old > 0.0);
        assert!(fresh > old);
    }

    #[test]
    fn passwords_need_length_and_confirmation() {
        assert!(!validate_password("short", "short").is_empty());
        assert!(!validate_password("longenough", "different").is_empty());
        assert!(validate_password("longenough", "longenough").is_empty());
    }

    #[test]
    fn deleted_comments_show_a_placeholder() {
        let mut comment = Comment {
            body: "secret".into(),
            ..Comment::default()
        };
        assert_eq!(comment.display_body(), "secret");
        comment.is_deleted = true;
        assert_eq!(comment.display_body(), "[deleted]");
    }
}
