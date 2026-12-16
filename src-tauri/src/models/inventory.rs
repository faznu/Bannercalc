use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

// Cermin src/types/inventory.ts — ubah keduanya bersamaan. Desimal = string kanonik.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "TEXT", rename_all = "snake_case")]
pub enum MovementType {
    Purchase,
    Usage,
    Reversal,
    AdjustmentIn,
    AdjustmentOut,
}

/// Input operator saat mencatat pembelian roll (teks apa adanya; diparse di validators).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RollPurchaseInput {
    pub width_option_id: i64,
    pub roll_count: String,
    pub roll_length_m: String,
    /// Harga beli satu roll.
    pub purchase_price: String,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ValidRollPurchase {
    pub width_option_id: i64,
    pub roll_count: u32,
    pub roll_length_m: Decimal,
    pub purchase_price: Decimal,
    pub notes: String,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RollPurchaseResult {
    pub rolls_created: u32,
    /// Kekurangan pesanan yang langsung dipenuhi dari roll baru (meter).
    pub fulfilled_shortage_m: String,
}

/// Ringkasan stok satu pilihan lebar bahan.
#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WidthStock {
    pub width_option_id: i64,
    pub material_name: String,
    pub material_active: bool,
    pub width_m: String,
    pub width_active: bool,
    /// Panjang standar satu roll (untuk saran pembelian).
    pub roll_length_m: String,
    /// Stok dihitung sejak roll pertama lebar ini dicatat.
    pub tracked: bool,
    /// Jumlah roll yang masih bersisa.
    pub roll_count: u32,
    pub remaining_m: String,
    pub stock_value: String,
    pub open_shortage_m: String,
    pub rolls_to_buy: u32,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RollInfo {
    pub id: i64,
    pub roll_length_m: String,
    pub remaining_length_m: String,
    pub purchase_price: String,
    pub stock_value: String,
    pub purchased_at: String,
    pub notes: String,
}

#[derive(Debug, Serialize, sqlx::FromRow, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MovementInfo {
    pub id: i64,
    pub roll_id: i64,
    pub movement_type: MovementType,
    pub length_m: String,
    pub order_number: Option<String>,
    pub notes: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, sqlx::FromRow, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ShortageInfo {
    pub id: i64,
    pub order_number: String,
    pub shortage_m: String,
    pub remaining_m: String,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WidthInventoryDetail {
    pub stock: WidthStock,
    /// Urut FIFO (terlama dulu), termasuk roll yang sudah habis.
    pub rolls: Vec<RollInfo>,
    /// 100 pergerakan terbaru.
    pub movements: Vec<MovementInfo>,
    pub open_shortages: Vec<ShortageInfo>,
}

/// Kekurangan stok yang masih terbuka untuk satu item pesanan.
#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OrderStockShortage {
    pub order_item_id: i64,
    pub material_name: String,
    pub width_m: String,
    pub remaining_m: String,
    pub rolls_to_buy: u32,
}
