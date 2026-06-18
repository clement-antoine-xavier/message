//! Authentication controller.
//!
//! This controller handles HTTP requests for user registration and login.

use axum::{http::StatusCode, Json};
use std::sync::Arc;

use crate::errors::ApplicationError;
use crate::models::auth::{LoginRequest, RegisterRequest, TokenResponse};
use crate::services::AuthService;

/// Controller for authentication operations.
pub struct AuthController {
    service: Arc<AuthService>,
}

impl AuthController {
    /// Create a new authentication controller.
    pub fn new(service: Arc<AuthService>) -> Self {
        Self { service }
    }

    /// Handle POST /auth/register - Register a new user.
    pub async fn register(
        &self,
        Json(payload): Json<RegisterRequest>,
    ) -> Result<(StatusCode, Json<TokenResponse>), ApplicationError> {
        let response = self.service.register(payload).await?;
        Ok((StatusCode::CREATED, Json(response)))
    }

    /// Handle POST /auth/login - Authenticate a user.
    pub async fn login(
        &self,
        Json(payload): Json<LoginRequest>,
    ) -> Result<(StatusCode, Json<TokenResponse>), ApplicationError> {
        let response = self.service.login(payload).await?;
        Ok((StatusCode::OK, Json(response)))
    }
}
