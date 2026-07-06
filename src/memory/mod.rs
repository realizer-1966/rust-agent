use rusqlite::Connection;
use std::path::Path;

pub struct MemoryStore {
    conn: Connection,
}

impl MemoryStore {
    pub fn new(data_dir: &Path) -> anyhow::Result<Self> {
        let expanded = expand_tilde(data_dir);
        std::fs::create_dir_all(&expanded)?;
        let db_path = expanded.join("memory.db");
        let conn = Connection::open(db_path)?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS memories (
                id TEXT PRIMARY KEY,
                kind TEXT NOT NULL,
                content TEXT NOT NULL,
                confidence REAL DEFAULT 0.7,
                created_at INTEGER NOT NULL,
                last_seen INTEGER NOT NULL
            );

            CREATE VIRTUAL TABLE IF NOT EXISTS memories_fts USING fts5(
                content, content=memories, content_rowid=rowid
            );

            CREATE TRIGGER IF NOT EXISTS memories_ai AFTER INSERT ON memories BEGIN
                INSERT INTO memories_fts(rowid, content) VALUES (new.rowid, new.content);
            END;

            CREATE TABLE IF NOT EXISTS conversations (
                id TEXT PRIMARY KEY,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                timestamp INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_conversations_time ON conversations(timestamp);
            ",
        )?;

        Ok(Self { conn })
    }

    pub fn save_memory(&self, kind: &str, content: &str, confidence: f64) -> anyhow::Result<()> {
        let id = format!("mem_{}", uuid::Uuid::new_v4().simple());
        let now = chrono::Utc::now().timestamp();

        self.conn.execute(
            "INSERT INTO memories (id, kind, content, confidence, created_at, last_seen) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![id, kind, content, confidence, now, now],
        )?;

        Ok(())
    }

    pub fn retrieve_relevant(&self, query: &str, limit: usize) -> Vec<String> {
        // Tokenize: lowercase, strip punctuation, filter short tokens
        let tokens: Vec<String> = query
            .to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|t| t.len() > 2)
            .map(|t| t.to_string())
            .collect();

        if tokens.is_empty() {
            return Vec::new();
        }

        // Build FTS5 query: wrap each token in quotes to avoid operator interpretation
        let fts_query: String = tokens.iter()
            .map(|t| format!("\"{}\"", t))
            .collect::<Vec<_>>()
            .join(" OR ");

        let mut stmt = match self.conn.prepare(
            "SELECT m.content FROM memories m
             JOIN memories_fts fts ON m.rowid = fts.rowid
             WHERE memories_fts MATCH ?1
             ORDER BY rank LIMIT ?2",
        ) {
            Ok(s) => s,
            Err(e) => {
                tracing::debug!("FTS5 query failed: {}", e);
                return Vec::new();
            }
        };

        let rows = stmt.query_map(rusqlite::params![fts_query, limit as i64], |row| {
            row.get::<_, String>(0)
        });

        match rows {
            Ok(iter) => iter.filter_map(|r| r.ok()).collect(),
            Err(e) => {
                tracing::debug!("FTS5 rows failed: {}", e);
                Vec::new()
            }
        }
    }

    pub fn save_conversation(&self, role: &str, content: &str) -> anyhow::Result<()> {
        let id = format!("msg_{}", uuid::Uuid::new_v4().simple());
        let now = chrono::Utc::now().timestamp();

        self.conn.execute(
            "INSERT INTO conversations (id, role, content, timestamp) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![id, role, content, now],
        )?;

        Ok(())
    }

    pub fn recent_conversations(&self, limit: usize) -> Vec<(String, String)> {
        let mut stmt = match self.conn.prepare(
            "SELECT role, content FROM conversations ORDER BY timestamp DESC LIMIT ?1",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };

        let rows = stmt.query_map(rusqlite::params![limit as i64], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        });

        match rows {
            Ok(iter) => iter.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }
}

fn expand_tilde(path: &Path) -> std::path::PathBuf {
    let s = path.to_string_lossy();
    if s.starts_with("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(&s[2..]);
        }
    }
    path.to_path_buf()
}