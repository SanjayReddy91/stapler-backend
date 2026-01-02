use axum::{Router, routing::{post, get}};
use crate::{handlers::project_handler::{create_project, get_project, list_projects, like_project}, routes::AppState};

///
/// Constructs and returns the project-related routes router.
/// Add more project routes here as needed.
/// 
pub fn project_routes() -> Router<AppState> {
    Router::new()
        .route("/projects", post(create_project).get(list_projects))
        .route("/projects/:project_id", get(get_project))
        .route("/projects/:project_id/actions/like", post(like_project))
}