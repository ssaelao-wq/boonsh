//! Paste as Tauri commands. The engine (clashes, copy / move / merge, queue, pause, cancel) is `boonsh_core::paste`.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter};

pub use boonsh_core::paste::*;

/// Run a paste job off the main thread, with progress events and the flags under `job`. `queued`: wait for the
/// copies started before it (see the engine's notes).
pub(crate) async fn run_job<F>(app: AppHandle, job: u64, queued: bool, work: F) -> Result<PasteResult, String>
where
    F: FnOnce(&mut Ctx) -> PasteResult + Send + 'static,
{
    let flags = register_job(job);
    let out = tauri::async_runtime::spawn_blocking(move || {
        let emit = move |p: Progress| {
            let _ = app.emit("paste-progress", p);
        };
        run_blocking(job, &flags, queued, &emit, work)
    })
    .await;
    unregister_job(job);
    out.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn paste_check(paths: Vec<String>, dest_dir: String) -> Result<Vec<Clash>, String> {
    if crate::lan_share::is_lan_path(&dest_dir) {
        return Ok(Vec::new());
    }
    let paths: Vec<String> = paths
        .into_iter()
        .map(|p| {
            if let Some(resolved) = crate::lan_share::resolve_lan_path_to_local(&p) {
                resolved.to_string_lossy().to_string()
            } else {
                p
            }
        })
        .collect();

    if crate::gdrive::is_gdrive_path(&dest_dir) || paths.iter().any(|p| crate::gdrive::is_gdrive_path(p)) {
        return crate::gdrive_transfer::gdrive_paste_check(paths, dest_dir).await;
    }
    tauri::async_runtime::spawn_blocking(move || {
        let paths: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
        clashes(&paths, Path::new(&dest_dir))
    })
    .await
    .map_err(|e| e.to_string())
}

/// Paste (copy, or move for `mode` "cut") into `dest_dir`; `choices` answer the clashes of `paste_check`
#[tauri::command]
pub async fn paste_items(
    app: AppHandle,
    paths: Vec<String>,
    dest_dir: String,
    mode: String,
    choices: HashMap<String, Choice>,
    job: u64,
) -> Result<PasteResult, String> {
    if crate::lan_share::is_lan_path(&dest_dir) {
        let is_move = mode == "cut";
        let added = crate::lan_share::lan_share_files(app, paths, Some(is_move)).await?;
        return Ok(PasteResult {
            pasted: added.iter().map(|(_, to)| to.clone()).collect(),
            moved: if is_move { added } else { Vec::new() },
            ..Default::default()
        });
    }
    let paths: Vec<String> = paths
        .into_iter()
        .map(|p| {
            if let Some(resolved) = crate::lan_share::resolve_lan_path_to_local(&p) {
                resolved.to_string_lossy().to_string()
            } else {
                p
            }
        })
        .collect();

    if crate::gdrive::is_gdrive_path(&dest_dir) || paths.iter().any(|p| crate::gdrive::is_gdrive_path(p)) {
        return crate::gdrive_transfer::gdrive_paste_items(app, paths, dest_dir, mode, choices, job).await;
    }
    let items: Vec<Item> = paths.into_iter().map(|p| Item { src: PathBuf::from(p), parts: None }).collect();
    let only_renames = mode == "cut" && items.iter().all(|i| same_volume(&i.src, Path::new(&dest_dir)));
    run_job(app, job, !only_renames, move |ctx| paste_blocking(items, Path::new(&dest_dir), mode == "cut", &choices, ctx)).await
}

#[tauri::command]
pub fn paste_cancel(job: u64) {
    if let Some(flags) = jobs().lock().unwrap().get(&job) {
        flags.cancel.store(true, Ordering::SeqCst);
    }
}

/// Hold (`paused` true) or go on with a running job
#[tauri::command]
pub fn paste_pause(job: u64, paused: bool) {
    if let Some(flags) = jobs().lock().unwrap().get(&job) {
        flags.pause.store(paused, Ordering::SeqCst);
    }
}

/// Let a queued job run now, beside the one that is running
#[tauri::command]
pub fn paste_start_now(job: u64) {
    if let Some(flags) = jobs().lock().unwrap().get(&job) {
        flags.start_now.store(true, Ordering::SeqCst);
    }
}
