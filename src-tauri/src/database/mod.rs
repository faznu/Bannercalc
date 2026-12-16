//! Akses SQLite. Semua query aplikasi ada di modul ini, bukan di command atau engine.

use std::path::{Path, PathBuf};

use sqlx::migrate::Migrator;
use sqlx::sqlite::{
    SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions, SqliteSynchronous,
};

use crate::error::AppError;
use crate::models::system::DatabaseStatus;

pub mod backup;
#[cfg(test)]
mod backup_tests;
pub mod finishing_types;
pub mod inventory;
#[cfg(test)]
mod inventory_tests;
pub mod materials;
pub mod orders;
pub mod report;
#[cfg(test)]
mod report_tests;
#[cfg(test)]
mod schema_tests;
pub mod width_options;

/// Migrasi di `src-tauri/migrations`, ditanam ke binary saat compile.
pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

pub struct Database {
    pub pool: SqlitePool,
    pub path: PathBuf,
}

impl Database {
    /// Membuka (atau membuat) file database, lalu menjalankan migrasi yang belum diterapkan.
    pub async fn open(path: &Path) -> Result<Self, AppError> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .foreign_keys(true)
            .journal_mode(SqliteJournalMode::Wal)
            // FULL: transaksi yang sudah commit tetap ada setelah listrik padam
            // (WAL + NORMAL bisa kehilangan commit terakhir).
            .synchronous(SqliteSynchronous::Full);
        let pool = SqlitePoolOptions::new().connect_with(options).await?;
        MIGRATOR.run(&pool).await?;
        Ok(Self {
            pool,
            path: path.to_path_buf(),
        })
    }

    pub async fn status(&self) -> Result<DatabaseStatus, AppError> {
        let mut conn = self.pool.acquire().await?;
        let sqlite_version = sqlx::query_scalar("SELECT sqlite_version()")
            .fetch_one(&mut *conn)
            .await?;
        let journal_mode = sqlx::query_scalar("PRAGMA journal_mode")
            .fetch_one(&mut *conn)
            .await?;
        let foreign_keys = sqlx::query_scalar("PRAGMA foreign_keys")
            .fetch_one(&mut *conn)
            .await?;
        let schema_version = sqlx::query_scalar(
            "SELECT COALESCE(MAX(version), 0) FROM _sqlx_migrations WHERE success = 1",
        )
        .fetch_one(&mut *conn)
        .await?;

        Ok(DatabaseStatus {
            path: self.path.display().to_string(),
            sqlite_version,
            journal_mode,
            foreign_keys,
            schema_version,
        })
    }
}

/// Database uji di subfolder yang belum ada, seperti AppData pada instalasi baru.
/// Simpan `TempDir` selama test berjalan; folder dihapus saat di-drop.
#[cfg(test)]
pub(crate) async fn open_temp() -> (tempfile::TempDir, Database) {
    let dir = tempfile::tempdir().unwrap();
    let db = Database::open(&dir.path().join("data").join("bannercalc.db"))
        .await
        .unwrap();
    (dir, db)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn open_creates_file_and_applies_all_migrations() {
        let (_dir, db) = open_temp().await;

        let status = db.status().await.unwrap();

        assert!(db.path.exists());
        assert!(!status.sqlite_version.is_empty());
        assert_eq!(status.journal_mode, "wal");
        assert!(status.foreign_keys);
        let latest = MIGRATOR.iter().map(|m| m.version).max().unwrap();
        assert_eq!(status.schema_version, latest);
    }

    #[tokio::test]
    async fn connections_use_full_synchronous_mode() {
        let (_dir, db) = open_temp().await;

        let level: i64 = sqlx::query_scalar("PRAGMA synchronous")
            .fetch_one(&db.pool)
            .await
            .unwrap();

        assert_eq!(level, 2, "2 = FULL");
    }

    #[tokio::test]
    async fn reopening_keeps_data_and_does_not_rerun_migrations() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bannercalc.db");
        let first = Database::open(&path).await.unwrap();
        sqlx::query(
            "INSERT INTO app_settings (key, value) VALUES ('business_name', 'Percetakan Uji')",
        )
        .execute(&first.pool)
        .await
        .unwrap();
        first.pool.close().await;

        let second = Database::open(&path).await.unwrap();

        let value: String =
            sqlx::query_scalar("SELECT value FROM app_settings WHERE key = 'business_name'")
                .fetch_one(&second.pool)
                .await
                .unwrap();
        assert_eq!(value, "Percetakan Uji");
    }

    #[tokio::test]
    async fn upgrades_phase1_database_without_losing_data() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bannercalc.db");
        // Database seperti hasil Phase 1: hanya migrasi versi 1, sudah berisi data.
        let options = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true);
        let pool = SqlitePoolOptions::new()
            .connect_with(options)
            .await
            .unwrap();
        MIGRATOR.run_to(1, &pool).await.unwrap();
        sqlx::query("INSERT INTO app_settings (key, value) VALUES ('business_name', 'Lama')")
            .execute(&pool)
            .await
            .unwrap();
        pool.close().await;

        let db = Database::open(&path).await.unwrap();

        let latest = MIGRATOR.iter().map(|m| m.version).max().unwrap();
        assert!(latest > 1);
        assert_eq!(db.status().await.unwrap().schema_version, latest);
        let kept: String = sqlx::query_scalar("SELECT value FROM app_settings")
            .fetch_one(&db.pool)
            .await
            .unwrap();
        assert_eq!(kept, "Lama");
    }

    #[tokio::test]
    async fn app_settings_rejects_blank_key() {
        let (_dir, db) = open_temp().await;

        let result = sqlx::query("INSERT INTO app_settings (key, value) VALUES ('  ', 'x')")
            .execute(&db.pool)
            .await;

        assert!(result.is_err());
    }
}
