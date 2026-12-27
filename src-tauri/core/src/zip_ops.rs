//! Zip writing and "x - Copy" style unique names, shared by the Tauri app and the native window.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use walkdir::WalkDir;

use crate::localtime;

pub fn unique_target(dir: &Path, name: &str, is_copy: bool) -> PathBuf {
    let first = dir.join(name);
    if !first.exists() {
        return first;
    }
    let (stem, ext) = match Path::new(name).extension() {
        Some(e) if !dir.join(name).is_dir() => (
            Path::new(name).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
            format!(".{}", e.to_string_lossy()),
        ),
        _ => (name.to_string(), String::new()),
    };
    for n in 1.. {
        let candidate = match (is_copy, n) {
            (true, 1) => format!("{} - Copy{}", stem, ext),
            (true, n) => format!("{} - Copy ({}){}", stem, n, ext),
            (false, n) => format!("{} ({}){}", stem, n + 1, ext),
        };
        let path = dir.join(candidate);
        if !path.exists() {
            return path;
        }
    }
    unreachable!()
}

/// Zip every (item, base) pair: the item with everything inside it, entry names relative to `base`. A basket uses
/// it to pack only the linked parts of a folder under that folder's name (see basket.rs).
pub fn write_zip_roots(roots: &[(PathBuf, PathBuf)], zip_path: &Path) -> Result<(), String> {
    use std::io::Write as _;
    use zip::write::SimpleFileOptions;

    let file = fs::File::create(zip_path).map_err(|e| format!("Cannot create zip: {}", e))?;
    let mut zip = zip::ZipWriter::new(file);

    for (item, root) in roots {
        if !item.exists() {
            return Err(format!("'{}' no longer exists", item.display()));
        }
        for entry in WalkDir::new(item).follow_links(false) {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            let rel = path.strip_prefix(&root).map_err(|e| e.to_string())?;
            let name = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy().to_string())
                .collect::<Vec<_>>()
                .join("/");
            let meta = entry.metadata().map_err(|e| e.to_string())?;

            let mut options = SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated)
                .large_file(meta.len() >= 0xFFFF_FFFF);
            if let Some(dt) = meta.modified().ok().and_then(zip_datetime) {
                options = options.last_modified_time(dt);
            }

            if meta.is_dir() {
                zip.add_directory(format!("{}/", name), options).map_err(|e| e.to_string())?;
            } else if meta.is_file() {
                zip.start_file(name, options).map_err(|e| e.to_string())?;
                let mut f = fs::File::open(path).map_err(|e| format!("Cannot read '{}': {}", path.display(), e))?;
                std::io::copy(&mut f, &mut zip).map_err(|e| e.to_string())?;
            }
        }
    }
    zip.finish().map_err(|e| e.to_string())?.flush().map_err(|e| e.to_string())?;
    Ok(())
}

/// Zip timestamps are local time (MS-DOS format).
fn zip_datetime(t: std::time::SystemTime) -> Option<zip::DateTime> {
    let lt = localtime::from_unix(t.duration_since(UNIX_EPOCH).ok()?.as_secs());
    zip::DateTime::from_date_and_time(
        u16::try_from(lt.year).ok()?,
        lt.month as u8,
        lt.day as u8,
        lt.hour as u8,
        lt.minute as u8,
        lt.second as u8,
    )
    .ok()
}

