//! The Lobsters schema, one migration for the whole install.

use iron::prelude::*;

pub fn all() -> Vec<Migration> {
    vec![Migration::new(
        "20261218000001",
        "create_lobsters",
        create_lobsters,
    )]
}

fn create_lobsters(schema: &mut Schema) {
    schema.create_table("users", |table| {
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
    schema.add_unique_index("users", &["username"]);
    schema.add_unique_index("users", &["email"]);

    schema.create_table("stories", |table| {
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
    schema.add_unique_index("stories", &["short_id"]);
    schema.add_index("stories", &["hotness"]);
    schema.add_index("stories", &["created_at"]);
    schema.add_index("stories", &["user_id"]);

    schema.create_table("comments", |table| {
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
    schema.add_index("comments", &["story_id"]);
    schema.add_index("comments", &["user_id"]);

    schema.create_table("tags", |table| {
        table.string("name", 24);
        table.text("description");
        table.boolean("is_privileged");
        table.integer("hotness_mod");
    });
    schema.add_unique_index("tags", &["name"]);

    schema.create_table("taggings", |table| {
        table.references("story");
        table.references("tag");
    });
    schema.add_unique_index("taggings", &["story_id", "tag_id"]);
    schema.add_index("taggings", &["tag_id"]);

    schema.create_table("votes", |table| {
        table.references("user");
        table.bigint("story_id");
        table.bigint("comment_id");
        table.integer("vote");
        table.text("reason");
        table.timestamp("created_at");
    });
    schema.add_unique_index("votes", &["user_id", "story_id"]);
    schema.add_unique_index("votes", &["user_id", "comment_id"]);

    schema.create_table("saved_stories", |table| {
        table.references("user");
        table.references("story");
        table.timestamp("created_at");
    });
    schema.add_unique_index("saved_stories", &["user_id", "story_id"]);

    schema.create_table("flags", |table| {
        table.references("user");
        table.bigint("story_id");
        table.bigint("comment_id");
        table.text("reason");
        table.timestamp("created_at");
    });
    schema.add_index("flags", &["story_id"]);
    schema.add_index("flags", &["comment_id"]);

    schema.create_table("invitations", |table| {
        table.string("code", 32);
        table.references("inviter");
        table.string("email", 255);
        table.timestamp("created_at");
        table.timestamp("accepted_at");
    });
    schema.add_unique_index("invitations", &["code"]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn migrations_create_every_lobsters_table() {
        let db = Database::memory();
        Migrator::new(all()).run(&db).await.unwrap();
        let tables = db.tables().await.unwrap();
        for table in [
            "users",
            "stories",
            "comments",
            "tags",
            "taggings",
            "votes",
            "saved_stories",
            "flags",
            "invitations",
        ] {
            assert!(tables.iter().any(|name| name == table), "missing {table}");
        }
    }

    #[tokio::test]
    async fn the_schema_and_nullable_unique_indexes_work_on_sqlite() {
        let db = Database::sqlite_memory().unwrap();
        Migrator::new(all()).run(&db).await.unwrap();
        // A story vote and a comment vote both leave one unique key null.
        for (story_id, comment_id) in [(Some(1_i64), None), (None, Some(1_i64))] {
            let mut vote = crate::models::Vote {
                user_id: 1,
                story_id,
                comment_id,
                vote: 1,
                created_at: iron::time::now_rfc3339(),
                ..Default::default()
            };
            vote.save(&db).await.unwrap();
        }
        assert_eq!(crate::models::Vote::count(&db).await.unwrap(), 2);
    }
}
