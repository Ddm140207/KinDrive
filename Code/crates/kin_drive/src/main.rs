use clap::{Parser, Subcommand};
use kin_config as kcfg;
use kin_core::KinConfig;
use kin_platform::paths::{resolve_portable_root, portable_root_candidates};
use kin_runtime::KinRuntime;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Parser)]
#[command(name = "kindrive", version, about = "KinDrive portable AI coding agent")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
    /// Portable root directory (overrides auto-detection).
    #[arg(long)]
    root: Option<PathBuf>,
    /// Run headless (no UI).
    #[arg(long)]
    headless: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a portable installation at the given (or detected) root.
    Init {
        #[arg(long)]
        root: Option<PathBuf>,
    },
    /// Show detected platform capabilities.
    Info,
    /// Run a one-shot task headlessly.
    Chat {
        message: String,
    },
    /// Ingest a file or directory into the internal knowledge base (RAG).
    Ingest {
        path: std::path::PathBuf,
    },
    /// Search the internal knowledge base.
    Search {
        query: String,
        #[arg(long, default_value_t = 5)]
        limit: u64,
    },
    Task {
        goal: String,
        #[arg(long)]
        project: Option<PathBuf>,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();

    let root = cli.root.clone().or_else(resolve_portable_root);

    match cli.command {
        Some(Commands::Init { root: r }) => {
            let target = r.or(root).unwrap_or_else(|| PathBuf::from("KinDrive"));
            let cfg = kcfg::init_portable(target.clone())?;
            println!("Initialized KinDrive at {}", target.display());
            println!("Config: {}", cfg.storage.config_file().display());
            return Ok(());
        }
        Some(Commands::Info) => {
            let caps = kin_platform::Capabilities::detect();
            println!("OS: {}", kin_platform::OperatingSystem::current().as_str());
            println!("Arch: {}", kin_platform::Architecture::current().as_str());
            println!("RAM total: {} bytes", caps.total_ram_bytes);
            println!("RAM avail: {} bytes", caps.available_ram_bytes);
            println!("CPU: {} ({} cores)", caps.cpu.brand, caps.cpu.logical_cores);
            println!("GPU count: {}", caps.gpus.len());
            println!("Recommended profile: {:?}", caps.recommended_profile());
            for c in portable_root_candidates() {
                println!("candidate root: {}", c.display());
            }
            return Ok(());
        }
        Some(Commands::Chat { message }) => {
            let cfg = load_config(root.clone()).await?;
            let rt = KinRuntime::start(cfg).await?;
            let answer = rt.agent().chat(&message).await?;
            println!("{}", answer);
            rt.shutdown().await.ok();
            return Ok(());
        }
        Some(Commands::Ingest { path }) => {
            let cfg = load_config(root.clone()).await?;
            let rt = KinRuntime::start(cfg).await?;
            let files = collect_files(&path);
            let mut total = 0;
            for f in files {
                if let Ok(text) = std::fs::read_to_string(&f) {
                    let chunks = chunk_text(&text, 1200);
                    if !chunks.is_empty() {
                        total += rt.db.add_knowledge_batch("doc", &chunks)?;
                    }
                }
            }
            println!("Ingested {} chunks into the knowledge base.", total);
            rt.shutdown().await.ok();
            return Ok(());
        }
        Some(Commands::Search { query, limit }) => {
            let cfg = load_config(root.clone()).await?;
            let rt = KinRuntime::start(cfg).await?;
            let res = rt
                .tools
                .invoke("search_knowledge", serde_json::json!({"query": query, "limit": limit}))
                .await?;
            println!("{}", res.output);
            rt.shutdown().await.ok();
            return Ok(());
        }
        Some(Commands::Task { goal, project }) => {
            let cfg = load_config(root.clone()).await?;
            let rt = KinRuntime::start(cfg).await?;
            let agent = rt.agent();
            let limits = kin_core::TaskLimits::default();
            let task = agent.run_task(goal, project, limits).await?;
            println!("Task state: {}", task.state.as_str());
            if let Some(s) = task.summary {
                println!("Summary:\n{}", s);
            }
            rt.shutdown().await.ok();
            return Ok(());
        }
        None => {}
    }

    // Default: start runtime + UI
    let cfg = load_config(root.clone()).await?;
    let rt = KinRuntime::start(cfg).await?;

    if cli.headless {
        println!("KinDrive running headless. Press Ctrl+C to stop.");
        tokio::signal::ctrl_c().await.ok();
        rt.shutdown().await.ok();
        return Ok(());
    }

    // Wire agent into UI
    let agent = rt.agent();
    let db = rt.db.clone();
    let cfg = rt.config.clone();
    let caps = rt.caps.clone();
    let root = rt.config.storage.root.clone();
    let ui_runtime = Arc::new(tokio::runtime::Runtime::new()?);
    let mut app = kin_ui::KinApp::new(Some(ui_runtime.clone()));
    app.wire(Arc::new(agent), db, cfg, caps, root);

    // Hotkey listener thread -> show window? eframe already open. Just run.
    let _ = rt.hotkey.as_ref();

    eframe::run_native(
        "KinDrive",
        kin_ui::default_native_options(),
        Box::new(|_cc| Ok(Box::new(app))),
    )
    .map_err(|e| anyhow::anyhow!("{}", e))?;

    rt.shutdown().await.ok();
    Ok(())
}

fn collect_files(path: &std::path::Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if path.is_file() {
        out.push(path.to_path_buf());
        return out;
    }
    if let Ok(entries) = std::fs::read_dir(path) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                out.extend(collect_files(&p));
            } else if is_text_file(&p) {
                out.push(p);
            }
        }
    }
    out
}

fn is_text_file(p: &std::path::Path) -> bool {
    matches!(
        p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase().as_str(),
        "txt" | "md" | "json" | "csv" | "tsv" | "yaml" | "yml" | "toml" | "rs" | "ts" | "tsx"
            | "js" | "jsx" | "py" | "go" | "java" | "c" | "cpp" | "h" | "hpp" | "cs" | "rb"
            | "php" | "swift" | "kt" | "html" | "css" | "sql" | "sh" | "log"
    )
}

fn chunk_text(text: &str, max: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();
    for para in text.split("\n\n") {
        if current.len() + para.len() + 2 > max && !current.is_empty() {
            chunks.push(current.trim().to_string());
            current.clear();
        }
        current.push_str(para);
        current.push_str("\n\n");
    }
    if !current.trim().is_empty() {
        chunks.push(current.trim().to_string());
    }
    chunks
}

async fn load_config(root: Option<PathBuf>) -> anyhow::Result<KinConfig> {
    if let Some(r) = root {
        let cfg_path = r.join("config").join("kindrive.toml");
        if cfg_path.exists() {
            let mut cfg = KinConfig::load(&cfg_path)?;
            cfg.storage = kin_core::StoragePaths::from_root(r);
            return Ok(cfg);
        }
        // init
        let cfg = kcfg::init_portable(r)?;
        return Ok(cfg);
    }
    Ok(kcfg::load()?)
}
