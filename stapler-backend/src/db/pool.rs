use sqlx::{PgPool, postgres::PgPoolOptions};
use std::time::Duration;

pub async fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(10)
        // Minimum number of connections kept warm.
        // Prevents cold-start latency on first requests.
        .min_connections(2)
        .acquire_timeout(Duration::from_secs(3))
        // Close connections that have been idle for too long.
        // Prevents issues with cloud DBs dropping idle connections.
        .idle_timeout(Duration::from_secs(300)) // 5 minutes
        // Maximum lifetime of a connection before it is recycled.
        // Helps avoid long-lived connection issues.
        .max_lifetime(Duration::from_secs(1800)) // 30 minutes
        .connect(database_url)
        .await
}
