//! Controller for message operations.
//!
//! This controller handles HTTP requests related to messages,
//! delegating business logic to the MessageService.

use axum::{http::StatusCode, Json};
use std::sync::Arc;

use crate::errors::ApplicationError;
use crate::models::Message as DomainMessage;
use crate::services::AppService;

/// Controller for message operations.
///
/// This controller handles HTTP requests related to messages,
/// delegating business logic to the MessageService.
pub struct MessageController {
    service: Arc<AppService>,
}

impl MessageController {
    /// Create a new message controller with the given service.
    pub fn new(service: Arc<AppService>) -> Self {
        Self { service }
    }

    /// Handle GET / - List all messages.
    ///
    /// Returns a JSON array of messages or an error response.
    pub async fn list_messages(&self) -> (StatusCode, Json<Vec<DomainMessage>>) {
        match self.service.message.list_all_messages().await {
            Ok(messages) => (StatusCode::OK, Json(messages)),
            Err(_) => {
                // Error is already logged by the service layer
                // Return empty array with 500 status
                (StatusCode::INTERNAL_SERVER_ERROR, Json(vec![]))
            }
        }
    }

    /// Handle POST / - Create a new message.
    ///
    /// Creates a message from the request body and broadcasts it
    /// to all connected WebSocket clients.
    pub async fn create_message(
        &self,
        username: String,
        content: String,
    ) -> Result<(StatusCode, Json<DomainMessage>), ApplicationError> {
        // Validate content
        if content.trim().is_empty() {
            return Err(ApplicationError::Validation("Content cannot be empty".to_string()));
        }
        if content.len() > 10000 {
            return Err(ApplicationError::Validation("Content cannot exceed 10000 characters".to_string()));
        }

        // Create the message via service layer
        let message = self.service.message.create_message_with_username(
            username,
            content,
        ).await?;

        // Broadcast to all WebSocket clients
        if let Ok(json) = serde_json::to_string(&message) {
            let _ = self.service.notifier.send(json);
        }

        Ok((StatusCode::CREATED, Json(message)))
    }
}
