use axum::{Json, Router, routing::get};
use serde::Serialize;

#[derive(Serialize)]
pub struct Health {
    status: &'static str,
    service: &'static str,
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

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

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
}
