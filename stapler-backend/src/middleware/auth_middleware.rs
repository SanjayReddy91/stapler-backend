use axum::{extract::Request, http::{header}, middleware::Next, response::Response};
use crate::services::user_service::UserService;
use crate::errors::ApiError;

pub async fn auth_middleware(mut request: Request, next: Next) -> Result<Response, ApiError> {
    let auth_header = request.headers()
        .get(header::AUTHORIZATION)
        .and_then(|header| header.to_str().ok());

    let token = match auth_header {
        Some(header_value) if header_value.starts_with("Bearer ") => {
            Some(header_value.trim_start_matches("Bearer ").to_string())
        },
        _ => return Err(ApiError::Unauthorized("Missing or invalid Authorization header".to_string())),
    };

    let claims = UserService::verify_token(token.unwrap().as_str())
        .map_err(|e| ApiError::Unauthorized("Missing or invalid Authorization header".to_string()));
    // Insert username into request extensions for use in handlers
    request.extensions_mut().insert(claims.unwrap().sub.clone());

    Ok(next.run(request).await)
}