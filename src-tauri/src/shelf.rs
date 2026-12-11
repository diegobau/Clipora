use crate::history::Capture;
use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{PhysicalPosition, PhysicalSize};

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item { pub capture: Capture, pub pinned: bool, pub added_at: u128 }

pub enum Corner { BottomRight }

pub fn shelf_geometry(area: (i32, i32, u32, u32), scale: f64, margin: f64, content: (f64, f64), _corner: Corner) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let width = ((content.0 * scale).round().max(0.0) as u32).min(area.2);
    let height = ((content.1 * scale).round().max(0.0) as u32).min(area.3);
    let margin = (margin * scale).round().max(0.0) as u32;
    let x = i64::from(area.0) + i64::from(area.2.saturating_sub(width).saturating_sub(margin));
    let y = i64::from(area.1) + i64::from(area.3.saturating_sub(height).saturating_sub(margin));
    (PhysicalPosition::new(x.clamp(i32::MIN as i64, i32::MAX as i64) as i32, y.clamp(i32::MIN as i64, i32::MAX as i64) as i32), PhysicalSize::new(width, height))
}

pub fn push(items: &mut Vec<Item>, capture: Capture) {
    let pinned = items.iter().find(|item| item.capture.id == capture.id).is_some_and(|item| item.pinned);
    items.retain(|item| item.capture.id != capture.id);
    items.insert(0, Item { capture, pinned, added_at: SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() });
    items.truncate(50);
}
pub fn close(items: &mut Vec<Item>, id: &str) { items.retain(|item| item.capture.id != id); }
pub fn close_all(items: &mut Vec<Item>) { items.clear(); }
pub fn toggle_pin(items: &mut [Item], id: &str) { if let Some(item) = items.iter_mut().find(|item| item.capture.id == id) { item.pinned = !item.pinned; } }
pub fn visible(items: &[Item], max: usize) -> Vec<Item> {
    items.iter().filter(|item| item.pinned).chain(items.iter().filter(|item| !item.pinned)).take(max).cloned().collect()
}

pub fn authorized_asset(items: &[Item], key: &str) -> bool {
    let id = key.strip_prefix("thumb-").unwrap_or(key);
    items.iter().any(|item| item.capture.id == id)
}

const MAX_VISIBLE: usize = 3;
const MARGIN: f64 = 20.0;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State { items: Vec<Item>, visible_items: Vec<Item>, total: usize, max_visible: usize }

fn snapshot(items: &[Item]) -> State {
    State { items: items.to_vec(), visible_items: visible(items, MAX_VISIBLE), total: items.len(), max_visible: MAX_VISIBLE }
}

fn position(window: &tauri::WebviewWindow, monitor: &tauri::Monitor, content: (f64, f64)) -> crate::history::AppResult<()> {
    let area = monitor.work_area();
    let (pos, size) = shelf_geometry((area.position.x, area.position.y, area.size.width, area.size.height), monitor.scale_factor(), MARGIN, content, Corner::BottomRight);
    window.set_size(size).map_err(|e| e.to_string())?;
    window.set_position(pos).map_err(|e| e.to_string())
}

#[cfg(windows)]
fn show_without_activation(window: &tauri::WebviewWindow) -> crate::history::AppResult<()> {
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowLongW, SetWindowLongW, ShowWindow, GWL_EXSTYLE, SW_SHOWNOACTIVATE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW};
    let hwnd = window.hwnd().map_err(|e| e.to_string())?;
    let hwnd = windows::Win32::Foundation::HWND(hwnd.0 as _);
    unsafe {
        let styles = GetWindowLongW(hwnd, GWL_EXSTYLE);
        SetWindowLongW(hwnd, GWL_EXSTYLE, styles | (WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0) as i32);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    Ok(())
}

#[cfg(not(windows))]
fn show_without_activation(_window: &tauri::WebviewWindow) -> crate::history::AppResult<()> {
    Err("Shelf window is only supported on Windows".into())
}

fn refresh(app: &tauri::AppHandle) -> crate::history::AppResult<()> {
    use tauri::{Emitter, Manager};
    let engine = app.state::<crate::Engine>();
    let state = snapshot(&engine.shelf.lock().map_err(|e| e.to_string())?);
    eprintln!("Clipora: shelf refresh, total={}, visible={}", state.total, state.visible_items.len());
    if state.total == 0 {
        eprintln!("Clipora: shelf empty, destroying window if present");
        if let Some(window) = app.get_webview_window("shelf") { window.destroy().map_err(|e| e.to_string())?; }
        return Ok(());
    }
    let window = if let Some(window) = app.get_webview_window("shelf") { window } else {
        eprintln!("Clipora: creating new shelf window");
        let monitor = app.cursor_position().ok().and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
            .or_else(|| app.primary_monitor().ok().flatten()).ok_or("No monitor available")?;
        let area = monitor.work_area();
        eprintln!("Clipora: shelf monitor area=({},{},{},{}), scale={}", area.position.x, area.position.y, area.size.width, area.size.height, monitor.scale_factor());
        let window = crate::window(app, "shelf", "index.html?view=shelf")
            .decorations(false).transparent(true).shadow(false).resizable(false).skip_taskbar(true)
            .always_on_top(true).focused(false).visible(false).inner_size(240.0, 160.0)
            .build().map_err(|e| e.to_string())?;
        let show = || -> crate::history::AppResult<()> {
            position(&window, &monitor, (240.0, 160.0))?;
            let (tx, rx) = std::sync::mpsc::channel();
            let window = window.clone();
            app.run_on_main_thread(move || { let _ = tx.send(show_without_activation(&window)); }).map_err(|e| e.to_string())?;
            rx.recv().map_err(|e| e.to_string())?
        };
        if let Err(error) = show() {
            eprintln!("Clipora: failed to show shelf window: {error}");
            let _ = window.destroy();
            return Err(error);
        }
        eprintln!("Clipora: shelf window created and shown without activation");
        window
    };
    window.emit("shelf-changed", state).map_err(|e| {
        eprintln!("Clipora: failed to emit shelf-changed: {e}");
        e.to_string()
    })?;
    Ok(())
}

fn dispatch(app: &tauri::AppHandle, f: impl FnOnce(&tauri::AppHandle) -> crate::history::AppResult<()> + Send + 'static) -> crate::history::AppResult<()> {
    use tauri::Manager;
    let handle = app.clone();
    app.state::<crate::Engine>().shelf_tasks.send(Box::new(move || {
        if let Err(error) = f(&handle) { crate::say(&handle, error); }
    })).map_err(|e| e.to_string())
}

pub fn remove_capture(app: &tauri::AppHandle, id: String) -> crate::history::AppResult<()> {
    dispatch(app, move |app| { use tauri::Manager; close(&mut *app.state::<crate::Engine>().shelf.lock().map_err(|e| e.to_string())?, &id); refresh(app) })
}

pub fn notify_shelf(app: &tauri::AppHandle, outcome: &crate::history::Ingested) {
    let capture = match outcome { crate::history::Ingested::Created(c) | crate::history::Ingested::Reused(c) => c.clone() };
    if let Err(error) = dispatch(app, move |app| {
        use tauri::Manager;
        push(&mut *app.state::<crate::Engine>().shelf.lock().map_err(|e| e.to_string())?, capture);
        refresh(app)
    }) { crate::say(app, error); }
}

#[tauri::command]
pub fn shelf_state(app: tauri::AppHandle, webview: tauri::WebviewWindow) -> crate::history::AppResult<State> {
    use tauri::Manager;
    crate::from(&webview, "shelf")?;
    let engine = app.state::<crate::Engine>();
    let items = engine.shelf.lock().map_err(|e| e.to_string())?;
    Ok(snapshot(&items))
}

#[tauri::command]
pub fn shelf_close(app: tauri::AppHandle, webview: tauri::WebviewWindow, id: String) -> crate::history::AppResult<()> {
    crate::from(&webview, "shelf")?;
    dispatch(&app, move |app| { use tauri::Manager; close(&mut *app.state::<crate::Engine>().shelf.lock().map_err(|e| e.to_string())?, &id); refresh(app) })
}

#[tauri::command]
pub fn shelf_close_all(app: tauri::AppHandle, webview: tauri::WebviewWindow) -> crate::history::AppResult<()> {
    crate::from(&webview, "shelf")?;
    dispatch(&app, move |app| { use tauri::Manager; close_all(&mut *app.state::<crate::Engine>().shelf.lock().map_err(|e| e.to_string())?); refresh(app) })
}

#[tauri::command]
pub fn shelf_toggle_pin(app: tauri::AppHandle, webview: tauri::WebviewWindow, id: String) -> crate::history::AppResult<()> {
    crate::from(&webview, "shelf")?;
    dispatch(&app, move |app| { use tauri::Manager; toggle_pin(&mut app.state::<crate::Engine>().shelf.lock().map_err(|e| e.to_string())?, &id); refresh(app) })
}

#[tauri::command]
pub fn shelf_resize(app: tauri::AppHandle, webview: tauri::WebviewWindow, width: f64, height: f64) -> crate::history::AppResult<()> {
    crate::from(&webview, "shelf")?;
    if !width.is_finite() || !height.is_finite() { return Err("Invalid shelf size".into()); }
    dispatch(&app, move |app| {
        use tauri::Manager;
        if let Some(window) = app.get_webview_window("shelf") {
            let monitor = window.current_monitor().map_err(|e| e.to_string())?.ok_or("No monitor available")?;
            position(&window, &monitor, (width.clamp(240.0, 300.0), height.clamp(160.0, 640.0)))?;
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::Capture;

    fn capture(id: &str) -> Capture {
        Capture { id: id.into(), width: 1, height: 1, created_at: 0, copied: false, source: "clipora".into(), source_app: None, last_seen_at: 0, seen_count: 1 }
    }

    #[test]
    fn geometry_scales_and_handles_left_and_mixed_dpi_monitors() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let (position, size) = shelf_geometry((-1920, 0, 1920, 1080), scale, 20.0, (240.0, 160.0), Corner::BottomRight);
            assert_eq!(size.width, (240.0 * scale) as u32);
            assert_eq!(size.height, (160.0 * scale) as u32);
            assert_eq!(position.x, -((260.0 * scale) as i32));
            assert_eq!(position.y, 1080 - (180.0 * scale) as i32);
        }
        let (position, size) = shelf_geometry((0, 0, 100, 80), 2.0, 20.0, (240.0, 160.0), Corner::BottomRight);
        assert_eq!((position.x, position.y, size.width, size.height), (0, 0, 100, 80));
        let (position, _) = shelf_geometry((0, 0, 1920, 1080), 1.25, 20.0, (240.0, 160.0), Corner::BottomRight);
        assert_eq!((position.x, position.y), (1595, 855));
    }

    #[test]
    fn authorizes_only_current_shelf_ids_for_full_and_thumbnail_assets() {
        let mut items = Vec::new();
        push(&mut items, capture("12"));
        assert!(authorized_asset(&items, "12"));
        assert!(authorized_asset(&items, "thumb-12"));
        for key in ["13", "thumb-13", "thumb-thumb-12", "../12", "012"] {
            assert!(!authorized_asset(&items, key));
        }
        close(&mut items, "12");
        assert!(!authorized_asset(&items, "12"));
        assert!(!authorized_asset(&items, "thumb-12"));
    }

    #[test]
    fn items_reuse_close_pin_and_visible_order() {
        let mut items = Vec::new();
        push(&mut items, capture("1"));
        push(&mut items, capture("2"));
        toggle_pin(&mut items, "1");
        push(&mut items, capture("3"));
        push(&mut items, capture("2"));
        assert_eq!(items.iter().map(|i| i.capture.id.as_str()).collect::<Vec<_>>(), ["2", "3", "1"]);
        assert_eq!(visible(&items, 2).iter().map(|i| i.capture.id.as_str()).collect::<Vec<_>>(), ["1", "2"]);
        close(&mut items, "2");
        assert_eq!(items.len(), 2);
        close_all(&mut items);
        assert!(items.is_empty());
        for id in 0..51 { push(&mut items, capture(&id.to_string())); }
        assert_eq!(items.len(), 50);
    }
}
