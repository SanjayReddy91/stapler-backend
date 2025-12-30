use sqlx::PgPool;
use crate::models::project::Project;

pub struct ProjectRepository;
impl ProjectRepository {
    pub async fn create(pool: &PgPool, user_id: String, project_name: String, repo_link: String, description: String, tags: Vec<String>) -> Result<Project, sqlx::Error>
    {
        sqlx::query_as::<_, Project>(
            r#"
            INSERT INTO projects (user_id, project_name, repo_link, description, tags)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, project_name, repo_link, description, tags, user_id
            "#
        )
        .bind(user_id)
        .bind(project_name)
        .bind(repo_link)
        .bind(description)
        .bind(tags)
        .fetch_one(pool)
        .await
    }
}