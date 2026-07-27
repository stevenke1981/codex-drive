use std::net::SocketAddr;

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
        Ok(state) => codex_drive_api::app_with_state(state),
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
