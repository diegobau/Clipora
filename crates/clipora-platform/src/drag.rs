use std::path::{Path, PathBuf};
use std::io::Write;
use std::sync::atomic::{AtomicU64, AtomicU32, Ordering};
use std::ffi::c_void;
use crate::PlatformError;

static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

struct TempFile { path: PathBuf }
impl TempFile {
    fn create(dir: &Path, bytes: &[u8]) -> Result<Self, PlatformError> {
        loop {
            let path = dir.join(format!("clipora-drag-{}-{}.png", std::process::id(), NEXT_FILE.fetch_add(1, Ordering::Relaxed)));
            match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut file) => {
                    let guard = Self { path };
                    file.write_all(bytes).map_err(|e| PlatformError::Native(format!("cannot write drag file: {e}")))?;
                    return Ok(guard);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(PlatformError::Native(format!("cannot create drag file: {e}"))),
            }
        }
    }
}
impl Drop for TempFile {
    fn drop(&mut self) { let _ = std::fs::remove_file(&self.path); }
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

// ---------------------------------------------------------------------------
// OLE Drag-and-Drop (Windows native). Manual COM vtables so the code compiles
// without depending on the `windows` `#[implement]` macro.
// ---------------------------------------------------------------------------

#[cfg(windows)]
/// Creates a temporary PNG file for a native drag operation and returns its path.
/// The caller performs the drag (e.g. via `drag::start_drag` with `DragItem::Files`)
/// and must delete the returned file afterwards — `prepare_drag_file` does not
/// delete it, because the drag target may read it asynchronously.
pub fn prepare_drag_file(temp_dir: &Path, png_bytes: &[u8]) -> Result<PathBuf, PlatformError> {
    let path = temp_dir.join(format!(
        "clipora-drag-{}-{}.png",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&path, png_bytes)
        .map_err(|e| PlatformError::Native(format!("cannot create drag file: {e}")))?;
    Ok(path)
}

/// Deletes a file previously created by `prepare_drag_file`. Safe to call on a missing
/// file; used after a drag completes to avoid leaking temp files.
pub fn delete_drag_file(path: &Path) {
    let _ = std::fs::remove_file(path);
}

#[cfg(not(windows))]
pub fn prepare_drag_file(_temp_dir: &Path, _png_bytes: &[u8]) -> Result<PathBuf, PlatformError> {
    Err(PlatformError::Unavailable("native drag is only available on Windows".into()))
}

#[cfg(not(windows))]
pub fn delete_drag_file(_path: &Path) {}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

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
    fn temp_file_is_removed_on_guard_drop() {
        let guard = TempFile::create(&std::env::temp_dir(), b"test").unwrap();
        let path = guard.path.clone();
        assert_eq!(std::fs::read(&path).unwrap(), b"test");
        drop(guard);
        assert!(!path.exists());
    }
}
