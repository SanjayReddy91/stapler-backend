use axum::Json;
use axum::extract::{Path, State};
use validator::Validate;
use crate::errors::ApiError;
use crate::models::user::{CreateUserRequest, CreateUserResponse, LoginUserRequest, LoginUserResponse, GetUserResponse};
use crate::models::common::ApiResponse;
use crate::routes::AppState;
use crate::services::user_service::UserService;

pub async fn create_user(State(state): State<AppState> ,Json(payload): Json<CreateUserRequest>) -> Result<Json<ApiResponse<CreateUserResponse>>, ApiError> {
    tracing::info!("creating user from create_user...");

    payload.validate().map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let created_user_response = UserService::create_user(&state.pool, payload).await?;
    tracing::info!("pushed to db, Created user:");
    dbg!(&created_user_response);//this shouldn't be there in production

    // Converts user into CreateUserResponse via From trait
    Ok(Json(ApiResponse::success(created_user_response)))
}

pub async fn login_user(State(state): State<AppState> ,Json(payload): Json<LoginUserRequest>) -> Result<Json<ApiResponse<LoginUserResponse>>, ApiError> {
    tracing::info!("login_user called");
    
    // Fetch user from database based on username
    let login_response = UserService::login_user(&state.pool, payload).await?;
    //should we do validation here too?
    /*
     payload
        .validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let login_response = UserService::login_user(&state.pool, payload).await?;
     */
    Ok(Json(ApiResponse::success(login_response)))
}

pub async fn get_user(State(state): State<AppState>, Path(user_id): Path<String>) -> Result<Json<ApiResponse<GetUserResponse>>, ApiError> {
    tracing::info!("get_user called for user_id: {}", user_id);

    let user_response = UserService::get_user(&state.pool, &user_id).await?;

    Ok(Json(ApiResponse::success(user_response)))
}