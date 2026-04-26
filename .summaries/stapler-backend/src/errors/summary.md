

# errors

## Purpose

Provides a centralized error handling layer for the stapler-backend HTTP server. Defines a standard error type that all API handlers can return to automatically generate proper HTTP error responses with consistent JSON formatting.

## Key Components

- **api_error.rs**: Defines the `ApiError` enum with variants for common HTTP errors (NotFound, ValidationError, Unauthorized, InternalServerError, BadRequest). Implements axum's `IntoResponse` trait to convert errors into HTTP responses with appropriate status codes and JSON bodies containing `success: false` and the error message.
- **mod.rs**: Module entry point that re-exports `ApiError` for convenient access throughout the codebase.

## Internal Dependencies

- Depends on the `axum` framework for the `IntoResponse` trait implementation.
- Consumed by all service and handler modules in the application to provide uniform error responses.

## Notes

The error format (`success: false` with a message field) is consistent across all error variants, enabling clients to handle errors uniformly regardless of the HTTP status code.