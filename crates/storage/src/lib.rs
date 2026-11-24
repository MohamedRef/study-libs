//! Read metadata and move SQLite snapshots using the app's connection and schema.

use rusqlite::{Connection, OptionalExtension};

/// The string stored for the key, or no row. This function never changes the
/// schema or stores a default value as a side effect.
pub fn read_meta(conn: &Connection, key: &str) -> rusqlite::Result<Option<String>> {
    conn.query_row("SELECT value FROM meta WHERE key = ?1", [key], |row| {
        row.get(0)
    })
    .optional()
}

/// Open the application's existing SQLite image in memory. An empty image
/// starts a new database. The caller decides which migrations may run.
pub fn open_snapshot(bytes: &[u8]) -> rusqlite::Result<Connection> {
    let mut conn = Connection::open_in_memory()?;
    if !bytes.is_empty() {
        conn.deserialize_read_exact(rusqlite::MAIN_DB, bytes, bytes.len(), false)?;
    }
    Ok(conn)
}

/// Capture the database image and the current connection's change marker.
pub fn snapshot(conn: &mut Connection) -> rusqlite::Result<(u64, Vec<u8>)> {
    let changes = conn.total_changes();
    let bytes = conn.serialize(rusqlite::MAIN_DB)?.to_vec();
    Ok((changes, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previous_snapshot_keeps_legacy_schema_and_unsent_changes() {
        let mut db = open_snapshot(&[]).unwrap();
        db.execute_batch(
            "PRAGMA user_version = 1;
             CREATE TABLE pending (id INTEGER PRIMARY KEY, payload TEXT);
             INSERT INTO pending VALUES (7, 'unsent');",
        )
        .unwrap();
        let (changes, bytes) = snapshot(&mut db).unwrap();
        assert_eq!(changes, 1);

        let restored = open_snapshot(&bytes).unwrap();
        let version: u32 = restored
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        let operation: String = restored
            .query_row("SELECT payload FROM pending WHERE id = 7", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(version, 1);
        assert_eq!(operation, "unsent");
        assert_eq!(restored.total_changes(), 0);
    }

    #[test]
    fn legacy_metadata_can_be_read_with_writes_disabled() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             INSERT INTO meta VALUES ('last_seq', '14');
             PRAGMA query_only = ON;",
        )
        .unwrap();
        assert_eq!(read_meta(&db, "last_seq").unwrap(), Some("14".to_owned()));
        assert_eq!(read_meta(&db, "missing").unwrap(), None);
        assert_eq!(read_meta(&db, "'last_seq'").unwrap(), None);
    }
}
