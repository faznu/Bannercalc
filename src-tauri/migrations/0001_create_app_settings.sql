-- Phase 1: tabel pertama, sekaligus bukti jalur migrasi berjalan.
-- Sembilan tabel bisnis lainnya dibuat di Phase 2 sebagai migrasi baru.
-- Aturan: migrasi yang sudah dirilis TIDAK BOLEH diedit (checksum SQLx akan gagal); buat file baru.

CREATE TABLE app_settings (
    key        TEXT PRIMARY KEY NOT NULL CHECK (length(trim(key)) > 0),
    value      TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;
