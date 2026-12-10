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
