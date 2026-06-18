//! Domain models and DTOs (Data Transfer Objects).
//!
//! This module defines the data structures used throughout the application,
//! separating domain entities from transport objects.

pub mod auth;
pub mod dto;
pub mod message;
pub mod user;

pub use auth::{LoginRequest, RegisterRequest, TokenResponse};
pub use message::Message;
pub use user::User;
