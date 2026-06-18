//! Service for WebSocket connections.
//!
//! This service handles WebSocket connection management and message routing.

use futures::{sink::SinkExt, stream::StreamExt};
use tokio::sync::{broadcast, mpsc};
use tracing::info;

/// Service for WebSocket connections.
///
/// This service handles WebSocket connection management and message routing.
pub struct WebSocketService {
    notifier: broadcast::Sender<String>,
}

impl WebSocketService {
    /// Create a new WebSocket service with the given broadcast sender.
    pub fn new(notifier: broadcast::Sender<String>) -> Self {
        Self { notifier }
    }

    /// Handle a WebSocket connection.
    ///
    /// This method manages the WebSocket lifecycle, including:
    /// - Sending welcome messages
    /// - Forwarding broadcast notifications
    /// - Handling incoming client messages
    /// - Cleaning up on disconnect
    pub async fn handle_connection(
        &self,
        socket: axum::extract::ws::WebSocket,
        user_agent: String,
    ) {
        info!("Client '{}' connected.", user_agent);

        let (mut sender, mut receiver) = socket.split();

        // Channel for receiving messages from the broadcast channel
        let mut rx = self.notifier.subscribe();

        // Create a channel to merge broadcast messages and client messages
        let (merge_tx, mut merge_rx) = mpsc::unbounded_channel::<axum::extract::ws::Message>();

        // Clone the sender for the broadcast task
        let broadcast_tx = merge_tx.clone();

        // Spawn task to forward broadcast messages
        let broadcast_task = tokio::spawn(async move {
            while let Ok(msg) = rx.recv().await {
                if broadcast_tx
                    .send(axum::extract::ws::Message::Text(msg.into()))
                    .is_err()
                {
                    break;
                }
            }
        });

        // Spawn task to send all messages to WebSocket
        let send_task = tokio::spawn(async move {
            // Send a welcome message first
            let _ = sender
                .send(axum::extract::ws::Message::Text(
                    "Welcome! You are now subscribed to new messages.".into(),
                ))
                .await;

            while let Some(msg) = merge_rx.recv().await {
                if sender.send(msg).await.is_err() {
                    break;
                }
            }
        });

        // Handle incoming messages from the client
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                axum::extract::ws::Message::Text(text) => {
                    info!(">>> Client sent text: {text:?}");
                    // Echo back the message
                    if merge_tx
                        .send(axum::extract::ws::Message::Text(
                            format!("Echo: {text}").into(),
                        ))
                        .is_err()
                    {
                        break;
                    }
                }
                axum::extract::ws::Message::Binary(data) => {
                    info!(">>> Client sent {} bytes", data.len());
                }
                axum::extract::ws::Message::Ping(_data) => {
                    info!(">>> Client sent ping");
                    // axum automatically responds with Pong
                }
                axum::extract::ws::Message::Pong(data) => {
                    info!(">>> Client sent pong: {data:?}");
                }
                axum::extract::ws::Message::Close(frame) => {
                    info!(">>> Client sent close");
                    if let Some(axum::extract::ws::CloseFrame { code, reason }) = frame {
                        info!("Close code: {code}, reason: {reason}");
                    }
                    break;
                }
            }
        }

        // Cleanup
        broadcast_task.abort();
        send_task.abort();
        info!("WebSocket connection closed");
    }
}
