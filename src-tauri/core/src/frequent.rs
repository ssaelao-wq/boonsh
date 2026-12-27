//! "Frequently Accessed" folders: how often each folder became the open folder (a port of src/frequent.ts: same
//! keys, same ranking, same limits). The native window keeps its own stats file; the web app keeps its in
//! localStorage.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

pub const MAX_TRACKED: usize = 300; // the least-used / oldest are forgotten beyond this

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Entry {
    pub path: String, // as last seen (original letter case)
    pub count: u64,
    pub last: u64, // ms since 1970 of the latest visit; breaks ties between equal counts
}

pub type Stats = HashMap<String, Entry>; // keyed by key_of(path)

/// Case-insensitive, no trailing slash ("C:\" and "c:" are the same folder).
pub fn key_of(path: &str) -> String {
    path.to_lowercase().trim_end_matches(['\\', '/']).to_string()
}

/// "D:\a\b\" -> "D:\a\b"; a drive root stays "C:\".
pub fn tidy(path: &str) -> String {
    let p = path.trim_end_matches(['\\', '/']);
    let b = p.as_bytes();
    if b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        format!("{p}\\")
    } else {
        p.to_string()
    }
}

/// The name shown in the panel: the last folder name, or the drive for a root.
pub fn folder_label(path: &str) -> String {
    let p = tidy(path);
    if p.len() == 3 && p.ends_with(":\\") {
        return p;
    }
    match p.rfind('\\') {
        Some(k) if k < p.len() - 1 => p[k + 1..].to_string(),
        _ => p,
    }
}

pub fn record_visit(stats: &mut Stats, path: &str, now_ms: u64) {
    let key = key_of(path);
    if key.is_empty() {
        return;
    }
    let count = stats.get(&key).map_or(0, |e| e.count) + 1;
    stats.insert(key, Entry { path: tidy(path), count, last: now_ms });
    if stats.len() > MAX_TRACKED {
        let mut keys: Vec<(String, u64, u64)> = stats.iter().map(|(k, e)| (k.clone(), e.count, e.last)).collect();
        keys.sort_by(|a, b| a.1.cmp(&b.1).then(a.2.cmp(&b.2)));
        for (k, _, _) in keys.into_iter().take(stats.len() - MAX_TRACKED) {
            stats.remove(&k);
        }
    }
}

/// Forget a folder: its count goes back to 0 and builds up again from the next visit.
pub fn remove_visit(stats: &mut Stats, path: &str) {
    stats.remove(&key_of(path));
}

/// The `n` most visited folders (ties: the most recent first).
pub fn top_folders(stats: &Stats, n: usize) -> Vec<Entry> {
    let mut v: Vec<Entry> = stats.values().cloned().collect();
    v.sort_by(|a, b| b.count.cmp(&a.count).then(b.last.cmp(&a.last)).then(a.path.cmp(&b.path)));
    v.truncate(n);
    v
}

pub fn load(file: &Path) -> Stats {
    let Ok(text) = std::fs::read_to_string(file) else { return Stats::new() };
    let raw: Stats = serde_json::from_str(&text).unwrap_or_default();
    raw.into_values().filter(|e| !e.path.is_empty() && e.count > 0).map(|e| (key_of(&e.path), Entry { path: tidy(&e.path), ..e })).collect()
}

pub fn save(file: &Path, stats: &Stats) {
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string(stats) {
        let tmp = file.with_extension("tmp");
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(&tmp, file);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_ranks_and_forgets() {
        let mut s = Stats::new();
        record_visit(&mut s, "C:\\Work\\", 1);
        record_visit(&mut s, "c:\\work", 2); // same folder, other spelling
        record_visit(&mut s, "D:\\Photos", 3);
        record_visit(&mut s, "E:\\Old", 0);
        let top = top_folders(&s, 2);
        assert_eq!(top[0].count, 2);
        assert_eq!(top[0].path, "c:\\work"); // latest spelling kept
        assert_eq!(top[1].path, "D:\\Photos"); // ties: most recent first
        remove_visit(&mut s, "C:\\WORK");
        assert_eq!(top_folders(&s, 5).len(), 2);
    }

    #[test]
    fn labels_and_drive_roots() {
        assert_eq!(folder_label("D:\\a\\b\\"), "b");
        assert_eq!(folder_label("C:"), "C:\\");
        assert_eq!(folder_label("C:\\"), "C:\\");
        assert_eq!(key_of("C:\\"), "c:");
    }

    #[test]
    fn forgets_the_least_used_beyond_the_limit() {
        let mut s = Stats::new();
        for i in 0..=MAX_TRACKED {
            record_visit(&mut s, &format!("C:\\f{i}"), i as u64);
        }
        assert_eq!(s.len(), MAX_TRACKED);
        assert!(!s.contains_key("c:\\f0")); // oldest, count 1
    }
}
