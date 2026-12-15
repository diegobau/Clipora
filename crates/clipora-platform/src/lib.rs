pub mod autostart;
pub mod drag;
pub mod dib;
pub mod clipboard;
pub use clipboard::{ClipboardImageEvent, ClipboardMonitor, PrivacyFlags, SourceApp};

use std::error::Error;
use std::fmt;
#[cfg(not(windows))]
use clipora_core::Frame;

#[derive(Debug)]
pub enum PlatformError {
    Unavailable(&'static str),
    Capture(&'static str),
    InvalidFrame(String),
    Native(String),
    /// Another process (or our own monitor) holds the clipboard; retrying may succeed.
    ClipboardBusy(String),
}

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(message) | Self::Capture(message) => f.write_str(message),
            Self::InvalidFrame(message) | Self::Native(message) | Self::ClipboardBusy(message) => f.write_str(message),
        }
    }
}

/// Runs `operation` up to `attempts` times, pausing between attempts, but only while it reports
/// `ClipboardBusy`. Any other result (success or error) is returned immediately.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn retry_while_busy<T>(attempts: usize, pause: std::time::Duration, mut operation: impl FnMut() -> Result<T, PlatformError>) -> Result<T, PlatformError> {
    let mut remaining = attempts.max(1);
    loop {
        match operation() {
            Err(PlatformError::ClipboardBusy(_)) if remaining > 1 => {
                remaining -= 1;
                std::thread::sleep(pause);
            }
            other => return other,
        }
    }
}
impl Error for PlatformError {}

#[cfg(windows)]
mod windows_backend {
    use super::{retry_while_busy, PlatformError};
    use clipora_core::{Frame, Rect};
    use std::ffi::c_void;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC,
        ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
        DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ, SRCCOPY,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN};

    struct ScreenDc(HDC);
    impl Drop for ScreenDc { fn drop(&mut self) { unsafe { let _ = ReleaseDC(HWND::default(), self.0); } } }
    struct MemoryDc(HDC);
    impl Drop for MemoryDc { fn drop(&mut self) { unsafe { let _ = DeleteDC(self.0); } } }
    struct Bitmap(HBITMAP);
    impl Drop for Bitmap { fn drop(&mut self) { unsafe { let _ = DeleteObject(HGDIOBJ(self.0.0)); } } }
    struct Selection { dc: HDC, previous: HGDIOBJ }
    impl Drop for Selection { fn drop(&mut self) { unsafe { let _ = SelectObject(self.dc, self.previous); } } }

    pub fn snapshot() -> Result<Frame, PlatformError> {
        unsafe {
            let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let width = GetSystemMetrics(SM_CXVIRTUALSCREEN);
            let height = GetSystemMetrics(SM_CYVIRTUALSCREEN);
            if width <= 0 || height <= 0 { return Err(PlatformError::Capture("virtual desktop has invalid dimensions")); }
            let bounds = Rect { x, y, width: width as u32, height: height as u32 };
            let byte_count = (width as usize).checked_mul(height as usize).and_then(|n| n.checked_mul(4))
                .filter(|n| *n <= isize::MAX as usize)
                .ok_or(PlatformError::Capture("virtual desktop image exceeds supported limits"))?;
            let screen = ScreenDc(GetDC(HWND::default()));
            if screen.0.0.is_null() { return Err(PlatformError::Capture("GetDC failed for virtual desktop")); }
            let memory = MemoryDc(CreateCompatibleDC(screen.0));
            if memory.0.0.is_null() { return Err(PlatformError::Capture("CreateCompatibleDC failed")); }
            let mut info = BITMAPINFO::default();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            };
            let mut pixels: *mut c_void = std::ptr::null_mut();
            let raw = CreateDIBSection(screen.0, &info, DIB_RGB_COLORS, &mut pixels, None, 0)
                .map_err(|_| PlatformError::Capture("CreateDIBSection failed"))?;
            if raw.0.is_null() || pixels.is_null() { return Err(PlatformError::Capture("CreateDIBSection failed")); }
            let bitmap = Bitmap(raw);
            let old = SelectObject(memory.0, HGDIOBJ(bitmap.0.0));
            if old.0.is_null() { return Err(PlatformError::Capture("SelectObject failed")); }
            let _selection = Selection { dc: memory.0, previous: old };
            BitBlt(memory.0, 0, 0, width, height, screen.0, x, y, SRCCOPY)
                .map_err(|_| PlatformError::Capture("BitBlt failed for virtual desktop"))?;
            let bgra = std::slice::from_raw_parts(pixels.cast::<u8>(), byte_count);
            let mut rgba = Vec::with_capacity(byte_count);
            for pixel in bgra.chunks_exact(4) { rgba.extend_from_slice(&[pixel[2], pixel[1], pixel[0], pixel[3]]); }
            Ok(Frame { bounds, rgba })
        }
    }

    /// Writes the frame to the clipboard. A clipboard held by another process is retried
    /// briefly (about 0.5 s in total) before reporting `ClipboardBusy`.
    pub fn copy_image(frame: &Frame) -> Result<(), PlatformError> {
        let expected = (frame.bounds.width as usize).checked_mul(frame.bounds.height as usize).and_then(|n| n.checked_mul(4));
        if frame.bounds.width == 0 || frame.bounds.height == 0 || expected != Some(frame.rgba.len()) {
            return Err(PlatformError::InvalidFrame("frame dimensions do not match its RGBA buffer".into()));
        }
        retry_while_busy(20, std::time::Duration::from_millis(25), || write_image_once(frame))
    }

    fn write_image_once(frame: &Frame) -> Result<(), PlatformError> {
        let image = arboard::ImageData { width: frame.bounds.width as usize, height: frame.bounds.height as usize, bytes: frame.rgba.clone().into() };
        let mut clipboard = arboard::Clipboard::new().map_err(|e| PlatformError::Native(format!("cannot open clipboard: {e}")))?;
        clipboard.set_image(image).map_err(|e| match e {
            arboard::Error::ClipboardOccupied => PlatformError::ClipboardBusy("the clipboard is in use by another application".into()),
            other => PlatformError::Native(format!("cannot write clipboard image: {other}")),
        })
    }
}

#[cfg(windows)]
pub use windows_backend::{copy_image, snapshot};

#[cfg(not(windows))]
pub fn snapshot() -> Result<Frame, PlatformError> {
    Err(PlatformError::Unavailable("screen capture is unavailable on this platform"))
}

#[cfg(not(windows))]
pub fn copy_image(_: &Frame) -> Result<(), PlatformError> {
    Err(PlatformError::Unavailable("clipboard image writing is unavailable on this platform"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use clipora_core::{Frame, Rect};
    use std::time::Duration;

    #[cfg(windows)]
    #[test]
    fn copy_image_rejects_malformed_frame_before_opening_clipboard() {
        let frame = Frame { bounds: Rect { x: 0, y: 0, width: 2, height: 2 }, rgba: vec![0; 3] };
        assert!(matches!(copy_image(&frame), Err(PlatformError::InvalidFrame(_))));
    }

    #[test]
    fn busy_clipboard_is_retried_until_it_opens() {
        let mut calls = 0;
        let result = retry_while_busy(5, Duration::ZERO, || {
            calls += 1;
            if calls < 3 { Err(PlatformError::ClipboardBusy("held".into())) } else { Ok(calls) }
        });
        assert_eq!(result.unwrap(), 3);
    }

    #[test]
    fn busy_clipboard_reports_after_all_attempts() {
        let mut calls = 0;
        let result: Result<(), _> = retry_while_busy(5, Duration::ZERO, || {
            calls += 1;
            Err(PlatformError::ClipboardBusy("held".into()))
        });
        assert!(matches!(result, Err(PlatformError::ClipboardBusy(_))));
        assert_eq!(calls, 5);
    }

    #[test]
    fn other_clipboard_errors_are_not_retried() {
        let mut calls = 0;
        let result: Result<(), _> = retry_while_busy(5, Duration::ZERO, || {
            calls += 1;
            Err(PlatformError::Native("write failed".into()))
        });
        assert!(matches!(result, Err(PlatformError::Native(_))));
        assert_eq!(calls, 1);
    }

    #[cfg(not(windows))]
    #[test]
    fn unsupported_operations_return_explicit_errors() {
        let frame = Frame { bounds: Rect { x: 0, y: 0, width: 1, height: 1 }, rgba: vec![0; 4] };
        assert!(matches!(snapshot(), Err(PlatformError::Unavailable(_))));
        assert!(matches!(copy_image(&frame), Err(PlatformError::Unavailable(_))));
    }
}
