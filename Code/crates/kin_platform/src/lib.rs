//! Platform detection, portable paths and hardware capability probing.

pub mod capabilities;
pub mod os;
pub mod paths;

pub use capabilities::{Capabilities, GpuInfo, CpuFeatures};
pub use os::{OperatingSystem, Architecture};
pub use paths::{portable_root_candidates, resolve_portable_root};
