//! Native Spotlight-style UI (egui) with liquid-glass nav bar.

use eframe::egui;
use kin_agent::Agent;
use kin_core::KinConfig;
use kin_memory::Database;
use kin_platform::Capabilities;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::mpsc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Chat,
    Files,
    Settings,
}

pub struct UiState {
    pub input: String,
    pub history: Vec<(String, String)>,
    pub status: String,
    pub running: bool,
    pub plan_progress: u8,
    pub modified_files: Vec<String>,
    pub test_result: Option<String>,
    pub tab: Tab,
    pub file_path: String,
    pub file_content: String,
    pub show_files_panel: bool,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            input: String::new(),
            history: Vec::new(),
            status: "Ready".into(),
            running: false,
            plan_progress: 0,
            modified_files: Vec::new(),
            test_result: None,
            tab: Tab::Chat,
            file_path: String::new(),
            file_content: String::new(),
            show_files_panel: false,
        }
    }
}

pub struct KinApp {
    pub state: UiState,
    agent: Option<Arc<Agent>>,
    db: Option<Arc<Database>>,
    rx: Option<mpsc::Receiver<String>>,
    tx: Option<mpsc::Sender<String>>,
    runtime: Option<Arc<tokio::runtime::Runtime>>,
    logo: Option<egui::TextureHandle>,
    logo_loaded: bool,
    config: Option<KinConfig>,
    caps: Option<Capabilities>,
    portable_root: Option<PathBuf>,
}

impl KinApp {
    pub fn new(runtime: Option<Arc<tokio::runtime::Runtime>>) -> Self {
        Self {
            state: UiState::default(),
            agent: None,
            db: None,
            rx: None,
            tx: None,
            runtime,
            logo: None,
            logo_loaded: false,
            config: None,
            caps: None,
            portable_root: None,
        }
    }

    pub fn wire(&mut self, agent: Arc<Agent>, db: Arc<Database>, config: KinConfig, caps: Capabilities, root: PathBuf) {
        let (tx, rx) = mpsc::channel(256);
        self.agent = Some(agent);
        self.db = Some(db);
        self.tx = Some(tx.clone());
        self.rx = Some(rx);
        self.config = Some(config);
        self.caps = Some(caps);
        self.portable_root = Some(root);
    }

    fn poll_messages(&mut self) {
        if let Some(rx) = &mut self.rx {
            while let Ok(msg) = rx.try_recv() {
                if msg.starts_with("Done:") || msg.starts_with("Error:") || msg == "Task completed." {
                    self.state.running = false;
                    self.state.status = "Ready".into();
                }
                self.state.history.push(("system".into(), msg));
            }
        }
    }

    fn submit(&mut self) {
        let goal = self.state.input.trim().to_string();
        if goal.is_empty() || self.state.running {
            return;
        }
        self.state.input.clear();
        self.state.history.push(("user".into(), goal.clone()));
        self.state.running = true;
        self.state.status = "Running...".into();

        let agent = self.agent.clone();
        let tx = self.tx.clone();
        let rt = self.runtime.clone();
        if let Some(rt) = rt {
            rt.spawn(async move {
            if let Some(agent) = agent {
                let mut a = (*agent).clone();
                a.event_tx = tx.clone();
                let limits = kin_core::TaskLimits::default();
                match a.run_task(goal, None, limits).await {
                    Ok(task) => {
                        if let Some(tx) = &a.event_tx {
                            let _ = tx.send(format!("Done: {:?}", task.state)).await;
                            if let Some(s) = task.summary {
                                let _ = tx.send(format!("Summary: {}", s)).await;
                            }
                        }
                    }
                    Err(e) => {
                        if let Some(tx) = &a.event_tx {
                            let _ = tx.send(format!("Error: {}", e)).await;
                        }
                    }
                }
            }
        });
        }
    }

    fn read_file(&mut self) {
        if self.state.file_path.is_empty() {
            return;
        }
        let agent = self.agent.clone();
        let rt = self.runtime.clone();
        let path = self.state.file_path.clone();
        let tx = self.tx.clone();
        if let Some(rt) = rt {
            rt.spawn(async move {
                if let Some(agent) = agent {
                    if let Ok(r) = agent.tools.invoke("read_file", serde_json::json!({"path": path})).await {
                        if let Some(tx) = tx {
                            let _ = tx.send(format!("FILE_CONTENT::{}", r.output)).await;
                        }
                    }
                }
            });
        }
    }
}

impl Drop for KinApp {
    fn drop(&mut self) {
        if let Some(rt) = self.runtime.take() {
            std::mem::forget(rt);
        }
    }
}

impl eframe::App for KinApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Apply AionUi-inspired dark theme (once).
        if !self.logo_loaded {
            let mut visuals = egui::Visuals::dark();
            visuals.window_fill = egui::Color32::from_rgb(14, 14, 14);
            visuals.panel_fill = egui::Color32::from_rgb(14, 14, 14);
            visuals.faint_bg_color = egui::Color32::from_rgb(26, 26, 26);
            visuals.extreme_bg_color = egui::Color32::from_rgb(10, 10, 10);
            visuals.code_bg_color = egui::Color32::from_rgb(26, 26, 26);
            visuals.selection.bg_fill = egui::Color32::from_rgb(77, 159, 255);
            visuals.selection.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(255, 255, 255));
            visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(26, 26, 26);
            visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(206, 211, 218));
            visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(38, 38, 38);
            visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(206, 211, 218));
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(51, 51, 51);
            visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(255, 255, 255));
            visuals.widgets.active.bg_fill = egui::Color32::from_rgb(77, 159, 255);
            visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(255, 255, 255));
            ctx.set_visuals(visuals);
        }

        if !self.logo_loaded {
            self.logo_loaded = true;
            let bytes = include_bytes!("../../../assets/logo.png");
            if let Ok(img) = image::load_from_memory(bytes) {
                let size = [img.width() as usize, img.height() as usize];
                let rgba = img.to_rgba8();
                let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_flat_samples().as_slice());
                self.logo = Some(ctx.load_texture("logo", color_image, egui::TextureOptions::LINEAR));
            }
        }
        self.poll_messages();

        // Handle file content messages
        // (stored in history with FILE_CONTENT:: prefix)
        // move to file_content
        // We'll handle in poll by checking last message
        // Simpler: check history for file content markers
        // (done below)

        let glass_fill = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 40);
        let glass_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 80));

        egui::TopBottomPanel::top("nav_bar")
            .frame(egui::Frame::default().fill(glass_fill).stroke(glass_stroke).rounding(egui::Rounding::same(12)).inner_margin(egui::Margin::symmetric(12, 8)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(tex) = &self.logo {
                        ui.add(egui::Image::new(tex).fit_to_exact_size(egui::vec2(28.0, 28.0)));
                    }
                    ui.label(egui::RichText::new("KinDrive").strong().size(18.0));
                    ui.add_space(20.0);
                    for (label, tab) in [("Chat", Tab::Chat), ("Files", Tab::Files), ("Settings", Tab::Settings)] {
                        let selected = self.state.tab == tab;
                        let text = if selected {
                            egui::RichText::new(label).strong()
                        } else {
                            egui::RichText::new(label)
                        };
                        if ui.selectable_label(selected, text).clicked() {
                            self.state.tab = tab;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.state.running {
                            ui.spinner();
                        }
                        ui.label(&self.state.status);
                    });
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            match self.state.tab {
                Tab::Chat => {
                    egui::ScrollArea::vertical().max_height(ui.available_height() - 60.0).show(ui, |ui| {
                        for (role, content) in &self.state.history {
                            let (align, color) = match role.as_str() {
                                "user" => (egui::Align::RIGHT, egui::Color32::from_rgb(100, 180, 255)),
                                "system" => (egui::Align::LEFT, egui::Color32::from_gray(180)),
                                _ => (egui::Align::LEFT, egui::Color32::from_gray(220)),
                            };
                            ui.with_layout(egui::Layout::top_down(align), |ui| {
                                egui::Frame::default()
                                    .fill(color.linear_multiply(0.15))
                                    .rounding(egui::Rounding::same(8))
                                    .inner_margin(egui::Margin::symmetric(10, 6))
                                    .show(ui, |ui| {
                                        ui.label(egui::RichText::new(format!("[{}]", role)).small().weak());
                                        ui.label(content);
                                    });
                            });
                            ui.add_space(4.0);
                        }
                    });

                    ui.separator();
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut self.state.input)
                                .hint_text("Ask KinDrive... (Enter to send)")
                                .desired_width(ui.available_width() - 80.0),
                        );
                        if ui.button("Send").clicked() || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
                            self.submit();
                        }
                    });
                }
                Tab::Files => {
                    ui.label("File viewer / editor");
                    ui.horizontal(|ui| {
                        ui.label("Path:");
                        ui.text_edit_singleline(&mut self.state.file_path);
                        if ui.button("Read").clicked() {
                            self.read_file();
                        }
                    });
                    ui.separator();
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.add(egui::TextEdit::multiline(&mut self.state.file_content).desired_rows(20).code_editor());
                    });
                }
                Tab::Settings => {
                    ui.label("Settings");
                    ui.label(format!("Status: {}", self.state.status));
                    ui.label(format!("Running: {}", self.state.running));

                    // Model selector
                    let mut models: Vec<String> = Vec::new();
                    if let Some(root) = &self.portable_root {
                        if let Ok(entries) = std::fs::read_dir(root.join("models")) {
                            for e in entries.flatten() {
                                let name = e.file_name().to_string_lossy().to_string();
                                if name.ends_with(".gguf") {
                                    models.push(name);
                                }
                            }
                        }
                    }
                    let current = self.config.as_ref().and_then(|c| c.model_file.clone()).unwrap_or_default();
                    let mut selected = current.clone();
                    egui::ComboBox::from_label("Model")
                        .selected_text(if selected.is_empty() { "none" } else { &selected })
                        .show_ui(ui, |ui| {
                            for m in &models {
                                ui.selectable_value(&mut selected, m.clone(), m);
                            }
                        });
                    if selected != current && !selected.is_empty() {
                        if let Some(cfg) = &mut self.config {
                            cfg.model_file = Some(selected.clone());
                            if let Some(root) = &self.portable_root {
                                let _ = cfg.save(&root.join("config").join("kindrive.toml"));
                            }
                        }
                        let caps = self.caps.clone().unwrap_or_else(kin_platform::Capabilities::detect);
                        let cfg = self.config.clone().unwrap_or_default();
                        let inference = kin_runtime::select_inference(&cfg, &caps);
                        if let Some(agent) = &self.agent {
                            let tools = agent.tools.clone();
                            let db = self.db.clone();
                            let mut new_agent = kin_agent::Agent::new(Arc::new(inference), tools);
                            if let Some(db) = db {
                                new_agent = new_agent.with_memory(db);
                            }
                            self.agent = Some(Arc::new(new_agent));
                            self.state.status = format!("Switched to {}", selected);
                        }
                    }

                    if ui.button("Clear history").clicked() {
                        self.state.history.clear();
                    }
                }
            }
        });

        // Handle file content messages from history
        // (poll for FILE_CONTENT:: markers and move to file_content)
        let mut to_remove = Vec::new();
        for (i, (role, content)) in self.state.history.iter().enumerate() {
            if role == "system" && content.starts_with("FILE_CONTENT::") {
                self.state.file_content = content.trim_start_matches("FILE_CONTENT::").to_string();
                to_remove.push(i);
            }
        }
        for i in to_remove.into_iter().rev() {
            self.state.history.remove(i);
        }

        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
}

fn load_icon() -> egui::IconData {
    let bytes = include_bytes!("../../../assets/logo.png");
    if let Ok(img) = image::load_from_memory(bytes) {
        let rgba = img.to_rgba8();
        egui::IconData {
            rgba: rgba.into_raw(),
            width: img.width(),
            height: img.height(),
        }
    } else {
        egui::IconData::default()
    }
}

pub fn default_native_options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 680.0])
            .with_title("KinDrive")
            .with_icon(load_icon()),
        ..Default::default()
    }
}

pub fn run_ui(runtime: Arc<tokio::runtime::Runtime>) -> eframe::Result<()> {
    eframe::run_native(
        "KinDrive",
        default_native_options(),
        Box::new(|_cc| Ok(Box::new(KinApp::new(Some(runtime))))),
    )
}