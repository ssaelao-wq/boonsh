// Auto refresh: the `watch_directory` command; the watcher itself is in boonsh-core (dir_watch.rs). Every burst
// of changes in the watched folder becomes one `dir-changed` event for the page.

use tauri::{AppHandle, Emitter};

#[derive(Clone, serde::Serialize)]
struct DirChangedPayload {
    path: String,
}

/// Watch `path` in `slot` (default 0) from now on (that slot's previous watch ends). None just stops watching.
/// Google Drive and Mobile Drop paths are not folders on disk, so they are not watched.
#[tauri::command]
pub fn watch_directory(app: AppHandle, path: Option<String>, slot: Option<usize>) {
    let path = path.filter(|p| !crate::gdrive::is_gdrive_path(p) && !crate::lan_share::is_lan_path(p));
    boonsh_core::dir_watch::watch(path, slot, move |p| {
        let _ = app.emit("dir-changed", DirChangedPayload { path: p.to_string() });
    });
}
