use crate::{Database, ProjectMemory, TaskRecord};
use kin_core::KinResult;

/// High-level repository over the memory database.
pub struct MemoryRepo {
    db: Database,
}

impl MemoryRepo {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn db(&self) -> &Database {
        &self.db
    }

    pub fn into_db(self) -> Database {
        self.db
    }

    pub fn save_project(&self, pm: &ProjectMemory) -> KinResult<()> {
        self.db.upsert_project(pm)
    }

    pub fn load_project(&self, id: &str) -> KinResult<Option<ProjectMemory>> {
        self.db.get_project(id)
    }

    pub fn save_task(&self, t: &TaskRecord) -> KinResult<()> {
        self.db.upsert_task(t)
    }

    pub fn checkpoint(&self) -> KinResult<()> {
        self.db.checkpoint()
    }
}
