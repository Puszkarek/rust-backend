use axum::{
    extract::{Request, State},
    http::{header, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    RequestExt,
};
use std::sync::Arc;
use tower::Layer;

use crate::models::{AppError, User};
use crate::services::AuthService;

#[derive(Clone)]
pub struct Auth {
    auth_service: Arc<AuthService>,
}

impl Auth {
    pub fn new(auth_service: AuthService) -> Self {
        Self {
            auth_service: Arc::new(auth_service),
        }
    }

    // Create a new middleware layer
    pub fn layer(auth_service: Arc<AuthService>) -> impl Layer<axum::extract::Request> {
        axum::middleware::from_fn_with_state(auth_service, auth_middleware)
    }
}

// Auth middleware function for axum
async fn auth_middleware(
    State(auth_service): State<Arc<AuthService>>,
    req: Request,
    next: Next,
) -> Result<Response, impl IntoResponse> {
    let mut authenticated = false;
    let mut user = None;

    // Extract the token from the Authorization header
    if let Some(auth_header) = req.headers().get(header::AUTHORIZATION) {
        if let Ok(auth_str) = auth_header.to_str() {
            if auth_str.starts_with("Bearer ") {
                let token = &auth_str[7..]; // Remove "Bearer " prefix
                match auth_service.validate_token(token) {
                    Ok(authorized_user) => {
                        authenticated = true;
                        user = Some(authorized_user);
                    }
                    Err(_) => {
                        // Token is invalid, but we'll handle this below
                    }
                }
            }
        }
    }

    if !authenticated {
        return Err((
            StatusCode::UNAUTHORIZED,
            "Authorization token required".to_string(),
        ));
    }

    // Store the user in the request extensions
    let mut req = req;
    if let Some(user) = user {
        req.extensions_mut().insert(user);
    }

    // Call the next middleware or handler
    Ok(next.run(req).await)
}

// Optional auth middleware that doesn't require authentication
#[derive(Clone)]
pub struct OptionalAuth {
    auth_service: Arc<AuthService>,
}

impl OptionalAuth {
    pub fn new(auth_service: AuthService) -> Self {
        Self {
            auth_service: Arc::new(auth_service),
        }
    }

    // Create a new middleware layer
    pub fn layer(auth_service: Arc<AuthService>) -> impl Layer<axum::extract::Request> {
        axum::middleware::from_fn_with_state(auth_service, optional_auth_middleware)
    }
}

// Optional auth middleware function for axum
async fn optional_auth_middleware(
    State(auth_service): State<Arc<AuthService>>,
    mut req: Request,
    next: Next,
) -> Response {
    // Extract the token from the Authorization header
    if let Some(auth_header) = req.headers().get(header::AUTHORIZATION) {
        if let Ok(auth_str) = auth_header.to_str() {
            if auth_str.starts_with("Bearer ") {
                let token = &auth_str[7..]; // Remove "Bearer " prefix
                if let Ok(user) = auth_service.validate_token(token) {
                    // Store the user in the request extensions
                    req.extensions_mut().insert(user);
                }
            }
        }
    }

    // Call the next middleware or handler
    next.run(req).await
}
