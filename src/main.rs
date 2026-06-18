//! Message API Server
//!
//! A real-time message API built with Axum, WebSocket, and PostgreSQL LISTEN/NOTIFY.
//!
//! This is the application bootstrap module. It:
//! - Initializes logging
//! - Loads configuration
//! - Creates and wires all layers (repositories, services, controllers)
//! - Starts the HTTP server
//! - Spawns background tasks

mod config;
mod controllers;
mod errors;
mod models;
mod repositories;
mod routes;
mod services;
mod ws;

use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::{error, info};
use tracing_subscriber;

use crate::config::ApplicationConfig;
use crate::controllers::AppController;
use crate::repositories::{MessageRepository, UserRepository};
use crate::routes::build_router;
use crate::services::{AppService, AuthConfig, AuthService, AuthState};

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    info!("Starting message API server...");

    // Load configuration
    let config = ApplicationConfig::from_env();
    info!(
        "Configuration: server={}:{}, database={}",
        config.server.host, config.server.port, config.database.connection_string
    );

    // Connect to PostgreSQL (main connection)
    let (client, connection) = tokio_postgres::connect(
        &config.database.connection_string,
        tokio_postgres::NoTls,
    )
    .await
    .expect("Failed to connect to PostgreSQL");

    // Spawn the connection handler
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            error!("PostgreSQL connection error: {}", e);
        }
    });

    // Create a second connection for user repository
    let (user_client, user_connection) = tokio_postgres::connect(
        &config.database.connection_string,
        tokio_postgres::NoTls,
    )
    .await
    .expect("Failed to connect to PostgreSQL for users");

    // Spawn the user connection handler
    tokio::spawn(async move {
        if let Err(e) = user_connection.await {
            error!("PostgreSQL user connection error: {}", e);
        }
    });

    // Build the repository layer
    let message_repository = MessageRepository::new(client);
    let user_repository = Arc::new(UserRepository::new(user_client));

    // Set up database schema
    message_repository
        .setup_schema()
        .await
        .expect("Failed to set up database schema");

    user_repository
        .setup_schema()
        .await
        .expect("Failed to set up user database schema");

    // Build the service layer
    let service = Arc::new(AppService::new(
        message_repository,
        config.broadcast,
    ));

    // Build the authentication service
    let auth_config = AuthConfig::default();
    let auth_service = Arc::new(AuthService::new(
        user_repository.clone(),
        auth_config.clone(),
    ));

    // Set up services
    service
        .setup_database()
        .await
        .expect("Failed to set up database");

    // Spawn the PostgreSQL notification listener
    service
        .spawn_notification_listener(config.database.connection_string)
        .await;

    // Build the controller layer
    let controller = Arc::new(AppController::new(
        service.clone(),
        auth_service.clone(),
    ));

    // Build the auth state for middleware
    let auth_state = AuthState {
        auth_service: auth_service.clone(),
    };

    // Build the router
    let application = build_router(controller, auth_state);

    // Start the server
    let bind_address = format!("{}:{}", config.server.host, config.server.port);
    let listener = TcpListener::bind(&bind_address)
        .await
        .expect("Failed to bind to port");

    info!("Server listening on http://{}", bind_address);
    info!("WebSocket endpoint: ws://{}/ws", bind_address);

    // Start serving
    axum::serve(listener, application.into_make_service())
        .await
        .expect("Server failed to start");
}
