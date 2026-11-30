//! Project context engine: discovery, language detection, indexing, retrieval.

use kin_core::KinResult;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: PathBuf,
    pub size: u64,
    pub language: Option<String>,
    pub is_entry: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectContext {
    pub root: PathBuf,
    pub name: String,
    pub files: Vec<FileEntry>,
    pub languages: Vec<String>,
    pub frameworks: Vec<String>,
    pub dependencies: Vec<String>,
    pub entry_points: Vec<PathBuf>,
    pub total_files: usize,
    pub total_bytes: u64,
}

impl ProjectContext {
    pub fn discover(root: &Path, exclusions: &[String]) -> KinResult<Self> {
        let mut files = Vec::new();
        let mut languages: BTreeSet<String> = BTreeSet::new();
        let mut total_bytes = 0u64;

        let walker = ignore::WalkBuilder::new(root)
            .hidden(false)
            .git_ignore(true)
            .build();

        for entry in walker.flatten() {
            if !entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
                continue;
            }
            let path = entry.path();
            let rel = path.strip_prefix(root).unwrap_or(path);
            // Apply extra exclusions
            let rel_str = rel.to_string_lossy();
            if exclusions.iter().any(|ex| rel_str.contains(ex)) {
                continue;
            }
            // Skip sensitive
            let lower = rel_str.to_lowercase();
            if lower.contains(".env") || lower.ends_with(".pem") || lower.ends_with(".key") {
                continue;
            }
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            let lang = detect_language(path);
            if let Some(l) = &lang {
                languages.insert(l.clone());
            }
            let is_entry = is_entry_point(rel);
            files.push(FileEntry {
                path: path.to_path_buf(),
                size,
                language: lang,
                is_entry,
            });
            total_bytes += size;
        }

        let mut entry_points: Vec<PathBuf> = files
            .iter()
            .filter(|f| f.is_entry)
            .map(|f| f.path.clone())
            .collect();
        entry_points.sort();

        let frameworks = detect_frameworks(root);
        let dependencies = detect_dependencies(root);

        Ok(Self {
            root: root.to_path_buf(),
            name: root
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "project".into()),
            total_files: files.len(),
            files,
            languages: languages.into_iter().collect(),
            frameworks,
            dependencies,
            entry_points,
            total_bytes,
        })
    }

    /// Return up to `k` files most relevant to `query` (path/name keyword match).
    pub fn relevant_files(&self, query: &str, k: usize) -> Vec<PathBuf> {
        let q = query.to_lowercase();
        let terms: Vec<&str> = q.split_whitespace().collect();
        let mut scored: Vec<(usize, &FileEntry)> = self
            .files
            .iter()
            .map(|f| {
                let path_l = f.path.to_string_lossy().to_lowercase();
                let mut score = 0usize;
                for t in &terms {
                    if path_l.contains(t) {
                        score += 2;
                    }
                }
                if f.is_entry {
                    score += 1;
                }
                (score, f)
            })
            .filter(|(s, _)| *s > 0)
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0));
        scored.into_iter().take(k).map(|(_, f)| f.path.clone()).collect()
    }

    pub fn summary(&self) -> String {
        format!(
            "Project: {}\nFiles: {}\nLanguages: {}\nFrameworks: {}\nEntries: {}\nDependencies: {}",
            self.name,
            self.total_files,
            self.languages.join(", "),
            self.frameworks.join(", "),
            self.entry_points
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", "),
            self.dependencies.len()
        )
    }
}

fn detect_language(path: &Path) -> Option<String> {
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    let lang = match ext.as_str() {
        "rs" => "Rust",
        "ts" | "tsx" => "TypeScript",
        "js" | "jsx" | "mjs" | "cjs" => "JavaScript",
        "py" => "Python",
        "go" => "Go",
        "java" => "Java",
        "kt" | "kts" => "Kotlin",
        "c" | "h" => "C",
        "cpp" | "cc" | "cxx" | "hpp" => "C++",
        "cs" => "C#",
        "rb" => "Ruby",
        "php" => "PHP",
        "swift" => "Swift",
        "dart" => "Dart",
        "html" | "htm" => "HTML",
        "css" | "scss" => "CSS",
        "json" => "JSON",
        "toml" => "TOML",
        "yaml" | "yml" => "YAML",
        "md" => "Markdown",
        "sql" => "SQL",
        "sh" | "bash" => "Shell",
        _ => return None,
    };
    Some(lang.to_string())
}

fn is_entry_point(rel: &Path) -> bool {
    let name = rel.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
    let entries = [
        "main.rs", "lib.rs", "main.py", "app.py", "manage.py", "index.js", "index.ts",
        "main.go", "main.java", "main.kt", "app.js", "server.js", "main.dart",
        "main.swift", "program.cs",
    ];
    if entries.contains(&name.as_str()) {
        return true;
    }
    // top-level files named main.*
    if name.starts_with("main.") {
        return true;
    }
    false
}

fn detect_frameworks(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    if root.join("Cargo.toml").exists() {
        out.push("Cargo/Rust".into());
    }
    if root.join("package.json").exists() {
        out.push("Node/npm".into());
        if let Ok(raw) = std::fs::read_to_string(root.join("package.json")) {
            for fw in ["react", "vue", "angular", "svelte", "next", "express", "fastify", "nest"] {
                if raw.contains(fw) {
                    out.push(fw.into());
                }
            }
        }
    }
    if root.join("requirements.txt").exists() || root.join("pyproject.toml").exists() {
        out.push("Python".into());
    }
    if root.join("go.mod").exists() {
        out.push("Go modules".into());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use std::fs;

    #[test]
    fn discover_finds_files() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("main.rs"), "fn main(){}").unwrap();
        fs::write(dir.path().join("lib.rs"), "pub fn x(){}").unwrap();
        fs::create_dir(dir.path().join("src")).unwrap();
        fs::write(dir.path().join("src").join("mod.rs"), "mod a;").unwrap();
        let ctx = ProjectContext::discover(dir.path(), &[]).unwrap();
        assert!(ctx.total_files >= 3);
        assert!(ctx.languages.contains(&"Rust".to_string()));
        assert!(!ctx.entry_points.is_empty());
    }

    #[test]
    fn exclusions_applied() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("a.rs"), "x").unwrap();
        fs::create_dir(dir.path().join("node_modules")).unwrap();
        fs::write(dir.path().join("node_modules").join("b.js"), "y").unwrap();
        let ctx = ProjectContext::discover(dir.path(), &["node_modules".into()]).unwrap();
        assert!(ctx.files.iter().all(|f| !f.path.to_string_lossy().contains("node_modules")));
    }

    #[test]
    fn relevant_files() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("auth.rs"), "x").unwrap();
        fs::write(dir.path().join("db.rs"), "x").unwrap();
        let ctx = ProjectContext::discover(dir.path(), &[]).unwrap();
        let rel = ctx.relevant_files("auth", 5);
        assert!(rel.iter().any(|p| p.to_string_lossy().contains("auth")));
    }

    #[test]
    fn summary_nonempty() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("main.rs"), "fn main(){}").unwrap();
        let ctx = ProjectContext::discover(dir.path(), &[]).unwrap();
        assert!(!ctx.summary().is_empty());
    }
}

fn detect_dependencies(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    // Cargo
    if let Ok(raw) = std::fs::read_to_string(root.join("Cargo.toml")) {
        // naive: lines under [dependencies]
        let mut in_deps = false;
        for line in raw.lines() {
            let t = line.trim();
            if t == "[dependencies]" {
                in_deps = true;
                continue;
            }
            if t.starts_with('[') {
                in_deps = false;
                continue;
            }
            if in_deps && !t.is_empty() && !t.starts_with('#') {
                if let Some(name) = t.split('=').next() {
                    out.push(name.trim().to_string());
                }
            }
        }
    }
    // package.json dependencies keys (naive)
    if let Ok(raw) = std::fs::read_to_string(root.join("package.json")) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(deps) = v.get("dependencies").and_then(|d| d.as_object()) {
                for k in deps.keys() {
                    out.push(k.clone());
                }
            }
        }
    }
    out
}
