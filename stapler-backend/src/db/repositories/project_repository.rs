use sqlx::PgPool;
use crate::models::project::Project;

pub struct ProjectRepository;
impl ProjectRepository {
    pub async fn create(pool: &PgPool, project_id: String, user_id: String, project_name: String, repo_link: String, description: String, tags: Vec<String>) -> Result<Project, sqlx::Error>
    {
        sqlx::query_as::<_, Project>(
            r#"
            INSERT INTO projects (project_id, user_id, project_name, repo_link, description, tags)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING project_id, project_name, repo_link, description, tags, user_id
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
            SELECT project_id, project_name, repo_link, description, tags, user_id
            FROM projects
            WHERE project_id = $1
            "#
        )
        .bind(project_id)
        .fetch_optional(pool)
        .await?;

        Ok(project)
    }
}