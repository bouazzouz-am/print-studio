-- 0001_initial_schema.sql
-- Print Studio SQLite v1 schema (PRD §6, PRD §4.3, edge 14).
--
-- Conventions:
-- * All domain tables carry the common columns id (UUID v7), created_at,
--   updated_at, created_by, deleted_at; `schema_migrations` is runner-owned.
-- * Dates are UTC ISO-8601 text; money is integer centimes (i64 in Rust),
--   percentages basis points, dimensions millimetres, quantities milli-units,
--   unit costs milli-centimes (PRD §4.1).
-- * No floats are stored (PRD §4.1, AC-2).
-- * `version` is the optimistic-lock counter (edge 14) on editable quote rows.
-- * FK targets are created before referencing tables; foreign_keys stays ON.
-- * This file is immutable once applied: never edit it; add a new migration.

-- ---------------------------------------------------------------------------
-- Identity, settings, and clients (PRD §6.1)
-- ---------------------------------------------------------------------------

CREATE TABLE users (
    id            TEXT PRIMARY KEY NOT NULL,
    username      TEXT NOT NULL UNIQUE,
    display_name  TEXT NOT NULL,
    role          TEXT NOT NULL CHECK (role IN ('gerant', 'commercial', 'operateur')),
    password_hash TEXT NOT NULL,
    ui_language   TEXT NOT NULL DEFAULT 'fr' CHECK (ui_language IN ('fr', 'ar')),
    is_active     INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    last_login_at TEXT,
    recovery_hash TEXT,
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by    TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at    TEXT
) STRICT;

CREATE TABLE agency_settings (
    id                      TEXT PRIMARY KEY NOT NULL,
    name                    TEXT NOT NULL,
    logo_blob               BLOB,
    address                 TEXT,
    wilaya                  TEXT,
    phones                  TEXT,
    email                   TEXT,
    rc                      TEXT,
    nif                     TEXT,
    nis                     TEXT,
    ai                      TEXT,
    default_doc_language    TEXT NOT NULL DEFAULT 'fr'
                            CHECK (default_doc_language IN ('fr', 'ar', 'fr_ar')),
    default_margin_bp       INTEGER NOT NULL DEFAULT 0 CHECK (default_margin_bp >= 0),
    rounding_step_c         INTEGER NOT NULL DEFAULT 10000
                            CHECK (rounding_step_c IN (5000, 10000)),
    min_job_charge_c        INTEGER NOT NULL DEFAULT 0 CHECK (min_job_charge_c >= 0),
    margin_floor_bp         INTEGER NOT NULL DEFAULT 0 CHECK (margin_floor_bp >= 0),
    quote_validity_days     INTEGER NOT NULL DEFAULT 30 CHECK (quote_validity_days >= 0),
    price_entry_mode        TEXT NOT NULL DEFAULT 'ht'
                            CHECK (price_entry_mode IN ('ht', 'ttc')),
    show_tva_info           INTEGER NOT NULL DEFAULT 0 CHECK (show_tva_info IN (0, 1)),
    tva_rate_bp             INTEGER NOT NULL DEFAULT 1900 CHECK (tva_rate_bp >= 0),
    block_unverified_prices INTEGER NOT NULL DEFAULT 1
                            CHECK (block_unverified_prices IN (0, 1)),
    payment_terms_text      TEXT,
    doc_footer_text         TEXT,
    backup_folder           TEXT,
    backup_retention        INTEGER NOT NULL DEFAULT 14 CHECK (backup_retention >= 0),
    created_at              TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at              TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by              TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at              TEXT
) STRICT;

-- Single-row settings table: at most one row may exist.
CREATE UNIQUE INDEX ux_agency_settings_singleton ON agency_settings ((1));

CREATE TABLE client_tiers (
    id              TEXT PRIMARY KEY NOT NULL,
    code            TEXT NOT NULL UNIQUE,
    name_fr         TEXT NOT NULL,
    name_ar         TEXT,
    adjustment_kind TEXT NOT NULL
                    CHECK (adjustment_kind IN ('discount_bp', 'margin_override_bp')),
    adjustment_bp   INTEGER NOT NULL CHECK (adjustment_bp >= 0),
    created_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by      TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at      TEXT
) STRICT;

CREATE TABLE clients (
    id         TEXT PRIMARY KEY NOT NULL,
    type       TEXT NOT NULL
               CHECK (type IN ('particulier', 'entreprise', 'administration', 'revendeur')),
    name       TEXT NOT NULL,
    phone      TEXT,
    whatsapp   TEXT,
    email      TEXT,
    address    TEXT,
    wilaya     TEXT,
    rc         TEXT,
    nif        TEXT,
    nis        TEXT,
    ai         TEXT,
    notes      TEXT,
    tier_id    TEXT REFERENCES client_tiers(id) ON DELETE RESTRICT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at TEXT
) STRICT;

CREATE INDEX ix_clients_tier_id ON clients (tier_id);
CREATE INDEX ix_clients_name ON clients (name);

-- ---------------------------------------------------------------------------
-- Catalog, templates, and pricing rules (PRD §6.1)
-- ---------------------------------------------------------------------------

CREATE TABLE categories (
    id                 TEXT PRIMARY KEY NOT NULL,
    name_fr            TEXT NOT NULL,
    name_ar            TEXT,
    parent_id          TEXT REFERENCES categories(id) ON DELETE RESTRICT,
    default_margin_bp  INTEGER CHECK (default_margin_bp IS NULL OR default_margin_bp >= 0),
    created_at         TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at         TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by         TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at         TEXT
) STRICT;

CREATE INDEX ix_categories_parent_id ON categories (parent_id);
CREATE INDEX ix_categories_name_fr ON categories (name_fr);

CREATE TABLE materials (
    id                      TEXT PRIMARY KEY NOT NULL,
    name_fr                 TEXT NOT NULL,
    name_ar                 TEXT,
    category_id             TEXT REFERENCES categories(id) ON DELETE RESTRICT,
    base_unit               TEXT NOT NULL
                            CHECK (base_unit IN ('m2', 'm', 'piece', 'sheet', 'ml', 'l', 'kg', 'hour')),
    purchase_unit           TEXT NOT NULL
                            CHECK (purchase_unit IN ('m2', 'm', 'piece', 'sheet', 'ml', 'l', 'kg', 'hour')),
    purchase_to_base_factor_m INTEGER NOT NULL DEFAULT 1000
                            CHECK (purchase_to_base_factor_m > 0),
    track_stock             INTEGER NOT NULL DEFAULT 1 CHECK (track_stock IN (0, 1)),
    low_stock_threshold_m   INTEGER NOT NULL DEFAULT 0 CHECK (low_stock_threshold_m >= 0),
    last_purchase_cost_mc   INTEGER NOT NULL DEFAULT 0 CHECK (last_purchase_cost_mc >= 0),
    notes                   TEXT,
    is_example              INTEGER NOT NULL DEFAULT 0 CHECK (is_example IN (0, 1)),
    needs_verification      INTEGER NOT NULL DEFAULT 0 CHECK (needs_verification IN (0, 1)),
    created_at              TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at              TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by              TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at              TEXT
) STRICT;

CREATE INDEX ix_materials_category_id ON materials (category_id);
CREATE INDEX ix_materials_name_fr ON materials (name_fr);
CREATE INDEX ix_materials_needs_verification ON materials (needs_verification);

CREATE TABLE material_variants (
    id                    TEXT PRIMARY KEY NOT NULL,
    material_id           TEXT NOT NULL REFERENCES materials(id) ON DELETE RESTRICT,
    label                 TEXT NOT NULL,
    roll_width_mm         INTEGER CHECK (roll_width_mm IS NULL OR roll_width_mm > 0),
    sheet_w_mm            INTEGER CHECK (sheet_w_mm IS NULL OR sheet_w_mm > 0),
    sheet_h_mm            INTEGER CHECK (sheet_h_mm IS NULL OR sheet_h_mm > 0),
    last_purchase_cost_mc INTEGER NOT NULL DEFAULT 0 CHECK (last_purchase_cost_mc >= 0),
    sku                   TEXT,
    created_at            TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at            TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by            TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at            TEXT,
    UNIQUE (material_id, label),
    CHECK ((sheet_w_mm IS NULL) = (sheet_h_mm IS NULL))
) STRICT;

CREATE INDEX ix_material_variants_sku ON material_variants (sku);

CREATE TABLE operations (
    id            TEXT PRIMARY KEY NOT NULL,
    name_fr       TEXT NOT NULL,
    name_ar       TEXT,
    unit          TEXT NOT NULL CHECK (unit IN ('m2', 'm', 'piece', 'hour')),
    rate_c        INTEGER NOT NULL DEFAULT 0 CHECK (rate_c >= 0),
    min_charge_c  INTEGER NOT NULL DEFAULT 0 CHECK (min_charge_c >= 0),
    is_machine    INTEGER NOT NULL DEFAULT 0 CHECK (is_machine IN (0, 1)),
    notes         TEXT,
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by    TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at    TEXT
) STRICT;

CREATE INDEX ix_operations_name_fr ON operations (name_fr);

CREATE TABLE product_templates (
    id               TEXT PRIMARY KEY NOT NULL,
    name_fr          TEXT NOT NULL,
    name_ar          TEXT,
    category_id      TEXT REFERENCES categories(id) ON DELETE RESTRICT,
    pricing_unit     TEXT NOT NULL
                     CHECK (pricing_unit IN ('m2', 'm', 'piece_sheet', 'fixed_hour', 'kit')),
    default_waste_bp INTEGER NOT NULL DEFAULT 0 CHECK (default_waste_bp >= 0),
    default_setup_c  INTEGER NOT NULL DEFAULT 0 CHECK (default_setup_c >= 0),
    is_example       INTEGER NOT NULL DEFAULT 0 CHECK (is_example IN (0, 1)),
    created_at       TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at       TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by       TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at       TEXT
) STRICT;

CREATE INDEX ix_product_templates_category_id ON product_templates (category_id);
CREATE INDEX ix_product_templates_name_fr ON product_templates (name_fr);

CREATE TABLE template_materials (
    id               TEXT PRIMARY KEY NOT NULL,
    template_id      TEXT NOT NULL REFERENCES product_templates(id) ON DELETE RESTRICT,
    material_id      TEXT NOT NULL REFERENCES materials(id) ON DELETE RESTRICT,
    variant_id       TEXT REFERENCES material_variants(id) ON DELETE RESTRICT,
    consumption_rule TEXT NOT NULL,
    params           TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(params)),
    created_at       TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at       TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by       TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at       TEXT
) STRICT;

CREATE INDEX ix_template_materials_template_id ON template_materials (template_id);
CREATE INDEX ix_template_materials_material_id ON template_materials (material_id);
CREATE INDEX ix_template_materials_variant_id ON template_materials (variant_id);

CREATE TABLE template_operations (
    id            TEXT PRIMARY KEY NOT NULL,
    template_id   TEXT NOT NULL REFERENCES product_templates(id) ON DELETE RESTRICT,
    operation_id  TEXT NOT NULL REFERENCES operations(id) ON DELETE RESTRICT,
    units_rule    TEXT NOT NULL,
    params        TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(params)),
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by    TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at    TEXT
) STRICT;

CREATE INDEX ix_template_operations_template_id ON template_operations (template_id);
CREATE INDEX ix_template_operations_operation_id ON template_operations (operation_id);

CREATE TABLE template_kit_items (
    id                TEXT PRIMARY KEY NOT NULL,
    template_id       TEXT NOT NULL REFERENCES product_templates(id) ON DELETE RESTRICT,
    child_template_id TEXT NOT NULL REFERENCES product_templates(id) ON DELETE RESTRICT,
    qty_rule          TEXT NOT NULL,
    created_at        TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at        TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by        TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at        TEXT,
    UNIQUE (template_id, child_template_id),
    CHECK (template_id <> child_template_id)
) STRICT;

CREATE INDEX ix_template_kit_items_child_template_id ON template_kit_items (child_template_id);

CREATE TABLE pricing_rules (
    id         TEXT PRIMARY KEY NOT NULL,
    scope_kind TEXT NOT NULL
               CHECK (scope_kind IN ('all', 'category', 'material', 'template', 'client_tier')),
    scope_id   TEXT,
    step       TEXT NOT NULL
               CHECK (step IN ('margin', 'volume_tier', 'client_adjust', 'min_charge')),
    params     TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(params)),
    priority   INTEGER NOT NULL DEFAULT 0,
    is_active  INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at TEXT,
    CHECK (
        (scope_kind = 'all' AND scope_id IS NULL)
        OR (scope_kind <> 'all' AND scope_id IS NOT NULL)
    )
) STRICT;

CREATE INDEX ix_pricing_rules_lookup
    ON pricing_rules (scope_kind, scope_id, step, is_active, priority);

CREATE TABLE volume_tiers (
    id          TEXT PRIMARY KEY NOT NULL,
    rule_id     TEXT NOT NULL REFERENCES pricing_rules(id) ON DELETE RESTRICT,
    from_qty_m  INTEGER NOT NULL CHECK (from_qty_m >= 0),
    to_qty_m    INTEGER CHECK (to_qty_m IS NULL OR to_qty_m > from_qty_m),
    mode        TEXT NOT NULL CHECK (mode IN ('unit_price_c', 'margin_bp')),
    value       INTEGER NOT NULL CHECK (value >= 0),
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by  TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at  TEXT,
    UNIQUE (rule_id, from_qty_m)
) STRICT;

-- ---------------------------------------------------------------------------
-- Commercial documents and production (PRD §6.3)
-- ---------------------------------------------------------------------------

CREATE TABLE quotes (
    id               TEXT PRIMARY KEY NOT NULL,
    number           TEXT UNIQUE,
    client_id        TEXT NOT NULL REFERENCES clients(id) ON DELETE RESTRICT,
    status           TEXT NOT NULL DEFAULT 'brouillon'
                     CHECK (status IN ('brouillon', 'envoye', 'accepte', 'refuse', 'expire')),
    current_revision INTEGER NOT NULL DEFAULT 1 CHECK (current_revision >= 1),
    valid_until      TEXT,
    language         TEXT NOT NULL DEFAULT 'fr' CHECK (language IN ('fr', 'ar', 'fr_ar')),
    version          INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    created_at       TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at       TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by       TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at       TEXT
) STRICT;

CREATE INDEX ix_quotes_client_id ON quotes (client_id);
CREATE INDEX ix_quotes_status ON quotes (status);
CREATE INDEX ix_quotes_valid_until ON quotes (valid_until);

CREATE TABLE quote_revisions (
    id               TEXT PRIMARY KEY NOT NULL,
    quote_id         TEXT NOT NULL REFERENCES quotes(id) ON DELETE RESTRICT,
    revision_no      INTEGER NOT NULL CHECK (revision_no >= 1),
    subtotal_c       INTEGER NOT NULL DEFAULT 0 CHECK (subtotal_c >= 0),
    discount_kind    TEXT NOT NULL DEFAULT 'none'
                     CHECK (discount_kind IN ('none', 'percent_bp', 'fixed_c')),
    discount_value   INTEGER NOT NULL DEFAULT 0 CHECK (discount_value >= 0),
    job_min_applied  INTEGER NOT NULL DEFAULT 0 CHECK (job_min_applied IN (0, 1)),
    total_c          INTEGER NOT NULL DEFAULT 0 CHECK (total_c >= 0),
    cost_total_c     INTEGER NOT NULL DEFAULT 0 CHECK (cost_total_c >= 0),
    margin_bp        INTEGER NOT NULL DEFAULT 0,
    note             TEXT,
    version          INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    created_at       TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at       TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by       TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at       TEXT,
    UNIQUE (quote_id, revision_no),
    CHECK (discount_kind <> 'percent_bp' OR discount_value <= 10000)
) STRICT;

CREATE TABLE quote_lines (
    id                   TEXT PRIMARY KEY NOT NULL,
    revision_id          TEXT NOT NULL REFERENCES quote_revisions(id) ON DELETE RESTRICT,
    position             INTEGER NOT NULL CHECK (position >= 0),
    template_id          TEXT REFERENCES product_templates(id) ON DELETE RESTRICT,
    description_fr       TEXT,
    description_ar       TEXT,
    pricing_unit         TEXT NOT NULL
                         CHECK (pricing_unit IN ('m2', 'm', 'piece_sheet', 'fixed_hour', 'kit')),
    width_mm             INTEGER CHECK (width_mm IS NULL OR width_mm > 0),
    height_mm            INTEGER CHECK (height_mm IS NULL OR height_mm > 0),
    qty_m                INTEGER NOT NULL CHECK (qty_m > 0),
    params               TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(params)),
    breakdown            TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(breakdown)),
    cost_c               INTEGER NOT NULL DEFAULT 0 CHECK (cost_c >= 0),
    price_before_round_c INTEGER NOT NULL DEFAULT 0 CHECK (price_before_round_c >= 0),
    final_c              INTEGER NOT NULL DEFAULT 0 CHECK (final_c >= 0),
    price_override_c     INTEGER CHECK (price_override_c IS NULL OR price_override_c >= 0),
    override_reason      TEXT,
    override_by          TEXT REFERENCES users(id) ON DELETE RESTRICT,
    version              INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    created_at           TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at           TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by           TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at           TEXT,
    UNIQUE (revision_id, position)
) STRICT;

CREATE INDEX ix_quote_lines_revision_id ON quote_lines (revision_id);
CREATE INDEX ix_quote_lines_template_id ON quote_lines (template_id);

CREATE TABLE jobs (
    id                 TEXT PRIMARY KEY NOT NULL,
    number             TEXT UNIQUE,
    quote_revision_id  TEXT NOT NULL REFERENCES quote_revisions(id) ON DELETE RESTRICT,
    client_id          TEXT NOT NULL REFERENCES clients(id) ON DELETE RESTRICT,
    status             TEXT NOT NULL DEFAULT 'a_faire'
                       CHECK (status IN ('a_faire', 'en_production', 'pret', 'livre', 'annule')),
    priority           TEXT NOT NULL DEFAULT 'normal' CHECK (priority IN ('normal', 'urgent')),
    due_date           TEXT,
    invoiced_externally INTEGER NOT NULL DEFAULT 0 CHECK (invoiced_externally IN (0, 1)),
    invoice_ref        TEXT,
    created_at         TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at         TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by         TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at         TEXT
) STRICT;

CREATE INDEX ix_jobs_quote_revision_id ON jobs (quote_revision_id);
CREATE INDEX ix_jobs_client_id ON jobs (client_id);
CREATE INDEX ix_jobs_status_due_date ON jobs (status, due_date);
CREATE INDEX ix_jobs_priority ON jobs (priority);

CREATE TABLE job_consumption (
    id             TEXT PRIMARY KEY NOT NULL,
    job_id         TEXT NOT NULL REFERENCES jobs(id) ON DELETE RESTRICT,
    quote_line_id  TEXT NOT NULL REFERENCES quote_lines(id) ON DELETE RESTRICT,
    variant_id     TEXT NOT NULL REFERENCES material_variants(id) ON DELETE RESTRICT,
    estimated_qty_m INTEGER NOT NULL DEFAULT 0 CHECK (estimated_qty_m >= 0),
    actual_qty_m   INTEGER CHECK (actual_qty_m IS NULL OR actual_qty_m >= 0),
    waste_qty_m    INTEGER NOT NULL DEFAULT 0 CHECK (waste_qty_m >= 0),
    reason         TEXT,
    logged_by      TEXT REFERENCES users(id) ON DELETE RESTRICT,
    created_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by     TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at     TEXT
) STRICT;

CREATE INDEX ix_job_consumption_job_id ON job_consumption (job_id);
CREATE INDEX ix_job_consumption_quote_line_id ON job_consumption (quote_line_id);
CREATE INDEX ix_job_consumption_variant_id ON job_consumption (variant_id);

CREATE TABLE deliveries (
    id              TEXT PRIMARY KEY NOT NULL,
    job_id          TEXT NOT NULL REFERENCES jobs(id) ON DELETE RESTRICT,
    number          TEXT UNIQUE,
    delivered_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    note            TEXT,
    received_by_name TEXT,
    created_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by      TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at      TEXT
) STRICT;

CREATE INDEX ix_deliveries_job_id ON deliveries (job_id);
CREATE INDEX ix_deliveries_delivered_at ON deliveries (delivered_at);

CREATE TABLE delivery_lines (
    id             TEXT PRIMARY KEY NOT NULL,
    delivery_id    TEXT NOT NULL REFERENCES deliveries(id) ON DELETE RESTRICT,
    quote_line_id  TEXT NOT NULL REFERENCES quote_lines(id) ON DELETE RESTRICT,
    qty_m          INTEGER NOT NULL CHECK (qty_m > 0),
    created_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by     TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at     TEXT
) STRICT;

CREATE INDEX ix_delivery_lines_delivery_id ON delivery_lines (delivery_id);
CREATE INDEX ix_delivery_lines_quote_line_id ON delivery_lines (quote_line_id);

CREATE TABLE payments (
    id          TEXT PRIMARY KEY NOT NULL,
    job_id      TEXT NOT NULL REFERENCES jobs(id) ON DELETE RESTRICT,
    amount_c    INTEGER NOT NULL CHECK (amount_c > 0),
    paid_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    method      TEXT NOT NULL
                CHECK (method IN ('especes', 'virement', 'cheque', 'ccp', 'baridimob', 'autre')),
    note        TEXT,
    voided_at   TEXT,
    void_reason TEXT,
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by  TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at  TEXT,
    CHECK (
        (voided_at IS NULL AND void_reason IS NULL)
        OR (
            voided_at IS NOT NULL
            AND void_reason IS NOT NULL
            AND length(trim(void_reason)) > 0
        )
    )
) STRICT;

CREATE INDEX ix_payments_job_id ON payments (job_id);
CREATE INDEX ix_payments_paid_at ON payments (paid_at);

-- ---------------------------------------------------------------------------
-- Stock (PRD §6.2)
-- ---------------------------------------------------------------------------

CREATE TABLE purchases (
    id            TEXT PRIMARY KEY NOT NULL,
    purchase_date TEXT NOT NULL,
    supplier_name TEXT,
    note          TEXT,
    total_c       INTEGER NOT NULL DEFAULT 0 CHECK (total_c >= 0),
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by    TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at    TEXT
) STRICT;

CREATE INDEX ix_purchases_purchase_date ON purchases (purchase_date);

CREATE TABLE purchase_lines (
    id                            TEXT PRIMARY KEY NOT NULL,
    purchase_id                   TEXT NOT NULL REFERENCES purchases(id) ON DELETE RESTRICT,
    variant_id                    TEXT NOT NULL REFERENCES material_variants(id) ON DELETE RESTRICT,
    qty_purchase_unit_m           INTEGER NOT NULL CHECK (qty_purchase_unit_m > 0),
    unit_cost_c_per_purchase_unit INTEGER NOT NULL CHECK (unit_cost_c_per_purchase_unit >= 0),
    unit_cost_mc                  INTEGER NOT NULL CHECK (unit_cost_mc >= 0),
    created_at                    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at                    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by                    TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at                    TEXT
) STRICT;

CREATE INDEX ix_purchase_lines_purchase_id ON purchase_lines (purchase_id);
CREATE INDEX ix_purchase_lines_variant_id ON purchase_lines (variant_id);

CREATE TABLE stock_lots (
    id             TEXT PRIMARY KEY NOT NULL,
    variant_id     TEXT NOT NULL REFERENCES material_variants(id) ON DELETE RESTRICT,
    source         TEXT NOT NULL CHECK (source IN ('purchase', 'opening', 'adjustment')),
    received_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    initial_qty_m  INTEGER NOT NULL CHECK (initial_qty_m >= 0),
    remaining_qty_m INTEGER NOT NULL,
    unit_cost_mc   INTEGER NOT NULL CHECK (unit_cost_mc >= 0),
    created_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by     TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at     TEXT
) STRICT;

-- FIFO order: oldest received_at first, ties broken by lowest lot id.
CREATE INDEX ix_stock_lots_fifo ON stock_lots (variant_id, received_at, id);

CREATE TABLE stock_movements (
    id         TEXT PRIMARY KEY NOT NULL,
    lot_id     TEXT NOT NULL REFERENCES stock_lots(id) ON DELETE RESTRICT,
    variant_id TEXT NOT NULL REFERENCES material_variants(id) ON DELETE RESTRICT,
    kind       TEXT NOT NULL
               CHECK (kind IN (
                   'purchase', 'opening', 'consume_estimated', 'consume_actual',
                   'waste', 'adjust', 'reversal'
               )),
    qty_m      INTEGER NOT NULL CHECK (qty_m <> 0),
    cost_c     INTEGER NOT NULL,
    job_id     TEXT REFERENCES jobs(id) ON DELETE RESTRICT,
    reason     TEXT,
    user_id    TEXT REFERENCES users(id) ON DELETE RESTRICT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at TEXT
) STRICT;

CREATE INDEX ix_stock_movements_lot_id ON stock_movements (lot_id);
CREATE INDEX ix_stock_movements_variant_id ON stock_movements (variant_id);
CREATE INDEX ix_stock_movements_job_id ON stock_movements (job_id);
CREATE INDEX ix_stock_movements_kind ON stock_movements (kind);

-- ---------------------------------------------------------------------------
-- Issued documents, numbering, audit, and import (PRD §6.3)
-- ---------------------------------------------------------------------------

CREATE TABLE documents (
    id            TEXT PRIMARY KEY NOT NULL,
    kind          TEXT NOT NULL CHECK (kind IN ('devis', 'bc', 'bl')),
    number        TEXT NOT NULL,
    revision_no   INTEGER NOT NULL DEFAULT 1 CHECK (revision_no >= 1),
    language      TEXT NOT NULL CHECK (language IN ('fr', 'ar', 'fr_ar')),
    template_code TEXT,
    source_id     TEXT NOT NULL,
    pdf_blob      BLOB,
    pdf_path      TEXT,
    sha256        TEXT NOT NULL CHECK (length(sha256) = 64),
    snapshot_json TEXT NOT NULL CHECK (json_valid(snapshot_json)),
    issued_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    issued_by     TEXT NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by    TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at    TEXT,
    UNIQUE (kind, number),
    CHECK (
        (pdf_blob IS NOT NULL AND pdf_path IS NULL)
        OR (pdf_blob IS NULL AND pdf_path IS NOT NULL)
    )
) STRICT;

CREATE INDEX ix_documents_source_id ON documents (source_id);
CREATE INDEX ix_documents_issued_at ON documents (issued_at);

-- Issued documents are write-once (PRD §6.4): only the stored PDF is read.
CREATE TRIGGER trg_documents_write_once_update
BEFORE UPDATE ON documents
BEGIN
    SELECT RAISE(ABORT, 'DOCUMENT_WRITE_ONCE');
END;

CREATE TRIGGER trg_documents_write_once_delete
BEFORE DELETE ON documents
BEGIN
    SELECT RAISE(ABORT, 'DOCUMENT_WRITE_ONCE');
END;

CREATE TABLE numbering_sequences (
    id          TEXT PRIMARY KEY NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('devis', 'bc', 'bl')),
    year        INTEGER NOT NULL CHECK (year > 0),
    last_number INTEGER NOT NULL DEFAULT 0 CHECK (last_number >= 0),
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by  TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at  TEXT,
    UNIQUE (kind, year)
) STRICT;

CREATE TABLE audit_log (
    id          TEXT PRIMARY KEY NOT NULL,
    seq         INTEGER NOT NULL UNIQUE CHECK (seq > 0),
    at          TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    user_id     TEXT REFERENCES users(id) ON DELETE RESTRICT,
    action      TEXT NOT NULL,
    entity      TEXT NOT NULL,
    entity_id   TEXT,
    before_json TEXT CHECK (before_json IS NULL OR json_valid(before_json)),
    after_json  TEXT CHECK (after_json IS NULL OR json_valid(after_json)),
    reason      TEXT,
    prev_hash   TEXT NOT NULL CHECK (length(prev_hash) = 64),
    hash        TEXT NOT NULL UNIQUE CHECK (length(hash) = 64),
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by  TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at  TEXT
) STRICT;

CREATE INDEX ix_audit_log_at ON audit_log (at);
CREATE INDEX ix_audit_log_entity ON audit_log (entity, entity_id);
CREATE INDEX ix_audit_log_user_id ON audit_log (user_id);

CREATE TABLE import_batches (
    id          TEXT PRIMARY KEY NOT NULL,
    kind        TEXT NOT NULL,
    filename    TEXT NOT NULL,
    row_counts  TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(row_counts)),
    status      TEXT NOT NULL,
    report_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(report_json)),
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_by  TEXT REFERENCES users(id) ON DELETE RESTRICT,
    deleted_at  TEXT
) STRICT;

CREATE INDEX ix_import_batches_kind ON import_batches (kind);
CREATE INDEX ix_import_batches_status ON import_batches (status);
