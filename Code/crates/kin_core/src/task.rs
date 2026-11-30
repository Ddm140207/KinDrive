use crate::ids::TaskId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    #[default]
    Created,
    Understanding,
    Exploring,
    Planning,
    Executing,
    Testing,
    Evaluating,
    Iterating,
    Delivering,
    Completed,
    Failed,
    Cancelled,
}

impl TaskState {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Understanding => "understanding",
            Self::Exploring => "exploring",
            Self::Planning => "planning",
            Self::Executing => "executing",
            Self::Testing => "testing",
            Self::Evaluating => "evaluating",
            Self::Iterating => "iterating",
            Self::Delivering => "delivering",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskLimits {
    pub max_iterations: u32,
    pub max_seconds: u64,
    pub max_tool_calls: u32,
}

impl Default for TaskLimits {
    fn default() -> Self {
        Self {
            max_iterations: 25,
            max_seconds: 300,
            max_tool_calls: 200,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: TaskId,
    pub goal: String,
    pub state: TaskState,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub limits: TaskLimits,
    pub iterations: u32,
    pub tool_calls: u32,
    pub summary: Option<String>,
    pub error: Option<String>,
}

impl Task {
    pub fn new(goal: impl Into<String>, limits: TaskLimits) -> Self {
        let now = chrono::Utc::now();
        Self {
            id: TaskId::new(),
            goal: goal.into(),
            state: TaskState::Created,
            created_at: now,
            updated_at: now,
            limits,
            iterations: 0,
            tool_calls: 0,
            summary: None,
            error: None,
        }
    }

    pub fn transition(&mut self, state: TaskState) {
        self.state = state;
        self.updated_at = chrono::Utc::now();
    }

    pub fn is_terminal(&self) -> bool {
        matches!(
            self.state,
            TaskState::Completed | TaskState::Failed | TaskState::Cancelled
        )
    }
}
