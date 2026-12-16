use tauri::{AppHandle, State};

use crate::database::Database;
use crate::error::AppError;
use crate::models::system::SystemStatus;

/// Status aplikasi dan database untuk Dashboard: membuktikan jalur UI → Rust → SQLite.
#[tauri::command]
pub async fn get_system_status(
    app: AppHandle,
    db: State<'_, Database>,
) -> Result<SystemStatus, AppError> {
    Ok(SystemStatus {
        app_version: app.package_info().version.to_string(),
        database: db.status().await?,
    })
}
