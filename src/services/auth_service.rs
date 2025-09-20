use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use uuid::Uuid;

use crate::config::Config;
use crate::helpers;
use crate::models::{
    AppError, CreatableUser, GoogleOAuthConfig, LoginResponse, TokenClaims, User,
    create_internal_server_error, create_unauthorized_error,
};
use crate::repositories::UserRepository;

pub struct AuthService {
    user_repository: UserRepository,
    google_oauth_config: GoogleOAuthConfig,
    jwt_secret: String,
}

impl AuthService {
    pub fn new(user_repository: UserRepository, config: &Config) -> Self {
        Self {
            user_repository,
            google_oauth_config: GoogleOAuthConfig {
                client_id: config.google_oauth_client_id.clone(),
                client_secret: config.google_oauth_client_secret.clone(),
                redirect_uri: config.google_oauth_redirect_uri.clone(),
            },
            jwt_secret: config.jwt_secret.clone(),
        }
    }

    pub async fn login_google_callback(&self, code: &str) -> Result<LoginResponse, AppError> {
        // Get tokens from Google
        let tokens = helpers::get_google_tokens_from_code(code, &self.google_oauth_config).await?;

        // Get user profile from Google
        let profile = helpers::get_google_profile(&tokens.access_token).await?;

        // Check if user exists by email
        let user_result = self.user_repository.get_by_email(&profile.email).await;

        let user = match user_result {
            Ok(user) => user,
            Err(_) => {
                // User doesn't exist, create new user
                let creatable_user = CreatableUser {
                    email: profile.email.clone(),
                    // TODO: update it to generate a random username initially
                    username: profile.email.clone(),
                };

                let user_id = self.user_repository.create(&creatable_user).await?;
                
                // Return the newly created user
                User {
                    id: user_id,
                    email: profile.email,
                }
            }
        };

        // Generate token
        let token = self.generate_token(user.id)?;

        Ok(LoginResponse::new(user, token))
    }

    pub fn generate_token(&self, user_id: Uuid) -> Result<String, AppError> {
        let now = Utc::now();
        let iat = now.timestamp() as usize;
        let exp = (now + Duration::hours(24)).timestamp() as usize;
        
        let claims = TokenClaims {
            sub: user_id,
            exp,
            iat,
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| create_internal_server_error(&format!("Failed to generate token: {}", e)))?;

        Ok(token)
    }

    pub fn validate_token(&self, token: &str) -> Result<User, AppError> {
        let token_data = decode::<TokenClaims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| create_unauthorized_error("Invalid token"))?;

        let user_id = token_data.claims.sub;
        
        // This would normally be a database lookup, but for simplicity
        // we're just returning a user with the ID from the token
        // In a real application, you would validate that the user still exists
        // and is not disabled/banned/etc.
        Ok(User {
            id: user_id,
            email: String::new(), // This would be populated from the database
        })
    }
}
