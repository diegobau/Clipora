use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::Path, sync::atomic::{AtomicU64, Ordering}};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub enum ShelfStyle { #[default] Classic, List, Clothesline }
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub enum ShelfPosition { #[default] BottomRight, BottomLeft, TopRight, TopLeft }
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub enum AnimationIntensity { None, Reduced, #[default] Full }
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub enum Theme { #[default] System, Dark, Light }
fn thumbnail_size() -> u32 { 240 }
fn max_visible() -> usize { 3 }
fn duration_seconds() -> u64 { 8 }
fn opacity() -> f32 { 1.0 }
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub monitor_consent: Option<bool>,
    pub monitor_paused: bool,
    pub shelf_style: ShelfStyle,
    pub shelf_position: ShelfPosition,
    pub shelf_monitor: Option<String>,
    #[serde(default = "thumbnail_size")]
    pub shelf_thumbnail_size: u32,
    #[serde(default = "max_visible")]
    pub shelf_max_visible: usize,
    #[serde(default = "duration_seconds")]
    pub shelf_duration_seconds: u64,
    pub shelf_persist_indefinitely: bool,
    pub shelf_animation: AnimationIntensity,
    #[serde(default = "opacity")]
    pub shelf_opacity: f32,
    pub shelf_autohide: bool,
    pub theme: Theme,
}
impl Default for Settings {
    fn default() -> Self {
        Self { monitor_consent: None, monitor_paused: false, shelf_style: ShelfStyle::default(), shelf_position: ShelfPosition::default(), shelf_monitor: None, shelf_thumbnail_size: thumbnail_size(), shelf_max_visible: max_visible(), shelf_duration_seconds: duration_seconds(), shelf_persist_indefinitely: false, shelf_animation: AnimationIntensity::default(), shelf_opacity: opacity(), shelf_autohide: false, theme: Theme::default() }
    }
}

pub fn load(root: &Path) -> Settings {
    fs::read(root.join("settings.json")).ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
}

pub fn save(root: &Path, settings: &Settings) -> Result<(), String> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let data = serde_json::to_vec(settings).map_err(|e| e.to_string())?;
    let (path, mut file) = loop {
        let path = root.join(format!(".settings-{}-{}.tmp", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        match fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => break (path, file),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    };
    file.write_all(&data).map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    drop(file);
    fs::rename(path, root.join("settings.json")).map_err(|e| e.to_string())
}

pub fn should_start_monitor(settings: &Settings) -> bool {
    settings.monitor_consent == Some(true) && !settings.monitor_paused
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf, sync::atomic::{AtomicU64, Ordering}};

    struct TempDir(PathBuf);
    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!("clipora-settings-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
    }

    #[test]
    fn missing_settings_default() {
        let dir = TempDir::new();
        assert_eq!(load(&dir.0), Settings { monitor_consent: None, monitor_paused: false, ..Default::default() });
    }

    #[test]
    fn roundtrip_and_replace() {
        let dir = TempDir::new();
        let root = dir.0.join("nested");
        let first = Settings { monitor_consent: Some(true), monitor_paused: false, ..Default::default() };
        save(&root, &first).unwrap();
        assert_eq!(load(&root), first);
        let second = Settings { monitor_consent: Some(false), monitor_paused: true, ..Default::default() };
        save(&root, &second).unwrap();
        assert_eq!(load(&root), second);
    }

    #[test]
    fn shelf_settings_defaults() {
        let s = Settings::default();
        assert_eq!(s.shelf_style, ShelfStyle::Classic);
        assert_eq!(s.shelf_position, ShelfPosition::BottomRight);
        assert_eq!(s.shelf_monitor, None);
        assert_eq!((s.shelf_thumbnail_size, s.shelf_max_visible, s.shelf_duration_seconds), (240, 3, 8));
        assert!(!s.shelf_persist_indefinitely && !s.shelf_autohide);
        assert_eq!(s.shelf_animation, AnimationIntensity::Full);
        assert_eq!(s.shelf_opacity, 1.0);
        assert_eq!(s.theme, Theme::System);
    }
    #[test]
    fn shelf_settings_roundtrip_persists_all_fields() {
        let dir = TempDir::new();
        let s = Settings { shelf_style: ShelfStyle::Clothesline, shelf_position: ShelfPosition::TopLeft, shelf_monitor: Some("display".into()), shelf_thumbnail_size: 128, shelf_max_visible: 7, shelf_duration_seconds: 12, shelf_persist_indefinitely: true, shelf_animation: AnimationIntensity::Reduced, shelf_opacity: 0.5, shelf_autohide: true, theme: Theme::Dark, ..Default::default() };
        save(&dir.0, &s).unwrap();
        assert_eq!(load(&dir.0), s);
    }
    #[test]
    fn corrupt_settings_default() {
        let dir = TempDir::new();
        fs::write(dir.0.join("settings.json"), b"not json").unwrap();
        assert_eq!(load(&dir.0), Settings::default());
    }

    #[test]
    fn unknown_fields_are_ignored_and_missing_fields_default() {
        let dir = TempDir::new();
        fs::write(dir.0.join("settings.json"), br#"{"monitor_consent":true,"future_field":42}"#).unwrap();
        assert_eq!(load(&dir.0), Settings { monitor_consent: Some(true), monitor_paused: false, ..Default::default() });
    }

    #[test]
    fn monitor_start_truth_table() {
        for consent in [None, Some(false), Some(true)] {
            for paused in [false, true] {
                assert_eq!(should_start_monitor(&Settings { monitor_consent: consent, monitor_paused: paused, ..Default::default() }), consent == Some(true) && !paused);
            }
        }
    }
}
