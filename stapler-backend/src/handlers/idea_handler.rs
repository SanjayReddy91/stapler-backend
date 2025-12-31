use axum::Json;
use axum::extract::{State, Extension, Path};
use validator::Validate;
use crate::errors::ApiError;
use crate::routes::AppState;
use crate::services::idea_service::IdeaService;

use crate::models::{common::ApiResponse, idea::{CreateIdeaResponse, CreateIdeaRequest, GetIdeaResponse}};

pub async fn create_idea(State(state): State<AppState>, Extension(user_id): Extension<String>, Json(payload): Json<CreateIdeaRequest>) -> Result<Json<ApiResponse<CreateIdeaResponse>>, ApiError> {
    tracing::info!("creating idea from create_idea...");

    payload.validate().map_err(|e| ApiError::ValidationError(e.to_string()))?;
    tracing::debug!("payload validated: {:?}", payload);
    tracing::debug!("Creating idea for user_id: {}", user_id);

    let created_idea = IdeaService::create_idea(&state.pool, user_id, payload).await?;
    tracing::info!("pushed to db, Created idea:");
    dbg!(&created_idea);

    Ok(Json(ApiResponse::success(created_idea)))
}

pub async fn get_idea(State(state): State<AppState>, Path(idea_id): Path<String>) -> Result<Json<ApiResponse<GetIdeaResponse>>, ApiError> {
    tracing::info!("fetching idea with id: {}", idea_id);

    let idea = IdeaService::get_idea(&state.pool, &idea_id).await?;

    Ok(Json(ApiResponse::success(idea)))
}