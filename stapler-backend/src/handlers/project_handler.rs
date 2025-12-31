use axum::{extract::{State, Extension, Path}, Json};
use validator::Validate;
use crate::{errors::ApiError};
use crate::models::project::{CreateProjectRequest, CreateProjectResponse, GetProjectResponse};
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

pub async fn get_project(State(state): State<AppState>, Path(project_id): Path<String>) -> Result<Json<ApiResponse<GetProjectResponse>>, ApiError> {
    tracing::info!("getting project from get_project...");

    let project = ProjectService::get_project(&state.pool, &project_id).await?;
    tracing::info!("retrieved project from database:");

    Ok(Json(ApiResponse::success(project)))
}