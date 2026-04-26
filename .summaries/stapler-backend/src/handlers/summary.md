

# handlers

## Purpose
Contains HTTP request handlers for a REST API built with Axum. Handlers follow a layered architecture, delegating business logic to service classes and returning responses wrapped in a consistent `ApiResponse<T>` format.

## Key Components
- **user_handler**: User registration, login, and retrieval
- **idea_handler**: Idea CRUD operations, like/unlike functionality, cursor-based pagination
- **project_handler**: Project management with endpoint to sync project stats from GitHub using a configured token

All handlers extract `AppState` for database access, validate payloads using the `validator` crate, log operations via `tracing`, and return `Result<Json<ApiResponse<T>>, ApiError>`.

## Internal Dependencies
- `AppState` for database connection
- `validator` crate for request payload validation
- `tracing` for operation logging
- `ApiResponse<T>` and `ApiError` for uniform response and error handling
- Middleware-provided `Extension<String>` containing `user_id` for authentication and ownership tracking

## Notes
User authentication is handled via middleware that populates `Extension<String>` with `user_id`, which handlers use for ownership verification and action tracking.