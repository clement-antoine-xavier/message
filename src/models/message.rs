//! Message domain model.
//!
//! This module defines the message entity used throughout the application.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Domain model representing a message in the system.
///
/// This is the core entity that represents a message, used internally
/// across service and repository layers.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Message {
    pub id: Uuid,
    pub username: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

impl Message {
    /// Create a new message with the given content.
    pub fn new(username: String, content: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            username,
            content,
            created_at: Utc::now(),
        }
    }
}
