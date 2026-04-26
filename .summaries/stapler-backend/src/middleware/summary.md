

# middleware

## Purpose
Implements JWT authentication middleware for the Axum-based HTTP server. Intercepts requests to validate tokens before they reach route handlers.

## Key Components
- `auth_middleware` function: Extracts and validates Bearer tokens from Authorization headers, verifies tokens via UserService, and stores user ID in request context.
- Module file: Re-exports the middleware for use across the application.

## Internal Dependencies
Depends on UserService for token validation.