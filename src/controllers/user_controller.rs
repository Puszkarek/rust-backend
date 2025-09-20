use crate::{models::auth::TokenClaims, models::error::AppError};

pub async fn get_my_user(claims: TokenClaims) -> Result<String, AppError> {
    self.user_repository.get_by_id(id).await
}
