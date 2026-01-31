use crate::db::repositories::idea_repository::IdeaRepository;
use crate::errors::ApiError;
use crate::models::idea::{
    CreateIdeaRequest, CreateIdeaResponse, GetIdeaResponse, ListIdeasResponse,
};
use crate::utils::id_generator::{EntityType, generate_id};
use sqlx::PgPool;

pub struct IdeaService;
impl IdeaService {
    pub async fn create_idea(
        pool: &PgPool,
        user_id: String,
        payload: CreateIdeaRequest,
    ) -> Result<CreateIdeaResponse, ApiError> {
        let idea_id = generate_id(EntityType::Idea, &user_id);
        let idea = IdeaRepository::create(
            pool,
            idea_id,
            user_id,
            payload.summary,
            payload.description,
            payload.tags,
        )
        .await
        .map_err(|e| {
            tracing::error!("Database error: {}", e);
            ApiError::InternalServerError
        })?;

        tracing::info!("Idea created with {} and stored in database:", idea.idea_id);
        Ok(idea.into())
    }

    pub async fn get_idea(pool: &PgPool, idea_id: &str) -> Result<GetIdeaResponse, ApiError> {
        let idea = IdeaRepository::find_by_idea_id(pool, idea_id)
            .await
            .map_err(|e| {
                tracing::error!("Database error: {}", e);
                ApiError::InternalServerError
            })?
            .ok_or_else(|| ApiError::NotFound(format!("Idea with id {} not found", idea_id)))?;

        Ok(GetIdeaResponse {
            idea_id: idea.idea_id,
            summary: idea.summary,
            description: idea.description,
            tags: idea.tags,
            state: idea.state,
            linked_project_id: idea.linked_project_id,
            user_id: idea.user_id,
            like_count: idea.like_count,
            created_at: idea.created_at,
            updated_at: idea.updated_at,
        })
    }

    pub async fn get_ideas_page(
        pool: &PgPool,
        limit: i64,
        cursor_created_at: Option<chrono::DateTime<chrono::Utc>>,
        cursor_idea_id: Option<String>,
    ) -> Result<ListIdeasResponse, ApiError> {
        let ideas = IdeaRepository::get_ideas_page(pool, limit, cursor_created_at, cursor_idea_id)
            .await
            .map_err(|e| {
                tracing::error!("Database error: {}", e);
                ApiError::InternalServerError
            })?;

        Ok(ListIdeasResponse { ideas })
    }

    pub async fn like_idea(pool: &PgPool, user_id: &str, idea_id: &str) -> Result<(), ApiError> {
        IdeaRepository::like_idea(pool, user_id, idea_id)
            .await
            .map_err(|e| {
                tracing::error!("Database error: {}", e);
                ApiError::InternalServerError
            })?;
        Ok(())
    }

    pub async fn unlike_idea(pool: &PgPool, user_id: &str, idea_id: &str) -> Result<(), ApiError> {
        IdeaRepository::unlike_idea(pool, user_id, idea_id)
            .await
            .map_err(|e| {
                tracing::error!("Database error: {}", e);
                ApiError::InternalServerError
            })?;
        Ok(())
    }
}
