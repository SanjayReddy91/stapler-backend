

# stapler-backend

## Purpose
A Rust-based REST API backend for the "stapler" mentorship platform. It uses the Axum web framework and PostgreSQL to expose HTTP endpoints for user management, project tracking (with GitHub integration), and idea submission, secured via JWT authentication.

## Key Components
- **`src/`**: The core application containing the Axum server, request handlers, business logic services, and data models.
- **`migrations/`**: SQL definitions for the database schema, including five core tables and five discovery views (buckets) for project categorization.
- **`scripts/`**: Operational shell scripts (e.g., `update_stats.sh`) for triggering backend maintenance tasks.

## Internal Dependencies
- **Database**: Requires a running PostgreSQL instance; the application automatically runs pending migrations on startup.
- **Configuration**: Relies on environment variables (loaded via `dotenvy`) for database connection strings and server settings.
- **Runtime Environment**: Requires the Rust toolchain; the update stats script depends on the server running locally on port 3000.

## Notes
- Project discovery uses pre-computed database views ("buckets") rather than runtime filtering, optimizing performance for categorized rankings.
- Integrates with the GitHub API using `octocrab` to fetch project statistics.