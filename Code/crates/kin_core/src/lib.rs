//! KinDrive core: shared types, errors, configuration schema and identifiers.
//!
//! This crate is the foundation imported by every other KinDrive crate. It has
//! no dependencies on platform-specific code or on the inference engine.

pub mod config;
pub mod error;
pub mod ids;
pub mod events;
pub mod task;

pub use config::{KinConfig, ProviderSettings, RuntimeProfile, StoragePaths};
pub use error::{KinError, KinResult};
pub use ids::{ProjectId, SessionId, TaskId, UserId};
pub use events::{Event, EventBus};
pub use task::{Task, TaskState, TaskLimits};

/// Semantic version of the KinDrive core crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Default name of the portable root directory placed on the USB drive.
pub const PORTABLE_ROOT: &str = "KinDrive";

/// Subdirectories of the portable root.
pub const PORTABLE_SUBDIRS: &[&str] = &[
    "launchers",
    "runtime",
    "models",
    "engine",
    "memory",
    "projects",
    "tools",
    "cache",
    "config",
    "logs",
    "backups",
];
