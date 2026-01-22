use axum::{Router, routing::post};

use crate::handlers::project_handler::update_project_stats;

use crate::routes::AppState;

///
/// This will be internal routes. No auth needed for now.
/// TODO: Will add some special auth like admin later.
pub fn internal_routes() -> Router<AppState> {
    Router::new().route("/actions/updateStats", post(update_project_stats))
}
