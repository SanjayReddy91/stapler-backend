use axum::Json;
use axum::extract::{State, Extension, Path};
use validator::Validate;
use crate::errors::ApiError;
use crate::routes::AppState;
use crate::services::idea_service::IdeaService;

use crate::models::{common::ApiResponse, idea::{CreateIdeaResponse, CreateIdeaRequest, GetIdeaResponse, ListIdeasRequest, ListIdeasResponse}};

pub async fn create_idea(State(state): State<AppState>, Extension(user_id): Extension<String>, Json(payload): Json<CreateIdeaRequest>) -> Result<Json<ApiResponse<CreateIdeaResponse>>, ApiError> {
    tracing::info!("creating idea from create_idea...");

    payload.validate().map_err(|e| ApiError::ValidationError(e.to_string()))?;
    tracing::debug!("payload validated: {:?}", payload);
    tracing::debug!("Creating idea for user_id: {}", user_id);

    let created_idea = IdeaService::create_idea(&state.pool, user_id, payload).await?;
    tracing::info!("pushed to db, Created idea:");
    dbg!(&created_idea);// this should not be left in production code

    Ok(Json(ApiResponse::success(created_idea)))
}

pub async fn get_idea(State(state): State<AppState>, Path(idea_id): Path<String>) -> Result<Json<ApiResponse<GetIdeaResponse>>, ApiError> {
    tracing::info!("fetching idea with id: {}", idea_id);

    let idea = IdeaService::get_idea(&state.pool, &idea_id).await?;

    Ok(Json(ApiResponse::success(idea)))
}

pub async fn list_ideas(State(state): State<AppState>, Json(payload): Json<ListIdeasRequest>) -> Result<Json<ApiResponse<ListIdeasResponse>>, ApiError> {
    // use query parameters for pagination?
    // Query(payload): Query<ListIdeasRequest>,
    tracing::info!("listing ideas from list_ideas...");
    payload.validate().map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let ideas_page = IdeaService::get_ideas_page(
        &state.pool,
        payload.limit,
        payload.cursor_created_at,
        payload.cursor_idea_id,
    )
    .await?;
    tracing::info!("retrieved ideas page from database:");

    Ok(Json(ApiResponse::success(ideas_page)))
}

pub async fn like_idea(State(state): State<AppState>, Extension(user_id): Extension<String>, Path(idea_id): Path<String>) -> Result<Json<ApiResponse<()>>, ApiError> {
    tracing::info!("liking idea from like_idea...");

    IdeaService::like_idea(&state.pool, &user_id, &idea_id).await?;
    tracing::info!("liked idea from database");

    Ok(Json(ApiResponse::success(())))
}