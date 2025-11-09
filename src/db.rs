use crate::models::MediaFile;
use rusqlite::{params, Connection, Result as SqliteResult};

/// Database operations for media files
#[derive(Debug, Clone)]
pub struct Database {
    path: String,
}

impl Database {
    /// Create a new database instance
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
        }
    }

    /// Initialize the database schema
    pub fn init(&self) -> SqliteResult<()> {
        let conn = Connection::open(&self.path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS media_files (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                path TEXT NOT NULL UNIQUE,
                file_type TEXT NOT NULL,
                size INTEGER NOT NULL,
                created TEXT,
                modified TEXT
            )",
            [],
        )?;
        Ok(())
    }

    /// Save media files to the database (replaces existing data)
    pub fn save_files(&self, files: &[MediaFile]) -> SqliteResult<()> {
        let conn = Connection::open(&self.path)?;
        
        // Use a transaction for better performance
        let tx = conn.unchecked_transaction()?;
        
        // Clear existing data
        tx.execute("DELETE FROM media_files", [])?;

        // Insert new files
        for file in files {
            tx.execute(
                "INSERT INTO media_files (path, file_type, size, created, modified) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![file.path, file.file_type, file.size, file.created, file.modified],
            )?;
        }
        
        tx.commit()?;
        Ok(())
    }

    /// Load all media files from the database
    pub fn load_files(&self) -> SqliteResult<Vec<MediaFile>> {
        let conn = Connection::open(&self.path)?;
        let mut stmt = conn.prepare(
            "SELECT path, file_type, size, created, modified FROM media_files ORDER BY path"
        )?;
        
        let rows = stmt.query_map([], |row| {
            Ok(MediaFile::new(
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })?;

        let mut files = Vec::new();
        for row in rows {
            files.push(row?);
        }
        Ok(files)
    }

    /// Get the database path
    pub fn path(&self) -> &str {
        &self.path
    }
}

