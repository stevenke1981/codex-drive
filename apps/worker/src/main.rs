use axum::{Json, Router, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct Health {
    status: &'static str,
    service: &'static str,
}

async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        service: "codex-drive-worker",
    })
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .json()
        .init();
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", 8081))
        .await
        .expect("failed to bind worker health listener");
    let health_server = axum::serve(listener, Router::new().route("/health", get(health)));
    tracing::info!("Codex Drive worker started");
    tokio::select! {
        result = health_server => result.expect("worker health server failed"),
        result = tokio::signal::ctrl_c() => result.expect("signal handler failed"),
    }
}
