//! Read infrastructure metadata using the app's connection and transaction.

#[cfg(not(target_arch = "wasm32"))]
use rusqlite::{Connection, OptionalExtension};

/// The string stored for the key, or no row. This function never changes the
/// schema or stores a default value as a side effect.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_meta(conn: &Connection, key: &str) -> rusqlite::Result<Option<String>> {
    conn.query_row("SELECT value FROM meta WHERE key = ?1", [key], |row| {
        row.get(0)
    })
    .optional()
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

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
