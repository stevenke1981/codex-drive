use std::net::SocketAddr;

use axum::{Router, routing::post};

mod chatgpt_mcp;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .json()
        .init();

    let address = SocketAddr::from(([0, 0, 0, 0], 8080));
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("failed to bind API listener");

    let application = match codex_drive_api::db::AppState::from_environment().await {
        Ok(state) => {
            let remote_mcp = Router::new()
                .route("/mcp", post(chatgpt_mcp::handle))
                .with_state(state.clone());
            codex_drive_api::app_with_state(state).merge(remote_mcp)
        }
        Err(codex_drive_api::db::StartupError::MissingDatabaseUrl) => {
            tracing::warn!("DATABASE_URL is absent; starting health-only API");
            codex_drive_api::app()
        }
        Err(error) => panic!("API startup failed: {error}"),
    };
    tracing::info!(%address, "API listening");
    axum::serve(listener, application)
        .await
        .expect("API server failed");
}
