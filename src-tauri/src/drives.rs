//! The PC's drives for the page (the Folder Tree's drive rows and the This PC view); the logic is in boonsh-core.

pub use boonsh_core::drives::DriveInfo;

/// Every drive letter in use, A to Z. Runs in the background: a disconnected network drive can take a while.
#[tauri::command]
pub async fn get_drives() -> Result<Vec<DriveInfo>, String> {
    tauri::async_runtime::spawn_blocking(boonsh_core::drives::read_drives).await.map_err(|e| e.to_string())
}
