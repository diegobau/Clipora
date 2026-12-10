use crate::{history::{self, AppResult}, Engine};
use clipora_core::{Clock, ContentHash, IngestDecision, IngestEvent, IngestPolicy, Origin};
use clipora_platform::ClipboardMonitor;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};

pub fn decide_external(policy: &mut IngestPolicy<impl Clock>, hash: ContentHash, sequence: u32) -> IngestDecision {
    policy.decide(IngestEvent { hash, origin: Origin::External, sequence })
}

pub struct Monitor { inner: Mutex<Option<ClipboardMonitor>> }
impl Monitor {
    pub fn new() -> Self { Self { inner: Mutex::new(None) } }
    pub fn start(&self, app: &AppHandle) -> AppResult<()> {
        let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
        if inner.is_some() { return Ok(()); }
        let app = app.clone();
        *inner = Some(ClipboardMonitor::start(move |event| {
            let app = app.clone();
            tauri::async_runtime::spawn_blocking(move || {
                eprintln!("Clipora: clipboard update received, frame {}x{}", event.frame.bounds.width, event.frame.bounds.height);
                let result = (|| -> AppResult<()> {
                    if event.flags.should_exclude() {
                        eprintln!("Clipora: clipboard event excluded by privacy flag");
                        return Ok(());
                    }
                    let engine = app.state::<Engine>();
                    let settings = engine.settings.lock().map_err(|e| e.to_string())?;
                    if !crate::settings::should_start_monitor(&settings) {
                        eprintln!("Clipora: monitor not consented or paused, ignoring external image");
                        return Ok(());
                    }
                    let hash = clipora_core::content_hash(&event.frame);
                    let decision = decide_external(&mut *engine.policy.lock().map_err(|e| e.to_string())?, hash, event.sequence);
                    eprintln!("Clipora: ingest decision for external image: {:?}", decision);
                    if decision != IngestDecision::Process { return Ok(()); }
                    let frame_w = event.frame.bounds.width;
                    let frame_h = event.frame.bounds.height;
                    let outcome = history::ingest(&engine.root, Origin::External, event.frame, false, event.source.map(|s| s.exe_name))?;
                    let _ = app.emit_to("main", "capture-ingested", ());
                    let _ = app.emit_to("main", "capture-saved", ());
                    crate::shelf::notify_shelf(&app, &outcome);
                    let _ = app.state::<Engine>().last_event.lock().map(|mut le| *le = Some(format!("external image {}x{}", frame_w, frame_h)));
                    crate::log_diagnostic(&app, format!("external image {}x{} ingested", frame_w, frame_h));
                    Ok(())
                })();
                if let Err(error) = result { eprintln!("Clipora: {error}"); }
            });
        }).map_err(|e| e.to_string())?);
        Ok(())
    }
    pub fn stop(&self) -> AppResult<()> {
        let mut inner = self.inner.lock().map_err(|e| e.to_string())?;
        if let Some(monitor) = inner.take() { monitor.stop(); }
        Ok(())
    }
    pub fn is_running(&self) -> AppResult<bool> {
        Ok(self.inner.lock().map_err(|e| e.to_string())?.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clipora_core::{Clock, IngestDecision, IngestPolicy};
    use std::{sync::{Arc, atomic::{AtomicU64, Ordering}}, time::Duration};

    struct FakeClock(Arc<AtomicU64>);
    impl Clock for FakeClock {
        fn now(&self) -> Duration { Duration::from_millis(self.0.load(Ordering::Relaxed)) }
    }

    #[test]
    fn external_decisions_suppress_self_once_and_bursts_but_allow_later_copies() {
        let time = Arc::new(AtomicU64::new(0));
        let mut policy = IngestPolicy::new(FakeClock(time.clone()), Duration::from_secs(3), Duration::from_millis(750), 64);
        let hash = [1; 32];
        policy.register_self_write(hash);
        assert_eq!(decide_external(&mut policy, hash, 1), IngestDecision::SuppressSelfWrite);
        assert_eq!(decide_external(&mut policy, hash, 2), IngestDecision::Process);
        assert_eq!(decide_external(&mut policy, hash, 3), IngestDecision::SuppressBurstDuplicate);
        assert_eq!(decide_external(&mut policy, [2; 32], 4), IngestDecision::Process);
        time.store(751, Ordering::Relaxed);
        assert_eq!(decide_external(&mut policy, hash, 5), IngestDecision::Process);
    }
}
