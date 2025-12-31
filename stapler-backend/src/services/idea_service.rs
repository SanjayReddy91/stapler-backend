use sqlx::PgPool;
use crate::errors::ApiError;
use crate::models::idea::{CreateIdeaRequest, CreateIdeaResponse, GetIdeaResponse};
use crate::db::{repositories::idea_repository::IdeaRepository};
use crate::utils::id_generator::{generate_id, EntityType};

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
        .map_err(|e| ApiError::DatabaseError(e.to_string()))?;

        tracing::info!("Idea created with {} and stored in database:", idea.idea_id);
        Ok(idea.into())
    }

    pub async fn get_idea(
        pool: &PgPool,
        idea_id: &str,
    ) -> Result<GetIdeaResponse, ApiError> {
        let idea = IdeaRepository::find_by_idea_id(pool, idea_id)
            .await
            .map_err(|e| ApiError::DatabaseError(e.to_string()))?
            .ok_or_else(|| ApiError::NotFound(format!("Idea with id {} not found", idea_id)))?;

        Ok(GetIdeaResponse { idea_id: idea.idea_id, summary: idea.summary, description: idea.description, tags: idea.tags, state: idea.state, linked_project_id: idea.linked_project_id, user_id: idea.user_id })
    }
}