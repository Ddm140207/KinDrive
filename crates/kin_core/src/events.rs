use crate::ids::{SessionId, TaskId};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

/// A typed event emitted by KinDrive subsystems.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    RuntimeStarted { session: SessionId },
    RuntimeStopping,
    ModelLoading { name: String },
    ModelLoaded { name: String },
    ModelUnloaded,
    InferenceStarted { request_id: String },
    InferenceFinished { request_id: String },
    TaskCreated { task: TaskId },
    TaskStateChanged { task: TaskId, state: String },
    TaskProgress { task: TaskId, message: String, percent: Option<u8> },
    FileChanged { path: String },
    ToolInvoked { tool: String },
    PermissionRequested { id: String, description: String },
    Error { message: String },
}

type Handler = Arc<dyn Fn(Event) + Send + Sync>;

/// Minimal in-process event bus. Thread-safe, synchronous dispatch.
#[derive(Clone, Default)]
pub struct EventBus {
    inner: Arc<Mutex<Vec<Handler>>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe<F>(&self, f: F)
    where
        F: Fn(Event) + Send + Sync + 'static,
    {
        self.inner.lock().unwrap().push(Arc::new(f));
    }

    pub fn publish(&self, event: Event) {
        let handlers: Vec<Handler> = self.inner.lock().unwrap().clone();
        for h in handlers {
            h(event.clone());
        }
    }
}

impl std::fmt::Debug for EventBus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EventBus").finish()
    }
}


