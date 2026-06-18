//! Centralized error handling for the application.
//!
//! This module defines application-specific error types and conversion
//! traits for consistent error handling across all layers.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

/// Application-wide result type alias.
pub type ApplicationResult<T> = Result<T, ApplicationError>;

/// Central application error type.
///
/// This enum categorizes all possible errors in the application,
/// making it easy to handle them consistently and convert to HTTP responses.
#[derive(Debug)]
pub enum ApplicationError {
    /// Database operation failed.
    Database(String),
    /// Validation or input error.
    Validation(String),
}

impl std::fmt::Display for ApplicationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApplicationError::Database(msg) => write!(f, "Database error: {}", msg),
            ApplicationError::Validation(msg) => write!(f, "Validation error: {}", msg),
        }
    }
}

impl std::error::Error for ApplicationError {}

impl IntoResponse for ApplicationError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApplicationError::Database(msg) => {
                tracing::error!("Database error: {}", msg);
                (StatusCode::INTERNAL_SERVER_ERROR, msg)
            }
            ApplicationError::Validation(msg) => {
                tracing::warn!("Validation error: {}", msg);
                (StatusCode::BAD_REQUEST, msg)
            }
        };

        (status, message).into_response()
    }
}

/// Extension trait for converting postgres errors to ApplicationError.
pub trait DatabaseErrorExt<T> {
    fn map_db_error(self, context: &str) -> Result<T, ApplicationError>;
}

impl<T> DatabaseErrorExt<T> for Result<T, tokio_postgres::Error> {
    fn map_db_error(self, context: &str) -> Result<T, ApplicationError> {
        self.map_err(|e| ApplicationError::Database(format!("{}: {}", context, e)))
    }
}
