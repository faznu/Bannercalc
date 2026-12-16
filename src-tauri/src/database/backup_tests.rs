//! Test backup & restore terhadap file SQLite sungguhan.

use std::path::Path;

use sqlx::SqlitePool;

use super::backup::*;
use super::{Database, MIGRATOR, materials, open_temp};
use crate::error::AppError;
use crate::models::material::MaterialInput;

async fn add_material(pool: &SqlitePool, name: &str) {
    materials::create(
        pool,
        &MaterialInput {
            name: name.into(),
            description: String::new(),
        },
    )
    .await
    .unwrap();
}

async fn material_names(pool: &SqlitePool) -> Vec<String> {
    sqlx::query_scalar("SELECT name FROM materials ORDER BY name")
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn names_in_file(path: &Path) -> Vec<String> {
    let db = Database::open(path).await.unwrap();
    let names = material_names(&db.pool).await;
    db.pool.close().await;
    names
}

#[tokio::test]
async fn backup_is_a_complete_copy_including_wal_content() {
    let (dir, db) = open_temp().await;
    add_material(&db.pool, "Vinyl 340").await;
    let dest = dir.path().join("backup.db");

    let size = write_backup(&db.pool, &db.path, &dest).await.unwrap();

    assert!(size > 0);
    assert_eq!(names_in_file(&dest).await, ["Vinyl 340"]);
    let leftovers: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(".tmp"))
        .collect();
    assert!(
        leftovers.is_empty(),
        "file sementara tertinggal: {leftovers:?}"
    );
}

#[tokio::test]
async fn backup_replaces_an_existing_file_but_never_the_live_database() {
    let (dir, db) = open_temp().await;
    let dest = dir.path().join("backup.db");
    std::fs::write(&dest, b"lama").unwrap();
    add_material(&db.pool, "Albatros").await;

    write_backup(&db.pool, &db.path, &dest).await.unwrap();
    assert_eq!(names_in_file(&dest).await, ["Albatros"]);

    let err = write_backup(&db.pool, &db.path, &db.path)
        .await
        .unwrap_err();
    assert!(matches!(err, AppError::Validation(_)), "{err:?}");
    assert_eq!(material_names(&db.pool).await, ["Albatros"]);
}

#[tokio::test]
async fn stage_rejects_files_that_are_not_bannercalc_backups() {
    let (dir, db) = open_temp().await;

    let text = dir.path().join("catatan.db");
    std::fs::write(&text, "bukan database sama sekali").unwrap();
    let other = dir.path().join("lain.db");
    let pool = SqlitePool::connect(&format!("sqlite://{}?mode=rwc", other.display()))
        .await
        .unwrap();
    sqlx::query("CREATE TABLE catatan (isi TEXT)")
        .execute(&pool)
        .await
        .unwrap();
    pool.close().await;
    let missing = dir.path().join("tidak-ada.db");

    for file in [&text, &other, &missing] {
        let err = stage_restore(&db.pool, &db.path, file).await.unwrap_err();
        assert!(matches!(err, AppError::Validation(_)), "{file:?}: {err:?}");
    }
    assert!(!db.path.with_file_name(STAGED_FILE).exists());
}

#[tokio::test]
async fn stage_rejects_backups_from_a_newer_app_version() {
    let (dir, db) = open_temp().await;
    let newer = dir.path().join("baru.db");
    write_backup(&db.pool, &db.path, &newer).await.unwrap();
    let future = Database::open(&newer).await.unwrap();
    sqlx::query(
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
         VALUES (999, 'dari masa depan', 1, x'00', 0)",
    )
    .execute(&future.pool)
    .await
    .unwrap();
    future.pool.close().await;

    let err = stage_restore(&db.pool, &db.path, &newer).await.unwrap_err();

    assert!(err.to_string().contains("lebih baru"), "{err}");
}

#[tokio::test]
async fn stage_upgrades_an_old_backup_and_summarizes_it() {
    let (dir, db) = open_temp().await;
    add_material(&db.pool, "Sekarang").await;
    // Backup dari Phase 1: hanya migrasi 0001.
    let old = dir.path().join("phase1.db");
    let pool = SqlitePool::connect(&format!("sqlite://{}?mode=rwc", old.display()))
        .await
        .unwrap();
    MIGRATOR.run_to(1, &pool).await.unwrap();
    pool.close().await;

    let preview = stage_restore(&db.pool, &db.path, &old).await.unwrap();

    assert_eq!(preview.file_name, "phase1.db");
    assert_eq!(preview.schema_version, 1);
    assert_eq!(
        (preview.materials, preview.orders, preview.rolls),
        (0, 0, 0)
    );
    assert_eq!(preview.latest_order_at, None);
    assert_eq!(preview.current_orders, 0);
    let staged = db.path.with_file_name(STAGED_FILE);
    assert!(staged.exists());
    assert!(
        !db.path
            .with_file_name(format!("{STAGED_FILE}-wal"))
            .exists(),
        "file staged harus mandiri tanpa -wal"
    );
    // Database yang dipakai tidak tersentuh.
    assert_eq!(material_names(&db.pool).await, ["Sekarang"]);

    cancel_restore(&db.path).unwrap();
    assert!(!staged.exists());
}

#[tokio::test]
async fn full_restore_cycle_swaps_database_and_keeps_a_safety_copy() {
    let (dir, db) = open_temp().await;
    add_material(&db.pool, "Lama").await;
    let backup = dir.path().join("backup-kemarin.db");
    write_backup(&db.pool, &db.path, &backup).await.unwrap();
    add_material(&db.pool, "Baru").await;

    let preview = stage_restore(&db.pool, &db.path, &backup).await.unwrap();
    assert_eq!(preview.materials, 1);
    let safety = commit_restore(&db.pool, &db.path).await.unwrap();
    assert!(db.path.with_file_name(PENDING_FILE).exists());
    assert!(!db.path.with_file_name(STAGED_FILE).exists());
    // Aplikasi berhenti (restart), lalu start lagi.
    let path = db.path.clone();
    db.pool.close().await;

    assert!(apply_pending_restore(&path).unwrap());
    let restored = Database::open(&path).await.unwrap();
    mark_restored(&restored.pool).await.unwrap();

    assert_eq!(material_names(&restored.pool).await, ["Lama"]);
    let info = overview(&restored.pool, &path).await.unwrap();
    let last = info.last_restore.expect("pemulihan tercatat");
    assert_eq!(last.source_file, "backup-kemarin.db");
    assert!(last.restored_at.ends_with('Z'));
    assert!(!info.pending_restore_failed);
    let safety_name = safety.file_name().unwrap().to_str().unwrap();
    assert!(safety_name.starts_with("sebelum-pemulihan_"));
    assert!(info.files.iter().any(|f| f.file_name == safety_name));
    restored.pool.close().await;
    // Data yang diganti tetap bisa diambil dari salinan pengaman.
    assert_eq!(names_in_file(&safety).await, ["Baru", "Lama"]);
}

#[tokio::test]
async fn startup_without_pending_restore_discards_unconfirmed_staging() {
    let (dir, db) = open_temp().await;
    let backup = dir.path().join("b.db");
    write_backup(&db.pool, &db.path, &backup).await.unwrap();
    stage_restore(&db.pool, &db.path, &backup).await.unwrap();
    let path = db.path.clone();
    db.pool.close().await;

    assert!(!apply_pending_restore(&path).unwrap());
    assert!(!path.with_file_name(STAGED_FILE).exists());
}

#[tokio::test]
async fn commit_without_staged_backup_is_rejected() {
    let (_dir, db) = open_temp().await;

    let err = commit_restore(&db.pool, &db.path).await.unwrap_err();

    assert!(matches!(err, AppError::Validation(_)));
    assert!(!db.path.with_file_name(PENDING_FILE).exists());
}

#[tokio::test]
async fn auto_backup_runs_once_a_day_and_keeps_the_latest_seven() {
    let (_dir, db) = open_temp().await;
    let dir = backup_dir(&db.path);
    std::fs::create_dir_all(&dir).unwrap();
    for day in 1..=9 {
        std::fs::write(dir.join(format!("{AUTO_PREFIX}2020-01-0{day}.db")), b"x").unwrap();
    }
    std::fs::write(dir.join("sebelum-pemulihan_2020-01-01_0900.db"), b"x").unwrap();

    let first = auto_backup(&db.pool, &db.path).await.unwrap();
    let second = auto_backup(&db.pool, &db.path).await.unwrap();

    assert!(first.is_some());
    assert_eq!(second, None, "hanya sekali per hari");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .collect();
    names.sort();
    let autos: Vec<_> = names
        .iter()
        .filter(|n| n.starts_with(AUTO_PREFIX))
        .collect();
    assert_eq!(autos.len(), AUTO_KEEP);
    assert_eq!(
        autos[0],
        &format!("{AUTO_PREFIX}2020-01-04.db"),
        "yang tertua dihapus"
    );
    assert!(names.contains(&"sebelum-pemulihan_2020-01-01_0900.db".to_string()));
    assert_eq!(names_in_file(&first.unwrap()).await, Vec::<String>::new());
}
