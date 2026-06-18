//! Controller layer for HTTP request handling.
//!
//! This module contains thin controllers that handle HTTP-specific concerns:
//! - Request extraction and validation triggering
//! - Authentication/context reading
//! - Status code selection
//! - Response formatting
//!
//! Controllers delegate all business logic to services.

pub mod auth;
pub mod message;
pub mod websocket;

use std::sync::Arc;

use crate::services::{AppService, AuthService};

pub use auth::AuthController;
pub use message::MessageController;
pub use websocket::WebSocketController;

/// Application controller that provides access to all controllers.
///
/// This is a facade that holds all controllers and provides
/// convenient access for route registration.
pub struct AppController {
    pub auth: AuthController,
    pub message: MessageController,
    pub websocket: WebSocketController,
}

impl AppController {
    /// Create all controllers with the given service.
    pub fn new(
        service: Arc<AppService>,
        auth_service: Arc<AuthService>,
    ) -> Self {
        Self {
            auth: AuthController::new(auth_service),
            message: MessageController::new(service.clone()),
            websocket: WebSocketController::new(service.clone()),
        }
    }
}
