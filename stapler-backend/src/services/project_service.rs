use sqlx::PgPool;
use crate::errors::ApiError;
use crate::models::project::{CreateProjectRequest, CreateProjectResponse, GetProjectResponse};
use crate::db::{repositories::project_repository::ProjectRepository};
use crate::utils::id_generator::{generate_id, EntityType};

pub struct ProjectService;
impl ProjectService {
    pub async fn create_project(
        pool: &PgPool,
        user_id: String,
        payload: CreateProjectRequest,
    ) -> Result<CreateProjectResponse, ApiError> {
        let project_id = generate_id(EntityType::Project, &user_id);
        let project = ProjectRepository::create(
            pool,
            project_id,
            user_id,
            payload.project_name,
            payload.repo_link,
            payload.description,
            payload.tags,
        )
        .await
        .map_err(|e| ApiError::DatabaseError(e.to_string()))?;     
        
        tracing::info!("Project created with {} and stored in database:", project.project_id);
        Ok(project.into())
    }

    pub async fn get_project(
        pool: &PgPool,
        project_id: &str,
    ) -> Result<GetProjectResponse, ApiError> {
        let project = ProjectRepository::find_by_project_id(pool, project_id)
            .await
            .map_err(|e| ApiError::DatabaseError(e.to_string()))?
            .ok_or_else(|| ApiError::NotFound(format!("Project with id {} not found", project_id)))?;

        Ok(GetProjectResponse { project_id: project.project_id, project_name: project.project_name, repo_link: project.repo_link, description: project.description, tags: project.tags, user_id: project.user_id })
    }
}