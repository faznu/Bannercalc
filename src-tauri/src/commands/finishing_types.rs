use tauri::State;

use crate::database::{Database, finishing_types};
use crate::error::AppError;
use crate::models::finishing::{FinishingType, FinishingTypeInput};
use crate::validators::finishing::validate_finishing_type;

#[tauri::command]
pub async fn list_finishing_types(db: State<'_, Database>) -> Result<Vec<FinishingType>, AppError> {
    finishing_types::list(&db.pool).await
}

#[tauri::command]
pub async fn create_finishing_type(
    db: State<'_, Database>,
    input: FinishingTypeInput,
) -> Result<FinishingType, AppError> {
    let valid = validate_finishing_type(&input)?;
    finishing_types::create(&db.pool, &valid).await
}

#[tauri::command]
pub async fn update_finishing_type(
    db: State<'_, Database>,
    id: i64,
    input: FinishingTypeInput,
) -> Result<FinishingType, AppError> {
    let valid = validate_finishing_type(&input)?;
    finishing_types::update(&db.pool, id, &valid).await
}

#[tauri::command]
pub async fn set_finishing_type_active(
    db: State<'_, Database>,
    id: i64,
    active: bool,
) -> Result<FinishingType, AppError> {
    finishing_types::set_active(&db.pool, id, active).await
}
