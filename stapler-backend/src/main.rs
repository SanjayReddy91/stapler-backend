mod config;
mod db;
mod errors;
mod handlers;
mod middleware;
mod models;
mod routes;
mod services;
mod utils;

use axum::Router;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "stapler_backend=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    dotenvy::dotenv().ok();
    let config = config::Config::from_env()?;

    // Create database pool
    let pool = db::pool::create_pool(&config.database_url).await?;

    // Run migrations automatically
    sqlx::migrate!("./migrations").run(&pool).await?;

    // Build router
    let app = Router::new()
        .merge(routes::api::api_routes())
        .layer(CorsLayer::permissive())
        //some changes are needed here we cant allow all the frontend origin in production
        .layer(TraceLayer::new_for_http())
        .with_state(routes::AppState {
            pool: pool,
            config: config.clone(),
        });

    let listener =
        tokio::net::TcpListener::bind(format!("{}:{}", config.server_host, config.server_port))
            .await?;
    tracing::info!(
        "Server running on {}:{}",
        config.server_host,
        config.server_port
    );

    axum::serve(listener, app).await?;

    Ok(())
}
