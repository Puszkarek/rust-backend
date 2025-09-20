use log::info;
use sqlx::{postgres::PgPool, Executor};

use crate::models::AppError;

pub async fn init_database(pool: &PgPool) -> Result<(), AppError> {
    info!("Initializing database...");
    
    // Create users table if it doesn't exist
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
            username VARCHAR(255) NOT NULL UNIQUE,
            email VARCHAR(255) NOT NULL UNIQUE,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    )
    .await
    .map_err(AppError::DatabaseError)?;

    info!("Database initialized successfully");
    Ok(())
}
