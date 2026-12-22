//! Migration-failure restore test (PRD §5.2, AC-13, M0-P3.15).
//!
//! Exercises the startup sequence against a synthetic schema:
//! `open_connection` → `create_snapshot` → `run_migrations`; when a migration
//! fails, the snapshot is restored and the error is returned to the caller.
//! The database must reopen on the previous schema version with its data
//! intact, and a later startup with a fixed migration must move forward again.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use print_studio_db::{
    AppliedMigration, Migration, MigrationError, create_snapshot, open_connection,
    restore_snapshot, run_migrations, verify_snapshot,
};
use rusqlite::{Connection, OpenFlags};

const CREATE_CLIENTS: &str = "\
CREATE TABLE clients (
    id   INTEGER PRIMARY KEY,
    name TEXT NOT NULL
);
INSERT INTO clients (name) VALUES ('Atelier El Nour');";

const CREATE_JOBS: &str = "\
CREATE TABLE jobs (
    id        INTEGER PRIMARY KEY,
    client_id INTEGER NOT NULL REFERENCES clients(id)
);
INSERT INTO jobs (client_id) VALUES (1);";

const BROKEN_MIGRATION: &str = "ALTER TABLE missing_table ADD COLUMN phone TEXT;";

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "print-studio-migration-failure-test-{}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("temp directory should be created");
        Self { path }
    }

    fn join(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn schema_rows(conn: &Connection) -> Vec<(i64, String, String, String)> {
    let mut statement = conn
        .prepare(
            "SELECT version, name, checksum, applied_at
             FROM schema_migrations ORDER BY version",
        )
        .expect("query should prepare");
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })
        .expect("query should run");
    rows.collect::<Result<_, _>>().expect("rows should read")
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

fn client_names(conn: &Connection) -> Vec<String> {
    let mut statement = conn
        .prepare("SELECT name FROM clients ORDER BY id")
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
    assert_eq!(journal_mode.to_ascii_lowercase(), "wal");

    let foreign_keys: i64 = conn
        .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
        .expect("foreign_keys should be readable");
    assert_eq!(foreign_keys, 1);

    let synchronous: i64 = conn
        .query_row("PRAGMA synchronous", [], |row| row.get(0))
        .expect("synchronous should be readable");
    assert_eq!(synchronous, 2);
}

#[test]
fn failed_migration_restores_snapshot_and_previous_schema() {
    let dir = TempDir::new();
    let db_path = dir.join("app.sqlite3");
    let snapshot_path = dir.join("app.pre-migration.sqlite3");

    // Initial install: schema version 1 with existing data.
    {
        let mut conn = open_connection(&db_path).expect("database should open");
        let report = run_migrations(
            &mut conn,
            &[Migration::new(1, "create_clients", CREATE_CLIENTS)],
        )
        .expect("initial migration should apply");
        assert_eq!(report.previously_applied, 0);
        assert_eq!(report.newly_applied.len(), 1);
    }

    let applied_before = {
        let conn = open_connection(&db_path).expect("database should reopen");
        schema_rows(&conn)
    };
    assert_eq!(applied_before.len(), 1);
    assert_eq!(applied_before[0].0, 1);
    assert_eq!(applied_before[0].1, "create_clients");

    // Startup: snapshot before migrating, then run a set that fails at version 3.
    let mut conn = open_connection(&db_path).expect("database should open");
    let snapshot =
        create_snapshot(&conn, &snapshot_path).expect("pre-migration snapshot should be created");
    assert_eq!(snapshot.path(), snapshot_path);
    verify_snapshot(&snapshot_path).expect("snapshot should verify");

    // The snapshot holds the previous schema before any pending migration runs.
    let snapshot_conn =
        Connection::open_with_flags(&snapshot_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .expect("snapshot should open read-only");
    assert_eq!(schema_rows(&snapshot_conn), applied_before);
    assert!(table_exists(&snapshot_conn, "clients"));
    assert!(!table_exists(&snapshot_conn, "jobs"));

    let failing_set = [
        Migration::new(1, "create_clients", CREATE_CLIENTS),
        Migration::new(2, "create_jobs", CREATE_JOBS),
        Migration::new(3, "broken_migration", BROKEN_MIGRATION),
    ];
    let error = run_migrations(&mut conn, &failing_set).expect_err("migration 3 must fail");

    // Actionable error data: stable code, failing version/name, SQLite cause.
    assert_eq!(error.code(), "MIGRATION_FAILED");
    match &error {
        MigrationError::MigrationFailed {
            version,
            name,
            source,
        } => {
            assert_eq!(*version, 3);
            assert_eq!(name, "broken_migration");
            assert!(!source.to_string().trim().is_empty());
        }
        other => panic!("unexpected error: {other}"),
    }
    let message = error.to_string();
    assert!(message.contains("migration 3 (broken_migration)"));
    assert!(message.contains("failed"));

    // Failure handling: restore the pre-migration snapshot.
    restore_snapshot(&mut conn, &snapshot_path).expect("snapshot restore should succeed");
    drop(conn);

    // The app reopens on the previous schema version with its data intact.
    let mut conn = open_connection(&db_path).expect("database should reopen after restore");
    assert_eq!(schema_rows(&conn), applied_before);
    assert!(table_exists(&conn, "clients"));
    assert!(!table_exists(&conn, "jobs"));
    assert_eq!(client_names(&conn), vec!["Atelier El Nour".to_owned()]);
    assert_eq!(integrity(&conn), "ok");
    assert_required_pragmas(&conn);

    // A later startup with a fixed migration moves forward from version 1.
    let fixed_set = [
        Migration::new(1, "create_clients", CREATE_CLIENTS),
        Migration::new(2, "create_jobs", CREATE_JOBS),
    ];
    let report = run_migrations(&mut conn, &fixed_set).expect("fixed migrations should apply");
    assert_eq!(report.previously_applied, 1);
    assert_eq!(
        report.newly_applied,
        vec![AppliedMigration {
            version: 2,
            name: "create_jobs".to_owned(),
        }]
    );
    assert_eq!(schema_rows(&conn).len(), 2);
    assert!(table_exists(&conn, "jobs"));
    let jobs: i64 = conn
        .query_row("SELECT COUNT(*) FROM jobs", [], |row| row.get(0))
        .expect("jobs should be queryable");
    assert_eq!(jobs, 1);
}
