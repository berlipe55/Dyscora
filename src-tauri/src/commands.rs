use crate::state::AppState;
use crate::views::{NodeView, ScanFinished, ScanOverview};
use dyscora_core::drives::{list_drives as core_list_drives, DriveInfo};
use dyscora_core::{
    find_duplicates as compute_duplicates, history::HistoryEntry, report::ReportFormat, scan,
    write_report, DuplicateReport, Node, ScanHistory, ScanOptions, ScanSnapshot,
};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tauri::{AppHandle, Emitter, Manager, State};

type CommandResult<T> = Result<T, String>;

const HISTORY_LIMIT: usize = 50;
const MAX_SEARCH_RESULTS: usize = 500;
const MAX_CHILDREN: usize = 2000;

fn poisoned<T>(_: PoisonError<T>) -> String {
    "Dyscora internal state is unavailable, please restart the application.".to_string()
}

fn lock<T>(mutex: &Mutex<T>) -> CommandResult<MutexGuard<'_, T>> {
    mutex.lock().map_err(poisoned)
}

fn current_snapshot(state: &AppState) -> CommandResult<Arc<ScanSnapshot>> {
    lock(&state.snapshot)?
        .clone()
        .ok_or_else(|| "No scan results are available yet. Run a scan first.".to_string())
}

fn history_store(app: &AppHandle) -> CommandResult<ScanHistory> {
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|err| format!("Cannot locate the application data folder: {err}"))?;
    Ok(ScanHistory::new(directory.join("history.json"), HISTORY_LIMIT))
}

fn history_entry(snapshot: &ScanSnapshot) -> HistoryEntry {
    let started = snapshot.started_unix;
    HistoryEntry {
        id: format!("{}-{}", started, snapshot.total_bytes),
        root: snapshot.root.clone(),
        started_unix: started,
        duration_ms: snapshot.duration_ms,
        total_bytes: snapshot.total_bytes,
        file_count: snapshot.file_count,
        dir_count: snapshot.dir_count,
        error_count: snapshot.errors.len() as u64,
        cancelled: snapshot.cancelled,
    }
}

#[tauri::command]
pub fn list_drives() -> Vec<DriveInfo> {
    core_list_drives()
}

#[tauri::command]
pub fn start_scan(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
    follow_symlinks: bool,
    max_depth: Option<u32>,
) -> CommandResult<()> {
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut slot = lock(&state.scan_cancel)?;
        if slot.is_some() {
            return Err("A scan is already running.".to_string());
        }
        *slot = Some(cancel.clone());
    }

    let root = PathBuf::from(path);
    let options = ScanOptions {
        follow_symlinks,
        max_depth,
        ..ScanOptions::default()
    };

    let worker_app = app.clone();
    std::thread::spawn(move || {
        let progress_app = worker_app.clone();
        let result = scan(&root, &options, &cancel, &mut |progress| {
            let _ = progress_app.emit("scan-progress", progress);
        });

        let state = worker_app.state::<AppState>();
        if let Ok(mut slot) = state.scan_cancel.lock() {
            *slot = None;
        }

        match result {
            Ok(snapshot) => {
                let overview = ScanOverview::from_snapshot(&snapshot);
                let entry = history_entry(&snapshot);
                if let Ok(mut duplicates) = state.duplicates.lock() {
                    *duplicates = None;
                }
                if let Ok(mut slot) = state.snapshot.lock() {
                    *slot = Some(Arc::new(snapshot));
                }
                let history_error = history_store(&worker_app)
                    .and_then(|history| {
                        history
                            .record(entry)
                            .map(|_| ())
                            .map_err(|err| format!("Scan history could not be saved: {err}"))
                    })
                    .err();
                let _ = worker_app.emit(
                    "scan-finished",
                    ScanFinished {
                        overview,
                        history_error,
                    },
                );
            }
            Err(err) => {
                let _ = worker_app.emit("scan-failed", err.to_string());
            }
        }
    });

    Ok(())
}

#[tauri::command]
pub fn cancel_scan(state: State<'_, AppState>) -> CommandResult<bool> {
    let slot = lock(&state.scan_cancel)?;
    match slot.as_ref() {
        Some(flag) => {
            flag.store(true, Ordering::Relaxed);
            Ok(true)
        }
        None => Ok(false),
    }
}

#[tauri::command]
pub fn get_overview(state: State<'_, AppState>) -> CommandResult<Option<ScanOverview>> {
    Ok(lock(&state.snapshot)?
        .as_ref()
        .map(|snapshot| ScanOverview::from_snapshot(snapshot)))
}

#[tauri::command]
pub fn get_children(
    state: State<'_, AppState>,
    node_id: u32,
    limit: Option<usize>,
) -> CommandResult<Vec<NodeView>> {
    let snapshot = current_snapshot(&state)?;
    let node = snapshot
        .node(node_id)
        .ok_or_else(|| format!("Folder {node_id} does not exist in the current scan."))?;
    if !node.is_dir {
        return Ok(Vec::new());
    }
    let limit = limit.unwrap_or(MAX_CHILDREN).min(MAX_CHILDREN);
    Ok(snapshot
        .children_of(node_id)
        .into_iter()
        .take(limit)
        .map(|child| NodeView::from_node(&snapshot, child))
        .collect())
}

#[tauri::command]
pub fn get_breadcrumbs(state: State<'_, AppState>, node_id: u32) -> CommandResult<Vec<NodeView>> {
    let snapshot = current_snapshot(&state)?;
    let mut trail = Vec::new();
    let mut cursor = Some(node_id);
    while let Some(id) = cursor {
        let node = snapshot
            .node(id)
            .ok_or_else(|| format!("Folder {id} does not exist in the current scan."))?;
        trail.push(NodeView::from_node(&snapshot, node));
        cursor = node.parent;
    }
    trail.reverse();
    Ok(trail)
}

#[tauri::command]
pub fn search_nodes(
    state: State<'_, AppState>,
    query: String,
    limit: Option<usize>,
) -> CommandResult<Vec<NodeView>> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Ok(Vec::new());
    }
    let snapshot = current_snapshot(&state)?;
    let mut matches: Vec<&Node> = snapshot
        .nodes
        .iter()
        .filter(|node| node.name.to_lowercase().contains(&needle))
        .collect();
    matches.sort_by_key(|node| std::cmp::Reverse(node.size));
    let limit = limit.unwrap_or(MAX_SEARCH_RESULTS).min(MAX_SEARCH_RESULTS);
    Ok(matches
        .into_iter()
        .take(limit)
        .map(|node| NodeView::from_node(&snapshot, node))
        .collect())
}

#[tauri::command]
pub async fn find_duplicates(
    state: State<'_, AppState>,
    min_size: u64,
) -> CommandResult<DuplicateReport> {
    let snapshot = current_snapshot(&state)?;
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut slot = lock(&state.duplicate_cancel)?;
        if slot.is_some() {
            return Err("A duplicate search is already running.".to_string());
        }
        *slot = Some(cancel.clone());
    }

    let worker_cancel = cancel.clone();
    let outcome = tauri::async_runtime::spawn_blocking(move || {
        compute_duplicates(&snapshot, min_size, &worker_cancel)
    })
    .await
    .map_err(|err| format!("Duplicate search stopped unexpectedly: {err}"));

    *lock(&state.duplicate_cancel)? = None;
    let report = outcome?;
    *lock(&state.duplicates)? = Some(Arc::new(report.clone()));
    Ok(report)
}

#[tauri::command]
pub fn cancel_duplicates(state: State<'_, AppState>) -> CommandResult<bool> {
    let slot = lock(&state.duplicate_cancel)?;
    match slot.as_ref() {
        Some(flag) => {
            flag.store(true, Ordering::Relaxed);
            Ok(true)
        }
        None => Ok(false),
    }
}

#[tauri::command]
pub fn export_report(
    state: State<'_, AppState>,
    format: String,
    destination: String,
    include_duplicates: bool,
) -> CommandResult<String> {
    let format = ReportFormat::from_str(&format).map_err(|err| err.to_string())?;
    let snapshot = current_snapshot(&state)?;
    let duplicates: Option<Arc<DuplicateReport>> = if include_duplicates {
        lock(&state.duplicates)?.clone()
    } else {
        None
    };
    let destination = Path::new(&destination);
    write_report(&snapshot, duplicates.as_deref(), format, destination)
        .map_err(|err| format!("The report could not be written: {err}"))?;
    Ok(destination.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn history_list(app: AppHandle) -> CommandResult<Vec<HistoryEntry>> {
    history_store(&app)?
        .load()
        .map_err(|err| format!("Scan history could not be read: {err}"))
}

#[tauri::command]
pub fn history_clear(app: AppHandle) -> CommandResult<()> {
    history_store(&app)?
        .clear()
        .map_err(|err| format!("Scan history could not be cleared: {err}"))
}
