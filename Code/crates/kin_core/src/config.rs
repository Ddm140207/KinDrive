use crate::error::KinResult;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Resolved storage paths for a portable KinDrive installation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoragePaths {
    pub root: PathBuf,
    pub launchers: PathBuf,
    pub runtime: PathBuf,
    pub models: PathBuf,
    pub engine: PathBuf,
    pub memory: PathBuf,
    pub projects: PathBuf,
    pub tools: PathBuf,
    pub cache: PathBuf,
    pub config: PathBuf,
    pub logs: PathBuf,
    pub backups: PathBuf,
}

impl StoragePaths {
    pub fn from_root(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        Self {
            launchers: root.join("launchers"),
            runtime: root.join("runtime"),
            models: root.join("models"),
            engine: root.join("engine"),
            memory: root.join("memory"),
            projects: root.join("projects"),
            tools: root.join("tools"),
            cache: root.join("cache"),
            config: root.join("config"),
            logs: root.join("logs"),
            backups: root.join("backups"),
            root,
        }
    }

    pub fn ensure_all(&self) -> std::io::Result<()> {
        for p in [
            &self.root,
            &self.launchers,
            &self.runtime,
            &self.models,
            &self.engine,
            &self.memory,
            &self.projects,
            &self.tools,
            &self.cache,
            &self.config,
            &self.logs,
            &self.backups,
        ] {
            std::fs::create_dir_all(p)?;
        }
        Ok(())
    }

    pub fn config_file(&self) -> PathBuf {
        self.config.join("kindrive.toml")
    }

    pub fn database_file(&self) -> PathBuf {
        self.memory.join("kindrive.db")
    }
}

/// Execution profile selected from detected hardware capabilities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeProfile {
    /// No local model; file/basic tools only.
    #[default]
    Minimal,
    /// Small local model (<= 4B).
    Small,
    /// Medium local model (~7-9B).
    Medium,
    /// Large local model (>= 13B).
    Large,
    /// Remote provider configured by user.
    Remote,
}

/// Remote provider settings (OpenRouter / OpenAI-compatible).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderSettings {
    pub enabled: bool,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

impl Default for ProviderSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            base_url: "https://openrouter.ai/api/v1".into(),
            api_key: String::new(),
            model: "anthropic/claude-3.5-sonnet".into(),
        }
    }
}

/// Top-level KinDrive configuration persisted on the USB drive.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KinConfig {
    pub schema_version: u32,
    pub profile: RuntimeProfile,
    pub storage: StoragePaths,
    /// Authorized workspace roots the agent may touch.
    pub authorized_roots: Vec<PathBuf>,
    /// Glob/path exclusions in addition to .gitignore.
    pub exclusions: Vec<String>,
    /// Maximum agent iterations per task.
    pub max_iterations: u32,
    /// Maximum wall-clock time per task in seconds.
    pub max_task_seconds: u64,
    /// Whether remote provider is allowed (opt-in).
    pub allow_remote: bool,
    /// Remote provider settings (OpenRouter-compatible).
    #[serde(default)]
    pub provider: ProviderSettings,
    /// Selected model file name (relative to models/) if any.
    pub model_file: Option<String>,
    /// Additional model files available for selection.
    #[serde(default)]
    pub extra_models: Vec<String>,
    /// Whether to attempt GPU offload.
    pub use_gpu: bool,
    /// UI scale factor.
    pub ui_scale: f32,
    /// Global hotkey enabled.
    pub hotkey_enabled: bool,
}

impl Default for KinConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            profile: RuntimeProfile::Minimal,
            storage: StoragePaths::from_root(Path::new("KinDrive")),
            authorized_roots: Vec::new(),
            exclusions: vec![
                ".git".into(),
                "node_modules".into(),
                "target".into(),
                "dist".into(),
                "build".into(),
            ],
            max_iterations: 25,
            max_task_seconds: 300,
            allow_remote: false,
            provider: ProviderSettings::default(),
            model_file: None,
            extra_models: Vec::new(),
            use_gpu: true,
            ui_scale: 1.0,
            hotkey_enabled: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn roundtrip_config() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("kindrive.toml");
        let cfg = KinConfig::default();
        cfg.save(&path).unwrap();
        let loaded = KinConfig::load(&path).unwrap();
        assert_eq!(loaded.schema_version, cfg.schema_version);
        assert_eq!(loaded.max_iterations, cfg.max_iterations);
    }

    #[test]
    fn storage_paths_ensure() {
        let dir = tempdir().unwrap();
        let sp = StoragePaths::from_root(dir.path().join("KinDrive"));
        sp.ensure_all().unwrap();
        assert!(sp.memory.is_dir());
    }
}

impl KinConfig {
    pub fn load(path: &Path) -> KinResult<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = std::fs::read_to_string(path)?;
        let cfg: Self = toml::from_str(&raw)?;
        Ok(cfg)
    }

    pub fn save(&self, path: &Path) -> KinResult<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let raw = toml::to_string_pretty(self)?;
        // Transactional-ish write: write to temp then rename.
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(&tmp, raw)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }
}
