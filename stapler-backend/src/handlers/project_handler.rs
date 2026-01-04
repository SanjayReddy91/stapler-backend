use axum::{extract::{State, Extension, Path}, Json};
use validator::Validate;
use crate::errors::ApiError;
use crate::models::project::{CreateProjectRequest, CreateProjectResponse, GetProjectResponse, ListProjectsRequest, ListProjectsResponse};
use crate::models::common::ApiResponse;
use crate::routes::AppState;
use crate::services::project_service::ProjectService;

pub async fn create_project(State(state): State<AppState>, Extension(user_id): Extension<String>, Json(payload): Json<CreateProjectRequest>) -> Result<Json<ApiResponse<CreateProjectResponse>>, ApiError> {
    tracing::info!("creating project from create_project...");
    payload.validate().map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let created_project = ProjectService::create_project(&state.pool, user_id, payload).await?;
    tracing::info!("pushed to db, Created project");
    dbg!(&created_project);//shouldnt be there in production

    Ok(Json(ApiResponse::success(created_project)))
}

pub async fn get_project(State(state): State<AppState>, Path(project_id): Path<String>) -> Result<Json<ApiResponse<GetProjectResponse>>, ApiError> {
    tracing::info!("getting project from get_project...");

    let project = ProjectService::get_project(&state.pool, &project_id).await?;
    tracing::info!("retrieved project from database");

    Ok(Json(ApiResponse::success(project)))
}

pub async fn list_projects(State(state): State<AppState>, Json(payload): Json<ListProjectsRequest>) -> Result<Json<ApiResponse<ListProjectsResponse>>, ApiError> {
    //use query parameters instead of json body for pagination? 
    // Query(payload): Query<ListProjectsRequest>, 
    tracing::info!("listing projects from list_projects...");
    payload.validate().map_err(|e| ApiError::ValidationError(e.to_string()))?;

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

pub async fn like_project(State(state): State<AppState>, Extension(user_id): Extension<String>, Path(project_id): Path<String>) -> Result<Json<ApiResponse<()>>, ApiError> {
    tracing::info!("liking project from like_project...");

    ProjectService::like_project(&state.pool, &user_id, &project_id).await?;
    tracing::info!("liked project from database");

    Ok(Json(ApiResponse::success(())))
}