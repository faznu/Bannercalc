use tauri::{AppHandle, State};

use super::dialog::{FileDialog, open_path, save_path};
use crate::database::{Database, backup};
use crate::error::AppError;
use crate::models::backup::{BackupOverview, BackupResult, RestorePreview};

#[tauri::command]
pub async fn backup_overview(db: State<'_, Database>) -> Result<BackupOverview, AppError> {
    backup::overview(&db.pool, &db.path).await
}

/// Backup manual ke lokasi pilihan operator. `None` bila dialog dibatalkan.
#[tauri::command]
pub async fn backup_database(
    app: AppHandle,
    db: State<'_, Database>,
) -> Result<Option<BackupResult>, AppError> {
    let stamp = backup::file_stamp(&db.pool).await?;
    let picked = save_path(
        &app,
        FileDialog {
            title: "Simpan backup database",
            filter_name: "Backup BannerCalc",
            extension: "db",
            default_name: Some(format!("bannercalc-backup_{stamp}.db")),
            directory: None,
        },
    )
    .await?;
    let Some(path) = picked else {
        return Ok(None);
    };
    let size_bytes = backup::write_backup(&db.pool, &db.path, &path).await?;
    Ok(Some(BackupResult {
        path: path.display().to_string(),
        size_bytes,
    }))
}

/// Pilih file backup, lalu validasi dan siapkan. Database yang dipakai belum diganti.
/// `None` bila dialog dibatalkan.
#[tauri::command]
pub async fn stage_restore(
    app: AppHandle,
    db: State<'_, Database>,
) -> Result<Option<RestorePreview>, AppError> {
    let dir = backup::backup_dir(&db.path);
    let picked = open_path(
        &app,
        FileDialog {
            title: "Pilih file backup",
            filter_name: "Backup BannerCalc",
            extension: "db",
            default_name: None,
            directory: dir.exists().then_some(dir.as_path()),
        },
    )
    .await?;
    let Some(source) = picked else {
        return Ok(None);
    };
    backup::stage_restore(&db.pool, &db.path, &source)
        .await
        .map(Some)
}

#[tauri::command]
pub fn cancel_restore(db: State<'_, Database>) -> Result<(), AppError> {
    backup::cancel_restore(&db.path)
}

/// Simpan salinan pengaman data sekarang, lalu buka ulang aplikasi untuk menerapkan backup.
#[tauri::command]
pub async fn commit_restore(app: AppHandle, db: State<'_, Database>) -> Result<String, AppError> {
    let safety = backup::commit_restore(&db.pool, &db.path).await?;
    log::info!(
        "Pemulihan dikonfirmasi; salinan pengaman {}. Aplikasi dibuka ulang.",
        safety.display()
    );
    app.request_restart();
    Ok(safety.display().to_string())
}
