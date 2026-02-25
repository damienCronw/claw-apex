use axum::{
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber;

mod api;
mod websocket;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app: Router = Router::new()
        .route("/api/status", get(api::get_status))
        .route("/api/agents", get(api::list_agents))
        .route("/api/chat", post(api::chat))
        .route("/api/config/get", post(api::config_get))
        .route("/api/config/set", post(api::config_set))
        .route("/ws/chat", get(websocket::chat_handler))
        .layer(cors);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8081));
    tracing::info!("Clawsucker listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
