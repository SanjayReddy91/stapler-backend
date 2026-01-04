use axum::{extract::Request, http::{header}, middleware::Next, response::Response};
use crate::services::user_service::UserService;
use crate::errors::ApiError;

pub async fn auth_middleware(mut request: Request, next: Next) -> Result<Response, ApiError> {
    let auth_header = request.headers()
        .get(header::AUTHORIZATION)
        .and_then(|header| header.to_str().ok())
        .ok_or_else(|| {
            ApiError::Unauthorized("Missing Authorization header".to_string())
        })?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| {
            ApiError::Unauthorized("Invalid Authorization format".to_string())
    })?;

    let claims = UserService::verify_token(token)?;

    // store user_id in request context
    request.extensions_mut().insert(claims.sub.clone());

    Ok(next.run(request).await)
}