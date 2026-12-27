//! Running a search: where to look (`input:` places), the walk, size totals, matching names. The query language
//! itself is in `search.rs`. The Tauri command (`search_files`) and the native window both call `run`.
use crate::listing::{format_size, format_time, FileItem};
use crate::search;
use std::collections::HashSet;
use std::time::UNIX_EPOCH;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use walkdir::WalkDir;

/// Link count of a `.basket` file: the app sets it (baskets are not in core yet), the native window has none.
pub static BASKET_LINKS: std::sync::OnceLock<fn(&Path) -> Option<u32>> = std::sync::OnceLock::new();
pub const BASKET_EXT: &str = "basket";

pub static SEARCH_GENERATION: AtomicU64 = AtomicU64::new(0);

/// `.` and `..` resolved by hand (no \\?\ prefix, and the path need not exist yet).
pub fn normalize_path(p: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// `input:` after resolving: every leaf is the list of existing folders/files it stands for.
pub type Places = search::Expr<Vec<PathBuf>>;

/// The places named by `input:`. Global Var values are expanded, relative places start at `dir` (the current
/// folder) and every place must exist. A Global Var with no value is skipped and reported in the second part
/// of the result, and whatever is left of the expression is used; `None` means "search the current folder".
pub fn resolve_inputs(
    dir: &str,
    expr: Option<&search::Expr<search::InputSpec>>,
    vars: &std::collections::HashMap<String, Vec<String>>,
) -> Result<(Option<Places>, Vec<String>), String> {
    let mut missing = Vec::new();
    let places = match expr {
        Some(e) => resolve_expr(dir, e, vars, &mut missing)?,
        None => None,
    };
    Ok((places, missing))
}

pub fn resolve_expr(
    dir: &str,
    expr: &search::Expr<search::InputSpec>,
    vars: &std::collections::HashMap<String, Vec<String>>,
    missing: &mut Vec<String>,
) -> Result<Option<Places>, String> {
    use search::Expr;
    let existing = |raw: &str| -> Result<PathBuf, String> {
        let p = Path::new(raw);
        let full = normalize_path(&if p.is_absolute() { p.to_path_buf() } else { Path::new(dir).join(p) });
        if !full.exists() {
            return Err(format!("input: not found: {}", full.display()));
        }
        Ok(full)
    };
    match expr {
        Expr::Leaf(search::InputSpec::Path(p)) => Ok(Some(Expr::Leaf(vec![existing(p)?]))),
        Expr::Leaf(search::InputSpec::Var(name)) => match vars.get(name).filter(|v| !v.is_empty()) {
            Some(values) => {
                let mut roots: Vec<PathBuf> = Vec::new();
                for v in values {
                    let full = existing(v)?;
                    if !roots.iter().any(|r| r.to_string_lossy().eq_ignore_ascii_case(&full.to_string_lossy())) {
                        roots.push(full);
                    }
                }
                Ok(Some(Expr::Leaf(roots)))
            }
            None => {
                if !missing.contains(name) {
                    missing.push(name.clone());
                }
                Ok(None)
            }
        },
        Expr::And(items) | Expr::Or(items) => {
            let mut kids = Vec::new();
            for item in items {
                if let Some(k) = resolve_expr(dir, item, vars, missing)? {
                    kids.push(k);
                }
            }
            Ok(match kids.len() {
                0 => None,
                1 => kids.pop(),
                _ if matches!(expr, Expr::And(_)) => Some(Expr::And(kids)),
                _ => Some(Expr::Or(kids)),
            })
        }
    }
}

pub fn input_notice(missing: &[String], searching_current_folder: bool) -> String {
    if missing.is_empty() {
        return String::new();
    }
    let names = missing.iter().map(|n| format!("{{{}}}", n)).collect::<Vec<_>>().join(", ");
    format!(
        "{} {} no value yet, so {} skipped{}. Right-click a file or folder, then Assign to Global Var.",
        names,
        if missing.len() == 1 { "has" } else { "have" },
        if missing.len() == 1 { "it is" } else { "they are" },
        if searching_current_folder { "; searching the current folder" } else { "" }
    )
}

pub fn has_and(e: &Places) -> bool {
    match e {
        search::Expr::Leaf(_) => false,
        search::Expr::And(_) => true,
        search::Expr::Or(v) => v.iter().any(has_and),
    }
}

/// Run the search over the `input:` places (`None` = the current folder). OR lists everything found in any
/// side. AND keeps only file names that turn up on every side and lists every copy of those names (same name,
/// not necessarily the same file). Names compare ignoring case.
pub fn search_places(dir: &str, places: Option<&Places>, query: &search::Query, include_subfolders: bool, generation: u64) -> Vec<FileItem> {
    let Some(places) = places else {
        return search_roots(dir, &[PathBuf::from(dir)], query, include_subfolders, generation, 300);
    };
    // With an AND, collect more than 300 per side first so the names being compared are not cut short
    let limit = if has_and(places) { 5000 } else { 300 };
    let mut out = eval_places(dir, places, query, include_subfolders, generation, limit);
    out.truncate(300);
    out
}

pub fn eval_places(dir: &str, e: &Places, query: &search::Query, include_subfolders: bool, generation: u64, limit: usize) -> Vec<FileItem> {
    use search::Expr;
    match e {
        Expr::Leaf(roots) => search_roots(dir, roots, query, include_subfolders, generation, limit),
        Expr::Or(kids) => {
            let mut seen = HashSet::new();
            let mut out = Vec::new();
            for k in kids {
                for item in eval_places(dir, k, query, include_subfolders, generation, limit) {
                    if seen.insert(item.path.to_lowercase()) {
                        out.push(item);
                    }
                }
            }
            out
        }
        Expr::And(kids) => {
            let found: Vec<Vec<FileItem>> = kids.iter().map(|k| eval_places(dir, k, query, include_subfolders, generation, limit)).collect();
            let name_of = |i: &FileItem| Path::new(&i.path).file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            let mut common: Option<HashSet<String>> = None;
            for items in &found {
                let names: HashSet<String> = items.iter().map(&name_of).collect();
                common = Some(match common {
                    None => names,
                    Some(c) => c.intersection(&names).cloned().collect(),
                });
            }
            let common = common.unwrap_or_default();
            let mut seen = HashSet::new();
            let mut out = Vec::new();
            for item in found.into_iter().flatten() {
                if common.contains(&name_of(&item)) && seen.insert(item.path.to_lowercase()) {
                    out.push(item);
                }
            }
            out
        }
    }
}

pub fn search_blocking(dir: &str, query: &search::Query, include_subfolders: bool, generation: u64) -> Vec<FileItem> {
    search_roots(dir, &[PathBuf::from(dir)], query, include_subfolders, generation, 300)
}

/// Search every root (folders or files). `dir` is the current folder: results below it are shown as `./sub/x`,
/// results elsewhere with their full path. At most `limit` results across all roots.
pub fn search_roots(dir: &str, roots: &[PathBuf], query: &search::Query, include_subfolders: bool, generation: u64, limit: usize) -> Vec<FileItem> {
    let mut matches = Vec::new();
    let mut seen_paths = HashSet::new();
    let max_depth = if include_subfolders { 8 } else { 1 };
    let base_path = PathBuf::from(dir);
    let mut scanned = 0usize;

    // Folder totals need every file under each folder (any depth), so walk the whole tree children-first
    // and sum sizes bottom-up. depth_sums[d] = bytes so far for the folder currently being summed at depth d-1.
    let folder_sizes = query.wants_folder_sizes();

    'roots: for root in roots {
        let root_key = root.to_string_lossy().to_lowercase();
        // A file root is its own (only) result; a folder root lists what is inside it
        let walker = WalkDir::new(root).min_depth(if root.is_dir() { 1 } else { 0 });
        let walker = if folder_sizes { walker.contents_first(true) } else { walker.max_depth(max_depth) };
        let mut depth_sums: Vec<u64> = Vec::new();

        for entry in walker.into_iter().filter_map(|e| e.ok()) {
            scanned += 1;
            if scanned % 512 == 1 && SEARCH_GENERATION.load(Ordering::Relaxed) != generation {
                break 'roots;
            }
            let depth = entry.depth();
            let name = entry.file_name().to_string_lossy().to_string();
            let metadata = match entry.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };
            let is_dir = metadata.is_dir();
            let file_size = if is_dir { 0 } else { metadata.len() };

            let mut folder_size = None;
            if folder_sizes {
                if depth_sums.len() < depth + 2 {
                    depth_sums.resize(depth + 2, 0);
                }
                if is_dir {
                    // contents_first: all children were already yielded and added to depth_sums[depth + 1]
                    let total = std::mem::take(&mut depth_sums[depth + 1]);
                    depth_sums[depth] += total;
                    folder_size = Some(total);
                } else {
                    depth_sums[depth] += file_size;
                }
                if depth > max_depth {
                    continue; // counted toward its parents' totals, but too deep to be a result
                }
            }
            let size = folder_size.unwrap_or(file_size);
            let created_timestamp = metadata
                .created()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let modified_timestamp = metadata
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let ext = Path::new(&name)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();

            let entry_path = entry.path().to_string_lossy();
            let candidate = search::Candidate {
                name: &name,
                path: &entry_path,
                ext: &ext,
                is_dir,
                size: file_size,
                folder_size,
                modified_ts: modified_timestamp,
            };
            if !query.matches(&candidate) {
                continue;
            }

            let item_path_buf = entry.path().to_path_buf();
            let item_path = item_path_buf.to_string_lossy().to_string();
            let clean_key = item_path.to_lowercase();

            // Deduplicate search results and skip root dir itself
            if (is_dir && clean_key == root_key) || !seen_paths.insert(clean_key) {
                continue;
            }

            // Construct relative display name starting with ./
            let display_name = match item_path_buf.strip_prefix(&base_path) {
                Ok(rel) => {
                    let rel_str = rel.to_string_lossy().replace('\\', "/");
                    if rel_str.is_empty() {
                        name.clone()
                    } else {
                        format!("./{}", rel_str)
                    }
                }
                Err(_) => item_path.clone(),
            };

            matches.push(FileItem {
                name: display_name,
                path: item_path,
                is_dir,
                size, // folder total when computed, so the Size column and sort-by-size show it
                size_formatted: format_size(size, is_dir && folder_size.is_none()),
                modified: format_time(modified_timestamp),
                modified_timestamp,
                created: format_time(created_timestamp),
                created_timestamp,
                is_hidden: name.starts_with('.'),
                links: if !is_dir && ext == BASKET_EXT { BASKET_LINKS.get().and_then(|f| f(entry.path())) } else { None },
                ext,
                state: None,
                thumbnail_link: None,
            });

            if matches.len() >= limit {
                break 'roots;
            }
        }

    }

    matches
}

pub fn matches_search_query(name: &str, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    let name_lower = name.to_lowercase();

    if q.is_empty() {
        return true;
    }

    // Handle extension pattern like *.md, *.txt, *.png
    if q.starts_with("*.") {
        let ext = &q[2..];
        if !ext.is_empty() {
            return name_lower.ends_with(&format!(".{}", ext));
        }
    }

    // Handle wildcard query with asterisks
    if q.contains('*') {
        let parts: Vec<&str> = q.split('*').filter(|s| !s.is_empty()).collect();
        if parts.is_empty() {
            return true;
        }
        let mut curr_idx = 0;
        for (i, part) in parts.iter().enumerate() {
            if i == 0 && !q.starts_with('*') && !name_lower.starts_with(part) {
                return false;
            }
            if let Some(found_idx) = name_lower[curr_idx..].find(part) {
                curr_idx += found_idx + part.len();
            } else {
                return false;
            }
            if i == parts.len() - 1 && !q.ends_with('*') && !name_lower.ends_with(part) {
                return false;
            }
        }
        return true;
    }

    // Substring fallback
    name_lower.contains(&q)
}
