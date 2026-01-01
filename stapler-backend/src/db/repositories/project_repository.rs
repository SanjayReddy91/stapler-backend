use sqlx::PgPool;
use crate::models::project::{Project, ProjectSummary};
use chrono::{DateTime, Utc};

pub struct ProjectRepository;
impl ProjectRepository {
    pub async fn create(pool: &PgPool, project_id: String, user_id: String, project_name: String, repo_link: String, description: String, tags: Vec<String>) -> Result<Project, sqlx::Error>
    {
        sqlx::query_as::<_, Project>(
            r#"
            INSERT INTO projects (project_id, user_id, project_name, repo_link, description, tags)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING project_id, project_name, repo_link, description, tags, user_id, created_at, updated_at
            "#
        )
        .bind(project_id)
        .bind(user_id)
        .bind(project_name)
        .bind(repo_link)
        .bind(description)
        .bind(tags)
        .fetch_one(pool)
        .await
    }

    pub async fn find_by_project_id(pool: &PgPool, project_id: &str) -> Result<Option<Project>, sqlx::Error> {
        let project = sqlx::query_as::<_, Project>(
            r#"
            SELECT project_id, project_name, repo_link, description, tags, user_id, created_at, updated_at
            FROM projects
            WHERE project_id = $1
            "#
        )
        .bind(project_id)
        .fetch_optional(pool)
        .await?;

        Ok(project)
    }

    pub async fn get_projects_page(pool: &PgPool, limit: i64, cursor_created_at: Option<DateTime<Utc>>, cursor_project_id: Option<String>) -> Result<Vec<ProjectSummary>, sqlx::Error> {
        let projects = match (cursor_created_at, cursor_project_id) {
            (Some(created_at), Some(project_id)) => {
                sqlx::query_as::<_,ProjectSummary>(
                    r#"
                    SELECT project_id, project_name, tags, created_at
                    FROM projects
                    WHERE (created_at, project_id) < ($1, $2)
                    ORDER BY created_at DESC, project_id DESC
                    LIMIT $3
                    "#,
                )
                .bind(created_at)
                .bind(project_id)
                .bind(limit)
                .fetch_all(pool)
                .await?
            }
            _ => {
                sqlx::query_as::<_,ProjectSummary>(
                    r#"
                    SELECT project_id, project_name, tags, created_at 
                    FROM projects
                    ORDER BY created_at DESC, project_id DESC
                    LIMIT $1
                    "#,
                )
                .bind(limit)
                .fetch_all(pool)
                .await?
            }
        };
        Ok(projects)
    }
}