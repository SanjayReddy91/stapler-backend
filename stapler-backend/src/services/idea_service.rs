use sqlx::PgPool;
use crate::errors::ApiError;
use crate::models::idea::{CreateIdeaRequest, CreateIdeaResponse};
use crate::db::{repositories::idea_repository::IdeaRepository};

pub struct IdeaService;
impl IdeaService {
    pub async fn create_idea(
        pool: &PgPool,
        user_id: String,
        payload: CreateIdeaRequest,
    ) -> Result<CreateIdeaResponse, ApiError> {
        let idea = IdeaRepository::create(
            pool,
            user_id,
            payload.summary,
            payload.description,
            payload.tags,
        )
        .await
        .map_err(|e| ApiError::DatabaseError(e.to_string()))?;

        tracing::info!("Idea created with {} and stored in database:", idea.id);
        Ok(idea.into())
    }
}