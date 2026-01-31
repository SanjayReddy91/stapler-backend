use crate::models::idea::{Idea, IdeaSummary};
use chrono::{DateTime, Utc};
use sqlx::PgPool;

pub struct IdeaRepository;
impl IdeaRepository {
    pub async fn create(
        pool: &PgPool,
        idea_id: String,
        user_id: String,
        summary: String,
        description: String,
        tags: Vec<String>,
    ) -> Result<Idea, sqlx::Error> {
        sqlx::query_as::<_, Idea>(
            r#"
            INSERT INTO ideas (idea_id, user_id, summary, description, tags, state)
            VALUES ($1, $2, $3, $4, $5, 'open')
            RETURNING idea_id, summary, description, tags, state, linked_project_id, user_id, like_count, created_at, updated_at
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

    pub async fn find_by_idea_id(
        pool: &PgPool,
        idea_id: &str,
    ) -> Result<Option<Idea>, sqlx::Error> {
        let idea = sqlx::query_as::<_, Idea>(
            r#"
            SELECT idea_id, summary, description, tags, state, linked_project_id, user_id, like_count, created_at, updated_at
            FROM ideas
            WHERE idea_id = $1
            "#
        )
        .bind(idea_id)
        .fetch_optional(pool)
        .await?;

        Ok(idea)
    }

    pub async fn get_ideas_page(
        pool: &PgPool,
        limit: i64,
        cursor_created_at: Option<DateTime<Utc>>,
        cursor_idea_id: Option<String>,
    ) -> Result<Vec<IdeaSummary>, sqlx::Error> {
        let ideas = match (cursor_created_at, cursor_idea_id) {
            (Some(created_at), Some(idea_id)) => {
                sqlx::query_as::<_, IdeaSummary>(
                    r#"
                    SELECT idea_id, summary, tags, state, like_count, created_at
                    FROM ideas
                    WHERE (created_at, idea_id) < ($1, $2)
                    ORDER BY created_at DESC, idea_id DESC
                    LIMIT $3
                    "#,
                )
                .bind(created_at)
                .bind(idea_id)
                .bind(limit)
                .fetch_all(pool)
                .await?
            }
            _ => {
                sqlx::query_as::<_, IdeaSummary>(
                    r#"
                    SELECT idea_id, summary, tags, state, like_count, created_at
                    FROM ideas
                    ORDER BY created_at DESC, idea_id DESC
                    LIMIT $1
                    "#,
                )
                .bind(limit)
                .fetch_all(pool)
                .await?
            }
        };

        Ok(ideas)
    }

    pub async fn like_idea(pool: &PgPool, user_id: &str, idea_id: &str) -> Result<(), sqlx::Error> {
        // Start a transaction
        let mut tx = pool.begin().await?;

        // Attempt to insert a like
        let result = sqlx::query(
            r#"
            INSERT INTO idea_likes (user_id, idea_id)
            VALUES ($1, $2)
            ON CONFLICT (user_id, idea_id) DO NOTHING
            "#,
        )
        .bind(user_id)
        .bind(idea_id)
        .execute(&mut *tx)
        .await?;

        // If like already exist then dont update.
        let was_inserted = result.rows_affected() > 0;

        // If a new like was inserted, increment the idea's like count
        if was_inserted {
            sqlx::query("UPDATE ideas SET like_count = like_count + 1 WHERE idea_id = $1")
                .bind(idea_id)
                .execute(&mut *tx)
                .await?;
        }

        tx.commit().await?;
        Ok(())
    }

    pub async fn unlike_idea(
        pool: &PgPool,
        user_id: &str,
        idea_id: &str,
    ) -> Result<(), sqlx::Error> {
        // Start a transaction
        let mut tx = pool.begin().await?;

        // Attempt to delete a like
        let result = sqlx::query(
            r#"
            DELETE FROM idea_likes WHERE user_id = $1 AND idea_id = $2
            "#,
        )
        .bind(user_id)
        .bind(idea_id)
        .execute(&mut *tx)
        .await?;

        let was_deleted = result.rows_affected() > 0;

        // If a like was deleted, decrement the like count only if greater than zero
        if was_deleted {
            sqlx::query(
                "UPDATE ideas SET like_count = like_count - 1 WHERE idea_id = $1 AND like_count > 0"
            )
            .bind(idea_id)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(())
    }
}
