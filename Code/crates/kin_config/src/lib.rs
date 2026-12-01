use kin_core::{KinConfig, KinResult, StoragePaths};
use kin_platform::paths::resolve_portable_root;
use std::path::PathBuf;

/// Initialize a portable KinDrive installation at `root`, creating directories
/// and a default config if missing.
pub fn init_portable(root: PathBuf) -> KinResult<KinConfig> {
    let storage = StoragePaths::from_root(root.clone());
    storage.ensure_all().map_err(|e| kin_core::KinError::Io(e))?;
    let cfg_path = storage.config_file();
    let mut cfg = KinConfig::load(&cfg_path)?;
    // Fix storage paths to actual root.
    cfg.storage = storage;
    if !cfg_path.exists() {
        cfg.save(&cfg_path)?;
    }
    Ok(cfg)
}

/// Load config from the resolved portable root, or default if none.
pub fn load() -> KinResult<KinConfig> {
    // 1. Explicit env var (set by launchers).
    if let Ok(root) = std::env::var("KINDRIVE_ROOT") {
        let root = std::path::PathBuf::from(root);
        let cfg_path = root.join("config").join("kindrive.toml");
        let mut cfg = if cfg_path.exists() {
            KinConfig::load(&cfg_path)?
        } else {
            KinConfig::default()
        };
        cfg.storage = StoragePaths::from_root(root);
        return Ok(cfg);
    }
    // 2. Auto-detected portable root.
    if let Some(root) = resolve_portable_root() {
        let cfg_path = root.join("config").join("kindrive.toml");
        let mut cfg = KinConfig::load(&cfg_path)?;
        cfg.storage = StoragePaths::from_root(root);
        return Ok(cfg);
    }
    Ok(KinConfig::default())
}

pub fn save(cfg: &KinConfig) -> KinResult<()> {
    cfg.save(&cfg.storage.config_file())
}
