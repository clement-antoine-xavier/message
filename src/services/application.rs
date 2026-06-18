//! Application service that coordinates all services.
//!
//! This is a facade that provides access to all application services
//! and manages shared state like the broadcast channel.

use std::sync::Arc;
use tokio::sync::broadcast;

use crate::config::BroadcastConfig;
use crate::errors::ApplicationResult;
use crate::repositories::MessageRepository;

use super::{MessageService, WebSocketService};

/// Application service that coordinates all services.
///
/// This is a facade that provides access to all application services
/// and manages shared state like the broadcast channel.
pub struct AppService {
    pub message: Arc<MessageService>,
    pub websocket: Arc<WebSocketService>,
    pub notifier: broadcast::Sender<String>,
}

impl AppService {
    /// Initialize all application services.
    pub fn new(
        repository: MessageRepository,
        broadcast_config: BroadcastConfig,
    ) -> Self {
        let message_service = Arc::new(MessageService::new(
            repository,
            broadcast_config.clone(),
        ));

        let notifier = message_service.create_broadcast_channel();
        let websocket_service = Arc::new(WebSocketService::new(notifier.clone()));

        Self {
            message: message_service,
            websocket: websocket_service,
            notifier,
        }
    }

    /// Set up the database schema.
    pub async fn setup_database(&self) -> ApplicationResult<()> {
        self.message.repository().setup_schema().await
    }

    /// Spawn the PostgreSQL notification listener.
    pub async fn spawn_notification_listener(&self, connection_string: String) {
        self.message
            .spawn_notification_listener(connection_string, self.notifier.clone())
            .await;
    }
}
