pub mod api;
pub mod user_routes;
pub mod idea_routes;
pub mod project_routes;

use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
}