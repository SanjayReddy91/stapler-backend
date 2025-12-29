use sqlx::PgPool;
use crate::models::user::User;

pub struct UserRepository;
impl UserRepository {
    pub async fn create(pool: &PgPool, username: String, password_hash: String, is_mentor: bool) -> Result<User, sqlx::Error> {
        sqlx::query_as::<_, User>(
            r#"
            INSERT INTO users (username, password_hash, is_mentor)
            VALUES ($1, $2, $3)
            RETURNING username, password_hash, is_mentor
            "#
        )
        .bind(username)
        .bind(password_hash)
        .bind(is_mentor)
        .fetch_one(pool)
        .await
    }
}