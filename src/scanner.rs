use crate::models::MediaFile;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;
use walkdir::WalkDir;

/// Media file extensions
pub const AUDIO_EXTENSIONS: &[&str] = &["mp3", "wav", "flac", "aac", "ogg", "m4a", "wma"];
pub const VIDEO_EXTENSIONS: &[&str] = &["mp4", "mkv", "avi", "mov", "webm", "flv", "wmv", "m4v"];
pub const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "gif", "bmp", "webp"];

/// Scanner configuration
#[derive(Debug, Clone)]
pub struct ScannerConfig {
    /// Maximum depth to scan (None = unlimited)
    pub max_depth: Option<usize>,
    /// Whether to follow symlinks
    pub follow_links: bool,
    /// Progress update interval in milliseconds
    pub progress_interval_ms: u64,
}

impl Default for ScannerConfig {
    fn default() -> Self {
        Self {
            max_depth: None,
            follow_links: false,
            progress_interval_ms: 500,
        }
    }
}

/// Scanner for finding media files
#[derive(Debug, Clone)]
pub struct Scanner {
    config: ScannerConfig,
}

impl Scanner {
    /// Create a new scanner with default configuration
    pub fn new() -> Self {
        Self {
            config: ScannerConfig::default(),
        }
    }

    /// Create a new scanner with custom configuration
    pub fn with_config(config: ScannerConfig) -> Self {
        Self { config }
    }

    /// Get scan roots based on the operating system
    pub fn get_scan_roots() -> Vec<PathBuf> {
        #[cfg(windows)]
        {
            use std::fs;
            let mut roots = Vec::new();
            // Scan all available drives (C:, D:, etc.)
            for drive_letter in b'A'..=b'Z' {
                let drive = format!("{}:\\", drive_letter as char);
                let path = PathBuf::from(&drive);
                if path.exists() {
                    if let Ok(metadata) = fs::metadata(&path) {
                        if metadata.is_dir() {
                            roots.push(path);
                        }
                    }
                }
            }
            roots
        }

        #[cfg(unix)]
        {
            let mut roots = Vec::new();
            // On Linux/Unix, scan common media locations
            for path_str in &["/home", "/media", "/mnt"] {
                let path = PathBuf::from(path_str);
                if path.exists() {
                    roots.push(path);
                }
            }
            // Also scan root if accessible
            let root = PathBuf::from("/");
            if root.exists() {
                roots.push(root);
            }
            roots
        }
    }

    /// Check if a file is a media file based on its extension
    pub fn is_media_file(path: &Path) -> bool {
        if let Some(ext) = path.extension() {
            if let Some(ext_str) = ext.to_str() {
                let ext_lower = ext_str.to_lowercase();
                return AUDIO_EXTENSIONS.contains(&ext_lower.as_str())
                    || VIDEO_EXTENSIONS.contains(&ext_lower.as_str())
                    || IMAGE_EXTENSIONS.contains(&ext_lower.as_str());
            }
        }
        false
    }

    /// Get the file type category based on extension
    pub fn get_file_type(path: &Path) -> String {
        if let Some(ext) = path.extension() {
            if let Some(ext_str) = ext.to_str() {
                let ext_lower = ext_str.to_lowercase();
                if AUDIO_EXTENSIONS.contains(&ext_lower.as_str()) {
                    return "Audio".to_string();
                }
                if VIDEO_EXTENSIONS.contains(&ext_lower.as_str()) {
                    return "Video".to_string();
                }
                if IMAGE_EXTENSIONS.contains(&ext_lower.as_str()) {
                    return "Image".to_string();
                }
            }
        }
        "Unknown".to_string()
    }

    /// Scan a directory for media files
    pub fn scan_directory(
        &self,
        root: PathBuf,
        files: Arc<Mutex<Vec<MediaFile>>>,
        count: Arc<Mutex<usize>>,
        progress_tx: std::sync::mpsc::Sender<String>,
    ) {
        let mut walker = WalkDir::new(&root);
        
        if let Some(max_depth) = self.config.max_depth {
            walker = walker.max_depth(max_depth);
        }
        
        if self.config.follow_links {
            walker = walker.follow_links(true);
        }

        let walker = walker.into_iter();
        let mut last_progress_update = std::time::Instant::now();
        let root_str = root.to_string_lossy().to_string();

        for entry in walker {
            match entry {
                Ok(entry) => {
                    let path = entry.path();
                    
                    if path.is_file() && Self::is_media_file(path) {
                        if let Ok(metadata) = std::fs::metadata(path) {
                            let size = metadata.len();
                            
                            // Get file timestamps
                            let created = metadata
                                .created()
                                .ok()
                                .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                                .and_then(|d| {
                                    chrono::DateTime::<chrono::Utc>::from_timestamp(
                                        d.as_secs() as i64,
                                        0,
                                    )
                                    .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                                });
                            
                            let modified = metadata
                                .modified()
                                .ok()
                                .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                                .and_then(|d| {
                                    chrono::DateTime::<chrono::Utc>::from_timestamp(
                                        d.as_secs() as i64,
                                        0,
                                    )
                                    .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                                });

                            let media_file = MediaFile::new(
                                path.to_string_lossy().to_string(),
                                Self::get_file_type(path),
                                size,
                                created,
                                modified,
                            );

                            files.lock().unwrap().push(media_file);
                            let new_count = {
                                let mut c = count.lock().unwrap();
                                *c += 1;
                                *c
                            };
                            
                            // Send progress update periodically
                            if new_count % 100 == 0
                                || last_progress_update.elapsed().as_millis()
                                    > self.config.progress_interval_ms as u128
                            {
                                let current_path = if entry.depth() <= 2 {
                                    path.to_string_lossy().to_string()
                                } else {
                                    String::new()
                                };
                                
                                let progress_msg = if current_path.is_empty() {
                                    format!("Scanning {}: {} files found", root_str, new_count)
                                } else {
                                    format!(
                                        "Scanning {}: {} files found\nCurrent: {}",
                                        root_str, new_count, current_path
                                    )
                                };
                                
                                let _ = progress_tx.send(progress_msg);
                                last_progress_update = std::time::Instant::now();
                            }
                        }
                    }
                }
                Err(_) => {
                    // Skip permission errors and other issues
                    continue;
                }
            }
        }
    }
}

impl Default for Scanner {
    fn default() -> Self {
        Self::new()
    }
}

