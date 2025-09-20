use uuid::Uuid;

use crate::models::{AppError, User, UserSchema};
use crate::repositories::UserRepository;

pub struct UserService {
    user_repository: UserRepository,
}

impl UserService {
    pub fn new(user_repository: UserRepository) -> Self {
        Self { user_repository }
    }

    pub async fn get_user_by_id(&self, id: Uuid) -> Result<User, AppError> {
        self.user_repository.get_by_id(id).await
    }

    pub async fn get_full_user_by_id(&self, id: Uuid) -> Result<UserSchema, AppError> {
        self.user_repository.get_full_user_by_id(id).await
    }
}
