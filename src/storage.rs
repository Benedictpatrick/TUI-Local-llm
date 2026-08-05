use anyhow::Result;
use rusqlite::{params, Connection};

use crate::ollama::{ChatMessage, Role};

pub struct Storage {
    conn: Connection,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct SessionSummary {
    pub id: i64,
    pub title: String,
    pub model: String,
    pub updated_at: String,
}

impl Storage {
    pub fn open_default() -> Result<Self> {
        let dir = dirs::home_dir()
            .unwrap_or_else(|| std::path::PathBuf::from("."))
            .join(".ollie");
        std::fs::create_dir_all(&dir)?;
        Self::open(dir.join("history.db"))
    }

    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS sessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                model TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            CREATE TABLE IF NOT EXISTS messages (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id INTEGER NOT NULL REFERENCES sessions(id),
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            "#,
        )?;
        Ok(Self { conn })
    }

    pub fn create_session(&self, title: &str, model: &str) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO sessions (title, model) VALUES (?1, ?2)",
            params![title, model],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn append_message(&self, session_id: i64, msg: &ChatMessage) -> Result<()> {
        self.conn.execute(
            "INSERT INTO messages (session_id, role, content) VALUES (?1, ?2, ?3)",
            params![session_id, msg.role.as_str(), msg.content],
        )?;
        self.conn.execute(
            "UPDATE sessions SET updated_at = datetime('now') WHERE id = ?1",
            params![session_id],
        )?;
        Ok(())
    }

    pub fn list_sessions(&self) -> Result<Vec<SessionSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, model, updated_at FROM sessions ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(SessionSummary {
                id: row.get(0)?,
                title: row.get(1)?,
                model: row.get(2)?,
                updated_at: row.get(3)?,
            })
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn delete_session(&self, session_id: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM messages WHERE session_id = ?1",
            params![session_id],
        )?;
        self.conn
            .execute("DELETE FROM sessions WHERE id = ?1", params![session_id])?;
        Ok(())
    }

    pub fn rename_session(&self, session_id: i64, title: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE sessions SET title = ?1 WHERE id = ?2",
            params![title, session_id],
        )?;
        Ok(())
    }

    pub fn update_session_model(&self, session_id: i64, model: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE sessions SET model = ?1 WHERE id = ?2",
            params![model, session_id],
        )?;
        Ok(())
    }

    pub fn load_messages(&self, session_id: i64) -> Result<Vec<ChatMessage>> {
        let mut stmt = self
            .conn
            .prepare("SELECT role, content FROM messages WHERE session_id = ?1 ORDER BY id ASC")?;
        let rows = stmt.query_map(params![session_id], |row| {
            let role: String = row.get(0)?;
            let content: String = row.get(1)?;
            Ok(ChatMessage {
                role: Role::from_db_str(&role),
                content,
            })
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_session_and_messages() {
        let storage = Storage::open(":memory:").unwrap();
        let session_id = storage.create_session("Test chat", "llama3.2").unwrap();

        storage
            .append_message(
                session_id,
                &ChatMessage {
                    role: Role::User,
                    content: "hello".into(),
                },
            )
            .unwrap();
        storage
            .append_message(
                session_id,
                &ChatMessage {
                    role: Role::Assistant,
                    content: "hi there".into(),
                },
            )
            .unwrap();

        let sessions = storage.list_sessions().unwrap();
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].title, "Test chat");

        let messages = storage.load_messages(session_id).unwrap();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].role, Role::User);
        assert_eq!(messages[0].content, "hello");
        assert_eq!(messages[1].role, Role::Assistant);
        assert_eq!(messages[1].content, "hi there");
    }

    #[test]
    fn renames_and_deletes_session() {
        let storage = Storage::open(":memory:").unwrap();
        let session_id = storage.create_session("Old title", "llama3.2").unwrap();
        storage
            .append_message(
                session_id,
                &ChatMessage {
                    role: Role::User,
                    content: "hi".into(),
                },
            )
            .unwrap();

        storage.rename_session(session_id, "New title").unwrap();
        let sessions = storage.list_sessions().unwrap();
        assert_eq!(sessions[0].title, "New title");

        storage.delete_session(session_id).unwrap();
        assert!(storage.list_sessions().unwrap().is_empty());
        assert!(storage.load_messages(session_id).unwrap().is_empty());
    }
}
