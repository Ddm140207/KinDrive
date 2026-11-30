use std::path::{Path, PathBuf};

/// Candidate locations for the portable root, given the current executable location.
pub fn portable_root_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        // exe is typically .../KinDrive/launchers/<os>/kindrive(.exe)
        // Walk up looking for a directory named KinDrive.
        let mut cur = exe.parent();
        for _ in 0..6 {
            if let Some(p) = cur {
                if p.file_name().and_then(|n| n.to_str()) == Some("KinDrive") {
                    out.push(p.to_path_buf());
                    break;
                }
                cur = p.parent();
            } else {
                break;
            }
        }
        // Also consider exe's parent's parent's parent as root candidate.
        if let Some(p) = exe.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
            out.push(p.to_path_buf());
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        out.push(cwd.clone());
        out.push(cwd.join("KinDrive"));
    }
    out
}

/// Resolve the portable root: first candidate that contains config/ or models/.
pub fn resolve_portable_root() -> Option<PathBuf> {
    for c in portable_root_candidates() {
        if c.join("config").is_dir() || c.join("models").is_dir() || c.join("memory").is_dir() {
            return Some(c);
        }
        if c.join("KinDrive").is_dir() {
            return Some(c.join("KinDrive"));
        }
    }
    // Fallback: first candidate
    portable_root_candidates().into_iter().next()
}

pub fn launcher_dir(root: &Path) -> PathBuf {
    root.join("launchers")
}

pub fn executable_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "kindrive.exe"
    } else {
        "kindrive"
    }
}
