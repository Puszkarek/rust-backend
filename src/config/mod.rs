use serde::Deserialize;
use std::env;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub google_oauth_client_id: String,
    pub google_oauth_client_secret: String,
    pub google_oauth_redirect_uri: String,
    pub server_host: String,
    pub server_port: u16,
}

impl Config {
    pub fn init() -> Self {
        // Load .env file if it exists
        dotenv::dotenv().ok();

        Self {
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
            google_oauth_client_id: env::var("GOOGLE_OAUTH_CLIENT_ID")
                .expect("GOOGLE_OAUTH_CLIENT_ID must be set"),
            google_oauth_client_secret: env::var("GOOGLE_OAUTH_CLIENT_SECRET")
                .expect("GOOGLE_OAUTH_CLIENT_SECRET must be set"),
            google_oauth_redirect_uri: env::var("GOOGLE_OAUTH_REDIRECT_URI")
                .expect("GOOGLE_OAUTH_REDIRECT_URI must be set"),
            server_host: env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            server_port: env::var("SERVER_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .expect("SERVER_PORT must be a number"),
        }
    }
}
