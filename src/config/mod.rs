//! Application configuration.
//!
//! This module centralizes all configuration values, making them
//! easy to manage and override via environment variables.

/// Server configuration.
#[derive(Debug, Clone)]
pub struct ServerConfig {
    /// Host address to bind to.
    pub host: String,
    /// Port to listen on.
    pub port: u16,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: std::env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: std::env::var("SERVER_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(3000),
        }
    }
}

/// Database configuration.
#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    /// PostgreSQL connection string.
    pub connection_string: String,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        let connection_string = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
            "host=localhost port=5432 user=postgres password=postgres dbname=postgres".to_string()
        });
        Self { connection_string }
    }
}

/// Broadcast channel configuration.
#[derive(Debug, Clone)]
pub struct BroadcastConfig {
    /// Maximum number of messages to buffer in the broadcast channel.
    pub channel_capacity: usize,
}

impl Default for BroadcastConfig {
    fn default() -> Self {
        Self {
            channel_capacity: std::env::var("BROADCAST_CAPACITY")
                .ok()
                .and_then(|c| c.parse().ok())
                .unwrap_or(100),
        }
    }
}

/// Application configuration containing all sub-configs.
#[derive(Debug, Clone)]
pub struct ApplicationConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub broadcast: BroadcastConfig,
}

impl Default for ApplicationConfig {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            database: DatabaseConfig::default(),
            broadcast: BroadcastConfig::default(),
        }
    }
}

impl ApplicationConfig {
    /// Load configuration from environment variables with defaults.
    pub fn from_env() -> Self {
        Self::default()
    }
}
