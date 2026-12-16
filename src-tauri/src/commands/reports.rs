use tauri::{AppHandle, State};

use super::dialog::{FileDialog, save_path};
use crate::database::{Database, report};
use crate::error::AppError;
use crate::export;
use crate::models::report::{ExportFormat, ProfitReport, ReportQuery};
use crate::validators::report::validate_report_query;

#[tauri::command]
pub async fn profit_report(
    db: State<'_, Database>,
    query: ReportQuery,
) -> Result<ProfitReport, AppError> {
    let period = validate_report_query(&query)?;
    report::profit_report(&db.pool, &period).await
}

/// Buat laporan, minta lokasi lewat dialog "Simpan sebagai", lalu tulis file.
/// Lokasi dipilih di sisi Rust sehingga frontend tidak bisa menulis ke path sembarang.
/// Mengembalikan path file, atau `None` bila pengguna membatalkan dialog.
#[tauri::command]
pub async fn export_profit_report(
    app: AppHandle,
    db: State<'_, Database>,
    query: ReportQuery,
    format: ExportFormat,
) -> Result<Option<String>, AppError> {
    let period = validate_report_query(&query)?;
    let report = report::profit_report(&db.pool, &period).await?;
    let (bytes, ext, filter) = match format {
        ExportFormat::Xlsx => (export::xlsx::render(&report)?, "xlsx", "Excel"),
        ExportFormat::Pdf => (export::pdf::render(&report)?, "pdf", "PDF"),
    };
    let picked = save_path(
        &app,
        FileDialog {
            title: "Simpan laporan",
            filter_name: filter,
            extension: ext,
            default_name: Some(export::file_name(&report, ext)),
            directory: None,
        },
    )
    .await?;
    let Some(path) = picked else {
        return Ok(None);
    };
    std::fs::write(&path, bytes)
        .map_err(|e| AppError::Export(format!("Gagal menyimpan file {}: {e}", path.display())))?;
    Ok(Some(path.display().to_string()))
}
