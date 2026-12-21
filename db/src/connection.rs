//! SQLite connection factory (PRD §5.2, ADR-001).
//!
//! Every connection opened through this module is configured with
//! `journal_mode=WAL`, `foreign_keys=ON`, and `synchronous=FULL`, and the
//! settings are verified before the connection is handed out.

use std::fmt;
use std::path::Path;

use rusqlite::{Connection, Error as SqliteError};

/// Required journal mode (reported lowercase by SQLite).
pub const JOURNAL_MODE_WAL: &str = "wal";
/// `PRAGMA foreign_keys` value for ON.
pub const FOREIGN_KEYS_ON: i64 = 1;
/// `PRAGMA synchronous` value for FULL.
pub const SYNCHRONOUS_FULL: i64 = 2;

/// Errors from opening or configuring a database connection.
#[derive(Debug)]
pub enum ConnectionError {
    /// SQLite failed to open or configure the connection.
    Sqlite(SqliteError),
    /// A required PRAGMA did not take the expected value.
    PragmaMismatch {
        /// PRAGMA name.
        pragma: &'static str,
        /// Expected value.
        expected: String,
        /// Value actually reported by SQLite.
        actual: String,
    },
}

impl fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(error) => write!(f, "SQLite error: {error}"),
            Self::PragmaMismatch {
                pragma,
                expected,
                actual,
            } => write!(f, "PRAGMA {pragma} is {actual}, expected {expected}"),
        }
    }
}

impl std::error::Error for ConnectionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sqlite(error) => Some(error),
            Self::PragmaMismatch { .. } => None,
        }
    }
}

impl From<SqliteError> for ConnectionError {
    fn from(error: SqliteError) -> Self {
        Self::Sqlite(error)
    }
}

fn mismatch(
    pragma: &'static str,
    expected: impl Into<String>,
    actual: impl Into<String>,
) -> ConnectionError {
    ConnectionError::PragmaMismatch {
        pragma,
        expected: expected.into(),
        actual: actual.into(),
    }
}

/// Applies and verifies the mandatory PRAGMAs on an existing connection.
///
/// # Errors
/// Returns [`ConnectionError::Sqlite`] when a PRAGMA cannot be executed, or
/// [`ConnectionError::PragmaMismatch`] when SQLite reports a value other than
/// `wal`, `1`, or `2` for journal mode, foreign keys, or synchronous.
pub fn configure_connection(conn: &Connection) -> Result<(), ConnectionError> {
    let journal_mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
    if !journal_mode.eq_ignore_ascii_case(JOURNAL_MODE_WAL) {
        return Err(mismatch("journal_mode", JOURNAL_MODE_WAL, journal_mode));
    }

    conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA synchronous = FULL;")?;

    let foreign_keys: i64 = conn.query_row("PRAGMA foreign_keys", [], |row| row.get(0))?;
    if foreign_keys != FOREIGN_KEYS_ON {
        return Err(mismatch("foreign_keys", "1", foreign_keys.to_string()));
    }

    let synchronous: i64 = conn.query_row("PRAGMA synchronous", [], |row| row.get(0))?;
    if synchronous != SYNCHRONOUS_FULL {
        return Err(mismatch("synchronous", "2", synchronous.to_string()));
    }

    Ok(())
}

/// Opens a SQLite database at `path` and applies the mandatory PRAGMAs.
///
/// # Errors
/// Returns [`ConnectionError::Sqlite`] when the database cannot be opened or
/// configured, or [`ConnectionError::PragmaMismatch`] when a required PRAGMA
/// does not take effect.
pub fn open_connection(path: impl AsRef<Path>) -> Result<Connection, ConnectionError> {
    let conn = Connection::open(path)?;
    configure_connection(&conn)?;
    Ok(conn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TempDb {
        path: PathBuf,
    }

    impl TempDb {
        fn new() -> Self {
            static NEXT_ID: AtomicU64 = AtomicU64::new(0);
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "print-studio-db-test-{}-{id}.sqlite3",
                std::process::id()
            ));
            let _ = std::fs::remove_file(&path);
            Self { path }
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempDb {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
            let _ = std::fs::remove_file(format!("{}-wal", self.path.display()));
            let _ = std::fs::remove_file(format!("{}-shm", self.path.display()));
        }
    }

    fn assert_required_pragmas(conn: &Connection) {
        let journal_mode: String = conn
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .expect("journal_mode should be readable");
        assert_eq!(journal_mode.to_ascii_lowercase(), JOURNAL_MODE_WAL);

        let foreign_keys: i64 = conn
            .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
            .expect("foreign_keys should be readable");
        assert_eq!(foreign_keys, FOREIGN_KEYS_ON);

        let synchronous: i64 = conn
            .query_row("PRAGMA synchronous", [], |row| row.get(0))
            .expect("synchronous should be readable");
        assert_eq!(synchronous, SYNCHRONOUS_FULL);
    }

    #[test]
    fn every_opened_connection_has_required_pragmas() {
        let db = TempDb::new();

        let first = open_connection(db.path()).expect("first connection should open");
        assert_required_pragmas(&first);

        let second = open_connection(db.path()).expect("second connection should open");
        assert_required_pragmas(&second);
        assert_required_pragmas(&first);

        // The database is usable after configuration.
        second
            .execute_batch("CREATE TABLE probe (id INTEGER PRIMARY KEY, value TEXT NOT NULL);")
            .expect("DDL should succeed");
        second
            .execute("INSERT INTO probe (value) VALUES (?1)", ["ok"])
            .expect("insert should succeed");
        let count: i64 = first
            .query_row("SELECT COUNT(*) FROM probe", [], |row| row.get(0))
            .expect("select should succeed");
        assert_eq!(count, 1);
    }

    #[test]
    fn foreign_keys_are_enforced() {
        let db = TempDb::new();
        let conn = open_connection(db.path()).expect("connection should open");
        conn.execute_batch(
            "CREATE TABLE parent (id INTEGER PRIMARY KEY);
             CREATE TABLE child (
                 id INTEGER PRIMARY KEY,
                 parent_id INTEGER NOT NULL REFERENCES parent(id)
             );",
        )
        .expect("schema should be created");

        let error = conn
            .execute("INSERT INTO child (parent_id) VALUES (999)", [])
            .expect_err("orphan child must be rejected");
        assert_eq!(
            error.sqlite_error_code(),
            Some(rusqlite::ErrorCode::ConstraintViolation)
        );
    }
}
