//! Repository for message data access.
//!
//! This module handles all database operations for messages.

use tokio_postgres::{Client, Row};
use tracing::info;

use crate::errors::{ApplicationResult, DatabaseErrorExt};
use crate::models::Message;

/// Repository for message operations.
///
/// This repository encapsulates all database interactions for messages,
/// keeping the service layer agnostic of the persistence mechanism.
pub struct MessageRepository {
    client: Client,
}

impl MessageRepository {
    /// Create a new message repository with the given database client.
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    /// Fetch all messages ordered by creation date (newest first).
    pub async fn find_all(&self) -> ApplicationResult<Vec<Message>> {
        let query = r#"
            SELECT id, username, content, created_at 
            FROM messages 
            ORDER BY created_at DESC
        "#;

        let rows = self
            .client
            .query(query, &[])
            .await
            .map_db_error("Failed to fetch messages")?;

        Ok(rows.iter().map(|row| Self::row_to_message(row)).collect())
    }

    /// Create a new message in the database.
    pub async fn create(&self, message: &Message) -> ApplicationResult<()> {
        let query = r#"
            INSERT INTO messages (id, username, content, created_at) 
            VALUES ($1, $2, $3, $4)
        "#;

        self.client
            .execute(
                query,
                &[
                    &message.id,
                    &message.username,
                    &message.content,
                    &message.created_at,
                ],
            )
            .await
            .map_db_error("Failed to create message")?;

        Ok(())
    }

    /// Set up the database schema (tables, indexes, triggers).
    ///
    /// This method is idempotent and safe to call multiple times.
    pub async fn setup_schema(&self) -> ApplicationResult<()> {
        info!("Setting up database schema...");

        self.create_messages_table().await?;
        self.create_index().await?;
        self.create_notification_function().await?;
        self.create_trigger().await?;

        info!("Database schema ready");
        Ok(())
    }

    /// Create the messages table if it doesn't exist.
    async fn create_messages_table(&self) -> ApplicationResult<()> {
        let query = r#"
            CREATE TABLE IF NOT EXISTS messages (
                id UUID PRIMARY KEY,
                username TEXT NOT NULL,
                content TEXT NOT NULL,
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
            )
        "#;

        self.client
            .execute(query, &[])
            .await
            .map_db_error("Failed to create messages table")?;

        info!("Created messages table");
        Ok(())
    }

    /// Create an index for faster ordering by creation date.
    async fn create_index(&self) -> ApplicationResult<()> {
        let query = r#"
            CREATE INDEX IF NOT EXISTS idx_messages_created_at 
            ON messages(created_at DESC)
        "#;

        self.client
            .execute(query, &[])
            .await
            .map_db_error("Failed to create index")?;

        info!("Created index on created_at");
        Ok(())
    }

    /// Create the PostgreSQL notification function.
    async fn create_notification_function(&self) -> ApplicationResult<()> {
        let query = r#"
            CREATE OR REPLACE FUNCTION notify_new_message()
            RETURNS TRIGGER AS $$
            BEGIN
                PERFORM pg_notify('new_message', row_to_json(NEW)::text);
                RETURN NEW;
            END;
            $$ LANGUAGE plpgsql
        "#;

        self.client
            .execute(query, &[])
            .await
            .map_db_error("Failed to create notification function")?;

        info!("Created notify_new_message function");
        Ok(())
    }

    /// Create the trigger for new message notifications.
    async fn create_trigger(&self) -> ApplicationResult<()> {
        // Drop old trigger if exists
        let drop_query = r#"
            DROP TRIGGER IF EXISTS trigger_notify_new_message ON messages
        "#;

        self.client
            .execute(drop_query, &[])
            .await
            .map_db_error("Failed to drop old trigger")?;

        // Create new trigger
        let create_query = r#"
            CREATE TRIGGER trigger_notify_new_message
            AFTER INSERT ON messages
            FOR EACH ROW
            EXECUTE FUNCTION notify_new_message()
        "#;

        self.client
            .execute(create_query, &[])
            .await
            .map_db_error("Failed to create trigger")?;

        info!("Created trigger_notify_new_message trigger");
        Ok(())
    }

    /// Convert a database row to a domain Message.
    fn row_to_message(row: &Row) -> Message {
        Message {
            id: row.get("id"),
            username: row.get("username"),
            content: row.get("content"),
            created_at: row.get("created_at"),
        }
    }
}
