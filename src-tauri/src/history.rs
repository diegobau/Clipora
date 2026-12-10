use clipora_core::Frame;
use image::{ImageEncoder, codecs::png::PngEncoder};
use rusqlite::{Connection, params};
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
    let mut db = database(root)?;
    let bytes = png(&frame)?;
    let buffer = image::RgbaImage::from_raw(frame.bounds.width, frame.bounds.height, frame.rgba)
        .ok_or("Invalid capture buffer")?;
    let thumbnail = image::DynamicImage::ImageRgba8(buffer).thumbnail(480, 300);
    let mut thumb = std::io::Cursor::new(Vec::new());
    thumbnail.write_to(&mut thumb, image::ImageFormat::Png).map_err(message)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(message)?.as_millis() as i64;
    let tx = db.transaction().map_err(message)?;
    tx.execute("INSERT INTO capture(width,height,created_at,copied) VALUES (?1,?2,?3,?4)",
        params![frame.bounds.width, frame.bounds.height, now, copied]).map_err(message)?;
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
    Ok(Capture { id, width: frame.bounds.width, height: frame.bounds.height, created_at: now, copied })
}

pub fn list(root: &Path) -> AppResult<Vec<Capture>> {
    let db = database(root)?;
    let mut statement = db.prepare("SELECT id,width,height,created_at,copied FROM capture ORDER BY id DESC LIMIT 200").map_err(message)?;
    statement.query_map([], |row| Ok(Capture {
        id: row.get::<_, i64>(0)?.to_string(),
        width: row.get(1)?, height: row.get(2)?, created_at: row.get(3)?, copied: row.get(4)?,
    })).map_err(message)?.collect::<Result<_, _>>().map_err(message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use clipora_core::Rect;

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
}
