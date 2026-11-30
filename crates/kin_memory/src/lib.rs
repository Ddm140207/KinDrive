//! Persistent memory on the USB drive: SQLite + FTS5.

pub mod db;
pub mod models;
pub mod repo;

pub use db::Database;
pub use models::*;
pub use repo::MemoryRepo;
