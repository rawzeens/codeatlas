use crate::errors::AppError;
use crate::scanner::cancel::CancelFlag;
use crate::scanner::discover::discover_source_files;
use crate::scanner::options::ScanOptions;
use crate::resolution::resolve_repository_imports;
use crate::scanner::parse_index::parse_pending_files;
use crate::scanner::persist::sync_discovered_files;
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
        return Ok(cancelled_summary(repository_id, started));
    }

    let files = discover_source_files(root)?;
    let total = files.len() as u32;

    emit(
        app,
        repository_id,
        ScanStage::ReadingConfiguration,
        20,
        0,
        total,
        None,
        started,
    );

    if cancel.is_cancelled() {
        return Ok(cancelled_summary(repository_id, started));
    }

    emit(
        app,
        repository_id,
        ScanStage::ParsingSourceFiles,
        45,
        0,
        total,
        files.first().map(|file| file.relative_path.clone()),
        started,
    );

    if cancel.is_cancelled() {
        return Ok(cancelled_summary(repository_id, started));
    }

    emit(
        app,
        repository_id,
        ScanStage::SavingIndex,
        75,
        total,
        total,
        None,
        started,
    );

    let tx = conn.unchecked_transaction()?;
    let stats = sync_discovered_files(&tx, repository_id, &files)?;
    let parsed = parse_pending_files(&tx, root, &stats.pending_parse_ids)?;
    emit(
        app,
        repository_id,
        ScanStage::ResolvingDependencies,
        88,
        total,
        total,
        None,
        started,
    );
    let _ = resolve_repository_imports(&tx, repository_id)?;
    tx.execute(
        "UPDATE repositories
         SET last_scanned_at = ?1,
             last_scan_duration_ms = ?2
         WHERE id = ?3",
        rusqlite::params![
            chrono::Utc::now().to_rfc3339(),
            started.elapsed().as_millis() as i64,
            repository_id
        ],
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
        added_files: stats.added,
        updated_files: stats.updated,
        unchanged_files: stats.unchanged,
        removed_files: stats.removed,
        parsed_files: parsed,
        duration_ms: started.elapsed().as_millis() as u64,
        cancelled: false,
    })
}

fn cancelled_summary(repository_id: &str, started: Instant) -> ScanSummary {
    ScanSummary {
        repository_id: repository_id.to_string(),
        duration_ms: started.elapsed().as_millis() as u64,
        cancelled: true,
        ..Default::default()
    }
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
