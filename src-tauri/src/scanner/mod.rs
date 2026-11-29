//! Filesystem discovery and incremental scanning.

pub mod discover;
pub mod exclusions;
pub mod hash;
pub mod language;
pub mod persist;
pub mod progress;

pub use discover::{discover_source_files, DiscoveredFile};
pub use exclusions::{is_excluded_dir_name, DEFAULT_EXCLUDED_DIRS, DEFAULT_MAX_FILE_BYTES};
pub use hash::{count_lines, hash_file_contents};
pub use language::{detect_language, SourceLanguage};
pub use progress::{ScanProgressEvent, ScanStage, SCAN_PROGRESS_EVENT};
pub use persist::replace_discovered_files;
