use crate::{
    handlers::project_handler::{
        create_project, get_project, like_project, list_projects, update_project_stats,
    },
    routes::AppState,
};
use axum::{
    Router,
    routing::{get, post},
};

///
/// Constructs and returns the project-related routes router.
/// Add more project routes here as needed.
///
pub fn project_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(create_project).get(list_projects))
        .route("/:project_id", get(get_project))
        .route("/:project_id/actions/like", post(like_project))
        .route(
            "/internal/projects/actions/updateStats",
            post(update_project_stats),
        )
}
