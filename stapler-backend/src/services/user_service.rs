use bcrypt::{hash, verify, DEFAULT_COST};
use sqlx::PgPool;
use crate::errors::ApiError;
use crate::models::user::CreateUserResponse;
use crate::models::user::LoginUserResponse;
use crate::models::user::GetUserResponse;
use crate::models::user::User;
use serde::{Serialize, Deserialize};
use chrono::{Utc, Duration};
use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey};
use crate::models::user::{CreateUserRequest, LoginUserRequest};
use crate::db::{repositories::user_repository::UserRepository};
use crate::utils::id_generator::{generate_id, EntityType};

pub struct UserService;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
}

impl UserService {
    pub async fn create_user(pool: &PgPool, payload: CreateUserRequest) -> Result<CreateUserResponse, ApiError> {
        // encrypt password
        let password_encrypted = hash(&payload.password, DEFAULT_COST)
            .map_err(|e| {
                tracing::error!("Password hashing failed: {}", e);
                ApiError::InternalServerError})?;

        // Check if user already exists
        if let Some(_) = UserRepository::find_by_username(pool, &payload.username).await.map_err(|e| {
            tracing::error!("Database error: {}", e);
            ApiError::InternalServerError})? {
            return Err(ApiError::BadRequest(format!("Username {} is already taken", payload.username)));
        }

        // User ID generation
        let user_id = generate_id(EntityType::User, payload.username.clone().as_str());
        
        // push to db
        let user: User = UserRepository::create(pool, 
            user_id,
            payload.username.clone(), 
            password_encrypted.clone(), 
            false)
            .await
            .map_err(|e| {
                tracing::error!("Database error: {}", e);
                ApiError::InternalServerError})?;

        tracing::info!("User {} created and stored in database with password: {}", payload.username, password_encrypted);
        Ok(user.into())
    }

    pub async fn login_user(pool: &PgPool, payload: LoginUserRequest) -> Result<LoginUserResponse, ApiError> {
        // Fetch user by username
        let user = UserRepository::find_by_username(pool, payload.username.as_str())
            .await
            .map_err(|e| {
                tracing::error!("Database error: {}", e);
                ApiError::InternalServerError})?
            .ok_or_else(|| ApiError::Unauthorized("Invalid username or password".to_string()))?;

        // Verify password
        let is_password_valid = verify(&payload.password, &user.password_hash)
            .map_err(|e| {
                tracing::error!("Password verification failed: {}", e);
                ApiError::InternalServerError})?;

        if !is_password_valid {
            return Err(ApiError::Unauthorized("Invalid username or password".to_string()));
        }
        tracing::info!("User {} logged in successfully", payload.username);
        
        let token = Self::generate_token(&user.user_id)?;

        Ok(LoginUserResponse { token: token, username: user.username, is_mentor: user.is_mentor } )
    }

    pub async fn get_user(pool: &PgPool, user_id: &str) -> Result<GetUserResponse, ApiError> {
        let user = UserRepository::find_by_user_id(pool, user_id)
            .await
            .map_err(|e| {
                tracing::error!("Database error: {}", e);
                ApiError::InternalServerError})?
            .ok_or_else(|| ApiError::NotFound(format!("User with ID {} not found", user_id)))?;
        Ok(GetUserResponse { user_id: user.user_id, username: user.username, is_mentor: user.is_mentor })
    }

    fn generate_token(user_id: &str) -> Result<String, ApiError> {
        let secret = std::env::var("JWT_SECRET").unwrap_or_else(|e| "use_an_actual_jwt_key_idiot".to_string());
        tracing::info!(">>> Generating token for user_id: {}", user_id);
        let now = Utc::now();
        let exp = now + Duration::days(7); // Token valid for a week

        let claims = Claims {
            sub: user_id.to_string(),
            iat: now.timestamp(),
            exp: exp.timestamp(),
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .map_err(|e| {
            tracing::error!("Token generation failed: {}", e);
            ApiError::InternalServerError})
    }

    pub fn verify_token(token: &str) -> Result<Claims, ApiError> {
        let secret = std::env::var("JWT_SECRET").unwrap_or_else(|e| "use_an_actual_jwt_key_idiot".to_string());

        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|e| ApiError::Unauthorized(format!("Token verification failed: {}", e)))?;

        let claims = token_data.claims;

        // Check if token has expired
        let now = Utc::now().timestamp();
        if now >= claims.exp {
            return Err(ApiError::Unauthorized(
                "Session expired. Please login again.".to_string()
            ));
        }

        // Additional sanity check: iat should be before exp
        if claims.iat >= claims.exp {
            return Err(ApiError::Unauthorized(
                "Invalid token: issued time is after expiration time.".to_string()
            ));
        }

        Ok(claims)
    }
}