//! Route definitions.
//!
//! This module defines all HTTP routes and connects them to controllers.
//! Routes are responsible for mapping HTTP methods and paths to controller actions.

use axum::{
    extract::{State, Json},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json as AxumJson,
    Router,
};
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};

use crate::controllers::AppController;
use crate::errors::ApplicationError;
use crate::models::dto::CreateMessageRequest;
use crate::models::Message as DomainMessage;
use crate::services::{authentification_middleware, AuthState, AuthUser};

/// Build the application router with all routes and middleware.
///
/// This function sets up:
/// - CORS middleware
/// - All route definitions
/// - Application state injection
pub fn build_router(
    controller: Arc<AppController>,
    auth_state: AuthState,
) -> Router {
    // Create CORS layer to allow browser requests
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build the router with all routes
    Router::new()
        // Auth routes (public)
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        // Message routes (protected)
        .route("/", get(list_messages))
        .route("/", post(create_message))
        // WebSocket route (protected)
        .route("/ws", get(ws_handler))
        // Health check route (public)
        .route("/health", get(health_check))
        // Apply middleware
        .layer(cors)
        // Apply auth middleware to protected routes
        .route_layer(axum::middleware::from_fn_with_state(
            auth_state.clone(),
            auth_middleware,
        ))
        // Inject state
        .with_state((controller, auth_state))
}

/// Handler for POST /auth/register - Register a new user.
async fn register(
    State((controller, _)): State<(Arc<AppController>, AuthState)>,
    Json(payload): Json<crate::models::RegisterRequest>,
) -> Result<(StatusCode, AxumJson<crate::models::TokenResponse>), ApplicationError> {
    controller.auth.register(Json(payload)).await
}

/// Handler for POST /auth/login - Authenticate a user.
async fn login(
    State((controller, _)): State<(Arc<AppController>, AuthState)>,
    Json(payload): Json<crate::models::LoginRequest>,
) -> Result<(StatusCode, AxumJson<crate::models::TokenResponse>), ApplicationError> {
    controller.auth.login(Json(payload)).await
}

/// Handler for GET / - List all messages.
async fn list_messages(
    State((controller, _)): State<(Arc<AppController>, AuthState)>,
) -> (StatusCode, AxumJson<Vec<DomainMessage>>) {
    controller.message.list_messages().await
}

/// Handler for POST / - Create a new message.
async fn create_message(
    State((controller, _)): State<(Arc<AppController>, AuthState)>,
    AuthUser(username): AuthUser,
    Json(payload): Json<CreateMessageRequest>,
) -> Result<(StatusCode, AxumJson<DomainMessage>), ApplicationError> {
    controller.message.create_message(username, payload.content).await
}

/// Handler for GET /ws - WebSocket upgrade.
async fn ws_handler(
    ws: axum::extract::ws::WebSocketUpgrade,
    user_agent: Option<axum_extra::extract::TypedHeader<axum_extra::headers::UserAgent>>,
    State((controller, _)): State<(Arc<AppController>, AuthState)>,
) -> impl IntoResponse {
    let controller = controller.clone();
    controller.websocket.ws_handler(ws, user_agent).await
}

/// Handler for GET /health - Health check endpoint.
async fn health_check() -> impl IntoResponse {
    (StatusCode::OK, Json(serde_json::json!({ "status": "healthy" })))
}
