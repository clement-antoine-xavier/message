//! Service layer for business logic.
//!
//! This module contains the core business logic of the application.
//! Services orchestrate between repositories and controllers, handling
//! validation, business rules, and cross-cutting concerns.

#[cfg(test)]
mod tests;

pub mod application;
pub mod authentification;
pub mod authentification_middleware;
pub mod message;
pub mod websocket;

pub use application::AppService;
pub use authentification::{AuthConfig, AuthService};
pub use authentification_middleware::{auth_middleware, AuthState, AuthUser};
pub use message::MessageService;
pub use websocket::WebSocketService;
