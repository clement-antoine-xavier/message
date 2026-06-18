//! Authentication DTOs.
//!
//! This module defines data transfer objects for authentication operations.

use serde::{Deserialize, Serialize};

/// Request DTO for user registration.
#[derive(Deserialize, Debug)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
}

impl RegisterRequest {
    /// Validate the registration request.
    pub fn validate(&self) -> Result<(), String> {
        if self.username.trim().is_empty() {
            return Err("Username cannot be empty".to_string());
        }
        if self.username.len() > 100 {
            return Err("Username cannot exceed 100 characters".to_string());
        }
        if self.password.len() < 8 {
            return Err("Password must be at least 8 characters".to_string());
        }
        if self.password.len() > 128 {
            return Err("Password cannot exceed 128 characters".to_string());
        }
        Ok(())
    }
}

/// Request DTO for user login.
#[derive(Deserialize, Debug)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

/// Response DTO containing JWT token.
#[derive(Serialize, Debug)]
pub struct TokenResponse {
    pub token: String,
    pub token_type: String,
    pub expires_in: i64,
}

/// Claims stored in JWT token.
#[derive(Serialize, Deserialize, Debug)]
pub struct Claims {
    pub sub: String, // username
    pub exp: usize,  // expiration time
    pub iat: usize,  // issued at
}
