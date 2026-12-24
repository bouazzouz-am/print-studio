//! Single-row agency settings repository (PRD §6.1, M1-P3.2).
//!
//! The `agency_settings` table is restricted to one row by a unique expression
//! index. SQL defaults supply the PRD initial values (`show_tva_info=false`,
//! `tva_rate_bp=1900`, `block_unverified_prices=true`, ...), and updates write
//! every §6.1 field back by id while leaving common identity/history columns
//! untouched.

use std::fmt;

use rusqlite::{Connection, Error as SqliteError, ErrorCode, OptionalExtension, Row, params};

/// Initial document language (`fr`, `ar`, or `fr_ar`).
pub const DEFAULT_DOC_LANGUAGE: &str = "fr";
/// Initial rounding step in centimes (50 DA).
pub const DEFAULT_ROUNDING_STEP_C: i64 = 10_000;
/// Initial quote validity in days.
pub const DEFAULT_QUOTE_VALIDITY_DAYS: i64 = 30;
/// Initial price entry mode (`ht` or `ttc`).
pub const DEFAULT_PRICE_ENTRY_MODE: &str = "ht";
/// Initial informational tax block visibility (off by default).
pub const DEFAULT_SHOW_TVA_INFO: bool = false;
/// Initial Algerian TVA rate in basis points (19%).
pub const DEFAULT_TVA_RATE_BP: i64 = 1_900;
/// Initial starter-catalog guard (unverified items block sending).
pub const DEFAULT_BLOCK_UNVERIFIED_PRICES: bool = true;
/// Initial automatic backup retention count.
pub const DEFAULT_BACKUP_RETENTION: i64 = 14;

const SETTINGS_COLUMNS: &str = "\
    id, name, logo_blob, address, wilaya, phones, email, rc, nif, nis, ai, \
    default_doc_language, default_margin_bp, rounding_step_c, min_job_charge_c, \
    margin_floor_bp, quote_validity_days, price_entry_mode, show_tva_info, \
    tva_rate_bp, block_unverified_prices, payment_terms_text, doc_footer_text, \
    backup_folder, backup_retention, created_at, updated_at, created_by, deleted_at";

/// One persisted `agency_settings` row (all §6.1 fields plus common columns).
///
/// Integer fields use SQLite/Rust `i64` centimes, basis points, millimetres or
/// counts; services convert them to `core` newtypes. Enum-like columns carry
/// the exact PRD string values (`fr`/`ar`/`fr_ar`, `ht`/`ttc`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgencySettings {
    /// UUID v7 identifier of the single settings row.
    pub id: String,
    /// Agency display name (required).
    pub name: String,
    /// Optional logo image bytes.
    pub logo_blob: Option<Vec<u8>>,
    /// Street address.
    pub address: Option<String>,
    /// Wilaya.
    pub wilaya: Option<String>,
    /// Phone numbers (free text).
    pub phones: Option<String>,
    /// Contact email.
    pub email: Option<String>,
    /// Registre de commerce.
    pub rc: Option<String>,
    /// NIF.
    pub nif: Option<String>,
    /// NIS.
    pub nis: Option<String>,
    /// Article d'imposition.
    pub ai: Option<String>,
    /// Default document language (`fr`, `ar`, or `fr_ar`).
    pub default_doc_language: String,
    /// Default markup in basis points.
    pub default_margin_bp: i64,
    /// Rounding step in centimes (`5000` or `10000`).
    pub rounding_step_c: i64,
    /// Minimum job charge in centimes.
    pub min_job_charge_c: i64,
    /// Margin floor in basis points.
    pub margin_floor_bp: i64,
    /// Default quote validity in days.
    pub quote_validity_days: i64,
    /// Price entry mode (`ht` or `ttc`).
    pub price_entry_mode: String,
    /// Whether documents show the optional informational HT/TVA/TTC block.
    pub show_tva_info: bool,
    /// TVA rate in basis points.
    pub tva_rate_bp: i64,
    /// Whether unverified starter-catalog prices block sending.
    pub block_unverified_prices: bool,
    /// Payment terms text printed on documents.
    pub payment_terms_text: Option<String>,
    /// Footer text printed on documents.
    pub doc_footer_text: Option<String>,
    /// Configured backup folder (file operations happen outside this module).
    pub backup_folder: Option<String>,
    /// Number of automatic backups to keep.
    pub backup_retention: i64,
    /// Creation timestamp (UTC ISO-8601).
    pub created_at: String,
    /// Last update timestamp (UTC ISO-8601).
    pub updated_at: String,
    /// Creating user id, nullable for bootstrap/system rows.
    pub created_by: Option<String>,
    /// Soft-delete timestamp.
    pub deleted_at: Option<String>,
}

impl AgencySettings {
    /// Builds the PRD default row for the given id and name.
    ///
    /// Values mirror the SQL defaults in `0001_initial_schema.sql`; timestamps
    /// are empty until the row is inserted and read back.
    #[must_use]
    pub fn with_defaults(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            logo_blob: None,
            address: None,
            wilaya: None,
            phones: None,
            email: None,
            rc: None,
            nif: None,
            nis: None,
            ai: None,
            default_doc_language: DEFAULT_DOC_LANGUAGE.to_owned(),
            default_margin_bp: 0,
            rounding_step_c: DEFAULT_ROUNDING_STEP_C,
            min_job_charge_c: 0,
            margin_floor_bp: 0,
            quote_validity_days: DEFAULT_QUOTE_VALIDITY_DAYS,
            price_entry_mode: DEFAULT_PRICE_ENTRY_MODE.to_owned(),
            show_tva_info: DEFAULT_SHOW_TVA_INFO,
            tva_rate_bp: DEFAULT_TVA_RATE_BP,
            block_unverified_prices: DEFAULT_BLOCK_UNVERIFIED_PRICES,
            payment_terms_text: None,
            doc_footer_text: None,
            backup_folder: None,
            backup_retention: DEFAULT_BACKUP_RETENTION,
            created_at: String::new(),
            updated_at: String::new(),
            created_by: None,
            deleted_at: None,
        }
    }
}

/// Errors from agency settings persistence.
#[derive(Debug)]
pub enum SettingsError {
    /// SQLite failed while reading or writing settings.
    Sqlite(SqliteError),
    /// No live settings row matched the requested id.
    NotFound,
    /// A settings row already exists or the id collides.
    AlreadyExists,
}

impl SettingsError {
    /// Stable machine-readable code for logs and future error mapping.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Sqlite(_) => "SQLITE",
            Self::NotFound => "SETTINGS_NOT_FOUND",
            Self::AlreadyExists => "SETTINGS_ALREADY_EXISTS",
        }
    }
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(error) => write!(f, "SQLite error: {error}"),
            Self::NotFound => write!(f, "agency settings row not found"),
            Self::AlreadyExists => write!(f, "agency settings row already exists"),
        }
    }
}

impl std::error::Error for SettingsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sqlite(error) => Some(error),
            Self::NotFound | Self::AlreadyExists => None,
        }
    }
}

impl From<SqliteError> for SettingsError {
    fn from(error: SqliteError) -> Self {
        Self::Sqlite(error)
    }
}

fn map_row(row: &Row<'_>) -> rusqlite::Result<AgencySettings> {
    Ok(AgencySettings {
        id: row.get("id")?,
        name: row.get("name")?,
        logo_blob: row.get("logo_blob")?,
        address: row.get("address")?,
        wilaya: row.get("wilaya")?,
        phones: row.get("phones")?,
        email: row.get("email")?,
        rc: row.get("rc")?,
        nif: row.get("nif")?,
        nis: row.get("nis")?,
        ai: row.get("ai")?,
        default_doc_language: row.get("default_doc_language")?,
        default_margin_bp: row.get("default_margin_bp")?,
        rounding_step_c: row.get("rounding_step_c")?,
        min_job_charge_c: row.get("min_job_charge_c")?,
        margin_floor_bp: row.get("margin_floor_bp")?,
        quote_validity_days: row.get("quote_validity_days")?,
        price_entry_mode: row.get("price_entry_mode")?,
        show_tva_info: row.get("show_tva_info")?,
        tva_rate_bp: row.get("tva_rate_bp")?,
        block_unverified_prices: row.get("block_unverified_prices")?,
        payment_terms_text: row.get("payment_terms_text")?,
        doc_footer_text: row.get("doc_footer_text")?,
        backup_folder: row.get("backup_folder")?,
        backup_retention: row.get("backup_retention")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
        created_by: row.get("created_by")?,
        deleted_at: row.get("deleted_at")?,
    })
}

/// Loads the live agency settings row, or `None` when none exists yet.
///
/// # Errors
/// Returns [`SettingsError::Sqlite`] when the query fails.
pub fn get_agency_settings(conn: &Connection) -> Result<Option<AgencySettings>, SettingsError> {
    let sql = format!(
        "SELECT {SETTINGS_COLUMNS} FROM agency_settings \
         WHERE deleted_at IS NULL LIMIT 1"
    );
    conn.query_row(&sql, [], map_row)
        .optional()
        .map_err(SettingsError::Sqlite)
}

/// Inserts the single settings row with an id and name, keeping SQL defaults.
///
/// # Errors
/// Returns [`SettingsError::AlreadyExists`] when a row (or the same id) already
/// exists, or [`SettingsError::Sqlite`] on any other SQLite failure.
pub fn create_agency_settings(
    conn: &Connection,
    id: &str,
    name: &str,
) -> Result<AgencySettings, SettingsError> {
    match conn.execute(
        "INSERT INTO agency_settings (id, name) VALUES (?1, ?2)",
        params![id, name],
    ) {
        Ok(_) => {}
        Err(error) if error.sqlite_error_code() == Some(ErrorCode::ConstraintViolation) => {
            return Err(SettingsError::AlreadyExists);
        }
        Err(error) => return Err(SettingsError::Sqlite(error)),
    }
    get_agency_settings(conn)?.ok_or(SettingsError::NotFound)
}

/// Writes every §6.1 field of `settings` back to its row and returns the
/// persisted record.
///
/// Identity/history columns (`id`, `created_at`, `created_by`, `deleted_at`)
/// are not changed; `updated_at` is refreshed by SQLite.
///
/// # Errors
/// Returns [`SettingsError::NotFound`] when no live row has `settings.id`, or
/// [`SettingsError::Sqlite`] when validation constraints reject the values or
/// the write fails.
pub fn update_agency_settings(
    conn: &Connection,
    settings: &AgencySettings,
) -> Result<AgencySettings, SettingsError> {
    let changed = conn.execute(
        "UPDATE agency_settings SET
             name = ?2,
             logo_blob = ?3,
             address = ?4,
             wilaya = ?5,
             phones = ?6,
             email = ?7,
             rc = ?8,
             nif = ?9,
             nis = ?10,
             ai = ?11,
             default_doc_language = ?12,
             default_margin_bp = ?13,
             rounding_step_c = ?14,
             min_job_charge_c = ?15,
             margin_floor_bp = ?16,
             quote_validity_days = ?17,
             price_entry_mode = ?18,
             show_tva_info = ?19,
             tva_rate_bp = ?20,
             block_unverified_prices = ?21,
             payment_terms_text = ?22,
             doc_footer_text = ?23,
             backup_folder = ?24,
             backup_retention = ?25,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?1 AND deleted_at IS NULL",
        params![
            settings.id,
            settings.name,
            settings.logo_blob,
            settings.address,
            settings.wilaya,
            settings.phones,
            settings.email,
            settings.rc,
            settings.nif,
            settings.nis,
            settings.ai,
            settings.default_doc_language,
            settings.default_margin_bp,
            settings.rounding_step_c,
            settings.min_job_charge_c,
            settings.margin_floor_bp,
            settings.quote_validity_days,
            settings.price_entry_mode,
            settings.show_tva_info,
            settings.tva_rate_bp,
            settings.block_unverified_prices,
            settings.payment_terms_text,
            settings.doc_footer_text,
            settings.backup_folder,
            settings.backup_retention,
        ],
    )?;
    if changed == 0 {
        return Err(SettingsError::NotFound);
    }
    get_agency_settings(conn)?.ok_or(SettingsError::NotFound)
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
                "print-studio-settings-test-{}-{id}.sqlite3",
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
    fn create_applies_prd_defaults_and_get_round_trips() {
        let (_db, conn) = migrated_db();
        assert_eq!(
            get_agency_settings(&conn).expect("empty settings read should work"),
            None
        );

        let created = create_agency_settings(&conn, "settings-1", "Atelier Clair").expect("create");
        assert_eq!(created.id, "settings-1");
        assert_eq!(created.name, "Atelier Clair");
        assert_eq!(created.logo_blob, None);
        assert_eq!(created.address, None);
        assert_eq!(created.wilaya, None);
        assert_eq!(created.phones, None);
        assert_eq!(created.email, None);
        assert_eq!(created.rc, None);
        assert_eq!(created.nif, None);
        assert_eq!(created.nis, None);
        assert_eq!(created.ai, None);
        assert_eq!(created.default_doc_language, "fr");
        assert_eq!(created.default_margin_bp, 0);
        assert_eq!(created.rounding_step_c, 10_000);
        assert_eq!(created.min_job_charge_c, 0);
        assert_eq!(created.margin_floor_bp, 0);
        assert_eq!(created.quote_validity_days, 30);
        assert_eq!(created.price_entry_mode, "ht");
        assert!(!created.show_tva_info);
        assert_eq!(created.tva_rate_bp, 1_900);
        assert!(created.block_unverified_prices);
        assert_eq!(created.payment_terms_text, None);
        assert_eq!(created.doc_footer_text, None);
        assert_eq!(created.backup_folder, None);
        assert_eq!(created.backup_retention, 14);
        assert!(is_rfc3339_utc(&created.created_at));
        assert!(is_rfc3339_utc(&created.updated_at));
        assert_eq!(created.created_by, None);
        assert_eq!(created.deleted_at, None);

        let mut expected = AgencySettings::with_defaults("settings-1", "Atelier Clair");
        expected.created_at.clone_from(&created.created_at);
        expected.updated_at.clone_from(&created.updated_at);
        assert_eq!(created, expected);

        let loaded = get_agency_settings(&conn)
            .expect("settings read should work")
            .expect("settings row should exist");
        assert_eq!(loaded, created);

        let error = create_agency_settings(&conn, "settings-2", "Second").expect_err("singleton");
        assert!(matches!(error, SettingsError::AlreadyExists));
        assert_eq!(error.code(), "SETTINGS_ALREADY_EXISTS");
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM agency_settings", [], |row| row.get(0))
            .expect("count should read");
        assert_eq!(count, 1);
    }

    #[test]
    fn update_round_trips_every_section_6_1_field() {
        let (_db, conn) = migrated_db();
        let created = create_agency_settings(&conn, "settings-1", "Atelier Clair").expect("create");

        let mut edited = created.clone();
        edited.name = "Atelier Clair & Fils".to_owned();
        edited.logo_blob = Some(vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A]);
        edited.address = Some("12 rue Didouche Mourad".to_owned());
        edited.wilaya = Some("Alger".to_owned());
        edited.phones = Some("021 00 00 00 / 0550 00 00 00".to_owned());
        edited.email = Some("contact@atelier-clair.dz".to_owned());
        edited.rc = Some("16/00-1234567B26".to_owned());
        edited.nif = Some("000016123456789".to_owned());
        edited.nis = Some("000016987654321".to_owned());
        edited.ai = Some("16123456789".to_owned());
        edited.default_doc_language = "fr_ar".to_owned();
        edited.default_margin_bp = 3_500;
        edited.rounding_step_c = 5_000;
        edited.min_job_charge_c = 150_000;
        edited.margin_floor_bp = 1_500;
        edited.quote_validity_days = 45;
        edited.price_entry_mode = "ttc".to_owned();
        edited.show_tva_info = true;
        edited.tva_rate_bp = 900;
        edited.block_unverified_prices = false;
        edited.payment_terms_text = Some("50% à la commande, solde à la livraison".to_owned());
        edited.doc_footer_text = Some("Merci de votre confiance".to_owned());
        edited.backup_folder = Some("D:\\Backups\\PrintStudio".to_owned());
        edited.backup_retention = 30;
        // Values below are not writable through update and must stay unchanged.
        edited.created_at = "2000-01-01T00:00:00.000Z".to_owned();
        edited.created_by = Some("ignored-user".to_owned());
        edited.deleted_at = Some("2000-01-02T00:00:00.000Z".to_owned());

        let updated = update_agency_settings(&conn, &edited).expect("update should persist");
        assert_eq!(updated.id, created.id);
        assert_eq!(updated.name, "Atelier Clair & Fils");
        assert_eq!(updated.logo_blob, edited.logo_blob);
        assert_eq!(updated.address, edited.address);
        assert_eq!(updated.wilaya, edited.wilaya);
        assert_eq!(updated.phones, edited.phones);
        assert_eq!(updated.email, edited.email);
        assert_eq!(updated.rc, edited.rc);
        assert_eq!(updated.nif, edited.nif);
        assert_eq!(updated.nis, edited.nis);
        assert_eq!(updated.ai, edited.ai);
        assert_eq!(updated.default_doc_language, "fr_ar");
        assert_eq!(updated.default_margin_bp, 3_500);
        assert_eq!(updated.rounding_step_c, 5_000);
        assert_eq!(updated.min_job_charge_c, 150_000);
        assert_eq!(updated.margin_floor_bp, 1_500);
        assert_eq!(updated.quote_validity_days, 45);
        assert_eq!(updated.price_entry_mode, "ttc");
        assert!(updated.show_tva_info);
        assert_eq!(updated.tva_rate_bp, 900);
        assert!(!updated.block_unverified_prices);
        assert_eq!(updated.payment_terms_text, edited.payment_terms_text);
        assert_eq!(updated.doc_footer_text, edited.doc_footer_text);
        assert_eq!(updated.backup_folder, edited.backup_folder);
        assert_eq!(updated.backup_retention, 30);
        assert_eq!(updated.created_at, created.created_at);
        assert_eq!(updated.created_by, None);
        assert_eq!(updated.deleted_at, None);
        assert!(is_rfc3339_utc(&updated.updated_at));

        let loaded = get_agency_settings(&conn)
            .expect("settings read should work")
            .expect("settings row should exist");
        assert_eq!(loaded, updated);

        // A second round-trip after clearing optional fields keeps them NULL.
        let mut cleared = updated.clone();
        cleared.name = "Atelier Clair".to_owned();
        cleared.logo_blob = None;
        cleared.address = None;
        cleared.wilaya = None;
        cleared.phones = None;
        cleared.email = None;
        cleared.rc = None;
        cleared.nif = None;
        cleared.nis = None;
        cleared.ai = None;
        cleared.default_doc_language = "ar".to_owned();
        cleared.price_entry_mode = "ht".to_owned();
        cleared.show_tva_info = false;
        cleared.block_unverified_prices = true;
        cleared.payment_terms_text = None;
        cleared.doc_footer_text = None;
        cleared.backup_folder = None;

        let updated_again =
            update_agency_settings(&conn, &cleared).expect("second update should persist");
        assert_eq!(
            updated_again,
            get_agency_settings(&conn).expect("read").expect("row")
        );
        assert_eq!(updated_again.logo_blob, None);
        assert_eq!(updated_again.address, None);
        assert_eq!(updated_again.wilaya, None);
        assert_eq!(updated_again.phones, None);
        assert_eq!(updated_again.email, None);
        assert_eq!(updated_again.rc, None);
        assert_eq!(updated_again.nif, None);
        assert_eq!(updated_again.nis, None);
        assert_eq!(updated_again.ai, None);
        assert_eq!(updated_again.default_doc_language, "ar");
        assert_eq!(updated_again.price_entry_mode, "ht");
        assert!(!updated_again.show_tva_info);
        assert!(updated_again.block_unverified_prices);
        assert_eq!(updated_again.payment_terms_text, None);
        assert_eq!(updated_again.doc_footer_text, None);
        assert_eq!(updated_again.backup_folder, None);
        assert_eq!(updated_again.created_at, created.created_at);

        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM agency_settings", [], |row| row.get(0))
            .expect("count should read");
        assert_eq!(count, 1);
    }

    #[test]
    fn update_rejects_missing_row_and_invalid_values() {
        let (_db, conn) = migrated_db();
        let missing = AgencySettings::with_defaults("missing", "Ghost");
        let error = update_agency_settings(&conn, &missing).expect_err("no row to update");
        assert!(matches!(error, SettingsError::NotFound));
        assert_eq!(error.code(), "SETTINGS_NOT_FOUND");
        assert_eq!(error.to_string(), "agency settings row not found");

        let created = create_agency_settings(&conn, "settings-1", "Atelier Clair").expect("create");
        let mut invalid = created;
        invalid.rounding_step_c = 1_234;
        let error = update_agency_settings(&conn, &invalid).expect_err("constraint should fail");
        assert!(matches!(error, SettingsError::Sqlite(_)));
        assert_eq!(error.code(), "SQLITE");

        invalid.rounding_step_c = 10_000;
        invalid.default_doc_language = "en".to_owned();
        let error = update_agency_settings(&conn, &invalid).expect_err("language should fail");
        assert!(matches!(error, SettingsError::Sqlite(_)));

        // The failed updates left the stored defaults untouched.
        let loaded = get_agency_settings(&conn)
            .expect("settings read should work")
            .expect("row should exist");
        assert_eq!(loaded.rounding_step_c, 10_000);
        assert_eq!(loaded.default_doc_language, "fr");
    }
}
