use tauri::State;

use crate::database::{Database, materials};
use crate::error::AppError;
use crate::models::material::{Material, MaterialInput};
use crate::validators::material::validate_material;

#[tauri::command]
pub async fn list_materials(db: State<'_, Database>) -> Result<Vec<Material>, AppError> {
    materials::list(&db.pool).await
}

#[tauri::command]
pub async fn create_material(
    db: State<'_, Database>,
    input: MaterialInput,
) -> Result<Material, AppError> {
    let input = validate_material(input)?;
    materials::create(&db.pool, &input).await
}

#[tauri::command]
pub async fn update_material(
    db: State<'_, Database>,
    id: i64,
    input: MaterialInput,
) -> Result<Material, AppError> {
    let input = validate_material(input)?;
    materials::update(&db.pool, id, &input).await
}

#[tauri::command]
pub async fn set_material_active(
    db: State<'_, Database>,
    id: i64,
    active: bool,
) -> Result<Material, AppError> {
    materials::set_active(&db.pool, id, active).await
}
