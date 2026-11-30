use serde::{Deserialize, Serialize};
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, System};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuFeatures {
    pub simd_sse2: bool,
    pub simd_avx: bool,
    pub simd_avx2: bool,
    pub simd_neon: bool,
    pub physical_cores: usize,
    pub logical_cores: usize,
    pub brand: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuInfo {
    pub name: String,
    pub vram_bytes: u64,
    pub backend: String, // "cuda", "metal", "vulkan", "none"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capabilities {
    pub total_ram_bytes: u64,
    pub available_ram_bytes: u64,
    pub cpu: CpuFeatures,
    pub gpus: Vec<GpuInfo>,
    pub storage_free_bytes: u64,
}

impl Capabilities {
    pub fn detect() -> Self {
        let mut sys = System::new();
        sys.refresh_memory_specifics(MemoryRefreshKind::everything());
        sys.refresh_cpu_specifics(CpuRefreshKind::everything());

        #[cfg(target_arch = "x86_64")]
        let (avx, avx2) = (is_x86_feature_detected!("avx"), is_x86_feature_detected!("avx2"));
        #[cfg(not(target_arch = "x86_64"))]
        let (avx, avx2) = (false, false);

        let cpu = CpuFeatures {
            simd_sse2: cfg!(target_arch = "x86_64"),
            simd_avx: avx,
            simd_avx2: avx2,
            simd_neon: cfg!(target_arch = "aarch64"),
            physical_cores: sys.physical_core_count().unwrap_or(1),
            logical_cores: sys.cpus().len().max(1),
            brand: sys
                .cpus()
                .first()
                .map(|c| c.brand().to_string())
                .unwrap_or_default(),
        };

        // GPU detection is best-effort and platform-specific; default to none here.
        // A real implementation would probe CUDA/Metal/Vulkan. We expose hooks.
        let gpus = detect_gpus();

        Self {
            total_ram_bytes: sys.total_memory(),
            available_ram_bytes: sys.available_memory(),
            cpu,
            gpus,
            storage_free_bytes: 0,
        }
    }

    pub fn recommended_profile(&self) -> kin_core::RuntimeProfile {
        use kin_core::RuntimeProfile;
        let ram_gb = self.total_ram_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
        let has_gpu = !self.gpus.is_empty();
        if ram_gb >= 16.0 && has_gpu {
            RuntimeProfile::Medium
        } else if ram_gb >= 8.0 {
            RuntimeProfile::Small
        } else {
            RuntimeProfile::Minimal
        }
    }
}

fn detect_gpus() -> Vec<GpuInfo> {
    // Placeholder: real probing requires platform SDKs. We keep the list empty
    // by default so the runtime falls back to CPU. Platform crates can override.
    Vec::new()
}
