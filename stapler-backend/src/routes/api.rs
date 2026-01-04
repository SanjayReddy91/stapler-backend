use axum::Router;
use axum::middleware;
use crate::routes::AppState;

use super::user_routes;
use super::idea_routes;
use super::project_routes;

use crate::middleware::auth_middleware::auth_middleware;

///
/// Constructs and returns the API routes router.
/// To add more route modules, nest them here.
/// 
pub fn api_routes() -> Router<AppState> {
    let public_routes = Router::new()
        .nest("/users", user_routes::user_routes());

    let protected_routes = Router::new()
        .nest("/ideas", idea_routes::idea_routes())
        .nest("/projects", project_routes::project_routes())
        .route_layer(middleware::from_fn(auth_middleware));

    Router::new()
        .nest("/api/v1", Router::new()
            .merge(public_routes)
            .merge(protected_routes)
        )
}