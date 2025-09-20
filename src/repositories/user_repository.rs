use chrono::Utc;
use sqlx::postgres::PgPool;
use uuid::Uuid;

use crate::models::{
    error::AppError,
    error::{create_conflict_error, create_internal_server_error, create_not_found_error},
    user::{CreatableUser, User, UserSchema},
};

pub async fn create(user: &CreatableUser) -> Result<Uuid, AppError> {
    let now = Utc::now();

    let result = sqlx::query!(
        r#"
            INSERT INTO users (username, email, created_at, updated_at)
            VALUES ($1, $2, $3, $4)
            RETURNING id
            "#,
        user.username,
        user.email,
        now,
        now,
    )
    .fetch_one(&self.pool)
    .await;

    match result {
        Ok(record) => Ok(record.id),
        Err(err) => {
            // Check for unique constraint violations
            if let Some(db_err) = err.as_database_error() {
                if let Some(code) = db_err.code() {
                    // PostgreSQL unique violation code is 23505
                    if code == "23505" {
                        let constraint = db_err.constraint().unwrap_or("unknown");
                        if constraint == "users_username_key" {
                            return Err(create_conflict_error("Username already exists"));
                        }
                        if constraint == "users_email_key" {
                            return Err(create_conflict_error("Email already exists"));
                        }
                    }
                }
            }
            Err(create_internal_server_error(&err.to_string()))
        }
    }
}

pub async fn get_by_email(&self, email: &str) -> Result<User, AppError> {
    let result = sqlx::query_as!(
        User,
        r#"
            SELECT id, email
            FROM users
            WHERE email = $1
            "#,
        email
    )
    .fetch_optional(&self.pool)
    .await
    .map_err(AppError::DatabaseError)?;

    match result {
        Some(user) => Ok(user),
        None => Err(create_not_found_error("User not found")),
    }
}

pub async fn get_by_id(&self, id: Uuid) -> Result<User, AppError> {
    let result = sqlx::query_as!(
        User,
        r#"
            SELECT id, email
            FROM users
            WHERE id = $1
            "#,
        id
    )
    .fetch_optional(&self.pool)
    .await
    .map_err(AppError::DatabaseError)?;

    match result {
        Some(user) => Ok(user),
        None => Err(create_not_found_error("User not found")),
    }
}

pub async fn get_full_user_by_id(&self, id: Uuid) -> Result<UserSchema, AppError> {
    let result = sqlx::query_as!(
        UserSchema,
        r#"
            SELECT id, username, email, created_at, updated_at
            FROM users
            WHERE id = $1
            "#,
        id
    )
    .fetch_optional(&self.pool)
    .await
    .map_err(AppError::DatabaseError)?;

    match result {
        Some(user) => Ok(user),
        None => Err(create_not_found_error("User not found")),
    }
}
