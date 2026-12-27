//! Folder sizes for the page: the commands and the `folder-size` / `sizes-stale` events. The walk, the cache and
//! the size watcher are in boonsh-core.

use boonsh_core::folder_size as core;
use serde::Serialize;
use tauri::{AppHandle, Emitter};

#[derive(Serialize, Clone)]
struct SizeEvent {
    path: String,
    size: u64,
    files: u64,
    folders: u64,
}

#[derive(Serialize, Clone)]
struct StaleEvent {
    path: String,
}

/// Measure these folders in order, reporting each as a `folder-size` event. Stops when a newer call starts.
#[tauri::command]
pub async fn folder_sizes(app: AppHandle, paths: Vec<String>) -> Result<(), String> {
    let gen = core::begin();
    tauri::async_runtime::spawn_blocking(move || {
        core::run(gen, paths, &|path, t| {
            let _ = app.emit("folder-size", SizeEvent { path, size: t.size, files: t.files, folders: t.folders });
        })
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn folder_sizes_stop() {
    core::stop();
}

#[tauri::command]
pub fn folder_sizes_forget(path: String, levels: u32) {
    core::forget(&path, levels);
}

/// Watch everything below `path` for size changes (None: stop watching).
#[tauri::command]
pub fn watch_folder_sizes(app: AppHandle, path: Option<String>) {
    core::watch(path, move |root| {
        let _ = app.emit("sizes-stale", StaleEvent { path: root.to_string() });
    });
}
