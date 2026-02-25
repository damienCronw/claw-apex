use crate::model::Status;
use crate::service::OpenClawClient;
use std::sync::Arc;

#[derive(Clone)]
pub struct StatusHandler {
    client: Arc<dyn OpenClawClient>,
}

impl StatusHandler {
    pub fn new(client: Arc<dyn OpenClawClient>) -> Self {
        Self { client }
    }

    pub async fn get_status(&self) -> axum::Json<Status> {
        match self.client.get_status() {
            Ok(status) => axum::Json(status),
            Err(e) => axum::Json(Status {
                gateway: "ws://127.0.0.1:18789".to_string(),
                agents: 0,
                status: format!("error: {}", e),
            }),
        }
    }
}
