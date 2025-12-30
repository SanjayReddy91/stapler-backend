use axum::Router;
use crate::routes::AppState;

use super::user_routes;
use super::idea_routes;
use super::project_routes;

///
/// Constructs and returns the API routes router.
/// To add more route modules, nest them here.
/// 
pub fn api_routes() -> Router<AppState> {
    Router::new()
        .nest("", user_routes::user_routes())
        .nest("", idea_routes::idea_routes())
        .nest("", project_routes::project_routes())
}