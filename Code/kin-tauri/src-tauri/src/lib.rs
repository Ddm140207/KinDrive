use kin_core::KinConfig;
use kin_inference::InferenceEngine;
use kin_memory::Database;
use kin_platform::Capabilities;
use kin_security::PathGuard;
use kin_tools::ToolBroker;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::Manager;

pub struct AppState {
    pub config: Mutex<KinConfig>,
    pub caps: Capabilities,
    pub db: Arc<Database>,
    pub tools: Mutex<Arc<ToolBroker>>,
    pub inference: Mutex<Arc<InferenceEngine>>,
    pub agent: Mutex<Arc<kin_agent::Agent>>,
}

fn build_tools(roots: Vec<PathBuf>, db: Arc<Database>) -> (Arc<PathGuard>, Arc<ToolBroker>) {
    let guard = Arc::new(PathGuard::new(roots));
    let mut broker = ToolBroker::new(guard.clone());
    broker.register(kin_tools::ListFilesTool::new(guard.clone()));
    broker.register(kin_tools::ReadFileTool::new(guard.clone()));
    broker.register(kin_tools::WriteFileTool::new(guard.clone()));
    broker.register(kin_tools::SearchTextTool::new(guard.clone()));
    broker.register(kin_tools::RunCommandTool::new(guard.clone()));
    broker.register(kin_tools::GitStatusTool::new(guard.clone()));
    broker.register(kin_tools::RunTestsTool::new(guard.clone()));
    broker.register(kin_tools::SearchKnowledgeTool::new(db));
    (guard, Arc::new(broker))
}

#[tauri::command]
async fn chat(message: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    let agent = state.agent.lock().unwrap().clone();
    agent.chat(&message).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn run_task(
    goal: String,
    project: Option<String>,
    on_event: tauri::ipc::Channel<String>,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    let agent = state.agent.lock().unwrap().clone();
    let mut agent = (*agent).clone();
    let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(256);
    agent.event_tx = Some(tx);
    let chan = on_event.clone();
    let forwarder = tauri::async_runtime::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let _ = chan.send(msg);
        }
    });
    let root = project.map(PathBuf::from);
    let result = agent
        .run_task(goal, root, kin_core::TaskLimits::default())
        .await
        .map_err(|e| e.to_string())?;
    drop(agent);
    let _ = forwarder.await;
    Ok(result.summary.unwrap_or_else(|| "Task completed.".into()))
}

#[tauri::command]
async fn set_project_root(path: String, state: tauri::State<'_, AppState>) -> Result<(), String> {
    let mut config = state.config.lock().unwrap();
    config.authorized_roots = vec![PathBuf::from(&path)];
    let cfg = config.clone();
    let _ = cfg.save(&cfg.storage.config_file());
    drop(config);
    let (_guard, tools) = build_tools(cfg.authorized_roots.clone(), state.db.clone());
    *state.tools.lock().unwrap() = tools.clone();
    let inference = state.inference.lock().unwrap().clone();
    let db = state.db.clone();
    let agent = kin_agent::Agent::new(inference, tools).with_memory(db);
    *state.agent.lock().unwrap() = Arc::new(agent);
    Ok(())
}

#[tauri::command]
async fn list_models(state: tauri::State<'_, AppState>) -> Result<Vec<String>, String> {
    let models_dir = state.config.lock().unwrap().storage.models.clone();
    let mut models = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&models_dir) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.ends_with(".gguf") {
                models.push(name);
            }
        }
    }
    Ok(models)
}

#[tauri::command]
async fn list_projects(state: tauri::State<'_, AppState>) -> Result<Vec<String>, String> {
    let projects_dir = state.config.lock().unwrap().storage.projects.clone();
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&projects_dir) {
        for e in entries.flatten() {
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                out.push(e.file_name().to_string_lossy().to_string());
            }
        }
    }
    out.sort();
    Ok(out)
}

#[derive(serde::Serialize)]
struct SettingsDto {
    model_file: String,
    extra_models: Vec<String>,
    provider_enabled: bool,
    provider_base_url: String,
    provider_model: String,
    has_api_key: bool,
}

#[tauri::command]
async fn get_settings(state: tauri::State<'_, AppState>) -> Result<SettingsDto, String> {
    let config = state.config.lock().unwrap();
    Ok(SettingsDto {
        model_file: config.model_file.clone().unwrap_or_default(),
        extra_models: config.extra_models.clone(),
        provider_enabled: config.provider.enabled,
        provider_base_url: config.provider.base_url.clone(),
        provider_model: config.provider.model.clone(),
        has_api_key: !config.provider.api_key.is_empty(),
    })
}

#[tauri::command]
async fn save_provider(
    api_key: String,
    base_url: String,
    model: String,
    enabled: bool,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let mut config = state.config.lock().unwrap();
    if api_key != "__keep__" {
        config.provider.api_key = api_key;
    }
    config.provider.base_url = base_url;
    config.provider.model = model;
    config.provider.enabled = enabled;
    let cfg = config.clone();
    let _ = cfg.save(&cfg.storage.config_file());
    drop(config);
    let caps = state.caps.clone();
    let new_inference = Arc::new(kin_runtime::select_inference(&cfg, &caps));
    *state.inference.lock().unwrap() = new_inference.clone();
    let tools = state.tools.lock().unwrap().clone();
    let db = state.db.clone();
    let new_agent = kin_agent::Agent::new(new_inference, tools).with_memory(db);
    *state.agent.lock().unwrap() = Arc::new(new_agent);
    Ok(())
}

#[tauri::command]
async fn switch_model(model: String, state: tauri::State<'_, AppState>) -> Result<(), String> {
    let mut config = state.config.lock().unwrap();
    config.model_file = Some(model.clone());
    let cfg = config.clone();
    let _ = cfg.save(&cfg.storage.config_file());
    drop(config);
    let caps = state.caps.clone();
    let new_inference = Arc::new(kin_runtime::select_inference(&cfg, &caps));
    *state.inference.lock().unwrap() = new_inference.clone();
    let tools = state.tools.lock().unwrap().clone();
    let db = state.db.clone();
    let new_agent = kin_agent::Agent::new(new_inference, tools).with_memory(db);
    *state.agent.lock().unwrap() = Arc::new(new_agent);
    Ok(())
}

fn ocr_models_dir(state: &AppState) -> PathBuf {
    state.config.lock().unwrap().storage.models.join("ocr")
}

#[tauri::command]
async fn ocr_models_present(state: tauri::State<'_, AppState>) -> Result<bool, String> {
    let dir = ocr_models_dir(&state);
    Ok(dir.join("text-detection.onnx").exists() && dir.join("text-recognition.onnx").exists())
}

#[tauri::command]
async fn download_ocr_models(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let dir = ocr_models_dir(&state);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    unsafe { std::env::set_var("KINDRIVE_OCR_MODELS", &dir) };
    let base = "https://ocrs-models.s3-accelerate.amazonaws.com";
    let client = reqwest::Client::new();
    for name in ["text-detection.onnx", "text-recognition.onnx"] {
        let dest = dir.join(name);
        if dest.exists() {
            continue;
        }
        let resp = client
            .get(format!("{base}/{name}"))
            .send()
            .await
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?;
        let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
        std::fs::write(&dest, &bytes).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn extract_file(path: String) -> Result<String, String> {
    let p = std::path::Path::new(&path);
    match kin_extract::extract(p) {
        Ok(doc) => {
            let md = if doc.markdown.trim().is_empty() { doc.text } else { doc.markdown };
            if md.trim().is_empty() {
                Err("no text found (the file may be scanned or image-only)".into())
            } else {
                Ok(md)
            }
        }
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
async fn read_attachment(path: String) -> Result<String, String> {
    let p = std::path::Path::new(&path);
    let meta = std::fs::metadata(p).map_err(|e| e.to_string())?;
    if meta.len() > 2_000_000 {
        return Err("file too large (max 2 MB)".into());
    }
    let bytes = std::fs::read(p).map_err(|e| e.to_string())?;
    String::from_utf8(bytes).map_err(|_| "not a UTF-8 text file".into())
}

#[tauri::command]
async fn read_file(path: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    let tools = state.tools.lock().unwrap().clone();
    let result = tools
        .invoke("read_file", serde_json::json!({"path": path}))
        .await
        .map_err(|e| e.to_string())?;
    if result.success { Ok(result.output) } else { Err(result.error.unwrap_or_default()) }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let config = kin_config::load().unwrap_or_default();
            let caps = Capabilities::detect();
            let _ = config.storage.ensure_all();
            // OCR models live under models/ocr by default.
            let ocr_dir = config.storage.models.join("ocr");
            if std::env::var("KINDRIVE_OCR_MODELS").is_err() {
                // Safe: this runs once during single-threaded setup before workers start.
                unsafe { std::env::set_var("KINDRIVE_OCR_MODELS", &ocr_dir) };
            }
            let db = Arc::new(
                Database::open(&config.storage.database_file())
                    .unwrap_or_else(|_| Database::in_memory().expect("in-memory db")),
            );
            let (_guard, tools) = build_tools(config.authorized_roots.clone(), db.clone());
            let inference = Arc::new(kin_runtime::select_inference(&config, &caps));
            let agent = Arc::new(
                kin_agent::Agent::new(inference.clone(), tools.clone()).with_memory(db.clone()),
            );
            app.manage(AppState {
                config: Mutex::new(config),
                caps,
                db,
                tools: Mutex::new(tools),
                inference: Mutex::new(inference),
                agent: Mutex::new(agent),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            chat, run_task, set_project_root, list_models, list_projects, read_file, read_attachment,
            extract_file, ocr_models_present, download_ocr_models, switch_model, get_settings,
            save_provider
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}