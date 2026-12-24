//! Forward-only, versioned SQL migrations (PRD §5.2, ADR-001, ADR-008).
//!
//! Migration SQL is embedded at compile time and applied in ascending version
//! order. Every pending migration and its `schema_migrations` row are written
//! in one transaction, so a failure leaves the database untouched. On startup
//! the runner verifies that the applied versions form a prefix of the embedded
//! set and that every checksum still matches; an edited, missing, or
//! out-of-order applied migration aborts the run with a typed error.

use std::fmt;
use std::fmt::Write as _;

use rusqlite::{Connection, Error as SqliteError, params};
use sha2::{Digest, Sha256};

/// Embedded production migration set, in strictly ascending version order.
///
/// Migration files live in `db/migrations/` and are embedded with
/// `include_str!` so the packaged application never reads SQL from disk at
/// runtime. Keep migration SQL LF-normalized (`.gitattributes`) so the
/// SHA-256 checksum recorded in `schema_migrations` is identical on every
/// platform checkout.
pub const MIGRATIONS: &[Migration] = &[Migration::new(
    1,
    "initial_schema",
    include_str!("../migrations/0001_initial_schema.sql"),
)];

const SCHEMA_MIGRATIONS_DDL: &str = "\
CREATE TABLE IF NOT EXISTS schema_migrations (
    version    INTEGER PRIMARY KEY NOT NULL,
    name       TEXT    NOT NULL,
    applied_at TEXT    NOT NULL,
    checksum   TEXT    NOT NULL
) STRICT;";

/// One embedded SQL migration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Migration {
    /// Positive, strictly increasing version (the primary key).
    pub version: i64,
    /// Stable snake_case name, persisted for diagnostics.
    pub name: &'static str,
    /// Full SQL text, embedded with `include_str!`.
    pub sql: &'static str,
}

impl Migration {
    /// Creates a migration definition.
    #[must_use]
    pub const fn new(version: i64, name: &'static str, sql: &'static str) -> Self {
        Self { version, name, sql }
    }
}

/// A migration that has been applied to the database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedMigration {
    /// Applied version.
    pub version: i64,
    /// Name recorded when the migration was applied.
    pub name: String,
}

/// Outcome of one [`run_migrations`] call.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MigrationReport {
    /// Number of migrations that were already applied and verified.
    pub previously_applied: usize,
    /// Migrations applied by this call, in execution order.
    pub newly_applied: Vec<AppliedMigration>,
}

impl MigrationReport {
    /// Returns `true` when this call applied no migration.
    #[must_use]
    pub fn is_up_to_date(&self) -> bool {
        self.newly_applied.is_empty()
    }
}

/// Errors from validating or running migrations.
#[derive(Debug)]
pub enum MigrationError {
    /// SQLite failed outside a single migration (bookkeeping table, reads, commit).
    Sqlite(SqliteError),
    /// One migration's SQL or bookkeeping insert failed; the whole run is rolled back.
    MigrationFailed {
        /// Version of the failing migration.
        version: i64,
        /// Name of the failing migration.
        name: String,
        /// Underlying SQLite error.
        source: SqliteError,
    },
    /// The embedded set is not positive, strictly ascending, and named.
    InvalidSet {
        /// Human-readable reason (static, safe to log).
        reason: &'static str,
    },
    /// An applied migration's SQL no longer matches the recorded checksum.
    ChecksumMismatch {
        /// Applied version whose checksum differs.
        version: i64,
        /// Checksum of the embedded SQL.
        expected: String,
        /// Checksum recorded in `schema_migrations`.
        found: String,
    },
    /// The database contains an applied version that this build does not know.
    UnknownAppliedMigration {
        /// Applied version missing from the embedded set.
        version: i64,
    },
    /// An applied version exists in the set but is not the next expected one.
    OutOfOrderAppliedMigration {
        /// Applied version found at an unexpected position.
        version: i64,
    },
}

impl MigrationError {
    /// Stable machine-readable code for logs and future error mapping.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Sqlite(_) => "SQLITE",
            Self::MigrationFailed { .. } => "MIGRATION_FAILED",
            Self::InvalidSet { .. } => "INVALID_MIGRATION_SET",
            Self::ChecksumMismatch { .. } => "MIGRATION_CHECKSUM_MISMATCH",
            Self::UnknownAppliedMigration { .. } => "UNKNOWN_APPLIED_MIGRATION",
            Self::OutOfOrderAppliedMigration { .. } => "OUT_OF_ORDER_MIGRATION",
        }
    }
}

impl fmt::Display for MigrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(error) => write!(f, "SQLite error: {error}"),
            Self::MigrationFailed {
                version,
                name,
                source,
            } => write!(f, "migration {version} ({name}) failed: {source}"),
            Self::InvalidSet { reason } => write!(f, "invalid migration set: {reason}"),
            Self::ChecksumMismatch {
                version,
                expected,
                found,
            } => write!(
                f,
                "migration {version} checksum is {found}, expected {expected}"
            ),
            Self::UnknownAppliedMigration { version } => write!(
                f,
                "migration {version} is applied in the database but missing from this build"
            ),
            Self::OutOfOrderAppliedMigration { version } => write!(
                f,
                "migration {version} is applied out of order; the database is not a prefix of this build's migrations"
            ),
        }
    }
}

impl std::error::Error for MigrationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sqlite(error) => Some(error),
            Self::MigrationFailed { source, .. } => Some(source),
            Self::InvalidSet { .. }
            | Self::ChecksumMismatch { .. }
            | Self::UnknownAppliedMigration { .. }
            | Self::OutOfOrderAppliedMigration { .. } => None,
        }
    }
}

impl From<SqliteError> for MigrationError {
    fn from(error: SqliteError) -> Self {
        Self::Sqlite(error)
    }
}

/// Lowercase-hex SHA-256 of the exact migration SQL bytes.
fn checksum(sql: &str) -> String {
    let digest = Sha256::digest(sql.as_bytes());
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest.iter() {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

fn validate(migrations: &[Migration]) -> Result<(), MigrationError> {
    let mut previous = 0;
    for migration in migrations {
        if migration.version <= 0 {
            return Err(MigrationError::InvalidSet {
                reason: "versions must be positive",
            });
        }
        if migration.version <= previous {
            return Err(MigrationError::InvalidSet {
                reason: "versions must be strictly ascending",
            });
        }
        if migration.name.trim().is_empty() {
            return Err(MigrationError::InvalidSet {
                reason: "names must not be empty",
            });
        }
        if migration.sql.trim().is_empty() {
            return Err(MigrationError::InvalidSet {
                reason: "SQL must not be empty",
            });
        }
        previous = migration.version;
    }
    Ok(())
}

struct AppliedRow {
    version: i64,
    checksum: String,
}

fn read_applied(conn: &Connection) -> Result<Vec<AppliedRow>, SqliteError> {
    let mut statement =
        conn.prepare("SELECT version, checksum FROM schema_migrations ORDER BY version")?;
    let rows = statement.query_map([], |row| {
        Ok(AppliedRow {
            version: row.get(0)?,
            checksum: row.get(1)?,
        })
    })?;
    rows.collect()
}

fn failed(migration: &Migration, source: SqliteError) -> MigrationError {
    MigrationError::MigrationFailed {
        version: migration.version,
        name: migration.name.to_owned(),
        source,
    }
}

/// Applies `migrations` forward-only and returns what changed.
///
/// The bookkeeping table, pending migrations, and their rows are written in a
/// single transaction; any error rolls the whole run back. Applied versions
/// must form a prefix of `migrations` and keep their original checksums.
///
/// # Errors
/// Returns [`MigrationError`] when the set is invalid, SQLite fails, a
/// migration fails, or the database does not match the embedded history.
pub fn run_migrations(
    conn: &mut Connection,
    migrations: &[Migration],
) -> Result<MigrationReport, MigrationError> {
    validate(migrations)?;

    let tx = conn.transaction()?;
    tx.execute_batch(SCHEMA_MIGRATIONS_DDL)?;
    let applied = read_applied(&tx)?;

    for (index, row) in applied.iter().enumerate() {
        let Some(migration) = migrations.get(index) else {
            return Err(MigrationError::UnknownAppliedMigration {
                version: row.version,
            });
        };
        if migration.version != row.version {
            let known = migrations
                .iter()
                .any(|candidate| candidate.version == row.version);
            return Err(if known {
                MigrationError::OutOfOrderAppliedMigration {
                    version: row.version,
                }
            } else {
                MigrationError::UnknownAppliedMigration {
                    version: row.version,
                }
            });
        }
        let expected = checksum(migration.sql);
        if expected != row.checksum {
            return Err(MigrationError::ChecksumMismatch {
                version: row.version,
                expected,
                found: row.checksum.clone(),
            });
        }
    }

    let mut newly_applied = Vec::with_capacity(migrations.len().saturating_sub(applied.len()));
    for migration in &migrations[applied.len()..] {
        tx.execute_batch(migration.sql)
            .map_err(|source| failed(migration, source))?;
        tx.execute(
            "INSERT INTO schema_migrations (version, name, applied_at, checksum)
             VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), ?3)",
            params![migration.version, migration.name, checksum(migration.sql)],
        )
        .map_err(|source| failed(migration, source))?;
        newly_applied.push(AppliedMigration {
            version: migration.version,
            name: migration.name.to_owned(),
        });
    }

    let previously_applied = applied.len();
    tx.commit()?;
    Ok(MigrationReport {
        previously_applied,
        newly_applied,
    })
}

/// Startup hook: applies the embedded [`MIGRATIONS`] set.
///
/// Call once after opening the connection (and, from M0-P3.14, after the
/// pre-migration snapshot).
///
/// # Errors
/// See [`run_migrations`].
pub fn migrate(conn: &mut Connection) -> Result<MigrationReport, MigrationError> {
    run_migrations(conn, MIGRATIONS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connection::open_connection;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    const CREATE_PROBE: &str = "CREATE TABLE probe (id INTEGER PRIMARY KEY, value TEXT NOT NULL);";
    const SEED_PROBE: &str = "INSERT INTO probe (value) VALUES ('seeded');";

    struct TempDb {
        path: PathBuf,
    }

    impl TempDb {
        fn new() -> Self {
            static NEXT_ID: AtomicU64 = AtomicU64::new(0);
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "print-studio-migrations-test-{}-{id}.sqlite3",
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

    fn two_step_set() -> [Migration; 2] {
        [
            Migration::new(1, "create_probe", CREATE_PROBE),
            Migration::new(2, "seed_probe", SEED_PROBE),
        ]
    }

    fn applied_rows(conn: &Connection) -> Vec<(i64, String, String, String)> {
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

    fn is_rfc3339_utc(value: &str) -> bool {
        let bytes = value.as_bytes();
        bytes.len() == 24
            && bytes[4] == b'-'
            && bytes[7] == b'-'
            && bytes[10] == b'T'
            && bytes[13] == b':'
            && bytes[16] == b':'
            && bytes[19] == b'.'
            && bytes[23] == b'Z'
    }

    #[test]
    fn startup_hook_creates_bookkeeping_table_and_is_idempotent() {
        let db = TempDb::new();
        let mut conn = open_connection(db.path()).expect("connection should open");

        let first = migrate(&mut conn).expect("first startup migration should succeed");
        assert_eq!(first.previously_applied, 0);
        assert_eq!(first.newly_applied.len(), MIGRATIONS.len());

        let second = migrate(&mut conn).expect("second startup migration should succeed");
        assert_eq!(second.previously_applied, MIGRATIONS.len());
        assert!(second.is_up_to_date());

        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .expect("bookkeeping table should exist");
        assert_eq!(count, MIGRATIONS.len() as i64);
    }

    #[test]
    fn applies_migrations_in_order_and_records_checksums() {
        let db = TempDb::new();
        let mut conn = open_connection(db.path()).expect("connection should open");

        let report = run_migrations(&mut conn, &two_step_set()).expect("migrations should apply");
        assert_eq!(report.previously_applied, 0);
        assert_eq!(
            report.newly_applied,
            vec![
                AppliedMigration {
                    version: 1,
                    name: "create_probe".to_owned(),
                },
                AppliedMigration {
                    version: 2,
                    name: "seed_probe".to_owned(),
                },
            ]
        );

        let value: String = conn
            .query_row("SELECT value FROM probe", [], |row| row.get(0))
            .expect("second migration should run after the first");
        assert_eq!(value, "seeded");

        let rows = applied_rows(&conn);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].0, 1);
        assert_eq!(rows[0].1, "create_probe");
        assert_eq!(rows[0].2, checksum(CREATE_PROBE));
        assert!(is_rfc3339_utc(&rows[0].3));
        assert_eq!(rows[1].0, 2);
        assert_eq!(rows[1].1, "seed_probe");
        assert_eq!(rows[1].2, checksum(SEED_PROBE));
        assert!(is_rfc3339_utc(&rows[1].3));
    }

    #[test]
    fn rerun_applies_nothing_and_preserves_applied_at() {
        let db = TempDb::new();
        let mut conn = open_connection(db.path()).expect("connection should open");
        run_migrations(&mut conn, &two_step_set()).expect("first run should succeed");
        let first_rows = applied_rows(&conn);

        let report = run_migrations(&mut conn, &two_step_set()).expect("second run should succeed");
        assert_eq!(report.previously_applied, 2);
        assert!(report.is_up_to_date());
        assert_eq!(applied_rows(&conn), first_rows);

        let seeded: i64 = conn
            .query_row("SELECT COUNT(*) FROM probe", [], |row| row.get(0))
            .expect("probe should exist");
        assert_eq!(seeded, 1);
    }

    #[test]
    fn rejects_changed_applied_migration() {
        let db = TempDb::new();
        let mut conn = open_connection(db.path()).expect("connection should open");
        run_migrations(
            &mut conn,
            &[Migration::new(1, "create_probe", CREATE_PROBE)],
        )
        .expect("initial migration should apply");

        let changed = [Migration::new(
            1,
            "create_probe",
            "CREATE TABLE probe (id INTEGER PRIMARY KEY, value TEXT NOT NULL, extra TEXT);",
        )];
        let error = run_migrations(&mut conn, &changed).expect_err("changed SQL must be rejected");
        match &error {
            MigrationError::ChecksumMismatch {
                version,
                expected,
                found,
            } => {
                assert_eq!(*version, 1);
                assert_eq!(expected, &checksum(changed[0].sql));
                assert_eq!(found, &checksum(CREATE_PROBE));
            }
            other => panic!("unexpected error: {other}"),
        }
        assert_eq!(error.code(), "MIGRATION_CHECKSUM_MISMATCH");

        let columns: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('probe')",
                [],
                |row| row.get(0),
            )
            .expect("probe should still exist");
        assert_eq!(columns, 2);
    }

    #[test]
    fn rejects_applied_migration_missing_from_build() {
        let db = TempDb::new();
        let mut conn = open_connection(db.path()).expect("connection should open");
        run_migrations(&mut conn, &two_step_set()).expect("migrations should apply");

        let error = run_migrations(&mut conn, &two_step_set()[..1])
            .expect_err("downgrade must be rejected");
        assert!(matches!(
            &error,
            MigrationError::UnknownAppliedMigration { version: 2 }
        ));
        assert_eq!(error.code(), "UNKNOWN_APPLIED_MIGRATION");
    }

    #[test]
    fn rejects_out_of_order_applied_migration() {
        let db = TempDb::new();
        let mut conn = open_connection(db.path()).expect("connection should open");
        let v1 = Migration::new(1, "create_probe", CREATE_PROBE);
        let v2 = Migration::new(2, "seed_probe", SEED_PROBE);
        let v3 = Migration::new(3, "add_note", "ALTER TABLE probe ADD COLUMN note TEXT;");
        run_migrations(&mut conn, &[v1, v3]).expect("gap migration should apply");

        let error = run_migrations(&mut conn, &[v1, v2, v3])
            .expect_err("late lower version must be rejected");
        assert!(matches!(
            &error,
            MigrationError::OutOfOrderAppliedMigration { version: 3 }
        ));
        assert_eq!(error.code(), "OUT_OF_ORDER_MIGRATION");
    }

    #[test]
    fn rejects_invalid_migration_sets() {
        let db = TempDb::new();
        let mut conn = open_connection(db.path()).expect("connection should open");

        let duplicate = [
            Migration::new(1, "one", "SELECT 1;"),
            Migration::new(1, "one_again", "SELECT 2;"),
        ];
        assert!(matches!(
            run_migrations(&mut conn, &duplicate),
            Err(MigrationError::InvalidSet { .. })
        ));

        let descending = [
            Migration::new(2, "two", "SELECT 1;"),
            Migration::new(1, "one", "SELECT 2;"),
        ];
        assert!(matches!(
            run_migrations(&mut conn, &descending),
            Err(MigrationError::InvalidSet { .. })
        ));

        let zero = [Migration::new(0, "zero", "SELECT 1;")];
        assert!(matches!(
            run_migrations(&mut conn, &zero),
            Err(MigrationError::InvalidSet { .. })
        ));

        let unnamed = [Migration::new(1, "  ", "SELECT 1;")];
        assert!(matches!(
            run_migrations(&mut conn, &unnamed),
            Err(MigrationError::InvalidSet { .. })
        ));

        let empty = [Migration::new(1, "empty", "  \n")];
        assert!(matches!(
            run_migrations(&mut conn, &empty),
            Err(MigrationError::InvalidSet { .. })
        ));

        let tables: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master
                 WHERE type = 'table' AND name = 'schema_migrations'",
                [],
                |row| row.get(0),
            )
            .expect("sqlite_master should be readable");
        assert_eq!(tables, 0);
    }

    #[test]
    fn failed_migration_rolls_back_the_whole_run() {
        let db = TempDb::new();
        let mut conn = open_connection(db.path()).expect("connection should open");
        let broken = [
            Migration::new(1, "create_probe", CREATE_PROBE),
            Migration::new(2, "broken", "CREATE TABLE"),
        ];

        let error = run_migrations(&mut conn, &broken).expect_err("broken SQL must fail");
        match &error {
            MigrationError::MigrationFailed { version, name, .. } => {
                assert_eq!(*version, 2);
                assert_eq!(name, "broken");
            }
            other => panic!("unexpected error: {other}"),
        }
        assert_eq!(error.code(), "MIGRATION_FAILED");

        // Neither the bookkeeping table nor the first migration survived.
        let tables: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master
                 WHERE type = 'table' AND name IN ('schema_migrations', 'probe')",
                [],
                |row| row.get(0),
            )
            .expect("sqlite_master should be readable");
        assert_eq!(tables, 0);

        // The same connection recovers on the next startup with a valid set.
        let report = run_migrations(
            &mut conn,
            &[Migration::new(1, "create_probe", CREATE_PROBE)],
        )
        .expect("valid migration should apply after rollback");
        assert_eq!(report.newly_applied.len(), 1);
        let probe: i64 = conn
            .query_row("SELECT COUNT(*) FROM probe", [], |row| row.get(0))
            .expect("probe should exist");
        assert_eq!(probe, 0);
    }

    #[test]
    fn checksum_matches_sha256_test_vectors() {
        assert_eq!(
            checksum(""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            checksum("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
