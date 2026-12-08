//! The Huginn schema, one migration for the whole install.

use iron::prelude::*;

pub fn all() -> Vec<Migration> {
    vec![
        Migration::new("20261208000001", "create_huginn", create_huginn),
        Migration::new(
            "20261208000002",
            "create_agent_memories",
            create_agent_memories,
        ),
        Migration::new("20261208000003", "create_agent_claims", create_agent_claims),
    ]
}

fn create_agent_claims(schema: &mut Schema) {
    schema.create_table("agent_claims", |table| {
        table.timestamp("created_at");
        table.references("agent");
        table.string("token", 200);
        table.timestamp("expires_at");
    });
    schema.add_unique_index("agent_claims", &["agent_id"]);
}

fn create_agent_memories(schema: &mut Schema) {
    schema.create_table("agent_memories", |table| {
        table.timestamps();
        table.references("agent");
        table.string("key", 200);
        table.json("value");
    });
    schema.add_unique_index("agent_memories", &["agent_id", "key"]);
}

fn create_huginn(schema: &mut Schema) {
    schema.create_table("users", |table| {
        table.timestamps();
        table.string("email", 200);
        table.string("password_digest", 255);
        table.boolean("admin");
    });
    schema.add_unique_index("users", &["email"]);

    schema.create_table("agents", |table| {
        table.timestamps();
        table.references("user");
        table.string("kind", 40);
        table.string("name", 140);
        table.json("options");
        table.string("schedule", 20);
        table.timestamp("next_run_at");
        table.timestamp("last_run_at");
        table.text("last_error");
        table.integer("keep_events");
        table.boolean("is_disabled");
    });
    schema.add_index("agents", &["next_run_at"]);
    schema.add_index("agents", &["kind"]);

    schema.create_table("events", |table| {
        table.references("agent");
        table.json("payload");
        table.timestamp("created_at");
        table.timestamp("expires_at");
    });
    schema.add_index("events", &["agent_id"]);
    schema.add_index("events", &["created_at"]);

    schema.create_table("links", |table| {
        table.references("source");
        table.references("receiver");
    });
    schema.add_unique_index("links", &["source_id", "receiver_id"]);

    schema.create_table("agent_logs", |table| {
        table.references("agent");
        table.string("level", 20);
        table.text("message");
        table.timestamp("created_at");
    });
    schema.add_index("agent_logs", &["agent_id"]);

    schema.create_table("scenarios", |table| {
        table.string("name", 140);
        table.text("description");
        table.boolean("is_public");
    });

    schema.create_table("scenario_agents", |table| {
        table.references("scenario");
        table.references("agent");
    });
    schema.add_unique_index("scenario_agents", &["scenario_id", "agent_id"]);

    schema.create_table("runs", |table| {
        table.references("agent");
        table.timestamp("started_at");
        table.timestamp("finished_at");
        table.string("status", 20);
        table.integer("events_count");
        table.text("error");
    });
    schema.add_index("runs", &["agent_id"]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn migrations_create_every_huginn_table() {
        let db = Database::memory();
        Migrator::new(all()).run(&db).await.unwrap();
        let tables = db.tables().await.unwrap();
        for table in [
            "users",
            "agents",
            "events",
            "links",
            "agent_logs",
            "agent_memories",
            "agent_claims",
            "scenarios",
            "scenario_agents",
            "runs",
        ] {
            assert!(tables.iter().any(|name| name == table), "missing {table}");
        }
    }
}
