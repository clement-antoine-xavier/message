//! Authentication service.
//!
//! This module handles user authentication, password hashing, and JWT token management.

use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use std::sync::Arc;
use tracing::info;

use crate::errors::{ApplicationError, ApplicationResult};
use crate::models::auth::{Claims, LoginRequest, RegisterRequest, TokenResponse};
use crate::models::User;
use crate::repositories::UserRepository;

/// Authentication service configuration.
#[derive(Clone)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub token_expiration_hours: i64,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            jwt_secret: std::env::var("JWT_SECRET").unwrap_or_else(|_| "super-secret-key".to_string()),
            token_expiration_hours: 24,
        }
    }
}

/// Service for authentication operations.
pub struct AuthService {
    repository: Arc<UserRepository>,
    config: AuthConfig,
}

impl AuthService {
    /// Create a new authentication service.
    pub fn new(repository: Arc<UserRepository>, config: AuthConfig) -> Self {
        Self { repository, config }
    }

    /// Register a new user.
    pub async fn register(&self, request: RegisterRequest) -> ApplicationResult<TokenResponse> {
        // Validate the request
        request.validate().map_err(ApplicationError::Validation)?;

        // Check if user already exists
        if self.repository.find_by_username(&request.username).await?.is_some() {
            return Err(ApplicationError::Validation("Username already exists".to_string()));
        }

        // Hash the password using bcrypt
        let password_hash = bcrypt::hash(&request.password, bcrypt::DEFAULT_COST)
            .map_err(|e| ApplicationError::Database(format!("Failed to hash password: {}", e)))?;

        // Create the user
        let user = User::new(request.username, password_hash);
        self.repository.create(&user).await?;

        info!("User registered: {}", user.username);

        // Generate JWT token
        self.generate_token(&user.username)
    }

    /// Authenticate a user and return a JWT token.
    pub async fn login(&self, request: LoginRequest) -> ApplicationResult<TokenResponse> {
        // Find the user
        let user = self.repository.find_by_username(&request.username).await?
            .ok_or_else(|| ApplicationError::Validation("Invalid username or password".to_string()))?;

        // Verify the password
        let valid = bcrypt::verify(&request.password, &user.password_hash)
            .map_err(|e| ApplicationError::Database(format!("Failed to verify password: {}", e)))?;

        if !valid {
            return Err(ApplicationError::Validation("Invalid username or password".to_string()));
        }

        info!("User logged in: {}", user.username);

        // Generate JWT token
        self.generate_token(&user.username)
    }

    /// Validate a JWT token and return the claims.
    pub fn validate_token(&self, token: &str) -> ApplicationResult<Claims> {
        decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.config.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map(|data| data.claims)
        .map_err(|e| ApplicationError::Validation(format!("Invalid token: {}", e)))
    }

    /// Generate a JWT token for a user.
    fn generate_token(&self, username: &str) -> ApplicationResult<TokenResponse> {
        let now = Utc::now();
        let exp = now + Duration::hours(self.config.token_expiration_hours);

        let claims = Claims {
            sub: username.to_string(),
            exp: exp.timestamp() as usize,
            iat: now.timestamp() as usize,
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.config.jwt_secret.as_bytes()),
        )
        .map_err(|e| ApplicationError::Database(format!("Failed to generate token: {}", e)))?;

        Ok(TokenResponse {
            token,
            token_type: "Bearer".to_string(),
            expires_in: self.config.token_expiration_hours * 3600,
        })
    }
}
