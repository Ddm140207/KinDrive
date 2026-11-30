//! Security layer: permissions, path validation, audit, backup.

use kin_core::{KinError, KinResult};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    Read,
    Write,
    Execute,
    Network,
}

#[derive(Debug, Clone)]
pub struct PermissionSet {
    pub read: bool,
    pub write: bool,
    pub execute: bool,
    pub network: bool,
}

impl Default for PermissionSet {
    fn default() -> Self {
        Self {
            read: true,
            write: false,
            execute: false,
            network: false,
        }
    }
}

/// Guards filesystem access against authorized roots and sensitive locations.
pub struct PathGuard {
    authorized_roots: Vec<PathBuf>,
    blocked_patterns: Vec<String>,
}

impl PathGuard {
    pub fn new(authorized_roots: Vec<PathBuf>) -> Self {
        let blocked_patterns = vec![
            ".env".into(),
            "id_rsa".into(),
            "id_ed25519".into(),
            ".pem".into(),
            ".key".into(),
            "credentials".into(),
            ".ssh".into(),
            ".aws".into(),
        ];
        Self {
            authorized_roots,
            blocked_patterns,
        }
    }

    pub fn is_sensitive(&self, path: &Path) -> bool {
        let s = path.to_string_lossy().to_lowercase();
        for pat in &self.blocked_patterns {
            if s.contains(pat) {
                return true;
            }
        }
        // System locations
        let sys = ["/etc", "/usr", "/bin", "/sbin", "c:\\windows", "c:\\program files"];
        for sysp in sys {
            if s.starts_with(sysp) {
                return true;
            }
        }
        false
    }

    pub fn authorize(&self, path: &Path, perm: Permission) -> KinResult<()> {
        // Resolve to canonical if possible.
        let target = path.to_path_buf();
        // Block sensitive always for write/execute.
        if self.is_sensitive(&target) && matches!(perm, Permission::Write | Permission::Execute) {
            return Err(KinError::Security(format!(
                "access to sensitive path blocked: {}",
                target.display()
            )));
        }
        // For read/write, must be under an authorized root OR not sensitive for read.
        match perm {
            Permission::Read => {
                if self.authorized_roots.is_empty() {
                    // Allow read anywhere non-sensitive if no roots configured (minimal mode).
                    return Ok(());
                }
                if self.under_authorized(&target) {
                    Ok(())
                } else if self.is_sensitive(&target) {
                    Err(KinError::PermissionDenied(target.display().to_string()))
                } else {
                    // Allow reading outside roots? Keep restrictive: deny.
                    Err(KinError::PermissionDenied(format!(
                        "path outside authorized roots: {}",
                        target.display()
                    )))
                }
            }
            Permission::Write | Permission::Execute => {
                if self.authorized_roots.is_empty() {
                    return Err(KinError::PermissionDenied(
                        "no authorized roots configured".into(),
                    ));
                }
                if self.under_authorized(&target) {
                    Ok(())
                } else {
                    Err(KinError::PermissionDenied(format!(
                        "path outside authorized roots: {}",
                        target.display()
                    )))
                }
            }
            Permission::Network => Ok(()),
        }
    }

    fn under_authorized(&self, path: &Path) -> bool {
        for root in &self.authorized_roots {
            if path.starts_with(root) {
                return true;
            }
        }
        false
    }
}

/// Simple backup helper: copy file to backup dir with timestamp.
pub fn backup_file(src: &Path, backup_dir: &Path) -> KinResult<PathBuf> {
    if !src.exists() {
        return Err(KinError::NotFound(src.display().to_string()));
    }
    std::fs::create_dir_all(backup_dir).map_err(KinError::Io)?;
    let name = src
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "file".into());
    let ts = chrono::Utc::now().format("%Y%m%d_%H%M%S");
    let dest = backup_dir.join(format!("{}_{}", ts, name));
    std::fs::copy(src, &dest).map_err(KinError::Io)?;
    Ok(dest)
}

/// Append-only audit log in memory (also persisted via kin_memory by caller).
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use tempfile::tempdir;

    #[test]
    fn sensitive_blocked() {
        let g = PathGuard::new(vec![PathBuf::from("/tmp/work")]);
        assert!(g.is_sensitive(Path::new("/home/u/.ssh/id_rsa")));
        assert!(g.is_sensitive(Path::new("C:\\Windows\\system32")));
    }

    #[test]
    fn authorize_write_inside_root() {
        let dir = tempdir().unwrap();
        let g = PathGuard::new(vec![dir.path().to_path_buf()]);
        let f = dir.path().join("a.txt");
        assert!(g.authorize(&f, Permission::Write).is_ok());
    }

    #[test]
    fn authorize_write_outside_root_denied() {
        let dir = tempdir().unwrap();
        let g = PathGuard::new(vec![dir.path().to_path_buf()]);
        assert!(g.authorize(Path::new("/etc/passwd"), Permission::Write).is_err());
    }

    #[test]
    fn backup_creates_file() {
        let dir = tempdir().unwrap();
        let src = dir.path().join("f.txt");
        std::fs::write(&src, "x").unwrap();
        let bd = dir.path().join("backups");
        let dest = backup_file(&src, &bd).unwrap();
        assert!(dest.exists());
    }
}

pub struct AuditLog {
    entries: std::sync::Mutex<Vec<(String, String, String)>>,
}

impl Default for AuditLog {
    fn default() -> Self {
        Self {
            entries: std::sync::Mutex::new(Vec::new()),
        }
    }
}

impl AuditLog {
    pub fn record(&self, action: &str, target: &str, outcome: &str) {
        self.entries
            .lock()
            .unwrap()
            .push((action.into(), target.into(), outcome.into()));
    }
    pub fn entries(&self) -> Vec<(String, String, String)> {
        self.entries.lock().unwrap().clone()
    }
}
