//! Native Spotlight-style UI (egui).

use eframe::egui;
use kin_agent::Agent;
use kin_memory::Database;
use std::sync::Arc;
use tokio::sync::mpsc;

pub struct UiState {
    pub input: String,
    pub history: Vec<(String, String)>, // (role, content)
    pub status: String,
    pub running: bool,
    pub plan_progress: u8,
    pub modified_files: Vec<String>,
    pub test_result: Option<String>,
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
        }
    }
}

pub struct KinApp {
    pub state: UiState,
    agent: Option<Arc<Agent>>,
    db: Option<Arc<Database>>,
    rx: Option<mpsc::Receiver<String>>,
    tx: Option<mpsc::Sender<String>>,
    runtime: Arc<tokio::runtime::Runtime>,
}

impl KinApp {
    pub fn new(runtime: Arc<tokio::runtime::Runtime>) -> Self {
        Self {
            state: UiState::default(),
            agent: None,
            db: None,
            rx: None,
            tx: None,
            runtime,
        }
    }

    pub fn wire(&mut self, agent: Arc<Agent>, db: Arc<Database>) {
        let (tx, rx) = mpsc::channel(256);
        self.agent = Some(agent);
        self.db = Some(db);
        self.tx = Some(tx.clone());
        self.rx = Some(rx);
        // attach tx to agent? Agent holds Option sender; set via field not exposed. We'll just keep local.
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
}

impl eframe::App for KinApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_messages();

        // Spotlight-like centered window
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("KinDrive");
            ui.label(&self.state.status);
            ui.separator();

            // History
            egui::ScrollArea::vertical()
                .max_height(300.0)
                .show(ui, |ui| {
                    for (role, content) in &self.state.history {
                        ui.horizontal(|ui| {
                            ui.strong(format!("[{}]", role));
                            ui.label(content);
                        });
                    }
                });

            ui.separator();
            ui.horizontal(|ui| {
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.state.input)
                        .hint_text("Ask KinDrive... (Ctrl+Enter to run)"),
                );
                if ui.button("Run").clicked() || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.ctrl)) {
                    self.submit();
                }
            });

            if self.state.running {
                ui.spinner();
                ui.label(format!("Progress: {}%", self.state.plan_progress));
            }

            if let Some(tr) = &self.state.test_result {
                ui.collapsing("Test results", |ui| {
                    ui.monospace(tr);
                });
            }
        });

        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
}

impl KinApp {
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
        rt.spawn(async move {
            if let Some(agent) = agent {
                let mut a = (*agent).clone();
                // attach tx by rebuilding? Agent has event_tx field; set it.
                a.event_tx = tx;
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
        // running stays true until a terminal message arrives (see poll_messages).
        let _ = self.runtime.clone();
    }
}

pub fn run_ui(runtime: Arc<tokio::runtime::Runtime>) -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([640.0, 480.0])
            .with_title("KinDrive"),
        ..Default::default()
    };
    eframe::run_native(
        "KinDrive",
        options,
        Box::new(|_cc| Ok(Box::new(KinApp::new(runtime)))),
    )
}
