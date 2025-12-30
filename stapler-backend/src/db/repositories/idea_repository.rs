use sqlx::PgPool;
use crate::models::idea::Idea;

pub struct IdeaRepository;
impl IdeaRepository {
    pub async fn create(pool: &PgPool, user_id: String, summary: String, description: String, tags: Vec<String>) -> Result<Idea, sqlx::Error> {
        sqlx::query_as::<_, Idea>(
            r#"
            INSERT INTO ideas (user_id, summary, description, tags, state)
            VALUES ($1, $2, $3, $4, 'Proposed')
            RETURNING id, summary, description, tags, state, linked_project_id
            "#
        )
        .bind(user_id)
        .bind(summary)
        .bind(description)
        .bind(tags)
        .fetch_one(pool)
        .await
    }
}