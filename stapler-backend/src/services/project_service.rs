use std::mem::min_align_of;

use crate::db::repositories::project_repository::ProjectRepository;
use crate::errors::ApiError;
use crate::models::project::{
    CreateProjectRequest, CreateProjectResponse, GetProjectResponse, ListProjectsResponse,
    ProjectStatsFromGithub,
};
use crate::utils::{
    id_generator::{EntityType, generate_id},
    project_stats_fetcher::fetch_project_stats_paralelly,
    url_checker::is_valid_git_url,
};
use chrono::{DateTime, Utc};
use sqlx::PgPool;

pub struct ProjectService;
impl ProjectService {
    pub async fn create_project(
        pool: &PgPool,
        user_id: String,
        payload: CreateProjectRequest,
    ) -> Result<CreateProjectResponse, ApiError> {
        let project_id = generate_id(EntityType::Project, &user_id);
        if is_valid_git_url(&payload.repo_link) == false {
            return Err(ApiError::BadRequest(format!(
                "Repository link {} is not a valid git URL",
                payload.repo_link
            )));
        }

        let project = ProjectRepository::create(
            pool,
            project_id,
            user_id,
            payload.project_name,
            payload.repo_link,
            payload.description,
            payload.tags,
            payload.difficulty,
        )
        .await
        .map_err(|e| {
            tracing::error!("Database error: {}", e);
            ApiError::InternalServerError
        })?;

        tracing::info!(
            "Project created with {} and stored in database:",
            project.project_id
        );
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
                ApiError::InternalServerError
            })?
            .ok_or_else(|| {
                ApiError::NotFound(format!("Project with id {} not found", project_id))
            })?;

        Ok(GetProjectResponse {
            project_id: project.project_id,
            project_name: project.project_name,
            repo_link: project.repo_link,
            description: project.description,
            tags: project.tags,
            user_id: project.user_id,
            like_count: project.like_count,
            difficulty: project.difficulty,
            created_at: project.created_at,
            updated_at: project.updated_at,
        })
    }

    pub async fn get_projects_page(
        pool: &PgPool,
        limit: i64,
        cursor_created_at: Option<DateTime<Utc>>,
        cursor_project_id: Option<String>,
    ) -> Result<ListProjectsResponse, ApiError> {
        let projects =
            ProjectRepository::get_projects_page(pool, limit, cursor_created_at, cursor_project_id)
                .await
                .map_err(|e| {
                    tracing::error!("Database error: {}", e);
                    ApiError::InternalServerError
                })?;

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
                ApiError::InternalServerError
            })?;
        Ok(())
    }

    ///
    /// Update every 24 hrs -> need a cron to run this.
    /// Assuming all API calls and DB writes will succeed for now.
    /// TODO: If anything fails need to retry them, store in queue
    /// Should be idempotent
    pub async fn update_project_stats(pool: &PgPool, token: String) -> Result<(), ApiError> {
        tracing::info!("Starting update of project stats at service...");
        let mut cursor_created_at: Option<DateTime<Utc>> = None;
        let mut cursor_project_id: Option<String> = None;

        let mut project_stats_from_github: Vec<ProjectStatsFromGithub> = Vec::new();

        let page_size: usize = 100;
        loop {
            let projects = Self::get_projects_page(
                pool,
                page_size as i64,
                cursor_created_at,
                cursor_project_id,
            )
            .await?;

            // fetch from github
            let mut project_stats =
                fetch_project_stats_paralelly(projects.projects.clone(), &token, 50)
                    .await
                    .map_err(|e| {
                        tracing::error!("Github project stats fetch error: {}", e);
                        ApiError::InternalServerError
                    })?;
            // insert into vector
            project_stats_from_github.append(&mut project_stats);

            // insert into DB when at least 500 stats have been accumulated
            if project_stats_from_github.len() >= 500 {
                ProjectRepository::insert_project_stats(pool, &project_stats_from_github)
                    .await
                    .map_err(|e| {
                        tracing::error!("Database error: {}", e);
                        ApiError::InternalServerError
                    })?;
                project_stats_from_github.clear();
            }

            if projects.projects.len() < page_size {
                // insert before exiting the loop
                ProjectRepository::insert_project_stats(pool, &project_stats_from_github)
                    .await
                    .map_err(|e| {
                        tracing::error!("Database error: {}", e);
                        ApiError::InternalServerError
                    })?;
                project_stats_from_github.clear();
                break;
            }
            cursor_created_at = Some(projects.projects.get(page_size - 1).unwrap().created_at);
            cursor_project_id = Some(
                projects
                    .projects
                    .get(page_size - 1)
                    .unwrap()
                    .project_id
                    .clone(),
            );
        }

        Ok(())
    }
}
