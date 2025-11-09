use crate::db::Database;
use crate::models::{MediaFile, SortBy, SortOrder, format_size};
use crate::scanner::Scanner;
use iced::widget::{
    button, column, container, row, scrollable, text, text_input, Column, Space,
};
use iced::{Element, Length, Task};
use std::sync::{Arc, Mutex, mpsc};

/// Application state
#[derive(Debug, Clone)]
pub struct MediaManager {
    files: Vec<MediaFile>,
    filtered_files: Vec<MediaFile>,
    search_query: String,
    sort_by: SortBy,
    sort_order: SortOrder,
    is_scanning: bool,
    scan_progress: String,
    total_scanned: usize,
    database: Database,
    scanner: Scanner,
}

/// Application messages
#[derive(Debug, Clone)]
pub enum Message {
    SearchChanged(String),
    SortByChanged(SortBy),
    SortOrderChanged(SortOrder),
    Refresh,
    ScanComplete(Vec<MediaFile>),
    ScanProgress(String, usize),
}

impl MediaManager {
    /// Create a new MediaManager instance
    pub fn new() -> (Self, Task<Message>) {
        let db_path = "media_manager.db".to_string();
        let database = Database::new(&db_path);
        let scanner = Scanner::new();

        let mut app = MediaManager {
            files: Vec::new(),
            filtered_files: Vec::new(),
            search_query: String::new(),
            sort_by: SortBy::Name,
            sort_order: SortOrder::Ascending,
            is_scanning: true, // Start scanning immediately
            scan_progress: "Initializing scan...".to_string(),
            total_scanned: 0,
            database,
            scanner: scanner.clone(),
        };

        // Initialize database
        if let Err(e) = app.database.init() {
            eprintln!("Failed to initialize database: {}", e);
        }

        // Load existing files from database (if any)
        match app.database.load_files() {
            Ok(files) => {
                if !files.is_empty() {
                    app.files = files.clone();
                    app.filtered_files = files;
                }
            }
            Err(e) => {
                eprintln!("Failed to load files from database: {}", e);
            }
        }

        // Automatically start scanning on app startup
        let scan_task = Task::perform(
            Self::scan_media_files_async(scanner),
            |result| match result {
                Ok((files, progress, count)) => {
                    if let Some(prog) = progress {
                        Message::ScanProgress(prog, count)
                    } else {
                        Message::ScanComplete(files)
                    }
                }
                Err(e) => {
                    eprintln!("Scan error: {}", e);
                    Message::ScanProgress(format!("Error: {}", e), 0)
                }
            },
        );

        (app, scan_task)
    }

    /// Get the application title
    pub fn title(&self) -> String {
        "Media Manager".to_string()
    }

    /// Update the application state based on a message
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SearchChanged(query) => {
                self.search_query = query;
                self.apply_filters();
                Task::none()
            }
            Message::SortByChanged(sort_by) => {
                self.sort_by = sort_by;
                self.apply_filters();
                Task::none()
            }
            Message::SortOrderChanged(order) => {
                self.sort_order = order;
                self.apply_filters();
                Task::none()
            }
            Message::Refresh => {
                if !self.is_scanning {
                    self.is_scanning = true;
                    self.scan_progress = "Starting scan...".to_string();
                    self.total_scanned = 0;
                    Task::perform(
                        Self::scan_media_files_async(self.scanner.clone()),
                        |result| match result {
                            Ok((files, progress, count)) => {
                                if let Some(prog) = progress {
                                    Message::ScanProgress(prog, count)
                                } else {
                                    Message::ScanComplete(files)
                                }
                            }
                            Err(e) => {
                                eprintln!("Scan error: {}", e);
                                Message::ScanProgress(format!("Error: {}", e), 0)
                            }
                        },
                    )
                } else {
                    Task::none()
                }
            }
            Message::ScanProgress(progress, count) => {
                self.scan_progress = progress;
                self.total_scanned = count;
                // Continue polling for more progress or final result
                if self.is_scanning {
                    Task::perform(
                        Self::poll_scan_progress(),
                        |result| match result {
                            Ok((files, progress, count)) => {
                                if let Some(prog) = progress {
                                    Message::ScanProgress(prog, count)
                                } else {
                                    Message::ScanComplete(files)
                                }
                            }
                            Err(e) => {
                                eprintln!("Scan error: {}", e);
                                Message::ScanProgress(format!("Error: {}", e), 0)
                            }
                        },
                    )
                } else {
                    Task::none()
                }
            }
            Message::ScanComplete(files) => {
                self.is_scanning = false;
                self.files = files.clone();
                self.scan_progress = format!("Scan complete! Found {} files", files.len());
                self.total_scanned = files.len();

                // Save to database
                if let Err(e) = self.database.save_files(&files) {
                    eprintln!("Failed to save files to database: {}", e);
                }

                self.apply_filters();
                Task::none()
            }
        }
    }

    /// Apply filters and sorting to the file list
    fn apply_filters(&mut self) {
        let mut filtered: Vec<MediaFile> = self.files.clone();

        // Apply search filter
        if !self.search_query.is_empty() {
            let query = self.search_query.to_lowercase();
            filtered.retain(|f| {
                f.path.to_lowercase().contains(&query)
                    || f.file_type.to_lowercase().contains(&query)
            });
        }

        // Apply sorting
        filtered.sort_by(|a, b| {
            let cmp = match self.sort_by {
                SortBy::Name => a.path.cmp(&b.path),
                SortBy::Type => a.file_type.cmp(&b.file_type),
                SortBy::Size => a.size.cmp(&b.size),
                SortBy::Date => {
                    let a_date = a.modified.as_ref().or(a.created.as_ref());
                    let b_date = b.modified.as_ref().or(b.created.as_ref());
                    a_date.cmp(&b_date)
                }
            };

            match self.sort_order {
                SortOrder::Ascending => cmp,
                SortOrder::Descending => cmp.reverse(),
            }
        });

        self.filtered_files = filtered;
    }

    /// Render the application view
    pub fn view(&self) -> Element<'_, Message> {
        let title = container(text("Media Manager").size(32))
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center);

        // Search bar
        let search_input = text_input("Search files...", &self.search_query)
            .on_input(Message::SearchChanged)
            .padding(10)
            .width(Length::Fill);

        // Control buttons
        let refresh_button = button(
            text(if self.is_scanning {
                "Scanning..."
            } else {
                "Refresh"
            })
            .size(16),
        )
        .padding(10)
        .on_press(Message::Refresh)
        .width(Length::Fixed(120.0));

        let controls = row![search_input, refresh_button]
            .spacing(10)
            .width(Length::Fill);

        // Sort controls
        let sort_label = text("Sort by:").size(14);
        let name_sort = button(text("Name").size(12))
            .padding(5)
            .on_press(Message::SortByChanged(SortBy::Name));
        let type_sort = button(text("Type").size(12))
            .padding(5)
            .on_press(Message::SortByChanged(SortBy::Type));
        let size_sort = button(text("Size").size(12))
            .padding(5)
            .on_press(Message::SortByChanged(SortBy::Size));
        let date_sort = button(text("Date").size(12))
            .padding(5)
            .on_press(Message::SortByChanged(SortBy::Date));

        let order_button = button(
            text(if self.sort_order == SortOrder::Ascending {
                "↑"
            } else {
                "↓"
            })
            .size(14),
        )
        .padding(5)
        .on_press(Message::SortOrderChanged(self.sort_order.toggle()));

        let sort_controls = row![
            sort_label,
            name_sort,
            type_sort,
            size_sort,
            date_sort,
            order_button
        ]
        .spacing(5);

        // Progress indicator
        let progress_text = if self.is_scanning {
            text(format!(
                "{} ({} files scanned)",
                self.scan_progress, self.total_scanned
            ))
            .size(14)
        } else if !self.scan_progress.is_empty() {
            text(&self.scan_progress).size(14)
        } else {
            text(format!("Total files: {}", self.filtered_files.len())).size(14)
        };

        // File list
        let file_list: Element<'_, Message> = if self.filtered_files.is_empty() {
            container(
                container(
                    text(if self.is_scanning {
                        "Scanning..."
                    } else if self.files.is_empty() {
                        "No media files found. Click 'Refresh' to scan your computer."
                    } else {
                        "No files match your search."
                    })
                    .size(16),
                )
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Center),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(20)
            .into()
        } else {
            let mut file_column = Column::new().spacing(5).width(Length::Fill);

            for file in &self.filtered_files {
                let file_row = Self::create_file_row(file);
                file_column = file_column.push(file_row);
            }

            scrollable(file_column)
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        };

        let content = column![
            title,
            Space::with_height(10),
            controls,
            Space::with_height(5),
            sort_controls,
            Space::with_height(5),
            progress_text,
            Space::with_height(10),
            file_list,
        ]
        .spacing(10)
        .padding(20)
        .width(Length::Fill)
        .height(Length::Fill);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    /// Create a file row widget
    fn create_file_row(file: &MediaFile) -> Element<'_, Message> {
        let path_text = text(&file.path).size(12);
        let type_text = text(format!("Type: {}", file.file_type)).size(11);
        let size_text = text(format!("Size: {}", format_size(file.size))).size(11);
        let date_text = text(format!(
            "Modified: {}",
            file.modified
                .as_ref()
                .or(file.created.as_ref())
                .map(|s| s.as_str())
                .unwrap_or("Unknown")
        ))
        .size(11);

        let info_column = column![path_text, row![type_text, size_text, date_text].spacing(10)]
            .spacing(5)
            .width(Length::Fill);

        container(
            row![info_column]
                .spacing(10)
                .width(Length::Fill),
        )
        .padding(10)
        .width(Length::Fill)
        .into()
    }

    /// Scan media files asynchronously
    async fn scan_media_files_async(
        scanner: Scanner,
    ) -> Result<(Vec<MediaFile>, Option<String>, usize), String> {
        let roots = Scanner::get_scan_roots();
        if roots.is_empty() {
            return Err("No scan roots found".to_string());
        }

        let files_arc = Arc::new(Mutex::new(Vec::new()));
        let count_arc = Arc::new(Mutex::new(0usize));

        // Use blocking thread pool for file system operations
        let (tx, rx) = mpsc::channel();
        let (progress_tx, progress_rx) = mpsc::channel();

        // Store scan state globally so we can poll it later
        {
            let mut state = SCAN_STATE.lock().unwrap();
            *state = Some(ScanState {
                progress_tx: progress_tx.clone(),
                result_tx: tx.clone(),
                count_arc: count_arc.clone(),
                files_arc: files_arc.clone(),
            });
        }

        // Clone count_arc for use in the polling loop
        let count_arc_for_polling = count_arc.clone();

        // Spawn scanning in a separate thread since WalkDir is blocking
        std::thread::spawn(move || {
            let mut handles = Vec::new();

            // Scan each root in parallel using threads
            for root in roots {
                let files_clone = files_arc.clone();
                let count_clone = count_arc.clone();
                let progress_tx_clone = progress_tx.clone();
                let scanner_clone = scanner.clone();
                let root_str = root.to_string_lossy().to_string();

                // Send progress update for starting this root
                let _ = progress_tx_clone.send(format!("Scanning: {}", root_str));

                let handle = std::thread::spawn(move || {
                    scanner_clone.scan_directory(root, files_clone, count_clone, progress_tx_clone);
                });
                handles.push(handle);
            }

            // Wait for all threads to complete
            for handle in handles {
                let _ = handle.join();
            }

            let files = files_arc.lock().unwrap().clone();
            let final_count = files.len();

            // Send final result
            let _ = tx.send(Ok((files, None, final_count)));
        });

        // Monitor progress updates and wait for result
        let mut last_progress = String::new();
        let mut last_count = 0usize;

        loop {
            // Check for progress updates (non-blocking)
            if let Ok(progress) = progress_rx.try_recv() {
                last_progress = progress;
                last_count = *count_arc_for_polling.lock().unwrap();
                // Return progress update - the UI will handle this and continue polling
                return Ok((vec![], Some(last_progress.clone()), last_count));
            }

            // Check for final result
            match rx.try_recv() {
                Ok(result) => {
                    // If we have progress info, include it in the final result
                    if !last_progress.is_empty() {
                        return Ok((result?.0, Some(last_progress), last_count));
                    }
                    return result;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    // If we have progress to report, return it so UI can update
                    if !last_progress.is_empty() && last_count > 0 {
                        let current_count = *count_arc_for_polling.lock().unwrap();
                        if current_count != last_count {
                            last_count = current_count;
                            return Ok((vec![], Some(last_progress.clone()), last_count));
                        }
                    }
                    // Yield to allow other tasks to run
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                Err(e) => return Err(format!("Channel error: {}", e)),
            }
        }
    }

    /// Poll for scan progress updates
    async fn poll_scan_progress() -> Result<(Vec<MediaFile>, Option<String>, usize), String> {
        // Poll the existing scan state without starting a new scan
        let state = SCAN_STATE.lock().unwrap();
        if let Some(ref scan_state) = *state {
            // Get current count and files
            let count = *scan_state.count_arc.lock().unwrap();
            let files = scan_state.files_arc.lock().unwrap().clone();

            // Check if scan is complete (files are populated and count matches)
            if count > 0 && files.len() == count {
                return Ok((files, None, count));
            }

            // Return current progress
            return Ok((
                files,
                Some(format!("Scanning... {} files found", count)),
                count,
            ));
        }

        // No scan state, return error
        Err("No scan in progress".to_string())
    }
}

// Global scan state to share channels between scan and poll functions
static SCAN_STATE: Mutex<Option<ScanState>> = Mutex::new(None);

struct ScanState {
    #[allow(dead_code)]
    progress_tx: mpsc::Sender<String>,
    #[allow(dead_code)]
    result_tx: mpsc::Sender<Result<(Vec<MediaFile>, Option<String>, usize), String>>,
    count_arc: Arc<Mutex<usize>>,
    files_arc: Arc<Mutex<Vec<MediaFile>>>,
}

