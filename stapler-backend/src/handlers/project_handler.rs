use axum::{extract::{State, Extension}, Json};
use validator::Validate;
use crate::errors::ApiError;
use crate::models::project::{CreateProjectRequest, CreateProjectResponse};
use crate::models::common::ApiResponse;
use crate::routes::AppState;
use crate::services::project_service::ProjectService;

pub async fn create_project(State(state): State<AppState>, Extension(user_id): Extension<String>, Json(payload): Json<CreateProjectRequest>) -> Result<Json<ApiResponse<CreateProjectResponse>>, ApiError> {
    tracing::info!("creating project from create_project...");
    payload.validate().map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let created_project = ProjectService::create_project(&state.pool, user_id, payload).await?;
    tracing::info!("pushed to db, Created project:");
    dbg!(&created_project);

    Ok(Json(ApiResponse::success(created_project)))
}