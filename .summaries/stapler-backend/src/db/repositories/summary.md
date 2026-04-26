

# repositories

## Purpose

Implements the repository pattern for database access in a Rust backend, providing data access layer implementations for users, ideas, and projects using PostgreSQL with the sqlx crate.

## Key Components

- **UserRepository**: Handles basic user CRUD — creating users and finding them by username or user ID.
- **IdeaRepository**: Manages idea entities with creation, retrieval by ID, and cursor-based pagination using a composite cursor on `created_at` and `idea_id`. Implements like/unlike functionality with transactions that atomically modify `idea_likes` and update `like_count`.
- **ProjectRepository**: Provides project creation, retrieval by ID, and paginated listing. Includes `insert_project_stats` for bulk upserts of GitHub-derived statistics using `ON CONFLICT DO UPDATE`, tracking failed inserts for retry.
- **mod.rs**: Exports the three repository modules.

## Internal Dependencies

Assumes corresponding models exist in `crate::models` for each entity type. Uses `sqlx::PgPool` for async database connections.

## Notes

All repositories use async SQLx operations with `PgPool`, transactions for multi-table modifications, cursor-based pagination to avoid offset limitations, and RETURNING clauses to fetch inserted data in a single round-trip.