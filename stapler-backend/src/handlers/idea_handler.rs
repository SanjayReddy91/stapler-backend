use axum::Json;
use axum::extract::{State, Extension};
use validator::Validate;
use crate::errors::ApiError;
use crate::routes::AppState;
use crate::services::idea_service::IdeaService;

use crate::models::{common::ApiResponse, idea::{CreateIdeaResponse, CreateIdeaRequest}};

pub async fn create_idea(State(state): State<AppState>, Extension(user_id): Extension<String>, Json(payload): Json<CreateIdeaRequest>) -> Result<Json<ApiResponse<CreateIdeaResponse>>, ApiError> {
    tracing::info!("creating idea from create_idea...");

    payload.validate().map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let created_idea = IdeaService::create_idea(&state.pool, user_id, payload).await?;
    tracing::info!("pushed to db, Created idea:");
    dbg!(&created_idea);

    Ok(Json(ApiResponse::success(created_idea)))
}