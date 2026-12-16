-- Phase 2: skema bisnis lengkap.
--
-- Konvensi (docs/ARCHITECTURE.md ADR-08, ADR-11):
-- * Uang & panjang = TEXT desimal kanonik ("48000", "3.2"), dihitung dengan rust_decimal.
--   CHECK di bawah hanya menolak format rusak/negatif; kanonikalisasi dilakukan Rust.
-- * Panjang dalam meter, uang dalam Rupiah.
-- * Timestamp = TEXT ISO-8601 UTC.
-- * Data yang sudah dipakai transaksi tidak dihapus: dinonaktifkan (is_active = 0) atau dibatalkan.
-- * Pesanan menyimpan salinan (snapshot) nama, harga, dan modal saat dibuat.

-- Master bahan, misalnya "Vinyl 280".
CREATE TABLE materials (
    id          INTEGER PRIMARY KEY,
    name        TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK (length(trim(name)) > 0),
    description TEXT NOT NULL DEFAULT '',
    is_active   INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

-- Pilihan lebar bahan per material (3.2 m, 2.2 m, ...) beserta panjang standar satu roll.
CREATE TABLE material_width_options (
    id            INTEGER PRIMARY KEY,
    material_id   INTEGER NOT NULL REFERENCES materials (id) ON DELETE RESTRICT,
    width_m       TEXT NOT NULL CHECK (width_m GLOB '[0-9]*' AND width_m NOT GLOB '*[^0-9.]*' AND width_m NOT GLOB '*.*.*' AND width_m NOT GLOB '*.' AND CAST(width_m AS REAL) > 0),
    roll_length_m TEXT NOT NULL CHECK (roll_length_m GLOB '[0-9]*' AND roll_length_m NOT GLOB '*[^0-9.]*' AND roll_length_m NOT GLOB '*.*.*' AND roll_length_m NOT GLOB '*.' AND CAST(roll_length_m AS REAL) > 0),
    is_active     INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE (material_id, width_m)
) STRICT;

-- Riwayat harga per meter lari untuk tiap pilihan lebar.
-- Harga berlaku = baris dengan effective_from terbaru yang <= sekarang.
CREATE TABLE material_prices (
    id               INTEGER PRIMARY KEY,
    width_option_id  INTEGER NOT NULL REFERENCES material_width_options (id) ON DELETE RESTRICT,
    sell_price_per_m TEXT NOT NULL CHECK (sell_price_per_m GLOB '[0-9]*' AND sell_price_per_m NOT GLOB '*[^0-9.]*' AND sell_price_per_m NOT GLOB '*.*.*' AND sell_price_per_m NOT GLOB '*.'),
    cost_price_per_m TEXT NOT NULL CHECK (cost_price_per_m GLOB '[0-9]*' AND cost_price_per_m NOT GLOB '*[^0-9.]*' AND cost_price_per_m NOT GLOB '*.*.*' AND cost_price_per_m NOT GLOB '*.'),
    effective_from   TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    created_at       TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE (width_option_id, effective_from)
) STRICT;

-- Jenis finishing dengan harga jual & modal per satuan.
CREATE TABLE finishing_types (
    id          INTEGER PRIMARY KEY,
    name        TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK (length(trim(name)) > 0),
    unit        TEXT NOT NULL CHECK (unit IN ('per_point', 'per_meter', 'fixed')),
    sell_price  TEXT NOT NULL CHECK (sell_price GLOB '[0-9]*' AND sell_price NOT GLOB '*[^0-9.]*' AND sell_price NOT GLOB '*.*.*' AND sell_price NOT GLOB '*.'),
    cost_price  TEXT NOT NULL CHECK (cost_price GLOB '[0-9]*' AND cost_price NOT GLOB '*[^0-9.]*' AND cost_price NOT GLOB '*.*.*' AND cost_price NOT GLOB '*.'),
    is_active   INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

-- Pesanan. Total disimpan sebagai snapshot hasil hitung Rust saat disimpan.
CREATE TABLE orders (
    id              INTEGER PRIMARY KEY,
    order_number    TEXT NOT NULL UNIQUE CHECK (length(trim(order_number)) > 0),
    customer_name   TEXT NOT NULL DEFAULT '',
    status          TEXT NOT NULL DEFAULT 'saved' CHECK (status IN ('saved', 'cancelled')),
    material_total  TEXT NOT NULL CHECK (material_total GLOB '[0-9]*' AND material_total NOT GLOB '*[^0-9.]*' AND material_total NOT GLOB '*.*.*' AND material_total NOT GLOB '*.'),
    finishing_total TEXT NOT NULL CHECK (finishing_total GLOB '[0-9]*' AND finishing_total NOT GLOB '*[^0-9.]*' AND finishing_total NOT GLOB '*.*.*' AND finishing_total NOT GLOB '*.'),
    grand_total     TEXT NOT NULL CHECK (grand_total GLOB '[0-9]*' AND grand_total NOT GLOB '*[^0-9.]*' AND grand_total NOT GLOB '*.*.*' AND grand_total NOT GLOB '*.'),
    cost_total      TEXT NOT NULL CHECK (cost_total GLOB '[0-9]*' AND cost_total NOT GLOB '*[^0-9.]*' AND cost_total NOT GLOB '*.*.*' AND cost_total NOT GLOB '*.'),
    notes           TEXT NOT NULL DEFAULT '',
    created_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    cancelled_at    TEXT,
    CHECK ((status = 'cancelled') = (cancelled_at IS NOT NULL))
) STRICT;

CREATE INDEX idx_orders_created_at ON orders (created_at);

-- Item pesanan (metode INDIVIDUAL: panjang bahan = panjang banner × jumlah).
CREATE TABLE order_items (
    id                 INTEGER PRIMARY KEY,
    order_id           INTEGER NOT NULL REFERENCES orders (id) ON DELETE RESTRICT,
    material_id        INTEGER NOT NULL REFERENCES materials (id) ON DELETE RESTRICT,
    width_option_id    INTEGER NOT NULL REFERENCES material_width_options (id) ON DELETE RESTRICT,
    -- snapshot master saat pesanan dibuat
    material_name      TEXT NOT NULL,
    material_width_m   TEXT NOT NULL CHECK (material_width_m GLOB '[0-9]*' AND material_width_m NOT GLOB '*[^0-9.]*' AND material_width_m NOT GLOB '*.*.*' AND material_width_m NOT GLOB '*.' AND CAST(material_width_m AS REAL) > 0),
    sell_price_per_m   TEXT NOT NULL CHECK (sell_price_per_m GLOB '[0-9]*' AND sell_price_per_m NOT GLOB '*[^0-9.]*' AND sell_price_per_m NOT GLOB '*.*.*' AND sell_price_per_m NOT GLOB '*.'),
    cost_price_per_m   TEXT NOT NULL CHECK (cost_price_per_m GLOB '[0-9]*' AND cost_price_per_m NOT GLOB '*[^0-9.]*' AND cost_price_per_m NOT GLOB '*.*.*' AND cost_price_per_m NOT GLOB '*.'),
    -- input operator
    banner_length_m    TEXT NOT NULL CHECK (banner_length_m GLOB '[0-9]*' AND banner_length_m NOT GLOB '*[^0-9.]*' AND banner_length_m NOT GLOB '*.*.*' AND banner_length_m NOT GLOB '*.' AND CAST(banner_length_m AS REAL) > 0),
    banner_width_m     TEXT NOT NULL CHECK (banner_width_m GLOB '[0-9]*' AND banner_width_m NOT GLOB '*[^0-9.]*' AND banner_width_m NOT GLOB '*.*.*' AND banner_width_m NOT GLOB '*.' AND CAST(banner_width_m AS REAL) > 0),
    quantity           INTEGER NOT NULL CHECK (quantity > 0),
    -- hasil hitung Rust
    material_length_m  TEXT NOT NULL CHECK (material_length_m GLOB '[0-9]*' AND material_length_m NOT GLOB '*[^0-9.]*' AND material_length_m NOT GLOB '*.*.*' AND material_length_m NOT GLOB '*.'),
    material_subtotal  TEXT NOT NULL CHECK (material_subtotal GLOB '[0-9]*' AND material_subtotal NOT GLOB '*[^0-9.]*' AND material_subtotal NOT GLOB '*.*.*' AND material_subtotal NOT GLOB '*.'),
    material_cost      TEXT NOT NULL CHECK (material_cost GLOB '[0-9]*' AND material_cost NOT GLOB '*[^0-9.]*' AND material_cost NOT GLOB '*.*.*' AND material_cost NOT GLOB '*.'),
    finishing_subtotal TEXT NOT NULL CHECK (finishing_subtotal GLOB '[0-9]*' AND finishing_subtotal NOT GLOB '*[^0-9.]*' AND finishing_subtotal NOT GLOB '*.*.*' AND finishing_subtotal NOT GLOB '*.'),
    finishing_cost     TEXT NOT NULL CHECK (finishing_cost GLOB '[0-9]*' AND finishing_cost NOT GLOB '*[^0-9.]*' AND finishing_cost NOT GLOB '*.*.*' AND finishing_cost NOT GLOB '*.'),
    line_total         TEXT NOT NULL CHECK (line_total GLOB '[0-9]*' AND line_total NOT GLOB '*[^0-9.]*' AND line_total NOT GLOB '*.*.*' AND line_total NOT GLOB '*.'),
    created_at         TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    -- lebar banner tidak boleh melebihi lebar bahan (validasi utama tetap di Rust)
    CHECK (CAST(banner_width_m AS REAL) <= CAST(material_width_m AS REAL))
) STRICT;

CREATE INDEX idx_order_items_order ON order_items (order_id);
CREATE INDEX idx_order_items_material ON order_items (material_id);
CREATE INDEX idx_order_items_width_option ON order_items (width_option_id);

-- Finishing per item pesanan, dengan snapshot nama, satuan, dan harga.
CREATE TABLE order_finishings (
    id                INTEGER PRIMARY KEY,
    order_item_id     INTEGER NOT NULL REFERENCES order_items (id) ON DELETE RESTRICT,
    finishing_type_id INTEGER NOT NULL REFERENCES finishing_types (id) ON DELETE RESTRICT,
    finishing_name    TEXT NOT NULL,
    unit              TEXT NOT NULL CHECK (unit IN ('per_point', 'per_meter', 'fixed')),
    sell_price        TEXT NOT NULL CHECK (sell_price GLOB '[0-9]*' AND sell_price NOT GLOB '*[^0-9.]*' AND sell_price NOT GLOB '*.*.*' AND sell_price NOT GLOB '*.'),
    cost_price        TEXT NOT NULL CHECK (cost_price GLOB '[0-9]*' AND cost_price NOT GLOB '*[^0-9.]*' AND cost_price NOT GLOB '*.*.*' AND cost_price NOT GLOB '*.'),
    quantity          TEXT NOT NULL CHECK (quantity GLOB '[0-9]*' AND quantity NOT GLOB '*[^0-9.]*' AND quantity NOT GLOB '*.*.*' AND quantity NOT GLOB '*.' AND CAST(quantity AS REAL) > 0),
    subtotal          TEXT NOT NULL CHECK (subtotal GLOB '[0-9]*' AND subtotal NOT GLOB '*[^0-9.]*' AND subtotal NOT GLOB '*.*.*' AND subtotal NOT GLOB '*.'),
    cost_subtotal     TEXT NOT NULL CHECK (cost_subtotal GLOB '[0-9]*' AND cost_subtotal NOT GLOB '*[^0-9.]*' AND cost_subtotal NOT GLOB '*.*.*' AND cost_subtotal NOT GLOB '*.'),
    created_at        TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

CREATE INDEX idx_order_finishings_item ON order_finishings (order_item_id);
CREATE INDEX idx_order_finishings_type ON order_finishings (finishing_type_id);

-- Roll fisik di gudang. Sisa panjang diperbarui bersama inventory_movements dalam satu transaksi.
CREATE TABLE inventory_rolls (
    id                 INTEGER PRIMARY KEY,
    width_option_id    INTEGER NOT NULL REFERENCES material_width_options (id) ON DELETE RESTRICT,
    roll_length_m      TEXT NOT NULL CHECK (roll_length_m GLOB '[0-9]*' AND roll_length_m NOT GLOB '*[^0-9.]*' AND roll_length_m NOT GLOB '*.*.*' AND roll_length_m NOT GLOB '*.' AND CAST(roll_length_m AS REAL) > 0),
    remaining_length_m TEXT NOT NULL CHECK (remaining_length_m GLOB '[0-9]*' AND remaining_length_m NOT GLOB '*[^0-9.]*' AND remaining_length_m NOT GLOB '*.*.*' AND remaining_length_m NOT GLOB '*.'),
    purchase_price     TEXT NOT NULL CHECK (purchase_price GLOB '[0-9]*' AND purchase_price NOT GLOB '*[^0-9.]*' AND purchase_price NOT GLOB '*.*.*' AND purchase_price NOT GLOB '*.'),
    purchased_at       TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    notes              TEXT NOT NULL DEFAULT '',
    created_at         TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at         TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK (CAST(remaining_length_m AS REAL) <= CAST(roll_length_m AS REAL))
) STRICT;

CREATE INDEX idx_inventory_rolls_width_option ON inventory_rolls (width_option_id);

-- Buku besar pergerakan stok. Panjang selalu positif; arah ditentukan movement_type.
CREATE TABLE inventory_movements (
    id            INTEGER PRIMARY KEY,
    roll_id       INTEGER NOT NULL REFERENCES inventory_rolls (id) ON DELETE RESTRICT,
    movement_type TEXT NOT NULL CHECK (movement_type IN ('purchase', 'usage', 'reversal', 'adjustment_in', 'adjustment_out')),
    length_m      TEXT NOT NULL CHECK (length_m GLOB '[0-9]*' AND length_m NOT GLOB '*[^0-9.]*' AND length_m NOT GLOB '*.*.*' AND length_m NOT GLOB '*.' AND CAST(length_m AS REAL) > 0),
    order_item_id INTEGER REFERENCES order_items (id) ON DELETE RESTRICT,
    notes         TEXT NOT NULL DEFAULT '',
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    -- pemakaian & pengembalian stok wajib menunjuk item pesanan
    CHECK ((movement_type IN ('usage', 'reversal')) = (order_item_id IS NOT NULL))
) STRICT;

CREATE INDEX idx_inventory_movements_roll ON inventory_movements (roll_id);
CREATE INDEX idx_inventory_movements_order_item ON inventory_movements (order_item_id);
