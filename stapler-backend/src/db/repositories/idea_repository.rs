use sqlx::PgPool;
use crate::models::idea::Idea;

pub struct IdeaRepository;
impl IdeaRepository {
    pub async fn create(pool: &PgPool, idea_id: String, user_id: String, summary: String, description: String, tags: Vec<String>) -> Result<Idea, sqlx::Error> {
        sqlx::query_as::<_, Idea>(
            r#"
            INSERT INTO ideas (idea_id, user_id, summary, description, tags, state)
            VALUES ($1, $2, $3, $4, $5, 'Proposed')
            RETURNING idea_id, summary, description, tags, state, linked_project_id, user_id
            "#
        )
        .bind(idea_id)
        .bind(user_id)
        .bind(summary)
        .bind(description)
        .bind(tags)
        .fetch_one(pool)
        .await
    }

    pub async fn find_by_idea_id(pool: &PgPool, idea_id: &str) -> Result<Option<Idea>, sqlx::Error> {
        let idea = sqlx::query_as::<_, Idea>(
            r#"
            SELECT idea_id, summary, description, tags, state, linked_project_id, user_id
            FROM ideas
            WHERE idea_id = $1
            "#
        )
        .bind(idea_id)
        .fetch_optional(pool)
        .await?;

        Ok(idea)
    }
}