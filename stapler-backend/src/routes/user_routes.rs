use axum::{Router, routing::{post, get}};
use crate::{handlers::user_handler::{create_user, login_user, get_user}, routes::AppState};

///
/// Constructs and returns the user-related routes router.
/// Add more user routes here as needed.
/// 
pub fn user_routes() -> Router<AppState> {
    Router::new()
        .route("/signup", post(create_user))
        .route("/signin", post(login_user))
        .route("/users/:user_id", get(get_user))
}