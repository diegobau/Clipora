use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::Path, sync::atomic::{AtomicU64, Ordering}};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Settings {
    pub monitor_consent: Option<bool>,
    pub monitor_paused: bool,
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
        assert_eq!(load(&dir.0), Settings { monitor_consent: None, monitor_paused: false });
    }

    #[test]
    fn roundtrip_and_replace() {
        let dir = TempDir::new();
        let root = dir.0.join("nested");
        let first = Settings { monitor_consent: Some(true), monitor_paused: false };
        save(&root, &first).unwrap();
        assert_eq!(load(&root), first);
        let second = Settings { monitor_consent: Some(false), monitor_paused: true };
        save(&root, &second).unwrap();
        assert_eq!(load(&root), second);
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
        assert_eq!(load(&dir.0), Settings { monitor_consent: Some(true), monitor_paused: false });
    }

    #[test]
    fn monitor_start_truth_table() {
        for consent in [None, Some(false), Some(true)] {
            for paused in [false, true] {
                assert_eq!(should_start_monitor(&Settings { monitor_consent: consent, monitor_paused: paused }), consent == Some(true) && !paused);
            }
        }
    }
}
