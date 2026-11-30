use kin_core::{KinError, KinResult};
use kin_security::PathGuard;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDescriptor {
    pub name: String,
    pub description: String,
    pub parameters: Value, // JSON schema
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
    pub metadata: Value,
}

impl ToolResult {
    pub fn ok(output: impl Into<String>) -> Self {
        Self {
            success: true,
            output: output.into(),
            error: None,
            metadata: Value::Null,
        }
    }
    pub fn err(msg: impl Into<String>) -> Self {
        Self {
            success: false,
            output: String::new(),
            error: Some(msg.into()),
            metadata: Value::Null,
        }
    }
}

#[async_trait::async_trait]
pub trait Tool: Send + Sync {
    fn descriptor(&self) -> ToolDescriptor;
    async fn invoke(&self, args: Value) -> KinResult<ToolResult>;
}

// Need async-trait dep. Add to cargo.
// We'll use manual? Add dep.

pub struct ToolBroker {
    tools: HashMap<String, Arc<dyn Tool>>,
    guard: Arc<PathGuard>,
}

impl ToolBroker {
    pub fn new(guard: Arc<PathGuard>) -> Self {
        Self {
            tools: HashMap::new(),
            guard,
        }
    }

    pub fn register<T: Tool + 'static>(&mut self, tool: T) {
        let d = tool.descriptor();
        self.tools.insert(d.name, Arc::new(tool));
    }

    pub fn guard(&self) -> Arc<PathGuard> {
        self.guard.clone()
    }

    pub fn list(&self) -> Vec<ToolDescriptor> {
        self.tools.values().map(|t| t.descriptor()).collect()
    }

    pub fn get(&self, name: &str) -> Option<Arc<dyn Tool>> {
        self.tools.get(name).cloned()
    }

    pub async fn invoke(&self, name: &str, args: Value) -> KinResult<ToolResult> {
        let tool = self
            .tools
            .get(name)
            .cloned()
            .ok_or_else(|| KinError::NotFound(format!("tool not found: {}", name)))?;
        tool.invoke(args).await
    }
}
