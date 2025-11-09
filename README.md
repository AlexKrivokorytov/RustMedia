# Media Manager

A modern Rust desktop application for scanning and managing media files across your computer.

## Features

- **Automatic Scanning**: Scans your entire computer for media files on startup
- **Real-time Progress**: Shows which drives and directories are being scanned
- **Database Storage**: Stores scan results in SQLite for fast loading
- **Search & Filter**: Quickly find files by name or type
- **Sorting**: Sort by name, type, size, or date (ascending/descending)
- **Modern UI**: Built with Iced 0.13.1 for a clean, responsive interface

## Project Structure

```
media_manager/
├── src/
│   ├── main.rs          # Application entry point
│   ├── lib.rs           # Library root with module exports
│   ├── models.rs        # Data structures (MediaFile, SortBy, etc.)
│   ├── db.rs            # Database operations (SQLite)
│   ├── scanner.rs       # File system scanning logic
│   └── ui.rs            # UI application logic (Iced)
├── Cargo.toml           # Dependencies and project metadata
└── README.md            # This file
```

## Architecture

The project follows a modular architecture:

- **models.rs**: Core data structures and utilities
- **db.rs**: Database abstraction layer for persistence
- **scanner.rs**: File system scanning with configurable options
- **ui.rs**: Iced-based UI application with state management
- **main.rs**: Entry point that initializes logging and runs the app

## Dependencies

- `iced = "0.13.1"` - GUI framework
- `rusqlite = "0.32"` - SQLite database
- `serde = "1.0"` - Serialization
- `tokio = "1"` - Async runtime
- `walkdir = "2.5"` - File system traversal
- `tracing = "0.1"` - Logging
- `chrono = "0.4"` - Date/time handling

## Building

```bash
cargo build --release
```

## Running

```bash
cargo run
```

## Usage

1. The application automatically starts scanning when launched
2. Progress is shown in real-time with current drive/directory
3. Use the search bar to filter files
4. Click sort buttons to change sorting criteria
5. Click the arrow button to toggle ascending/descending order
6. Click "Refresh" to rescan your computer

## Supported Media Types

- **Audio**: mp3, wav, flac, aac, ogg, m4a, wma
- **Video**: mp4, mkv, avi, mov, webm, flv, wmv, m4v
- **Images**: jpg, jpeg, png, gif, bmp, webp

## Platform Support

- **Windows**: Scans all available drives (C:, D:, etc.)
- **Linux/Unix**: Scans /home, /media, /mnt, and root directory

## License

This project is open source and available for use.

