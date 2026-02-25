use crate::model::{Agent, Status};
use std::process::Command;

pub trait OpenClawClient: Send + Sync {
    fn get_status(&self) -> Result<Status, String>;
    fn list_agents(&self) -> Result<Vec<Agent>, String>;
    fn chat(&self, agent: &str, message: &str) -> Result<String, String>;
    fn config_get(&self, key: &str) -> Result<String, String>;
    fn config_set(&self, key: &str, value: &str) -> Result<(), String>;
}

pub struct OpenClawClientImpl;

impl OpenClawClientImpl {
    pub fn new() -> Self {
        Self
    }
}

impl OpenClawClient for OpenClawClientImpl {
    fn get_status(&self) -> Result<Status, String> {
        let agents = Self::list_agents(self)?;
        Ok(Status {
            gateway: "ws://127.0.0.1:18789".to_string(),
            agents: agents.len() as u32,
            status: "running".to_string(),
        })
    }

    fn list_agents(&self) -> Result<Vec<Agent>, String> {
        let output = Self::run_openclaw(&["agents", "list", "--json"])?;
        let agents: Vec<Agent> = serde_json::from_str(&output).map_err(|e| e.to_string())?;
        Ok(agents)
    }

    fn chat(&self, agent: &str, message: &str) -> Result<String, String> {
        let output = Self::run_openclaw(&[
            "agent",
            "--local",
            "--agent",
            agent,
            "--message",
            message,
            "--json",
        ])?;
        Ok(output)
    }

    fn config_get(&self, key: &str) -> Result<String, String> {
        Self::run_openclaw(&["config", "get", key, "--json"])
    }

    fn config_set(&self, key: &str, value: &str) -> Result<(), String> {
        Self::run_openclaw(&["config", "set", key, "--value", value])?;
        Ok(())
    }
}

impl OpenClawClientImpl {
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
}

impl Default for OpenClawClientImpl {
    fn default() -> Self {
        Self::new()
    }
}
