use serde::{Deserialize, Serialize};
use std::process::Command;

#[derive(Serialize)]
pub struct Status {
    pub gateway: String,
    pub agents: u32,
    pub status: String,
}

#[derive(Serialize, Deserialize)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub model: Option<String>,
}

#[derive(Deserialize)]
pub struct ChatRequest {
    pub agent: Option<String>,
    pub message: String,
}

#[derive(Deserialize)]
pub struct ConfigGetRequest {
    pub key: String,
}

#[derive(Deserialize)]
pub struct ConfigSetRequest {
    pub key: String,
    pub value: serde_json::Value,
}

fn run_openclaw(args: &[&str]) -> Result<String, String> {
    let output = Command::new("openclaw")
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

pub async fn get_status() -> axum::Json<Status> {
    let status_output = run_openclaw(&["status", "--json"]).unwrap_or_default();
    
    // Parse basic status - simplified
    let agents = run_openclaw(&["agents", "list", "--json"])
        .map(|s| serde_json::from_str::<Vec<serde_json::Value>>(&s).map(|v| v.len()).unwrap_or(0))
        .unwrap_or(0);

    axum::Json(Status {
        gateway: "ws://127.0.0.1:18789".to_string(),
        agents: agents as u32,
        status: "running".to_string(),
    })
}

pub async fn list_agents() -> axum::Json<Vec<Agent>> {
    let output = run_openclaw(&["agents", "list", "--json"]).unwrap_or_else(|_| "[]".to_string());
    
    let agents: Vec<Agent> = serde_json::from_str(&output).unwrap_or_else(|_| {
        // Fallback: try to parse simple format
        vec![]
    });

    axum::Json(agents)
}

pub async fn chat(axum::extract::Json(req): axum::extract::Json<ChatRequest>) -> axum::Json<serde_json::Value> {
    let agent = req.agent.unwrap_or_else(|| "main".to_string());
    
    let output = run_openclaw(&[
        "agent", 
        "--local", 
        "--agent", &agent, 
        "--message", &req.message,
        "--json"
    ]);

    let result = match output {
        Ok(s) => serde_json::from_str(&s).unwrap_or(serde_json::json!({ "response": s })),
        Err(e) => serde_json::json!({ "error": e }),
    };

    axum::Json(result)
}

pub async fn config_get(axum::extract::Json(req): axum::extract::Json<ConfigGetRequest>) -> axum::Json<serde_json::Value> {
    let output = run_openclaw(&["config", "get", &req.key, "--json"]);
    
    let result = match output {
        Ok(s) => serde_json::from_str(&s).unwrap_or(serde_json::json!({ "value": s })),
        Err(e) => serde_json::json!({ "error": e }),
    };

    axum::Json(result)
}

pub async fn config_set(axum::extract::Json(req): axum::extract::Json<ConfigSetRequest>) -> axum::Json<serde_json::Value> {
    let value_str = serde_json::to_string(&req.value).unwrap_or_default();
    
    let output = run_openclaw(&[
        "config", 
        "set", 
        &req.key, 
        "--value", 
        &value_str
    ]);

    let result = match output {
        Ok(_) => serde_json::json!({ "success": true }),
        Err(e) => serde_json::json!({ "error": e }),
    };

    axum::Json(result)
}
