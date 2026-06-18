//! Tests for the repository layer.
//!
//! These are integration tests that require a PostgreSQL database connection.
//! Run with: cargo test -- --ignored

use super::*;
use crate::config::DatabaseConfig;
use chrono::Utc;
use uuid::Uuid;

/// Helper to create a test repository.
/// Skips the test if database is not available.
async fn create_test_repository() -> Option<MessageRepository> {
    let config = DatabaseConfig::default();
    
    match tokio_postgres::connect(&config.connection_string, tokio_postgres::NoTls).await {
        Ok((client, connection)) => {
            // Spawn connection handler
            tokio::spawn(async move {
                let _ = connection.await;
            });
            Some(MessageRepository::new(client))
        }
        Err(_) => None, // Skip test if DB not available
    }
}

#[tokio::test]
#[ignore] // Requires PostgreSQL
async fn test_repository_setup_schema() {
    let repo = match create_test_repository().await {
        Some(r) => r,
        None => {
            println!("Skipping test: PostgreSQL not available");
            return;
        }
    };

    let result = repo.setup_schema().await;
    assert!(result.is_ok());
}

#[tokio::test]
#[ignore] // Requires PostgreSQL
async fn test_repository_create_message() {
    let repo = match create_test_repository().await {
        Some(r) => r,
        None => {
            println!("Skipping test: PostgreSQL not available");
            return;
        }
    };

    // Ensure schema exists
    repo.setup_schema().await.expect("Failed to setup schema");

    let message = Message {
        id: Uuid::new_v4(),
        username: "test_user".to_string(),
        content: "Test message".to_string(),
        created_at: Utc::now(),
    };

    let result = repo.create(&message).await;
    assert!(result.is_ok());
}

#[tokio::test]
#[ignore] // Requires PostgreSQL
async fn test_repository_find_all() {
    let repo = match create_test_repository().await {
        Some(r) => r,
        None => {
            println!("Skipping test: PostgreSQL not available");
            return;
        }
    };

    // Ensure schema exists
    repo.setup_schema().await.expect("Failed to setup schema");

    let result = repo.find_all().await;
    assert!(result.is_ok());
    
    // Should return a Vec (possibly empty)
    let messages = result.unwrap();
    // Just verify it's a valid vector
    drop(messages);
}

#[tokio::test]
#[ignore] // Requires PostgreSQL
async fn test_repository_create_and_find() {
    let repo = match create_test_repository().await {
        Some(r) => r,
        None => {
            println!("Skipping test: PostgreSQL not available");
            return;
        }
    };

    // Ensure schema exists
    repo.setup_schema().await.expect("Failed to setup schema");

    // Create a test message
    let message = Message {
        id: Uuid::new_v4(),
        username: "integration_test".to_string(),
        content: "Integration test message".to_string(),
        created_at: Utc::now(),
    };

    repo.create(&message).await.expect("Failed to create message");

    // Fetch all messages
    let messages = repo.find_all().await.expect("Failed to fetch messages");
    
    // Verify our message is in the list
    let found = messages.iter().find(|m| m.id == message.id);
    assert!(found.is_some());
    
    let found = found.unwrap();
    assert_eq!(found.username, "integration_test");
    assert_eq!(found.content, "Integration test message");
}
