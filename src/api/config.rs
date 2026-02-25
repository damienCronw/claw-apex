use crate::model::{ConfigGetRequest, ConfigSetRequest};
use crate::service::OpenClawClient;
use std::sync::Arc;

#[derive(Clone)]
pub struct ConfigHandler {
    client: Arc<dyn OpenClawClient>,
}

impl ConfigHandler {
    pub fn new(client: Arc<dyn OpenClawClient>) -> Self {
        Self { client }
    }

    pub async fn config_get(
        &self,
        axum::extract::Json(req): axum::extract::Json<ConfigGetRequest>,
    ) -> axum::Json<serde_json::Value> {
        match self.client.config_get(&req.key) {
            Ok(s) => {
                let parsed = serde_json::from_str(&s);
                match parsed {
                    Ok(v) => axum::Json(v),
                    Err(_) => axum::Json(serde_json::json!({ "value": s })),
                }
            }
            Err(e) => axum::Json(serde_json::json!({ "error": e })),
        }
    }

    pub async fn config_set(
        &self,
        axum::extract::Json(req): axum::extract::Json<ConfigSetRequest>,
    ) -> axum::Json<serde_json::Value> {
        let value_str = serde_json::to_string(&req.value).unwrap_or_default();

        match self.client.config_set(&req.key, &value_str) {
            Ok(_) => axum::Json(serde_json::json!({ "success": true })),
            Err(e) => axum::Json(serde_json::json!({ "error": e })),
        }
    }
}
