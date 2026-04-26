

# src

## Purpose

The `src` directory contains the complete REST API backend for the stapler project, built with Rust's Axum framework and SQLx for database operations. It provides HTTP endpoints for user management, project tracking with GitHub integration, and idea submission with social features like likes.

## Key Components

- **`main.rs`**: Entry point that initializes the server, binds to configurable host/port, loads settings via dotenvy, creates a database connection pool, runs pending migrations, and starts the Axum router with CORS and HTTP tracing middleware.
- **`lib.rs`**: Minimal library entry point (typical for binary-focused Rust projects).
- **Modules**: `config` (settings management), `db` (connection pool and repositories), `errors` (centralized error handling), `handlers` (HTTP request handlers), `middleware` (JWT authentication), `models` (data structures), `routes` (routing definitions), `services` (business logic), and `utils` (ID generation, GitHub stats fetching, URL validation).

## Internal Dependencies

- **Axum** for HTTP routing and middleware
- **SQLx** with PostgreSQL for async database operations
- **dotenvy** for environment variable loading
- **serde**, **sqlx**, **chrono**, **validator_derive** for models
- **octocrab** for GitHub API integration (via utils)

## Notes

The server defaults to listening on `0.0.0.0:3000`. Application state containing the database pool and configuration is threaded through all route handlers. The architecture follows a layered design: routes → handlers → services → repositories → database.