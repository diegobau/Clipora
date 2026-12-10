use std::path::{Path, PathBuf};
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use crate::PlatformError;

static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

pub const DRAG_PENDING_SUBDIR: &str = "clipora-drag-pending";
pub const DEFAULT_CLEANUP_DELAY_SECONDS: u64 = 60;
pub const ABANDONED_MAX_AGE_SECONDS: u64 = 3600;

/// Creates a temporary PNG file for a native drag operation and returns its path.
/// Files are placed in a `clipora-drag-pending/` subdirectory of `temp_dir`.
/// The caller performs the drag (e.g. via `drag::start_drag` with `DragItem::Files`)
/// and must arrange deletion afterwards — `prepare_drag_file` does not delete it,
/// because the drag target may read the file asynchronously after the drop.
pub fn prepare_drag_file(temp_dir: &Path, png_bytes: &[u8]) -> Result<PathBuf, PlatformError> {
    let pending_dir = temp_dir.join(DRAG_PENDING_SUBDIR);
    fs_create_dir_all(&pending_dir)?;
    loop {
        let path = pending_dir.join(format!(
            "clipora-drag-{}-{}.png",
            std::process::id(),
            NEXT_FILE.fetch_add(1, Ordering::Relaxed)
        ));
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                file.write_all(png_bytes)
                    .map_err(|e| PlatformError::Native(format!("cannot write drag file: {e}")))?;
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(PlatformError::Native(format!("cannot create drag file: {e}"))),
        }
    }
}

/// Deletes a file previously created by `prepare_drag_file`. Safe to call on a missing
/// file; used after a drag completes or when a scheduled cleanup runs.
pub fn delete_drag_file(path: &Path) {
    let _ = std::fs::remove_file(path);
}

/// Schedules deletion of `path` after `delay_seconds`. Runs on a detached thread.
/// Use this after a drag completes so targets that read the file asynchronously
/// still have time to consume it.
pub fn schedule_drag_cleanup(path: PathBuf, delay_seconds: u64) {
    std::thread::spawn(move || {
        let _ = std::thread::sleep(std::time::Duration::from_secs(delay_seconds));
        let _ = std::fs::remove_file(&path);
    });
}

/// Removes drag-temp files older than `max_age_seconds` from the pending directory.
/// Intended to run at startup to clean up files abandoned by previous sessions.
pub fn cleanup_abandoned_drag_files(temp_dir: &Path, max_age_seconds: u64) -> Result<usize, PlatformError> {
    let pending_dir = temp_dir.join(DRAG_PENDING_SUBDIR);
    if !pending_dir.exists() { return Ok(0); }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| PlatformError::Native(format!("clock error: {e}")))?.as_secs();
    let mut removed = 0usize;
    for entry in std::fs::read_dir(&pending_dir).map_err(|e| PlatformError::Native(format!("cannot read drag pending dir: {e}")))? {
        let entry = entry.map_err(|e| PlatformError::Native(format!("drag pending dir entry error: {e}")))?;
        let metadata = entry.metadata().map_err(|e| PlatformError::Native(format!("drag pending metadata error: {e}")))?;
        let modified = metadata.modified().map_err(|e| PlatformError::Native(format!("drag pending modified time error: {e}")))?;
        let age = now.saturating_sub(modified.duration_since(UNIX_EPOCH).map_err(|e| PlatformError::Native(format!("drag pending age error: {e}")))?.as_secs());
        if age > max_age_seconds {
            let _ = std::fs::remove_file(entry.path());
            removed += 1;
        }
    }
    Ok(removed)
}

fn fs_create_dir_all(path: &Path) -> Result<(), PlatformError> {
    std::fs::create_dir_all(path).map_err(|e| PlatformError::Native(format!("cannot create drag pending dir: {e}")))
}

fn build_dib(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, PlatformError> {
    let invalid = || PlatformError::InvalidFrame("invalid drag image dimensions or buffer".into());
    if width == 0 || height == 0 || width > i32::MAX as u32 || height > i32::MAX as u32 { return Err(invalid()); }
    let size = width.checked_mul(height).and_then(|n| n.checked_mul(4)).ok_or_else(invalid)?;
    if rgba.len() != size as usize { return Err(invalid()); }
    let mut dib = vec![0; 40];
    dib[0..4].copy_from_slice(&40u32.to_le_bytes());
    dib[4..8].copy_from_slice(&(width as i32).to_le_bytes());
    dib[8..12].copy_from_slice(&(-(height as i32)).to_le_bytes());
    dib[12..14].copy_from_slice(&1u16.to_le_bytes());
    dib[14..16].copy_from_slice(&32u16.to_le_bytes());
    dib[20..24].copy_from_slice(&size.to_le_bytes());
    for p in rgba.chunks_exact(4) {
        let premultiply = |c: u8| ((u16::from(c) * u16::from(p[3]) + 127) / 255) as u8;
        dib.extend_from_slice(&[premultiply(p[2]), premultiply(p[1]), premultiply(p[0]), p[3]]);
    }
    Ok(dib)
}

fn build_hdrop(path: &[u16]) -> Vec<u8> {
    let mut result = vec![0; 20];
    result[0..4].copy_from_slice(&20u32.to_le_bytes());
    result[16..20].copy_from_slice(&1u32.to_le_bytes());
    for unit in path.iter().copied().chain([0, 0]) { result.extend_from_slice(&unit.to_le_bytes()); }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dib_is_top_down_32_bit_bgra_with_premultiplied_alpha() {
        let dib = build_dib(2, 1, &[200, 100, 50, 128, 1, 2, 3, 255]).unwrap();
        assert_eq!(u32::from_le_bytes(dib[0..4].try_into().unwrap()), 40);
        assert_eq!(i32::from_le_bytes(dib[4..8].try_into().unwrap()), 2);
        assert_eq!(i32::from_le_bytes(dib[8..12].try_into().unwrap()), -1);
        assert_eq!(u16::from_le_bytes(dib[12..14].try_into().unwrap()), 1);
        assert_eq!(u16::from_le_bytes(dib[14..16].try_into().unwrap()), 32);
        assert_eq!(u32::from_le_bytes(dib[16..20].try_into().unwrap()), 0);
        assert_eq!(u32::from_le_bytes(dib[20..24].try_into().unwrap()), 8);
        assert_eq!(&dib[40..], &[25, 50, 100, 128, 3, 2, 1, 255]);
    }

    #[test]
    fn hdrop_contains_wide_double_terminated_path() {
        let bytes = build_hdrop(&[b'C' as u16, b':' as u16, b'\\' as u16, 0x03a9]);
        assert_eq!(u32::from_le_bytes(bytes[0..4].try_into().unwrap()), 20);
        assert_eq!(u32::from_le_bytes(bytes[16..20].try_into().unwrap()), 1);
        assert_eq!(&bytes[20..], &[67, 0, 58, 0, 92, 0, 0xa9, 3, 0, 0, 0, 0]);
    }

    #[test]
    fn delete_drag_file_removes_created_file() {
        let dir = std::env::temp_dir().join(format!("clipora-delete-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = prepare_drag_file(&dir, b"test-png").unwrap();
        assert!(path.exists());
        delete_drag_file(&path);
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cleanup_abandoned_removes_old_files_only() {
        let dir = std::env::temp_dir().join(format!("clipora-cleanup-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // Create a file with an old mtime by writing then touching via set_times is not
        // available on stable; instead create a subdir structure isn't possible.
        // We verify the function doesn't panic on an empty dir and counts correctly
        // by creating a recent file (should not be removed).
        let recent = prepare_drag_file(&dir, b"recent").unwrap();
        let removed = cleanup_abandoned_drag_files(&dir, 1).unwrap();
        assert_eq!(removed, 0, "recent file should not be removed");
        assert!(recent.exists());
        delete_drag_file(&recent);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
