//! User account repository (PRD §6.1, edge 15, M1-P3.3).
//!
//! Stores accounts for the three PRD roles and keeps their history: accounts
//! are disabled (`is_active = 0`) or soft-deleted (`deleted_at`) instead of
//! hard-deleted, so audit and foreign-key references remain valid. Password
//! hashing and authorization rules are deliberately outside this module.

use std::fmt;

use rusqlite::{Connection, Error as SqliteError, OptionalExtension, Row, ffi, params};

/// Gérant/Admin role value.
pub const ROLE_GERANT: &str = "gerant";
/// Commercial role value.
pub const ROLE_COMMERCIAL: &str = "commercial";
/// Opérateur/Production role value.
pub const ROLE_OPERATEUR: &str = "operateur";
/// French UI language value.
pub const UI_LANGUAGE_FR: &str = "fr";
/// Arabic UI language value.
pub const UI_LANGUAGE_AR: &str = "ar";
/// Default UI language for new accounts.
pub const DEFAULT_UI_LANGUAGE: &str = UI_LANGUAGE_FR;

const USER_COLUMNS: &str = "\
    id, username, display_name, role, password_hash, ui_language, is_active, \
    last_login_at, recovery_hash, created_at, updated_at, created_by, deleted_at";

/// One persisted `users` row (all §6.1 fields plus common columns).
///
/// Role and UI language carry the exact PRD strings (`gerant`/`commercial`/
/// `operateur`, `fr`/`ar`); the schema CHECK constraints reject unknown values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    /// UUID v7 identifier.
    pub id: String,
    /// Unique login name.
    pub username: String,
    /// Human-readable display name.
    pub display_name: String,
    /// Role (`gerant`, `commercial`, or `operateur`).
    pub role: String,
    /// Password hash produced by the auth service (never a plaintext password).
    pub password_hash: String,
    /// UI language (`fr` or `ar`).
    pub ui_language: String,
    /// Whether the account may authenticate; disabled accounts keep history.
    pub is_active: bool,
    /// Last successful login timestamp (UTC ISO-8601).
    pub last_login_at: Option<String>,
    /// Gérant recovery-code hash, when generated.
    pub recovery_hash: Option<String>,
    /// Creation timestamp (UTC ISO-8601).
    pub created_at: String,
    /// Last update timestamp (UTC ISO-8601).
    pub updated_at: String,
    /// Creating user id, nullable for the bootstrap Gérant.
    pub created_by: Option<String>,
    /// Soft-delete timestamp; non-null rows are hidden from repository lookups.
    pub deleted_at: Option<String>,
}

impl User {
    /// Builds a new active account with the default UI language.
    ///
    /// Timestamps and optional login/recovery fields start empty/`None`; the
    /// database fills timestamps on insert and returns the persisted row.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        username: impl Into<String>,
        display_name: impl Into<String>,
        role: impl Into<String>,
        password_hash: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            username: username.into(),
            display_name: display_name.into(),
            role: role.into(),
            password_hash: password_hash.into(),
            ui_language: DEFAULT_UI_LANGUAGE.to_owned(),
            is_active: true,
            last_login_at: None,
            recovery_hash: None,
            created_at: String::new(),
            updated_at: String::new(),
            created_by: None,
            deleted_at: None,
        }
    }
}

/// Errors from user account persistence.
#[derive(Debug)]
pub enum UserError {
    /// SQLite failed while reading or writing users.
    Sqlite(SqliteError),
    /// No live user matched the requested id or username.
    NotFound,
    /// A username or id already exists.
    AlreadyExists,
}

impl UserError {
    /// Stable machine-readable code for logs and future error mapping.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Sqlite(_) => "SQLITE",
            Self::NotFound => "USER_NOT_FOUND",
            Self::AlreadyExists => "USER_ALREADY_EXISTS",
        }
    }
}

impl fmt::Display for UserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(error) => write!(f, "SQLite error: {error}"),
            Self::NotFound => write!(f, "user account not found"),
            Self::AlreadyExists => write!(f, "username or user id already exists"),
        }
    }
}

impl std::error::Error for UserError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sqlite(error) => Some(error),
            Self::NotFound | Self::AlreadyExists => None,
        }
    }
}

impl From<SqliteError> for UserError {
    fn from(error: SqliteError) -> Self {
        Self::Sqlite(error)
    }
}

fn is_unique_violation(error: &SqliteError) -> bool {
    match error {
        SqliteError::SqliteFailure(detail, _) => {
            detail.extended_code.get() == ffi::SQLITE_CONSTRAINT_UNIQUE
                || detail.extended_code.get() == ffi::SQLITE_CONSTRAINT_PRIMARYKEY
        }
        _ => false,
    }
}

fn map_write_error(error: SqliteError) -> UserError {
    if is_unique_violation(&error) {
        UserError::AlreadyExists
    } else {
        UserError::Sqlite(error)
    }
}

fn map_row(row: &Row<'_>) -> rusqlite::Result<User> {
    Ok(User {
        id: row.get("id")?,
        username: row.get("username")?,
        display_name: row.get("display_name")?,
        role: row.get("role")?,
        password_hash: row.get("password_hash")?,
        ui_language: row.get("ui_language")?,
        is_active: row.get("is_active")?,
        last_login_at: row.get("last_login_at")?,
        recovery_hash: row.get("recovery_hash")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
        created_by: row.get("created_by")?,
        deleted_at: row.get("deleted_at")?,
    })
}

/// Loads a live user by id, or `None` when absent or soft-deleted.
///
/// # Errors
/// Returns [`UserError::Sqlite`] when the query fails.
pub fn get_user_by_id(conn: &Connection, id: &str) -> Result<Option<User>, UserError> {
    let sql = format!("SELECT {USER_COLUMNS} FROM users WHERE id = ?1 AND deleted_at IS NULL");
    conn.query_row(&sql, [id], map_row)
        .optional()
        .map_err(UserError::Sqlite)
}

/// Loads a live user by exact username, or `None` when absent or soft-deleted.
///
/// # Errors
/// Returns [`UserError::Sqlite`] when the query fails.
pub fn get_user_by_username(conn: &Connection, username: &str) -> Result<Option<User>, UserError> {
    let sql =
        format!("SELECT {USER_COLUMNS} FROM users WHERE username = ?1 AND deleted_at IS NULL");
    conn.query_row(&sql, [username], map_row)
        .optional()
        .map_err(UserError::Sqlite)
}

/// Lists live users (including disabled ones) ordered by username then id.
///
/// # Errors
/// Returns [`UserError::Sqlite`] when the query fails.
pub fn list_users(conn: &Connection) -> Result<Vec<User>, UserError> {
    let sql = format!(
        "SELECT {USER_COLUMNS} FROM users WHERE deleted_at IS NULL \
         ORDER BY username, id"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map([], map_row)?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(UserError::Sqlite)
}

/// Inserts a new user account and returns the persisted row.
///
/// SQL supplies `created_at`/`updated_at`; `last_login_at` and `deleted_at`
/// are always written as `NULL` for a new account. A unique username/id
/// collision maps to [`UserError::AlreadyExists`]; other constraint failures
/// (role, UI language, `created_by` FK) stay [`UserError::Sqlite`].
///
/// # Errors
/// Returns [`UserError::AlreadyExists`] on a duplicate username or id, or
/// [`UserError::Sqlite`] on any other SQLite failure.
pub fn create_user(conn: &Connection, user: &User) -> Result<User, UserError> {
    conn.execute(
        "INSERT INTO users
            (id, username, display_name, role, password_hash, ui_language,
             is_active, recovery_hash, created_by)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            user.id,
            user.username,
            user.display_name,
            user.role,
            user.password_hash,
            user.ui_language,
            user.is_active,
            user.recovery_hash,
            user.created_by,
        ],
    )
    .map_err(map_write_error)?;
    get_user_by_id(conn, &user.id)?.ok_or(UserError::NotFound)
}

/// Writes editable account fields back to an existing live user.
///
/// Updates username, display name, role, password hash, UI language, active
/// flag and recovery hash; `last_login_at` changes only through
/// [`update_last_login`], and identity/history columns (`id`, `created_at`,
/// `created_by`, `deleted_at`) are never changed. `updated_at` is refreshed.
///
/// # Errors
/// Returns [`UserError::NotFound`] when no live user has `user.id`,
/// [`UserError::AlreadyExists`] when the new username collides, or
/// [`UserError::Sqlite`] when constraints reject the values or the write fails.
pub fn update_user(conn: &Connection, user: &User) -> Result<User, UserError> {
    let changed = conn
        .execute(
            "UPDATE users SET
                 username = ?2,
                 display_name = ?3,
                 role = ?4,
                 password_hash = ?5,
                 ui_language = ?6,
                 is_active = ?7,
                 recovery_hash = ?8,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?1 AND deleted_at IS NULL",
            params![
                user.id,
                user.username,
                user.display_name,
                user.role,
                user.password_hash,
                user.ui_language,
                user.is_active,
                user.recovery_hash,
            ],
        )
        .map_err(map_write_error)?;
    if changed == 0 {
        return Err(UserError::NotFound);
    }
    get_user_by_id(conn, &user.id)?.ok_or(UserError::NotFound)
}

/// Disables a live account (`is_active = 0`) while keeping the row and history.
///
/// # Errors
/// Returns [`UserError::NotFound`] when no live user has `id`, or
/// [`UserError::Sqlite`] when the write fails.
pub fn disable_user(conn: &Connection, id: &str) -> Result<User, UserError> {
    let changed = conn
        .execute(
            "UPDATE users SET
                 is_active = 0,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?1 AND deleted_at IS NULL",
            [id],
        )
        .map_err(UserError::Sqlite)?;
    if changed == 0 {
        return Err(UserError::NotFound);
    }
    get_user_by_id(conn, id)?.ok_or(UserError::NotFound)
}

/// Records a successful login by setting `last_login_at` (and `updated_at`)
/// to the current UTC timestamp.
///
/// # Errors
/// Returns [`UserError::NotFound`] when no live user has `id`, or
/// [`UserError::Sqlite`] when the write fails.
pub fn update_last_login(conn: &Connection, id: &str) -> Result<User, UserError> {
    let changed = conn
        .execute(
            "UPDATE users SET
                 last_login_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?1 AND deleted_at IS NULL",
            [id],
        )
        .map_err(UserError::Sqlite)?;
    if changed == 0 {
        return Err(UserError::NotFound);
    }
    get_user_by_id(conn, id)?.ok_or(UserError::NotFound)
}

/// Soft-deletes a live account: disables it, stamps `deleted_at`, and keeps
/// the row so audit and foreign-key history remain intact.
///
/// Soft-deleted users disappear from lookups and list results and cannot be
/// updated; their username/id remain reserved by the schema uniqueness rules.
///
/// # Errors
/// Returns [`UserError::NotFound`] when no live user has `id`, or
/// [`UserError::Sqlite`] when the write fails.
pub fn soft_delete_user(conn: &Connection, id: &str) -> Result<(), UserError> {
    let changed = conn
        .execute(
            "UPDATE users SET
                 is_active = 0,
                 deleted_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?1 AND deleted_at IS NULL",
            [id],
        )
        .map_err(UserError::Sqlite)?;
    if changed == 0 {
        return Err(UserError::NotFound);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connection::open_connection;
    use crate::migrations::migrate;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TempDb {
        path: PathBuf,
    }

    impl TempDb {
        fn new() -> Self {
            static NEXT_ID: AtomicU64 = AtomicU64::new(0);
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "print-studio-users-test-{}-{id}.sqlite3",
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

    fn migrated_db() -> (TempDb, Connection) {
        let db = TempDb::new();
        let mut conn = open_connection(db.path()).expect("connection should open");
        migrate(&mut conn).expect("migration should apply");
        (db, conn)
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
    fn create_defaults_lookup_and_list_round_trip() {
        let (_db, conn) = migrated_db();
        assert_eq!(list_users(&conn).expect("list should work"), Vec::new());
        assert_eq!(get_user_by_id(&conn, "missing").expect("lookup"), None);
        assert_eq!(
            get_user_by_username(&conn, "missing").expect("lookup"),
            None
        );

        let gerant = create_user(
            &conn,
            &User::new("user-1", "gerant", "Gérant", ROLE_GERANT, "hash-1"),
        )
        .expect("gerant should insert");
        assert_eq!(gerant.id, "user-1");
        assert_eq!(gerant.username, "gerant");
        assert_eq!(gerant.display_name, "Gérant");
        assert_eq!(gerant.role, ROLE_GERANT);
        assert_eq!(gerant.password_hash, "hash-1");
        assert_eq!(gerant.ui_language, UI_LANGUAGE_FR);
        assert!(gerant.is_active);
        assert_eq!(gerant.last_login_at, None);
        assert_eq!(gerant.recovery_hash, None);
        assert!(is_rfc3339_utc(&gerant.created_at));
        assert!(is_rfc3339_utc(&gerant.updated_at));
        assert_eq!(gerant.created_by, None);
        assert_eq!(gerant.deleted_at, None);

        let mut expected = User::new("user-1", "gerant", "Gérant", ROLE_GERANT, "hash-1");
        expected.created_at.clone_from(&gerant.created_at);
        expected.updated_at.clone_from(&gerant.updated_at);
        assert_eq!(gerant, expected);

        let mut commercial = User::new(
            "user-2",
            "commercial",
            "Commercial",
            ROLE_COMMERCIAL,
            "hash-2",
        );
        commercial.ui_language = UI_LANGUAGE_AR.to_owned();
        commercial.recovery_hash = Some("recovery-hash".to_owned());
        commercial.created_by = Some("user-1".to_owned());
        let commercial = create_user(&conn, &commercial).expect("commercial should insert");
        assert_eq!(commercial.ui_language, UI_LANGUAGE_AR);
        assert_eq!(commercial.recovery_hash.as_deref(), Some("recovery-hash"));
        assert_eq!(commercial.created_by.as_deref(), Some("user-1"));

        let lookalike = User::new("user-3", "operateur", "Opérateur", ROLE_OPERATEUR, "hash-3");
        let lookalike = create_user(&conn, &lookalike).expect("operateur should insert");
        assert_eq!(lookalike.role, ROLE_OPERATEUR);

        assert_eq!(
            get_user_by_id(&conn, "user-2").expect("lookup"),
            Some(commercial.clone())
        );
        assert_eq!(
            get_user_by_username(&conn, "commercial").expect("lookup"),
            Some(commercial)
        );
        let all = list_users(&conn).expect("list should work");
        assert_eq!(
            all.iter()
                .map(|user| user.username.as_str())
                .collect::<Vec<_>>(),
            vec!["commercial", "gerant", "operateur"]
        );

        // Unique username and unique id are typed AlreadyExists errors.
        let duplicate_username = User::new(
            "user-4",
            "commercial",
            "Duplicate",
            ROLE_COMMERCIAL,
            "hash-4",
        );
        let error = create_user(&conn, &duplicate_username).expect_err("duplicate username");
        assert!(matches!(error, UserError::AlreadyExists));
        assert_eq!(error.code(), "USER_ALREADY_EXISTS");
        let duplicate_id = User::new("user-1", "other", "Duplicate", ROLE_GERANT, "hash-5");
        let error = create_user(&conn, &duplicate_id).expect_err("duplicate id");
        assert!(matches!(error, UserError::AlreadyExists));

        // Schema CHECK/FK failures stay SQLite errors, not AlreadyExists.
        let bad_role = User::new("user-6", "bad-role", "Bad", "admin", "hash-6");
        let error = create_user(&conn, &bad_role).expect_err("role check");
        assert!(matches!(error, UserError::Sqlite(_)));
        let mut bad_language = User::new("user-7", "bad-lang", "Bad", ROLE_COMMERCIAL, "hash-7");
        bad_language.ui_language = "en".to_owned();
        let error = create_user(&conn, &bad_language).expect_err("language check");
        assert!(matches!(error, UserError::Sqlite(_)));
        let mut missing_creator =
            User::new("user-8", "orphan", "Orphan", ROLE_COMMERCIAL, "hash-8");
        missing_creator.created_by = Some("missing-user".to_owned());
        let error = create_user(&conn, &missing_creator).expect_err("creator FK");
        assert!(matches!(error, UserError::Sqlite(_)));
        assert_eq!(list_users(&conn).expect("list should work").len(), 3);
    }

    #[test]
    fn update_disable_and_last_login_preserve_history() {
        let (_db, conn) = migrated_db();
        let gerant = create_user(
            &conn,
            &User::new("user-1", "gerant", "Gérant", ROLE_GERANT, "hash-1"),
        )
        .expect("gerant should insert");

        let logged_in = update_last_login(&conn, "user-1").expect("last login should update");
        let last_login = logged_in
            .last_login_at
            .clone()
            .expect("last_login_at should be set");
        assert!(is_rfc3339_utc(&last_login));
        assert_eq!(logged_in.created_at, gerant.created_at);
        assert!(is_rfc3339_utc(&logged_in.updated_at));

        let mut edited = logged_in.clone();
        edited.username = "gerant.principal".to_owned();
        edited.display_name = "Gérant Principal".to_owned();
        edited.role = ROLE_COMMERCIAL.to_owned();
        edited.password_hash = "hash-new".to_owned();
        edited.ui_language = UI_LANGUAGE_AR.to_owned();
        edited.recovery_hash = Some("recovery-new".to_owned());
        edited.is_active = true;
        // These fields must be ignored by update.
        edited.created_at = "2000-01-01T00:00:00.000Z".to_owned();
        edited.created_by = Some("ignored".to_owned());
        edited.deleted_at = Some("2000-01-02T00:00:00.000Z".to_owned());

        let updated = update_user(&conn, &edited).expect("update should persist");
        assert_eq!(updated.id, "user-1");
        assert_eq!(updated.username, "gerant.principal");
        assert_eq!(updated.display_name, "Gérant Principal");
        assert_eq!(updated.role, ROLE_COMMERCIAL);
        assert_eq!(updated.password_hash, "hash-new");
        assert_eq!(updated.ui_language, UI_LANGUAGE_AR);
        assert_eq!(updated.recovery_hash.as_deref(), Some("recovery-new"));
        assert!(updated.is_active);
        assert_eq!(updated.last_login_at.as_deref(), Some(last_login.as_str()));
        assert_eq!(updated.created_at, gerant.created_at);
        assert_eq!(updated.created_by, None);
        assert_eq!(updated.deleted_at, None);
        assert_eq!(
            get_user_by_id(&conn, "user-1").expect("lookup"),
            Some(updated.clone())
        );
        assert_eq!(
            get_user_by_username(&conn, "gerant.principal").expect("lookup"),
            Some(updated.clone())
        );
        assert_eq!(
            get_user_by_username(&conn, "gerant").expect("old username"),
            None
        );

        // Clearing the recovery hash and switching back to FR round-trips.
        let mut cleared = updated.clone();
        cleared.recovery_hash = None;
        cleared.ui_language = UI_LANGUAGE_FR.to_owned();
        cleared.username = "gerant".to_owned();
        let cleared = update_user(&conn, &cleared).expect("clear should persist");
        assert_eq!(cleared.recovery_hash, None);
        assert_eq!(cleared.ui_language, UI_LANGUAGE_FR);
        assert_eq!(cleared.username, "gerant");

        // Username collisions are rejected without changing stored data.
        let operateur = create_user(
            &conn,
            &User::new("user-2", "operateur", "Opérateur", ROLE_OPERATEUR, "hash-2"),
        )
        .expect("operateur should insert");
        let mut collision = cleared.clone();
        collision.username = operateur.username.clone();
        let error = update_user(&conn, &collision).expect_err("username collision");
        assert!(matches!(error, UserError::AlreadyExists));
        assert_eq!(
            get_user_by_id(&conn, "user-1").expect("lookup"),
            Some(cleared.clone())
        );

        // Disable keeps the row and history, lookup still finds it.
        let disabled = disable_user(&conn, "user-1").expect("disable should persist");
        assert!(!disabled.is_active);
        assert_eq!(disabled.deleted_at, None);
        assert_eq!(disabled.created_at, gerant.created_at);
        let loaded = get_user_by_id(&conn, "user-1")
            .expect("lookup")
            .expect("disabled user stays visible");
        assert!(!loaded.is_active);
        assert_eq!(list_users(&conn).expect("list should work").len(), 2);

        // Missing and invalid updates keep typed errors.
        let mut missing = cleared.clone();
        missing.id = "missing".to_owned();
        let error = update_user(&conn, &missing).expect_err("missing user");
        assert!(matches!(error, UserError::NotFound));
        assert_eq!(error.code(), "USER_NOT_FOUND");
        let error = disable_user(&conn, "missing").expect_err("missing disable");
        assert!(matches!(error, UserError::NotFound));
        let error = update_last_login(&conn, "missing").expect_err("missing login");
        assert!(matches!(error, UserError::NotFound));
        let mut invalid = cleared;
        invalid.role = "admin".to_owned();
        assert!(matches!(
            update_user(&conn, &invalid),
            Err(UserError::Sqlite(_))
        ));
    }

    #[test]
    fn soft_delete_hides_user_but_keeps_row_for_history() {
        let (_db, conn) = migrated_db();
        let gerant = create_user(
            &conn,
            &User::new("user-1", "gerant", "Gérant", ROLE_GERANT, "hash-1"),
        )
        .expect("gerant should insert");
        let mut second = User::new(
            "user-2",
            "commercial",
            "Commercial",
            ROLE_COMMERCIAL,
            "hash-2",
        );
        second.created_by = Some(gerant.id.clone());
        let second = create_user(&conn, &second).expect("commercial should insert");

        soft_delete_user(&conn, "user-2").expect("soft delete should succeed");
        assert_eq!(get_user_by_id(&conn, "user-2").expect("lookup"), None);
        assert_eq!(
            get_user_by_username(&conn, "commercial").expect("lookup"),
            None
        );
        let listed = list_users(&conn).expect("list should work");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, "user-1");
        assert!(matches!(
            update_user(&conn, &second),
            Err(UserError::NotFound)
        ));
        assert!(matches!(
            update_last_login(&conn, "user-2"),
            Err(UserError::NotFound)
        ));
        assert!(matches!(
            disable_user(&conn, "user-2"),
            Err(UserError::NotFound)
        ));
        assert!(matches!(
            soft_delete_user(&conn, "user-2"),
            Err(UserError::NotFound)
        ));

        // The row survives with deleted_at set and is disabled.
        let (username, is_active, deleted_at, created_by): (
            String,
            i64,
            Option<String>,
            Option<String>,
        ) = conn
            .query_row(
                "SELECT username, is_active, deleted_at, created_by
                 FROM users WHERE id = 'user-2'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .expect("soft-deleted row should remain");
        assert_eq!(username, "commercial");
        assert_eq!(is_active, 0);
        assert!(deleted_at.as_deref().is_some_and(is_rfc3339_utc));
        assert_eq!(created_by.as_deref(), Some("user-1"));
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM users", [], |row| row.get::<_, i64>(0))
                .expect("count should read"),
            2
        );
    }
}
