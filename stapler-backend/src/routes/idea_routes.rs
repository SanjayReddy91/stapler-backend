use axum::{Router, routing::post};
use crate::{handlers::idea_handler::create_idea, routes::AppState};

///
/// Constructs and returns the idea-related routes router.
/// Add more idea routes here as needed.
/// 
pub fn idea_routes() -> Router<AppState> {
    Router::new()
        .route("/ideas", post(create_idea))
}