use base64::prelude::*;
use sqlx::PgPool;
use crate::errors::ApiError;
use crate::models::user::CreateUserResponse;
use crate::models::user::User;
use crate::models::user::CreateUserRequest;
use crate::db::{repositories::user_repository::UserRepository};
use axum::Json;

pub struct UserService;

impl UserService {
    pub async fn create_user(pool: &PgPool, Json(payload): Json<CreateUserRequest>) -> Result<CreateUserResponse, ApiError> {
        // encrypt password
        let password_encrypted = BASE64_STANDARD.encode(payload.password);
        // push to db
        let user: User = UserRepository::create(pool, 
            payload.username.clone(), 
            password_encrypted.clone(), 
            false)
            .await
            .map_err(|e| ApiError::DatabaseError(e.to_string()))?;

        tracing::info!("User {} created and stored in database with password: {}", payload.username, password_encrypted);
        Ok(user.into())
    }
}