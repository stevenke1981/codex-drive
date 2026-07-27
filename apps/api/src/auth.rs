use std::time::{SystemTime, UNIX_EPOCH};

use argon2::{Argon2, PasswordHash, PasswordVerifier};
use axum::{Json, extract::State, http::HeaderMap};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use uuid::Uuid;

use crate::{ApiError, db::AppState};

#[derive(Clone, Debug)]
pub struct Actor {
    pub user_id: Uuid,
    pub workspace_id: Uuid,
    pub role: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginResponse {
    pub access_token: String,
    pub workspace_id: Uuid,
    pub role: String,
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Claims {
    pub(crate) sub: Uuid,
    pub(crate) workspace_id: Uuid,
    pub(crate) exp: usize,
}

pub async fn login(
    State(state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    let email = request.email.trim().to_lowercase();
    if state.login_is_throttled(&email) {
        return Err(ApiError::Unauthorized);
    }
    let row = sqlx::query("SELECT id, password_hash FROM users WHERE email = $1")
        .bind(&email)
        .fetch_optional(&state.pool)
        .await
        .map_err(ApiError::database)?
        .ok_or_else(|| {
            state.record_failed_login(&email);
            ApiError::Unauthorized
        })?;
    let password_hash: String = row.try_get("password_hash").map_err(ApiError::database)?;
    let parsed_hash = PasswordHash::new(&password_hash).map_err(|_| {
        state.record_failed_login(&email);
        ApiError::Unauthorized
    })?;
    Argon2::default()
        .verify_password(request.password.as_bytes(), &parsed_hash)
        .map_err(|_| {
            state.record_failed_login(&email);
            ApiError::Unauthorized
        })?;

    let user_id: Uuid = row.try_get("id").map_err(ApiError::database)?;
    let membership = sqlx::query(
        "SELECT workspace_id, role::text AS role FROM workspace_members WHERE user_id = $1 ORDER BY created_at ASC LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(ApiError::database)?
    .ok_or(ApiError::Forbidden)?;
    let workspace_id: Uuid = membership
        .try_get("workspace_id")
        .map_err(ApiError::database)?;
    let role: String = membership.try_get("role").map_err(ApiError::database)?;
    let expires_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| ApiError::Internal)?
        .as_secs()
        + 900;
    let claims = Claims {
        sub: user_id,
        workspace_id,
        exp: expires_at as usize,
    };
    let access_token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(state.jwt_secret.as_bytes()),
    )
    .map_err(|_| ApiError::Internal)?;
    state.clear_failed_logins(&email);
    Ok(Json(LoginResponse {
        access_token,
        workspace_id,
        role,
    }))
}

pub async fn require_actor(headers: &HeaderMap, state: &AppState) -> Result<Actor, ApiError> {
    let bearer = bearer_token(headers)?;
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;
    let claims = decode::<Claims>(
        bearer,
        &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
        &validation,
    )
    .map_err(|_| ApiError::Unauthorized)?
    .claims;
    let membership = sqlx::query(
        "SELECT role::text AS role FROM workspace_members WHERE workspace_id = $1 AND user_id = $2",
    )
    .bind(claims.workspace_id)
    .bind(claims.sub)
    .fetch_optional(&state.pool)
    .await
    .map_err(ApiError::database)?
    .ok_or(ApiError::Forbidden)?;
    Ok(Actor {
        user_id: claims.sub,
        workspace_id: claims.workspace_id,
        role: membership.try_get("role").map_err(ApiError::database)?,
    })
}

pub fn bearer_token(headers: &HeaderMap) -> Result<&str, ApiError> {
    let value = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .ok_or(ApiError::Unauthorized)?;
    value.strip_prefix("Bearer ").ok_or(ApiError::Unauthorized)
}

pub fn may_write(role: &str) -> bool {
    matches!(role, "owner" | "admin" | "member")
}
