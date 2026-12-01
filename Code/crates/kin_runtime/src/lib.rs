//! Runtime lifecycle: startup, service wiring, graceful shutdown.

use kin_core::{EventBus, KinConfig, KinResult};
use kin_inference::InferenceEngine;
use kin_memory::Database;
use kin_platform::Capabilities;
use kin_security::PathGuard;
use kin_tools::ToolBroker;
use std::sync::Arc;

pub struct KinRuntime {
    pub config: KinConfig,
    pub caps: Capabilities,
    pub db: Arc<Database>,
    pub guard: Arc<PathGuard>,
    pub tools: Arc<ToolBroker>,
    pub inference: Arc<InferenceEngine>,
    pub events: EventBus,
    pub hotkey: Option<kin_hotkey::HotkeyManager>,
}

impl KinRuntime {
    pub async fn start(config: KinConfig) -> KinResult<Self> {
        tracing::info!("KinDrive runtime starting");
        let caps = Capabilities::detect();
        tracing::info!("capabilities: ram={} bytes", caps.total_ram_bytes);

        // Ensure storage dirs
        config.storage.ensure_all().map_err(|e| kin_core::KinError::Io(e))?;

        // Database
        let db = Database::open(&config.storage.database_file())
            .map_err(|e| e)?;
        let db = Arc::new(db);

        // Security guard
        let guard = Arc::new(PathGuard::new(config.authorized_roots.clone()));

        // Tool broker
        let mut broker = ToolBroker::new(guard.clone());
        // register tools
        broker.register(kin_tools::ListFilesTool::new(guard.clone()));
        broker.register(kin_tools::ReadFileTool::new(guard.clone()));
        broker.register(kin_tools::WriteFileTool::new(guard.clone()));
        broker.register(kin_tools::SearchTextTool::new(guard.clone()));
        broker.register(kin_tools::RunCommandTool::new(guard.clone()));
        broker.register(kin_tools::GitStatusTool::new(guard.clone()));
        broker.register(kin_tools::RunTestsTool::new(guard.clone()));
        broker.register(kin_tools::SearchKnowledgeTool::new(db.clone()));
        let tools = Arc::new(broker);

        // Inference backend selection
        let inference = select_inference(&config, &caps);
        let inference = Arc::new(inference);

        // Hotkey (best-effort)
        let hotkey = kin_hotkey::HotkeyManager::register().ok();

        let events = EventBus::new();

        Ok(Self {
            config,
            caps,
            db,
            guard,
            tools,
            inference,
            events,
            hotkey,
        })
    }

    pub async fn shutdown(&self) -> KinResult<()> {
        tracing::info!("KinDrive runtime shutting down");
        // checkpoint db
        if let Some(repo) = Some(()) { let _ = repo; }
        // Access db via Arc
        let _ = self.db.checkpoint();
        // unload model (no-op for subprocess)
        Ok(())
    }

    pub fn agent(&self) -> kin_agent::Agent {
        kin_agent::Agent::new(self.inference.clone(), self.tools.clone()).with_memory(self.db.clone())
    }

    /// Build an agent using a specific model file (recreates the inference backend).
    pub fn agent_with_model(
        &self,
        model_file: Option<String>,
    ) -> kin_agent::Agent {
        let mut cfg = self.config.clone();
        cfg.model_file = model_file;
        let inference = select_inference(&cfg, &self.caps);
        kin_agent::Agent::new(Arc::new(inference), self.tools.clone()).with_memory(self.db.clone())
    }
}

pub fn select_inference(config: &KinConfig, caps: &Capabilities) -> InferenceEngine {
    // If model file configured and exists
    if let Some(mf) = &config.model_file {
        let model_path = config.storage.models.join(mf);
        let gpu_layers = if config.use_gpu && !caps.gpus.is_empty() { 99 } else { 0 };
        let ctx = if caps.total_ram_bytes >= 16 * 1024 * 1024 * 1024 { 8192 } else { 4096 };

        // Preferred: persistent llama-server (loads model once, no console window).
        for bin in [
            config.storage.runtime.join("llama-server.exe"),
            config.storage.runtime.join("llama-server"),
        ] {
            if bin.exists() && model_path.exists() {
                return InferenceEngine::new(Arc::new(kin_inference::LlamaServerBackend::new(
                    bin,
                    model_path,
                    9123,
                    ctx,
                    gpu_layers,
                )));
            }
        }

        // Fallback: one-shot llama-cli process per request.
        for bin in [
            config.storage.runtime.join("llama-cli.exe"),
            config.storage.runtime.join("llama-cli"),
        ] {
            if bin.exists() && model_path.exists() {
                return InferenceEngine::new(Arc::new(kin_inference::SubprocessBackend {
                    binary: bin,
                    model: model_path,
                    ctx_size: ctx,
                    gpu_layers,
                }));
            }
        }
    }
    // Remote provider (OpenRouter-compatible) takes precedence when enabled.
    if config.provider.enabled && !config.provider.api_key.is_empty() {
        return InferenceEngine::new(Arc::new(kin_inference::RemoteBackend::new(
            config.provider.base_url.clone(),
            config.provider.api_key.clone(),
            config.provider.model.clone(),
        )));
    }
    // Legacy env-based remote.
    if config.allow_remote {
        if let Ok(key) = std::env::var("KINDRIVE_API_KEY") {
            let base = std::env::var("KINDRIVE_BASE_URL")
                .unwrap_or_else(|_| "https://api.openai.com/v1".into());
            let model = std::env::var("KINDRIVE_MODEL").unwrap_or_else(|_| "gpt-4o-mini".into());
            return InferenceEngine::new(Arc::new(kin_inference::RemoteBackend::new(base, key, model)));
        }
    }
    InferenceEngine::with_noop()
}

