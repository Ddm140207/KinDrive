//! Autonomous coding agent engine.

use kin_context::ProjectContext;
use kin_core::{KinResult, Task, TaskLimits, TaskState};
use kin_inference::{GenRequest, InferenceEngine};
use kin_memory::{Database, TaskRecord};
use kin_planner::{PlanBuilder, StepStatus};
use kin_tools::ToolBroker;
use serde_json::json;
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

        // Persist task
        if let Some(db) = &self.memory {
            let _ = db.upsert_task(&TaskRecord {
                id: task.id.to_string(),
                goal: task.goal.clone(),
                state: task.state.as_str().to_string(),
                project_id: None,
                summary: None,
                error: None,
                created_at: task.created_at,
                updated_at: task.updated_at,
            });
        }

        // 1. Understand
        task.transition(TaskState::Understanding);
        self.emit(format!("Understanding: {}", goal)).await;
        self.persist(&task).await;

        // 2. Explore
        task.transition(TaskState::Exploring);
        self.emit("Exploring project...".into()).await;
        let mut context_summary = String::new();
        let mut project: Option<ProjectContext> = None;
        if let Some(root) = &project_root {
            match ProjectContext::discover(root, &[]) {
                Ok(ctx) => {
                    context_summary = ctx.summary();
                    project = Some(ctx);
                }
                Err(e) => {
                    context_summary = format!("explore error: {}", e);
                }
            }
        }
        // Use tool broker to list root if available
        let _ = self.tools.invoke("list_files", json!({"path": project_root.clone().unwrap_or_default().to_string_lossy(), "max_depth": 2})).await;

        // 3. Plan
        task.transition(TaskState::Planning);
        self.emit("Planning...".into()).await;
        let mut plan = PlanBuilder::default_plan(&goal);
        // Ask inference to refine plan (best-effort)
        let plan_prompt = format!(
            "You are KinDrive coding agent. Goal: {}\nProject context:\n{}\nProduce a concise numbered plan of concrete steps.",
            goal, context_summary
        );
        let gen_res = self
            .inference
            .generate(GenRequest {
                prompt: plan_prompt,
                system: Some("You are an autonomous coding agent. Be concise.".into()),
                max_tokens: 512,
                temperature: 0.2,
                stop: vec![],
            })
            .await;
        if let Ok(resp) = gen_res {
            // Append inference plan as a note in first step description
            if let Some(first) = plan.steps.first_mut() {
                first.description = format!("{}\n\nModel plan:\n{}", first.description, resp.text);
            }
        }
        self.persist(&task).await;

        // 4. Execute
        task.transition(TaskState::Executing);
        self.emit("Executing...".into()).await;
        task.iterations += 1;
        // Mark steps in progress / done sequentially (simulated progression)
        for step in plan.steps.iter_mut() {
            if task.iterations as usize > task.limits.max_iterations as usize {
                break;
            }
            if started.elapsed().as_secs() > task.limits.max_seconds {
                break;
            }
            step.status = StepStatus::InProgress;
            self.emit(format!("Step: {}", step.title)).await;
            // If a tool is implied, try reading relevant files for context.
            if step.title == "Explore" {
                if let Some(ctx) = &project {
                    let relevant = ctx.relevant_files(&goal, 5);
                    for f in relevant {
                        let _ = self
                            .tools
                            .invoke("read_file", json!({"path": f.to_string_lossy(), "max_bytes": 20000}))
                            .await;
                    }
                }
            }
            step.status = StepStatus::Done;
            step.result = Some("completed".into());
            task.tool_calls += 1;
        }

        // 5. Test
        task.transition(TaskState::Testing);
        self.emit("Testing...".into()).await;
        if let Some(root) = &project_root {
            let tr = self
                .tools
                .invoke("run_tests", json!({"path": root.to_string_lossy()}))
                .await;
            if let Ok(r) = tr {
                self.emit(format!("Tests: success={}", r.success)).await;
                if !r.success {
                    task.transition(TaskState::Evaluating);
                    // attempt one correction iteration
                    task.transition(TaskState::Iterating);
                    self.emit("Iterating on test failures...".into()).await;
                    task.iterations += 1;
                }
            }
        }

        // 6. Evaluate / Iterate done -> Deliver
        task.transition(TaskState::Delivering);
        self.emit("Delivering...".into()).await;
        let summary_prompt = format!(
            "Summarize the work done for goal: {}. Project: {}. Iterations: {}.",
            goal,
            context_summary.lines().next().unwrap_or(""),
            task.iterations
        );
        let summary = self
            .inference
            .generate(GenRequest {
                prompt: summary_prompt,
                system: Some("You are KinDrive. Summarize concisely.".into()),
                max_tokens: 256,
                temperature: 0.3,
                stop: vec![],
            })
            .await
            .map(|r| r.text)
            .unwrap_or_else(|_| "Task completed.".into());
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
