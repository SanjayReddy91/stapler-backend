use crate::{
    handlers::idea_handler::{create_idea, get_idea, like_idea, list_ideas, unlike_idea},
    routes::AppState,
};
use axum::{
    Router,
    routing::{get, post},
};

///
/// Constructs and returns the idea-related routes router.
/// Add more idea routes here as needed.
///
pub fn idea_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(create_idea).get(list_ideas))
        .route("/:idea_id", get(get_idea))
        .route("/:idea_id/actions/like", post(like_idea))
        .route("/:idea_id/actions/unlike", post(unlike_idea))
}
