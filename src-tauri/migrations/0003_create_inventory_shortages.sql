-- Phase 7: kekurangan stok bahan.
--
-- Pesanan tetap boleh disimpan walau stok roll tidak cukup (ADR-17). Bagian yang belum
-- terpenuhi dicatat di sini dan dipotong otomatis dari roll yang dicatat berikutnya.
-- Panjang = TEXT desimal kanonik (meter), sama seperti tabel lain.

CREATE TABLE inventory_shortages (
    id              INTEGER PRIMARY KEY,
    order_item_id   INTEGER NOT NULL REFERENCES order_items (id) ON DELETE RESTRICT,
    width_option_id INTEGER NOT NULL REFERENCES material_width_options (id) ON DELETE RESTRICT,
    -- kekurangan awal saat pesanan disimpan
    shortage_m      TEXT NOT NULL CHECK (shortage_m GLOB '[0-9]*' AND shortage_m NOT GLOB '*[^0-9.]*' AND shortage_m NOT GLOB '*.*.*' AND shortage_m NOT GLOB '*.' AND CAST(shortage_m AS REAL) > 0),
    -- sisa yang belum terpenuhi
    remaining_m     TEXT NOT NULL CHECK (remaining_m GLOB '[0-9]*' AND remaining_m NOT GLOB '*[^0-9.]*' AND remaining_m NOT GLOB '*.*.*' AND remaining_m NOT GLOB '*.'),
    status          TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'fulfilled', 'cancelled')),
    created_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK (CAST(remaining_m AS REAL) <= CAST(shortage_m AS REAL)),
    CHECK (status <> 'open' OR CAST(remaining_m AS REAL) > 0),
    CHECK (status <> 'fulfilled' OR CAST(remaining_m AS REAL) = 0)
) STRICT;

CREATE INDEX idx_inventory_shortages_width_status ON inventory_shortages (width_option_id, status);
CREATE INDEX idx_inventory_shortages_order_item ON inventory_shortages (order_item_id);

-- Urutan FIFO: roll terlama dipakai lebih dulu.
CREATE INDEX idx_inventory_rolls_fifo ON inventory_rolls (width_option_id, purchased_at, id);
