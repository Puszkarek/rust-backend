use axum::{extract::Query, Json};
use jsonwebtoken;
use std::collections::HashMap;

use crate::models;
use crate::models::auth::{GoogleOAuthConfig, TokenClaims};

pub async fn login_google_callback(
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<models::auth::LoginResponse>, models::error::AppError> {
    // Check if the authorization code is provided
    let code = params.get("code").cloned().unwrap_or_default();
    if code.is_empty() {
        return Err(models::error::create_bad_request_error(
            "Authorization code is required",
        ));
    }

    // Get the OAuth config from environment
    let client_id = std::env::var("GOOGLE_CLIENT_ID")
        .map_err(|_| models::error::create_internal_server_error("GOOGLE_CLIENT_ID not set"))?;
    let client_secret = std::env::var("GOOGLE_CLIENT_SECRET")
        .map_err(|_| models::error::create_internal_server_error("GOOGLE_CLIENT_SECRET not set"))?;
    let redirect_uri = std::env::var("GOOGLE_REDIRECT_URI")
        .map_err(|_| models::error::create_internal_server_error("GOOGLE_REDIRECT_URI not set"))?;

    let oauth_config = GoogleOAuthConfig {
        client_id,
        client_secret,
        redirect_uri,
    };

    // Exchange code for tokens
    let token_response =
        match crate::helpers::google_oauth::get_google_tokens_from_code(&code, &oauth_config).await
        {
            Ok(tokens) => tokens,
            Err(err) => {
                return Err(err); // Pass through the original error for better diagnostics
            }
        };

    // Get user profile from Google
    let user_profile = match crate::helpers::google_oauth::get_google_profile(
        &token_response.access_token,
    )
    .await
    {
        Ok(profile) => profile,
        Err(err) => {
            return Err(err); // Pass through the original error for better diagnostics
        }
    };

    // Try to find the user in the database
    let user = match crate::repositories::user_repository::UserRepository::get_by_email(
        &user_profile.email,
    )
    .await
    {
        Ok(user) => user,
        Err(err) => {
            return Err(err); // Pass through the original error for better diagnostics
        }
    };

    // If the user is not found, create a new user
    if user.is_none() {
        let user = crate::repositories::user_repository::create(&user_profile.email).await;
    }

    // Create JWT token (simplified)
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as usize;

    let claims = TokenClaims {
        sub: user.id.to_string(),
        exp: now + 60 * 60 * 24, // 24 hours
        iat: now,
    };

    // In a real app, you'd use proper JWT encoding with your keys
    let token = jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &claims,
        &jsonwebtoken::EncodingKey::from_secret("your_secret_key".as_bytes()),
    )
    .map_err(|_| models::error::create_internal_server_error("Failed to create token"))?;

    // Create the response
    let response = models::auth::LoginResponse {
        success: true,
        access_token: token,
        access_token_expires_in: 86400, // 24 hours in seconds
        refresh_token: "refresh_token".to_string(), // In a real app, you'd generate a proper refresh token
        refresh_token_expires_in: 604800,           // 7 days in seconds
        data: user,
    };

    Ok(Json(response))
}
