//! Inference engine abstraction: local GGUF (via subprocess/FFI), remote (opt-in), noop.

use async_trait::async_trait;
use kin_core::{KinError, KinResult, RuntimeProfile};
use kin_platform::Capabilities;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenRequest {
    pub prompt: String,
    pub system: Option<String>,
    pub max_tokens: u32,
    pub temperature: f32,
    pub stop: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenResponse {
    pub text: String,
    pub tokens_used: Option<u32>,
    pub finish_reason: String,
}

#[async_trait]
pub trait InferenceBackend: Send + Sync {
    fn name(&self) -> &str;
    async fn is_available(&self) -> bool;
    async fn generate(&self, req: GenRequest) -> KinResult<GenResponse>;
    async fn cancel(&self) -> KinResult<()> {
        Ok(())
    }
    async fn unload(&self) -> KinResult<()> {
        Ok(())
    }
}

/// No-op backend: returns a placeholder. Used in minimal mode / tests.
pub struct NoopBackend;
#[async_trait]
impl InferenceBackend for NoopBackend {
    fn name(&self) -> &str {
        "noop"
    }
    async fn is_available(&self) -> bool {
        true
    }
    async fn generate(&self, req: GenRequest) -> KinResult<GenResponse> {
        Ok(GenResponse {
            text: format!(
                "[noop backend] No local model loaded. Echoing intent ({} chars).",
                req.prompt.len()
            ),
            tokens_used: None,
            finish_reason: "noop".into(),
        })
    }
}

/// Subprocess backend: shells out to a llama-cli-compatible binary.
pub struct SubprocessBackend {
    pub binary: PathBuf,
    pub model: PathBuf,
    pub ctx_size: u32,
    pub gpu_layers: i32,
}
#[async_trait]
impl InferenceBackend for SubprocessBackend {
    fn name(&self) -> &str {
        "llama.cpp (subprocess)"
    }
    async fn is_available(&self) -> bool {
        self.binary.exists() && self.model.exists()
    }
    async fn generate(&self, req: GenRequest) -> KinResult<GenResponse> {
        if !self.is_available().await {
            return Err(KinError::ResourceUnavailable("model or binary missing".into()));
        }
        // Build command with optional system prompt.
        let mut cmd = tokio::process::Command::new(&self.binary);
        cmd.arg("-m").arg(&self.model);
        if let Some(sys) = &req.system {
            cmd.arg("-sys").arg(sys);
        }
        cmd.arg("-p").arg(&req.prompt)
            .arg("-n").arg(req.max_tokens.to_string())
            .arg("--temp").arg(req.temperature.to_string())
            .arg("-c").arg(self.ctx_size.to_string())
            .arg("-ngl").arg(self.gpu_layers.to_string())
            .arg("--single-turn")
            .arg("--simple-io")
            .arg("--no-display-prompt")
            .arg("--no-perf")
            .arg("--log-disable");
        let output = cmd.output().await.map_err(|e| KinError::Inference(e.to_string()))?;
        let raw = String::from_utf8_lossy(&output.stdout).to_string();
        // Extract the generated text: drop everything after timing/exit markers.
        let mut text = raw.clone();
        for marker in ["[ Prompt:", "Exiting"] {
            if let Some(i) = text.find(marker) {
                text.truncate(i);
            }
        }
        // Remove the echoed prompt if present.
        let prompt = &req.prompt;
        if let Some(i) = text.find(prompt) {
            text = text[i + prompt.len()..].to_string();
        } else if let Some(i) = text.rfind('>') {
            text = text[i + 1..].to_string();
        }
        // Remove leading "> " marker if any.
        let text = text.trim_start_matches('>').trim().to_string();
        Ok(GenResponse {
            text,
            tokens_used: None,
            finish_reason: if output.status.success() {
                "stop".into()
            } else {
                "error".into()
            },
        })
    }
}

/// Remote backend (opt-in): OpenAI-compatible chat completions.
pub struct RemoteBackend {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    client: reqwest::Client,
}
impl RemoteBackend {
    pub fn new(base_url: String, api_key: String, model: String) -> Self {
        Self {
            base_url,
            api_key,
            model,
            client: reqwest::Client::new(),
        }
    }
}
#[async_trait]
impl InferenceBackend for RemoteBackend {
    fn name(&self) -> &str {
        "remote (openai-compatible)"
    }
    async fn is_available(&self) -> bool {
        !self.api_key.is_empty()
    }
    async fn generate(&self, req: GenRequest) -> KinResult<GenResponse> {
        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));
        let mut messages = Vec::new();
        if let Some(sys) = &req.system {
            messages.push(serde_json::json!({"role":"system","content":sys}));
        }
        messages.push(serde_json::json!({"role":"user","content":req.prompt}));
        let body = serde_json::json!({
            "model": self.model,
            "messages": messages,
            "max_tokens": req.max_tokens,
            "temperature": req.temperature,
        });
        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| KinError::Inference(e.to_string()))?;
        let json: serde_json::Value = resp.json().await.map_err(|e| KinError::Inference(e.to_string()))?;
        let text = json
            .get("choices")
            .and_then(|c| c.get(0))
            .and_then(|c| c.get("message"))
            .and_then(|m| m.get("content"))
            .and_then(|c| c.as_str())
            .unwrap_or("")
            .to_string();
        Ok(GenResponse {
            text,
            tokens_used: None,
            finish_reason: "stop".into(),
        })
    }
}

/// High-level engine wrapping a backend, with cancellation support.
pub struct InferenceEngine {
    backend: Arc<dyn InferenceBackend>,
    current: Arc<Mutex<Option<String>>>, // request id in flight
}

impl InferenceEngine {
    pub fn new(backend: Arc<dyn InferenceBackend>) -> Self {
        Self {
            backend,
            current: Arc::new(Mutex::new(None)),
        }
    }

    pub fn with_noop() -> Self {
        Self::new(Arc::new(NoopBackend))
    }

    pub fn backend_name(&self) -> &str {
        self.backend.name()
    }

    pub async fn is_available(&self) -> bool {
        self.backend.is_available().await
    }

    pub async fn generate(&self, req: GenRequest) -> KinResult<GenResponse> {
        static CTR: AtomicU64 = AtomicU64::new(1);
        let id = format!("req-{}", CTR.fetch_add(1, Ordering::Relaxed));
        *self.current.lock().await = Some(id.clone());
        let res = self.backend.generate(req).await;
        let mut c = self.current.lock().await;
        if c.as_deref() == Some(&id) {
            *c = None;
        }
        res
    }

    pub async fn cancel(&self) -> KinResult<()> {
        self.backend.cancel().await
    }

    /// Select a profile-appropriate backend factory hint.
    pub fn recommend_profile(caps: &Capabilities) -> RuntimeProfile {
        caps.recommended_profile()
    }
}


