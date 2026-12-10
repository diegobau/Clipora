#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod shelf;
mod history;
mod settings;
mod monitor;

use clipora_core::{Frame, Rect};
use history::{AppResult, Capture};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::{Mutex, atomic::{AtomicBool, Ordering}}, time::Duration};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, RunEvent, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent, http::Response, menu::{Menu, MenuItem}, tray::TrayIconBuilder};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

struct Selection { frame: Frame, encoded: Vec<u8> }
struct Engine {
    root: PathBuf,
    settings: Mutex<settings::Settings>,
    policy: Mutex<clipora_core::IngestPolicy<clipora_core::SystemClock>>,
    monitor: monitor::Monitor,
    busy: AtomicBool,
    selection: Mutex<Option<Selection>>,
    preview: Mutex<Option<Capture>>,
    shelf: Mutex<Vec<shelf::Item>>,
    shelf_tasks: std::sync::mpsc::Sender<Box<dyn FnOnce() + Send>>,
    restore_main: AtomicBool,
}

fn say(app: &AppHandle, error: impl std::fmt::Display) {
    eprintln!("Clipora: {error}");
    let _ = app.emit_to("main", "capture-error", error.to_string());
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
    window(app, "main", "index.html").inner_size(880.0, 620.0).min_inner_size(400.0, 350.0).build()?;
    Ok(())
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
    from(&webview, "main")?;
    begin_capture(app).await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MonitorState { consent: Option<bool>, paused: bool, running: bool }

#[tauri::command]
fn get_monitor_state(app: AppHandle, webview: WebviewWindow) -> AppResult<MonitorState> {
    from(&webview, "main")?;
    let engine = app.state::<Engine>();
    let settings = engine.settings.lock().map_err(|e| e.to_string())?;
    Ok(MonitorState { consent: settings.monitor_consent, paused: settings.monitor_paused, running: engine.monitor.is_running()? })
}

#[tauri::command]
fn set_monitor_consent(app: AppHandle, webview: WebviewWindow, granted: bool) -> AppResult<()> {
    from(&webview, "main")?;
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
    from(&webview, "main")?;
    let engine = app.state::<Engine>();
    let mut current = engine.settings.lock().map_err(|e| e.to_string())?;
    let mut next = current.clone();
    next.monitor_paused = paused;
    settings::save(&engine.root, &next)?;
    *current = next;
    if settings::should_start_monitor(&current) { engine.monitor.start(&app) } else { engine.monitor.stop() }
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
    let worker_app = app.clone();
    let saved = tauri::async_runtime::spawn_blocking(move || {
        let image = frame.crop(rect).map_err(|e| e.to_string())?;
        let hash = clipora_core::content_hash(&image);
        worker_app.state::<Engine>().policy.lock().map_err(|e| e.to_string())?.register_self_write(hash);
        let copied = clipora_platform::copy_image(&image).is_ok();
        history::save(&root, image, copied).map_err(|error| {
            if copied { format!("Copied, but could not save capture: {error}") } else { format!("Could not copy or save capture: {error}") }
        })
    }).await.map_err(|e| e.to_string()).and_then(|result| result);
    release_selector(&app);
    let capture = saved.inspect_err(|e| say(&app, e))?;
    let _ = app.emit_to("main", "capture-saved", ());
    shelf::notify_shelf(&app, &history::Ingested::Created(capture));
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
fn cancel_selection(app: AppHandle, webview: WebviewWindow) -> AppResult<()> {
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
fn dismiss_preview(app: AppHandle, webview: WebviewWindow) -> AppResult<()> {
    from(&webview, "preview")?;
    close(&app, "preview");
    Ok(())
}

#[tauri::command]
async fn drag_capture(app: AppHandle, webview: WebviewWindow, id: String) -> AppResult<()> {
    from(&webview, "preview")?;
    let record = preview_capture(app.clone(), webview.clone())?;
    if record.id != id { return Err("This capture is not active".into()); }
    #[cfg(windows)] {
        let engine = app.state::<Engine>();
        let path = history::asset_path(&engine.root, &id, false).filter(|p| p.is_file()).ok_or("Capture file unavailable")?;
        let thumb = history::asset_path(&engine.root, &id, true).ok_or("Capture preview unavailable")?;
        let png_bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let (tx, rx) = std::sync::mpsc::channel();
        app.run_on_main_thread(move || {
            // Use the operating system's temporary directory for the drag-only copy.
            let path = match clipora_platform::drag::prepare_drag_file(&std::env::temp_dir(), &png_bytes) {
                Ok(path) => path,
                Err(error) => { let _ = tx.send(Err(error.to_string())); return; }
            };
            let finished = tx.clone();
            let finished_path = path.clone();
            if let Err(error) = drag::start_drag(&webview, drag::DragItem::Files(vec![path.clone()]), drag::Image::File(thumb),
                move |result, _| {
                    clipora_platform::drag::delete_drag_file(&finished_path);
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
        "shelf" if shelf::authorized_asset(&engine.shelf.lock().ok()?, key) => (),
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
    let settings = settings::load(&root);
    let start_monitor = settings::should_start_monitor(&settings);
    let (shelf_tasks, tasks) = std::sync::mpsc::channel::<Box<dyn FnOnce() + Send>>();
    std::thread::spawn(move || { for task in tasks { task(); } });
    app.manage(Engine { root: root.clone(), shelf_tasks, settings: Mutex::new(settings), policy: Mutex::new(clipora_core::IngestPolicy::new(clipora_core::SystemClock::default(), Duration::from_secs(3), Duration::from_millis(750), 64)), monitor: monitor::Monitor::new(), busy: AtomicBool::new(false), selection: Mutex::new(None), preview: Mutex::new(None), shelf: Mutex::new(Vec::new()), restore_main: AtomicBool::new(false) });
    let settings = settings::load(&root);
    let monitor_paused = settings.monitor_paused;
    let autostart_enabled = clipora_platform::autostart::is_autostart_enabled().unwrap_or(false);
    let pause_label = if monitor_paused { "Reanudar monitorización" } else { "Pausar monitorización" };
    let autostart_label = if autostart_enabled { "Iniciar con el sistema" } else { "Iniciar con el sistema" };
    let open = MenuItem::with_id(app, "open", "Abrir Clipora", true, None::<&str>)?;
    let capture = MenuItem::with_id(app, "capture", "Realizar captura", true, None::<&str>)?;
    let recent = MenuItem::with_id(app, "recent", "Mostrar capturas recientes", true, None::<&str>)?;
    let clipboard = MenuItem::with_id(app, "clipboard", "Abrir portapapeles", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", pause_label, true, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, "settings", "Configuración", true, None::<&str>)?;
    let autostart = MenuItem::with_id(app, "autostart", autostart_label, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Salir completamente", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &capture, &recent, &clipboard, &pause, &settings_item, &autostart, &quit])?;
    TrayIconBuilder::new().icon(app.default_window_icon().ok_or("Missing Clipora icon")?.clone())
        .menu(&menu).tooltip("Clipora").show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => if let Err(e) = show_main(app) { say(app, e); },
            "capture" => capture_in_background(app),
            "recent" => if let Err(e) = show_main(app) { say(app, e); },
            "clipboard" => if let Err(e) = show_main(app) { say(app, e); },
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
            "settings" => if let Err(e) = show_main(app) { say(app, e); },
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
    Ok(())
}

struct HotkeyError(String);

#[tauri::command]
fn hotkey_error(app: AppHandle, webview: WebviewWindow) -> AppResult<Option<String>> {
    from(&webview, "main")?;
    Ok(app.try_state::<HotkeyError>().map(|state| state.0.clone()))
}

fn capture_in_background(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move { if let Err(e) = begin_capture(app.clone()).await { say(&app, e); } });
}

#[tauri::command]
fn delete_capture(app: AppHandle, webview: WebviewWindow, id: String) -> AppResult<()> {
    crate::from(&webview, "main")?;
    crate::from(&webview, "shelf")?;
    let root = app.state::<Engine>().root.clone();
    history::delete(&root, &id).map_err(|e| format!("Could not delete capture {id}: {e}"))
}

#[tauri::command]
fn get_autostart(_app: AppHandle, _webview: WebviewWindow) -> AppResult<bool> {
    clipora_platform::autostart::is_autostart_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
fn set_autostart(_app: AppHandle, _webview: WebviewWindow, enabled: bool) -> AppResult<()> {
    clipora_platform::autostart::set_autostart(enabled).map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().with_handler(|app, _, event| {
            if event.state() == ShortcutState::Pressed { capture_in_background(app); }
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
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "selector" {
                    api.prevent_close();
                    release_selector(window.app_handle());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![start_capture, selection_info, finish_selection, cancel_selection,
            list_captures, preview_capture, dismiss_preview, drag_capture, hotkey_error,
            get_monitor_state, set_monitor_consent, set_monitor_paused,
            shelf::shelf_state, shelf::shelf_close, shelf::shelf_close_all, shelf::shelf_toggle_pin, shelf::shelf_resize,
            delete_capture, get_autostart, set_autostart])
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
