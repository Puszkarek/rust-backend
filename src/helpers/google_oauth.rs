use reqwest::Client;

use crate::models::{
    auth::{GoogleOAuthConfig, GoogleTokenResponse, GoogleUserProfile},
    error::{create_oauth_error, AppError},
};

pub async fn get_google_tokens_from_code(
    code: &str,
    config: &GoogleOAuthConfig,
) -> Result<GoogleTokenResponse, AppError> {
    let client = Client::new();

    let params = [
        ("code", code),
        ("client_id", &config.client_id),
        ("client_secret", &config.client_secret),
        ("redirect_uri", &config.redirect_uri),
        ("grant_type", "authorization_code"),
    ];

    let response = client
        .post("https://oauth2.googleapis.com/token")
        .form(&params)
        .send()
        .await
        .map_err(|e| create_oauth_error(&format!("Failed to exchange code: {}", e)))?;

    let status = response.status();
    if !status.is_success() {
        let error_text = response
            .text()
            .await
            .unwrap_or_else(|_| "Unknown error".to_string());
        return Err(create_oauth_error(&format!(
            "Google OAuth error ({}): {}",
            status.as_u16(),
            error_text
        )));
    }

    let tokens: GoogleTokenResponse = response
        .json()
        .await
        .map_err(|e| create_oauth_error(&format!("Failed to parse token response: {}", e)))?;

    Ok(tokens)
}

pub async fn get_google_profile(access_token: &str) -> Result<GoogleUserProfile, AppError> {
    let client = Client::new();

    let response = client
        .get("https://www.googleapis.com/oauth2/v2/userinfo")
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|e| create_oauth_error(&format!("Failed to get user profile: {}", e)))?;

    let status = response.status();
    if !status.is_success() {
        let error_text = response
            .text()
            .await
            .unwrap_or_else(|_| "Unknown error".to_string());
        return Err(create_oauth_error(&format!(
            "Google profile error ({}): {}",
            status.as_u16(),
            error_text
        )));
    }

    let profile: GoogleUserProfile = response
        .json()
        .await
        .map_err(|e| create_oauth_error(&format!("Failed to parse profile response: {}", e)))?;

    Ok(profile)
}
