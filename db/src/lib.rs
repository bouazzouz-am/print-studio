//! SQLite persistence layer for Print Studio.
//!
//! Owns the connection factory (WAL, `foreign_keys=ON`, `synchronous=FULL`),
//! local pre-migration snapshots, forward-only migrations, repositories, and
//! transaction boundaries. This
//! crate is an implementation detail of the Tauri service layer: its types are
//! never serialized across IPC, and it must not contain UI or business rules.
//!
//! SQLite access uses rusqlite with bundled SQLite (ADR-001).

#![forbid(unsafe_code)]

pub mod backup;
pub mod connection;
pub mod migrations;
pub mod repositories;

pub use backup::{BackupError, Snapshot, create_snapshot, restore_snapshot, verify_snapshot};
pub use connection::{
    ConnectionError, FOREIGN_KEYS_ON, JOURNAL_MODE_WAL, SYNCHRONOUS_FULL, configure_connection,
    open_connection,
};
pub use migrations::{
    AppliedMigration, MIGRATIONS, Migration, MigrationError, MigrationReport, migrate,
    run_migrations,
};
pub use repositories::settings::{
    AgencySettings, SettingsError, create_agency_settings, get_agency_settings,
    update_agency_settings,
};
pub use repositories::users::{
    User, UserError, create_user, disable_user, get_user_by_id, get_user_by_username, list_users,
    soft_delete_user, update_last_login, update_user,
};

/// Linked SQLite version, confirming the ADR-001 bundled dependency is active.
pub fn sqlite_version() -> &'static str {
    rusqlite::version()
}
