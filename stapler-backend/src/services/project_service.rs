use sqlx::PgPool;
use crate::errors::ApiError;
use crate::models::project::{CreateProjectRequest, CreateProjectResponse, GetProjectResponse, ListProjectsResponse};
use crate::db::{repositories::project_repository::ProjectRepository};
use crate::utils::{id_generator::{generate_id, EntityType}, url_checker::is_valid_git_url};
use chrono::{DateTime, Utc};

pub struct ProjectService;
impl ProjectService {
    pub async fn create_project(
        pool: &PgPool,
        user_id: String,
        payload: CreateProjectRequest,
    ) -> Result<CreateProjectResponse, ApiError> {
        let project_id = generate_id(EntityType::Project, &user_id);
        if is_valid_git_url(&payload.repo_link) == false {
            return Err(ApiError::BadRequest(format!("Repository link {} is not a valid git URL", payload.repo_link)));
        }
        
        let project = ProjectRepository::create(
            pool,
            project_id,
            user_id,
            payload.project_name,
            payload.repo_link,
            payload.description,
            payload.tags,
            payload.difficulty
        )
        .await
        .map_err(|e| {
                tracing::error!("Database error: {}", e);
                ApiError::InternalServerError})?;     
        
        tracing::info!("Project created with {} and stored in database:", project.project_id);
        Ok(project.into())
    }

    pub async fn get_project(
        pool: &PgPool,
        project_id: &str,
    ) -> Result<GetProjectResponse, ApiError> {
        let project = ProjectRepository::find_by_project_id(pool, project_id)
            .await
            .map_err(|e| {
                tracing::error!("Database error: {}", e);
                ApiError::InternalServerError})?
            .ok_or_else(|| ApiError::NotFound(format!("Project with id {} not found", project_id)))?;

        Ok(GetProjectResponse { project_id: project.project_id, 
            project_name: project.project_name, 
            repo_link: project.repo_link, 
            description: project.description, 
            tags: project.tags, 
            user_id: project.user_id ,
            like_count: project.like_count, 
            difficulty: project.difficulty,
            created_at: project.created_at, 
            updated_at: project.updated_at })
    }

    pub async fn get_projects_page(
        pool: &PgPool,
        limit: i64,
        cursor_created_at: Option<DateTime<Utc>>,
        cursor_project_id: Option<String>,
    ) -> Result<ListProjectsResponse, ApiError> {
        let projects = ProjectRepository::get_projects_page(pool, limit, cursor_created_at, cursor_project_id)
            .await
            .map_err(|e| {
                tracing::error!("Database error: {}", e);
                ApiError::InternalServerError})?;

        Ok(ListProjectsResponse { projects })
    }

    pub async fn like_project(
        pool: &PgPool,
        user_id: &str,
        project_id: &str,
    ) -> Result<(), ApiError> {
        ProjectRepository::like_project(pool, user_id, project_id)
            .await
            .map_err(|e| {
                tracing::error!("Database error: {}", e);
                ApiError::InternalServerError})?;
        Ok(())
    }
}