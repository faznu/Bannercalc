use tauri::State;

use crate::database::{Database, width_options};
use crate::error::AppError;
use crate::models::width_option::{WidthOption, WidthOptionInput, WidthOptionUpdateInput};
use crate::validators::width_option::{validate_changes, validate_new};

#[tauri::command]
pub async fn list_width_options(
    db: State<'_, Database>,
    material_id: i64,
) -> Result<Vec<WidthOption>, AppError> {
    width_options::list_for_material(&db.pool, material_id).await
}

#[tauri::command]
pub async fn create_width_option(
    db: State<'_, Database>,
    material_id: i64,
    input: WidthOptionInput,
) -> Result<WidthOption, AppError> {
    let new = validate_new(&input)?;
    width_options::create(&db.pool, material_id, &new).await
}

#[tauri::command]
pub async fn update_width_option(
    db: State<'_, Database>,
    id: i64,
    input: WidthOptionUpdateInput,
) -> Result<WidthOption, AppError> {
    let changes = validate_changes(&input)?;
    width_options::update(&db.pool, id, &changes).await
}

#[tauri::command]
pub async fn set_width_option_active(
    db: State<'_, Database>,
    id: i64,
    active: bool,
) -> Result<WidthOption, AppError> {
    width_options::set_active(&db.pool, id, active).await
}
