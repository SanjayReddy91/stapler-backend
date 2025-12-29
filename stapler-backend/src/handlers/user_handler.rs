use axum::Json;
use axum::extract::State;
use validator::Validate;
use crate::errors::ApiError;
use crate::models::user::{CreateUserRequest, CreateUserResponse};
use crate::models::common::ApiResponse;
use crate::routes::AppState;
use crate::services::user_service::UserService;

pub async fn create_user(State(state): State<AppState> ,Json(payload): Json<CreateUserRequest>) -> Result<Json<ApiResponse<CreateUserResponse>>, ApiError> {
    tracing::info!("creating user from create_user...");

    payload.validate().map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let created_user = UserService::create_user(&state.pool, payload).await?;
    tracing::info!("pushed to db, Created user:");
    dbg!(&created_user);

    // Converts user into CreateUserResponse via From trait
    Ok(Json(ApiResponse::success(created_user)))
}