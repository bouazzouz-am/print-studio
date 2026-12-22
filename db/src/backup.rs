//! Local database snapshots for migration safety (PRD §5.2, AC-13, ADR-001).
//!
//! A snapshot is a standalone SQLite database produced with SQLite's online
//! backup API, so it captures a consistent view of the live connection even in
//! WAL mode. The startup sequence is:
//!
//! 1. [`crate::connection::open_connection`] — apply the mandatory PRAGMAs.
//! 2. [`create_snapshot`] — copy the database next to itself.
//! 3. [`crate::migrations::migrate`] — apply pending migrations.
//!
//! If a migration fails, [`restore_snapshot`] puts the database back to the
//! snapshot and re-applies the mandatory PRAGMAs (the wiring that calls it
//! lands at M0-P3.15). Snapshots are plain SQLite files; the `.pdbak` export
//! archive, encryption, PDFs, and scheduling are out of scope here.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rusqlite::backup::NO_PROGRESS;
use rusqlite::{Connection, Error as SqliteError, MAIN_DB, OpenFlags};

use crate::connection::{ConnectionError, configure_connection};

/// Suffix appended to the snapshot path while the copy is being written.
const TEMP_SUFFIX: &str = ".tmp";
/// SQLite sidecar suffixes that must never outlive a replaced snapshot.
const SIDECAR_SUFFIXES: [&str; 2] = ["-wal", "-shm"];

/// Metadata for a snapshot created by [`create_snapshot`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    path: PathBuf,
    size_bytes: u64,
}

impl Snapshot {
    /// Absolute or caller-relative path of the snapshot file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Size of the snapshot file in bytes.
    #[must_use]
    pub fn size_bytes(&self) -> u64 {
        self.size_bytes
    }
}

/// Errors from creating, verifying, or restoring a snapshot.
#[derive(Debug)]
pub enum BackupError {
    /// SQLite failed while copying or restoring the database.
    Sqlite(SqliteError),
    /// The connection could not re-apply its mandatory PRAGMAs after a restore.
    Connection(ConnectionError),
    /// A filesystem operation failed.
    Io {
        /// Operation that failed, for logs.
        operation: &'static str,
        /// Path involved.
        path: PathBuf,
        /// Underlying I/O error.
        source: io::Error,
    },
    /// The caller passed a path that cannot be used as a snapshot.
    InvalidPath {
        /// Rejected path.
        path: PathBuf,
        /// Static reason safe to log.
        reason: &'static str,
    },
    /// The snapshot file does not exist.
    SnapshotMissing {
        /// Missing path.
        path: PathBuf,
    },
    /// The file is not a usable, internally consistent SQLite database.
    SnapshotInvalid {
        /// Rejected path.
        path: PathBuf,
        /// `integrity_check` output or SQLite error text.
        detail: String,
    },
}

impl BackupError {
    /// Stable machine-readable code for logs and future error mapping.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Sqlite(_) => "SQLITE",
            Self::Connection(_) => "CONNECTION",
            Self::Io { .. } => "IO",
            Self::InvalidPath { .. } => "INVALID_PATH",
            Self::SnapshotMissing { .. } => "SNAPSHOT_MISSING",
            Self::SnapshotInvalid { .. } => "SNAPSHOT_INVALID",
        }
    }
}

impl fmt::Display for BackupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(error) => write!(f, "SQLite error: {error}"),
            Self::Connection(error) => write!(f, "connection error: {error}"),
            Self::Io {
                operation,
                path,
                source,
            } => write!(f, "{operation} failed for {}: {source}", path.display()),
            Self::InvalidPath { path, reason } => {
                write!(f, "invalid snapshot path {}: {reason}", path.display())
            }
            Self::SnapshotMissing { path } => {
                write!(f, "snapshot {} does not exist", path.display())
            }
            Self::SnapshotInvalid { path, detail } => {
                write!(f, "snapshot {} is invalid: {detail}", path.display())
            }
        }
    }
}

impl std::error::Error for BackupError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sqlite(error) => Some(error),
            Self::Connection(error) => Some(error),
            Self::Io { source, .. } => Some(source),
            Self::InvalidPath { .. }
            | Self::SnapshotMissing { .. }
            | Self::SnapshotInvalid { .. } => None,
        }
    }
}

impl From<SqliteError> for BackupError {
    fn from(error: SqliteError) -> Self {
        Self::Sqlite(error)
    }
}

/// Creates a consistent snapshot of `conn` at `snapshot_path`.
///
/// The copy is written to a temporary sibling file, verified with
/// `PRAGMA integrity_check`, and only then renamed over `snapshot_path`, so an
/// interrupted snapshot never leaves a half-written file in place. An existing
/// snapshot is replaced atomically.
///
/// # Errors
/// Returns [`BackupError::InvalidPath`] when `snapshot_path` is the live
/// database file, [`BackupError::Sqlite`] when the copy fails,
/// [`BackupError::SnapshotInvalid`] when the copy does not verify, and
/// [`BackupError::Io`] when the file cannot be replaced.
pub fn create_snapshot(
    conn: &Connection,
    snapshot_path: impl AsRef<Path>,
) -> Result<Snapshot, BackupError> {
    let snapshot_path = snapshot_path.as_ref();
    reject_database_path(conn, snapshot_path)?;

    let temp_path = temporary_path(snapshot_path)?;
    remove_database_files(&temp_path);

    let outcome = conn
        .backup(MAIN_DB, &temp_path, NO_PROGRESS)
        .map_err(BackupError::Sqlite)
        .and_then(|()| verify_snapshot(&temp_path))
        .and_then(|()| replace_file(&temp_path, snapshot_path));
    if let Err(error) = outcome {
        remove_database_files(&temp_path);
        return Err(error);
    }

    // A replaced snapshot must not inherit sidecars from a previous file.
    remove_sidecars(&temp_path);
    remove_sidecars(snapshot_path);

    let metadata = fs::metadata(snapshot_path).map_err(|source| BackupError::Io {
        operation: "read snapshot metadata",
        path: snapshot_path.to_path_buf(),
        source,
    })?;
    Ok(Snapshot {
        path: snapshot_path.to_path_buf(),
        size_bytes: metadata.len(),
    })
}

/// Restores `conn` from the snapshot at `snapshot_path`.
///
/// The snapshot is verified before the live database is touched, so a missing
/// or corrupt snapshot leaves the current data intact. After the copy the
/// mandatory PRAGMAs are re-applied (the snapshot is a rollback-journal file)
/// and the restored database is checked for integrity.
///
/// # Errors
/// Returns [`BackupError::SnapshotMissing`] or
/// [`BackupError::SnapshotInvalid`] when the snapshot is unusable,
/// [`BackupError::InvalidPath`] when it is the live database file, and
/// [`BackupError::Sqlite`] / [`BackupError::Connection`] when SQLite fails.
pub fn restore_snapshot(
    conn: &mut Connection,
    snapshot_path: impl AsRef<Path>,
) -> Result<(), BackupError> {
    let snapshot_path = snapshot_path.as_ref();
    reject_database_path(conn, snapshot_path)?;
    verify_snapshot(snapshot_path)?;

    conn.restore(MAIN_DB, snapshot_path, NO_PROGRESS)?;
    configure_connection(conn).map_err(BackupError::Connection)?;

    let detail: String = conn.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if detail.eq_ignore_ascii_case("ok") {
        Ok(())
    } else {
        Err(BackupError::SnapshotInvalid {
            path: snapshot_path.to_path_buf(),
            detail: format!("restored database failed integrity_check: {detail}"),
        })
    }
}

/// Verifies that `path` is a readable, internally consistent SQLite database.
///
/// The file is opened read-only and checked with `PRAGMA integrity_check`.
///
/// # Errors
/// Returns [`BackupError::SnapshotMissing`] when the file is absent,
/// [`BackupError::SnapshotInvalid`] when it is not a regular file, cannot be
/// opened as SQLite, or fails the integrity check, and [`BackupError::Io`]
/// when the file cannot be inspected.
pub fn verify_snapshot(path: impl AsRef<Path>) -> Result<(), BackupError> {
    let path = path.as_ref();
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => {
            return Err(BackupError::SnapshotInvalid {
                path: path.to_path_buf(),
                detail: "not a regular file".to_owned(),
            });
        }
        Err(source) if source.kind() == io::ErrorKind::NotFound => {
            return Err(BackupError::SnapshotMissing {
                path: path.to_path_buf(),
            });
        }
        Err(source) => {
            return Err(BackupError::Io {
                operation: "inspect snapshot",
                path: path.to_path_buf(),
                source,
            });
        }
    }

    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|error| invalid(path, &error))?;
    match conn.query_row("PRAGMA integrity_check", [], |row| row.get::<_, String>(0)) {
        Ok(detail) if detail.eq_ignore_ascii_case("ok") => Ok(()),
        Ok(detail) => Err(BackupError::SnapshotInvalid {
            path: path.to_path_buf(),
            detail,
        }),
        Err(error) => Err(invalid(path, &error)),
    }
}

fn invalid(path: &Path, error: &SqliteError) -> BackupError {
    BackupError::SnapshotInvalid {
        path: path.to_path_buf(),
        detail: error.to_string(),
    }
}

fn reject_database_path(conn: &Connection, snapshot_path: &Path) -> Result<(), BackupError> {
    let Some(database_path) = conn.path() else {
        return Ok(());
    };
    if database_path.is_empty() {
        // In-memory or temporary database: no file to collide with.
        return Ok(());
    }
    if same_path(Path::new(database_path), snapshot_path) {
        return Err(BackupError::InvalidPath {
            path: snapshot_path.to_path_buf(),
            reason: "snapshot path is the live database file",
        });
    }
    Ok(())
}

/// Compares two paths after resolving existing files and parent directories.
fn same_path(left: &Path, right: &Path) -> bool {
    fn resolve(path: &Path) -> Option<PathBuf> {
        if path.exists() {
            return path.canonicalize().ok();
        }
        let name = path.file_name()?;
        let parent = path.parent()?;
        let parent = if parent.as_os_str().is_empty() {
            std::env::current_dir().ok()?
        } else {
            parent.canonicalize().ok()?
        };
        Some(parent.join(name))
    }

    match (resolve(left), resolve(right)) {
        (Some(left), Some(right)) => left == right,
        _ => false,
    }
}

fn temporary_path(path: &Path) -> Result<PathBuf, BackupError> {
    let Some(name) = path.file_name() else {
        return Err(BackupError::InvalidPath {
            path: path.to_path_buf(),
            reason: "snapshot path has no file name",
        });
    };
    let mut temp_name = name.to_os_string();
    temp_name.push(TEMP_SUFFIX);
    Ok(path.with_file_name(temp_name))
}

fn replace_file(from: &Path, to: &Path) -> Result<(), BackupError> {
    fs::rename(from, to).map_err(|source| BackupError::Io {
        operation: "replace snapshot",
        path: to.to_path_buf(),
        source,
    })
}

fn remove_database_files(path: &Path) {
    let _ = fs::remove_file(path);
    remove_sidecars(path);
}

fn remove_sidecars(path: &Path) {
    for suffix in SIDECAR_SUFFIXES {
        let mut sidecar = path.as_os_str().to_os_string();
        sidecar.push(suffix);
        let _ = fs::remove_file(PathBuf::from(sidecar));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connection::{FOREIGN_KEYS_ON, JOURNAL_MODE_WAL, SYNCHRONOUS_FULL, open_connection};
    use std::sync::atomic::{AtomicU64, Ordering};

    const PROBE_DDL: &str = "CREATE TABLE probe (id INTEGER PRIMARY KEY, value TEXT NOT NULL);
         INSERT INTO probe (value) VALUES ('before');";

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new() -> Self {
            static NEXT_ID: AtomicU64 = AtomicU64::new(0);
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "print-studio-backup-test-{}-{id}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("temp directory should be created");
            Self { path }
        }

        fn join(&self, name: &str) -> PathBuf {
            self.path.join(name)
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn seeded_database(dir: &TempDir) -> (PathBuf, Connection) {
        let path = dir.join("app.sqlite3");
        let conn = open_connection(&path).expect("database should open");
        conn.execute_batch(PROBE_DDL)
            .expect("probe schema should be created");
        (path, conn)
    }

    fn probe_values(conn: &Connection) -> Vec<String> {
        let mut statement = conn
            .prepare("SELECT value FROM probe ORDER BY id")
            .expect("query should prepare");
        let rows = statement
            .query_map([], |row| row.get::<_, String>(0))
            .expect("query should run");
        rows.collect::<Result<_, _>>().expect("rows should read")
    }

    fn integrity(conn: &Connection) -> String {
        conn.query_row("PRAGMA integrity_check", [], |row| row.get(0))
            .expect("integrity_check should run")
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

    fn table_exists(conn: &Connection, name: &str) -> bool {
        conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            [name],
            |row| row.get::<_, i64>(0),
        )
        .expect("sqlite_master should be readable")
            > 0
    }

    #[test]
    fn snapshot_is_a_standalone_consistent_copy() {
        let dir = TempDir::new();
        let (_database_path, conn) = seeded_database(&dir);
        let snapshot_path = dir.join("app.pre-migration.sqlite3");

        let snapshot = create_snapshot(&conn, &snapshot_path).expect("snapshot should be created");
        assert_eq!(snapshot.path(), snapshot_path);
        assert!(snapshot.size_bytes() > 0);
        assert!(snapshot_path.is_file());
        assert!(!temporary_path(&snapshot_path).unwrap().exists());

        // Changing the source after the snapshot must not change the copy.
        conn.execute("INSERT INTO probe (value) VALUES ('after')", [])
            .expect("insert should succeed");
        conn.execute("DELETE FROM probe WHERE value = 'before'", [])
            .expect("delete should succeed");

        verify_snapshot(&snapshot_path).expect("snapshot should verify");
        let snapshot_conn =
            Connection::open_with_flags(&snapshot_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
                .expect("snapshot should open independently");
        assert_eq!(probe_values(&snapshot_conn), vec!["before".to_owned()]);
        assert_eq!(integrity(&snapshot_conn), "ok");
        assert_eq!(probe_values(&conn), vec!["after".to_owned()]);
    }

    #[test]
    fn restore_reverts_the_database_and_reapplies_pragmas() {
        let dir = TempDir::new();
        let (_database_path, mut conn) = seeded_database(&dir);
        let snapshot_path = dir.join("app.pre-migration.sqlite3");
        create_snapshot(&conn, &snapshot_path).expect("snapshot should be created");

        conn.execute_batch(
            "INSERT INTO probe (value) VALUES ('after');
             CREATE TABLE later (id INTEGER PRIMARY KEY);",
        )
        .expect("post-snapshot changes should apply");
        assert!(table_exists(&conn, "later"));

        restore_snapshot(&mut conn, &snapshot_path).expect("restore should succeed");

        assert_eq!(probe_values(&conn), vec!["before".to_owned()]);
        assert!(!table_exists(&conn, "later"));
        assert_required_pragmas(&conn);
        assert_eq!(integrity(&conn), "ok");
    }

    #[test]
    fn snapshot_can_be_refreshed_and_restored_repeatedly() {
        let dir = TempDir::new();
        let (_database_path, mut conn) = seeded_database(&dir);
        let snapshot_path = dir.join("app.pre-migration.sqlite3");

        create_snapshot(&conn, &snapshot_path).expect("first snapshot should be created");
        conn.execute("INSERT INTO probe (value) VALUES ('middle')", [])
            .expect("insert should succeed");
        create_snapshot(&conn, &snapshot_path).expect("second snapshot should replace the first");
        assert!(!temporary_path(&snapshot_path).unwrap().exists());

        conn.execute("INSERT INTO probe (value) VALUES ('after')", [])
            .expect("insert should succeed");
        restore_snapshot(&mut conn, &snapshot_path).expect("first restore should succeed");
        assert_eq!(
            probe_values(&conn),
            vec!["before".to_owned(), "middle".to_owned()]
        );

        conn.execute("INSERT INTO probe (value) VALUES ('again')", [])
            .expect("insert should succeed");
        restore_snapshot(&mut conn, &snapshot_path).expect("second restore should succeed");
        assert_eq!(
            probe_values(&conn),
            vec!["before".to_owned(), "middle".to_owned()]
        );
    }

    #[test]
    fn restore_rejects_missing_snapshot_and_keeps_data() {
        let dir = TempDir::new();
        let (_database_path, mut conn) = seeded_database(&dir);

        let error = restore_snapshot(&mut conn, dir.join("absent.sqlite3"))
            .expect_err("missing snapshot must be rejected");
        assert_eq!(error.code(), "SNAPSHOT_MISSING");
        assert_eq!(probe_values(&conn), vec!["before".to_owned()]);
        assert_required_pragmas(&conn);
    }

    #[test]
    fn restore_rejects_corrupt_snapshot_and_keeps_data() {
        let dir = TempDir::new();
        let (_database_path, mut conn) = seeded_database(&dir);
        let corrupt_path = dir.join("corrupt.sqlite3");
        fs::write(&corrupt_path, b"this is not a SQLite database")
            .expect("corrupt fixture should be written");

        let error = restore_snapshot(&mut conn, &corrupt_path)
            .expect_err("corrupt snapshot must be rejected");
        assert_eq!(error.code(), "SNAPSHOT_INVALID");
        assert_eq!(probe_values(&conn), vec!["before".to_owned()]);
        assert_required_pragmas(&conn);
    }

    #[test]
    fn verify_snapshot_reports_missing_invalid_and_valid_files() {
        let dir = TempDir::new();
        let (_database_path, conn) = seeded_database(&dir);
        let snapshot_path = dir.join("app.pre-migration.sqlite3");

        let missing =
            verify_snapshot(dir.join("absent.sqlite3")).expect_err("missing file must be rejected");
        assert_eq!(missing.code(), "SNAPSHOT_MISSING");

        let directory = verify_snapshot(dir.path()).expect_err("directory must be rejected");
        assert_eq!(directory.code(), "SNAPSHOT_INVALID");

        let junk_path = dir.join("junk.sqlite3");
        fs::write(&junk_path, b"junk").expect("junk fixture should be written");
        let junk = verify_snapshot(&junk_path).expect_err("junk file must be rejected");
        assert_eq!(junk.code(), "SNAPSHOT_INVALID");

        create_snapshot(&conn, &snapshot_path).expect("snapshot should be created");
        verify_snapshot(&snapshot_path).expect("snapshot should verify");
    }

    #[test]
    fn snapshot_path_cannot_be_the_live_database() {
        let dir = TempDir::new();
        let (database_path, mut conn) = seeded_database(&dir);

        let create = create_snapshot(&conn, &database_path)
            .expect_err("the live database cannot be its own snapshot");
        assert_eq!(create.code(), "INVALID_PATH");

        let restore = restore_snapshot(&mut conn, &database_path)
            .expect_err("the live database cannot be its own snapshot");
        assert_eq!(restore.code(), "INVALID_PATH");

        assert_eq!(probe_values(&conn), vec!["before".to_owned()]);
        assert_eq!(integrity(&conn), "ok");
    }

    #[test]
    fn snapshot_rejects_paths_without_a_file_name() {
        let dir = TempDir::new();
        let (_database_path, conn) = seeded_database(&dir);

        let error = create_snapshot(&conn, Path::new("")).expect_err("empty path must be rejected");
        assert_eq!(error.code(), "INVALID_PATH");
    }
}
