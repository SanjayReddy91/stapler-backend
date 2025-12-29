use axum::Router;
use crate::routes::AppState;

use super::user_routes;

///
/// Constructs and returns the API routes router.
/// To add more route modules, nest them here.
/// 
pub fn api_routes() -> Router<AppState> {
    Router::new()
        .nest("", user_routes::user_routes())
}