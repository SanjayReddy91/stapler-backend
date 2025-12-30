use axum::{Router, routing::post};
use crate::{handlers::project_handler::create_project, routes::AppState};

///
/// Constructs and returns the project-related routes router.
/// Add more project routes here as needed.
/// 
pub fn project_routes() -> Router<AppState> {
    Router::new()
        .route("/projects", post(create_project))
}