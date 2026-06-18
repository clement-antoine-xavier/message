//! Repository layer for user data access.
//!
//! This module handles all database operations for users,
//! using pgcrypto for password hashing.

use tokio_postgres::{Client, Row};
use tracing::info;

use crate::errors::{ApplicationResult, DatabaseErrorExt};
use crate::models::User;

/// Repository for user operations.
pub struct UserRepository {
    client: Client,
}

impl UserRepository {
    /// Create a new user repository.
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    /// Find a user by username.
    pub async fn find_by_username(&self, username: &str) -> ApplicationResult<Option<User>> {
        let query = r#"
            SELECT id, username, password_hash, created_at 
            FROM users 
            WHERE username = $1
        "#;

        let row = self
            .client
            .query_opt(query, &[&username])
            .await
            .map_db_error("Failed to find user by username")?;

        Ok(row.map(|r| Self::row_to_user(&r)))
    }

    /// Create a new user in the database.
    /// Password should already be hashed using pgcrypto.
    pub async fn create(&self, user: &User) -> ApplicationResult<()> {
        let query = r#"
            INSERT INTO users (id, username, password_hash, created_at) 
            VALUES ($1, $2, $3, $4)
        "#;

        self.client
            .execute(
                query,
                &[
                    &user.id,
                    &user.username,
                    &user.password_hash,
                    &user.created_at,
                ],
            )
            .await
            .map_db_error("Failed to create user")?;

        Ok(())
    }

    /// Set up the database schema for users.
    pub async fn setup_schema(&self) -> ApplicationResult<()> {
        info!("Setting up user database schema...");

        self.create_users_table().await?;
        self.create_index().await?;

        info!("User database schema ready");
        Ok(())
    }

    /// Create the users table if it doesn't exist.
    async fn create_users_table(&self) -> ApplicationResult<()> {
        // Enable pgcrypto extension
        let enable_query = r#"
            CREATE EXTENSION IF NOT EXISTS pgcrypto
        "#;

        self.client
            .execute(enable_query, &[])
            .await
            .map_db_error("Failed to enable pgcrypto extension")?;

        info!("Enabled pgcrypto extension");

        let query = r#"
            CREATE TABLE IF NOT EXISTS users (
                id UUID PRIMARY KEY,
                username TEXT NOT NULL UNIQUE,
                password_hash TEXT NOT NULL,
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
            )
        "#;

        self.client
            .execute(query, &[])
            .await
            .map_db_error("Failed to create users table")?;

        info!("Created users table");
        Ok(())
    }

    /// Create an index for faster username lookups.
    async fn create_index(&self) -> ApplicationResult<()> {
        let query = r#"
            CREATE INDEX IF NOT EXISTS idx_users_username 
            ON users(username)
        "#;

        self.client
            .execute(query, &[])
            .await
            .map_db_error("Failed to create index")?;

        info!("Created index on username");
        Ok(())
    }

    /// Convert a database row to a domain User.
    fn row_to_user(row: &Row) -> User {
        User {
            id: row.get("id"),
            username: row.get("username"),
            password_hash: row.get("password_hash"),
            created_at: row.get("created_at"),
        }
    }
}
