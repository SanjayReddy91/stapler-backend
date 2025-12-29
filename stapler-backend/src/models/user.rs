use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use validator_derive::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateUserRequest {
    #[validate(length(min = 3, max = 50))]
    pub username: String,
    #[validate(length(min = 8))]
    pub password: String,
}

#[derive(Serialize)]
#[derive(Debug)]
#[derive(FromRow)]
pub struct User {
    pub username: String,
    pub password_hash: String,
    pub is_mentor: bool,
}

#[derive(Serialize)]
#[derive(Debug)]
pub struct CreateUserResponse {
    pub username: String,
    pub is_mentor: bool,
}

impl From<User> for CreateUserResponse {
    fn from(user: User) -> Self {
        CreateUserResponse {
            username: user.username,
            is_mentor: user.is_mentor,
        }
    }
}