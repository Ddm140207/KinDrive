use crate::models::*;
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_memory_roundtrip() {
        let db = Database::in_memory().unwrap();
        let c = db.create_conversation("test", None).unwrap();
        db.add_message(&c.id, "user", "hello world").unwrap();
        let msgs = db.messages(&c.id).unwrap();
        assert_eq!(msgs.len(), 1);
        let convs = db.list_conversations(10).unwrap();
        assert_eq!(convs.len(), 1);
    }

    #[test]
    fn preferences() {
        let db = Database::in_memory().unwrap();
        db.set_preference("k", "v").unwrap();
        assert_eq!(db.get_preference("k").unwrap(), Some("v".into()));
        db.set_preference("k", "v2").unwrap();
        assert_eq!(db.get_preference("k").unwrap(), Some("v2".into()));
    }

    #[test]
    fn project_memory() {
        let db = Database::in_memory().unwrap();
        let pm = ProjectMemory {
            project_id: "p1".into(),
            root_path: "/tmp".into(),
            name: "proj".into(),
            languages: vec!["Rust".into()],
            frameworks: vec![],
            notes: "note".into(),
            updated_at: chrono::Utc::now(),
        };
        db.upsert_project(&pm).unwrap();
        let got = db.get_project("p1").unwrap().unwrap();
        assert_eq!(got.name, "proj");
        assert_eq!(got.languages, vec!["Rust"]);
    }

    #[test]
    fn fts_search() {
        let db = Database::in_memory().unwrap();
        let c = db.create_conversation("t", None).unwrap();
        db.add_message(&c.id, "user", "the quick brown fox").unwrap();
        db.add_message(&c.id, "assistant", "jumps over the lazy dog").unwrap();
        let res = db.search_messages("fox", 10).unwrap();
        assert_eq!(res.len(), 1);
    }

    #[test]
    fn audit_and_knowledge() {
        let db = Database::in_memory().unwrap();
        db.audit("read", "file", "ok", None).unwrap();
        let id = db.add_knowledge(None, "note", "content").unwrap();
        assert!(!id.is_empty());
    }
}

use crate::models::new_id;
use chrono::{DateTime, Utc};
use kin_core::KinResult;
use r2d2::{Pool, PooledConnection};
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::params;
use std::path::Path;

pub type Conn = PooledConnection<SqliteConnectionManager>;

pub struct Database {
    pool: Pool<SqliteConnectionManager>,
}

impl Database {
    pub fn open(path: &Path) -> KinResult<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| kin_core::KinError::Io(e))?;
        }
        let manager = SqliteConnectionManager::file(path);
        let pool = Pool::new(manager).map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        let db = Self { pool };
        db.migrate()?;
        Ok(db)
    }

    pub fn in_memory() -> KinResult<Self> {
        let manager = SqliteConnectionManager::memory();
        let pool = Pool::new(manager).map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        let db = Self { pool };
        db.migrate()?;
        Ok(db)
    }

    pub fn conn(&self) -> KinResult<Conn> {
        self.pool
            .get()
            .map_err(|e| kin_core::KinError::Storage(e.to_string()))
    }

    fn migrate(&self) -> KinResult<()> {
        let conn = self.conn()?;
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS conversations (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                project_id TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS messages (
                id TEXT PRIMARY KEY,
                conversation_id TEXT NOT NULL,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                created_at TEXT NOT NULL,
                FOREIGN KEY(conversation_id) REFERENCES conversations(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS preferences (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS project_memory (
                project_id TEXT PRIMARY KEY,
                root_path TEXT NOT NULL,
                name TEXT NOT NULL,
                languages TEXT NOT NULL DEFAULT '[]',
                frameworks TEXT NOT NULL DEFAULT '[]',
                notes TEXT NOT NULL DEFAULT '',
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS tasks (
                id TEXT PRIMARY KEY,
                goal TEXT NOT NULL,
                state TEXT NOT NULL,
                project_id TEXT,
                summary TEXT,
                error TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS audit_log (
                id TEXT PRIMARY KEY,
                timestamp TEXT NOT NULL,
                action TEXT NOT NULL,
                target TEXT NOT NULL,
                outcome TEXT NOT NULL,
                details TEXT
            );

            CREATE TABLE IF NOT EXISTS knowledge (
                id TEXT PRIMARY KEY,
                project_id TEXT,
                kind TEXT NOT NULL,
                content TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE VIRTUAL TABLE IF NOT EXISTS knowledge_fts USING fts5(
                content, kind,
                content='knowledge',
                content_rowid='rowid'
            );
            CREATE TRIGGER IF NOT EXISTS knowledge_ai AFTER INSERT ON knowledge BEGIN
                INSERT INTO knowledge_fts(rowid, content, kind) VALUES (new.rowid, new.content, new.kind);
            END;
            CREATE TRIGGER IF NOT EXISTS knowledge_ad AFTER DELETE ON knowledge BEGIN
                INSERT INTO knowledge_fts(knowledge_fts, rowid, content, kind) VALUES('delete', old.rowid, old.content, old.kind);
            END;
            CREATE TRIGGER IF NOT EXISTS knowledge_au AFTER UPDATE ON knowledge BEGIN
                INSERT INTO knowledge_fts(knowledge_fts, rowid, content, kind) VALUES('delete', old.rowid, old.content, old.kind);
                INSERT INTO knowledge_fts(rowid, content, kind) VALUES (new.rowid, new.content, new.kind);
            END;

            -- FTS5 for message search
            CREATE VIRTUAL TABLE IF NOT EXISTS messages_fts USING fts5(
                content,
                content='messages',
                content_rowid='rowid'
            );

            CREATE TRIGGER IF NOT EXISTS messages_ai AFTER INSERT ON messages BEGIN
                INSERT INTO messages_fts(rowid, content) VALUES (new.rowid, new.content);
            END;
            CREATE TRIGGER IF NOT EXISTS messages_ad AFTER DELETE ON messages BEGIN
                INSERT INTO messages_fts(messages_fts, rowid, content) VALUES('delete', old.rowid, old.content);
            END;
            CREATE TRIGGER IF NOT EXISTS messages_au AFTER UPDATE ON messages BEGIN
                INSERT INTO messages_fts(messages_fts, rowid, content) VALUES('delete', old.rowid, old.content);
                INSERT INTO messages_fts(rowid, content) VALUES (new.rowid, new.content);
            END;
            "#,
        )
        .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        Ok(())
    }

    pub fn checkpoint(&self) -> KinResult<()> {
        let conn = self.conn()?;
        conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        Ok(())
    }
}

// Helper conversions
pub fn dt_to_str(dt: DateTime<Utc>) -> String {
    dt.to_rfc3339()
}

pub fn str_to_dt(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

// Conversation ops
impl Database {
    pub fn create_conversation(&self, title: &str, project_id: Option<&str>) -> KinResult<Conversation> {
        let conn = self.conn()?;
        let id = new_id();
        let now = Utc::now();
        conn.execute(
            "INSERT INTO conversations (id, title, project_id, created_at, updated_at) VALUES (?1,?2,?3,?4,?5)",
            params![id, title, project_id, dt_to_str(now), dt_to_str(now)],
        )
        .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        Ok(Conversation {
            id,
            title: title.to_string(),
            project_id: project_id.map(String::from),
            created_at: now,
            updated_at: now,
        })
    }

    pub fn list_conversations(&self, limit: usize) -> KinResult<Vec<Conversation>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare("SELECT id, title, project_id, created_at, updated_at FROM conversations ORDER BY updated_at DESC LIMIT ?1")
            .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                Ok(Conversation {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    project_id: r.get(2)?,
                    created_at: str_to_dt(&r.get::<_, String>(3)?),
                    updated_at: str_to_dt(&r.get::<_, String>(4)?),
                })
            })
            .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| kin_core::KinError::Storage(e.to_string()))?);
        }
        Ok(out)
    }

    pub fn add_message(&self, conversation_id: &str, role: &str, content: &str) -> KinResult<Message> {
        let conn = self.conn()?;
        let id = new_id();
        let now = Utc::now();
        conn.execute(
            "INSERT INTO messages (id, conversation_id, role, content, created_at) VALUES (?1,?2,?3,?4,?5)",
            params![id, conversation_id, role, content, dt_to_str(now)],
        )
        .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        conn.execute(
            "UPDATE conversations SET updated_at=?1 WHERE id=?2",
            params![dt_to_str(now), conversation_id],
        )
        .ok();
        Ok(Message {
            id,
            conversation_id: conversation_id.to_string(),
            role: role.to_string(),
            content: content.to_string(),
            created_at: now,
        })
    }

    pub fn messages(&self, conversation_id: &str) -> KinResult<Vec<Message>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare("SELECT id, conversation_id, role, content, created_at FROM messages WHERE conversation_id=?1 ORDER BY created_at ASC")
            .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        let rows = stmt
            .query_map(params![conversation_id], |r| {
                Ok(Message {
                    id: r.get(0)?,
                    conversation_id: r.get(1)?,
                    role: r.get(2)?,
                    content: r.get(3)?,
                    created_at: str_to_dt(&r.get::<_, String>(4)?),
                })
            })
            .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| kin_core::KinError::Storage(e.to_string()))?);
        }
        Ok(out)
    }

    pub fn search_messages(&self, query: &str, limit: usize) -> KinResult<Vec<Message>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT m.id, m.conversation_id, m.role, m.content, m.created_at
                 FROM messages_fts f JOIN messages m ON m.rowid = f.rowid
                 WHERE messages_fts MATCH ?1 LIMIT ?2",
            )
            .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        let rows = stmt
            .query_map(params![query, limit as i64], |r| {
                Ok(Message {
                    id: r.get(0)?,
                    conversation_id: r.get(1)?,
                    role: r.get(2)?,
                    content: r.get(3)?,
                    created_at: str_to_dt(&r.get::<_, String>(4)?),
                })
            })
            .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| kin_core::KinError::Storage(e.to_string()))?);
        }
        Ok(out)
    }

    // Preferences
    pub fn set_preference(&self, key: &str, value: &str) -> KinResult<()> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO preferences (key, value) VALUES (?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        )
        .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        Ok(())
    }

    pub fn get_preference(&self, key: &str) -> KinResult<Option<String>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare("SELECT value FROM preferences WHERE key=?1")
            .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        let mut rows = stmt
            .query(params![key])
            .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        if let Some(r) = rows.next().map_err(|e| kin_core::KinError::Storage(e.to_string()))? {
            Ok(Some(r.get(0).map_err(|e| kin_core::KinError::Storage(e.to_string()))?))
        } else {
            Ok(None)
        }
    }

    // Project memory
    pub fn upsert_project(&self, pm: &ProjectMemory) -> KinResult<()> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO project_memory (project_id, root_path, name, languages, frameworks, notes, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(project_id) DO UPDATE SET
               root_path=excluded.root_path, name=excluded.name, languages=excluded.languages,
               frameworks=excluded.frameworks, notes=excluded.notes, updated_at=excluded.updated_at",
            params![
                pm.project_id,
                pm.root_path,
                pm.name,
                serde_json::to_string(&pm.languages).unwrap_or_default(),
                serde_json::to_string(&pm.frameworks).unwrap_or_default(),
                pm.notes,
                dt_to_str(pm.updated_at),
            ],
        )
        .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        Ok(())
    }

    pub fn get_project(&self, project_id: &str) -> KinResult<Option<ProjectMemory>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare("SELECT project_id, root_path, name, languages, frameworks, notes, updated_at FROM project_memory WHERE project_id=?1")
            .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        let mut rows = stmt
            .query(params![project_id])
            .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        if let Some(r) = rows.next().map_err(|e| kin_core::KinError::Storage(e.to_string()))? {
            Ok(Some(ProjectMemory {
                project_id: r.get(0).map_err(|e| kin_core::KinError::Storage(e.to_string()))?,
                root_path: r.get(1).map_err(|e| kin_core::KinError::Storage(e.to_string()))?,
                name: r.get(2).map_err(|e| kin_core::KinError::Storage(e.to_string()))?,
                languages: serde_json::from_str(&r.get::<_, String>(3).map_err(|e| kin_core::KinError::Storage(e.to_string()))?).unwrap_or_default(),
                frameworks: serde_json::from_str(&r.get::<_, String>(4).map_err(|e| kin_core::KinError::Storage(e.to_string()))?).unwrap_or_default(),
                notes: r.get(5).map_err(|e| kin_core::KinError::Storage(e.to_string()))?,
                updated_at: str_to_dt(&r.get::<_, String>(6).map_err(|e| kin_core::KinError::Storage(e.to_string()))?),
            }))
        } else {
            Ok(None)
        }
    }

    // Tasks
    pub fn upsert_task(&self, t: &TaskRecord) -> KinResult<()> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO tasks (id, goal, state, project_id, summary, error, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8)
             ON CONFLICT(id) DO UPDATE SET
               goal=excluded.goal, state=excluded.state, project_id=excluded.project_id,
               summary=excluded.summary, error=excluded.error, updated_at=excluded.updated_at",
            params![
                t.id,
                t.goal,
                t.state,
                t.project_id,
                t.summary,
                t.error,
                dt_to_str(t.created_at),
                dt_to_str(t.updated_at),
            ],
        )
        .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        Ok(())
    }

    // Audit
    pub fn audit(&self, action: &str, target: &str, outcome: &str, details: Option<&str>) -> KinResult<()> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO audit_log (id, timestamp, action, target, outcome, details) VALUES (?1,?2,?3,?4,?5,?6)",
            params![new_id(), dt_to_str(Utc::now()), action, target, outcome, details],
        )
        .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        Ok(())
    }

    // Knowledge
    pub fn add_knowledge(&self, project_id: Option<&str>, kind: &str, content: &str) -> KinResult<String> {
        let conn = self.conn()?;
        let id = new_id();
        conn.execute(
            "INSERT INTO knowledge (id, project_id, kind, content, created_at) VALUES (?1,?2,?3,?4,?5)",
            params![id, project_id, kind, content, dt_to_str(Utc::now())],
        )
        .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        Ok(id)
    }

    pub fn add_knowledge_batch(&self, kind: &str, contents: &[String]) -> KinResult<usize> {
        let conn = self.conn()?;
        let now = dt_to_str(Utc::now());
        let mut n = 0;
        for content in contents {
            conn.execute(
                "INSERT INTO knowledge (id, project_id, kind, content, created_at) VALUES (?1,NULL,?2,?3,?4)",
                params![new_id(), kind, content, now],
            )
            .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
            n += 1;
        }
        Ok(n)
    }

    pub fn knowledge_count(&self) -> KinResult<usize> {
        let conn = self.conn()?;
        let n: i64 = conn
            .query_row("SELECT COUNT(*) FROM knowledge", [], |r| r.get(0))
            .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        Ok(n as usize)
    }

    /// Full-text search over the internal knowledge base.
    pub fn search_knowledge(&self, query: &str, limit: usize) -> KinResult<Vec<KnowledgeEntry>> {
        let conn = self.conn()?;
        // Build an OR query over the terms (natural-language friendly).
        let terms: Vec<String> = query
            .split_whitespace()
            .filter(|t| !t.is_empty())
            .map(|t| format!("\"{}\"", t.replace('"', " ")))
            .collect();
        if terms.is_empty() {
            return Ok(Vec::new());
        }
        let q = terms.join(" OR ");
        let mut stmt = conn
            .prepare(
                "SELECT k.id, k.project_id, k.kind, k.content, k.created_at
                 FROM knowledge_fts f JOIN knowledge k ON k.rowid = f.rowid
                 WHERE knowledge_fts MATCH ?1
                 ORDER BY rank LIMIT ?2",
            )
            .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        let rows = stmt
            .query_map(params![q, limit as i64], |r| {
                Ok(KnowledgeEntry {
                    id: r.get(0)?,
                    project_id: r.get(1)?,
                    kind: r.get(2)?,
                    content: r.get(3)?,
                    created_at: str_to_dt(&r.get::<_, String>(4)?),
                })
            })
            .map_err(|e| kin_core::KinError::Storage(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| kin_core::KinError::Storage(e.to_string()))?);
        }
        Ok(out)
    }
}


