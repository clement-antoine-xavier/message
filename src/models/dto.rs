//! Data Transfer Objects (DTOs) for API requests and responses.
//!
//! DTOs are used to separate the transport layer concerns from domain models.
//! They can have different validation rules and serialization formats.

use serde::Deserialize;

/// Request DTO for creating a new message.
///
/// This DTO is used to deserialize incoming HTTP requests.
/// Note: username is now derived from JWT authentication.
#[derive(Deserialize, Debug)]
pub struct CreateMessageRequest {
    pub content: String,
}
