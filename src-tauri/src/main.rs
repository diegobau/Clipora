#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod shelf;
mod history;
mod settings;
mod monitor;

use clipora_core::{Frame, Rect};
use history::{AppResult, Capture, Ingested};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::{Mutex, atomic::{AtomicBool, Ordering}}, time::Duration};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, RunEvent, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent, http::Response, menu::{Menu, MenuItem}, tray::TrayIconBuilder};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

struct Selection { frame: Frame, encoded: Vec<u8> }
#[derive(Default)]
struct PendingOpen(Option<String>);
impl PendingOpen {
    fn set(&mut self, id: String) { self.0 = Some(id); }
    fn take(&mut self) -> Option<String> { self.0.take() }
}
struct Engine {
    root: PathBuf,
    settings: Mutex<settings::Settings>,
    policy: Mutex<clipora_core::IngestPolicy<clipora_core::SystemClock>>,
    monitor: monitor::Monitor,
    busy: AtomicBool,
    selection: Mutex<Option<Selection>>,
    preview: Mutex<Option<Capture>>,
    shelf: Mutex<Vec<shelf::Item>>,
    shelf_hidden: Mutex<std::collections::HashSet<String>>,
    viewer_ids: Mutex<std::collections::HashSet<String>>,
    pending_open_capture: Mutex<PendingOpen>,
    shelf_full_override: AtomicBool,
    shelf_tasks: std::sync::mpsc::Sender<Box<dyn FnOnce() + Send>>,
    restore_main: AtomicBool,
    restore_settings: AtomicBool,
    diagnostic_logs: Mutex<Vec<String>>,
    last_event: Mutex<Option<String>>,
    last_error: Mutex<Option<String>>,
}

fn say(app: &AppHandle, error: impl std::fmt::Display) {
    eprintln!("Clipora: {error}");
    let _ = app.emit_to("main", "capture-error", error.to_string());
    if let Some(engine) = app.try_state::<Engine>() {
        let _ = engine.last_error.lock().map(|mut le| *le = Some(error.to_string()));
        let _ = engine.diagnostic_logs.lock().map(|mut logs| {
            logs.push(format!("[ERROR] {error}"));
            logs.truncate(200);
        });
    }
}

pub fn log_diagnostic(app: &AppHandle, message: impl Into<String>) {
    let message = message.into();
    eprintln!("Clipora: {message}");
    if let Some(engine) = app.try_state::<Engine>() {
        let _ = engine.diagnostic_logs.lock().map(|mut logs| {
            logs.push(format!("[INFO] {message}"));
            logs.truncate(200);
        });
    }
}

fn from(window: &WebviewWindow, label: &str) -> AppResult<()> {
    if window.label() == label { Ok(()) } else { Err("This operation is not available in this window".into()) }
}

fn window<'a>(app: &'a AppHandle, label: &str, path: &str) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    WebviewWindowBuilder::new(app, label, WebviewUrl::App(path.into())).title("Clipora")
}

fn show_main(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("main") {
        window.show()?;
        return window.set_focus();
    }
    let main = window(app, "main", "index.html").inner_size(880.0, 620.0).min_inner_size(400.0, 350.0).build()?;
    main.set_focus()
}

fn show_settings(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("settings") { window.show()?; return window.set_focus(); }
    window(app, "settings", "index.html?view=settings").title("Configuración — Clipora").inner_size(520.0, 640.0).build()?;
    Ok(())
}

#[derive(Clone, Serialize)]
struct ViewerOpen { id: String }
#[derive(Clone, Serialize)]
struct ViewerState { open: bool }

fn show_viewer(app: &AppHandle, source: &WebviewWindow, id: &str) -> tauri::Result<()> {
    if let Some(viewer) = app.get_webview_window("viewer") {
        viewer.emit("viewer-open", ViewerOpen { id: id.into() })?;
        viewer.set_always_on_top(true)?;
        viewer.show()?;
        if let Some(shelf) = app.get_webview_window("shelf") { shelf.set_always_on_top(shelf::shelf_always_on_top(true))?; }
        viewer.set_focus()?;
    } else {
        let path = format!("index.html?view=viewer&id={id}");
        let viewer = window(app, "viewer", &path).title("Visor — Clipora").always_on_top(true).visible(false).build()?;
        if let Some(monitor) = source.current_monitor()? {
            let area = monitor.work_area();
            let width = area.size.width.saturating_mul(4) / 5;
            let height = area.size.height.saturating_mul(4) / 5;
            viewer.set_size(PhysicalSize::new(width, height))?;
            viewer.set_position(PhysicalPosition::new(area.position.x + ((area.size.width - width) / 2) as i32, area.position.y + ((area.size.height - height) / 2) as i32))?;
        }
        viewer.show()?;
        if let Some(shelf) = app.get_webview_window("shelf") { shelf.set_always_on_top(shelf::shelf_always_on_top(true))?; }
        viewer.set_focus()?;
    }
    let _ = app.emit_to("shelf", "viewer-state", ViewerState { open: true });
    Ok(())
}

#[tauri::command]
async fn open_viewer(app: AppHandle, webview: WebviewWindow, id: String) -> AppResult<()> {
    from(&webview, "shelf")?;
    let engine = app.state::<Engine>();
    if history::asset_path(&engine.root, &id, false).is_none() || !shelf::authorized_shown(&engine, &id)? { return Err("This capture is not active".into()); }
    let inserted = engine.viewer_ids.lock().map_err(|e| e.to_string())?.insert(id.clone());
    if let Err(error) = show_viewer(&app, &webview, &id) {
        if inserted { engine.viewer_ids.lock().map_err(|e| e.to_string())?.remove(&id); }
        return Err(error.to_string());
    }
    Ok(())
}

#[tauri::command]
fn viewer_neighbors(app: AppHandle, webview: WebviewWindow, id: String) -> AppResult<Vec<String>> {
    from(&webview, "viewer")?;
    let engine = app.state::<Engine>();
    if !engine.viewer_ids.lock().map_err(|e| e.to_string())?.contains(&id) { return Err("This capture is not active".into()); }
    let days = engine.settings.lock().map_err(|e| e.to_string())?.shelf_history_days;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis().min(i64::MAX as u128) as i64;
    let ids: Vec<String> = history::list_shelf_history(&engine.root, days, now)?.into_iter().map(|capture| capture.id).collect();
    engine.viewer_ids.lock().map_err(|e| e.to_string())?.extend(ids.iter().cloned());
    Ok(ids)
}

#[tauri::command]
async fn open_settings(app: AppHandle, webview: WebviewWindow) -> AppResult<()> {
    from(&webview, "main")?;
    show_settings(&app).map_err(|e| e.to_string())
}

fn from_main_or_settings(window: &WebviewWindow) -> AppResult<()> {
    if matches!(window.label(), "main" | "settings") { Ok(()) } else { Err("This operation is not available in this window".into()) }
}

fn from_capture_window(app: &AppHandle, webview: &WebviewWindow, id: &str) -> AppResult<()> {
    match webview.label() {
        "main" | "shelf" => Ok(()),
        "viewer" if app.state::<Engine>().viewer_ids.lock().map_err(|e| e.to_string())?.contains(id) => Ok(()),
        _ => Err("This operation is not available in this window".into()),
    }
}

fn close(app: &AppHandle, label: &str) {
    if let Some(window) = app.get_webview_window(label) { let _ = window.destroy(); }
}

fn release_selector(app: &AppHandle) {
    let engine = app.state::<Engine>();
    *engine.selection.lock().unwrap() = None;
    close(app, "selector");
    if engine.restore_main.swap(false, Ordering::AcqRel) {
        if let Some(main) = app.get_webview_window("main") { let _ = main.show(); }
    }
    if engine.restore_settings.swap(false, Ordering::AcqRel) {
        if let Some(settings) = app.get_webview_window("settings") { let _ = settings.show(); }
    }
    engine.busy.store(false, Ordering::Release);
}

async fn begin_capture(app: AppHandle) -> AppResult<()> {
    let engine = app.state::<Engine>();
    if engine.busy.swap(true, Ordering::AcqRel) { return Err("A capture is already active".into()); }
    let result = async {
        close(&app, "preview");
        if let Some(main) = app.get_webview_window("main") {
            if main.is_visible().map_err(|e| e.to_string())? {
                main.hide().map_err(|e| e.to_string())?;
                engine.restore_main.store(true, Ordering::Release);
            }
        }
        if let Some(settings) = app.get_webview_window("settings") {
            if settings.is_visible().map_err(|e| e.to_string())? {
                settings.hide().map_err(|e| e.to_string())?;
                engine.restore_settings.store(true, Ordering::Release);
            }
        }
        let selection = tauri::async_runtime::spawn_blocking(|| {
            // Give the desktop compositor a chance to present after hiding our windows.
            std::thread::sleep(Duration::from_millis(80));
            let frame = clipora_platform::snapshot().map_err(|e| e.to_string())?;
            let encoded = history::png(&frame)?;
            Ok::<_, String>(Selection { frame, encoded })
        }).await.map_err(|e| e.to_string())??;
        let bounds = selection.frame.bounds;
        *engine.selection.lock().unwrap() = Some(selection);
        let overlay = window(&app, "selector", "index.html?view=selector")
            .decorations(false).shadow(false).resizable(false).skip_taskbar(true)
            .always_on_top(true).visible(false).build().map_err(|e| e.to_string())?;
        overlay.set_position(PhysicalPosition::new(bounds.x, bounds.y)).map_err(|e| e.to_string())?;
        overlay.set_size(PhysicalSize::new(bounds.width, bounds.height)).map_err(|e| e.to_string())?;
        overlay.show().map_err(|e| e.to_string())?;
        overlay.set_focus().map_err(|e| e.to_string())?;
        Ok(())
    }.await;
    if result.is_err() { release_selector(&app); }
    result
}

#[tauri::command]
async fn start_capture(app: AppHandle, webview: WebviewWindow) -> AppResult<()> {
    from_main_or_settings(&webview)?;
    begin_capture(app).await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MonitorState { consent: Option<bool>, paused: bool, running: bool }

#[tauri::command]
fn get_monitor_state(app: AppHandle, webview: WebviewWindow) -> AppResult<MonitorState> {
    from_main_or_settings(&webview)?;
    let engine = app.state::<Engine>();
    let settings = engine.settings.lock().map_err(|e| e.to_string())?;
    Ok(MonitorState { consent: settings.monitor_consent, paused: settings.monitor_paused, running: engine.monitor.is_running()? })
}

#[tauri::command]
fn set_monitor_consent(app: AppHandle, webview: WebviewWindow, granted: bool) -> AppResult<()> {
    from_main_or_settings(&webview)?;
    let engine = app.state::<Engine>();
    let mut current = engine.settings.lock().map_err(|e| e.to_string())?;
    let mut next = current.clone();
    next.monitor_consent = Some(granted);
    settings::save(&engine.root, &next)?;
    *current = next;
    if settings::should_start_monitor(&current) { engine.monitor.start(&app) } else { engine.monitor.stop() }
}

#[tauri::command]
fn set_monitor_paused(app: AppHandle, webview: WebviewWindow, paused: bool) -> AppResult<()> {
    from_main_or_settings(&webview)?;
    let engine = app.state::<Engine>();
    let mut current = engine.settings.lock().map_err(|e| e.to_string())?;
    let mut next = current.clone();
    next.monitor_paused = paused;
    settings::save(&engine.root, &next)?;
    *current = next;
    if settings::should_start_monitor(&current) { engine.monitor.start(&app) } else { engine.monitor.stop() }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ShelfSettings {
    shelf_style: settings::ShelfStyle, shelf_position: settings::ShelfPosition,
    shelf_full_position: settings::ShelfPosition, shelf_full_offset_px: u32, shelf_history_days: u32,
    shelf_monitor: Option<String>, shelf_thumbnail_size: u32, shelf_max_visible: usize,
    shelf_duration_seconds: u64, shelf_persist_indefinitely: bool,
    shelf_animation: settings::AnimationIntensity, shelf_opacity: f32,
    shelf_autohide: bool, theme: settings::Theme, copy_on_capture: bool,
    allow_shelf_capture: bool, shelf_hotkey: Option<String>, shelf_hotkey_error: Option<String>,
}

#[tauri::command]
fn get_shelf_settings(app: AppHandle, webview: WebviewWindow) -> AppResult<ShelfSettings> {
    from_main_or_settings(&webview)?;
    let engine = app.state::<Engine>();
    let s = engine.settings.lock().map_err(|e| e.to_string())?;
    Ok(ShelfSettings { shelf_style: s.shelf_style.clone(), shelf_position: s.shelf_position.clone(), shelf_full_position: s.shelf_full_position.clone(), shelf_full_offset_px: s.shelf_full_offset_px, shelf_history_days: s.shelf_history_days, shelf_monitor: s.shelf_monitor.clone(), shelf_thumbnail_size: s.shelf_thumbnail_size, shelf_max_visible: s.shelf_max_visible, shelf_duration_seconds: s.shelf_duration_seconds, shelf_persist_indefinitely: s.shelf_persist_indefinitely, shelf_animation: s.shelf_animation.clone(), shelf_opacity: s.shelf_opacity, shelf_autohide: s.shelf_autohide, theme: s.theme.clone(), copy_on_capture: s.copy_on_capture, allow_shelf_capture: s.allow_shelf_capture, shelf_hotkey: s.shelf_hotkey.clone(), shelf_hotkey_error: app.try_state::<ShelfHotkeyError>().and_then(|error| error.0.lock().ok().and_then(|value| value.clone())) })
}

#[tauri::command]
fn set_shelf_setting(app: AppHandle, webview: WebviewWindow, key: String, value: String) -> AppResult<()> {
    from_main_or_settings(&webview)?;
    let engine = app.state::<Engine>();
    let mut current = engine.settings.lock().map_err(|e| e.to_string())?;
    let mut next = current.clone();
    macro_rules! parse { ($ty:ty) => { serde_json::from_str::<$ty>(&value).map_err(|e| e.to_string())? }; }
    match key.as_str() {
        "shelfStyle" => next.shelf_style = serde_json::from_value(value.into()).map_err(|e| e.to_string())?,
        "shelfPosition" => next.shelf_position = serde_json::from_value(value.into()).map_err(|e| e.to_string())?,
        "shelfFullPosition" => next.shelf_full_position = serde_json::from_value(value.into()).map_err(|e| e.to_string())?,
        "shelfFullOffsetPx" => { let offset = parse!(u32); if offset > 400 { return Err("Offset must be between 0 and 400".into()); } next.shelf_full_offset_px = offset; },
        "shelfHistoryDays" => { let days = parse!(u32); if ![0, 1, 3, 7, 30, 90].contains(&days) { return Err("Invalid history period".into()); } next.shelf_history_days = days; },
        "shelfMonitor" => next.shelf_monitor = parse!(Option<String>),
        "shelfHotkey" => { next.shelf_hotkey = parse!(Option<String>); settings::validate_shelf_hotkey(next.shelf_hotkey.as_deref())?; },
        "shelfThumbnailSize" => next.shelf_thumbnail_size = parse!(u32),
        "shelfMaxVisible" => { let count = parse!(usize); if !(1..=3).contains(&count) { return Err("Maximum visible must be between 1 and 3".into()); } next.shelf_max_visible = count; },
        "shelfDurationSeconds" => { let seconds = parse!(u64); if !(1..=3600).contains(&seconds) { return Err("Duration must be between 1 and 3600 seconds".into()); } next.shelf_duration_seconds = seconds; },
        "shelfPersistIndefinitely" => next.shelf_persist_indefinitely = parse!(bool),
        "shelfAnimation" => next.shelf_animation = serde_json::from_value(value.into()).map_err(|e| e.to_string())?,
        "shelfOpacity" => { let opacity = parse!(f32); if !(0.1..=1.0).contains(&opacity) { return Err("Opacity must be between 0.1 and 1".into()); } next.shelf_opacity = opacity; },
        "shelfAutohide" => next.shelf_autohide = parse!(bool),
        "copyOnCapture" => next.copy_on_capture = parse!(bool),
        "allowShelfCapture" => next.allow_shelf_capture = parse!(bool),
        "theme" => next.theme = serde_json::from_value(value.into()).map_err(|e| e.to_string())?,
        _ => return Err("Unknown shelf setting".into()),
    }
    if key == "shelfHotkey" {
        let old = settings::validate_shelf_hotkey(current.shelf_hotkey.as_deref()).ok().flatten();
        let new = settings::validate_shelf_hotkey(next.shelf_hotkey.as_deref())?;
        let old_registered = old.filter(|shortcut| app.global_shortcut().is_registered(*shortcut));
        if old_registered != new {
            if let Some(shortcut) = new { app.global_shortcut().register(shortcut).map_err(|e| format!("No se pudo registrar el atajo: {e}"))?; }
            if let Some(shortcut) = old_registered {
                if let Err(error) = app.global_shortcut().unregister(shortcut) {
                    if let Some(new) = new { let _ = app.global_shortcut().unregister(new); }
                    return Err(format!("No se pudo cambiar el atajo: {error}"));
                }
            }
            if let Err(error) = settings::save(&engine.root, &next) {
                if let Some(new) = new { let _ = app.global_shortcut().unregister(new); }
                if let Some(old) = old_registered { if let Err(restore) = app.global_shortcut().register(old) { return Err(format!("{error}; no se pudo restablecer el atajo anterior: {restore}")); } }
                return Err(error);
            }
        } else { settings::save(&engine.root, &next)?; }
        if let Some(error) = app.try_state::<ShelfHotkeyError>() { if let Ok(mut error) = error.0.lock() { *error = None; } }
    } else { settings::save(&engine.root, &next)?; }
    *current = next;
    let theme = current.theme.clone();
    drop(current);
    if key == "shelfStyle" { shelf::reset_full_override(&engine.shelf_full_override); }
    if key == "theme" { let _ = app.emit_to("main", "theme-changed", &theme); let _ = app.emit_to("settings", "theme-changed", &theme); }
    if matches!(key.as_str(), "shelfPosition" | "shelfFullPosition" | "shelfFullOffsetPx") { shelf::reposition(&app)?; }
    if matches!(key.as_str(), "shelfStyle" | "shelfHistoryDays" | "shelfMaxVisible" | "shelfDurationSeconds" | "shelfPersistIndefinitely" | "shelfOpacity" | "shelfAnimation" | "allowShelfCapture") { shelf::settings_changed(&app)?; }
    Ok(())
}

#[derive(Serialize)]
struct Size { width: u32, height: u32 }

#[tauri::command]
fn selection_info(app: AppHandle, webview: WebviewWindow) -> AppResult<Size> {
    from(&webview, "selector")?;
    let engine = app.state::<Engine>();
    let selection = engine.selection.lock().unwrap();
    let bounds = selection.as_ref().ok_or("No active selection")?.frame.bounds;
    Ok(Size { width: bounds.width, height: bounds.height })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Offset { x: u32, y: u32, width: u32, height: u32 }

fn screen_rect(bounds: Rect, selection: Offset) -> AppResult<Rect> {
    fn add(origin: i32, offset: u32) -> AppResult<i32> {
        i32::try_from(i64::from(origin) + i64::from(offset)).map_err(|_| "Selection is out of bounds".into())
    }
    if selection.width == 0 || selection.height == 0
        || selection.x.checked_add(selection.width).is_none_or(|end| end > bounds.width)
        || selection.y.checked_add(selection.height).is_none_or(|end| end > bounds.height) {
        return Err("Selection is out of bounds".into());
    }
    Ok(Rect { x: add(bounds.x, selection.x)?, y: add(bounds.y, selection.y)?, width: selection.width, height: selection.height })
}

#[tauri::command]
async fn finish_selection(app: AppHandle, webview: WebviewWindow, selection: Offset) -> AppResult<()> {
    from(&webview, "selector")?;
    let engine = app.state::<Engine>();
    let (frame, rect) = {
        let mut active = engine.selection.lock().unwrap();
        let frame = &active.as_ref().ok_or("No active selection")?.frame;
        let rect = screen_rect(frame.bounds, selection)?;
        (active.take().unwrap().frame, rect)
    };
    close(&app, "selector");
    let root = engine.root.clone();
    let copy_on_capture = engine.settings.lock().map_err(|e| e.to_string())?.copy_on_capture;
    let worker_app = app.clone();
    let saved = tauri::async_runtime::spawn_blocking(move || {
        let image = frame.crop(rect).map_err(|e| e.to_string())?;
        // A failed copy must not lose the capture, so the copy error is reported separately.
        let copy_error = if copy_on_capture { write_clipboard(&worker_app, &image).err() } else { None };
        let copied = copy_on_capture && copy_error.is_none();
        let outcome = history::ingest(&root, clipora_core::Origin::Own, image, copied, None).map_err(|error| format!("Could not save capture: {error}"))?;
        Ok::<_, String>((outcome, copy_error))
    }).await.map_err(|e| e.to_string()).and_then(|result| result);
    release_selector(&app);
    let (outcome, copy_error) = saved.inspect_err(|e| say(&app, e))?;
    if let Some(error) = copy_error { say(&app, format!("Capture saved; {error}")); }
    let capture = match outcome { Ingested::Created(c) => c, Ingested::Reused(c) => c };
    let capture_id = capture.id.clone();
    let capture_w = capture.width;
    let capture_h = capture.height;
    let _ = app.emit_to("main", "capture-saved", ());
    shelf::notify_shelf(&app, &Ingested::Created(capture));
    let _ = engine.last_event.lock().map(|mut le| *le = Some(format!("own capture {} ({}x{})", capture_id, capture_w, capture_h)));
    log_diagnostic(&app, format!("own capture {} ({}x{}) added to shelf", capture_id, capture_w, capture_h));
    Ok(())
}

#[allow(dead_code)]
fn show_preview(app: &AppHandle, capture: Capture) -> tauri::Result<()> {
    *app.state::<Engine>().preview.lock().unwrap() = Some(capture);
    let preview = window(app, "preview", "index.html?view=preview").decorations(false)
        .resizable(false).always_on_top(true).skip_taskbar(true).focused(false)
        .visible(false).inner_size(300.0, 284.0).build()?;
    let cursor = app.cursor_position()?;
    if let Some(monitor) = app.monitor_from_point(cursor.x, cursor.y)? {
        let area = monitor.work_area();
        let size = preview.outer_size()?;
        preview.set_position(PhysicalPosition::new(
            area.position.x + area.size.width.saturating_sub(size.width.saturating_add(16)) as i32,
            area.position.y + area.size.height.saturating_sub(size.height.saturating_add(16)) as i32,
        ))?;
    }
    preview.show()?;
    Ok(())
}

#[tauri::command]
async fn cancel_selection(app: AppHandle, webview: WebviewWindow) -> AppResult<()> {
    from(&webview, "selector")?;
    release_selector(&app);
    Ok(())
}

#[tauri::command]
async fn list_captures(app: AppHandle, webview: WebviewWindow) -> AppResult<Vec<Capture>> {
    from(&webview, "main")?;
    let root = app.state::<Engine>().root.clone();
    tauri::async_runtime::spawn_blocking(move || history::list(&root)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn preview_capture(app: AppHandle, webview: WebviewWindow) -> AppResult<Capture> {
    from(&webview, "preview")?;
    app.state::<Engine>().preview.lock().unwrap().clone().ok_or("No preview is active".into())
}

#[tauri::command]
async fn dismiss_preview(app: AppHandle, webview: WebviewWindow) -> AppResult<()> {
    from(&webview, "preview")?;
    close(&app, "preview");
    Ok(())
}

#[tauri::command]
async fn drag_capture(app: AppHandle, webview: WebviewWindow, id: String) -> AppResult<()> {
    match webview.label() {
        "preview" => if preview_capture(app.clone(), webview.clone())?.id != id { return Err("This capture is not active".into()); },
        "shelf" => if !shelf::authorized_current(&app.state::<Engine>(), &id)? { return Err("This capture is not active".into()); },
        _ => return Err("This operation is not available in this window".into()),
    }
    #[cfg(windows)] {
        let engine = app.state::<Engine>();
        let path = history::asset_path(&engine.root, &id, false).filter(|p| p.is_file()).ok_or("Capture file unavailable")?;
        let thumb = history::asset_path(&engine.root, &id, true).ok_or("Capture preview unavailable")?;
        let png_bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let (tx, rx) = std::sync::mpsc::channel();
        app.run_on_main_thread(move || {
            // Use the operating system's temporary directory for the drag-only copy.
            // The file is kept after the drop so targets that read it asynchronously
            // can still consume it; a scheduled cleanup removes it after 60 seconds.
            let temp_dir = std::env::temp_dir();
            let path = match clipora_platform::drag::prepare_drag_file(&temp_dir, &png_bytes) {
                Ok(path) => path,
                Err(error) => { let _ = tx.send(Err(error.to_string())); return; }
            };
            let finished = tx.clone();
            let finished_path = path.clone();
            if let Err(error) = drag::start_drag(&webview, drag::DragItem::Files(vec![path.clone()]), drag::Image::File(thumb),
                move |result, _| {
                    // Deferred cleanup: give external apps time to read the PNG after drop.
                    clipora_platform::drag::schedule_drag_cleanup(finished_path.clone(), clipora_platform::drag::DEFAULT_CLEANUP_DELAY_SECONDS);
                    let _ = finished.send(match result {
                        drag::DragResult::Dropped => Ok(()),
                        drag::DragResult::Cancel => Err("Drag cancelled".into()),
                    });
                }, drag::Options::default()) {
                clipora_platform::drag::delete_drag_file(&path);
                let _ = tx.send(Err(error.to_string()));
            }
        }).map_err(|e| e.to_string())?;
        tauri::async_runtime::spawn_blocking(move || rx.recv().map_err(|e| e.to_string()).and_then(|r| r)).await.map_err(|e| e.to_string())?
    }
    #[cfg(not(windows))] Err("Native drag is not supported on this platform".into())
}

fn image_for(app: &AppHandle, label: &str, key: &str) -> Option<Vec<u8>> {
    let engine = app.try_state::<Engine>()?;
    if label == "selector" && key == "snapshot" {
        return engine.selection.lock().ok()?.as_ref().map(|selection| selection.encoded.clone());
    }
    let (id, thumb) = key.strip_prefix("thumb-").map_or((key, false), |id| (id, true));
    match label {
        "main" => (),
        "preview" if thumb && engine.preview.lock().ok()?.as_ref()?.id == id => (),
        "shelf" if shelf::authorized_current(&engine, key).ok()? => (),
        "viewer" if shelf::viewer_authorized_asset(label, &*engine.viewer_ids.lock().ok()?, key) => (),
        _ => return None,
    }
    std::fs::read(history::asset_path(&engine.root, id, thumb)?).ok()
}

fn data_root(default: PathBuf, override_dir: Option<std::ffi::OsString>) -> PathBuf {
    override_dir.filter(|value| !value.is_empty()).map(PathBuf::from).unwrap_or(default)
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // An explicit data directory keeps isolated runs away from the normal capture history.
    let override_dir = std::env::var_os("CLIPORA_DATA_DIR");
    let default = if override_dir.as_ref().is_some_and(|value| !value.is_empty()) { PathBuf::new() } else { app.path().app_local_data_dir()?.join("captures") };
    let root = data_root(default, override_dir);
    // Clean up drag temp files abandoned by previous sessions (older than 1 hour).
    if let Err(e) = clipora_platform::drag::cleanup_abandoned_drag_files(&root, clipora_platform::drag::ABANDONED_MAX_AGE_SECONDS) {
        eprintln!("Clipora: could not clean up abandoned drag files: {e}");
    }
    let settings = settings::load(&root);
    let start_monitor = settings::should_start_monitor(&settings);
    let (shelf_tasks, tasks) = std::sync::mpsc::channel::<Box<dyn FnOnce() + Send>>();
    std::thread::spawn(move || { for task in tasks { task(); } });
    app.manage(Engine { root: root.clone(), shelf_tasks, settings: Mutex::new(settings), policy: Mutex::new(clipora_core::IngestPolicy::new(clipora_core::SystemClock::default(), Duration::from_secs(3), Duration::from_millis(750), 64)), monitor: monitor::Monitor::new(), busy: AtomicBool::new(false), selection: Mutex::new(None), preview: Mutex::new(None), shelf: Mutex::new(Vec::new()), shelf_hidden: Mutex::new(std::collections::HashSet::new()), viewer_ids: Mutex::new(std::collections::HashSet::new()), pending_open_capture: Mutex::new(PendingOpen::default()), shelf_full_override: AtomicBool::new(false), restore_main: AtomicBool::new(false), restore_settings: AtomicBool::new(false), diagnostic_logs: Mutex::new(Vec::new()), last_event: Mutex::new(None), last_error: Mutex::new(None) });
    let settings = settings::load(&root);
    let monitor_paused = settings.monitor_paused;
    let autostart_enabled = clipora_platform::autostart::is_autostart_enabled().unwrap_or(false);
    let pause_label = if monitor_paused { "Reanudar monitorización" } else { "Pausar monitorización" };
    let autostart_label = if autostart_enabled { "Iniciar con el sistema" } else { "Iniciar con el sistema" };
    let open = MenuItem::with_id(app, "open", "Abrir Clipora", true, None::<&str>)?;
    let capture = MenuItem::with_id(app, "capture", "Realizar captura", true, None::<&str>)?;
    let recent = MenuItem::with_id(app, "recent", "Mostrar capturas recientes", true, None::<&str>)?;
    let clipboard = MenuItem::with_id(app, "clipboard", "Abrir portapapeles", true, None::<&str>)?;
    let clothesline = MenuItem::with_id(app, "clothesline", "Mostrar tendedero", true, None::<&str>)?;
    let hide_clothesline = MenuItem::with_id(app, "hide_clothesline", "Ocultar tendedero", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", pause_label, true, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, "settings", "Configuración", true, None::<&str>)?;
    let autostart = MenuItem::with_id(app, "autostart", autostart_label, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Salir completamente", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &capture, &recent, &clipboard, &clothesline, &hide_clothesline, &pause, &settings_item, &autostart, &quit])?;
    TrayIconBuilder::new().icon(app.default_window_icon().ok_or("Missing Clipora icon")?.clone())
        .menu(&menu).tooltip("Clipora").show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" | "recent" | "clipboard" => { let app = app.clone(); tauri::async_runtime::spawn(async move { if let Err(e) = show_main(&app) { say(&app, e); } }); },
            "capture" => capture_in_background(app),
            "clothesline" => if let Err(e) = shelf::open(app) { say(app, e); },
            "hide_clothesline" => if let Err(e) = shelf::dismiss(app) { say(app, e); },
            "pause" => {
                let engine = app.state::<Engine>();
                let next_paused = !engine.settings.lock().unwrap().monitor_paused;
                {
                    let mut s = engine.settings.lock().unwrap();
                    s.monitor_paused = next_paused;
                    let should_start = s.monitor_consent == Some(true) && !next_paused;
                    let _ = settings::save(&engine.root, &s);
                    drop(s);
                    if should_start { let _ = engine.monitor.start(app); } else { engine.monitor.stop(); }
                }
            }
            "settings" => { let app = app.clone(); tauri::async_runtime::spawn(async move { if let Err(e) = show_settings(&app) { say(&app, e); } }); },
            "autostart" => {
                let enabled = !clipora_platform::autostart::is_autostart_enabled().unwrap_or(false);
                if let Err(e) = clipora_platform::autostart::set_autostart(enabled) { say(app, e); }
            }
            "quit" => app.exit(0),
            _ => (),
        }).build(app)?;
    show_main(app.handle())?;
    if start_monitor { app.state::<Engine>().monitor.start(app.handle()).map_err(std::io::Error::other)?; }
    if let Err(error) = app.global_shortcut().register(Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Digit4)) {
        app.manage(HotkeyError(format!("Ctrl+Shift+4 unavailable: {error}. Use the tray or Capture button.")));
    }
    let shelf_error = match settings::validate_shelf_hotkey(settings.shelf_hotkey.as_deref()) {
        Ok(Some(shortcut)) => app.global_shortcut().register(shortcut).err().map(|e| format!("No se pudo registrar el atajo del tendedero: {e}")),
        Ok(None) => None,
        Err(error) => Some(error),
    };
    app.manage(ShelfHotkeyError(Mutex::new(shelf_error)));
    Ok(())
}

struct HotkeyError(String);
struct ShelfHotkeyError(Mutex<Option<String>>);

#[tauri::command]
fn hotkey_error(app: AppHandle, webview: WebviewWindow) -> AppResult<Option<String>> {
    from_main_or_settings(&webview)?;
    Ok(app.try_state::<HotkeyError>().map(|state| state.0.clone()))
}

fn capture_in_background(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move { if let Err(e) = begin_capture(app.clone()).await { say(&app, e); } });
}

#[tauri::command]
fn delete_capture(app: AppHandle, webview: WebviewWindow, id: String) -> AppResult<()> {
    from_capture_window(&app, &webview, &id)?;
    let root = app.state::<Engine>().root.clone();
    history::delete(&root, &id).map_err(|e| format!("Could not delete capture {id}: {e}"))?;
    app.state::<Engine>().viewer_ids.lock().map_err(|e| e.to_string())?.remove(&id);
    shelf::remove_capture(&app, id)?;
    let _ = app.emit_to("main", "capture-saved", ());
    Ok(())
}

#[tauri::command]
fn get_autostart(_app: AppHandle, webview: WebviewWindow) -> AppResult<bool> {
    from(&webview, "settings")?;
    clipora_platform::autostart::is_autostart_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
fn set_autostart(_app: AppHandle, webview: WebviewWindow, enabled: bool) -> AppResult<()> {
    from(&webview, "settings")?;
    clipora_platform::autostart::set_autostart(enabled).map_err(|e| e.to_string())
}

#[tauri::command]
fn copy_capture_to_clipboard(app: AppHandle, webview: WebviewWindow, id: String) -> AppResult<()> {
    from_capture_window(&app, &webview, &id)?;
    let engine = app.state::<Engine>();
    history::get(&engine.root, &id)?;
    let path = history::asset_path(&engine.root, &id, false).ok_or("Invalid capture ID")?;
    let bytes = std::fs::read(&path).map_err(|e| format!("Could not read capture file: {e}"))?;
    let image = image::ImageReader::new(std::io::Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(|e| format!("Cannot decode image format: {e}"))?
        .decode()
        .map_err(|e| format!("Cannot decode image: {e}"))?
        .into_rgba8();
    let (width, height) = image.dimensions();
    let frame = clipora_core::Frame {
        bounds: clipora_core::Rect { x: 0, y: 0, width, height },
        rgba: image.into_raw(),
    };
    write_clipboard(&app, &frame)
}

/// Puts a frame on the Windows clipboard. The write is registered first so the monitor
/// recognises it as our own and does not ingest it again.
fn write_clipboard(app: &AppHandle, frame: &Frame) -> AppResult<()> {
    app.state::<Engine>().policy.lock().map_err(|e| e.to_string())?.register_self_write(clipora_core::content_hash(frame));
    clipora_platform::copy_image(frame).map_err(|e| format!("Could not copy to clipboard: {e}"))
}

#[tauri::command]
fn save_capture(app: AppHandle, webview: WebviewWindow, id: String) -> AppResult<String> {
    from_capture_window(&app, &webview, &id)?;
    let pictures = app.path().picture_dir().map_err(|e| e.to_string())?;
    Ok(history::save_copy(&app.state::<Engine>().root, &pictures, &id)?.to_string_lossy().into_owned())
}

#[tauri::command]
async fn open_capture_in_main(app: AppHandle, webview: WebviewWindow, id: String) -> AppResult<()> {
    from_capture_window(&app, &webview, &id)?;
    history::get(&app.state::<Engine>().root, &id)?;
    if let Some(viewer) = app.get_webview_window("viewer") { viewer.set_always_on_top(false).map_err(|e| e.to_string())?; }
    app.state::<Engine>().pending_open_capture.lock().map_err(|e| e.to_string())?.set(id);
    show_main(&app).map_err(|e| e.to_string())?;
    app.emit_to("main", "open-capture", ()).map_err(|e| e.to_string())
}

#[tauri::command]
fn take_pending_open_capture(app: AppHandle, webview: WebviewWindow) -> AppResult<Option<Capture>> {
    from(&webview, "main")?;
    let engine = app.state::<Engine>();
    let id = engine.pending_open_capture.lock().map_err(|e| e.to_string())?.take();
    id.map(|id| history::get(&engine.root, &id)).transpose()
}

#[tauri::command]
fn shelf_show_capture(app: AppHandle, webview: WebviewWindow, id: String) -> AppResult<()> {
    from(&webview, "main")?;
    let capture = history::get(&app.state::<Engine>().root, &id)?;
    shelf::notify_shelf(&app, &Ingested::Reused(capture));
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DiagnosticInfo {
    version: String,
    commit: String,
    monitor_running: bool,
    monitor_consent: Option<bool>,
    monitor_paused: bool,
    last_event: Option<String>,
    last_error: Option<String>,
    diagnostic_logs: Vec<String>,
    shelf_items: usize,
    shelf_visible: usize,
}

#[tauri::command]
fn get_diagnostics(app: AppHandle, webview: WebviewWindow) -> AppResult<DiagnosticInfo> {
    if webview.label() == "viewer" { return Err("This operation is not available in this window".into()); }
    let engine = app.state::<Engine>();
    let settings = engine.settings.lock().map_err(|e| e.to_string())?;
    let shelf = engine.shelf.lock().map_err(|e| e.to_string())?;
    Ok(DiagnosticInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        commit: option_env!("GIT_COMMIT_HASH").unwrap_or("unknown").to_string(),
        monitor_running: engine.monitor.is_running()?,
        monitor_consent: settings.monitor_consent,
        monitor_paused: settings.monitor_paused,
        last_event: engine.last_event.lock().map_err(|e| e.to_string())?.clone(),
        last_error: engine.last_error.lock().map_err(|e| e.to_string())?.clone(),
        diagnostic_logs: engine.diagnostic_logs.lock().map_err(|e| e.to_string())?.clone(),
        shelf_items: shelf.len(),
        shelf_visible: shelf.iter().filter(|i| i.pinned).chain(shelf.iter().filter(|i| !i.pinned)).take(3).count(),
    })
}

#[tauri::command]
fn show_test_thumbnail(app: AppHandle, webview: WebviewWindow) -> AppResult<()> {
    from_main_or_settings(&webview)?;
    log_diagnostic(&app, "show_test_thumbnail requested");
    let root = app.state::<Engine>().root.clone();
    // Use the latest capture if available, otherwise create a diagnostic 1x1 red PNG.
    let capture = history::list(&root).map_err(|e| e.to_string())?.into_iter().next();
    if let Some(capture) = capture {
        log_diagnostic(&app, format!("test thumbnail using existing capture {}", capture.id));
        crate::shelf::notify_shelf(&app, &history::Ingested::Created(capture));
        return Ok(());
    }
    // Create a diagnostic frame.
    let frame = clipora_core::Frame {
        bounds: clipora_core::Rect { x: 0, y: 0, width: 64, height: 48 },
        rgba: std::iter::repeat(255).take(64 * 48 * 4).collect(),
    };
    let copied = write_clipboard(&app, &frame).is_ok();
    let result = history::ingest(&root, clipora_core::Origin::Own, frame, copied, None)?;
    let capture_id = match &result { Ingested::Created(c) | Ingested::Reused(c) => c.id.clone() };
    log_diagnostic(&app, format!("test thumbnail created as capture {}", capture_id));
    crate::shelf::notify_shelf(&app, &result);
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().with_handler(|app, shortcut, event| {
            if event.state() == ShortcutState::Pressed {
                if *shortcut == Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Digit4) { capture_in_background(app); }
                else if let Err(error) = shelf::toggle(app) { say(app, error); }
            }
        }).build())
        .register_uri_scheme_protocol("clipora", |ctx, request| {
            let key = request.uri().path().trim_start_matches('/');
            if request.method() == "GET" {
                if let Some(bytes) = image_for(ctx.app_handle(), ctx.webview_label(), key) {
                    return Response::builder().header("Content-Type", "image/png").header("Cache-Control", "no-store").body(bytes).unwrap();
                }
            }
            Response::builder().status(404).body(Vec::new()).unwrap()
        })
        .setup(setup)
        .on_window_event(|window, event| {
            if window.label() == "shelf" && matches!(event, WindowEvent::Destroyed) {
                shelf::reset_full_override(&window.app_handle().state::<Engine>().shelf_full_override);
            }
            if window.label() == "viewer" && matches!(event, WindowEvent::Destroyed) {
                if let Ok(mut ids) = window.app_handle().state::<Engine>().viewer_ids.lock() { ids.clear(); }
                if let Some(shelf) = window.app_handle().get_webview_window("shelf") {
                    if let Err(error) = shelf.set_always_on_top(shelf::shelf_always_on_top(false)) { say(window.app_handle(), error.to_string()); }
                }
                let _ = window.app_handle().emit_to("shelf", "viewer-state", ViewerState { open: false });
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "selector" {
                    api.prevent_close();
                    let app = window.app_handle().clone();
                    tauri::async_runtime::spawn(async move { release_selector(&app); });
                }
            }
        })
        .invoke_handler(tauri::generate_handler![open_settings, open_viewer, viewer_neighbors, start_capture, selection_info, finish_selection, cancel_selection,
            list_captures, preview_capture, dismiss_preview, drag_capture, hotkey_error,
            get_monitor_state, set_monitor_consent, set_monitor_paused, get_shelf_settings, set_shelf_setting,
            shelf::open_shelf, shelf::shelf_dismiss, shelf::shelf_state, shelf::shelf_close, shelf::shelf_close_all, shelf::shelf_toggle_pin, shelf::shelf_resize,
            delete_capture, get_autostart, set_autostart, get_diagnostics, show_test_thumbnail, copy_capture_to_clipboard, save_capture, open_capture_in_main, take_pending_open_capture, shelf_show_capture])
        .build(tauri::generate_context!()).expect("Could not start Clipora")
        .run(|app, event| {
            match event {
                RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
                RunEvent::Exit => if let Err(error) = app.state::<Engine>().monitor.stop() { eprintln!("Clipora: {error}"); },
                _ => (),
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pending_open_is_taken_once_and_latest_request_wins() {
        let mut pending = PendingOpen::default();
        assert_eq!(pending.take(), None);
        pending.set("first".into());
        pending.set("second".into());
        assert_eq!(pending.take().as_deref(), Some("second"));
        assert_eq!(pending.take(), None);
    }
    #[test]
    fn data_dir_override_uses_nonempty_value_or_default() {
        let default = PathBuf::from("default/captures");
        assert_eq!(data_root(default.clone(), None), default);
        assert_eq!(data_root(default.clone(), Some(std::ffi::OsString::new())), default);
        assert_eq!(data_root(default, Some(std::ffi::OsString::from("custom"))), PathBuf::from("custom"));
    }
    #[test]
    fn converts_local_selection_without_losing_negative_desktop_origin() {
        let bounds = Rect { x: -1280, y: -100, width: 3200, height: 1180 };
        let rect = screen_rect(bounds, Offset { x: 1279, y: 4, width: 2, height: 2 }).unwrap();
        assert_eq!((rect.x, rect.y, rect.width, rect.height), (-1, -96, 2, 2));
        assert!(screen_rect(bounds, Offset { x: 3199, y: 0, width: 2, height: 1 }).is_err());
    }
}
