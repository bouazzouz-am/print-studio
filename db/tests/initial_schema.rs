//! Initial SQLite v1 schema tests (PRD §6, M1-P3.1).
//!
//! Proves a fresh database applies migration 1, records a stable checksum,
//! creates every §6 table with its columns, common columns, indexes, triggers,
//! and enforces the main v1 constraints (FKs, enums, single-row settings,
//! optimistic-lock versions, payments, and write-once documents).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use print_studio_db::{AppliedMigration, MIGRATIONS, migrate, open_connection, run_migrations};
use rusqlite::Connection;

const INITIAL_SCHEMA_CHECKSUM: &str =
    "83d9d264e7a84737bf2958b21e11a89c598422c0227e659f91165886c71f2f68";

const COMMON_COLUMNS: [&str; 5] = ["id", "created_at", "updated_at", "created_by", "deleted_at"];

/// Every §6 domain table and its non-common columns.
const TABLES: &[(&str, &[&str])] = &[
    (
        "agency_settings",
        &[
            "name",
            "logo_blob",
            "address",
            "wilaya",
            "phones",
            "email",
            "rc",
            "nif",
            "nis",
            "ai",
            "default_doc_language",
            "default_margin_bp",
            "rounding_step_c",
            "min_job_charge_c",
            "margin_floor_bp",
            "quote_validity_days",
            "price_entry_mode",
            "show_tva_info",
            "tva_rate_bp",
            "block_unverified_prices",
            "payment_terms_text",
            "doc_footer_text",
            "backup_folder",
            "backup_retention",
        ],
    ),
    (
        "users",
        &[
            "username",
            "display_name",
            "role",
            "password_hash",
            "ui_language",
            "is_active",
            "last_login_at",
            "recovery_hash",
        ],
    ),
    (
        "clients",
        &[
            "type", "name", "phone", "whatsapp", "email", "address", "wilaya", "rc", "nif", "nis",
            "ai", "notes", "tier_id",
        ],
    ),
    (
        "client_tiers",
        &[
            "code",
            "name_fr",
            "name_ar",
            "adjustment_kind",
            "adjustment_bp",
        ],
    ),
    (
        "materials",
        &[
            "name_fr",
            "name_ar",
            "category_id",
            "base_unit",
            "purchase_unit",
            "purchase_to_base_factor_m",
            "track_stock",
            "low_stock_threshold_m",
            "last_purchase_cost_mc",
            "notes",
            "is_example",
            "needs_verification",
        ],
    ),
    (
        "material_variants",
        &[
            "material_id",
            "label",
            "roll_width_mm",
            "sheet_w_mm",
            "sheet_h_mm",
            "last_purchase_cost_mc",
            "sku",
        ],
    ),
    (
        "categories",
        &["name_fr", "name_ar", "parent_id", "default_margin_bp"],
    ),
    (
        "operations",
        &[
            "name_fr",
            "name_ar",
            "unit",
            "rate_c",
            "min_charge_c",
            "is_machine",
            "notes",
        ],
    ),
    (
        "product_templates",
        &[
            "name_fr",
            "name_ar",
            "category_id",
            "pricing_unit",
            "default_waste_bp",
            "default_setup_c",
            "is_example",
        ],
    ),
    (
        "template_materials",
        &[
            "template_id",
            "material_id",
            "variant_id",
            "consumption_rule",
            "params",
        ],
    ),
    (
        "template_operations",
        &["template_id", "operation_id", "units_rule", "params"],
    ),
    (
        "template_kit_items",
        &["template_id", "child_template_id", "qty_rule"],
    ),
    (
        "pricing_rules",
        &[
            "scope_kind",
            "scope_id",
            "step",
            "params",
            "priority",
            "is_active",
        ],
    ),
    (
        "volume_tiers",
        &["rule_id", "from_qty_m", "to_qty_m", "mode", "value"],
    ),
    (
        "purchases",
        &["purchase_date", "supplier_name", "note", "total_c"],
    ),
    (
        "purchase_lines",
        &[
            "purchase_id",
            "variant_id",
            "qty_purchase_unit_m",
            "unit_cost_c_per_purchase_unit",
            "unit_cost_mc",
        ],
    ),
    (
        "stock_lots",
        &[
            "variant_id",
            "source",
            "received_at",
            "initial_qty_m",
            "remaining_qty_m",
            "unit_cost_mc",
        ],
    ),
    (
        "stock_movements",
        &[
            "lot_id",
            "variant_id",
            "kind",
            "qty_m",
            "cost_c",
            "job_id",
            "reason",
            "user_id",
        ],
    ),
    (
        "quotes",
        &[
            "number",
            "client_id",
            "status",
            "current_revision",
            "valid_until",
            "language",
            "version",
        ],
    ),
    (
        "quote_revisions",
        &[
            "quote_id",
            "revision_no",
            "subtotal_c",
            "discount_kind",
            "discount_value",
            "job_min_applied",
            "total_c",
            "cost_total_c",
            "margin_bp",
            "note",
            "version",
        ],
    ),
    (
        "quote_lines",
        &[
            "revision_id",
            "position",
            "template_id",
            "description_fr",
            "description_ar",
            "pricing_unit",
            "width_mm",
            "height_mm",
            "qty_m",
            "params",
            "breakdown",
            "cost_c",
            "price_before_round_c",
            "final_c",
            "price_override_c",
            "override_reason",
            "override_by",
            "version",
        ],
    ),
    (
        "jobs",
        &[
            "number",
            "quote_revision_id",
            "client_id",
            "status",
            "priority",
            "due_date",
            "invoiced_externally",
            "invoice_ref",
        ],
    ),
    (
        "job_consumption",
        &[
            "job_id",
            "quote_line_id",
            "variant_id",
            "estimated_qty_m",
            "actual_qty_m",
            "waste_qty_m",
            "reason",
            "logged_by",
        ],
    ),
    (
        "deliveries",
        &[
            "job_id",
            "number",
            "delivered_at",
            "note",
            "received_by_name",
        ],
    ),
    ("delivery_lines", &["delivery_id", "quote_line_id", "qty_m"]),
    (
        "payments",
        &[
            "job_id",
            "amount_c",
            "paid_at",
            "method",
            "note",
            "voided_at",
            "void_reason",
        ],
    ),
    (
        "documents",
        &[
            "kind",
            "number",
            "revision_no",
            "language",
            "template_code",
            "source_id",
            "pdf_blob",
            "pdf_path",
            "sha256",
            "snapshot_json",
            "issued_at",
            "issued_by",
        ],
    ),
    ("numbering_sequences", &["kind", "year", "last_number"]),
    (
        "audit_log",
        &[
            "seq",
            "at",
            "user_id",
            "action",
            "entity",
            "entity_id",
            "before_json",
            "after_json",
            "reason",
            "prev_hash",
            "hash",
        ],
    ),
    (
        "import_batches",
        &["kind", "filename", "row_counts", "status", "report_json"],
    ),
];

const INDEXES: &[&str] = &[
    "ix_audit_log_at",
    "ix_audit_log_entity",
    "ix_audit_log_user_id",
    "ix_categories_name_fr",
    "ix_categories_parent_id",
    "ix_clients_name",
    "ix_clients_tier_id",
    "ix_deliveries_delivered_at",
    "ix_deliveries_job_id",
    "ix_delivery_lines_delivery_id",
    "ix_delivery_lines_quote_line_id",
    "ix_documents_issued_at",
    "ix_documents_source_id",
    "ix_import_batches_kind",
    "ix_import_batches_status",
    "ix_job_consumption_job_id",
    "ix_job_consumption_quote_line_id",
    "ix_job_consumption_variant_id",
    "ix_jobs_client_id",
    "ix_jobs_priority",
    "ix_jobs_quote_revision_id",
    "ix_jobs_status_due_date",
    "ix_material_variants_sku",
    "ix_materials_category_id",
    "ix_materials_name_fr",
    "ix_materials_needs_verification",
    "ix_operations_name_fr",
    "ix_payments_job_id",
    "ix_payments_paid_at",
    "ix_pricing_rules_lookup",
    "ix_product_templates_category_id",
    "ix_product_templates_name_fr",
    "ix_purchase_lines_purchase_id",
    "ix_purchase_lines_variant_id",
    "ix_purchases_purchase_date",
    "ix_quote_lines_revision_id",
    "ix_quote_lines_template_id",
    "ix_quotes_client_id",
    "ix_quotes_status",
    "ix_quotes_valid_until",
    "ix_stock_lots_fifo",
    "ix_stock_movements_job_id",
    "ix_stock_movements_kind",
    "ix_stock_movements_lot_id",
    "ix_stock_movements_variant_id",
    "ix_template_kit_items_child_template_id",
    "ix_template_materials_material_id",
    "ix_template_materials_template_id",
    "ix_template_materials_variant_id",
    "ix_template_operations_operation_id",
    "ix_template_operations_template_id",
    "ux_agency_settings_singleton",
];

struct TempDb {
    path: PathBuf,
}

impl TempDb {
    fn new() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "print-studio-initial-schema-test-{}-{id}.sqlite3",
            std::process::id()
        ));
        let _ = fs::remove_file(&path);
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
        let _ = fs::remove_file(format!("{}-wal", self.path.display()));
        let _ = fs::remove_file(format!("{}-shm", self.path.display()));
    }
}

fn fresh_database() -> TempDb {
    let db = TempDb::new();
    let mut conn = open_connection(db.path()).expect("connection should open");
    let report = migrate(&mut conn).expect("initial schema should apply");
    assert_eq!(
        report.newly_applied,
        vec![AppliedMigration {
            version: 1,
            name: "initial_schema".to_owned(),
        }]
    );
    db
}

fn table_columns(conn: &Connection, table: &str) -> Vec<(String, i64, Option<String>, i64)> {
    let mut statement = conn
        .prepare(
            "SELECT name, \"notnull\", dflt_value, pk
             FROM pragma_table_info(?1) ORDER BY cid",
        )
        .expect("table_info query should prepare");
    let rows = statement
        .query_map([table], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })
        .expect("table_info query should run");
    rows.collect::<Result<_, _>>().expect("columns should read")
}

#[test]
fn fresh_database_applies_initial_schema_with_expected_objects() {
    assert_eq!(MIGRATIONS.len(), 1);
    assert_eq!(MIGRATIONS[0].version, 1);
    assert_eq!(MIGRATIONS[0].name, "initial_schema");

    let db = TempDb::new();
    let mut conn = open_connection(db.path()).expect("connection should open");
    let report = migrate(&mut conn).expect("initial schema should apply");
    assert_eq!(report.previously_applied, 0);
    assert_eq!(
        report.newly_applied,
        vec![AppliedMigration {
            version: 1,
            name: "initial_schema".to_owned(),
        }]
    );

    // Stable SHA-256 of the embedded migration SQL (also enforced on startup).
    let (version, name, checksum): (i64, String, String) = conn
        .query_row(
            "SELECT version, name, checksum FROM schema_migrations WHERE version = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .expect("schema_migrations row should exist");
    assert_eq!(version, 1);
    assert_eq!(name, "initial_schema");
    assert_eq!(checksum, INITIAL_SCHEMA_CHECKSUM);

    let again = migrate(&mut conn).expect("second startup should be idempotent");
    assert_eq!(again.previously_applied, 1);
    assert!(again.is_up_to_date());

    // Exactly the 30 §6 domain tables plus the runner-owned bookkeeping table.
    let mut statement = conn
        .prepare(
            "SELECT name FROM sqlite_master
             WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
        )
        .expect("sqlite_master query should prepare");
    let mut actual_tables: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .expect("sqlite_master query should run")
        .collect::<Result<_, _>>()
        .expect("table names should read");
    actual_tables.sort();
    let mut expected_tables: Vec<String> = TABLES
        .iter()
        .map(|(name, _)| (*name).to_owned())
        .chain(std::iter::once("schema_migrations".to_owned()))
        .collect();
    expected_tables.sort();
    assert_eq!(actual_tables, expected_tables);

    for &(table, specific_columns) in TABLES {
        let columns = table_columns(&conn, table);
        let names: Vec<&str> = columns.iter().map(|(name, ..)| name.as_str()).collect();

        for expected in COMMON_COLUMNS {
            assert!(
                names.contains(&expected),
                "{table} is missing common column {expected}"
            );
        }
        for &expected in specific_columns {
            assert!(
                names.contains(&expected),
                "{table} is missing column {expected}"
            );
        }

        let id = columns
            .iter()
            .find(|(name, ..)| name == "id")
            .expect("id column should exist");
        assert_eq!(id.1, 1, "{table}.id must be NOT NULL");
        assert_eq!(id.3, 1, "{table}.id must be the primary key");
        for timestamp in ["created_at", "updated_at"] {
            let column = columns
                .iter()
                .find(|(name, ..)| name == timestamp)
                .expect("timestamp column should exist");
            assert_eq!(column.1, 1, "{table}.{timestamp} must be NOT NULL");
            assert!(
                column
                    .2
                    .as_deref()
                    .is_some_and(|default| default.contains("strftime")),
                "{table}.{timestamp} must default to a UTC timestamp"
            );
        }
        let created_by = columns
            .iter()
            .find(|(name, ..)| name == "created_by")
            .expect("created_by should exist");
        assert_eq!(
            created_by.1, 0,
            "{table}.created_by stays nullable (bootstrap)"
        );
        let deleted_at = columns
            .iter()
            .find(|(name, ..)| name == "deleted_at")
            .expect("deleted_at should exist");
        assert_eq!(deleted_at.1, 0, "{table}.deleted_at must be nullable");

        let strict_sql: String = conn
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [table],
                |row| row.get(0),
            )
            .expect("table SQL should exist");
        assert!(
            strict_sql.to_ascii_uppercase().contains("STRICT"),
            "{table} must be a STRICT table"
        );
    }

    // Edge 14 optimistic-lock columns on editable quote rows.
    for table in ["quotes", "quote_revisions", "quote_lines"] {
        let columns = table_columns(&conn, table);
        let version = columns
            .iter()
            .find(|(name, ..)| name == "version")
            .expect("version column should exist");
        assert_eq!(version.1, 1, "{table}.version must be NOT NULL");
        assert_eq!(version.2.as_deref(), Some("1"), "{table}.version default");
    }

    let mut statement = conn
        .prepare(
            "SELECT name FROM sqlite_master
             WHERE type = 'index' AND sql IS NOT NULL ORDER BY name",
        )
        .expect("index query should prepare");
    let actual_indexes: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .expect("index query should run")
        .collect::<Result<_, _>>()
        .expect("index names should read");
    let expected_indexes: Vec<String> = INDEXES.iter().map(|s| (*s).to_owned()).collect();
    assert_eq!(actual_indexes, expected_indexes);

    let mut statement = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'trigger' ORDER BY name")
        .expect("trigger query should prepare");
    let triggers: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .expect("trigger query should run")
        .collect::<Result<_, _>>()
        .expect("trigger names should read");
    assert_eq!(
        triggers,
        vec![
            "trg_documents_write_once_delete".to_owned(),
            "trg_documents_write_once_update".to_owned(),
        ]
    );

    let integrity: String = conn
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .expect("integrity_check should run");
    assert_eq!(integrity, "ok");
    let foreign_key_issues: i64 = conn
        .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
            row.get(0)
        })
        .expect("foreign_key_check should run");
    assert_eq!(foreign_key_issues, 0);
}

#[test]
fn schema_enforces_core_constraints_and_defaults() {
    let db = fresh_database();
    let mut conn = open_connection(db.path()).expect("connection should open");
    let foreign_keys: i64 = conn
        .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
        .expect("foreign_keys should be readable");
    assert_eq!(foreign_keys, 1);

    // Single-row settings and PRD defaults.
    conn.execute(
        "INSERT INTO agency_settings (id, name) VALUES ('settings-1', 'Atelier Clair')",
        [],
    )
    .expect("first settings row should insert");
    let defaults: (String, i64, i64, i64, String, i64) = conn
        .query_row(
            "SELECT default_doc_language, rounding_step_c, show_tva_info,
                    tva_rate_bp, price_entry_mode, block_unverified_prices
             FROM agency_settings WHERE id = 'settings-1'",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )
        .expect("settings defaults should be readable");
    assert_eq!(
        defaults,
        ("fr".to_owned(), 10000, 0, 1900, "ht".to_owned(), 1)
    );
    assert!(
        conn.execute(
            "INSERT INTO agency_settings (id, name) VALUES ('settings-2', 'Second')",
            [],
        )
        .is_err(),
        "singleton settings index must reject a second row"
    );

    // Users: unique username, role check, FK on created_by.
    conn.execute(
        "INSERT INTO users (id, username, display_name, role, password_hash)
         VALUES ('user-1', 'gerant', 'Gérant', 'gerant', 'hash')",
        [],
    )
    .expect("user should insert");
    assert!(
        conn.execute(
            "INSERT INTO users (id, username, display_name, role, password_hash)
             VALUES ('user-2', 'gerant', 'Other', 'gerant', 'hash')",
            [],
        )
        .is_err(),
        "duplicate username must fail"
    );
    assert!(
        conn.execute(
            "INSERT INTO users (id, username, display_name, role, password_hash)
             VALUES ('user-3', 'bad', 'Bad', 'admin', 'hash')",
            [],
        )
        .is_err(),
        "unknown role must fail"
    );
    assert!(
        conn.execute(
            "INSERT INTO clients (id, type, name, created_by)
             VALUES ('client-bad-user', 'particulier', 'X', 'missing-user')",
            [],
        )
        .is_err(),
        "created_by must reference an existing user"
    );

    // Clients and tiers: FK, enum check, valid insert.
    assert!(
        conn.execute(
            "INSERT INTO clients (id, type, name, tier_id)
             VALUES ('client-bad-tier', 'particulier', 'X', 'missing-tier')",
            [],
        )
        .is_err(),
        "tier_id must reference an existing tier"
    );
    conn.execute(
        "INSERT INTO client_tiers (id, code, name_fr, adjustment_kind, adjustment_bp)
         VALUES ('tier-1', 'GROS', 'Grossiste', 'discount_bp', 500)",
        [],
    )
    .expect("tier should insert");
    conn.execute(
        "INSERT INTO clients (id, type, name, tier_id)
         VALUES ('client-1', 'entreprise', 'Atelier El Nour', 'tier-1')",
        [],
    )
    .expect("client should insert");
    assert!(
        conn.execute(
            "INSERT INTO clients (id, type, name) VALUES ('client-bad', 'robot', 'X')",
            [],
        )
        .is_err(),
        "unknown client type must fail"
    );

    // Catalog: unit enums, sheet pair check, JSON params.
    conn.execute(
        "INSERT INTO materials (id, name_fr, base_unit, purchase_unit)
         VALUES ('mat-1', 'Dibond 3mm', 'm2', 'sheet')",
        [],
    )
    .expect("material should insert");
    assert!(
        conn.execute(
            "INSERT INTO material_variants
                (id, material_id, label, sheet_w_mm, sheet_h_mm)
             VALUES ('var-bad', 'mat-1', 'broken', 1000, NULL)",
            [],
        )
        .is_err(),
        "sheet dimensions must be both set or both NULL"
    );
    conn.execute(
        "INSERT INTO material_variants
            (id, material_id, label, sheet_w_mm, sheet_h_mm, last_purchase_cost_mc)
         VALUES ('var-1', 'mat-1', '1000x2000', 1000, 2000, 123456)",
        [],
    )
    .expect("valid variant should insert");
    conn.execute(
        "INSERT INTO product_templates (id, name_fr, pricing_unit)
         VALUES ('tpl-1', 'Bannière', 'piece_sheet')",
        [],
    )
    .expect("template should insert");
    assert!(
        conn.execute(
            "INSERT INTO template_materials
                (id, template_id, material_id, consumption_rule, params)
             VALUES ('tm-bad', 'tpl-1', 'mat-1', 'roll', 'not-json')",
            [],
        )
        .is_err(),
        "invalid JSON params must fail"
    );
    conn.execute(
        "INSERT INTO template_materials
            (id, template_id, material_id, variant_id, consumption_rule, params)
         VALUES ('tm-1', 'tpl-1', 'mat-1', 'var-1', 'roll', '{\"gap_mm\":2}')",
        [],
    )
    .expect("valid template material should insert");

    // Pricing rules scope check and volume band bounds.
    conn.execute(
        "INSERT INTO pricing_rules (id, scope_kind, step)
         VALUES ('rule-1', 'all', 'volume_tier')",
        [],
    )
    .expect("all-scope rule should insert");
    assert!(
        conn.execute(
            "INSERT INTO pricing_rules (id, scope_kind, scope_id, step)
             VALUES ('rule-bad', 'category', NULL, 'margin')",
            [],
        )
        .is_err(),
        "non-all scope requires scope_id"
    );
    assert!(
        conn.execute(
            "INSERT INTO volume_tiers (id, rule_id, from_qty_m, to_qty_m, mode, value)
             VALUES ('vt-bad', 'rule-1', 1000, 1000, 'margin_bp', 2500)",
            [],
        )
        .is_err(),
        "to_qty_m must be greater than from_qty_m"
    );

    // Quotes, revisions, lines: optimistic-lock version and immutable draft edit.
    conn.execute(
        "INSERT INTO quotes (id, client_id) VALUES ('quote-1', 'client-1')",
        [],
    )
    .expect("draft quote should insert");
    let quote_defaults: (String, i64, i64) = conn
        .query_row(
            "SELECT status, current_revision, version FROM quotes WHERE id = 'quote-1'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .expect("quote defaults should read");
    assert_eq!(quote_defaults, ("brouillon".to_owned(), 1, 1));
    let updated = conn
        .execute(
            "UPDATE quotes SET status = 'envoye', version = version + 1
             WHERE id = 'quote-1' AND version = 1",
            [],
        )
        .expect("versioned update should run");
    assert_eq!(updated, 1);
    let stale = conn
        .execute(
            "UPDATE quotes SET status = 'accepte', version = version + 1
             WHERE id = 'quote-1' AND version = 1",
            [],
        )
        .expect("stale update should run");
    assert_eq!(stale, 0, "stale optimistic-lock save must touch no row");
    let status: String = conn
        .query_row(
            "SELECT status FROM quotes WHERE id = 'quote-1'",
            [],
            |row| row.get(0),
        )
        .expect("status should read");
    assert_eq!(status, "envoye");

    conn.execute(
        "INSERT INTO quote_revisions (id, quote_id, revision_no)
         VALUES ('rev-1', 'quote-1', 1)",
        [],
    )
    .expect("quote revision should insert");
    assert!(
        conn.execute(
            "INSERT INTO quote_revisions
                (id, quote_id, revision_no, discount_kind, discount_value)
             VALUES ('rev-bad', 'quote-1', 2, 'percent_bp', 10001)",
            [],
        )
        .is_err(),
        "percent discount cannot exceed 10000 bp"
    );
    conn.execute(
        "INSERT INTO quote_lines
            (id, revision_id, position, description_fr, pricing_unit, qty_m)
         VALUES ('line-1', 'rev-1', 0, 'Bannière', 'piece_sheet', 1000)",
        [],
    )
    .expect("quote line should insert");
    let line_defaults: (String, String, i64, i64) = conn
        .query_row(
            "SELECT params, breakdown, cost_c, version FROM quote_lines WHERE id = 'line-1'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .expect("line defaults should read");
    assert_eq!(line_defaults, ("{}".to_owned(), "{}".to_owned(), 0, 1));
    assert!(
        conn.execute(
            "INSERT INTO quote_lines
                (id, revision_id, position, pricing_unit, qty_m)
             VALUES ('line-bad', 'rev-1', 0, 'm2', 1000)",
            [],
        )
        .is_err(),
        "revision position must be unique"
    );
    assert!(
        conn.execute(
            "INSERT INTO quote_lines
                (id, revision_id, position, pricing_unit, qty_m)
             VALUES ('line-zero', 'rev-1', 1, 'm2', 0)",
            [],
        )
        .is_err(),
        "line quantity must be positive"
    );

    // Jobs, payments: positive amounts and void reason pairing.
    conn.execute(
        "INSERT INTO jobs (id, quote_revision_id, client_id)
         VALUES ('job-1', 'rev-1', 'client-1')",
        [],
    )
    .expect("job should insert");
    let job_defaults: (String, String) = conn
        .query_row(
            "SELECT status, priority FROM jobs WHERE id = 'job-1'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("job defaults should read");
    assert_eq!(job_defaults, ("a_faire".to_owned(), "normal".to_owned()));
    assert!(
        conn.execute(
            "INSERT INTO payments (id, job_id, amount_c, method)
             VALUES ('pay-zero', 'job-1', 0, 'especes')",
            [],
        )
        .is_err(),
        "payment amount must be positive"
    );
    conn.execute(
        "INSERT INTO payments (id, job_id, amount_c, method)
         VALUES ('pay-1', 'job-1', 500, 'especes')",
        [],
    )
    .expect("valid payment should insert");
    assert!(
        conn.execute(
            "UPDATE payments SET voided_at = '2026-12-24T10:00:00.000Z' WHERE id = 'pay-1'",
            [],
        )
        .is_err(),
        "voiding a payment requires a reason"
    );
    conn.execute(
        "UPDATE payments
         SET voided_at = '2026-12-24T10:00:00.000Z', void_reason = 'Erreur de saisie'
         WHERE id = 'pay-1'",
        [],
    )
    .expect("void with reason should update in place");

    // Stock: positive lots, movement sign check, FIFO index exists.
    conn.execute(
        "INSERT INTO stock_lots
            (id, variant_id, source, received_at, initial_qty_m, remaining_qty_m, unit_cost_mc)
         VALUES ('lot-1', 'var-1', 'opening', '2026-12-24T09:00:00.000Z', 1000, 1000, 1000)",
        [],
    )
    .expect("stock lot should insert");
    assert!(
        conn.execute(
            "INSERT INTO stock_movements (id, lot_id, variant_id, kind, qty_m, cost_c)
             VALUES ('mov-bad', 'lot-1', 'var-1', 'consume_estimated', 0, 0)",
            [],
        )
        .is_err(),
        "zero-quantity movement must fail"
    );

    // Issued documents are write-once and hold blob XOR path.
    let sha = "a".repeat(64);
    assert!(
        conn.execute(
            "INSERT INTO documents
                (id, kind, number, language, source_id, sha256, snapshot_json, issued_by)
             VALUES ('doc-bad-none', 'devis', 'DEV-2026-0001', 'fr', 'rev-1', ?1, '{}', 'user-1')",
            [sha.as_str()],
        )
        .is_err(),
        "document must store exactly one of pdf_blob/pdf_path"
    );
    conn.execute(
        "INSERT INTO documents
            (id, kind, number, language, source_id, pdf_blob, sha256, snapshot_json, issued_by)
         VALUES ('doc-1', 'devis', 'DEV-2026-0001', 'fr', 'rev-1', X'25504446', ?1, '{}', 'user-1')",
        [sha.as_str()],
    )
    .expect("valid issued document should insert");
    let update_error = conn
        .execute(
            "UPDATE documents SET snapshot_json = '{\"tampered\":true}' WHERE id = 'doc-1'",
            [],
        )
        .expect_err("issued document update must be rejected");
    assert!(update_error.to_string().contains("DOCUMENT_WRITE_ONCE"));
    let delete_error = conn
        .execute("DELETE FROM documents WHERE id = 'doc-1'", [])
        .expect_err("issued document delete must be rejected");
    assert!(delete_error.to_string().contains("DOCUMENT_WRITE_ONCE"));

    // Audit chain row basics.
    assert!(
        conn.execute(
            "INSERT INTO audit_log (id, seq, action, entity, prev_hash, hash)
             VALUES ('audit-bad', 1, 'settings.update', 'agency_settings', 'short', 'short')",
            [],
        )
        .is_err(),
        "audit hashes must be 64 characters"
    );

    // Re-running the migration runner keeps the same schema/checksum.
    let report = run_migrations(&mut conn, MIGRATIONS).expect("migrations should stay current");
    assert!(report.is_up_to_date());
    let checksum: String = conn
        .query_row(
            "SELECT checksum FROM schema_migrations WHERE version = 1",
            [],
            |row| row.get(0),
        )
        .expect("checksum should be readable");
    assert_eq!(checksum, INITIAL_SCHEMA_CHECKSUM);
}
