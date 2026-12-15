use clipora_core::Frame;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PrivacyFlags {
    pub excluded_from_monitoring: bool,
    pub no_history: bool,
    pub no_cloud: bool,
}

impl PrivacyFlags {
    pub fn should_exclude(&self) -> bool {
        self.excluded_from_monitoring || self.no_history || self.no_cloud
    }
}

/// The reported source may be absent, a helper process, or Clipora itself; it is unreliable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceApp {
    pub exe_name: String,
}

#[derive(Debug)]
pub struct ClipboardImageEvent {
    pub frame: Frame,
    pub sequence: u32,
    pub flags: PrivacyFlags,
    pub source: Option<SourceApp>,
}

#[cfg(windows)]
mod native {
    use super::*;
    use crate::{dib::{decode_dib, decode_png, MAX_RGBA_BYTES}, PlatformError};
    use std::{cell::RefCell, sync::{Arc, atomic::{AtomicBool, AtomicIsize, Ordering}, mpsc, OnceLock}, thread::{self, JoinHandle}, time::Duration};
    use windows::{core::{w, PWSTR}, Win32::{Foundation::{CloseHandle, HGLOBAL, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM}, System::{DataExchange::*, LibraryLoader::GetModuleHandleW, Memory::{GlobalLock, GlobalSize, GlobalUnlock}, Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION}}, UI::WindowsAndMessaging::*}};

    struct State {
        paused: Arc<AtomicBool>,
        callback: Box<dyn FnMut(ClipboardImageEvent) + Send>,
        last_sequence: Option<u32>,
    }
    thread_local! { static STATE: RefCell<Option<State>> = const { RefCell::new(None) }; }
    static CLASS: OnceLock<Result<(), String>> = OnceLock::new();

    pub struct ClipboardMonitor {
        paused: Arc<AtomicBool>,
        hwnd: Arc<AtomicIsize>,
        thread: Option<JoinHandle<()>>,
    }
    impl ClipboardMonitor {
        pub fn start(callback: impl FnMut(ClipboardImageEvent) + Send + 'static) -> Result<Self, PlatformError> {
            let paused = Arc::new(AtomicBool::new(false));
            let hwnd = Arc::new(AtomicIsize::new(0));
            let (tx, rx) = mpsc::sync_channel(1);
            let worker_paused = paused.clone();
            let worker_hwnd = hwnd.clone();
            let thread = thread::Builder::new().name("clipboard-monitor".into()).spawn(move || unsafe {
                STATE.with(|s| *s.borrow_mut() = Some(State { paused: worker_paused, callback: Box::new(callback), last_sequence: None }));
                let result = create_window();
                match result {
                    Ok(window) => {
                        worker_hwnd.store(window.0 as isize, Ordering::Release);
                        if tx.send(Ok(())).is_ok() {
                            let mut msg = MSG::default();
                            loop {
                                let result = GetMessageW(&mut msg, None, 0, 0).0;
                                if result <= 0 { break; }
                                let _ = TranslateMessage(&msg);
                                DispatchMessageW(&msg);
                            }
                        }
                        worker_hwnd.store(0, Ordering::Release);
                        let _ = DestroyWindow(window);
                    }
                    Err(error) => { let _ = tx.send(Err(error)); }
                }
                STATE.with(|s| { s.borrow_mut().take(); });
            }).map_err(|e| PlatformError::Native(format!("cannot spawn clipboard monitor: {e}")))?;
            match rx.recv() {
                Ok(Ok(())) => Ok(Self { paused, hwnd, thread: Some(thread) }),
                Ok(Err(error)) => { let _ = thread.join(); Err(error) }
                Err(error) => { let _ = thread.join(); Err(PlatformError::Native(format!("clipboard monitor startup failed: {error}"))) }
            }
        }
        pub fn pause(&self) { self.paused.store(true, Ordering::Release); }
        pub fn resume(&self) { self.paused.store(false, Ordering::Release); }
        pub fn is_paused(&self) -> bool { self.paused.load(Ordering::Acquire) }
        pub fn stop(mut self) { self.shutdown(); }
        fn shutdown(&mut self) {
            let hwnd = self.hwnd.load(Ordering::Acquire);
            if hwnd != 0 { unsafe { let _ = PostMessageW(Some(HWND(hwnd as *mut _)), WM_CLOSE, WPARAM(0), LPARAM(0)); } }
            if let Some(thread) = self.thread.take() { let _ = thread.join(); }
        }
    }
    impl Drop for ClipboardMonitor { fn drop(&mut self) { self.shutdown(); } }

    unsafe fn create_window() -> Result<HWND, PlatformError> {
        let instance = GetModuleHandleW(None).map_err(|e| PlatformError::Native(format!("GetModuleHandleW: {e}")))?;
        CLASS.get_or_init(|| {
            let class = WNDCLASSW { lpfnWndProc: Some(window_proc), hInstance: HINSTANCE(instance.0), lpszClassName: w!("CliporaClipboardMonitor"), ..Default::default() };
            if RegisterClassW(&class) == 0 { Err(format!("RegisterClassW: {}", std::io::Error::last_os_error())) } else { Ok(()) }
        }).as_ref().map_err(|e| PlatformError::Native(e.clone()))?;
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE::default(), w!("CliporaClipboardMonitor"), w!(""), WINDOW_STYLE::default(), 0, 0, 0, 0, Some(HWND_MESSAGE), None, Some(HINSTANCE(instance.0)), None)
            .map_err(|e| PlatformError::Native(format!("CreateWindowExW: {e}")))?;
        if let Err(e) = AddClipboardFormatListener(hwnd) {
            let _ = DestroyWindow(hwnd);
            return Err(PlatformError::Native(format!("AddClipboardFormatListener: {e}")));
        }
        Ok(hwnd)
    }
    unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        match msg {
            WM_CLIPBOARDUPDATE => {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| STATE.with(|state| {
                    if let Some(state) = state.borrow_mut().as_mut() { handle_update(hwnd, state); }
                })));
                LRESULT(0)
            }
            WM_DESTROY => { let _ = RemoveClipboardFormatListener(hwnd); PostQuitMessage(0); LRESULT(0) }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }
    struct ClipboardGuard;
    impl Drop for ClipboardGuard { fn drop(&mut self) { unsafe { let _ = CloseClipboard(); } } }
    unsafe fn data(format: u32) -> Option<Vec<u8>> {
        let handle = GetClipboardData(format).ok()?;
        let global = HGLOBAL(handle.0);
        let size = GlobalSize(global);
        if size == 0 || size > MAX_RGBA_BYTES { return None; }
        let ptr = GlobalLock(global);
        if ptr.is_null() { return None; }
        let bytes = std::slice::from_raw_parts(ptr.cast::<u8>(), size).to_vec();
        let _ = GlobalUnlock(global);
        Some(bytes)
    }
    unsafe fn zero_flag(format: u32) -> bool {
        format != 0 && IsClipboardFormatAvailable(format).is_ok() && data(format).is_some_and(|b| b.len() >= 4 && b[..4] == [0; 4])
    }
    unsafe fn source() -> Option<SourceApp> {
        let owner = GetClipboardOwner().ok()?;
        let mut pid = 0;
        GetWindowThreadProcessId(owner, Some(&mut pid));
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = vec![0u16; 32768];
        let mut len = buf.len() as u32;
        let result = QueryFullProcessImageNameW(process, PROCESS_NAME_FORMAT(0), PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = CloseHandle(process);
        result.ok()?;
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        let exe_name = path.rsplit(['\\', '/']).next()?.to_string();
        if exe_name.is_empty() { None } else { Some(SourceApp { exe_name }) }
    }
    unsafe fn handle_update(hwnd: HWND, state: &mut State) {
        if state.paused.load(Ordering::Acquire) { return; }
        let sequence = GetClipboardSequenceNumber();
        if state.last_sequence == Some(sequence) { return; }
        let png = RegisterClipboardFormatW(w!("PNG"));
        let format = [png, 17, 8].into_iter().find(|&f| f != 0 && IsClipboardFormatAvailable(f).is_ok());
        let Some(format) = format else { return; };
        let mut opened = false;
        for attempt in 0..5 {
            if OpenClipboard(Some(hwnd)).is_ok() { opened = true; break; }
            if attempt < 4 { thread::sleep(Duration::from_millis(10 * (attempt + 1))); }
        }
        if !opened { return; }
        let guard = ClipboardGuard;
        state.last_sequence = Some(sequence);
        let exclude = RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing"));
        let flags = PrivacyFlags {
            excluded_from_monitoring: exclude != 0 && IsClipboardFormatAvailable(exclude).is_ok(),
            no_history: zero_flag(RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory"))),
            no_cloud: zero_flag(RegisterClipboardFormatW(w!("CanUploadToCloudClipboard"))),
        };
        if flags.excluded_from_monitoring { return; }
        let source = source();
        let Some(bytes) = data(format) else { return; };
        drop(guard);
        let frame = if format == png { decode_png(&bytes) } else { decode_dib(&bytes) };
        if let Ok(frame) = frame { (state.callback)(ClipboardImageEvent { frame, sequence, flags, source }); }
    }
}

#[cfg(windows)]
pub use native::ClipboardMonitor;

#[cfg(not(windows))]
pub struct ClipboardMonitor;
#[cfg(not(windows))]
impl ClipboardMonitor {
    pub fn start(_: impl FnMut(ClipboardImageEvent) + Send + 'static) -> Result<Self, crate::PlatformError> { Err(crate::PlatformError::Unavailable("clipboard monitoring is unavailable on this platform")) }
    pub fn pause(&self) {}
    pub fn resume(&self) {}
    pub fn is_paused(&self) -> bool { false }
    pub fn stop(self) {}
}

#[cfg(test)]
mod tests {
    use super::PrivacyFlags;

    #[test]
    fn privacy_flags_exclude_if_any_flag_is_set() {
        for bits in 0..8 {
            let flags = PrivacyFlags {
                excluded_from_monitoring: bits & 1 != 0,
                no_history: bits & 2 != 0,
                no_cloud: bits & 4 != 0,
            };
            assert_eq!(flags.should_exclude(), bits != 0);
        }
    }
}
