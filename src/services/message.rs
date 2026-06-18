//! Service for message operations.
//!
//! This module contains the business logic for managing messages,
//! including validation, creation, and real-time notification handling.

use tokio::sync::broadcast;
use tokio_postgres::{AsyncMessage, NoTls};
use tracing::{error, info, warn};

use crate::config::BroadcastConfig;
use crate::errors::{ApplicationError, ApplicationResult};
use crate::models::Message;
use crate::repositories::MessageRepository;

/// Service for message operations.
///
/// This service contains the business logic for managing messages,
/// including validation, creation, and real-time notification handling.
pub struct MessageService {
    repository: MessageRepository,
    broadcast_config: BroadcastConfig,
}

impl MessageService {
    /// Create a new message service with the given repository.
    pub fn new(repository: MessageRepository, broadcast_config: BroadcastConfig) -> Self {
        Self {
            repository,
            broadcast_config,
        }
    }

    /// Get a reference to the underlying repository.
    pub fn repository(&self) -> &MessageRepository {
        &self.repository
    }

    /// Fetch all messages.
    pub async fn list_all_messages(&self) -> ApplicationResult<Vec<Message>> {
        self.repository.find_all().await
    }

    /// Create a new message with the authenticated user's username.
    ///
    /// This method validates the content, creates the message in the database,
    /// and returns the created message.
    pub async fn create_message_with_username(
        &self,
        username: String,
        content: String,
    ) -> ApplicationResult<Message> {
        // Validate content
        if content.trim().is_empty() {
            return Err(ApplicationError::Validation("Content cannot be empty".to_string()));
        }
        if content.len() > 10000 {
            return Err(ApplicationError::Validation("Content cannot exceed 10000 characters".to_string()));
        }

        // Create the message
        let message = Message::new(username, content);
        self.repository.create(&message).await?;

        Ok(message)
    }

    /// Create a broadcast channel for real-time notifications.
    ///
    /// Returns the sender that can be used to broadcast messages.
    pub fn create_broadcast_channel(&self) -> broadcast::Sender<String> {
        let (sender, _) = broadcast::channel(self.broadcast_config.channel_capacity);
        sender
    }

    /// Spawn a task that listens for PostgreSQL notifications and broadcasts them.
    ///
    /// This method connects to PostgreSQL, subscribes to the notification channel,
    /// and forwards any notifications to the broadcast sender.
    pub async fn spawn_notification_listener(
        &self,
        connection_string: String,
        notifier: broadcast::Sender<String>,
    ) {
        tokio::spawn(async move {
            Self::listen_for_notifications(connection_string, notifier).await;
        });
    }

    /// Internal method to handle PostgreSQL LISTEN loop.
    async fn listen_for_notifications(
        connection_string: String,
        notifier: broadcast::Sender<String>,
    ) {
        // Create a new connection specifically for listening
        let (listener_client, mut connection) = tokio_postgres::connect(
            &connection_string,
            NoTls,
        )
        .await
        .expect("Failed to connect to PostgreSQL for notifications");

        // Subscribe to the channel
        match listener_client.execute("LISTEN new_message", &[]).await {
            Ok(_) => info!("Subscribed to PostgreSQL channel: new_message"),
            Err(e) => {
                error!("Failed to subscribe to PostgreSQL channel: {}", e);
                return;
            }
        }

        // Use poll_message to listen for notifications
        loop {
            match futures::future::poll_fn(|cx| connection.poll_message(cx)).await {
                Some(Ok(AsyncMessage::Notification(notif))) => {
                    info!(
                        "Received PostgreSQL notification on channel: {}",
                        notif.channel()
                    );

                    let payload = notif.payload();
                    info!("Notification payload: {}", payload);

                    // Try to parse the payload as JSON
                    match serde_json::from_str::<Message>(payload) {
                        Ok(message) => {
                            if let Ok(json) = serde_json::to_string(&message) {
                                let _ = notifier.send(json);
                            }
                        }
                        Err(_) => {
                            warn!("Could not parse notification payload as Message");
                        }
                    }
                }
                Some(Ok(AsyncMessage::Notice(notice))) => {
                    info!("Notice: {}", notice.message());
                }
                Some(Err(e)) => {
                    error!("Error polling PostgreSQL messages: {}", e);
                    break;
                }
                None => {
                    warn!("Connection closed");
                    break;
                }
                _ => {}
            }
        }
    }
}
