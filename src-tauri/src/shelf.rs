use crate::history::Capture;
use crate::settings::ShelfStyle;
use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{PhysicalPosition, PhysicalSize};

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item { pub capture: Capture, pub pinned: bool, pub added_at: u128 }

pub enum Corner { BottomRight, BottomLeft, TopRight, TopLeft }

pub fn shelf_geometry(area: (i32, i32, u32, u32), scale: f64, margin: f64, content: (f64, f64), corner: Corner) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let width = ((content.0 * scale).round().max(0.0) as u32).min(area.2);
    let height = ((content.1 * scale).round().max(0.0) as u32).min(area.3);
    let margin = (margin * scale).round().max(0.0) as u32;
    let x_offset = if matches!(corner, Corner::BottomLeft | Corner::TopLeft) { margin.min(area.2.saturating_sub(width)) } else { area.2.saturating_sub(width).saturating_sub(margin) };
    let y_offset = if matches!(corner, Corner::TopLeft | Corner::TopRight) { margin.min(area.3.saturating_sub(height)) } else { area.3.saturating_sub(height).saturating_sub(margin) };
    let x = i64::from(area.0) + i64::from(x_offset);
    let y = i64::from(area.1) + i64::from(y_offset);
    (PhysicalPosition::new(x.clamp(i32::MIN as i64, i32::MAX as i64) as i32, y.clamp(i32::MIN as i64, i32::MAX as i64) as i32), PhysicalSize::new(width, height))
}

fn full_history_geometry(area: (i32, i32, u32, u32), scale: f64, offset: u32, content: (f64, f64), corner: Corner) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let offset = ((f64::from(offset) * scale).round() as u32).min(area.3);
    let available = area.3.saturating_sub(offset);
    let height = ((content.1 * scale).round().max(0.0) as u32).min(available);
    let y = if matches!(corner, Corner::TopLeft | Corner::TopRight) { offset } else { available.saturating_sub(height) };
    let y = (i64::from(area.1) + i64::from(y)).clamp(i32::MIN as i64, i32::MAX as i64) as i32;
    (PhysicalPosition::new(area.0, y), PhysicalSize::new(area.2, height))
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

fn history_items(captures: Vec<Capture>, hidden: &std::collections::HashSet<String>, session: &[Item]) -> Vec<Item> {
    captures.into_iter().filter(|capture| !hidden.contains(&capture.id)).map(|capture| {
        let pinned = session.iter().any(|item| item.capture.id == capture.id && item.pinned);
        let added_at = capture.created_at.max(0) as u128;
        Item { capture, pinned, added_at }
    }).collect()
}

fn view_items(items: &[Item], history_mode: bool, max_visible: usize) -> (Vec<Item>, Vec<String>) {
    // History frontend must render every item, including offscreen scrolled items;
    // shownIds and both item lists therefore describe the same authorized set.
    let shown = if history_mode { items.to_vec() } else { visible(items, max_visible) };
    let ids = shown.iter().map(|item| item.capture.id.clone()).collect();
    (shown, ids)
}

pub(crate) fn reset_full_override(flag: &std::sync::atomic::AtomicBool) {
    flag.store(false, std::sync::atomic::Ordering::SeqCst);
}

fn hide_items(hidden: &mut std::collections::HashSet<String>, items: &[Item]) {
    hidden.extend(items.iter().map(|item| item.capture.id.clone()));
}

pub(crate) fn viewer_authorized_asset(label: &str, ids: &std::collections::HashSet<String>, key: &str) -> bool {
    label == "viewer" && ids.contains(key.strip_prefix("thumb-").unwrap_or(key))
}

pub fn authorized_asset(items: &[Item], key: &str) -> bool {
    let id = key.strip_prefix("thumb-").unwrap_or(key);
    items.iter().any(|item| item.capture.id == id)
}

const MARGIN: f64 = 20.0;

// One rope row (rope + card + margin, 184 + 10 logical px, matching HISTORY_ROW_HEIGHT in the UI) plus the footer; the item count no longer changes the height.
fn full_clothesline_size(area: (u32, u32), scale: f64, _items: usize, footer: bool) -> (f64, f64) {
    let width = f64::from(area.0) / scale;
    let max_height = f64::from(area.1) / scale;
    let height = (184.0_f64 + 10.0 + if footer { 32.0 } else { 0.0 }).min(max_height);
    (width, height)
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State { viewer_open: bool, items: Vec<Item>, visible_items: Vec<Item>, total: usize, shown_ids: Vec<String>, mode: &'static str, max_visible: usize, style: ShelfStyle, duration_seconds: u64, persist_indefinitely: bool, opacity: f32, animation: crate::settings::AnimationIntensity }

fn visible_limit(style: &ShelfStyle, configured: usize) -> usize {
    if *style == ShelfStyle::ClotheslineFull { 24 } else { configured.clamp(1, 3) }
}

pub(crate) fn snapshot(engine: &crate::Engine) -> crate::history::AppResult<State> {
    let settings = engine.settings.lock().map_err(|e| e.to_string())?;
    let style = if engine.shelf_full_override.load(std::sync::atomic::Ordering::SeqCst) { ShelfStyle::ClotheslineFull } else { settings.shelf_style.clone() };
    let days = settings.shelf_history_days;
    let max_visible = if style == ShelfStyle::ClotheslineFull { 500 } else { visible_limit(&style, settings.shelf_max_visible) };
    let duration_seconds = settings.shelf_duration_seconds.clamp(1, 3600);
    let persist_indefinitely = settings.shelf_persist_indefinitely;
    let opacity = settings.shelf_opacity.clamp(0.1, 1.0);
    let animation = settings.shelf_animation.clone();
    drop(settings);
    let session = engine.shelf.lock().map_err(|e| e.to_string())?;
    let history_mode = style == ShelfStyle::ClotheslineFull;
    let items = if history_mode {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis().min(i64::MAX as u128) as i64;
        let captures = crate::history::list_shelf_history(&engine.root, days, now)?;
        history_items(captures, &*engine.shelf_hidden.lock().map_err(|e| e.to_string())?, &session)
    } else { session.to_vec() };
    let (visible_items, shown_ids) = view_items(&items, history_mode, max_visible);
    Ok(State { viewer_open: false, total: items.len(), items, visible_items, shown_ids, mode: if history_mode { "history" } else { "session" }, max_visible, style, duration_seconds, persist_indefinitely, opacity, animation })
}

pub(crate) fn authorized_current(engine: &crate::Engine, key: &str) -> crate::history::AppResult<bool> {
    let state = snapshot(engine)?;
    if state.mode == "history" {
        let id = key.strip_prefix("thumb-").unwrap_or(key);
        Ok(state.shown_ids.iter().any(|shown| shown == id))
    } else {
        Ok(authorized_asset(&state.items, key))
    }
}

pub(crate) fn authorized_shown(engine: &crate::Engine, id: &str) -> crate::history::AppResult<bool> {
    Ok(snapshot(engine)?.shown_ids.iter().any(|shown| shown == id))
}

fn position(window: &tauri::WebviewWindow, monitor: &tauri::Monitor, content: (f64, f64)) -> crate::history::AppResult<()> {
    let area = monitor.work_area();
    use tauri::Manager;
    let settings = window.app_handle().state::<crate::Engine>();
    let settings = settings.settings.lock().map_err(|e| e.to_string())?;
    let full = settings.shelf_style == ShelfStyle::ClotheslineFull || window.app_handle().state::<crate::Engine>().shelf_full_override.load(std::sync::atomic::Ordering::SeqCst);
    let corner = match if full { &settings.shelf_full_position } else { &settings.shelf_position } {
        crate::settings::ShelfPosition::BottomRight => Corner::BottomRight,
        crate::settings::ShelfPosition::BottomLeft => Corner::BottomLeft,
        crate::settings::ShelfPosition::TopRight => Corner::TopRight,
        crate::settings::ShelfPosition::TopLeft => Corner::TopLeft,
    };
    let rect = (area.position.x, area.position.y, area.size.width, area.size.height);
    let (pos, size) = if full { full_history_geometry(rect, monitor.scale_factor(), settings.shelf_full_offset_px.min(400), content, corner) } else { shelf_geometry(rect, monitor.scale_factor(), MARGIN, content, corner) };
    drop(settings);
    window.set_size(size).map_err(|e| e.to_string())?;
    window.set_position(pos).map_err(|e| e.to_string())
}

#[cfg(windows)]
fn show_without_activation(window: &tauri::WebviewWindow) -> crate::history::AppResult<()> {
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowLongW, SetWindowDisplayAffinity, SetWindowLongW, ShowWindow, GWL_EXSTYLE, SW_SHOWNOACTIVATE, WDA_EXCLUDEFROMCAPTURE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW};
    let hwnd = window.hwnd().map_err(|e| e.to_string())?;
    let hwnd = windows::Win32::Foundation::HWND(hwnd.0 as _);
    unsafe {
        if let Err(error) = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) {
            eprintln!("Clipora: could not exclude shelf from capture: {error}");
        }
        let styles = GetWindowLongW(hwnd, GWL_EXSTYLE);
        SetWindowLongW(hwnd, GWL_EXSTYLE, styles | (WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0) as i32);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    Ok(())
}

#[cfg(any(test, target_os = "linux"))]
fn supports_linux_x11(session_type: Option<&str>, display: Option<&str>, wayland_display: Option<&str>) -> bool {
    if wayland_display.is_some_and(|value| !value.trim().is_empty()) { return false; }
    match session_type.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) if value.eq_ignore_ascii_case("x11") => true,
        Some(_) => false,
        None => display.is_some_and(|value| !value.trim().is_empty()),
    }
}

#[cfg(target_os = "linux")]
fn show_without_activation(window: &tauri::WebviewWindow) -> crate::history::AppResult<()> {
    if !supports_linux_x11(
        std::env::var("XDG_SESSION_TYPE").ok().as_deref(),
        std::env::var("DISPLAY").ok().as_deref(),
        std::env::var("WAYLAND_DISPLAY").ok().as_deref(),
    ) {
        return Err("The shelf requires an X11 session; Wayland and unknown desktop sessions are not supported".into());
    }
    // X11 can display the ordinary Tauri window, but does not provide the Windows
    // no-activation/capture-exclusion behavior implemented above.
    window.show().map_err(|e| e.to_string())
}

#[cfg(not(any(windows, target_os = "linux")))]
fn show_without_activation(_window: &tauri::WebviewWindow) -> crate::history::AppResult<()> {
    Err("Shelf window is only supported on Windows and Linux X11".into())
}

pub(crate) fn shelf_always_on_top(viewer_open: bool) -> bool { !viewer_open }

fn refresh(app: &tauri::AppHandle) -> crate::history::AppResult<()> {
    use tauri::{Emitter, Manager};
    let engine = app.state::<crate::Engine>();
    let mut state = snapshot(&engine)?;
    state.viewer_open = app.get_webview_window("viewer").is_some();
    eprintln!("Clipora: shelf refresh, total={}, visible={}", state.total, state.visible_items.len());
    if state.total == 0 && state.mode == "session" {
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
            .always_on_top(shelf_always_on_top(app.get_webview_window("viewer").is_some())).focused(false).visible(false).inner_size(240.0, 160.0)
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

fn open_now(app: &tauri::AppHandle) -> crate::history::AppResult<()> {
    use tauri::Manager;
    app.state::<crate::Engine>().shelf_full_override.store(true, std::sync::atomic::Ordering::SeqCst);
    refresh(app)?;
    if let Some(window) = app.get_webview_window("shelf") { let monitor = window.current_monitor().map_err(|e| e.to_string())?.ok_or("No monitor available")?; position(&window, &monitor, (240.0, 160.0))?; }
    Ok(())
}

pub(crate) fn open(app: &tauri::AppHandle) -> crate::history::AppResult<()> { dispatch(app, open_now) }

pub(crate) fn toggle(app: &tauri::AppHandle) -> crate::history::AppResult<()> {
    dispatch(app, |app| { use tauri::Manager; if app.get_webview_window("shelf").is_some() { dismiss_now(app) } else { open_now(app) } })
}

#[tauri::command]
pub fn open_shelf(app: tauri::AppHandle, webview: tauri::WebviewWindow) -> crate::history::AppResult<()> {
    crate::from_main_or_settings(&webview)?;
    open(&app)
}

fn dismiss_now(app: &tauri::AppHandle) -> crate::history::AppResult<()> {
    use tauri::Manager;
    reset_full_override(&app.state::<crate::Engine>().shelf_full_override);
    if let Some(window) = app.get_webview_window("shelf") { window.destroy().map_err(|e| e.to_string())?; }
    Ok(())
}
pub(crate) fn dismiss(app: &tauri::AppHandle) -> crate::history::AppResult<()> { dispatch(app, dismiss_now) }

#[tauri::command]
pub fn shelf_dismiss(app: tauri::AppHandle, webview: tauri::WebviewWindow) -> crate::history::AppResult<()> {
    crate::from(&webview, "shelf")?;
    dismiss(&app)
}

pub fn settings_changed(app: &tauri::AppHandle) -> crate::history::AppResult<()> {
    dispatch(app, |app| { use tauri::Manager; if app.get_webview_window("shelf").is_some() { refresh(app)?; } Ok(()) })
}

pub fn reposition(app: &tauri::AppHandle) -> crate::history::AppResult<()> {
    dispatch(app, |app| {
        use tauri::Manager;
        if let Some(window) = app.get_webview_window("shelf") {
            let monitor = window.current_monitor().map_err(|e| e.to_string())?.ok_or("No monitor available")?;
            let size = window.inner_size().map_err(|e| e.to_string())?;
            let scale = monitor.scale_factor();
            position(&window, &monitor, (f64::from(size.width) / scale, f64::from(size.height) / scale))?;
        }
        Ok(())
    })
}

pub fn remove_capture(app: &tauri::AppHandle, id: String) -> crate::history::AppResult<()> {
    dispatch(app, move |app| { use tauri::Manager; let engine = app.state::<crate::Engine>(); close(&mut *engine.shelf.lock().map_err(|e| e.to_string())?, &id); engine.shelf_hidden.lock().map_err(|e| e.to_string())?.remove(&id); refresh(app) })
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
    let mut state = snapshot(&engine)?;
    state.viewer_open = app.get_webview_window("viewer").is_some();
    Ok(state)
}

#[tauri::command]
pub fn shelf_close(app: tauri::AppHandle, webview: tauri::WebviewWindow, id: String) -> crate::history::AppResult<()> {
    crate::from(&webview, "shelf")?;
    dispatch(&app, move |app| { use tauri::Manager; let engine = app.state::<crate::Engine>(); let state = snapshot(&engine)?; if state.mode == "history" { // Closing hides only this session's view; history and files are untouched.
        if state.shown_ids.contains(&id) { engine.shelf_hidden.lock().map_err(|e| e.to_string())?.insert(id); }
    } else { close(&mut *engine.shelf.lock().map_err(|e| e.to_string())?, &id); } refresh(app) })
}

#[tauri::command]
pub fn shelf_close_all(app: tauri::AppHandle, webview: tauri::WebviewWindow) -> crate::history::AppResult<()> {
    crate::from(&webview, "shelf")?;
    dispatch(&app, move |app| { use tauri::Manager; let engine = app.state::<crate::Engine>(); let state = snapshot(&engine)?; if state.mode == "history" { // This is a view-only hide, not deletion from history.
        hide_items(&mut *engine.shelf_hidden.lock().map_err(|e| e.to_string())?, &state.visible_items);
    } else { close_all(&mut *engine.shelf.lock().map_err(|e| e.to_string())?); } refresh(app) })
}

#[tauri::command]
pub fn shelf_toggle_pin(app: tauri::AppHandle, webview: tauri::WebviewWindow, id: String) -> crate::history::AppResult<()> {
    crate::from(&webview, "shelf")?;
    dispatch(&app, move |app| { use tauri::Manager; let engine = app.state::<crate::Engine>(); let state = snapshot(&engine)?; let mut session = engine.shelf.lock().map_err(|e| e.to_string())?; if state.mode == "history" && !session.iter().any(|item| item.capture.id == id) { if let Some(item) = state.visible_items.iter().find(|item| item.capture.id == id) { push(&mut session, item.capture.clone()); } } toggle_pin(&mut session, &id); drop(session); refresh(app) })
}

#[tauri::command]
pub fn shelf_resize(app: tauri::AppHandle, webview: tauri::WebviewWindow, width: f64, height: f64, item_count: Option<usize>) -> crate::history::AppResult<()> {
    crate::from(&webview, "shelf")?;
    if !width.is_finite() || !height.is_finite() { return Err("Invalid shelf size".into()); }
    dispatch(&app, move |app| {
        use tauri::Manager;
        if let Some(window) = app.get_webview_window("shelf") {
            let monitor = window.current_monitor().map_err(|e| e.to_string())?.ok_or("No monitor available")?;
            let engine = app.state::<crate::Engine>();
            let full = engine.settings.lock().map_err(|e| e.to_string())?.shelf_style == ShelfStyle::ClotheslineFull || engine.shelf_full_override.load(std::sync::atomic::Ordering::SeqCst);
            let content = if full {
                let total = snapshot(&engine)?.total;
                let area = monitor.work_area();
                full_clothesline_size((area.size.width, area.size.height), monitor.scale_factor(), item_count.unwrap_or(1).min(total), total > 1)
            } else { (width.clamp(240.0, 300.0), height.clamp(160.0, 640.0)) };
            position(&window, &monitor, content)?;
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
    fn linux_x11_session_detection_is_conservative() {
        assert!(supports_linux_x11(Some("x11"), Some(":0"), None));
        assert!(!supports_linux_x11(Some("wayland"), Some(":0"), Some("wayland-0")));
        assert!(supports_linux_x11(None, Some(":0"), None));
        assert!(!supports_linux_x11(None, None, None));
    }

    #[test]
    fn shelf_is_topmost_only_when_viewer_is_closed() {
        assert!(shelf_always_on_top(false));
        assert!(!shelf_always_on_top(true));
    }

    #[test]
    fn history_view_filters_hidden_and_authorizes_only_shown() {
        let history = vec![capture("3"), capture("2"), capture("1")];
        let mut hidden = std::collections::HashSet::new();
        hidden.insert("2".to_string());
        let items = history_items(history.clone(), &hidden, &[]);
        assert_eq!(items.iter().map(|item| item.capture.id.as_str()).collect::<Vec<_>>(), ["3", "1"]);
        assert!(authorized_asset(&items, "thumb-3"));
        assert!(authorized_asset(&items, "1"));
        assert!(!authorized_asset(&items, "2"));
        hide_items(&mut hidden, &items);
        assert!(history_items(history, &hidden, &[]).is_empty());
    }

    #[test]
    fn history_view_shows_every_item_even_above_compact_limit() {
        let history = (1..=500).map(|id| capture(&id.to_string())).collect();
        let hidden = std::collections::HashSet::from(["1".to_string()]);
        let items = history_items(history, &hidden, &[]);
        let (visible, ids) = view_items(&items, true, 1);
        assert_eq!(items.len(), 499);
        assert_eq!(items.iter().map(|item| &item.capture.id).collect::<Vec<_>>(), visible.iter().map(|item| &item.capture.id).collect::<Vec<_>>());
        assert_eq!(ids, items.iter().map(|item| item.capture.id.clone()).collect::<Vec<_>>());
        assert!(!ids.contains(&"1".to_string()));
        assert!(ids.contains(&"500".to_string()));
    }

    #[test]
    fn clearing_full_override_preserves_saved_style() {
        let flag = std::sync::atomic::AtomicBool::new(true);
        let style = ShelfStyle::Classic;
        reset_full_override(&flag);
        assert!(!flag.load(std::sync::atomic::Ordering::SeqCst));
        assert!(style == ShelfStyle::Classic);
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
    fn geometry_places_each_corner_within_the_work_area() {
        let area = (-1920, 40, 1920, 1040);
        for (corner, expected) in [(Corner::BottomRight, (-260, 900)), (Corner::BottomLeft, (-1900, 900)), (Corner::TopRight, (-260, 60)), (Corner::TopLeft, (-1900, 60))] {
            let (position, _) = shelf_geometry(area, 1.0, 20.0, (240.0, 160.0), corner);
            assert_eq!((position.x, position.y), expected);
        }
    }

    #[test]
    fn full_clothesline_visible_limit_is_independent_of_compact_limit() {
        assert_eq!(visible_limit(&ShelfStyle::ClotheslineFull, 1), 24);
        assert_eq!(visible_limit(&ShelfStyle::Clothesline, 1), 1);
        assert_eq!(visible_limit(&ShelfStyle::Classic, 99), 3);
    }
    #[test]
    fn full_history_geometry_respects_offset_and_corner() {
        let (pos, size) = full_history_geometry((100, 50, 1200, 900), 1.5, 80, (800.0, 600.0), Corner::TopRight);
        assert_eq!((pos.x, pos.y, size.width, size.height), (100, 170, 1200, 780));
        let (pos, size) = full_history_geometry((100, 50, 1200, 900), 1.5, 80, (800.0, 100.0), Corner::BottomLeft);
        assert_eq!((pos.x, pos.y, size.width, size.height), (100, 680, 1200, 150));
    }
    #[test]
    fn full_clothesline_is_one_rope_row_clamped_to_scaled_work_area() {
        assert_eq!(full_clothesline_size((1200, 900), 1.0, 1, false), (1200.0, 194.0));
        assert_eq!(full_clothesline_size((1200, 900), 1.0, 5, true), (1200.0, 226.0));
        assert_eq!(full_clothesline_size((1200, 900), 1.0, 50, true), (1200.0, 226.0));
        assert_eq!(full_clothesline_size((1200, 900), 1.5, 4, false), (800.0, 194.0));
        assert_eq!(full_clothesline_size((1200, 200), 1.0, 5, true), (1200.0, 200.0));
    }
    #[test]
    fn viewer_assets_require_viewer_label_and_registered_id() {
        let ids = std::collections::HashSet::from(["12".to_string()]);
        assert!(viewer_authorized_asset("viewer", &ids, "12"));
        assert!(viewer_authorized_asset("viewer", &ids, "thumb-12"));
        assert!(!viewer_authorized_asset("shelf", &ids, "12"));
        assert!(!viewer_authorized_asset("viewer", &ids, "13"));
        assert!(!viewer_authorized_asset("viewer", &ids, "thumb-thumb-12"));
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
