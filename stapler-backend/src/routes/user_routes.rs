use axum::{Router, routing::post};
use crate::{handlers::user_handler::create_user, routes::AppState};

///
/// Constructs and returns the user-related routes router.
/// Add more user routes here as needed.
/// 
pub fn user_routes() -> Router<AppState> {
    Router::new()
        .route("/users", post(create_user))
}