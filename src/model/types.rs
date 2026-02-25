use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub gateway: String,
    pub agents: u32,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: String,
    #[serde(alias = "identityName")]
    pub name: Option<String>,
    pub model: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChatRequest {
    pub agent: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConfigGetRequest {
    pub key: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConfigSetRequest {
    pub key: String,
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn err(error: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(error),
        }
    }
}
