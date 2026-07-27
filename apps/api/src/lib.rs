pub mod auth;
pub mod db;
pub mod mcp;

use axum::{
    Json, Router,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use serde::Serialize;

use crate::db::AppState;

#[derive(Serialize)]
pub struct Health {
    status: &'static str,
    service: &'static str,
}

#[derive(Serialize)]
struct ErrorBody {
    error: ErrorDetail,
}

#[derive(Serialize)]
struct ErrorDetail {
    code: &'static str,
    message: String,
}

#[derive(Debug)]
pub enum ApiError {
    Unauthorized,
    Forbidden,
    NotFound,
    Conflict(String),
    BadRequest(String),
    NotImplemented(String),
    Internal,
}

impl ApiError {
    pub fn database(_error: impl std::error::Error) -> Self {
        tracing::error!(error = %_error, "database request failed");
        Self::Internal
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            Self::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "Authentication is required".into(),
            ),
            Self::Forbidden => (
                StatusCode::FORBIDDEN,
                "forbidden",
                "This action is not permitted".into(),
            ),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "not_found",
                "The requested resource was not found".into(),
            ),
            Self::Conflict(message) => (StatusCode::CONFLICT, "conflict", message),
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, "bad_request", message),
            Self::NotImplemented(message) => {
                (StatusCode::NOT_IMPLEMENTED, "not_implemented", message)
            }
            Self::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
                "The request could not be completed".into(),
            ),
        };
        (
            status,
            Json(ErrorBody {
                error: ErrorDetail { code, message },
            }),
        )
            .into_response()
    }
}

async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        service: "codex-drive-api",
    })
}

pub fn app() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/v1/health", get(health))
}

pub fn app_with_state(state: AppState) -> Router {
    Router::<AppState>::new()
        .route("/health", get(health))
        .route("/api/v1/health", get(health))
        .route("/api/v1/auth/login", post(auth::login))
        .route("/api/v1/pat", post(mcp::create_pat).get(mcp::list_pats))
        .route("/api/v1/pat/{id}", delete(mcp::revoke_pat))
        .route("/api/v1/mcp", post(mcp::invoke_mcp))
        .route("/api/v1/audit", get(mcp::list_audit_events))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use argon2::{Argon2, PasswordHasher, password_hash::SaltString};
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use http_body_util::BodyExt;
    use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
    use serde_json::{Value, json};
    use sqlx::{PgPool, postgres::PgPoolOptions};
    use tower::ServiceExt;
    use uuid::Uuid;

    #[tokio::test]
    async fn returns_versioned_health_response() {
        let response = super::app()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/health")
                    .body(Body::empty())
                    .expect("health request"),
            )
            .await
            .expect("health response");
        assert_eq!(response.status(), 200);
        let body = response.into_body().collect().await.expect("health body");
        assert_eq!(
            body.to_bytes(),
            r#"{"status":"ok","service":"codex-drive-api"}"#
        );
    }

    #[tokio::test]
    #[ignore = "requires TEST_DATABASE_URL pointing at a dedicated codex_drive_test database"]
    async fn mcp_pat_scope_boundary_and_audit_flow() {
        let database_url = std::env::var("TEST_DATABASE_URL")
            .expect("TEST_DATABASE_URL is required for destructive integration tests");
        let database_name = database_url
            .split('?')
            .next()
            .and_then(|value| value.rsplit('/').next())
            .expect("database name in TEST_DATABASE_URL");
        assert!(
            database_name.starts_with("codex_drive_test"),
            "TEST_DATABASE_URL must target a dedicated codex_drive_test database"
        );
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .connect(&database_url)
            .await
            .expect("local integration database");
        sqlx::migrate!("../../migrations")
            .run(&pool)
            .await
            .expect("migrations");
        sqlx::query("TRUNCATE audit_events, personal_access_tokens, file_versions, nodes, workspace_members, workspaces, users CASCADE").execute(&pool).await.expect("clean integration database");

        let workspace_id = seed_owner(&pool).await;
        let state = super::db::AppState::for_test(pool);
        let app = super::app_with_state(state.clone());
        let (_, login) = call(
            &app,
            "POST",
            "/api/v1/auth/login",
            None,
            Some(json!({"email":"owner@example.test","password":"integration-test-password"})),
        )
        .await;
        let access_token = login["accessToken"]
            .as_str()
            .expect("access token")
            .to_owned();
        let claims = decode::<super::auth::Claims>(
            &access_token,
            &DecodingKey::from_secret(b"test-jwt-secret"),
            &Validation::new(Algorithm::HS256),
        )
        .expect("valid test access token")
        .claims;
        assert_eq!(claims.workspace_id, workspace_id);
        assert_eq!(
            workspace_id.to_string(),
            login["workspaceId"].as_str().expect("workspace id")
        );
        let (broad_status, broad_pat) = call(
            &app,
            "POST",
            "/api/v1/pat",
            Some(&access_token),
            Some(json!({"name":"broad","scopes":["drive.mkdir","drive.list","drive.stat"]})),
        )
        .await;
        assert_eq!(broad_status, StatusCode::OK, "PAT creation: {broad_pat}");
        let broad_token = broad_pat["token"]
            .as_str()
            .expect("one-time PAT")
            .to_owned();
        let (_, allowed) = call(
            &app,
            "POST",
            "/api/v1/mcp",
            Some(&broad_token),
            Some(json!({"tool":"drive.mkdir","arguments":{"name":"Allowed"}})),
        )
        .await;
        let allowed_id =
            Uuid::parse_str(allowed["data"]["id"].as_str().expect("allowed folder id"))
                .expect("uuid");
        let (_, outside) = call(
            &app,
            "POST",
            "/api/v1/mcp",
            Some(&broad_token),
            Some(json!({"tool":"drive.mkdir","arguments":{"name":"Outside"}})),
        )
        .await;
        let outside_id = outside["data"]["id"]
            .as_str()
            .expect("outside folder id")
            .to_owned();

        let (restricted_status, restricted_pat) = call(&app, "POST", "/api/v1/pat", Some(&access_token), Some(json!({"name":"restricted","scopes":["drive.list","drive.stat"],"folderBoundaryId":allowed_id}))).await;
        assert_eq!(
            restricted_status,
            StatusCode::OK,
            "restricted PAT creation: {restricted_pat}"
        );
        let restricted_token = restricted_pat["token"]
            .as_str()
            .expect("restricted PAT")
            .to_owned();
        let boundary_delete = sqlx::query("DELETE FROM nodes WHERE id = $1")
            .bind(allowed_id)
            .execute(&state.pool)
            .await;
        assert!(
            boundary_delete.is_err(),
            "a PAT boundary folder must not be deletable"
        );
        let (list_status, _) = call(
            &app,
            "POST",
            "/api/v1/mcp",
            Some(&restricted_token),
            Some(json!({"tool":"drive.list","arguments":{}})),
        )
        .await;
        assert_eq!(list_status, StatusCode::OK);
        let (outside_status, _) = call(
            &app,
            "POST",
            "/api/v1/mcp",
            Some(&restricted_token),
            Some(json!({"tool":"drive.stat","arguments":{"id":outside_id}})),
        )
        .await;
        assert_eq!(outside_status, StatusCode::FORBIDDEN);

        let (_, pat_list) = call(&app, "GET", "/api/v1/pat", Some(&access_token), None).await;
        assert!(
            pat_list
                .as_array()
                .expect("PAT list")
                .iter()
                .all(|pat| pat.get("token").is_none())
        );
        let (_, audit_events) = call(&app, "GET", "/api/v1/audit", Some(&access_token), None).await;
        assert!(
            audit_events
                .as_array()
                .expect("audit events")
                .iter()
                .any(|event| event["action"] == "mcp.invoke")
        );

        let restricted_id = restricted_pat["id"].as_str().expect("restricted PAT id");
        let (revoke_status, _) = call(
            &app,
            "DELETE",
            &format!("/api/v1/pat/{restricted_id}"),
            Some(&access_token),
            None,
        )
        .await;
        assert_eq!(revoke_status, StatusCode::OK);
        let (revoked_status, _) = call(
            &app,
            "POST",
            "/api/v1/mcp",
            Some(&restricted_token),
            Some(json!({"tool":"drive.list","arguments":{}})),
        )
        .await;
        assert_eq!(revoked_status, StatusCode::UNAUTHORIZED);

        for _ in 0..5 {
            let (status, _) = call(
                &app,
                "POST",
                "/api/v1/auth/login",
                None,
                Some(json!({"email":"owner@example.test","password":"wrong-password"})),
            )
            .await;
            assert_eq!(status, StatusCode::UNAUTHORIZED);
        }
        let (throttled_status, _) = call(
            &app,
            "POST",
            "/api/v1/auth/login",
            None,
            Some(json!({"email":"owner@example.test","password":"integration-test-password"})),
        )
        .await;
        assert_eq!(throttled_status, StatusCode::UNAUTHORIZED);
    }

    async fn seed_owner(pool: &PgPool) -> Uuid {
        let salt = SaltString::encode_b64(&[7_u8; 16]).expect("salt");
        let password_hash = Argon2::default()
            .hash_password(b"integration-test-password", &salt)
            .expect("password hash")
            .to_string();
        let user_id = sqlx::query_scalar::<_, Uuid>(
            "INSERT INTO users (email, password_hash) VALUES ($1, $2) RETURNING id",
        )
        .bind("owner@example.test")
        .bind(password_hash)
        .fetch_one(pool)
        .await
        .expect("owner");
        let workspace_id = sqlx::query_scalar::<_, Uuid>("INSERT INTO workspaces (name, quota_bytes) VALUES ('Integration', 1048576) RETURNING id").fetch_one(pool).await.expect("workspace");
        sqlx::query(
            "INSERT INTO workspace_members (workspace_id, user_id, role) VALUES ($1, $2, 'owner')",
        )
        .bind(workspace_id)
        .bind(user_id)
        .execute(pool)
        .await
        .expect("membership");
        workspace_id
    }

    async fn call(
        app: &super::Router,
        method: &str,
        uri: &str,
        bearer: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut builder = Request::builder().method(method).uri(uri);
        if let Some(token) = bearer {
            builder = builder.header("authorization", format!("Bearer {token}"));
        }
        if body.is_some() {
            builder = builder.header("content-type", "application/json");
        }
        let request = builder
            .body(
                body.map(|value| Body::from(value.to_string()))
                    .unwrap_or_else(Body::empty),
            )
            .expect("request");
        if bearer.is_some() {
            assert!(request.headers().contains_key("authorization"));
        }
        let response = app.clone().oneshot(request).await.expect("response");
        let status = response.status();
        let bytes = response
            .into_body()
            .collect()
            .await
            .expect("body")
            .to_bytes();
        let json = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).expect("JSON response")
        };
        (status, json)
    }
}
