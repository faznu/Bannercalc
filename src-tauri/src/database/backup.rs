//! Backup & restore database.
//!
//! - Backup memakai `VACUUM INTO`: salinan konsisten termasuk isi WAL, aman saat aplikasi berjalan.
//!   Ditulis ke file sementara lalu di-rename, jadi file tujuan lama baru diganti setelah salinan lengkap.
//! - Restore dua langkah. `stage_restore` menyalin file pilihan ke `restore-staged.db`, memvalidasi,
//!   dan menaikkan skemanya. `commit_restore` membuat salinan pengaman data sekarang lalu mengganti nama
//!   menjadi `restore-pending.db`. File database baru ditukar oleh `apply_pending_restore` saat start,
//!   sebelum ada koneksi yang membukanya (di Windows file yang sedang dibuka tidak bisa diganti).

use std::path::{Path, PathBuf};

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use sqlx::{Connection, SqliteConnection, SqlitePool};

use super::MIGRATOR;
use crate::error::AppError;
use crate::models::backup::{BackupFile, BackupOverview, LastRestore, RestorePreview};

pub const BACKUP_DIR: &str = "backups";
pub const STAGED_FILE: &str = "restore-staged.db";
pub const PENDING_FILE: &str = "restore-pending.db";
pub const AUTO_PREFIX: &str = "otomatis_";
/// Jumlah backup otomatis harian yang disimpan.
pub const AUTO_KEEP: usize = 7;

const KEY_RESTORE_SOURCE: &str = "restore.source_file";
const KEY_RESTORED_AT: &str = "restore.restored_at";

pub fn backup_dir(db_path: &Path) -> PathBuf {
    data_dir(db_path).join(BACKUP_DIR)
}

fn data_dir(db_path: &Path) -> &Path {
    db_path.parent().unwrap_or(Path::new("."))
}

fn path_str(p: &Path) -> Result<&str, AppError> {
    p.to_str().ok_or_else(|| {
        AppError::Validation(format!(
            "Lokasi file mengandung karakter yang tidak didukung: {}",
            p.display()
        ))
    })
}

fn remove_if_exists(p: &Path) -> Result<(), AppError> {
    match std::fs::remove_file(p) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}

fn sidecar(p: &Path, suffix: &str) -> PathBuf {
    let mut s = p.as_os_str().to_owned();
    s.push(suffix);
    PathBuf::from(s)
}

/// Waktu WIB untuk nama file, misalnya `2026-12-16_1805`.
pub async fn file_stamp(pool: &SqlitePool) -> Result<String, AppError> {
    Ok(
        sqlx::query_scalar("SELECT strftime('%Y-%m-%d_%H%M', 'now', '+7 hours')")
            .fetch_one(pool)
            .await?,
    )
}

/// Tulis salinan database ke `dest`. Mengembalikan ukuran file.
pub async fn write_backup(pool: &SqlitePool, db_path: &Path, dest: &Path) -> Result<u64, AppError> {
    if dest.exists() && same_file(dest, db_path) {
        return Err(AppError::Validation(
            "Backup tidak boleh menimpa database yang sedang dipakai. Pilih nama atau folder lain."
                .into(),
        ));
    }
    let name = dest
        .file_name()
        .ok_or_else(|| AppError::Validation("Nama file backup tidak valid.".into()))?;
    let mut tmp_name = std::ffi::OsString::from(".");
    tmp_name.push(name);
    tmp_name.push(".tmp");
    let tmp = dest.with_file_name(tmp_name);
    remove_if_exists(&tmp)?;

    let result = async {
        sqlx::query("VACUUM INTO ?")
            .bind(path_str(&tmp)?)
            .execute(pool)
            .await?;
        quick_check(&tmp).await?;
        std::fs::rename(&tmp, dest)?;
        Ok(std::fs::metadata(dest)?.len())
    }
    .await;
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

fn options(path: &Path, read_only: bool) -> SqliteConnectOptions {
    let mut options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(false)
        .read_only(read_only)
        .foreign_keys(true);
    if !read_only {
        // File staged tetap satu file (tanpa -wal); WAL diaktifkan oleh Database::open setelah ditukar.
        options = options
            .journal_mode(SqliteJournalMode::Delete)
            .synchronous(SqliteSynchronous::Full);
    }
    options
}

async fn connect(path: &Path) -> Result<SqliteConnection, AppError> {
    Ok(SqliteConnection::connect_with(&options(path, true)).await?)
}

fn not_backup() -> AppError {
    AppError::Validation("File ini bukan backup BannerCalc yang valid.".into())
}

async fn quick_check(path: &Path) -> Result<(), AppError> {
    let mut conn = connect(path).await.map_err(|_| not_backup())?;
    let result: String = sqlx::query_scalar("PRAGMA quick_check")
        .fetch_one(&mut conn)
        .await
        .map_err(|_| not_backup())?;
    conn.close().await?;
    if result != "ok" {
        return Err(AppError::InvalidData(format!(
            "File backup rusak (pemeriksaan SQLite: {result})."
        )));
    }
    Ok(())
}

/// Pastikan file adalah database BannerCalc dari versi aplikasi ini atau lebih lama.
/// Mengembalikan versi skemanya.
async fn inspect(path: &Path) -> Result<i64, AppError> {
    quick_check(path).await?;
    let mut conn = connect(path).await?;
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name IN ('_sqlx_migrations', 'app_settings')",
    )
    .fetch_all(&mut conn)
    .await?;
    if tables.len() != 2 {
        return Err(not_backup());
    }
    let applied: Vec<(i64, Vec<u8>)> = sqlx::query_as(
        "SELECT version, checksum FROM _sqlx_migrations WHERE success = 1 ORDER BY version",
    )
    .fetch_all(&mut conn)
    .await?;
    conn.close().await?;
    for (version, checksum) in &applied {
        match MIGRATOR.iter().find(|m| m.version == *version) {
            Some(m) if m.checksum.as_ref() == checksum.as_slice() => {}
            _ => {
                return Err(AppError::Validation(
                    "Backup ini dibuat oleh versi BannerCalc yang lebih baru atau berbeda. Perbarui aplikasi terlebih dahulu."
                        .into(),
                ));
            }
        }
    }
    applied.last().map(|(v, _)| *v).ok_or_else(not_backup)
}

/// Langkah 1: salin file pilihan, validasi, naikkan skemanya, dan siapkan ringkasan untuk dikonfirmasi.
/// Database yang sedang dipakai belum disentuh.
pub async fn stage_restore(
    pool: &SqlitePool,
    db_path: &Path,
    source: &Path,
) -> Result<RestorePreview, AppError> {
    let staged = data_dir(db_path).join(STAGED_FILE);
    remove_if_exists(&staged)?;
    let result = stage_into(pool, source, &staged).await;
    if result.is_err() {
        let _ = std::fs::remove_file(&staged);
    }
    result
}

async fn stage_into(
    pool: &SqlitePool,
    source: &Path,
    staged: &Path,
) -> Result<RestorePreview, AppError> {
    std::fs::copy(source, staged).map_err(|e| {
        AppError::Validation(format!(
            "File backup tidak bisa dibaca ({}): {e}",
            source.display()
        ))
    })?;
    let schema_version = inspect(staged).await?;

    // Pool satu koneksi: MIGRATOR.run dengan &mut SqliteConnection tidak Send di command async.
    let conn = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options(staged, false))
        .await?;
    MIGRATOR.run(&conn).await?;
    let fk_errors: Vec<(String,)> =
        sqlx::query_as("SELECT \"table\" FROM pragma_foreign_key_check")
            .fetch_all(&conn)
            .await?;
    if !fk_errors.is_empty() {
        return Err(AppError::InvalidData(
            "File backup berisi data yang tidak konsisten (foreign key).".into(),
        ));
    }
    let source_name = source
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    sqlx::query(
        "INSERT INTO app_settings (key, value) VALUES (?1, ?2)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
    )
    .bind(KEY_RESTORE_SOURCE)
    .bind(&source_name)
    .execute(&conn)
    .await?;
    sqlx::query("DELETE FROM app_settings WHERE key = ?")
        .bind(KEY_RESTORED_AT)
        .execute(&conn)
        .await?;
    let (materials, orders, rolls, latest_order_at): (i64, i64, i64, Option<String>) =
        sqlx::query_as(
            "SELECT (SELECT COUNT(*) FROM materials), (SELECT COUNT(*) FROM orders),
                    (SELECT COUNT(*) FROM inventory_rolls), (SELECT MAX(created_at) FROM orders)",
        )
        .fetch_one(&conn)
        .await?;
    conn.close().await;
    quick_check(staged).await?;

    let current_orders: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM orders")
        .fetch_one(pool)
        .await?;
    Ok(RestorePreview {
        file_name: source_name,
        schema_version,
        materials,
        orders,
        rolls,
        latest_order_at,
        current_orders,
    })
}

pub fn cancel_restore(db_path: &Path) -> Result<(), AppError> {
    remove_if_exists(&data_dir(db_path).join(STAGED_FILE))
}

/// Langkah 2: simpan salinan pengaman data sekarang, lalu tandai file staged untuk diterapkan
/// saat aplikasi dibuka ulang. Mengembalikan lokasi salinan pengaman.
pub async fn commit_restore(pool: &SqlitePool, db_path: &Path) -> Result<PathBuf, AppError> {
    let dir = data_dir(db_path);
    let staged = dir.join(STAGED_FILE);
    if !staged.exists() {
        return Err(AppError::Validation(
            "Tidak ada backup yang disiapkan. Pilih file backup lagi.".into(),
        ));
    }
    let backups = backup_dir(db_path);
    std::fs::create_dir_all(&backups)?;
    let safety = backups.join(format!("sebelum-pemulihan_{}.db", file_stamp(pool).await?));
    write_backup(pool, db_path, &safety).await?;
    // Kosongkan WAL agar file -wal yang dihapus saat start tidak berisi data.
    sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
        .execute(pool)
        .await?;
    std::fs::rename(&staged, dir.join(PENDING_FILE))?;
    Ok(safety)
}

/// Dipanggil saat start, sebelum database dibuka. `true` bila pemulihan diterapkan.
pub fn apply_pending_restore(db_path: &Path) -> Result<bool, AppError> {
    let dir = data_dir(db_path);
    // Staged yang tidak pernah dikonfirmasi tidak diterapkan.
    remove_if_exists(&dir.join(STAGED_FILE))?;
    let pending = dir.join(PENDING_FILE);
    if !pending.exists() {
        return Ok(false);
    }
    // WAL lama milik database lama; jangan sampai diterapkan ke file baru.
    remove_if_exists(&sidecar(db_path, "-wal"))?;
    remove_if_exists(&sidecar(db_path, "-shm"))?;
    std::fs::rename(&pending, db_path)?;
    Ok(true)
}

pub async fn mark_restored(pool: &SqlitePool) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO app_settings (key, value) VALUES (?1, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
         ON CONFLICT (key) DO UPDATE SET value = excluded.value,
             updated_at = excluded.updated_at",
    )
    .bind(KEY_RESTORED_AT)
    .execute(pool)
    .await?;
    Ok(())
}

/// Backup otomatis harian (tanggal WIB). `None` bila backup hari ini sudah ada.
/// Menyisakan `AUTO_KEEP` backup otomatis terbaru.
pub async fn auto_backup(pool: &SqlitePool, db_path: &Path) -> Result<Option<PathBuf>, AppError> {
    let dir = backup_dir(db_path);
    std::fs::create_dir_all(&dir)?;
    let today: String = sqlx::query_scalar("SELECT strftime('%Y-%m-%d', 'now', '+7 hours')")
        .fetch_one(pool)
        .await?;
    let dest = dir.join(format!("{AUTO_PREFIX}{today}.db"));
    if dest.exists() {
        return Ok(None);
    }
    write_backup(pool, db_path, &dest).await?;

    let mut autos: Vec<String> = std::fs::read_dir(&dir)?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with(AUTO_PREFIX) && n.ends_with(".db"))
        .collect();
    // Nama berisi tanggal YYYY-MM-DD, jadi urutan nama = urutan tanggal.
    autos.sort_unstable_by(|a, b| b.cmp(a));
    for old in autos.iter().skip(AUTO_KEEP) {
        remove_if_exists(&dir.join(old))?;
    }
    Ok(Some(dest))
}

pub async fn overview(pool: &SqlitePool, db_path: &Path) -> Result<BackupOverview, AppError> {
    let dir = backup_dir(db_path);
    let mut files: Vec<(std::time::SystemTime, BackupFile)> = Vec::new();
    if dir.exists() {
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            let meta = entry.metadata()?;
            if !meta.is_file() || !name.ends_with(".db") || name.starts_with('.') {
                continue;
            }
            files.push((
                meta.modified()?,
                BackupFile {
                    file_name: name,
                    size_bytes: meta.len(),
                },
            ));
        }
    }
    files.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.file_name.cmp(&a.1.file_name))
    });

    let settings: Vec<(String, String)> =
        sqlx::query_as("SELECT key, value FROM app_settings WHERE key IN (?1, ?2)")
            .bind(KEY_RESTORE_SOURCE)
            .bind(KEY_RESTORED_AT)
            .fetch_all(pool)
            .await?;
    let get = |k: &str| {
        settings
            .iter()
            .find(|(key, _)| key == k)
            .map(|(_, v)| v.clone())
    };
    let last_restore = match (get(KEY_RESTORE_SOURCE), get(KEY_RESTORED_AT)) {
        (Some(source_file), Some(restored_at)) => Some(LastRestore {
            source_file,
            restored_at,
        }),
        _ => None,
    };

    Ok(BackupOverview {
        backup_dir: dir.display().to_string(),
        files: files.into_iter().map(|(_, f)| f).collect(),
        last_restore,
        pending_restore_failed: data_dir(db_path).join(PENDING_FILE).exists(),
    })
}
