use crate::errors::ApiError;
use crate::models::common::ApiResponse;
use crate::models::project::{
    CreateProjectRequest, CreateProjectResponse, GetProjectResponse, ListProjectsRequest,
    ListProjectsResponse,
};
use crate::routes::AppState;
use crate::services::project_service::ProjectService;
use axum::{
    Json,
    extract::{Extension, Path, Query, State},
};
use validator::Validate;

pub async fn create_project(
    State(state): State<AppState>,
    Extension(user_id): Extension<String>,
    Json(payload): Json<CreateProjectRequest>,
) -> Result<Json<ApiResponse<CreateProjectResponse>>, ApiError> {
    tracing::info!("creating project from create_project...");
    payload
        .validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let created_project = ProjectService::create_project(&state.pool, user_id, payload).await?;
    tracing::info!("pushed to db, Created project");

    Ok(Json(ApiResponse::success(created_project)))
}

pub async fn get_project(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
) -> Result<Json<ApiResponse<GetProjectResponse>>, ApiError> {
    tracing::info!("getting project from get_project...");

    let project = ProjectService::get_project(&state.pool, &project_id).await?;
    tracing::info!("retrieved project from database");

    Ok(Json(ApiResponse::success(project)))
}

pub async fn list_projects(
    State(state): State<AppState>,
    Query(payload): Query<ListProjectsRequest>,
) -> Result<Json<ApiResponse<ListProjectsResponse>>, ApiError> {
    tracing::info!(
        "listing projects from list_projects with query params: {:?}",
        payload
    );
    payload
        .validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let projects_page = ProjectService::get_projects_page(
        &state.pool,
        payload.limit,
        payload.cursor_created_at,
        payload.cursor_project_id,
    )
    .await?;
    tracing::info!("retrieved projects page from database");

    Ok(Json(ApiResponse::success(projects_page)))
}

pub async fn like_project(
    State(state): State<AppState>,
    Extension(user_id): Extension<String>,
    Path(project_id): Path<String>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    tracing::info!("liking project from like_project...");

    ProjectService::like_project(&state.pool, &user_id, &project_id).await?;
    tracing::info!("liked project from database");

    Ok(Json(ApiResponse::success(())))
}

pub async fn update_project_stats(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    tracing::info!("Updating project stats from update_project_stats...");

    ProjectService::update_project_stats(&state.pool, state.config.github_token).await?;
    tracing::info!("Update projects done");

    Ok(Json(ApiResponse::success(())))
}
