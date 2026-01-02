use axum::{Router, routing::{post, get}};
use crate::{handlers::idea_handler::{create_idea, get_idea, list_ideas, like_idea}, routes::AppState};

///
/// Constructs and returns the idea-related routes router.
/// Add more idea routes here as needed.
/// 
pub fn idea_routes() -> Router<AppState> {
    Router::new()
        .route("/ideas", post(create_idea).get(list_ideas))
        .route("/ideas/:idea_id", get(get_idea))
        .route("/ideas/:idea_id/actions/like", post(like_idea))
}