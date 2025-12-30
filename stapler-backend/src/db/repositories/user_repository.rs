use sqlx::PgPool;
use crate::models::user::User;

pub struct UserRepository;
impl UserRepository {
    pub async fn create(pool: &PgPool, user_id: String, username: String, password_hash: String, is_mentor: bool) -> Result<User, sqlx::Error> {
        sqlx::query_as::<_, User>(
            r#"
            INSERT INTO users (user_id, username, password_hash, is_mentor)
            VALUES ($1, $2, $3, $4)
            RETURNING user_id, username, password_hash, is_mentor
            "#
        )
        .bind(user_id)
        .bind(username)
        .bind(password_hash)
        .bind(is_mentor)
        .fetch_one(pool)
        .await
    }

    pub async fn find_by_username(pool: &PgPool, username: &str) -> Result<Option<User>, sqlx::Error> {
        let user = sqlx::query_as::<_, User>(
            r#"
            SELECT user_id, username, password_hash, is_mentor
            FROM users
            WHERE username = $1
            "#
        )
        .bind(username)
        .fetch_optional(pool)
        .await?;

        Ok(user)
    }

    pub async fn find_by_user_id(pool: &PgPool, user_id: &str) -> Result<Option<User>, sqlx::Error> {
        let user = sqlx::query_as::<_, User>(
            r#"
            SELECT user_id, username, password_hash, is_mentor
            FROM users
            WHERE user_id = $1
            "#
        )
        .bind(user_id)
        .fetch_optional(pool)
        .await?;

        Ok(user)
    }
}