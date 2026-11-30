use kin_core::KinResult;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepStatus {
    Pending,
    InProgress,
    Done,
    Failed,
    Skipped,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanStep {
    pub id: String,
    pub title: String,
    pub description: String,
    pub tool: Option<String>,
    pub status: StepStatus,
    pub result: Option<String>,
}

impl PlanStep {
    pub fn new(title: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title: title.into(),
            description: description.into(),
            tool: None,
            status: StepStatus::Pending,
            result: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub goal: String,
    pub steps: Vec<PlanStep>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl Plan {
    pub fn new(goal: impl Into<String>) -> Self {
        Self {
            goal: goal.into(),
            steps: Vec::new(),
            created_at: chrono::Utc::now(),
        }
    }
    pub fn add_step(&mut self, step: PlanStep) {
        self.steps.push(step);
    }
    pub fn next_pending(&self) -> Option<usize> {
        self.steps.iter().position(|s| s.status == StepStatus::Pending)
    }
    pub fn is_complete(&self) -> bool {
        self.steps
            .iter()
            .all(|s| matches!(s.status, StepStatus::Done | StepStatus::Skipped))
    }
    pub fn progress_percent(&self) -> u8 {
        if self.steps.is_empty() {
            return 0;
        }
        let done = self
            .steps
            .iter()
            .filter(|s| matches!(s.status, StepStatus::Done | StepStatus::Skipped))
            .count();
        ((done as f32 / self.steps.len() as f32) * 100.0) as u8
    }
}

/// A simple planner that turns a goal + context summary into a plan.
pub struct PlanBuilder;
impl PlanBuilder {
    pub fn default_plan(goal: &str) -> Plan {
        let mut plan = Plan::new(goal);
        plan.add_step(PlanStep::new("Understand", "Interpret the user goal and constraints."));
        plan.add_step(PlanStep::new("Explore", "Inspect project structure and relevant files."));
        plan.add_step(PlanStep::new("Plan", "Create a concrete execution plan."));
        plan.add_step(PlanStep::new("Execute", "Apply code changes and run tools."));
        plan.add_step(PlanStep::new("Test", "Run tests and validations."));
        plan.add_step(PlanStep::new("Evaluate", "Analyze results and errors."));
        plan.add_step(PlanStep::new("Iterate", "Fix issues and repeat if needed."));
        plan.add_step(PlanStep::new("Deliver", "Summarize changes and results."));
        plan
    }
}

// convenience
pub fn parse_plan_json(_s: &str) -> KinResult<Plan> {
    Err(kin_core::KinError::Other("not implemented".into()))
}
