use kin_core::KinConfig;
use kin_inference::InferenceEngine;
use kin_memory::Database;
use kin_platform::Capabilities;
use kin_tools::ToolBroker;
use std::sync::{Arc, Mutex};
use tauri::Manager;

pub struct AppState {
    pub config: Mutex<KinConfig>,
    pub caps: Capabilities,
    pub db: Arc<Database>,
    pub tools: Arc<ToolBroker>,
    pub inference: Mutex<Arc<InferenceEngine>>,
    pub agent: Mutex<Arc<kin_agent::Agent>>,
}

#[tauri::command]
async fn chat(message: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    let agent = state.agent.lock().unwrap().clone();
    agent.chat(&message).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_models(state: tauri::State<'_, AppState>) -> Result<Vec<String>, String> {
    let mut models = Vec::new();
    let config = state.config.lock().unwrap();
    let models_dir = config.storage.models.clone();
    drop(config);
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
    let config = state.config.lock().unwrap();
    let projects_dir = config.storage.projects.clone();
    drop(config);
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
    let caps = state.caps.clone();
    let new_inference = Arc::new(kin_runtime::select_inference(&cfg, &caps));
    *state.inference.lock().unwrap() = new_inference.clone();
    let tools = state.tools.clone();
    let db = state.db.clone();
    let new_agent = kin_agent::Agent::new(new_inference, tools).with_memory(db);
    *state.agent.lock().unwrap() = Arc::new(new_agent);
    Ok(())
}

#[tauri::command]
async fn read_file(path: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    let result = state.tools.invoke("read_file", serde_json::json!({"path": path})).await
        .map_err(|e| e.to_string())?;
    if result.success { Ok(result.output) } else { Err(result.error.unwrap_or_default()) }
}

#[tauri::command]
async fn switch_model(model: String, state: tauri::State<'_, AppState>) -> Result<(), String> {
    let mut config = state.config.lock().unwrap();
    config.model_file = Some(model.clone());
    let caps = state.caps.clone();
    let new_inference = kin_runtime::select_inference(&config, &caps);
    let new_inference = Arc::new(new_inference);
    *state.inference.lock().unwrap() = new_inference.clone();
    let tools = state.tools.clone();
    let db = state.db.clone();
    let new_agent = kin_agent::Agent::new(new_inference, tools).with_memory(db);
    *state.agent.lock().unwrap() = Arc::new(new_agent);
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let rt = tokio::runtime::Runtime::new().unwrap();
            let config = kin_config::load().unwrap_or_default();
            let caps = Capabilities::detect();
            let db = Arc::new(Database::open(&config.storage.database_file()).unwrap());
            let guard = Arc::new(kin_security::PathGuard::new(config.authorized_roots.clone()));
            let mut broker = ToolBroker::new(guard.clone());
            broker.register(kin_tools::ListFilesTool::new(guard.clone()));
            broker.register(kin_tools::ReadFileTool::new(guard.clone()));
            broker.register(kin_tools::WriteFileTool::new(guard.clone()));
            broker.register(kin_tools::SearchTextTool::new(guard.clone()));
            broker.register(kin_tools::RunCommandTool::new(guard.clone()));
            broker.register(kin_tools::GitStatusTool::new(guard.clone()));
            broker.register(kin_tools::RunTestsTool::new(guard.clone()));
            let tools = Arc::new(broker);
            let inference = Arc::new(kin_runtime::select_inference(&config, &caps));
            let agent = Arc::new(kin_agent::Agent::new(inference.clone(), tools.clone()).with_memory(db.clone()));
            app.manage(AppState {
                config: Mutex::new(config),
                caps,
                db,
                tools,
                inference: Mutex::new(inference),
                agent: Mutex::new(agent),
            });
            let _ = rt;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            chat, list_models, list_projects, read_file, switch_model, get_settings, save_provider
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}