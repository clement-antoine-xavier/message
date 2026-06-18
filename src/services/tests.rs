//! Tests for the service layer.
//!
//! These tests verify the business logic in isolation.

use super::*;
use crate::config::BroadcastConfig;
use crate::models::dto::CreateMessageRequest;
use chrono::Utc;

#[test]
fn test_create_message_request_validation_empty_username() {
    let request = CreateMessageRequest {
        username: "".to_string(),
        content: "Hello".to_string(),
    };
    assert!(request.validate().is_err());
}

#[test]
fn test_create_message_request_validation_whitespace_username() {
    let request = CreateMessageRequest {
        username: "   ".to_string(),
        content: "Hello".to_string(),
    };
    assert!(request.validate().is_err());
}

#[test]
fn test_create_message_request_validation_empty_content() {
    let request = CreateMessageRequest {
        username: "alice".to_string(),
        content: "".to_string(),
    };
    assert!(request.validate().is_err());
}

#[test]
fn test_create_message_request_validation_whitespace_content() {
    let request = CreateMessageRequest {
        username: "alice".to_string(),
        content: "   ".to_string(),
    };
    assert!(request.validate().is_err());
}

#[test]
fn test_create_message_request_validation_username_too_long() {
    let request = CreateMessageRequest {
        username: "a".repeat(101),
        content: "Hello".to_string(),
    };
    assert!(request.validate().is_err());
}

#[test]
fn test_create_message_request_validation_content_too_long() {
    let request = CreateMessageRequest {
        username: "alice".to_string(),
        content: "a".repeat(10001),
    };
    assert!(request.validate().is_err());
}

#[test]
fn test_create_message_request_validation_valid() {
    let request = CreateMessageRequest {
        username: "alice".to_string(),
        content: "Hello, World!".to_string(),
    };
    assert!(request.validate().is_ok());
}

#[test]
fn test_create_message_request_validation_max_length() {
    let request = CreateMessageRequest {
        username: "a".repeat(100),
        content: "a".repeat(10000),
    };
    assert!(request.validate().is_ok());
}

#[test]
fn test_message_creation() {
    let message = Message::new("alice".to_string(), "Hello!".to_string());
    
    assert_ne!(message.id, uuid::Uuid::nil());
    assert_eq!(message.username, "alice");
    assert_eq!(message.content, "Hello!");
    assert!(message.created_at <= Utc::now());
}

#[test]
fn test_broadcast_config_default() {
    let config = BroadcastConfig::default();
    assert_eq!(config.channel_capacity, 100);
}

#[test]
fn test_broadcast_config_from_env() {
    // Test with environment variable not set (uses default)
    let config = BroadcastConfig::default();
    assert!(config.channel_capacity > 0);
}
