pub mod api;
pub mod idea_routes;
pub mod internal_routes;
pub mod project_routes;
pub mod user_routes;

use crate::config::Config;
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Config,
}
