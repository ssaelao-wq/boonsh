//! The folder tree's "newest change below" lookup for the page; the walk itself is in boonsh-core.

use boonsh_core::tree_newest::newest_below_cached;

/// For each path, in order: the newest Date Modified of any folder below it (0 = none found, or the budget ran
/// out before anything was). `since` is local midnight (unix seconds), from the frontend.
#[tauri::command]
pub async fn tree_newest(paths: Vec<String>, since: i64) -> Result<Vec<i64>, String> {
    tauri::async_runtime::spawn_blocking(move || paths.iter().map(|p| newest_below_cached(p, since)).collect())
        .await
        .map_err(|e| e.to_string())
}
