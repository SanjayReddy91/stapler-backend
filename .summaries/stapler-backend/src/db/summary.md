

# db

## Purpose

Provides database connection infrastructure for the Rust HTTP server, exposing connection pooling and data access layer implementations via `pool` and `repositories` submodules.

## Key Components

- **mod.rs**: Module entry point, re-exports `pool` and `repositories` submodules.
- **pool.rs**: Contains `create_pool` function that initializes a PostgreSQL connection pool with SQLx — minimum 2 warm connections, max 10 concurrent, 3-second acquire timeout, connections recycled after 30 minutes or 5 minutes idle.
- **repositories/**: Implements the repository pattern for data access.
  - **UserRepository**: Basic user CRUD by username or ID.
  - **IdeaRepository**: Idea creation, retrieval by ID, cursor-based pagination, and like/unlike functionality using atomic transactions.
  - **ProjectRepository**: Project CRUD, paginated listing, and `insert_project_stats` for bulk upserts of GitHub statistics.

## Internal Dependencies

- Uses `sqlx::PgPool` for async database connections.
- Depends on `crate::models` for entity structures (User, Idea, Project).

## Notes

All repositories use async SQLx operations with `PgPool`, transactions for multi-table modifications, cursor-based pagination to avoid offset limitations, and `RETURNING` clauses for single round-trip inserts.