use std::sync::Arc;
use axum::{
    extract::State,
    routing::{get, post},
    Router,
};
use tower_http::cors::{Any, CorsLayer};

mod api;
mod model;
mod service;
mod websocket;

use api::{ChatHandler, ConfigHandler, StatusHandler};
use service::{OpenClawClient, OpenClawClientImpl};

#[derive(Clone)]
struct AppState {
    status: StatusHandler,
    chat: ChatHandler,
    config: ConfigHandler,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let client: Arc<dyn OpenClawClient> = Arc::new(OpenClawClientImpl::new());

    let state = AppState {
        status: StatusHandler::new(Arc::clone(&client)),
        chat: ChatHandler::new(Arc::clone(&client)),
        config: ConfigHandler::new(Arc::clone(&client)),
    };

    let app: Router = Router::new()
        .route("/api/status", get(status_handler))
        .route("/api/agents", get(agents_handler))
        .route("/api/chat", post(chat_handler))
        .route("/api/config/get", post(config_handler))
        .route("/api/config/set", post(config_handler))
        .route("/ws/chat", get(websocket::chat_handler))
        .with_state(state)
        .layer(cors);

    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], 8081));
    tracing::info!("Clawsucker listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn status_handler(State(state): State<AppState>) -> axum::Json<model::Status> {
    state.status.get_status().await
}

async fn agents_handler(State(state): State<AppState>) -> axum::Json<Vec<model::Agent>> {
    state.chat.list_agents().await
}

async fn chat_handler(
    State(state): State<AppState>,
    req: axum::extract::Json<model::ChatRequest>,
) -> axum::Json<serde_json::Value> {
    state.chat.chat(req).await
}

async fn config_handler(
    State(state): State<AppState>,
    req: axum::extract::Json<model::ConfigGetRequest>,
) -> axum::Json<serde_json::Value> {
    state.config.config_get(req).await
}
