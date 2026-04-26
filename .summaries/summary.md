

# stapler-backend

## Purpose

Rust-based REST API backend for the "stapler" mentorship platform using the Axum web framework and PostgreSQL. Provides HTTP endpoints for user management, project tracking with GitHub integration, and idea submission, secured via JWT authentication.

## Key Components

- **`src/`**: Core application with Axum server, request handlers, business logic services, and data models.
- **`migrations/`**: SQL schema definitions with five core tables and five discovery views (buckets) for project categorization.
- **`scripts/`**: Shell scripts (e.g., `update_stats.sh`) for triggering backend maintenance tasks.

## Internal Dependencies

- **Database**: Requires a running PostgreSQL instance; pending migrations run automatically on startup.
- **Configuration**: Environment variables loaded via `dotenvy` for database connection strings and server settings.
- **Runtime**: Requires Rust toolchain; update stats script depends on server running on port 3000.

## Notes

Project discovery uses pre-computed database views ("buckets") rather than runtime filtering for optimized categorized rankings. Integrates with GitHub API using `octocrab` to fetch project statistics.