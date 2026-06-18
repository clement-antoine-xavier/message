//! Controller for WebSocket connections.
//!
//! This controller handles WebSocket upgrade requests and
//! delegates connection handling to the WebSocketService.

use axum::{
    extract::ws::{WebSocket, WebSocketUpgrade},
    response::IntoResponse,
};
use axum_extra::extract::TypedHeader;
use axum_extra::headers::UserAgent;
use std::sync::Arc;

use crate::services::AppService;

/// Controller for WebSocket connections.
///
/// This controller handles WebSocket upgrade requests and
/// delegates connection handling to the WebSocketService.
pub struct WebSocketController {
    service: Arc<AppService>,
}

impl WebSocketController {
    /// Create a new WebSocket controller with the given service.
    pub fn new(service: Arc<AppService>) -> Self {
        Self { service }
    }

    /// Handle GET /ws - WebSocket upgrade.
    ///
    /// Upgrades the HTTP connection to a WebSocket and handles
    /// the bidirectional communication.
    pub async fn ws_handler(
        &self,
        ws: WebSocketUpgrade,
        user_agent: Option<TypedHeader<UserAgent>>,
    ) -> impl IntoResponse + use<> {
        let user_agent = if let Some(TypedHeader(user_agent)) = user_agent {
            user_agent.to_string()
        } else {
            String::from("Unknown client")
        };

        let service = self.service.clone();
        ws.on_upgrade(move |socket| Self::handle_socket(socket, service, user_agent))
    }

    /// Internal method to handle the WebSocket connection.
    async fn handle_socket(
        socket: WebSocket,
        service: Arc<AppService>,
        user_agent: String,
    ) {
        service.websocket.handle_connection(socket, user_agent).await;
    }
}
