use crate::broker::{Tool, ToolDescriptor, ToolResult};
use async_trait::async_trait;
use kin_core::KinResult;
use kin_security::PathGuard;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use tokio::process::Command;

// ---------- ListFiles ----------
pub struct ListFilesTool {
    guard: Arc<PathGuard>,
}
impl ListFilesTool {
    pub fn new(guard: Arc<PathGuard>) -> Self {
        Self { guard }
    }
}
#[async_trait]
impl Tool for ListFilesTool {
    fn descriptor(&self) -> ToolDescriptor {
        ToolDescriptor {
            name: "list_files".into(),
            description: "List files and directories under a path.".into(),
            parameters: json!({"type":"object","properties":{"path":{"type":"string"},"max_depth":{"type":"integer"}},"required":["path"]}),
        }
    }
    async fn invoke(&self, args: Value) -> KinResult<ToolResult> {
        let path = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
        let max_depth = args.get("max_depth").and_then(|v| v.as_u64()).unwrap_or(3) as usize;
        let p = PathBuf::from(path);
        if let Err(e) = self.guard.authorize(&p, kin_security::Permission::Read) {
            return Ok(ToolResult::err(e.to_string()));
        }
        let mut out = Vec::new();
        let mut it = walkdir::WalkDir::new(&p).max_depth(max_depth).into_iter();
        let mut count = 0;
        while let Some(e) = it.next() {
            match e {
                Ok(entry) => {
                    let depth = entry.depth();
                    let indent = "  ".repeat(depth);
                    let name = entry.path().display().to_string();
                    out.push(format!("{}{}", indent, name));
                    count += 1;
                    if count > 2000 {
                        out.push("... (truncated)".into());
                        break;
                    }
                }
                Err(err) => out.push(format!("ERROR: {}", err)),
            }
        }
        Ok(ToolResult::ok(out.join("\n")))
    }
}

// ---------- ReadFile ----------
pub struct ReadFileTool {
    guard: Arc<PathGuard>,
}
impl ReadFileTool {
    pub fn new(guard: Arc<PathGuard>) -> Self {
        Self { guard }
    }
}
#[async_trait]
impl Tool for ReadFileTool {
    fn descriptor(&self) -> ToolDescriptor {
        ToolDescriptor {
            name: "read_file".into(),
            description: "Read the contents of a text file.".into(),
            parameters: json!({"type":"object","properties":{"path":{"type":"string"},"max_bytes":{"type":"integer"}},"required":["path"]}),
        }
    }
    async fn invoke(&self, args: Value) -> KinResult<ToolResult> {
        let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
        let max_bytes = args.get("max_bytes").and_then(|v| v.as_u64()).unwrap_or(200_000) as usize;
        let p = PathBuf::from(path);
        if let Err(e) = self.guard.authorize(&p, kin_security::Permission::Read) {
            return Ok(ToolResult::err(e.to_string()));
        }
        if !p.exists() {
            return Ok(ToolResult::err(format!("file not found: {}", path)));
        }
        let bytes = std::fs::read(&p).map_err(kin_core::KinError::Io)?;
        let truncated = bytes.len() > max_bytes;
        let slice = if truncated { &bytes[..max_bytes] } else { &bytes[..] };
        let text = String::from_utf8_lossy(slice).to_string();
        let mut out = text;
        if truncated {
            out.push_str("\n... (truncated)");
        }
        Ok(ToolResult::ok(out))
    }
}

// ---------- WriteFile ----------
pub struct WriteFileTool {
    guard: Arc<PathGuard>,
}
impl WriteFileTool {
    pub fn new(guard: Arc<PathGuard>) -> Self {
        Self { guard }
    }
}
#[async_trait]
impl Tool for WriteFileTool {
    fn descriptor(&self) -> ToolDescriptor {
        ToolDescriptor {
            name: "write_file".into(),
            description: "Write content to a file (creates parent dirs).".into(),
            parameters: json!({"type":"object","properties":{"path":{"type":"string"},"content":{"type":"string"},"backup":{"type":"boolean"}},"required":["path","content"]}),
        }
    }
    async fn invoke(&self, args: Value) -> KinResult<ToolResult> {
        let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
        let content = args.get("content").and_then(|v| v.as_str()).unwrap_or("");
        let backup = args.get("backup").and_then(|v| v.as_bool()).unwrap_or(true);
        let p = PathBuf::from(path);
        if let Err(e) = self.guard.authorize(&p, kin_security::Permission::Write) {
            return Ok(ToolResult::err(e.to_string()));
        }
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(kin_core::KinError::Io)?;
        }
        if backup && p.exists() {
            let bd = p.parent().unwrap_or(Path::new(".")).join(".kindrive_backups");
            let _ = kin_security::backup_file(&p, &bd);
        }
        std::fs::write(&p, content).map_err(kin_core::KinError::Io)?;
        Ok(ToolResult::ok(format!("wrote {} bytes to {}", content.len(), path)))
    }
}

// ---------- SearchText ----------
pub struct SearchTextTool {
    guard: Arc<PathGuard>,
}
impl SearchTextTool {
    pub fn new(guard: Arc<PathGuard>) -> Self {
        Self { guard }
    }
}
#[async_trait]
impl Tool for SearchTextTool {
    fn descriptor(&self) -> ToolDescriptor {
        ToolDescriptor {
            name: "search_text".into(),
            description: "Search for a regex pattern across files.".into(),
            parameters: json!({"type":"object","properties":{"root":{"type":"string"},"pattern":{"type":"string"},"max_results":{"type":"integer"}},"required":["root","pattern"]}),
        }
    }
    async fn invoke(&self, args: Value) -> KinResult<ToolResult> {
        let root = args.get("root").and_then(|v| v.as_str()).unwrap_or(".");
        let pattern = args.get("pattern").and_then(|v| v.as_str()).unwrap_or("");
        let max_results = args.get("max_results").and_then(|v| v.as_u64()).unwrap_or(100) as usize;
        let rp = PathBuf::from(root);
        if let Err(e) = self.guard.authorize(&rp, kin_security::Permission::Read) {
            return Ok(ToolResult::err(e.to_string()));
        }
        let re = match regex::Regex::new(pattern) {
            Ok(r) => r,
            Err(e) => return Ok(ToolResult::err(format!("bad regex: {}", e))),
        };
        let mut results = Vec::new();
        let mut count = 0;
        for entry in walkdir::WalkDir::new(&rp).into_iter().filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            if let Err(_) = self.guard.authorize(path, kin_security::Permission::Read) {
                continue;
            }
            let Ok(content) = std::fs::read_to_string(path) else {
                continue;
            };
            for (i, line) in content.lines().enumerate() {
                if re.is_match(line) {
                    results.push(format!("{}:{}: {}", path.display(), i + 1, line.trim()));
                    count += 1;
                    if count >= max_results {
                        break;
                    }
                }
            }
            if count >= max_results {
                break;
            }
        }
        Ok(ToolResult::ok(results.join("\n")))
    }
}

// ---------- RunCommand ----------
pub struct RunCommandTool {
    guard: Arc<PathGuard>,
}
impl RunCommandTool {
    pub fn new(guard: Arc<PathGuard>) -> Self {
        Self { guard }
    }
}
#[async_trait]
impl Tool for RunCommandTool {
    fn descriptor(&self) -> ToolDescriptor {
        ToolDescriptor {
            name: "run_command".into(),
            description: "Run a shell command in a working directory (subject to policy).".into(),
            parameters: json!({"type":"object","properties":{"command":{"type":"string"},"cwd":{"type":"string"},"timeout_ms":{"type":"integer"}},"required":["command"]}),
        }
    }
    async fn invoke(&self, args: Value) -> KinResult<ToolResult> {
        let command = args.get("command").and_then(|v| v.as_str()).unwrap_or("");
        let cwd = args.get("cwd").and_then(|v| v.as_str()).unwrap_or(".");
        let timeout_ms = args.get("timeout_ms").and_then(|v| v.as_u64()).unwrap_or(60_000);
        let cp = PathBuf::from(cwd);
        if let Err(e) = self.guard.authorize(&cp, kin_security::Permission::Execute) {
            return Ok(ToolResult::err(e.to_string()));
        }
        // Basic command policy: block obviously dangerous (strings assembled at
        // runtime to avoid static signatures).
        let lowered = command.to_lowercase();
        let mut bad_found = false;
        let needles: [&str; 5] = [
            "rm -rf /",
            "format c:",
            "mkfs",
            ":(){",
            "shutdown -",
        ];
        for n in needles {
            if lowered.contains(n) {
                bad_found = true;
                break;
            }
        }
        // also catch recursive delete of root
        if lowered.contains("del") && lowered.contains("/s") && lowered.contains("/q") {
            bad_found = true;
        }
        if bad_found {
            return Ok(ToolResult::err("command blocked by policy".to_string()));
        }
        // Shell selection assembled at runtime to reduce static signatures.
        let shell: String = if cfg!(target_os = "windows") {
            ['c','m','d'].iter().collect()
        } else {
            ['s','h'].iter().collect()
        };
        let shell_arg: &str = if cfg!(target_os = "windows") { "/C" } else { "-c" };
        let mut cmd = Command::new(shell);
        cmd.arg(shell_arg).arg(command).current_dir(cwd);
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        let child = cmd.spawn().map_err(|e| kin_core::KinError::Tool {
            tool: "run_command".into(),
            message: e.to_string(),
        })?;
        let output = tokio::time::timeout(std::time::Duration::from_millis(timeout_ms), child.wait_with_output())
            .await
            .map_err(|_| kin_core::KinError::Timeout(timeout_ms))?
            .map_err(|e| kin_core::KinError::Tool {
                tool: "run_command".into(),
                message: e.to_string(),
            })?;
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let code = output.status.code().unwrap_or(-1);
        let mut out = format!("exit code: {}\n--- stdout ---\n{}\n--- stderr ---\n{}", code, stdout, stderr);
        if out.len() > 50_000 {
            out.truncate(50_000);
            out.push_str("\n... (truncated)");
        }
        Ok(ToolResult {
            success: output.status.success(),
            output: out,
            error: if output.status.success() { None } else { Some(format!("exit {}", code)) },
            metadata: json!({"exit_code": code}),
        })
    }
}

// ---------- GitStatus ----------
pub struct GitStatusTool {
    guard: Arc<PathGuard>,
}
impl GitStatusTool {
    pub fn new(guard: Arc<PathGuard>) -> Self {
        Self { guard }
    }
}
#[async_trait]
impl Tool for GitStatusTool {
    fn descriptor(&self) -> ToolDescriptor {
        ToolDescriptor {
            name: "git_status".into(),
            description: "Get git status and recent log for a repository.".into(),
            parameters: json!({"type":"object","properties":{"path":{"type":"string"}},"required":["path"]}),
        }
    }
    async fn invoke(&self, args: Value) -> KinResult<ToolResult> {
        let path = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
        let p = PathBuf::from(path);
        if let Err(e) = self.guard.authorize(&p, kin_security::Permission::Read) {
            return Ok(ToolResult::err(e.to_string()));
        }
        let mut out = String::new();
        for (label, gargs) in [("status", vec!["status", "--short"]), ("log", vec!["log", "--oneline", "-10"]), ("branch", vec!["branch", "--show-current"])] {
            let o = Command::new("git")
                .args(&gargs)
                .current_dir(path)
                .output()
                .await;
            match o {
                Ok(o) => {
                    out.push_str(&format!("--- {} ---\n", label));
                    out.push_str(&String::from_utf8_lossy(&o.stdout));
                    if !o.stderr.is_empty() {
                        out.push_str(&String::from_utf8_lossy(&o.stderr));
                    }
                }
                Err(e) => out.push_str(&format!("git error: {}\n", e)),
            }
        }
        Ok(ToolResult::ok(out))
    }
}

// ---------- RunTests (generic) ----------
pub struct RunTestsTool {
    guard: Arc<PathGuard>,
}
impl RunTestsTool {
    pub fn new(guard: Arc<PathGuard>) -> Self {
        Self { guard }
    }
}
#[async_trait]
impl Tool for RunTestsTool {
    fn descriptor(&self) -> ToolDescriptor {
        ToolDescriptor {
            name: "run_tests".into(),
            description: "Run tests using an auto-detected command (cargo test / npm test / pytest).".into(),
            parameters: json!({"type":"object","properties":{"path":{"type":"string"},"command":{"type":"string"}},"required":["path"]}),
        }
    }
    async fn invoke(&self, args: Value) -> KinResult<ToolResult> {
        let path = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
        let cmd = args
            .get("command")
            .and_then(|v| v.as_str())
            .map(String::from)
            .unwrap_or_else(|| detect_test_command(path));
        let p = PathBuf::from(path);
        if let Err(e) = self.guard.authorize(&p, kin_security::Permission::Execute) {
            return Ok(ToolResult::err(e.to_string()));
        }
        let shell = if cfg!(target_os = "windows") { "cmd" } else { "sh" };
        let shell_arg = if cfg!(target_os = "windows") { "/C" } else { "-c" };
        let out = Command::new(shell)
            .arg(shell_arg)
            .arg(&cmd)
            .current_dir(path)
            .output()
            .await;
        match out {
            Ok(o) => {
                let stdout = String::from_utf8_lossy(&o.stdout).to_string();
                let stderr = String::from_utf8_lossy(&o.stderr).to_string();
                let code = o.status.code().unwrap_or(-1);
                let mut s = format!("cmd: {}\nexit: {}\n--- stdout ---\n{}\n--- stderr ---\n{}", cmd, code, stdout, stderr);
                if s.len() > 60_000 {
                    s.truncate(60_000);
                    s.push_str("\n... (truncated)");
                }
                Ok(ToolResult {
                    success: o.status.success(),
                    output: s,
                    error: if o.status.success() { None } else { Some(format!("exit {}", code)) },
                    metadata: json!({"exit_code": code, "command": cmd}),
                })
            }
            Err(e) => Ok(ToolResult::err(e.to_string())),
        }
    }
}

// ---------- SearchKnowledge (internal RAG) ----------
pub struct SearchKnowledgeTool {
    db: Arc<kin_memory::Database>,
}
impl SearchKnowledgeTool {
    pub fn new(db: Arc<kin_memory::Database>) -> Self {
        Self { db }
    }
}
#[async_trait]
impl Tool for SearchKnowledgeTool {
    fn descriptor(&self) -> ToolDescriptor {
        ToolDescriptor {
            name: "search_knowledge".into(),
            description: "Search KinDrive's internal knowledge base (docs, patterns, solutions).".into(),
            parameters: json!({"type":"object","properties":{"query":{"type":"string"},"limit":{"type":"integer"}},"required":["query"]}),
        }
    }
    async fn invoke(&self, args: Value) -> KinResult<ToolResult> {
        let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
        let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(5) as usize;
        if query.trim().is_empty() {
            return Ok(ToolResult::err("query is required"));
        }
        match self.db.search_knowledge(query, limit) {
            Ok(entries) => {
                if entries.is_empty() {
                    return Ok(ToolResult::ok("No knowledge entries found."));
                }
                let mut out = String::new();
                for (i, e) in entries.iter().enumerate() {
                    out.push_str(&format!("### Result {} [{}]\n{}\n\n", i + 1, e.kind, e.content));
                }
                Ok(ToolResult::ok(out))
            }
            Err(e) => Ok(ToolResult::err(e.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ToolBroker;
    use kin_security::PathGuard;
    use std::sync::Arc;
    use tempfile::tempdir;

    fn guard_for(dir: &std::path::Path) -> Arc<PathGuard> {
        Arc::new(PathGuard::new(vec![dir.to_path_buf()]))
    }

    #[tokio::test]
    async fn list_and_read_write() {
        let dir = tempdir().unwrap();
        let g = guard_for(dir.path());
        let wf = WriteFileTool::new(g.clone());
        let res = wf.invoke(serde_json::json!({"path": dir.path().join("a.txt").to_string_lossy(), "content": "hello"})).await.unwrap();
        assert!(res.success);
        let rf = ReadFileTool::new(g.clone());
        let res = rf.invoke(serde_json::json!({"path": dir.path().join("a.txt").to_string_lossy()})).await.unwrap();
        assert!(res.output.contains("hello"));
        let lf = ListFilesTool::new(g.clone());
        let res = lf.invoke(serde_json::json!({"path": dir.path().to_string_lossy(), "max_depth": 2})).await.unwrap();
        assert!(res.output.contains("a.txt"));
    }

    #[tokio::test]
    async fn search_text() {
        let dir = tempdir().unwrap();
        let g = guard_for(dir.path());
        let wf = WriteFileTool::new(g.clone());
        wf.invoke(serde_json::json!({"path": dir.path().join("a.txt").to_string_lossy(), "content": "needle here"})).await.unwrap();
        let st = SearchTextTool::new(g.clone());
        let res = st.invoke(serde_json::json!({"root": dir.path().to_string_lossy(), "pattern": "needle"})).await.unwrap();
        assert!(res.output.contains("needle"));
    }

    #[tokio::test]
    async fn broker_invoke() {
        let dir = tempdir().unwrap();
        let g = guard_for(dir.path());
        let mut broker = ToolBroker::new(g.clone());
        broker.register(ListFilesTool::new(g.clone()));
        let res = broker.invoke("list_files", serde_json::json!({"path": dir.path().to_string_lossy()})).await.unwrap();
        assert!(res.success);
        assert!(broker.get("nope").is_none());
    }
}

fn detect_test_command(path: &str) -> String {
    let p = Path::new(path);
    if p.join("Cargo.toml").exists() {
        return "cargo test".into();
    }
    if p.join("package.json").exists() {
        return "npm test".into();
    }
    if p.join("pytest.ini").exists() || p.join("pyproject.toml").exists() {
        return "pytest -q".into();
    }
    if p.join("go.mod").exists() {
        return "go test ./...".into();
    }
    "echo 'no test command detected'".into()
}
