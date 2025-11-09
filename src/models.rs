use serde::{Deserialize, Serialize};

/// Represents a media file found during scanning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaFile {
    pub path: String,
    pub file_type: String,
    pub size: u64,
    pub created: Option<String>,
    pub modified: Option<String>,
}

impl MediaFile {
    /// Create a new MediaFile instance
    pub fn new(
        path: String,
        file_type: String,
        size: u64,
        created: Option<String>,
        modified: Option<String>,
    ) -> Self {
        Self {
            path,
            file_type,
            size,
            created,
            modified,
        }
    }
}

/// Sort criteria for media files
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortBy {
    Name,
    Type,
    Size,
    Date,
}

/// Sort order direction
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    Ascending,
    Descending,
}

impl SortOrder {
    /// Toggle between ascending and descending
    pub fn toggle(self) -> Self {
        match self {
            SortOrder::Ascending => SortOrder::Descending,
            SortOrder::Descending => SortOrder::Ascending,
        }
    }
}

/// Format file size in human-readable format
pub fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    format!("{:.2} {}", size, UNITS[unit_index])
}

