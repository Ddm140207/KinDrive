//! Autonomous coding agent engine.

use kin_context::ProjectContext;
use kin_core::{KinResult, Task, TaskLimits, TaskState};
use kin_inference::{GenRequest, InferenceEngine};
use kin_memory::{Database, TaskRecord};
use kin_planner::PlanBuilder;
use kin_tools::ToolBroker;
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::mpsc;

#[derive(Clone)]
pub struct Agent {
    pub inference: Arc<InferenceEngine>,
    pub tools: Arc<ToolBroker>,
    pub memory: Option<Arc<Database>>,
    pub event_tx: Option<mpsc::Sender<String>>,
}

impl Agent {
    pub fn new(inference: Arc<InferenceEngine>, tools: Arc<ToolBroker>) -> Self {
        Self {
            inference,
            tools,
            memory: None,
            event_tx: None,
        }
    }

    pub fn with_memory(mut self, db: Arc<Database>) -> Self {
        self.memory = Some(db);
        self
    }

    async fn emit(&self, msg: String) {
        if let Some(tx) = &self.event_tx {
            let _ = tx.send(msg).await;
        }
    }

    pub async fn run_task(
        &self,
        goal: String,
        project_root: Option<std::path::PathBuf>,
        limits: TaskLimits,
    ) -> KinResult<Task> {
        let mut task = Task::new(goal.clone(), limits.clone());
        let started = std::time::Instant::now();

        self.persist(&task).await;

        // 1. Understand
        task.transition(TaskState::Understanding);
        self.emit(format!("Understanding: {}", goal)).await;

        // 2. Explore
        task.transition(TaskState::Exploring);
        self.emit("Exploring project...".into()).await;
        let mut context = String::new();
        if let Some(root) = &project_root {
            match ProjectContext::discover(root, &[]) {
                Ok(ctx) => {
                    context = ctx.summary();
                    // read a few relevant files
                    for f in ctx.relevant_files(&goal, 8) {
                        if let Ok(r) = self.tools.invoke("read_file", json!({"path": f.to_string_lossy(), "max_bytes": 12000})).await {
                            context.push_str(&format!("\n--- {} ---\n{}", f.display(), r.output));
                        }
                    }
                }
                Err(e) => context = format!("explore error: {}", e),
            }
        }
        let _ = self.tools.invoke("list_files", json!({"path": project_root.clone().unwrap_or_default().to_string_lossy(), "max_depth": 2})).await;

        // 3. Plan
        task.transition(TaskState::Planning);
        self.emit("Planning...".into()).await;
        let _plan = PlanBuilder::default_plan(&goal);

        // 4. Execute loop (autonomous tool calling)
        task.transition(TaskState::Executing);
        self.emit("Executing...".into()).await;

        let tools_desc: String = self
            .tools
            .list()
            .iter()
            .map(|t| format!("- {}: {} params={}", t.name, t.description, t.parameters))
            .collect::<Vec<_>>()
            .join("\n");

        let mut done_summary: Option<String> = None;

        while !task.is_terminal() {
            if task.iterations >= task.limits.max_iterations {
                self.emit("Max iterations reached.".into()).await;
                break;
            }
            if started.elapsed().as_secs() >= task.limits.max_seconds {
                self.emit("Time limit reached.".into()).await;
                break;
            }
            task.iterations += 1;
            self.emit(format!("Iteration {}", task.iterations)).await;

            let prompt = format!(
                "You are KinDrive, an autonomous coding agent. Respond ONLY with valid JSON, no markdown.\n\
                 Goal: {goal}\n\
                 Project context:\n{context}\n\
                 Available tools:\n{tools_desc}\n\n\
                 Choose the next action. Output JSON only:\n\
                 {{\"tool\":\"<tool_name>\",\"args\":{{...}}}} to call a tool, OR\n\
                 {{\"done\":true,\"summary\":\"<final summary>\"}} when finished."
            );

            let gen_res = self
                .inference
                .generate(GenRequest {
                    prompt,
                    system: Some("You are KinDrive autonomous agent. Output JSON only.".into()),
                    max_tokens: 512,
                    temperature: 0.1,
                    stop: vec![],
                })
                .await;

            let raw = match gen_res {
                Ok(r) => r.text,
                Err(e) => {
                    self.emit(format!("Inference error: {}", e)).await;
                    break;
                }
            };

            // Extract JSON from response (handle fences).
            let json_str = extract_json(&raw);
            let parsed: Value = match serde_json::from_str(&json_str) {
                Ok(v) => v,
                Err(_) => {
                    self.emit(format!("Non-JSON response: {}", raw.chars().take(200).collect::<String>())).await;
                    // feed back as context and continue
                    context.push_str(&format!("\n[agent] non-json: {}", raw));
                    continue;
                }
            };

            if parsed.get("done").and_then(|v| v.as_bool()).unwrap_or(false) {
                done_summary = parsed.get("summary").and_then(|v| v.as_str()).map(String::from);
                break;
            }

            if let Some(tool_name) = parsed.get("tool").and_then(|v| v.as_str()) {
                let args = parsed.get("args").cloned().unwrap_or(json!({}));
                self.emit(format!("Tool: {} {}", tool_name, args)).await;
                let result = self.tools.invoke(tool_name, args).await;
                match result {
                    Ok(r) => {
                        context.push_str(&format!("\n[tool:{}] success={} output={}", tool_name, r.success, r.output.chars().take(4000).collect::<String>()));
                        task.tool_calls += 1;
                    }
                    Err(e) => {
                        context.push_str(&format!("\n[tool:{}] error={}", tool_name, e));
                    }
                }
            } else {
                self.emit("Response had no tool/done field.".into()).await;
                break;
            }
        }

        // 5. Test
        task.transition(TaskState::Testing);
        self.emit("Testing...".into()).await;
        if let Some(root) = &project_root {
            if let Ok(r) = self.tools.invoke("run_tests", json!({"path": root.to_string_lossy()})).await {
                context.push_str(&format!("\n[tests] success={} \n{}", r.success, r.output.chars().take(4000).collect::<String>()));
                self.emit(format!("Tests: success={}", r.success)).await;
            }
        }

        // 6. Deliver
        task.transition(TaskState::Delivering);
        self.emit("Delivering...".into()).await;
        let summary = if let Some(s) = done_summary {
            s
        } else {
            let prompt = format!("Summarize the work done for goal: {}. Context:\n{}", goal, context.chars().take(6000).collect::<String>());
            self.inference
                .generate(GenRequest {
                    prompt,
                    system: Some("You are KinDrive. Summarize concisely.".into()),
                    max_tokens: 256,
                    temperature: 0.3,
                    stop: vec![],
                })
                .await
                .map(|r| r.text)
                .unwrap_or_else(|_| "Task completed.".into())
        };
        task.summary = Some(summary);
        task.transition(TaskState::Completed);
        self.persist(&task).await;
        self.emit("Task completed.".into()).await;
        Ok(task)
    }

    async fn persist(&self, task: &Task) {
        if let Some(db) = &self.memory {
            let _ = db.upsert_task(&TaskRecord {
                id: task.id.to_string(),
                goal: task.goal.clone(),
                state: task.state.as_str().to_string(),
                project_id: None,
                summary: task.summary.clone(),
                error: task.error.clone(),
                created_at: task.created_at,
                updated_at: task.updated_at,
            });
        }
    }

    pub async fn cancel(&self) -> KinResult<()> {
        self.inference.cancel().await
    }
}



// remove trailing junk imports
fn extract_json(raw: &str) -> String {
    let trimmed = raw.trim();
    // strip markdown fences
    if let Some(start) = trimmed.find("```") {
        let rest = &trimmed[start..];
        if let Some(end) = rest[3..].find("```") {
            let inner = &rest[3..end + 3];
            // remove leading language tag
            let inner = inner.trim_start_matches(|c: char| c.is_alphanumeric() || c == '-');
            return inner.trim().to_string();
        }
    }
    // find first '{' and last '}'
    if let (Some(s), Some(e)) = (trimmed.find('{'), trimmed.rfind('}')) {
        if e > s {
            return trimmed[s..=e].to_string();
        }
    }
    trimmed.to_string()
}
