use crate::errors::AppError;
use crate::scanner::cancel::CancelFlag;
use crate::scanner::discover::discover_source_files;
use crate::scanner::options::ScanOptions;
use crate::scanner::persist::replace_discovered_files;
use crate::scanner::progress::{ScanProgressEvent, ScanStage, SCAN_PROGRESS_EVENT};
use crate::scanner::summary::ScanSummary;
use rusqlite::Connection;
use std::path::Path;
use std::time::Instant;
use tauri::{AppHandle, Emitter};

pub fn run_discovery_scan(
    app: &AppHandle,
    conn: &Connection,
    repository_id: &str,
    root: &Path,
    _options: &ScanOptions,
    cancel: &CancelFlag,
) -> Result<ScanSummary, AppError> {
    let started = Instant::now();

    emit(
        app,
        repository_id,
        ScanStage::DiscoveringFiles,
        5,
        0,
        0,
        None,
        started,
    );

    if cancel.is_cancelled() {
        return Ok(ScanSummary {
            repository_id: repository_id.to_string(),
            discovered_files: 0,
            duration_ms: started.elapsed().as_millis() as u64,
            cancelled: true,
        });
    }

    let files = discover_source_files(root)?;
    let total = files.len() as u32;

    emit(
        app,
        repository_id,
        ScanStage::SavingIndex,
        90,
        total,
        total,
        None,
        started,
    );

    if cancel.is_cancelled() {
        return Ok(ScanSummary {
            repository_id: repository_id.to_string(),
            discovered_files: 0,
            duration_ms: started.elapsed().as_millis() as u64,
            cancelled: true,
        });
    }

    let tx = conn.unchecked_transaction()?;
    replace_discovered_files(&tx, repository_id, &files)?;
    tx.execute(
        "UPDATE repositories
         SET last_scanned_at = datetime('now'),
             last_scan_duration_ms = ?1
         WHERE id = ?2",
        rusqlite::params![started.elapsed().as_millis() as i64, repository_id],
    )?;
    tx.commit()?;

    emit(
        app,
        repository_id,
        ScanStage::SavingIndex,
        100,
        total,
        total,
        None,
        started,
    );

    Ok(ScanSummary {
        repository_id: repository_id.to_string(),
        discovered_files: total,
        duration_ms: started.elapsed().as_millis() as u64,
        cancelled: false,
    })
}

fn emit(
    app: &AppHandle,
    repository_id: &str,
    stage: ScanStage,
    percent: u8,
    processed_files: u32,
    total_files: u32,
    current_path: Option<String>,
    started: Instant,
) {
    let event = ScanProgressEvent {
        repository_id: repository_id.to_string(),
        stage_label: stage.label().to_string(),
        stage,
        percent,
        processed_files,
        total_files,
        current_path,
        elapsed_ms: started.elapsed().as_millis() as u64,
    };
    let _ = app.emit(SCAN_PROGRESS_EVENT, event);
}
