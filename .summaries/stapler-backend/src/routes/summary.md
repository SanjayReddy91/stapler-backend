

# routes

## Purpose

Implements the routing layer for a Rust REST API built with Axum. Contains route definitions, handler logic, and middleware composition for public, protected, and internal endpoints.

## Key Components

- **`api_routes()`** in `api.rs` — Central entry point that composes three route groups: public (`/users`), protected (`/ideas`, `/projects` with `auth_middleware`), and internal (`/internal`)
- **Route modules** — `idea_routes`, `project_routes`, `user_routes`, and `internal_routes` each define handlers under common prefixes
- **`AppState`** in `mod.rs` — Provides shared state (PostgreSQL connection pool and application config) to all handlers

## Internal Dependencies

- PostgreSQL connection pool (via `AppState`)
- Application configuration (via `AppState`)
- `auth_middleware` for protecting `/ideas` and `/projects` routes

## Notes

Internal routes under `/internal` bypass authentication — a TODO item exists for future admin authentication implementation.