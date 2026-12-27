//! Folder listing: the items of a folder with their sizes and dates, the default sort and the text formats
//! (shared by the page's `list_directory` command and the native app).

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::localtime;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FileItem {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub size_formatted: String,
    pub modified: String,
    pub modified_timestamp: u64,
    pub created: String,
    pub created_timestamp: u64,
    pub ext: String,
    pub is_hidden: bool,
    /// A `.basket` file: how many links it holds (see basket.rs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub links: Option<u32>,
    /// Inside a basket view: "gone" (nothing at the linked path) or "new" (in a linked folder, not linked yet).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Google Drive only: the short-lived thumbnail URL Drive generated for this file's content
    /// (images, video, PDF, Google Docs/Sheets/Slides, Word, Excel, ...), if it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_link: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct QuickAccessItem {
    pub label: String,
    pub path: String,
    pub icon_type: String, // "desktop", "downloads", "documents", "home", "drive"
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FileListResult {
    pub current_path: String,
    pub parent_path: Option<String>,
    pub items: Vec<FileItem>,
    pub total_files: usize,
    pub total_folders: usize,
    pub total_size: u64,
}

/// Startup folder: a directory passed as the first CLI argument (used by the
/// admin/normal relaunch to keep the current folder), else ~/Downloads, else the process cwd.
pub fn default_start_dir() -> String {
    if let Some(arg) = std::env::args().nth(1) {
        let p = PathBuf::from(arg.trim_matches('"'));
        if p.is_dir() {
            return p.to_string_lossy().to_string();
        }
    }
    if let Ok(user_profile) = std::env::var("USERPROFILE") {
        let downloads = PathBuf::from(user_profile).join("Downloads");
        if downloads.is_dir() {
            return downloads.to_string_lossy().to_string();
        }
    }
    std::env::current_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "C:\\".to_string())
}

/// Whether the folder tree would list anything under `path`: a sub-folder or a basket (the same entries the
/// tree takes from `list_directory`). Stops at the first one; a folder that cannot be read has none.
pub fn has_tree_children(path: &str) -> bool {
    let Ok(entries) = fs::read_dir(path) else { return false };
    entries.flatten().any(|e| {
        e.metadata().map(|m| m.is_dir()).unwrap_or(false)
            || e.file_name().to_string_lossy().to_lowercase().ends_with(".basket")
    })
}

/// `link_count(path, extension)` gives the link count of a `.basket` file (None for anything else); it is a callback
/// until baskets move into this crate.
pub fn read_local_directory(raw_path: &str, link_count: &dyn Fn(&Path, &str) -> Option<u32>) -> Result<FileListResult, String> {
    let path = PathBuf::from(raw_path);
    if !path.exists() {
        return Err(format!("Directory does not exist: {}", raw_path));
    }
    if !path.is_dir() {
        return Err(format!("Path is not a directory: {}", raw_path));
    }

    let canonical_path = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
    let clean_current = canonical_path
        .to_string_lossy()
        .to_string()
        .replace("\\\\?\\", "");

    let parent_path = path.parent().map(|p| p.to_string_lossy().to_string());

    let mut items = Vec::new();
    let mut total_files = 0;
    let mut total_folders = 0;
    let mut total_size = 0u64;

    if let Ok(entries) = fs::read_dir(&path) {
        for entry in entries.flatten() {
            let metadata = match entry.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };

            let name = entry.file_name().to_string_lossy().to_string();
            let is_dir = metadata.is_dir();
            let size = if is_dir { 0 } else { metadata.len() };
            if is_dir {
                total_folders += 1;
            } else {
                total_files += 1;
                total_size += size;
            }

            let modified_timestamp = metadata
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);

            let modified = format_time(modified_timestamp);
            let created_timestamp = metadata
                .created()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let ext = Path::new(&name)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();

            let is_hidden = name.starts_with('.');

            let item_path = entry.path().to_string_lossy().to_string();
            let links = if is_dir { None } else { link_count(&entry.path(), &ext) };

            items.push(FileItem {
                name,
                path: item_path,
                is_dir,
                size,
                size_formatted: format_size(size, is_dir),
                modified,
                modified_timestamp,
                created: format_time(created_timestamp),
                created_timestamp,
                ext,
                is_hidden,
                links,
                state: None,
                thumbnail_link: None,
            });
        }
    }

    // Default sort: Directories first, then natural numerical sorting (1, 2, 3... 10, 11)
    items.sort_by(|a, b| {
        if a.is_dir != b.is_dir {
            b.is_dir.cmp(&a.is_dir)
        } else {
            natural_cmp(&a.name, &b.name)
        }
    });

    Ok(FileListResult {
        current_path: clean_current,
        parent_path,
        items,
        total_files,
        total_folders,
        total_size,
    })
}

pub fn format_size(size: u64, is_dir: bool) -> String {
    if is_dir {
        return "--".to_string();
    }
    if size < 1024 {
        format!("{} B", size)
    } else if size < 1024 * 1024 {
        format!("{:.1} KB", size as f64 / 1024.0)
    } else if size < 1024 * 1024 * 1024 {
        format!("{:.1} MB", size as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", size as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

/// Local time as YYYY-MM-DD HH:MM (same date the `filedate:` search filter matches).
pub fn format_time(timestamp: u64) -> String {
    if timestamp == 0 {
        return "--".to_string();
    }
    let t = localtime::from_unix(timestamp);
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        t.year, t.month, t.day, t.hour, t.minute
    )
}

pub fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let mut a_chars = a.chars().peekable();
    let mut b_chars = b.chars().peekable();

    loop {
        match (a_chars.peek(), b_chars.peek()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some(&ca), Some(&cb)) => {
                if ca.is_ascii_digit() && cb.is_ascii_digit() {
                    let mut num_a = 0u64;
                    while let Some(&c) = a_chars.peek() {
                        if let Some(digit) = c.to_digit(10) {
                            num_a = num_a.saturating_mul(10).saturating_add(digit as u64);
                            a_chars.next();
                        } else {
                            break;
                        }
                    }
                    let mut num_b = 0u64;
                    while let Some(&c) = b_chars.peek() {
                        if let Some(digit) = c.to_digit(10) {
                            num_b = num_b.saturating_mul(10).saturating_add(digit as u64);
                            b_chars.next();
                        } else {
                            break;
                        }
                    }
                    if num_a != num_b {
                        return num_a.cmp(&num_b);
                    }
                } else {
                    let ca_lower = ca.to_lowercase().next().unwrap_or(ca);
                    let cb_lower = cb.to_lowercase().next().unwrap_or(cb);
                    if ca_lower != cb_lower {
                        return ca_lower.cmp(&cb_lower);
                    }
                    a_chars.next();
                    b_chars.next();
                }
            }
        }
    }
}

