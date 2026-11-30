use thiserror::Error;

#[derive(Debug, Error)]
pub enum KinError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("configuration error: {0}")]
    Config(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("permission denied: {0}")]
    PermissionDenied(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("operation cancelled")]
    Cancelled,
    #[error("timeout after {0} ms")]
    Timeout(u64),
    #[error("resource unavailable: {0}")]
    ResourceUnavailable(String),
    #[error("storage error: {0}")]
    Storage(String),
    #[error("inference error: {0}")]
    Inference(String),
    #[error("tool error ({tool}): {message}")]
    Tool { tool: String, message: String },
    #[error("agent error: {0}")]
    Agent(String),
    #[error("platform error: {0}")]
    Platform(String),
    #[error("security violation: {0}")]
    Security(String),
    #[error("serialization error: {0}")]
    Serialization(String),
    #[error("unknown error: {0}")]
    Other(String),
}

pub type KinResult<T> = Result<T, KinError>;

impl From<serde_json::Error> for KinError {
    fn from(e: serde_json::Error) -> Self {
        KinError::Serialization(e.to_string())
    }
}

impl From<toml::de::Error> for KinError {
    fn from(e: toml::de::Error) -> Self {
        KinError::Config(e.to_string())
    }
}

impl From<toml::ser::Error> for KinError {
    fn from(e: toml::ser::Error) -> Self {
        KinError::Config(e.to_string())
    }
}
