//! Filesystem discovery and incremental scanning.

pub mod binary;
pub mod cancel;
pub mod discover;
#[cfg(test)]
mod discover_fixture_tests;
pub mod exclusions;
pub mod hash;
pub mod language;
pub mod options;
pub mod parse_index;
pub mod path_safety;
pub mod persist;
pub mod progress;
pub mod runner;
pub mod stage_order;
pub mod summary;

pub use binary::contains_nul_byte;
pub use cancel::CancelFlag;
pub use discover::{discover_source_files, DiscoveredFile};
pub use exclusions::{is_excluded_dir_name, DEFAULT_EXCLUDED_DIRS, DEFAULT_MAX_FILE_BYTES};
pub use hash::{count_lines, hash_file_contents};
pub use language::{detect_language, SourceLanguage};
pub use options::ScanOptions;
pub use parse_index::parse_pending_files;
pub use path_safety::ensure_inside_root;
pub use persist::{sync_discovered_files, FileSyncStats};
pub use progress::{ScanProgressEvent, ScanStage, SCAN_PROGRESS_EVENT};
pub use runner::run_discovery_scan;
pub use stage_order::stage_order;
pub use summary::ScanSummary;
