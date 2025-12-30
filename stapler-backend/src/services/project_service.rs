use axum::Extension;
use sqlx::PgPool;
use crate::errors::ApiError;
use crate::models::project::{CreateProjectRequest, CreateProjectResponse};
use crate::db::{repositories::project_repository::ProjectRepository};

pub struct ProjectService;
impl ProjectService {
    pub async fn create_project(
        pool: &PgPool,
        user_id: String,
        payload: CreateProjectRequest,
    ) -> Result<CreateProjectResponse, ApiError> {
        let project = ProjectRepository::create(
            pool,
            user_id,
            payload.project_name,
            payload.repo_link,
            payload.description,
            payload.tags,
        )
        .await
        .map_err(|e| ApiError::DatabaseError(e.to_string()))?;     
        
        tracing::info!("Project created with {} and stored in database:", project.id);
        Ok(project.into())
    }
}