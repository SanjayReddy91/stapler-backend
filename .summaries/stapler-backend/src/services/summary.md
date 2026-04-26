

# services

## Purpose

Implements the service layer for the stapler-backend REST API, containing business logic for three core domain entities: users, ideas, and projects. Services handle authentication, data operations, and external integrations while delegating persistence to repository structs.

## Key Components

- **UserService** — Authentication with bcrypt password hashing, JWT token generation/verification (7-day validity), and user CRUD operations. Tokens use a secret from environment variables.
- **IdeaService** — Manages ideas with create, read, paginated list, and like/unlike social features. Uses cursor-based pagination combining `created_at` and `idea_id`.
- **ProjectService** — Handles project creation with Git URL validation, retrieval, and batch stats updating. Fetches metadata from GitHub in parallel (100 projects per batch, 500 stats per insert).

All services follow a consistent pattern: accept a database pool, delegate persistence to repositories, wrap errors with tracing, and return typed response models.

## Internal Dependencies

- Database pool for persistence operations
- Repository structs for data access
- Shared utilities for ID generation (prefixed by entity type)
- Error types defined elsewhere in the codebase

## Notes

Cursor-based pagination for ideas combines `created_at` and `idea_id` to ensure stable, ordered results across pages.