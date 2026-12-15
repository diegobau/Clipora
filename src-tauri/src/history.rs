use clipora_core::Frame;
use image::{ImageEncoder, codecs::png::PngEncoder};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::Serialize;
use std::{fs, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};

pub type AppResult<T> = Result<T, String>;
fn message(e: impl std::fmt::Display) -> String { e.to_string() }

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Capture {
    pub id: String,
    pub width: u32,
    pub height: u32,
    pub created_at: i64,
    pub copied: bool,
    pub source: String,
    pub source_app: Option<String>,
    pub last_seen_at: i64,
    pub seen_count: i64,
}

pub enum Ingested { Created(Capture), Reused(Capture) }

fn capture_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Capture> {
    Ok(Capture {
        id: row.get::<_, i64>(0)?.to_string(),
        width: row.get(1)?, height: row.get(2)?, created_at: row.get(3)?, copied: row.get(4)?,
        source: row.get(5)?, source_app: row.get(6)?, last_seen_at: row.get(7)?, seen_count: row.get(8)?,
    })
}

pub fn png(frame: &Frame) -> AppResult<Vec<u8>> {
    let mut output = Vec::new();
    PngEncoder::new(&mut output)
        .write_image(&frame.rgba, frame.bounds.width, frame.bounds.height, image::ExtendedColorType::Rgba8)
        .map_err(message)?;
    Ok(output)
}

fn database(root: &Path) -> AppResult<Connection> {
    fs::create_dir_all(root).map_err(message)?;
    let db = Connection::open(root.join("history.sqlite3")).map_err(message)?;
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS capture (
            id INTEGER PRIMARY KEY AUTOINCREMENT, width INTEGER NOT NULL, height INTEGER NOT NULL,
            created_at INTEGER NOT NULL, copied INTEGER NOT NULL
        );"
    ).map_err(message)?;
    let columns = {
        let mut statement = db.prepare("PRAGMA table_info(capture)").map_err(message)?;
        let rows = statement.query_map([], |row| row.get::<_, String>(1)).map_err(message)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(message)?
    };
    for (name, definition) in [
        ("hash", "BLOB NULL"),
        ("source", "TEXT NOT NULL DEFAULT 'clipora'"),
        ("source_app", "TEXT NULL"),
        ("last_seen_at", "INTEGER NULL"),
        ("seen_count", "INTEGER NOT NULL DEFAULT 1"),
    ] {
        if !columns.iter().any(|column| column == name) {
            db.execute_batch(&format!("ALTER TABLE capture ADD COLUMN {name} {definition}")).map_err(message)?;
        }
    }
    db.execute_batch("CREATE INDEX IF NOT EXISTS capture_hash ON capture(hash)").map_err(message)?;
    Ok(db)
}

pub fn asset_path(root: &Path, id: &str, thumbnail: bool) -> Option<PathBuf> {
    let value = id.parse::<i64>().ok()?;
    if value <= 0 || value.to_string() != id { return None; }
    let prefix = if thumbnail { "thumb-" } else { "" };
    Some(root.join(format!("{prefix}{value}.png")))
}

pub fn save(root: &Path, frame: Frame, copied: bool) -> AppResult<Capture> {
    match ingest(root, clipora_core::Origin::Own, frame, copied, None)? {
        Ingested::Created(capture) | Ingested::Reused(capture) => Ok(capture),
    }
}

pub fn ingest(root: &Path, origin: clipora_core::Origin, frame: Frame, copied: bool, source_app: Option<String>) -> AppResult<Ingested> {
    clipora_core::validate_ingest_frame(&frame, clipora_core::IngestLimits {
        max_dimension: u32::MAX, max_pixels: u64::MAX / 4, max_bytes: u64::MAX,
    }).map_err(|e| format!("Invalid capture: {e:?}"))?;
    let hash = clipora_core::content_hash(&frame);
    let mut db = database(root)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(message)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(message)?.as_millis() as i64;
    let existing = tx.query_row("SELECT id,width,height,created_at,copied,source,source_app,COALESCE(last_seen_at,created_at),seen_count FROM capture WHERE hash=?1 ORDER BY id LIMIT 1", params![hash.as_slice()], capture_from_row).optional().map_err(message)?;
    if let Some(mut capture) = existing {
        tx.execute("UPDATE capture SET last_seen_at=?1, seen_count=seen_count+1 WHERE id=?2", params![now, capture.id]).map_err(message)?;
        capture.last_seen_at = now;
        capture.seen_count += 1;
        tx.commit().map_err(message)?;
        return Ok(Ingested::Reused(capture));
    }
    let bytes = png(&frame)?;
    let buffer = image::RgbaImage::from_raw(frame.bounds.width, frame.bounds.height, frame.rgba)
        .ok_or("Invalid capture buffer")?;
    let thumbnail = image::DynamicImage::ImageRgba8(buffer).thumbnail(480, 300);
    let mut thumb = std::io::Cursor::new(Vec::new());
    thumbnail.write_to(&mut thumb, image::ImageFormat::Png).map_err(message)?;
    let source = match origin { clipora_core::Origin::Own => "clipora", clipora_core::Origin::External => "clipboard" };
    tx.execute("INSERT INTO capture(width,height,created_at,copied,hash,source,source_app,last_seen_at,seen_count) VALUES (?1,?2,?3,?4,?5,?6,?7,?3,1)",
        params![frame.bounds.width, frame.bounds.height, now, copied, hash.as_slice(), source, source_app]).map_err(message)?;
    let id = tx.last_insert_rowid().to_string();
    let original = asset_path(root, &id, false).ok_or("Invalid capture ID")?;
    let preview = asset_path(root, &id, true).ok_or("Invalid capture ID")?;
    fn publish(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        let pending = path.with_extension("part");
        let result = fs::write(&pending, bytes).and_then(|()| fs::rename(&pending, path));
        if result.is_err() { let _ = fs::remove_file(pending); }
        result
    }
    if let Err(e) = publish(&original, &bytes).and_then(|()| publish(&preview, &thumb.into_inner())) {
        let _ = fs::remove_file(original);
        let _ = fs::remove_file(preview);
        return Err(message(e));
    }
    if let Err(e) = tx.commit() {
        let _ = fs::remove_file(original);
        let _ = fs::remove_file(preview);
        return Err(message(e));
    }
    Ok(Ingested::Created(Capture { id, width: frame.bounds.width, height: frame.bounds.height, created_at: now, copied, source: source.into(), source_app, last_seen_at: now, seen_count: 1 }))
}

pub fn delete(root: &Path, id: &str) -> AppResult<()> {
    let value = id.parse::<i64>().map_err(|_| "Invalid capture ID".to_string())?;
    if value <= 0 || value.to_string() != id { return Err("Invalid capture ID".into()); }
    let mut db = database(root)?;
    let tx = db.transaction().map_err(message)?;
    tx.execute("DELETE FROM capture WHERE id = ?1", params![value]).map_err(message)?;
    let rows: i64 = tx.query_row("SELECT changes()", [], |row| row.get(0)).map_err(message)?;
    if rows == 0 { return Err("Capture not found".into()); }
    if let Some(original) = asset_path(root, id, false) { let _ = fs::remove_file(&original); }
    if let Some(preview) = asset_path(root, id, true) { let _ = fs::remove_file(&preview); }
    tx.commit().map_err(message)?;
    Ok(())
}

pub fn get(root: &Path, id: &str) -> AppResult<Capture> {
    asset_path(root, id, false).ok_or("Invalid capture ID")?;
    let db = database(root)?;
    db.query_row("SELECT id,width,height,created_at,copied,source,source_app,COALESCE(last_seen_at,created_at),seen_count FROM capture WHERE id=?1", params![id], capture_from_row)
        .optional().map_err(message)?.ok_or("Capture not found".into())
}

pub fn save_copy(root: &Path, pictures: &Path, id: &str) -> AppResult<PathBuf> {
    use std::io::Write;
    get(root, id)?;
    let bytes = fs::read(asset_path(root, id, false).ok_or("Invalid capture ID")?).map_err(message)?;
    let directory = pictures.join("Clipora");
    fs::create_dir_all(&directory).map_err(message)?;
    for suffix in 0..u32::MAX {
        let path = directory.join(format!("Clipora-{id}-{suffix}.png"));
        match fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => { file.write_all(&bytes).map_err(message)?; return Ok(path); }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(message(e)),
        }
    }
    Err("No unique filename available".into())
}

pub fn list(root: &Path) -> AppResult<Vec<Capture>> {
    let db = database(root)?;
    let mut statement = db.prepare("SELECT id,width,height,created_at,copied,source,source_app,COALESCE(last_seen_at,created_at),seen_count FROM capture ORDER BY id DESC LIMIT 200").map_err(message)?;
    statement.query_map([], capture_from_row).map_err(message)?.collect::<Result<_, _>>().map_err(message)
}

pub fn list_shelf_history(root: &Path, days: u32, now: i64) -> AppResult<Vec<Capture>> {
    let cutoff = if days == 0 { i64::MIN } else { now.saturating_sub(i64::from(days) * 86_400_000) };
    let db = database(root)?;
    let mut statement = db.prepare("SELECT id,width,height,created_at,copied,source,source_app,COALESCE(last_seen_at,created_at),seen_count FROM capture WHERE created_at >= ?1 ORDER BY created_at DESC, id DESC LIMIT 500").map_err(message)?;
    statement.query_map([cutoff], capture_from_row).map_err(message)?.collect::<Result<_, _>>().map_err(message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use clipora_core::Rect;

    fn fixture() -> PathBuf {
        std::env::temp_dir().join(format!("clipora-ingest-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()))
    }

    fn frame(width: u32, height: u32, rgba: Vec<u8>) -> Frame {
        Frame { bounds: Rect { x: 0, y: 0, width, height }, rgba }
    }

    #[test]
    fn shelf_history_filters_days_orders_and_caps_without_deleting() {
        let root = fixture();
        let db = database(&root).unwrap();
        for id in 1..=502 { db.execute("INSERT INTO capture(width,height,created_at,copied) VALUES (1,1,?1,0)", [id * 86_400_000_i64]).unwrap(); }
        drop(db);
        let now = 502 * 86_400_000_i64;
        let recent = list_shelf_history(&root, 3, now).unwrap();
        assert_eq!(recent.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["502", "501", "500", "499"]);
        let all = list_shelf_history(&root, 0, now).unwrap();
        assert_eq!(all.len(), 500);
        assert_eq!(all.first().unwrap().id, "502");
        assert_eq!(all.last().unwrap().id, "3");
        assert_eq!(get(&root, "1").unwrap().id, "1");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn ingest_deduplicates_and_distinguishes_content_and_dimensions() {
        use clipora_core::Origin;
        let root = fixture();
        let first = frame(2, 1, vec![1; 8]);
        let created = match ingest(&root, Origin::Own, first.clone(), true, None).unwrap() { Ingested::Created(c) => c, _ => panic!("expected created") };
        let files = fs::read_dir(&root).unwrap().count();
        let reused = match ingest(&root, Origin::External, first, false, Some("other".into())).unwrap() { Ingested::Reused(c) => c, _ => panic!("expected reused") };
        assert_eq!(reused.id, created.id);
        assert_eq!(reused.seen_count, 2);
        assert_eq!(reused.source, "clipora");
        assert_eq!(reused.source_app, None);
        assert!(reused.copied);
        assert_eq!(list(&root).unwrap().len(), 1);
        assert_eq!(fs::read_dir(&root).unwrap().count(), files);
        assert!(matches!(ingest(&root, Origin::Own, frame(2, 1, vec![2; 8]), false, None).unwrap(), Ingested::Created(_)));
        assert!(matches!(ingest(&root, Origin::Own, frame(1, 2, vec![1; 8]), false, None).unwrap(), Ingested::Created(_)));
        assert_eq!(list(&root).unwrap().len(), 3);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn external_metadata_and_invalid_frames() {
        use clipora_core::Origin;
        let root = fixture();
        for bad in [frame(0, 1, vec![]), frame(1, 1, vec![0; 3])] {
            assert!(ingest(&root, Origin::External, bad, false, None).is_err());
            assert!(!root.exists());
        }
        let record = match ingest(&root, Origin::External, frame(1, 1, vec![5; 4]), false, Some("editor".into())).unwrap() { Ingested::Created(c) => c, _ => panic!("expected created") };
        let listed = list(&root).unwrap().pop().unwrap();
        assert_eq!(record.source, "clipboard");
        assert_eq!(listed.source, "clipboard");
        assert_eq!(listed.source_app.as_deref(), Some("editor"));
        assert_eq!(listed.last_seen_at, listed.created_at);
        assert_eq!(listed.seen_count, 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn legacy_null_hash_is_never_reused() {
        let root = fixture();
        let db = database(&root).unwrap();
        db.execute("INSERT INTO capture(width,height,created_at,copied) VALUES (1,1,123,0)", []).unwrap();
        drop(db);
        let old = list(&root).unwrap().pop().unwrap();
        assert_eq!(old.last_seen_at, 123);
        assert!(matches!(ingest(&root, clipora_core::Origin::Own, frame(1, 1, vec![0; 4]), false, None).unwrap(), Ingested::Created(_)));
        assert_eq!(list(&root).unwrap().len(), 2);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn migration_preserves_legacy_rows_and_is_idempotent() {
        let root = std::env::temp_dir().join(format!("clipora-migration-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir_all(&root).unwrap();
        let db = Connection::open(root.join("history.sqlite3")).unwrap();
        db.execute_batch("CREATE TABLE capture (id INTEGER PRIMARY KEY AUTOINCREMENT, width INTEGER NOT NULL, height INTEGER NOT NULL, created_at INTEGER NOT NULL, copied INTEGER NOT NULL); INSERT INTO capture VALUES (1,2,3,123,1);").unwrap();
        drop(db);
        for _ in 0..2 {
            let rows = list(&root).unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!((rows[0].id.as_str(), rows[0].width, rows[0].height, rows[0].created_at, rows[0].copied), ("1", 2, 3, 123, true));
            let db = database(&root).unwrap();
            let (hash, source, count): (Option<Vec<u8>>, String, i64) = db.query_row("SELECT hash,source,seen_count FROM capture WHERE id=1", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap();
            assert_eq!((hash, source.as_str(), count), (None, "clipora", 1));
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn asset_keys_never_accept_paths_or_noncanonical_ids() {
        for key in ["../secret", "1/2", "0", "-1", "01", "1.png", "%31"] {
            assert!(asset_path(Path::new("data"), key, false).is_none(), "{key}");
        }
        assert_eq!(asset_path(Path::new("data"), "12", true), Some(Path::new("data").join("thumb-12.png")));
    }

    #[test]
    fn saves_and_reopens_png_history_with_alpha() {
        let fixture = std::env::temp_dir().join(format!("clipora-test-{}-{:?}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        let rgba = vec![250, 15, 35, 80, 7, 13, 29, 255];
        let record = save(&fixture, Frame { bounds: Rect { x: -2, y: 1, width: 2, height: 1 }, rgba: rgba.clone() }, false).unwrap();
        let history = list(&fixture).unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].id, record.id);
        assert!(!history[0].copied);
        assert_eq!(image::open(asset_path(&fixture, &record.id, false).unwrap()).unwrap().into_rgba8().into_raw(), rgba);
        assert!(asset_path(&fixture, &record.id, true).unwrap().is_file());
        fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn finds_history_capture_and_saves_unique_png_copies() {
        let root = fixture();
        let record = save(&root, frame(1, 1, vec![4, 5, 6, 255]), false).unwrap();
        assert_eq!(get(&root, &record.id).unwrap().id, record.id);
        assert!(get(&root, "../bad").is_err());
        let pictures = root.join("pictures");
        let first = save_copy(&root, &pictures, &record.id).unwrap();
        let second = save_copy(&root, &pictures, &record.id).unwrap();
        assert_ne!(first, second);
        assert_eq!(fs::read(&first).unwrap(), fs::read(asset_path(&root, &record.id, false).unwrap()).unwrap());
        assert_eq!(fs::read(&second).unwrap(), fs::read(&first).unwrap());
        assert!(save_copy(&root, &pictures, "../bad").is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn delete_removes_row_and_both_asset_files() {
        let root = fixture();
        let record = match ingest(&root, clipora_core::Origin::Own, frame(2, 2, vec![9; 16]), true, None).unwrap() {
            Ingested::Created(c) => c, _ => panic!("expected created"),
        };
        assert!(asset_path(&root, &record.id, false).unwrap().is_file());
        assert!(asset_path(&root, &record.id, true).unwrap().is_file());
        delete(&root, &record.id).unwrap();
        assert!(list(&root).unwrap().is_empty());
        assert!(!asset_path(&root, &record.id, false).unwrap().is_file());
        assert!(!asset_path(&root, &record.id, true).unwrap().is_file());
        assert!(delete(&root, &record.id).is_err());
        assert!(delete(&root, "../secret").is_err());
        assert!(delete(&root, "0").is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
