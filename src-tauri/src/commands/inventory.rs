use tauri::State;

use crate::database::{Database, inventory};
use crate::error::AppError;
use crate::models::inventory::{
    RollPurchaseInput, RollPurchaseResult, WidthInventoryDetail, WidthStock,
};
use crate::validators::inventory::validate_roll_purchase;

#[tauri::command]
pub async fn inventory_overview(db: State<'_, Database>) -> Result<Vec<WidthStock>, AppError> {
    inventory::overview(&db.pool).await
}

#[tauri::command]
pub async fn width_inventory(
    db: State<'_, Database>,
    width_option_id: i64,
) -> Result<WidthInventoryDetail, AppError> {
    inventory::width_detail(&db.pool, width_option_id).await
}

#[tauri::command]
pub async fn record_roll_purchase(
    db: State<'_, Database>,
    input: RollPurchaseInput,
) -> Result<RollPurchaseResult, AppError> {
    let purchase = validate_roll_purchase(&input)?;
    inventory::record_purchase(&db.pool, &purchase).await
}
