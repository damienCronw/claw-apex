use crate::model::{Agent, ChatRequest};
use crate::service::OpenClawClient;
use std::sync::Arc;

#[derive(Clone)]
pub struct ChatHandler {
    client: Arc<dyn OpenClawClient>,
}

impl ChatHandler {
    pub fn new(client: Arc<dyn OpenClawClient>) -> Self {
        Self { client }
    }

    pub async fn list_agents(&self) -> axum::Json<Vec<Agent>> {
        match self.client.list_agents() {
            Ok(agents) => axum::Json(agents),
            Err(_) => axum::Json(vec![]),
        }
    }

    pub async fn chat(
        &self,
        axum::extract::Json(req): axum::extract::Json<ChatRequest>,
    ) -> axum::Json<serde_json::Value> {
        let agent = req.agent.unwrap_or_else(|| "main".to_string());

        match self.client.chat(&agent, &req.message) {
            Ok(s) => {
                let parsed = serde_json::from_str(&s);
                match parsed {
                    Ok(v) => axum::Json(v),
                    Err(_) => axum::Json(serde_json::json!({ "response": s })),
                }
            }
            Err(e) => axum::Json(serde_json::json!({ "error": e })),
        }
    }
}
